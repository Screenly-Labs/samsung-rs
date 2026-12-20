//! Synchronous transports for MDC.
//!
//! [`Display`](crate::Display) talks to anything that implements
//! [`Transport`]. This crate ships the RS-232C transport
//! ([`SerialTransport`], Unix only, feature `serial`), MDC over Ethernet
//! ([`TcpTransport`], TCP port 1515, feature `tcp`, with TLS and PIN
//! authentication under feature `tls`), and a scripted
//! [`MockTransport`] for tests.

use std::path::PathBuf;
use std::time::Duration;
#[cfg(any(all(unix, feature = "serial"), feature = "tcp"))]
use std::time::Instant;

use crate::protocol::{Error, ReadExact, Result};

mod mock;
#[cfg(all(unix, feature = "serial"))]
mod serial;
#[cfg(feature = "tcp")]
mod tcp;

pub use mock::MockTransport;
#[cfg(all(unix, feature = "serial"))]
pub use serial::SerialTransport;
#[cfg(feature = "tcp")]
pub use tcp::{TLS_BANNER, TcpTransport};

/// Baud rate of the display's RS-232C port (9600 8N1, no flow control).
pub const BAUD_RATE: u32 = 9600;
/// How long to wait for a reply. python-samsung-mdc's default.
pub const DEFAULT_REPLY_TIMEOUT: Duration = Duration::from_secs(5);
/// The display's MDC port on Ethernet.
pub const LAN_PORT: u16 = 1515;
/// Upper bound on name resolution and on the TCP connect, each.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// A connection to a display.
pub trait Transport: ReadExact + Send {
    /// Discard anything unread, then write `data` in full. Flushing the
    /// input first means a late reply to an earlier command cannot be
    /// read as the answer to this one.
    fn send(&mut self, data: &[u8]) -> Result<()>;
    /// Close and open the connection again, to resynchronise after a
    /// protocol error.
    fn reopen(&mut self) -> Result<()>;
    /// The reply timeout.
    fn timeout(&self) -> Duration;
    /// Change the reply timeout.
    fn set_timeout(&mut self, timeout: Duration);
}

impl<T: Transport + ?Sized> ReadExact for Box<T> {
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
        (**self).read_exact_timeout(buf)
    }
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        (**self).send(data)
    }
    fn reopen(&mut self) -> Result<()> {
        (**self).reopen()
    }
    fn timeout(&self) -> Duration {
        (**self).timeout()
    }
    fn set_timeout(&mut self, timeout: Duration) {
        (**self).set_timeout(timeout);
    }
}

#[cfg(any(all(unix, feature = "serial"), feature = "tcp"))]
fn remaining(deadline: Instant) -> Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or(Error::Timeout)
}

/// Where a display is reached.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// Path to a serial device (`/dev/ttyS0`, `/dev/ttyUSB0`, ...).
    Serial(PathBuf),
    /// MDC over Ethernet.
    Lan {
        /// `host[:port]`; the port defaults to [`LAN_PORT`].
        address: String,
        /// The MDC PIN, for displays with "Secured Protocol" on. `Some`
        /// connects with TLS.
        pin: Option<String>,
    },
}

impl std::fmt::Debug for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Serial(path) => f.debug_tuple("Serial").field(path).finish(),
            Self::Lan { address, pin } => f
                .debug_struct("Lan")
                .field("address", address)
                .field("pin", &pin.as_ref().map(|_| "****"))
                .finish(),
        }
    }
}

impl Target {
    /// Parse a target. `tcp://host[:port]` is MDC over Ethernet, and
    /// `tcp://PIN@host[:port]` the same with TLS and PIN authentication.
    /// Anything else is a serial port path.
    pub fn parse(value: &str) -> Result<Self> {
        let value = value.trim();
        if let Some(rest) = value.strip_prefix("tcp://") {
            let rest = rest.trim_end_matches('/');
            let (pin, address) = match rest.rsplit_once('@') {
                Some((pin, address)) => (Some(pin.to_string()), address),
                None => (None, rest),
            };
            if address.is_empty() {
                return Err(Error::InvalidArgument(format!("no host in {value:?}")));
            }
            return Ok(Target::Lan {
                address: address.to_string(),
                pin,
            });
        }
        if value.is_empty() {
            return Err(Error::InvalidArgument("empty target".into()));
        }
        Ok(Target::Serial(PathBuf::from(value)))
    }

