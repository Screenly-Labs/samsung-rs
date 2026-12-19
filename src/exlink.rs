//! EX-Link: RS-232 control of Samsung consumer TVs.
//!
//! EX-Link is a different, much smaller protocol than MDC. It is
//! write-only: every request carries a command and a value, and the TV
//! answers with a bare acknowledgement, so the TV's state cannot be read
//! back. Samsung documented it for integrators in
//! "Samsung Ex-Link RS-232 Control" v1.4 and in per-model-year
//! spreadsheets; see `docs/sources.md` for every source and which
//! commands each confirms.
//!
//! A request is seven bytes:
//!
//! ```text
//! 0x08 0x22 <cmd1> <cmd2> <cmd3> <value> <checksum>
//! ```
//!
//! `checksum` makes the sum of all seven bytes zero modulo 256. The TV
//! answers `03 0C F1` to accept a command and `03 0C FF` to refuse it.
//!
//! The port is the TV's `EX-LINK` / `RS-232C (SERVICE)` 3.5 mm jack (or a
//! DE-9 on some older sets) at 9600 baud, 8N1, so the same
//! [`Transport`] as MDC is used. On most sets EX-Link must first be
//! enabled in the service menu, and USB-only sets need Samsung's own
//! USB-to-serial dongle.

use std::fmt;

use crate::protocol::{Error, Result, hex, unexpected};
use crate::transport::Transport;

/// First two bytes of every request.
pub const HEADER: [u8; 2] = [0x08, 0x22];
/// The TV accepted the command.
pub const ACK: [u8; 3] = [0x03, 0x0C, 0xF1];
/// The TV refused the command.
pub const NAK: [u8; 3] = [0x03, 0x0C, 0xFF];
/// A status query result follows (10 more bytes).
pub const QUERY_DATA: [u8; 3] = [0x03, 0x0C, 0xF5];

/// One EX-Link command: three command bytes and a value byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExLinkCommand {
    /// The three command bytes.
    pub code: [u8; 3],
    /// The value byte.
    pub value: u8,
}

impl ExLinkCommand {
    /// A command from its four bytes.
    #[must_use]
    pub const fn new(cmd1: u8, cmd2: u8, cmd3: u8, value: u8) -> Self {
        Self {
            code: [cmd1, cmd2, cmd3],
            value,
        }
    }

    /// The same command with another value (e.g. a volume level).
    #[must_use]
    pub const fn with_value(self, value: u8) -> Self {
        Self {
            code: self.code,
            value,
        }
    }

    /// The seven-byte request frame.
    #[must_use]
    pub fn encode(self) -> [u8; 7] {
        let [c1, c2, c3] = self.code;
        let mut frame = [HEADER[0], HEADER[1], c1, c2, c3, self.value, 0];
        frame[6] = checksum(&frame[..6]);
        frame
    }
}

impl fmt::Display for ExLinkCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [c1, c2, c3] = self.code;
        write!(f, "{c1:02X} {c2:02X} {c3:02X} {:02X}", self.value)
    }
}

/// The byte that makes `bytes` plus itself sum to zero modulo 256.
#[must_use]
pub fn checksum(bytes: &[u8]) -> u8 {
    bytes
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b))
        .wrapping_neg()
}

/// Commands that the 2009–2019 Samsung command workbook (v1.9), the
/// EX-Link v1.4 deck, Samsung US's Consumer RS232 Control worksheet and
/// the open-source implementations agree on. See `docs/sources.md`.
pub mod commands {
    use super::ExLinkCommand;

