//! Values the typed commands read and write.
//!
//! Every enumeration keeps the wire values of MDC spec v15.0 as listed in
//! python-samsung-mdc's `samsung_mdc/commands.py`, and has an `Other`
//! variant so a value a newer firmware sends is preserved rather than
//! rejected.

use std::fmt;
use std::net::Ipv4Addr;

use crate::protocol::{Error, Result, unexpected};

macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $value:literal => $label:literal, )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $( $(#[$vmeta])* $variant, )*
            /// A value this crate does not name.
            Other(u8),
        }

        impl $name {
            /// Every named value, in wire order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            /// Decode a wire value, preserving unknown ones.
            #[must_use]
            pub const fn from_value(value: u8) -> Self {
                match value {
                    $( $value => Self::$variant, )*
                    other => Self::Other(other),
                }
            }

            /// The wire value.
            #[must_use]
            pub const fn value(self) -> u8 {
                match self {
                    $( Self::$variant => $value, )*
                    Self::Other(value) => value,
                }
            }

            /// A lower-case label (`"unknown"` for [`Self::Other`]).
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $( Self::$variant => $label, )*
                    Self::Other(_) => "unknown",
                }
            }

            /// Look a value up by its [`name`](Self::name), ignoring case
            /// and treating `-` as `_`.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                let name = name.trim().replace('-', "_");
                Self::ALL
                    .iter()
                    .copied()
                    .find(|v| v.name().eq_ignore_ascii_case(&name))
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                match self {
                    Self::Other(value) => write!(f, "unknown ({value:#04x})"),
                    named => f.write_str(named.name()),
                }
            }
        }
    };
}

pub(crate) use wire_enum;

wire_enum! {
    /// Power state (command `0x11`).
    PowerState {
        /// Off (standby).
        Off = 0x00 => "off",
        /// On.
        On = 0x01 => "on",
        /// Reboot. Only meaningful as a set.
        Reboot = 0x02 => "reboot",
    }
}

wire_enum! {
    /// Audio mute (command `0x13`).
    MuteState {
        /// Sound on.
        Off = 0x00 => "off",
        /// Muted.
        On = 0x01 => "on",
        /// The model has no audio.
        Unavailable = 0xFF => "unavailable",
    }
}

wire_enum! {
    /// Input source (command `0x14`). Values marked "get only" are
    /// reported but cannot be selected; others depend on the model.
    InputSource {
        /// No source; valid only for the auto source settings.
        None = 0x00 => "none",
        /// S-Video.
        SVideo = 0x04 => "s_video",
        /// Component.
        Component = 0x08 => "component",
        /// AV.
        Av = 0x0C => "av",
        /// AV 2.
        Av2 = 0x0D => "av2",
        /// SCART 1.
        Scart1 = 0x0E => "scart1",
        /// PC (VGA).
        Pc = 0x14 => "pc",
        /// DVI.
        Dvi = 0x18 => "dvi",
        /// BNC.
        Bnc = 0x1E => "bnc",
        /// DVI video (get only).
        DviVideo = 0x1F => "dvi_video",
        /// `MagicInfo`.
        MagicInfo = 0x20 => "magic_info",
        /// HDMI 1.
        Hdmi1 = 0x21 => "hdmi1",
        /// HDMI 1, PC timing (get only).
        Hdmi1Pc = 0x22 => "hdmi1_pc",
        /// HDMI 2.
        Hdmi2 = 0x23 => "hdmi2",
        /// HDMI 2, PC timing (get only).
        Hdmi2Pc = 0x24 => "hdmi2_pc",
        /// `DisplayPort` 1.
        DisplayPort1 = 0x25 => "display_port_1",
        /// `DisplayPort` 2.
        DisplayPort2 = 0x26 => "display_port_2",
        /// `DisplayPort` 3.
        DisplayPort3 = 0x27 => "display_port_3",
        /// RF TV (deprecated).
        RfTv = 0x30 => "rf_tv",
        /// HDMI 3.
        Hdmi3 = 0x31 => "hdmi3",
        /// HDMI 3, PC timing (get only).
        Hdmi3Pc = 0x32 => "hdmi3_pc",
        /// HDMI 4.
        Hdmi4 = 0x33 => "hdmi4",
        /// HDMI 4, PC timing (get only).
        Hdmi4Pc = 0x34 => "hdmi4_pc",
        /// TV (DTV).
        TvDtv = 0x40 => "tv_dtv",
        /// Plug-in module.
        PlugInMode = 0x50 => "plug_in_mode",
        /// `HDBaseT`.
        HdBaseT = 0x55 => "hd_base_t",
        /// OCM.
        Ocm = 0x56 => "ocm",
        /// `MagicInfo` S media player.
        MediaMagicInfoS = 0x60 => "media_magic_info_s",
        /// Screen mirroring.
        ScreenMirroring = 0x61 => "screen_mirroring",
        /// Internal USB.
        InternalUsb = 0x62 => "internal_usb",
        /// URL Launcher.
        UrlLauncher = 0x63 => "url_launcher",
        /// Interactive whiteboard.
        Iwb = 0x64 => "iwb",
        /// Web browser.
        WebBrowser = 0x65 => "web_browser",
        /// Remote workspace.
        RemoteWorkspace = 0x66 => "remote_workspace",
    }
}

