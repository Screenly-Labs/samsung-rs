use std::io;
use std::os::fd::{AsFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::{Mode, OFlags, open};
use rustix::termios::{
    ControlModes, OptionalActions, QueueSelector, tcflush, tcgetattr, tcsetattr,
};

use super::{BAUD_RATE, Transport, remaining};
use crate::protocol::{Error, ReadExact, Result};

/// A serial port (`/dev/ttyS0`, `/dev/ttyAMA0`, a USB adapter...).
pub struct SerialTransport {
    path: PathBuf,
    fd: OwnedFd,
    timeout: Duration,
}

impl SerialTransport {
    /// Open `path` at 9600 8N1, raw, without flow control.
    pub fn open(path: impl AsRef<Path>, timeout: Duration) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let fd = open_serial(&path)?;
        Ok(Self { path, fd, timeout })
    }

    #[must_use]
    /// The serial device path used for this connection.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn open_serial(path: &Path) -> Result<OwnedFd> {
    let fd = open(
        path,
        OFlags::RDWR | OFlags::NOCTTY | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| Error::Io(io::Error::from(e)))?;
    let mut tio = tcgetattr(&fd).map_err(|e| Error::Io(io::Error::from(e)))?;
    tio.make_raw();
    tio.control_modes &= !(ControlModes::CSIZE
        | ControlModes::PARENB
        | ControlModes::CSTOPB
        | ControlModes::CRTSCTS);
    tio.control_modes |= ControlModes::CS8 | ControlModes::CREAD | ControlModes::CLOCAL;
    tio.input_modes &= !(rustix::termios::InputModes::IXON
        | rustix::termios::InputModes::IXOFF
        | rustix::termios::InputModes::IXANY);
    tio.set_speed(BAUD_RATE)
        .map_err(|e| Error::Io(io::Error::from(e)))?;
    tcsetattr(&fd, OptionalActions::Now, &tio).map_err(|e| Error::Io(io::Error::from(e)))?;
    tcflush(&fd, QueueSelector::IOFlush).map_err(|e| Error::Io(io::Error::from(e)))?;
    Ok(fd)
}

fn wait_readable(fd: impl AsFd, timeout: Duration) -> Result<bool> {
    let ts = Timespec::try_from(timeout).map_err(|_| Error::Timeout)?;
    let mut fds = [PollFd::new(&fd, PollFlags::IN)];
    match poll(&mut fds, Some(&ts)) {
        Ok(n) => Ok(n > 0),
        Err(rustix::io::Errno::INTR) => Ok(false),
        Err(e) => Err(Error::Io(io::Error::from(e))),
    }
}

impl ReadExact for SerialTransport {
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
        let deadline = Instant::now() + self.timeout;
        let mut filled = 0;
        while filled < buf.len() {
            if !wait_readable(&self.fd, remaining(deadline)?)? {
                continue;
            }
            match rustix::io::read(&self.fd, &mut buf[filled..]) {
                Ok(0) => return Err(Error::Io(io::ErrorKind::UnexpectedEof.into())),
                Ok(n) => filled += n,
                Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR) => {}
                Err(e) => return Err(Error::Io(io::Error::from(e))),
            }
        }
        Ok(())
    }
}

impl Transport for SerialTransport {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        tcflush(&self.fd, QueueSelector::IFlush).map_err(|e| Error::Io(io::Error::from(e)))?;
        let deadline = Instant::now() + self.timeout;
        let mut sent = 0;
        while sent < data.len() {
            remaining(deadline)?;
            match rustix::io::write(&self.fd, &data[sent..]) {
                Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero).into()),
                Ok(n) => sent += n,
                Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR) => {
                    let ts =
                        Timespec::try_from(remaining(deadline)?).map_err(|_| Error::Timeout)?;
                    let mut fds = [PollFd::new(&self.fd, PollFlags::OUT)];
                    poll(&mut fds, Some(&ts)).map_err(|e| Error::Io(io::Error::from(e)))?;
                }
                Err(e) => return Err(Error::Io(io::Error::from(e))),
            }
        }
        Ok(())
    }

    fn reopen(&mut self) -> Result<()> {
        self.fd = open_serial(&self.path)?;
        Ok(())
    }

    fn timeout(&self) -> Duration {
        self.timeout
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }
}
