use std::collections::VecDeque;
use std::time::Duration;

use super::Transport;
use crate::protocol::{self, Command, Error, ReadExact, Result};

/// A scripted display, for tests that have no hardware.
///
/// Each expectation pairs the exact request frame the code under test
/// must send with the bytes the "display" answers. Requests must arrive
/// in script order: a different request panics with both frames in hex,
/// so a test fails at the first wrong byte. A request after the script
/// has run out panics too. An expectation with no reply leaves the line
/// silent, which the caller sees as [`Error::Timeout`].
///
/// ```
/// use samsung_rs::{Display, PowerState, protocol::Command, transport::MockTransport};
///
/// let mock = MockTransport::new()
///     .expect_ack(Command::new(0x11), 0, &[], &[0x01]);
/// let mut display = Display::new(mock);
/// assert_eq!(display.power().unwrap(), PowerState::On);
/// display.into_transport().assert_done();
/// ```
#[derive(Debug, Default)]
pub struct MockTransport {
    script: VecDeque<(Vec<u8>, Option<Vec<u8>>)>,
    pending: VecDeque<u8>,
    sent: Vec<Vec<u8>>,
    reopens: usize,
    timeout: Duration,
}

impl MockTransport {
    /// An empty script.
    #[must_use]
    pub fn new() -> Self {
        Self {
            timeout: Duration::from_millis(10),
            ..Self::default()
        }
    }

    /// Expect exactly `request` and answer with `reply` (`None`: stay
    /// silent). Both are raw bytes, for tests of framing edge cases.
    #[must_use]
    pub fn expect_raw(mut self, request: &[u8], reply: Option<&[u8]>) -> Self {
        self.script
            .push_back((request.to_vec(), reply.map(<[u8]>::to_vec)));
        self
    }

    /// Expect `command` to `display_id` with `data` (empty for a get) and
    /// acknowledge it with `reply`. The subcommand is echoed in front of
    /// `reply` automatically, as a display does.
    ///
    /// # Panics
    ///
    /// If the request or reply is too long for one frame.
    #[must_use]
    pub fn expect_ack(self, command: Command, display_id: u8, data: &[u8], reply: &[u8]) -> Self {
        let request = protocol::encode(command, display_id, data).expect("request fits a frame");
        let mut body: Vec<u8> = command.subcode.into_iter().collect();
        body.extend_from_slice(reply);
        let reply = protocol::encode_reply(display_id, true, command.code, &body)
            .expect("reply fits a frame");
        self.expect_raw(&request, Some(&reply))
    }

    /// Expect `command` to `display_id` with `data` and refuse it with
    /// error `code`.
    ///
    /// # Panics
    ///
    /// If the request is too long for one frame.
    #[must_use]
    pub fn expect_nak(self, command: Command, display_id: u8, data: &[u8], code: u8) -> Self {
        let request = protocol::encode(command, display_id, data).expect("request fits a frame");
        let reply =
            protocol::encode_reply(display_id, false, command.code, &[code]).expect("short reply");
        self.expect_raw(&request, Some(&reply))
    }

    /// Expect `command` to `display_id` with `data` and never answer.
    ///
    /// # Panics
    ///
    /// If the request is too long for one frame.
    #[must_use]
    pub fn expect_silence(self, command: Command, display_id: u8, data: &[u8]) -> Self {
        let request = protocol::encode(command, display_id, data).expect("request fits a frame");
        self.expect_raw(&request, None)
    }

    /// Every frame sent so far, in order.
    #[must_use]
    pub fn sent(&self) -> &[Vec<u8>] {
        &self.sent
    }

    /// How many times the connection was reopened.
    #[must_use]
    pub fn reopens(&self) -> usize {
        self.reopens
    }

    /// Whether every scripted request has been sent.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.script.is_empty()
    }

    /// Panic unless every scripted request has been sent.
    ///
    /// # Panics
    ///
    /// When requests are still expected.
    pub fn assert_done(&self) {
        let left: Vec<String> = self.script.iter().map(|(r, _)| protocol::hex(r)).collect();
        assert!(left.is_empty(), "requests never sent: {left:?}");
    }
}

impl ReadExact for MockTransport {
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
        if self.pending.len() < buf.len() {
            self.pending.clear();
            return Err(Error::Timeout);
        }
        for b in buf.iter_mut() {
            *b = self.pending.pop_front().expect("length checked");
        }
        Ok(())
    }
}

impl Transport for MockTransport {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        self.pending.clear();
        self.sent.push(data.to_vec());
        let Some((want, reply)) = self.script.pop_front() else {
            panic!("unscripted request {}", protocol::hex(data));
        };
        assert_eq!(
            protocol::hex(data),
            protocol::hex(&want),
            "unexpected request (left: sent, right: scripted)"
        );
        self.pending.extend(reply.into_iter().flatten());
        Ok(())
    }

    fn reopen(&mut self) -> Result<()> {
        self.pending.clear();
        self.reopens += 1;
        Ok(())
    }

    fn timeout(&self) -> Duration {
        self.timeout
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replays_the_script() {
        let mut mock = MockTransport::new().expect_ack(Command::with_sub(0x1B, 0x85), 1, &[], &[1]);
        mock.send(&[0xAA, 0x1B, 0x01, 0x01, 0x85, 0xA2]).unwrap();
        let reply = protocol::read_reply(&mut mock).unwrap();
        assert_eq!(reply.data, [0x85, 0x01]);
        assert!(mock.is_done());
    }

    #[test]
    #[should_panic(expected = "unexpected request")]
    fn panics_on_the_wrong_request() {
        let mut mock = MockTransport::new().expect_silence(Command::new(0x11), 0, &[]);
        let _ = mock.send(&[0xAA, 0x12, 0x00, 0x00, 0x12]);
    }

    #[test]
    #[should_panic(expected = "unscripted request")]
    fn panics_past_the_script() {
        let _ = MockTransport::new().send(&[0xAA]);
    }

    #[test]
    fn silence_times_out() {
        let mut mock = MockTransport::new().expect_silence(Command::new(0x11), 0, &[]);
        mock.send(&protocol::encode(Command::new(0x11), 0, &[]).unwrap())
            .unwrap();
        assert!(matches!(
            protocol::read_reply(&mut mock),
            Err(Error::Timeout)
        ));
    }
}