wire_enum! {
    /// Picture size / aspect ratio (command `0x15`).
    PictureAspect {
        /// Video: auto wide.
        VideoAutoWide = 0x00 => "video_auto_wide",
        /// Video: 16:9.
        Video16x9 = 0x01 => "video_16_9",
        /// Video: zoom.
        VideoZoom = 0x04 => "video_zoom",
        /// Video: zoom 1.
        VideoZoom1 = 0x05 => "video_zoom_1",
        /// Video: zoom 2.
        VideoZoom2 = 0x06 => "video_zoom_2",
        /// Video: screen fit.
        VideoScreenFit = 0x09 => "video_screen_fit",
        /// Video: 4:3.
        Video4x3 = 0x0B => "video_4_3",
        /// Video: wide fit.
        VideoWideFit = 0x0C => "video_wide_fit",
        /// Video: custom.
        VideoCustom = 0x0D => "video_custom",
        /// Video: smart view 1.
        VideoSmartView1 = 0x0E => "video_smart_view_1",
        /// Video: smart view 2.
        VideoSmartView2 = 0x0F => "video_smart_view_2",
        /// PC: 16:9.
        Pc16x9 = 0x10 => "pc_16_9",
        /// PC: 4:3.
        Pc4x3 = 0x18 => "pc_4_3",
        /// PC: original ratio.
        PcOriginalRatio = 0x20 => "pc_original_ratio",
        /// PC: 21:9.
        Pc21x9 = 0x21 => "pc_21_9",
        /// PC: custom.
        PcCustom = 0x22 => "pc_custom",
        /// Video: wide zoom.
        VideoWideZoom = 0x31 => "video_wide_zoom",
        /// Video: 21:9.
        Video21x9 = 0x32 => "video_21_9",
    }
}

wire_enum! {
    /// Kind of panel (command `0x10`).
    ModelSpecies {
        /// Plasma.
        Pdp = 0x01 => "pdp",
        /// LCD.
        Lcd = 0x02 => "lcd",
        /// DLP.
        Dlp = 0x03 => "dlp",
        /// LED.
        Led = 0x04 => "led",
        /// CRT.
        Crt = 0x05 => "crt",
        /// OLED.
        Oled = 0x06 => "oled",
    }
}

wire_enum! {
    /// Brightness sensor health (in command `0x0D`).
    SensorState {
        /// No sensor fitted.
        None = 0x00 => "none",
        /// Sensor error.
        Error = 0x01 => "error",
        /// Sensor working.
        Normal = 0x02 => "normal",
    }
}

wire_enum! {
    /// Input signal health (in command `0x0D`).
    SignalState {
        /// A supported signal is present.
        Normal = 0x00 => "normal",
        /// No signal, or a resolution the display does not support.
        Error = 0x01 => "error",
        /// An internal app source is selected, so there is no signal to check.
        Invalid = 0x02 => "invalid",
    }
}

wire_enum! {
    /// Fan health (in command `0x0D`).
    FanState {
        /// Fan working.
        Normal = 0x00 => "normal",
        /// Fan error.
        Error = 0x01 => "error",
        /// The model has no fan.
        NotSupported = 0x02 => "not_supported",
    }
}

wire_enum! {
    /// Standby mode (command `0x4A`).
    StandbyMode {
        /// Off.
        Off = 0x00 => "off",
        /// On.
        On = 0x01 => "on",
        /// Auto.
        Auto = 0x02 => "auto",
    }
}

wire_enum! {
    /// Energy saving level (command `0x92`).
    EnergySaving {
        /// Off.
        Off = 0x00 => "off",
        /// Low.
        Low = 0x01 => "low",
        /// Medium.
        Medium = 0x02 => "medium",
        /// High.
        High = 0x03 => "high",
        /// Picture off.
        PictureOff = 0x04 => "picture_off",
    }
}