    /// Toggle power.
    pub const POWER_TOGGLE: ExLinkCommand = ExLinkCommand::new(0x00, 0x00, 0x00, 0x00);
    /// Power off.
    pub const POWER_OFF: ExLinkCommand = ExLinkCommand::new(0x00, 0x00, 0x00, 0x01);
    /// Power on. Several open-source tables send this with checksum
    /// `0xD6` (the power toggle's); the correct one is `0xD4`.
    pub const POWER_ON: ExLinkCommand = ExLinkCommand::new(0x00, 0x00, 0x00, 0x02);
    /// Set the volume; the value is the level 0-100.
    pub const VOLUME: ExLinkCommand = ExLinkCommand::new(0x01, 0x00, 0x00, 0x00);
    /// One volume step up.
    pub const VOLUME_UP: ExLinkCommand = ExLinkCommand::new(0x01, 0x00, 0x01, 0x00);
    /// One volume step down.
    pub const VOLUME_DOWN: ExLinkCommand = ExLinkCommand::new(0x01, 0x00, 0x02, 0x00);
    /// Toggle mute. There is no absolute mute; query it first.
    pub const MUTE_TOGGLE: ExLinkCommand = ExLinkCommand::new(0x02, 0x00, 0x00, 0x00);
    /// One channel up.
    pub const CHANNEL_UP: ExLinkCommand = ExLinkCommand::new(0x03, 0x00, 0x01, 0x00);
    /// One channel down (2009 on; the 2008 sheet sends value `0x01`).
    pub const CHANNEL_DOWN: ExLinkCommand = ExLinkCommand::new(0x03, 0x00, 0x02, 0x00);
    /// Press a remote key; the value is the key code.
    pub const KEY: ExLinkCommand = ExLinkCommand::new(0x0D, 0x00, 0x00, 0x00);
    /// Picture size (2009 on); the value selects the size.
    pub const PICTURE_SIZE: ExLinkCommand = ExLinkCommand::new(0x0B, 0x0A, 0x01, 0x00);
}

/// Input sources (`0A 00 <kind> <index>`), stable from 2009 to 2019.
/// The 2006 sheet numbers inputs differently and is not supported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExLinkInput {
    /// TV tuner.
    Tv,
    /// Composite AV 1-3.
    Av(u8),
    /// S-Video 1-3.
    SVideo(u8),
    /// Component 1-3.
    Component(u8),
    /// PC (VGA) 1-3.
    Pc(u8),
    /// HDMI 1-4.
    Hdmi(u8),
    /// DVI 1-3.
    Dvi(u8),
}

impl ExLinkInput {
    /// The command selecting this input.
    pub fn command(self) -> Result<ExLinkCommand> {
        let (kind, n, max) = match self {
            Self::Tv => return Ok(ExLinkCommand::new(0x0A, 0x00, 0x00, 0x00)),
            Self::Av(n) => (0x01, n, 3),
            Self::SVideo(n) => (0x02, n, 3),
            Self::Component(n) => (0x03, n, 3),
            Self::Pc(n) => (0x04, n, 3),
            Self::Hdmi(n) => (0x05, n, 4),
            Self::Dvi(n) => (0x06, n, 3),
        };
        if !(1..=max).contains(&n) {
            return Err(Error::InvalidArgument(format!("{self} not in 1..={max}")));
        }
        Ok(ExLinkCommand::new(0x0A, 0x00, kind, n - 1))
    }

    /// Parse `tv`, `hdmi1`, `av2`, `s_video1`, `component1`, `pc1`, `dvi1`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase().replace(['-', '_'], "");
        if name == "tv" {
            return Some(Self::Tv);
        }
        let digits = name.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let kind = &name[..name.len() - digits.len()];
        let n: u8 = digits.parse().ok()?;
        let input = match kind {
            "av" => Self::Av(n),
            "svideo" => Self::SVideo(n),
            "component" => Self::Component(n),
            "pc" => Self::Pc(n),
            "hdmi" => Self::Hdmi(n),
            "dvi" => Self::Dvi(n),
            _ => return None,
        };
        input.command().ok().map(|_| input)
    }
}

impl fmt::Display for ExLinkInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tv => f.write_str("tv"),
            Self::Av(n) => write!(f, "av{n}"),
            Self::SVideo(n) => write!(f, "s_video{n}"),
            Self::Component(n) => write!(f, "component{n}"),
            Self::Pc(n) => write!(f, "pc{n}"),
            Self::Hdmi(n) => write!(f, "hdmi{n}"),
            Self::Dvi(n) => write!(f, "dvi{n}"),
        }
    }
}

