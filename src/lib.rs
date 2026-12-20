#![doc = include_str!("../README.md")]
// Every fallible function returns `protocol::Error`, documented once
// there; repeating it on every command would add nothing.
#![allow(clippy::missing_errors_doc)]

pub mod commands;
pub mod diagnostics;
pub mod display;
pub mod exlink;
pub mod protocol;
pub mod schedule;
pub mod settings;
pub mod signage;
pub mod transport;
pub mod types;

/// This crate's version, for reporting which protocol code a caller
/// runs (for example in crash reports).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use display::Display;
pub use exlink::ExLink;
pub use protocol::{Error, Result};
#[cfg(all(unix, feature = "serial"))]
pub use transport::SerialTransport;
pub use transport::{MockTransport, Target, Transport};
pub use types::{
    ColorTone, DateTime, EnergySaving, ErrorStatus, InputSource, MdcConnection, ModelNumber,
    MuteState, NetworkConfig, NetworkMode, PictureAspect, PictureMode, PowerState, RemoteKey,
    ResetTarget, SoundMode, StandbyMode, Status,
};
