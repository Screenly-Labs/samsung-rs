//! Synchronous transports for MDC.
//!
//! [`Display`](crate::Display) talks to anything that implements
//! [`Transport`]. This crate ships the RS-232C transport
//! ([`SerialTransport`], Unix only) and a scripted [`MockTransport`] for
//! tests. MDC over Ethernet (TCP port 1515, optionally TLS with a PIN)
//! uses the same frames, so it can be added later as another
//! implementation of [`Transport`] and another [`Target`] variant
//! without touching the command layer.

use std::path::PathBuf;
use std::time::Duration;
#[cfg(all(unix, feature = "serial"))]
use std::time::Instant;

use crate::protocol::{Error, ReadExact, Result};

mod mock;
#[cfg(all(unix, feature = "serial"))]
mod serial;

pub use mock::MockTransport;
#[cfg(all(unix, feature = "serial"))]
pub use serial::SerialTransport;

/// Baud rate of the display's RS-232C port (9600 8N1, no flow control).
pub const BAUD_RATE: u32 = 9600;
/// How long to wait for a reply. python-samsung-mdc's default.
pub const DEFAULT_REPLY_TIMEOUT: Duration = Duration::from_secs(5);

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

#[cfg(all(unix, feature = "serial"))]
fn remaining(deadline: Instant) -> Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or(Error::Timeout)
}

/// Where a display is reached.
///
/// Non-exhaustive: an Ethernet variant is expected to join it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    /// Path to a serial device (`/dev/ttyS0`, `/dev/ttyUSB0`, ...).
    Serial(PathBuf),
}

impl Target {
    /// Parse a target. A path is a serial port. `tcp://...` is reserved
    /// for MDC over Ethernet, which this release does not implement, and
    /// is refused with [`Error::TransportUnavailable`].
    pub fn parse(value: &str) -> Result<Self> {
        let value = value.trim();
        if value.starts_with("tcp://") {
            return Err(Error::TransportUnavailable("tcp"));
        }
        if value.is_empty() {
            return Err(Error::InvalidArgument("empty target".into()));
        }
        Ok(Target::Serial(PathBuf::from(value)))
    }

    /// Open a transport to this target.
    pub fn open(&self, timeout: Duration) -> Result<Box<dyn Transport>> {
        match self {
            #[cfg(all(unix, feature = "serial"))]
            Self::Serial(path) => Ok(Box::new(SerialTransport::open(path, timeout)?)),
            #[cfg(not(all(unix, feature = "serial")))]
            Self::Serial(_) => {
                let _ = timeout;
                Err(Error::TransportUnavailable("serial"))
            }
        }
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Serial(path) => write!(f, "{}", path.display()),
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
        assert!(matches!(
            Target::parse("tcp://192.0.2.10"),
            Err(Error::TransportUnavailable("tcp"))
        ));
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
}