/// Remote key codes (`0D 00 00 <key>`) on which Samsung's worksheet and
/// command workbook, and the community spreadsheet, agree. Keys whose
/// code differs between sources (for example ENTER: `0x68` on older
/// sets, `0x2E` in the 2019 tables) are not named; send them with
/// [`ExLink::press_key_code`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum ExLinkKey {
    Source,
    Power,
    Sleep,
    Digit(u8),
    VolumeUp,
    VolumeDown,
    Mute,
    ChannelDown,
    ChannelUp,
    PreviousChannel,
    Green,
    Yellow,
    Blue,
    Red,
    Menu,
    Tv,
    Info,
    Minus,
    Caption,
    Exit,
    Tools,
    Guide,
    Return,
    Subtitle,
    Stop,
    Play,
    Record,
    Pause,
    Up,
    Down,
    Right,
    Left,
    ChannelList,
    Home,
    SmartHub,
    Hdmi,
}

impl ExLinkKey {
    /// Every named key except the digits.
    pub const NAMED: &'static [Self] = &[
        Self::Source,
        Self::Power,
        Self::Sleep,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Mute,
        Self::ChannelDown,
        Self::ChannelUp,
        Self::PreviousChannel,
        Self::Green,
        Self::Yellow,
        Self::Blue,
        Self::Red,
        Self::Menu,
        Self::Tv,
        Self::Info,
        Self::Minus,
        Self::Caption,
        Self::Exit,
        Self::Tools,
        Self::Guide,
        Self::Return,
        Self::Subtitle,
        Self::Stop,
        Self::Play,
        Self::Record,
        Self::Pause,
        Self::Up,
        Self::Down,
        Self::Right,
        Self::Left,
        Self::ChannelList,
        Self::Home,
        Self::SmartHub,
        Self::Hdmi,
    ];

    /// The key code, or `None` for a digit outside 0-9.
    #[must_use]
    pub const fn code(self) -> Option<u8> {
        Some(match self {
            Self::Source => 0x01,
            Self::Power => 0x02,
            Self::Sleep => 0x03,
            Self::Digit(d) => match d {
                0 => 0x11,
                1..=3 => 0x03 + d,
                4..=6 => 0x04 + d,
                7..=9 => 0x05 + d,
                _ => return None,
            },
            Self::VolumeUp => 0x07,
            Self::VolumeDown => 0x0B,
            Self::Mute => 0x0F,
            Self::ChannelDown => 0x10,
            Self::ChannelUp => 0x12,
            Self::PreviousChannel => 0x13,
            Self::Green => 0x14,
            Self::Yellow => 0x15,
            Self::Blue => 0x16,
            Self::Red => 0x6C,
            Self::Menu => 0x1A,
            Self::Tv => 0x1B,
            Self::Info => 0x1F,
            Self::Minus => 0x23,
            Self::Caption => 0x25,
            Self::Exit => 0x2D,
            Self::Tools => 0x4B,
            Self::Guide => 0x4F,
            Self::Return => 0x58,
            Self::Subtitle => 0x59,
            Self::Stop => 0x46,
            Self::Play => 0x47,
            Self::Record => 0x49,
            Self::Pause => 0x4A,
            Self::Up => 0x60,
            Self::Down => 0x61,
            Self::Right => 0x62,
            Self::Left => 0x65,
            Self::ChannelList => 0x6B,
            Self::Home => 0x76,
            Self::SmartHub => 0x79,
            Self::Hdmi => 0x8B,
        })
    }

    /// A lower-case label.
    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Digit(d) => d.to_string(),
            other => {
                let debug = format!("{other:?}");
                let mut out = String::new();
                for (i, c) in debug.chars().enumerate() {
                    if c.is_ascii_uppercase() && i > 0 {
                        out.push('_');
                    }
                    out.push(c.to_ascii_lowercase());
                }
                out
            }
        }
    }

    /// Look a key up by [`name`](Self::name) (`"menu"`, `"volume_up"`, `"5"`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase().replace('-', "_");
        if let Ok(d) = name.parse::<u8>() {
            return (d <= 9).then_some(Self::Digit(d));
        }
        Self::NAMED.iter().copied().find(|k| k.name() == name)
    }
}