wire_enum! {
    /// Picture mode (command `0x71`).
    PictureMode {
        /// TV: dynamic.
        Dynamic = 0x00 => "dynamic",
        /// TV: standard.
        Standard = 0x01 => "standard",
        /// TV: movie.
        Movie = 0x02 => "movie",
        /// TV: custom.
        CustomTv = 0x03 => "custom_tv",
        /// TV: natural.
        Natural = 0x04 => "natural",
        /// TV: calibration.
        CalibrationTv = 0x05 => "calibration_tv",
        /// PC: entertain.
        Entertain = 0x10 => "entertain",
        /// PC: internet.
        Internet = 0x11 => "internet",
        /// PC: text.
        Text = 0x12 => "text",
        /// PC: custom.
        Custom = 0x13 => "custom",
        /// PC: advertisement.
        Advertisement = 0x14 => "advertisement",
        /// PC: information.
        Information = 0x15 => "information",
        /// PC: calibration.
        Calibration = 0x16 => "calibration",
        /// Shop and mall, video.
        ShopMallVideo = 0x20 => "shop_mall_video",
        /// Shop and mall, text.
        ShopMallText = 0x21 => "shop_mall_text",
        /// Office and school, video.
        OfficeSchoolVideo = 0x22 => "office_school_video",
        /// Office and school, text.
        OfficeSchoolText = 0x23 => "office_school_text",
        /// Terminal and station, video.
        TerminalStationVideo = 0x24 => "terminal_station_video",
        /// Terminal and station, text.
        TerminalStationText = 0x25 => "terminal_station_text",
        /// Video wall, video.
        VideoWallVideo = 0x26 => "video_wall_video",
        /// Video wall, text.
        VideoWallText = 0x27 => "video_wall_text",
        /// HDR+.
        HdrPlus = 0x30 => "hdr_plus",
        /// Off.
        Off = 0x50 => "off",
        /// Reserved.
        ReservedOther = 0x90 => "reserved_other",
    }
}

wire_enum! {
    /// Sound mode (command `0x72`).
    SoundMode {
        /// Standard.
        Standard = 0x00 => "standard",
        /// Music.
        Music = 0x01 => "music",
        /// Movie.
        Movie = 0x02 => "movie",
        /// Speech.
        Speech = 0x03 => "speech",
        /// Custom.
        Custom = 0x04 => "custom",
        /// Amplify.
        Amplify = 0x05 => "amplify",
        /// Optimized.
        Optimized = 0x06 => "optimized",
    }
}

wire_enum! {
    /// Colour tone (command `0x3E`).
    ColorTone {
        /// Cool 2.
        Cool2 = 0x00 => "cool_2",
        /// Cool 1.
        Cool1 = 0x01 => "cool_1",
        /// Normal.
        Normal = 0x02 => "normal",
        /// Warm 1.
        Warm1 = 0x03 => "warm_1",
        /// Warm 2.
        Warm2 = 0x04 => "warm_2",
        /// Off.
        Off = 0x50 => "off",
    }
}

wire_enum! {
    /// What [`Display::reset`](crate::Display::reset) resets (command `0x9F`).
    ResetTarget {
        /// Picture settings.
        Picture = 0x00 => "picture",
        /// Sound settings.
        Sound = 0x01 => "sound",
        /// System settings.
        Setup = 0x02 => "setup",
        /// Everything.
        All = 0x03 => "all",
        /// Screen display settings.
        ScreenDisplay = 0x04 => "screen_display",
    }
}

wire_enum! {
    /// Which port MDC listens on (command `0x1D`). Switching to RJ45 on a
    /// display controlled over RS-232C cuts this connection off.
    MdcConnection {
        /// RS-232C.
        Rs232c = 0x00 => "rs232c",
        /// Ethernet (RJ45).
        Rj45 = 0x01 => "rj45",
    }
}

wire_enum! {
    /// IP address assignment (command `0x1B`, subcommand `0x85`).
    NetworkMode {
        /// DHCP.
        Dynamic = 0x00 => "dynamic",
        /// Static.
        Static = 0x01 => "static",
    }
}

