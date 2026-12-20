//! Framing of Samsung's MDC (Multiple Display Control) protocol.
//!
//! Written against the MDC protocol specification v15.0 (2020-11-06), as
//! implemented by [python-samsung-mdc](https://github.com/vgavro/samsung-mdc)
//! (`samsung_mdc/connection.py`). Frames are binary, not ASCII.
//!
//! A request is:
//!
//! ```text
//! 0xAA <command> <display ID> <length> [<subcommand>] <data...> <checksum>
//! ```
//!
//! `length` counts the subcommand and data bytes. `checksum` is the sum
//! of every byte after the `0xAA` header, modulo 256. A request with no
//! data (length 0) reads the current value ("get"); one with data writes
//! it ("set").
//!
//! The display answers with:
//!
//! ```text
//! 0xAA 0xFF <display ID> <length> <'A' | 'N'> <command> [<subcommand>] <data...> <checksum>
//! ```
//!
//! `'A'` (0x41) acknowledges the command and is followed by its result.
//! `'N'` (0x4E) refuses it and is followed by a single error code; a NAK
//! never echoes the subcommand. `length` counts everything from the
//! ACK/NAK byte to the last data byte.
//!
//! The spec also defines a two-byte length for a few bulk transfers; no
//! command in this crate uses it.

use std::fmt::Write as _;
use std::io;

/// First byte of every request and reply.
pub const HEADER: u8 = 0xAA;
/// Command byte of every reply.
pub const REPLY_COMMAND: u8 = 0xFF;
/// Acknowledgement marker (`'A'`).
pub const ACK: u8 = b'A';
/// Negative acknowledgement marker (`'N'`).
pub const NAK: u8 = b'N';

/// Display ID that addresses every display on the bus. Spec v2.0 says
/// displays execute a broadcast without acknowledging it; some later
/// firmware answers with its own ID. On a daisy chain several displays
/// may answer at once and the replies can collide.
pub const BROADCAST_ID: u8 = 0xFE;

/// The most subcommand and data bytes a one-byte length can describe.
pub const MAX_DATA: usize = u8::MAX as usize;

/// How many unexpected bytes [`read_reply`] skips while looking for the
/// next header before it gives up. A display that has just been powered,
/// or a USB adapter that was just plugged in, can leave noise on the line.
pub const MAX_LEADING_NOISE: usize = 64;

/// Everything that can go wrong talking to a display.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The port could not be opened, read or written.
    #[error("I/O error: {0}")]
    Io(#[source] io::Error),
    /// Nothing (or not enough) arrived within the reply timeout.
    #[error("no reply within the timeout")]
    Timeout,
    /// A reply arrived but is malformed or not the one the command expects.
    #[error("unexpected reply: {0}")]
    UnexpectedReply(String),
    /// The display refused the command with a NAK. Displays NAK commands
    /// their model does not support, values out of range, and most
    /// commands while they are powered off.
    #[error("display refused command {command:#04x} with error code {code:#04x}")]
    Nak {
        /// The command that was refused.
        command: u8,
        /// The error code the display sent.
        code: u8,
    },
    /// The caller passed a value the protocol cannot carry.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    /// The requested transport is unavailable on this target or was
    /// disabled at build time.
    #[error("{0} transport is unavailable on this build")]
    TransportUnavailable(&'static str),
    /// The display has "Secured Protocol" on and expects TLS with a PIN
    /// (`tcp://PIN@host`, feature `tls`).
    #[error("the display requires TLS; connect with its PIN (tcp://PIN@host)")]
    TlsRequired,
    /// The display rejected the PIN, with Samsung's failure code.
    #[error("the display rejected the PIN (code {0:#06x})")]
    AuthFailed(u16),
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Error::Timeout,
            _ => Error::Io(err),
        }
    }
}

/// Result of an operation using the MDC protocol.
pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn unexpected(what: impl Into<String>) -> Error {
    Error::UnexpectedReply(what.into())
}

/// A command byte, with the subcommand byte some commands carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Command {
    /// The command byte.
    pub code: u8,
    /// The subcommand byte, sent as the first data byte.
    pub subcode: Option<u8>,
}

impl Command {
    /// A command without a subcommand.
    #[must_use]
    pub const fn new(code: u8) -> Self {
        Self {
            code,
            subcode: None,
        }
    }

    /// A command with a subcommand.
    #[must_use]
    pub const fn with_sub(code: u8, subcode: u8) -> Self {
        Self {
            code,
            subcode: Some(subcode),
        }
    }
}

impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.subcode {
            Some(sub) => write!(f, "{:02X}:{sub:02X}", self.code),
            None => write!(f, "{:02X}", self.code),
        }
    }
}

/// MDC checksum: the sum of `bytes`, modulo 256.
#[must_use]
pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// Build a request frame for `command` to `display_id` carrying `data`
/// (empty to read the current value).
pub fn encode(command: Command, display_id: u8, data: &[u8]) -> Result<Vec<u8>> {
    let length = data.len() + usize::from(command.subcode.is_some());
    let length = u8::try_from(length).map_err(|_| {
        Error::InvalidArgument(format!(
            "{length} data bytes exceed the {MAX_DATA} a frame can carry"
        ))
    })?;
    let mut out = Vec::with_capacity(usize::from(length) + 5);
    out.extend_from_slice(&[HEADER, command.code, display_id, length]);
    out.extend(command.subcode);
    out.extend_from_slice(data);
    out.push(checksum(&out[1..]));
    Ok(out)
}

/// Build the reply frame a display would send. The inverse of
/// [`read_reply`]; used by [`MockTransport`](crate::transport::MockTransport)
/// and handy for simulators.
///
/// For an ACK, `data` starts with the subcommand when the request had
/// one. For a NAK it is the error code alone.
pub fn encode_reply(display_id: u8, ack: bool, command: u8, data: &[u8]) -> Result<Vec<u8>> {
    let mut body = Vec::with_capacity(data.len() + 2);
    body.push(if ack { ACK } else { NAK });
    body.push(command);
    body.extend_from_slice(data);
    let length = u8::try_from(body.len()).map_err(|_| {
        Error::InvalidArgument(format!("reply of {} bytes is too long", body.len()))
    })?;
    let mut out = vec![HEADER, REPLY_COMMAND, display_id, length];
    out.extend_from_slice(&body);
    out.push(checksum(&out[1..]));
    Ok(out)
}

/// Something replies can be read from one run of bytes at a time.
pub trait ReadExact {
    /// Fill `buf` completely, or fail with [`Error::Timeout`].
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()>;
}

/// One reply, after the header, length and checksum have been checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The ID of the display that answered.
    pub display_id: u8,
    /// `true` for ACK, `false` for NAK.
    pub ack: bool,
    /// The command this answers.
    pub command: u8,
    /// Everything after the command byte: the subcommand (on an ACK to
    /// a command that has one) and the result, or the NAK error code.
    pub data: Vec<u8>,
}

/// Read and validate one reply frame.
pub fn read_reply(r: &mut impl ReadExact) -> Result<Reply> {
    let mut byte = [0u8; 1];
    let mut skipped = 0;
    loop {
        r.read_exact_timeout(&mut byte)?;
        if byte[0] == HEADER {
            break;
        }
        skipped += 1;
        if skipped > MAX_LEADING_NOISE {
            return Err(unexpected(format!(
                "no {HEADER:#04x} header in the first {MAX_LEADING_NOISE} bytes"
            )));
        }
    }
    if skipped > 0 {
        log::debug!("skipped {skipped} bytes of line noise before the reply");
    }
    let mut head = [0u8; 3];
    r.read_exact_timeout(&mut head)?;
    let [reply_command, display_id, length] = head;
    if reply_command != REPLY_COMMAND {
        return Err(unexpected(format!(
            "reply command was {reply_command:#04x}, expected {REPLY_COMMAND:#04x}"
        )));
    }
    if length < 2 {
        return Err(unexpected(format!("reply length {length}")));
    }
    let mut body = vec![0u8; usize::from(length) + 1];
    r.read_exact_timeout(&mut body)?;
    let got = body[usize::from(length)];
    body.truncate(usize::from(length));
    let want = checksum(&head).wrapping_add(checksum(&body));
    if got != want {
        return Err(unexpected(format!(
            "checksum {got:#04x}, computed {want:#04x}"
        )));
    }
    let ack = match body[0] {
        ACK => true,
        NAK => false,
        other => return Err(unexpected(format!("ACK/NAK byte was {other:#04x}"))),
    };
    Ok(Reply {
        display_id,
        ack,
        command: body[1],
        data: body.split_off(2),
    })
}