/// Power state from a status query (2011 on).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExLinkPower {
    /// Fully off (`0x00`, seen on a 2022 Frame).
    FullOff,
    /// Standby (`0x04`).
    Standby,
    /// On (`0x05`).
    On,
    /// Off (`0x08`).
    Off,
    /// A value no source names.
    Other(u8),
}

impl ExLinkPower {
    /// Decode the reply value.
    #[must_use]
    pub const fn from_value(value: u8) -> Self {
        match value {
            0x00 => Self::FullOff,
            0x04 => Self::Standby,
            0x05 => Self::On,
            0x08 => Self::Off,
            other => Self::Other(other),
        }
    }
}

/// The answer to a status query (`F0 <category> 00 00`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryReply {
    /// The category the TV answered for.
    pub category: u8,
    /// The value. Its numbering does not always match the set command's.
    pub value: u8,
    /// Two more bytes, whose meaning depends on the category (the channel
    /// number, for example).
    pub extra: [u8; 2],
}

/// Status query categories, from Samsung's 2011+ workbook.
pub mod query {
    /// Power state, see [`ExLinkPower`](super::ExLinkPower).
    pub const POWER: u8 = 0x00;
    /// Volume 0-100.
    pub const VOLUME: u8 = 0x01;
    /// Mute, 1 = muted.
    pub const MUTE: u8 = 0x02;
    /// Channel.
    pub const CHANNEL: u8 = 0x03;
    /// Input source; the values depend on the TV generation.
    pub const SOURCE: u8 = 0x04;
    /// Picture size.
    pub const PICTURE_SIZE: u8 = 0x05;
    /// Picture mode.
    pub const PICTURE_MODE: u8 = 0x07;
    /// Sound mode.
    pub const SOUND_MODE: u8 = 0x08;
}

/// A Samsung consumer TV reached over EX-Link.
///
/// Nothing is retried. Most sets accept commands only; models from 2011
/// on also answer [`query`](Self::query).
pub struct ExLink<T: Transport> {
    transport: T,
    last_command: Option<ExLinkCommand>,
}