    /// Open a transport to this target.
    pub fn open(&self, timeout: Duration) -> Result<Box<dyn Transport>> {
        #[cfg(not(any(all(unix, feature = "serial"), feature = "tcp")))]
        let _ = timeout;
        match self {
            #[cfg(all(unix, feature = "serial"))]
            Self::Serial(path) => Ok(Box::new(SerialTransport::open(path, timeout)?)),
            #[cfg(not(all(unix, feature = "serial")))]
            Self::Serial(_) => Err(Error::TransportUnavailable("serial")),
            #[cfg(feature = "tcp")]
            Self::Lan { address, pin: None } => {
                Ok(Box::new(TcpTransport::connect(address, timeout)?))
            }
            #[cfg(feature = "tls")]
            Self::Lan {
                address,
                pin: Some(pin),
            } => Ok(Box::new(TcpTransport::connect_tls(address, pin, timeout)?)),
            #[cfg(all(feature = "tcp", not(feature = "tls")))]
            Self::Lan { pin: Some(_), .. } => Err(Error::TransportUnavailable("tls")),
            #[cfg(not(feature = "tcp"))]
            Self::Lan { .. } => Err(Error::TransportUnavailable("tcp")),
        }
    }
}

/// Formats the target back into the string [`Target::parse`] reads,
/// with the PIN masked.
impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Serial(path) => write!(f, "{}", path.display()),
            Target::Lan { address, pin: None } => write!(f, "tcp://{address}"),
            Target::Lan { address, .. } => write!(f, "tcp://****@{address}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_targets() {
        assert_eq!(
            Target::parse(" /dev/ttyUSB0 ").unwrap(),
            Target::Serial(PathBuf::from("/dev/ttyUSB0"))
        );
        assert_eq!(
            Target::parse("tcp://192.0.2.10/").unwrap(),
            Target::Lan {
                address: "192.0.2.10".into(),
                pin: None
            }
        );
        let secured = Target::parse("tcp://0000@display.example:1515").unwrap();
        assert_eq!(
            secured,
            Target::Lan {
                address: "display.example:1515".into(),
                pin: Some("0000".into())
            }
        );
        assert_eq!(secured.to_string(), "tcp://****@display.example:1515");
        assert!(!format!("{secured:?}").contains("0000"));
        assert!(Target::parse("tcp://").is_err());
        assert!(Target::parse("tcp://1234@").is_err());
        assert!(Target::parse("").is_err());
        assert_eq!(
            Target::parse("/dev/ttyS0").unwrap().to_string(),
            "/dev/ttyS0"
        );
    }

    #[cfg(not(all(unix, feature = "serial")))]
    #[test]
    fn serial_is_unavailable_without_the_feature() {
        assert!(matches!(
            Target::parse("/dev/ttyS0")
                .unwrap()
                .open(DEFAULT_REPLY_TIMEOUT),
            Err(Error::TransportUnavailable("serial"))
        ));
    }

    #[cfg(not(feature = "tcp"))]
    #[test]
    fn tcp_is_unavailable_without_the_feature() {
        assert!(matches!(
            Target::parse("tcp://192.0.2.10")
                .unwrap()
                .open(DEFAULT_REPLY_TIMEOUT),
            Err(Error::TransportUnavailable("tcp"))
        ));
    }

    #[cfg(all(feature = "tcp", not(feature = "tls")))]
    #[test]
    fn tls_is_unavailable_without_the_feature() {
        assert!(matches!(
            Target::parse("tcp://0000@192.0.2.10")
                .unwrap()
                .open(DEFAULT_REPLY_TIMEOUT),
            Err(Error::TransportUnavailable("tls"))
        ));
    }
}