wire_enum! {
    /// Remote control keys (command `0xB0`, "virtual remote"). On some
    /// models `Content` acts as HOME and `Display` as INFO.
    RemoteKey {
        /// SOURCE.
        Source = 0x01 => "source",
        /// POWER (toggle).
        Power = 0x02 => "power",
        /// 1.
        Num1 = 0x04 => "1",
        /// 2.
        Num2 = 0x05 => "2",
        /// 3.
        Num3 = 0x06 => "3",
        /// VOLUME UP.
        VolumeUp = 0x07 => "volume_up",
        /// 4.
        Num4 = 0x08 => "4",
        /// 5.
        Num5 = 0x09 => "5",
        /// 6.
        Num6 = 0x0A => "6",
        /// VOLUME DOWN.
        VolumeDown = 0x0B => "volume_down",
        /// 7.
        Num7 = 0x0C => "7",
        /// 8.
        Num8 = 0x0D => "8",
        /// 9.
        Num9 = 0x0E => "9",
        /// MUTE.
        Mute = 0x0F => "mute",
        /// CHANNEL DOWN.
        ChannelDown = 0x10 => "channel_down",
        /// 0.
        Num0 = 0x11 => "0",
        /// CHANNEL UP.
        ChannelUp = 0x12 => "channel_up",
        /// GREEN.
        Green = 0x14 => "green",
        /// YELLOW.
        Yellow = 0x15 => "yellow",
        /// CYAN (blue).
        Cyan = 0x16 => "cyan",
        /// MENU.
        Menu = 0x1A => "menu",
        /// DISPLAY / INFO.
        Display = 0x1F => "display",
        /// DIGIT.
        Digit = 0x23 => "digit",
        /// PIP / TV / VIDEO.
        PipTvVideo = 0x24 => "pip_tv_video",
        /// EXIT.
        Exit = 0x2D => "exit",
        /// MAGICINFO (limited support).
        MagicInfo = 0x30 => "magicinfo",
        /// REWIND.
        Rewind = 0x45 => "rewind",
        /// STOP.
        Stop = 0x46 => "stop",
        /// PLAY.
        Play = 0x47 => "play",
        /// FAST FORWARD.
        FastForward = 0x48 => "fast_forward",
        /// PAUSE.
        Pause = 0x4A => "pause",
        /// TOOLS.
        Tools = 0x4B => "tools",
        /// RETURN.
        Return = 0x58 => "return",
        /// MAGICINFO LITE (limited support).
        MagicInfoLite = 0x5B => "magicinfo_lite",
        /// UP.
        Up = 0x60 => "up",
        /// DOWN.
        Down = 0x61 => "down",
        /// RIGHT.
        Right = 0x62 => "right",
        /// LEFT.
        Left = 0x65 => "left",
        /// ENTER.
        Enter = 0x68 => "enter",
        /// RED.
        Red = 0x6C => "red",
        /// LOCK.
        Lock = 0x77 => "lock",
        /// CONTENT / HOME.
        Content = 0x79 => "content",
        /// Discrete power off.
        PowerOff = 0x98 => "power_off",
        /// 3D.
        ThreeD = 0x9F => "3d",
    }
}

/// The overall state (command `0x00`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    /// Power.
    pub power: PowerState,
    /// Volume 0-100, `None` on models without audio (`0xFF`).
    pub volume: Option<u8>,
    /// Audio mute.
    pub mute: MuteState,
    /// Current input.
    pub input: InputSource,
    /// Picture size.
    pub aspect: PictureAspect,
}

impl Status {
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        // Spec v15.0 sends seven bytes; the last two (the old on/off
        // timer flags) are always zero, so older five-byte replies are
        // accepted too.
        if !(5..=7).contains(&data.len()) {
            return Err(unexpected(format!(
                "status of {} bytes, expected 5 to 7",
                data.len()
            )));
        }
        Ok(Self {
            power: PowerState::from_value(data[0]),
            volume: (data[1] != 0xFF).then_some(data[1]),
            mute: MuteState::from_value(data[2]),
            input: InputSource::from_value(data[3]),
            aspect: PictureAspect::from_value(data[4]),
        })
    }
}

/// Hardware health (command `0x0D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorStatus {
    /// Backlight / lamp error.
    pub lamp_error: bool,
    /// Over-temperature.
    pub temperature_error: bool,
    /// Brightness sensor.
    pub brightness_sensor: SensorState,
    /// Input signal ("no sync").
    pub signal: SignalState,
    /// Internal temperature in °C.
    pub temperature: u8,
    /// Fan.
    pub fan: FanState,
}