impl<T: Transport> ExLink<T> {
    /// Talk to a TV over `transport`.
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            last_command: None,
        }
    }

    /// The last command sent, for reports.
    #[must_use]
    pub fn last_command(&self) -> Option<ExLinkCommand> {
        self.last_command
    }

    /// Give the transport back.
    pub fn into_transport(self) -> T {
        self.transport
    }

    fn write(&mut self, command: ExLinkCommand) -> Result<()> {
        log::trace!("ex-link send {command}");
        self.last_command = Some(command);
        self.transport.send(&command.encode())
    }

    fn read3(&mut self) -> Result<[u8; 3]> {
        let mut reply = [0u8; 3];
        self.transport.read_exact_timeout(&mut reply)?;
        Ok(reply)
    }

    fn nak(command: ExLinkCommand) -> Error {
        Error::Nak {
            command: command.code[0],
            code: 0xFF,
        }
    }

    /// Send `command` and wait for the acknowledgement. A refusal is
    /// [`Error::Nak`] with the first command byte as `command` and
    /// `0xFF` as `code`.
    pub fn send(&mut self, command: ExLinkCommand) -> Result<()> {
        self.write(command)?;
        match self.read3()? {
            ACK => Ok(()),
            NAK => Err(Self::nak(command)),
            other => Err(unexpected(format!("EX-Link reply {}", hex(&other)))),
        }
    }

    /// Ask for a status value (models from 2011 on; a TV that is off
    /// stays silent). The TV acknowledges, then sends `03 0C F5` and a
    /// ten-byte result with its own checksum.
    pub fn query(&mut self, category: u8) -> Result<QueryReply> {
        let command = ExLinkCommand::new(0xF0, category, 0x00, 0x00);
        self.write(command)?;
        let mut marker = self.read3()?;
        if marker == ACK {
            marker = self.read3()?;
        }
        match marker {
            QUERY_DATA => {}
            NAK => return Err(Self::nak(command)),
            other => return Err(unexpected(format!("EX-Link query reply {}", hex(&other)))),
        }
        let mut p = [0u8; 10];
        self.transport.read_exact_timeout(&mut p)?;
        let sum = QUERY_DATA
            .iter()
            .chain(&p[..9])
            .fold(0u8, |acc, &b| acc.wrapping_add(b));
        if p[..2] != [0x08, 0xF0] || p[5] != 0xF1 || p[9] != sum.wrapping_neg() {
            return Err(unexpected(format!("EX-Link query result {}", hex(&p))));
        }
        if p[2] != category {
            return Err(unexpected(format!(
                "EX-Link answer for category {:#04x}, asked {category:#04x}",
                p[2]
            )));
        }
        Ok(QueryReply {
            category,
            value: p[6],
            extra: [p[7], p[8]],
        })
    }

    /// Turn the TV on. Older sets may not accept power-on over EX-Link
    /// from standby.
    pub fn power_on(&mut self) -> Result<()> {
        self.send(commands::POWER_ON)
    }

    /// Turn the TV off.
    pub fn power_off(&mut self) -> Result<()> {
        self.send(commands::POWER_OFF)
    }

    /// Read the power state (2011 on).
    pub fn power(&mut self) -> Result<ExLinkPower> {
        self.query(query::POWER)
            .map(|r| ExLinkPower::from_value(r.value))
    }

    /// Set the volume 0-100.
    pub fn set_volume(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            return Err(Error::InvalidArgument(format!(
                "volume {level} not in 0..=100"
            )));
        }
        self.send(commands::VOLUME.with_value(level))
    }

    /// Read the volume (2011 on).
    pub fn volume(&mut self) -> Result<u8> {
        self.query(query::VOLUME).map(|r| r.value)
    }

    /// Mute or unmute. EX-Link only toggles, so this reads the mute
    /// state first (2011 on) and toggles if it differs.
    pub fn set_mute(&mut self, muted: bool) -> Result<()> {
        if (self.query(query::MUTE)?.value != 0) != muted {
            self.send(commands::MUTE_TOGGLE)?;
        }
        Ok(())
    }

    /// Switch input.
    pub fn set_input(&mut self, input: ExLinkInput) -> Result<()> {
        self.send(input.command()?)
    }

    /// Tune to a channel. `minor` is the sub-channel of a digital
    /// channel ("11-1"); major is 0-16383 alone or 0-1023 with a minor.
    pub fn set_channel(&mut self, major: u16, minor: Option<u16>) -> Result<()> {
        self.send(channel_command(major, minor)?)
    }

    /// Press a remote key.
    pub fn press_key(&mut self, key: ExLinkKey) -> Result<()> {
        let code = key
            .code()
            .ok_or_else(|| Error::InvalidArgument(format!("key {key:?}")))?;
        self.press_key_code(code)
    }

    /// Press a remote key by its raw code.
    pub fn press_key_code(&mut self, code: u8) -> Result<()> {
        self.send(commands::KEY.with_value(code))
    }
}