/// Hex dump in the `aa:11:00:00:11` form python-samsung-mdc logs.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            out.push(':');
        }
        let _ = write!(out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) struct Bytes(Vec<u8>, usize);

    impl ReadExact for Bytes {
        fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
            let end = self.1 + buf.len();
            if end > self.0.len() {
                return Err(Error::Timeout);
            }
            buf.copy_from_slice(&self.0[self.1..end]);
            self.1 = end;
            Ok(())
        }
    }

    fn read(wire: &[u8]) -> Result<Reply> {
        read_reply(&mut Bytes(wire.to_vec(), 0))
    }

    #[test]
    fn encodes_a_status_get() {
        // samsung_mdc.connection.pack_payload(0x00, 0, b'')
        assert_eq!(
            encode(Command::new(0x00), 0, &[]).unwrap(),
            [0xAA, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn encodes_a_power_on() {
        // The frame MDC documentation uses as its example: power on, ID 1.
        assert_eq!(
            encode(Command::new(0x11), 1, &[1]).unwrap(),
            [0xAA, 0x11, 0x01, 0x01, 0x01, 0x14]
        );
    }

    #[test]
    fn encodes_a_subcommand_as_the_first_data_byte() {
        // pack_payload((0x1B, 0x85), 1, b'\x01')
        assert_eq!(
            encode(Command::with_sub(0x1B, 0x85), 1, &[1]).unwrap(),
            [0xAA, 0x1B, 0x01, 0x02, 0x85, 0x01, 0xA4]
        );
    }

    #[test]
    fn checksum_wraps() {
        assert_eq!(checksum(&[0xFF, 0x02]), 0x01);
    }

    #[test]
    fn refuses_oversized_data() {
        assert!(encode(Command::new(0x67), 0, &[b'x'; MAX_DATA]).is_ok());
        assert!(matches!(
            encode(Command::with_sub(0x1C, 0x82), 0, &[b'x'; MAX_DATA]),
            Err(Error::InvalidArgument(_))
        ));
    }

    #[test]
    fn reads_an_ack() {
        // pack_response(0x11, 1, True, b'\x01')
        let wire = [0xAA, 0xFF, 0x01, 0x03, b'A', 0x11, 0x01, 0x56];
        assert_eq!(encode_reply(1, true, 0x11, &[1]).unwrap(), wire);
        assert_eq!(
            read(&wire).unwrap(),
            Reply {
                display_id: 1,
                ack: true,
                command: 0x11,
                data: vec![1],
            }
        );
    }

    #[test]
    fn reads_a_nak() {
        let wire = encode_reply(0, false, 0x14, &[0x01]).unwrap();
        let reply = read(&wire).unwrap();
        assert!(!reply.ack);
        assert_eq!(reply.data, [0x01]);
    }

    #[test]
    fn rejects_a_bad_checksum() {
        let mut wire = encode_reply(0, true, 0x11, &[1]).unwrap();
        *wire.last_mut().unwrap() ^= 0xFF;
        assert!(matches!(read(&wire), Err(Error::UnexpectedReply(_))));
    }

    #[test]
    fn rejects_an_unknown_ack_byte() {
        let mut wire = encode_reply(0, true, 0x11, &[1]).unwrap();
        wire[4] = b'X';
        let n = wire.len();
        wire[n - 1] = checksum(&wire[1..n - 1]);
        assert!(matches!(read(&wire), Err(Error::UnexpectedReply(_))));
    }

    #[test]
    fn rejects_a_request_echo() {
        // A loopback or a miswired cable reads our own request back.
        let wire = encode(Command::new(0x11), 0, &[]).unwrap();
        assert!(matches!(read(&wire), Err(Error::UnexpectedReply(_))));
    }

    #[test]
    fn skips_leading_noise() {
        let mut wire = vec![0x00, 0x13, 0x37];
        wire.extend(encode_reply(0, true, 0x11, &[1]).unwrap());
        assert_eq!(read(&wire).unwrap().data, [1]);
    }

    #[test]
    fn gives_up_on_endless_noise() {
        let wire = vec![0x00; MAX_LEADING_NOISE + 1];
        assert!(matches!(read(&wire), Err(Error::UnexpectedReply(_))));
    }

    #[test]
    fn truncated_reply_times_out() {
        let wire = encode_reply(0, true, 0x11, &[1]).unwrap();
        assert!(matches!(read(&wire[..5]), Err(Error::Timeout)));
    }

    #[test]
    fn hex_dump() {
        assert_eq!(hex(&[0xAA, 0x11, 0x00]), "aa:11:00");
        assert_eq!(hex(&[]), "");
    }
}