impl ErrorStatus {
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        let data = exact::<6>(data, "error status")?;
        Ok(Self {
            lamp_error: data[0] != 0,
            temperature_error: data[1] != 0,
            brightness_sensor: SensorState::from_value(data[2]),
            signal: SignalState::from_value(data[3]),
            temperature: data[4],
            fan: FanState::from_value(data[5]),
        })
    }

    /// Whether any part reports an error.
    #[must_use]
    pub fn has_error(&self) -> bool {
        self.lamp_error
            || self.temperature_error
            || self.brightness_sensor == SensorState::Error
            || self.fan == FanState::Error
    }
}

/// Model identification (command `0x10`). The model code list in the
/// spec is long and stale; prefer [`Display::model_name`](crate::Display::model_name).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelNumber {
    /// Kind of panel.
    pub species: ModelSpecies,
    /// Samsung's model code.
    pub code: u8,
    /// Whether the model has a TV tuner.
    pub tv_support: bool,
}

impl ModelNumber {
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        let data = exact::<3>(data, "model number")?;
        Ok(Self {
            species: ModelSpecies::from_value(data[0]),
            code: data[1],
            // 0x00 = supported, 0x01 = not supported.
            tv_support: data[2] == 0,
        })
    }
}

/// Wall-clock date and time on the display, 24-hour, no time zone
/// (command `0xC5`). On the wire the hour is 12-hour with an AM/PM flag;
/// this type converts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    /// Year, e.g. 2026.
    pub year: u16,
    /// Month 1-12.
    pub month: u8,
    /// Day 1-31.
    pub day: u8,
    /// Hour 0-23.
    pub hour: u8,
    /// Minute 0-59.
    pub minute: u8,
    /// Second 0-59.
    pub second: u8,
}

impl DateTime {
    /// Validate the fields.
    pub fn new(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Result<Self> {
        let value = Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        };
        if !(1..=12).contains(&month)
            || !(1..=31).contains(&day)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return Err(Error::InvalidArgument(format!("date and time {value}")));
        }
        Ok(value)
    }

    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        // day, hour (1-12), minute, second, month, year (big endian), AM flag
        let d = exact::<8>(data, "clock")?;
        let hour = from_12h(d[1], d[7])?;
        Self::new(
            u16::from_be_bytes([d[5], d[6]]),
            d[4],
            d[0],
            hour,
            d[2],
            d[3],
        )
        .map_err(|_| unexpected(format!("clock {}", crate::protocol::hex(d))))
    }

    pub(crate) fn pack(self) -> [u8; 8] {
        let (hour, am) = to_12h(self.hour);
        let [hi, lo] = self.year.to_be_bytes();
        [
            self.day,
            hour,
            self.minute,
            self.second,
            self.month,
            hi,
            lo,
            u8::from(am),
        ]
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// 24-hour to MDC's (hour 1-12, AM flag). `AM` is `0x01`, `PM` `0x00`.
fn to_12h(hour: u8) -> (u8, bool) {
    let h = hour % 12;
    (if h == 0 { 12 } else { h }, hour < 12)
}

/// MDC's (hour, AM flag) to 24-hour. Hour 0 is read as 12, as some
/// firmware sends it.
fn from_12h(hour: u8, am_flag: u8) -> Result<u8> {
    if hour > 12 || am_flag > 1 {
        return Err(unexpected(format!("12-hour time {hour} / {am_flag}")));
    }
    Ok(hour % 12 + if am_flag == 1 { 0 } else { 12 })
}

/// Wired network settings (command `0x1B`, subcommand `0x82`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkConfig {
    /// IP address.
    pub ip: Ipv4Addr,
    /// Subnet mask.
    pub subnet_mask: Ipv4Addr,
    /// Default gateway.
    pub gateway: Ipv4Addr,
    /// DNS server.
    pub dns: Ipv4Addr,
}

impl NetworkConfig {
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        let d = exact::<16>(data, "network configuration")?;
        let ip = |i: usize| Ipv4Addr::new(d[i], d[i + 1], d[i + 2], d[i + 3]);
        Ok(Self {
            ip: ip(0),
            subnet_mask: ip(4),
            gateway: ip(8),
            dns: ip(12),
        })
    }

    pub(crate) fn pack(self) -> [u8; 16] {
        let mut out = [0u8; 16];
        for (i, addr) in [self.ip, self.subnet_mask, self.gateway, self.dns]
            .iter()
            .enumerate()
        {
            out[i * 4..i * 4 + 4].copy_from_slice(&addr.octets());
        }
        out
    }
}