/// The direct-channel command (`04 ...`), as Samsung's workbook encodes
/// it: a 14-bit channel, or with the top bit of the second byte set, a
/// 10-bit major and 10-bit minor channel.
pub fn channel_command(major: u16, minor: Option<u16>) -> Result<ExLinkCommand> {
    let bits: u32 = match minor {
        None if major < 1 << 14 => u32::from(major),
        Some(minor) if major < 1 << 10 && minor < 1 << 10 => {
            0x80_0000 | (u32::from(major) << 10) | u32::from(minor)
        }
        _ => {
            return Err(Error::InvalidArgument(format!(
                "channel {major}{}",
                minor.map(|m| format!("-{m}")).unwrap_or_default()
            )));
        }
    };
    let [_, c2, c3, value] = bits.to_be_bytes();
    Ok(ExLinkCommand::new(0x04, c2, c3, value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;

    fn tv(script: &[(ExLinkCommand, &[u8])]) -> ExLink<MockTransport> {
        let mut mock = MockTransport::new();
        for (command, reply) in script {
            mock = mock.expect_raw(&command.encode(), Some(reply));
        }
        ExLink::new(mock)
    }

    #[test]
    fn frames_match_the_published_bytes() {
        // Every source's power off, and the corrected power on.
        assert_eq!(
            commands::POWER_OFF.encode(),
            [0x08, 0x22, 0x00, 0x00, 0x00, 0x01, 0xD5]
        );
        assert_eq!(
            commands::POWER_ON.encode(),
            [0x08, 0x22, 0x00, 0x00, 0x00, 0x02, 0xD4]
        );
        assert_eq!(
            commands::POWER_TOGGLE.encode(),
            [0x08, 0x22, 0x00, 0x00, 0x00, 0x00, 0xD6]
        );
        // HDMI 1 (Samsung worksheet, justaddpower).
        assert_eq!(
            ExLinkInput::Hdmi(1).command().unwrap().encode(),
            [0x08, 0x22, 0x0A, 0x00, 0x05, 0x00, 0xC7]
        );
        // Volume up.
        assert_eq!(
            commands::VOLUME_UP.encode(),
            [0x08, 0x22, 0x01, 0x00, 0x01, 0x00, 0xD4]
        );
    }

    #[test]
    fn checksum_zeroes_the_sum() {
        for c in [
            commands::KEY.with_value(0x1A),
            commands::VOLUME.with_value(77),
        ] {
            let sum = c.encode().iter().fold(0u8, |a, &b| a.wrapping_add(b));
            assert_eq!(sum, 0);
        }
    }

    #[test]
    fn channel_encoding_matches_the_workbook() {
        // Examples from Samsung's channel note and the v1.4 deck.
        assert_eq!(
            channel_command(900, None).unwrap().to_string(),
            "04 00 03 84"
        );
        assert_eq!(
            channel_command(11, Some(1)).unwrap().to_string(),
            "04 80 2C 01"
        );
        assert_eq!(
            channel_command(900, Some(10)).unwrap().to_string(),
            "04 8E 10 0A"
        );
        assert_eq!(
            channel_command(4, Some(2)).unwrap().encode(),
            [0x08, 0x22, 0x04, 0x80, 0x10, 0x02, 0x40]
        );
        assert!(channel_command(1 << 14, None).is_err());
        assert!(channel_command(1024, Some(1)).is_err());
    }

    #[test]
    fn inputs() {
        assert_eq!(ExLinkInput::from_name("HDMI4"), Some(ExLinkInput::Hdmi(4)));
        assert_eq!(
            ExLinkInput::from_name("s-video2"),
            Some(ExLinkInput::SVideo(2))
        );
        assert_eq!(ExLinkInput::from_name("tv"), Some(ExLinkInput::Tv));
        assert_eq!(ExLinkInput::from_name("hdmi5"), None);
        assert_eq!(ExLinkInput::from_name("av0"), None);
        assert_eq!(ExLinkInput::from_name("dp1"), None);
        assert_eq!(
            ExLinkInput::Component(2).command().unwrap().to_string(),
            "0A 00 03 01"
        );
        assert_eq!(ExLinkInput::SVideo(3).to_string(), "s_video3");
    }

    #[test]
    fn keys() {
        let codes: Vec<u8> = (0..=9)
            .map(|d| ExLinkKey::Digit(d).code().unwrap())
            .collect();
        assert_eq!(
            codes,
            [0x11, 0x04, 0x05, 0x06, 0x08, 0x09, 0x0A, 0x0C, 0x0D, 0x0E]
        );
        assert_eq!(ExLinkKey::Digit(10).code(), None);
        assert_eq!(ExLinkKey::from_name("volume_up"), Some(ExLinkKey::VolumeUp));
        assert_eq!(ExLinkKey::from_name("smart-hub"), Some(ExLinkKey::SmartHub));
        assert_eq!(ExLinkKey::from_name("7"), Some(ExLinkKey::Digit(7)));
        assert_eq!(ExLinkKey::from_name("enter"), None);
        let mut seen = std::collections::HashSet::new();
        for k in ExLinkKey::NAMED {
            assert!(seen.insert(k.code().unwrap()), "{k:?}");
            assert_eq!(ExLinkKey::from_name(&k.name()), Some(*k));
        }
    }

    #[test]
    fn ack_and_nak() {
        let mut t = tv(&[
            (commands::POWER_ON, &ACK),
            (commands::VOLUME.with_value(30), &NAK),
            (ExLinkInput::Hdmi(2).command().unwrap(), &[0x03, 0x0C, 0x00]),
        ]);
        t.power_on().unwrap();
        assert!(matches!(
            t.set_volume(30),
            Err(Error::Nak {
                command: 0x01,
                code: 0xFF
            })
        ));
        assert!(matches!(
            t.set_input(ExLinkInput::Hdmi(2)),
            Err(Error::UnexpectedReply(_))
        ));
        assert!(matches!(t.set_volume(101), Err(Error::InvalidArgument(_))));
        t.into_transport().assert_done();
    }

    fn query_reply(category: u8, value: u8) -> Vec<u8> {
        let mut out = ACK.to_vec();
        out.extend(QUERY_DATA);
        let mut p = vec![0x08, 0xF0, category, 0x00, 0x00, 0xF1, value, 0x00, 0x00];
        let sum = QUERY_DATA
            .iter()
            .chain(&p)
            .fold(0u8, |a, &b| a.wrapping_add(b));
        p.push(sum.wrapping_neg());
        out.extend(p);
        out
    }

    #[test]
    fn queries() {
        let power = query_reply(query::POWER, 0x05);
        let mute = query_reply(query::MUTE, 0x00);
        let volume = query_reply(query::VOLUME, 0x2A);
        let mut bad = query_reply(query::VOLUME, 0x2A);
        *bad.last_mut().unwrap() ^= 1;
        let q = |c| ExLinkCommand::new(0xF0, c, 0, 0);
        let mut t = tv(&[
            (q(query::POWER), &power),
            (q(query::MUTE), &mute),
            (commands::MUTE_TOGGLE, &ACK),
            (q(query::MUTE), &mute),
            (q(query::VOLUME), &volume[3..]),
            (q(query::VOLUME), &bad),
            (q(query::SOURCE), &NAK),
            (q(query::CHANNEL), &[]),
        ]);
        assert_eq!(t.power().unwrap(), ExLinkPower::On);
        t.set_mute(true).unwrap();
        t.set_mute(false).unwrap();
        // Without the leading ACK, as Samsung's workbook shows it.
        assert_eq!(t.volume().unwrap(), 42);
        assert!(matches!(t.volume(), Err(Error::UnexpectedReply(_))));
        assert!(matches!(t.query(query::SOURCE), Err(Error::Nak { .. })));
        assert!(matches!(t.query(query::CHANNEL), Err(Error::Timeout)));
        t.into_transport().assert_done();
    }

    #[test]
    fn channels_and_keys_on_the_wire() {
        let mut t = tv(&[
            (channel_command(11, Some(1)).unwrap(), &ACK),
            (commands::KEY.with_value(0x1A), &ACK),
            (commands::KEY.with_value(0x2E), &ACK),
        ]);
        t.set_channel(11, Some(1)).unwrap();
        t.press_key(ExLinkKey::Menu).unwrap();
        t.press_key_code(0x2E).unwrap();
        assert_eq!(t.last_command(), Some(commands::KEY.with_value(0x2E)));
        t.into_transport().assert_done();
    }
}