/// `data` as an array of exactly `N` bytes.
pub(crate) fn exact<'a, const N: usize>(data: &'a [u8], what: &str) -> Result<&'a [u8; N]> {
    data.try_into()
        .map_err(|_| unexpected(format!("{what} of {} bytes, expected {N}", data.len())))
}

/// A string reply: UTF-8 (lossy), trailing NULs and spaces removed.
pub(crate) fn text(data: &[u8]) -> String {
    String::from_utf8_lossy(data)
        .trim_end_matches(['\0', ' '])
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_round_trip_and_keep_unknown_values() {
        for &source in InputSource::ALL {
            assert_eq!(InputSource::from_value(source.value()), source);
            assert_eq!(InputSource::from_name(source.name()), Some(source));
        }
        assert_eq!(InputSource::from_value(0x99), InputSource::Other(0x99));
        assert_eq!(InputSource::Other(0x99).value(), 0x99);
        assert_eq!(InputSource::Other(0x99).to_string(), "unknown (0x99)");
        assert_eq!(InputSource::from_name("HDMI1"), Some(InputSource::Hdmi1));
        assert_eq!(
            InputSource::from_name("display-port-1"),
            Some(InputSource::DisplayPort1)
        );
        assert_eq!(InputSource::from_name("nope"), None);
        assert_eq!(RemoteKey::from_name("3"), Some(RemoteKey::Num3));
    }

    #[test]
    fn enum_values_are_unique() {
        fn check(values: impl Iterator<Item = u8>) {
            let mut seen = std::collections::HashSet::new();
            for v in values {
                assert!(seen.insert(v), "duplicate wire value {v:#04x}");
            }
        }
        check(InputSource::ALL.iter().map(|v| v.value()));
        check(PictureAspect::ALL.iter().map(|v| v.value()));
        check(PictureMode::ALL.iter().map(|v| v.value()));
        check(RemoteKey::ALL.iter().map(|v| v.value()));
    }

    #[test]
    fn twelve_hour_clock() {
        assert_eq!(to_12h(0), (12, true));
        assert_eq!(to_12h(1), (1, true));
        assert_eq!(to_12h(11), (11, true));
        assert_eq!(to_12h(12), (12, false));
        assert_eq!(to_12h(23), (11, false));
        for h in 0..24 {
            let (h12, am) = to_12h(h);
            assert_eq!(from_12h(h12, u8::from(am)).unwrap(), h);
        }
        assert_eq!(from_12h(0, 1).unwrap(), 0);
        assert!(from_12h(13, 0).is_err());
        assert!(from_12h(1, 2).is_err());
    }

    #[test]
    fn date_time_round_trips() {
        let t = DateTime::new(2026, 12, 19, 14, 7, 9).unwrap();
        assert_eq!(t.pack(), [19, 2, 7, 9, 12, 0x07, 0xEA, 0]);
        assert_eq!(DateTime::parse(&t.pack()).unwrap(), t);
        assert_eq!(t.to_string(), "2026-12-19T14:07:09");
        assert!(DateTime::new(2026, 13, 1, 0, 0, 0).is_err());
        assert!(DateTime::parse(&[0; 8]).is_err());
    }

    #[test]
    fn status_accepts_five_to_seven_bytes() {
        let s = Status::parse(&[1, 0xFF, 0xFF, 0x21, 0x10, 0, 0]).unwrap();
        assert_eq!(s.power, PowerState::On);
        assert_eq!(s.volume, None);
        assert_eq!(s.mute, MuteState::Unavailable);
        assert_eq!(s.input, InputSource::Hdmi1);
        assert_eq!(s.aspect, PictureAspect::Pc16x9);
        assert!(Status::parse(&[1, 10, 0, 0x21, 0x10]).is_ok());
        assert!(Status::parse(&[1, 10, 0, 0x21]).is_err());
    }

    #[test]
    fn network_config_round_trips() {
        let n = NetworkConfig {
            ip: Ipv4Addr::new(192, 0, 2, 10),
            subnet_mask: Ipv4Addr::new(255, 255, 255, 0),
            gateway: Ipv4Addr::new(192, 0, 2, 1),
            dns: Ipv4Addr::new(192, 0, 2, 53),
        };
        assert_eq!(NetworkConfig::parse(&n.pack()).unwrap(), n);
    }

    #[test]
    fn text_trims_padding() {
        assert_eq!(text(b"QM55R\0\0\0"), "QM55R");
        assert_eq!(text(b"T-HKMAKUC-2040.3 "), "T-HKMAKUC-2040.3");
    }
}
