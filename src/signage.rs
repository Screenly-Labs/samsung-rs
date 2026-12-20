//! Commands with several fields: picture and sound summaries, motion
//! and burn-in settings, sensors, ticker, video wall layout, OSD
//! message types, automatic source switching, and the network and
//! `MagicInfo` settings that take strings.
//!
//! Layouts follow MDC spec v15.0, cross-checked with python-samsung-mdc
//! where it implements the command.

use crate::Display;
use crate::commands as cmd;
use crate::protocol::{Error, Result, unexpected};
use crate::schedule::TimeOfDay;
use crate::transport::Transport;
use crate::types::{ColorTone, InputSource, exact, text, wire_enum};

/// Picture settings for video sources (`0x04`, get only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoSettings {
    /// Contrast 0-100.
    pub contrast: u8,
    /// Brightness 0-100.
    pub brightness: u8,
    /// Sharpness 0-100.
    pub sharpness: u8,
    /// Color 0-100.
    pub color: u8,
    /// Tint 0-100.
    pub tint: u8,
    /// Color tone.
    pub color_tone: ColorTone,
    /// Color temperature code.
    pub color_temperature: u8,
}

/// Picture settings for PC sources (`0x06`, get only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbSettings {
    /// Contrast 0-100.
    pub contrast: u8,
    /// Brightness 0-100.
    pub brightness: u8,
    /// Color tone.
    pub color_tone: ColorTone,
    /// Color temperature code.
    pub color_temperature: u8,
    /// Red, green and blue gain; `None` where the model reports 0xFF
    /// (not supported).
    pub gain: Option<[u8; 3]>,
}

/// Sound settings (`0x09`, get only).
///
/// Equalizer bands are 0-20 with 10 as the flat midpoint. Models report
/// either five bands (100 Hz, 300 Hz, 1 kHz, 3 kHz, 10 kHz) or seven
/// (100 Hz, 200 Hz, 500 Hz, 1 kHz, 2 kHz, 5 kHz, 10 kHz). Items a model
/// does not support read 0xFF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundSettings {
    /// Volume.
    pub volume: u8,
    /// Balance.
    pub balance: u8,
    /// Equalizer bands, lowest frequency first.
    pub equalizer: Vec<u8>,
    /// SRS `TruSurround` XT on/off code.
    pub srs: u8,
}

wire_enum! {
    /// Auto Motion Plus mode (`0x0F`).
    MotionPlusMode {
        /// Off.
        Off = 0x00 => "off",
        /// Clear.
        Clear = 0x01 => "clear",
        /// Standard.
        Standard = 0x02 => "standard",
        /// Smooth.
        Smooth = 0x03 => "smooth",
        /// Custom: blur and judder reduction apply.
        Custom = 0x04 => "custom",
        /// Demo.
        Demo = 0x05 => "demo",
        /// Auto.
        Auto = 0x06 => "auto",
    }
}

/// Auto Motion Plus (`0x0F`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoMotionPlus {
    /// Mode.
    pub mode: MotionPlusMode,
    /// Blur reduction 0-10 (custom mode only).
    pub blur_reduction: u8,
    /// Judder reduction 0-10 (custom mode only).
    pub judder_reduction: u8,
}

/// Pixel shift, a burn-in protection (`0x4C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelShift {
    /// On or off. When off the other fields are ignored.
    pub on: bool,
    /// Horizontal dots 0-4.
    pub horizontal: u8,
    /// Vertical lines 0-4.
    pub vertical: u8,
    /// Shift time code 1-4.
    pub time: u8,
}

/// Ambient brightness mode (`0xA1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmbientBrightness {
    /// Whether the mode is on.
    pub on: bool,
    /// Lamp value 0-100.
    pub lamp: u8,
}

wire_enum! {
    /// An OSD message type (`0xA3`).
    OsdType {
        /// Source changes.
        Source = 0x00 => "source",
        /// "Not optimum mode".
        NotOptimumMode = 0x01 => "not_optimum_mode",
        /// "No signal".
        NoSignal = 0x02 => "no_signal",
        /// MDC.
        Mdc = 0x03 => "mdc",
        /// Schedule channel info (download status on some models).
        ScheduleChannel = 0x04 => "schedule_channel",
    }
}

/// Which OSD message types are shown (`0xA3` get).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OsdTypes(pub u8);

impl OsdTypes {
    /// Whether messages of type `osd` are shown.
    #[must_use]
    pub fn contains(self, osd: OsdType) -> bool {
        let bit = osd.value();
        bit < 8 && self.0 & (1 << bit) != 0
    }
}

/// Automatic source switching (`0xCA:82`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoSource {
    /// Return to the primary source when it recovers.
    pub primary_recovery: bool,
    /// Primary source.
    pub primary: InputSource,
    /// Secondary source.
    pub secondary: InputSource,
}

/// Video wall layout (`0x89`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoWallModel {
    /// Displays across, 1-15.
    pub columns: u8,
    /// Displays down, 1-15.
    pub rows: u8,
    /// This display's position, counting from 1.
    pub position: u8,
}

wire_enum! {
    /// Ticker horizontal position.
    TickerHorizontal {
        /// Center.
        Center = 0x00 => "center",
        /// Left.
        Left = 0x01 => "left",
        /// Right.
        Right = 0x02 => "right",
        /// Not supported by the display.
        Unsupported = 0xFF => "unsupported",
    }
}

wire_enum! {
    /// Ticker vertical position.
    TickerVertical {
        /// Middle.
        Middle = 0x00 => "middle",
        /// Top.
        Top = 0x01 => "top",
        /// Bottom.
        Bottom = 0x02 => "bottom",
        /// Not supported by the display.
        Unsupported = 0xFF => "unsupported",
    }
}

wire_enum! {
    /// Ticker scroll direction.
    TickerDirection {
        /// Left.
        Left = 0x00 => "left",
        /// Right.
        Right = 0x01 => "right",
        /// Up.
        Up = 0x02 => "up",
        /// Down.
        Down = 0x03 => "down",
    }
}

wire_enum! {
    /// Ticker scroll speed.
    TickerSpeed {
        /// Normal.
        Normal = 0x00 => "normal",
        /// Slow.
        Slow = 0x01 => "slow",
        /// Fast.
        Fast = 0x02 => "fast",
    }
}

wire_enum! {
    /// Ticker font size.
    TickerFontSize {
        /// Standard.
        Standard = 0x00 => "standard",
        /// Small.
        Small = 0x01 => "small",
        /// Large.
        Large = 0x02 => "large",
    }
}

wire_enum! {
    /// Ticker text and background colors.
    TickerColor {
        /// Black.
        Black = 0x00 => "black",
        /// White.
        White = 0x01 => "white",
        /// Red.
        Red = 0x02 => "red",
        /// Green.
        Green = 0x03 => "green",
        /// Blue.
        Blue = 0x04 => "blue",
        /// Yellow.
        Yellow = 0x05 => "yellow",
        /// Magenta.
        Magenta = 0x06 => "magenta",
        /// Cyan.
        Cyan = 0x07 => "cyan",
    }
}

wire_enum! {
    /// Ticker text effect.
    TickerTextEffect {
        /// Flashing.
        Flashing = 0x03 => "flashing",
        /// Flash all.
        FlashAll = 0x04 => "flash_all",
        /// None.
        Off = 0x05 => "off",
    }
}

wire_enum! {
    /// Ticker background opacity.
    TickerOpacity {
        /// Solid.
        Solid = 0x00 => "solid",
        /// Transparent.
        Transparent = 0x01 => "transparent",
        /// Translucent.
        Translucent = 0x02 => "translucent",
        /// Unknown.
        Unknown = 0x03 => "unknown",
    }
}

/// A text ticker shown over the picture (`0x63`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticker {
    /// Whether it is shown.
    pub on: bool,
    /// When it starts.
    pub start: TimeOfDay,
    /// When it ends.
    pub end: TimeOfDay,
    /// Horizontal position.
    pub horizontal: TickerHorizontal,
    /// Vertical position.
    pub vertical: TickerVertical,
    /// Whether it scrolls.
    pub motion: bool,
    /// Scroll direction.
    pub direction: TickerDirection,
    /// Scroll speed.
    pub speed: TickerSpeed,
    /// Font size.
    pub font_size: TickerFontSize,
    /// Text color.
    pub foreground: TickerColor,
    /// Background color.
    pub background: TickerColor,
    /// Text effect.
    pub text_effect: TickerTextEffect,
    /// Background opacity.
    pub opacity: TickerOpacity,
    /// The message, UTF-8.
    pub message: String,
}

const TICKER_HEAD: usize = 17;

impl Ticker {
    fn parse(d: &[u8]) -> Result<Self> {
        if d.len() < TICKER_HEAD {
            return Err(unexpected(format!("ticker of {} bytes", d.len())));
        }
        Ok(Self {
            on: d[0] != 0,
            start: TimeOfDay::parse12(&d[1..4])?,
            end: TimeOfDay::parse12(&d[4..7])?,
            horizontal: TickerHorizontal::from_value(d[7]),
            vertical: TickerVertical::from_value(d[8]),
            motion: d[9] != 0,
            direction: TickerDirection::from_value(d[10]),
            speed: TickerSpeed::from_value(d[11]),
            font_size: TickerFontSize::from_value(d[12]),
            foreground: TickerColor::from_value(d[13]),
            background: TickerColor::from_value(d[14]),
            text_effect: TickerTextEffect::from_value(d[15]),
            opacity: TickerOpacity::from_value(d[16]),
            message: text(&d[TICKER_HEAD..]),
        })
    }

    fn pack(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(TICKER_HEAD + self.message.len());
        out.push(u8::from(self.on));
        out.extend(self.start.pack12());
        out.extend(self.end.pack12());
        out.extend([
            self.horizontal.value(),
            self.vertical.value(),
            u8::from(self.motion),
            self.direction.value(),
            self.speed.value(),
            self.font_size.value(),
            self.foreground.value(),
            self.background.value(),
            self.text_effect.value(),
            self.opacity.value(),
        ]);
        out.extend(self.message.as_bytes());
        out
    }
}

/// `code, length, bytes`: how MDC frames strings inside a field list.
fn coded(code: u8, value: &str) -> Result<Vec<u8>> {
    let len = u8::try_from(value.len())
        .map_err(|_| Error::InvalidArgument(format!("{} bytes is too long", value.len())))?;
    let mut out = vec![code, len];
    out.extend(value.as_bytes());
    Ok(out)
}

fn range(what: &str, value: u8, range: std::ops::RangeInclusive<u8>) -> Result<u8> {
    if range.contains(&value) {
        Ok(value)
    } else {
        Err(Error::InvalidArgument(format!(
            "{what} {value} not in {}..={}",
            range.start(),
            range.end()
        )))
    }
}

impl<T: Transport> Display<T> {
    /// Picture settings for video sources.
    pub fn video_settings(&mut self) -> Result<VideoSettings> {
        let d = self.get(cmd::VIDEO)?;
        let d = exact::<8>(&d, "video settings")?;
        Ok(VideoSettings {
            contrast: d[0],
            brightness: d[1],
            sharpness: d[2],
            color: d[3],
            tint: d[4],
            color_tone: ColorTone::from_value(d[5]),
            color_temperature: d[6],
        })
    }

    /// Picture settings for PC sources.
    pub fn rgb_settings(&mut self) -> Result<RgbSettings> {
        let d = self.get(cmd::RGB)?;
        let d = exact::<8>(&d, "RGB settings")?;
        let gain = [d[5], d[6], d[7]];
        Ok(RgbSettings {
            contrast: d[0],
            brightness: d[1],
            color_tone: ColorTone::from_value(d[2]),
            color_temperature: d[3],
            gain: (gain != [0xFF; 3]).then_some(gain),
        })
    }

    /// Sound settings.
    pub fn sound_settings(&mut self) -> Result<SoundSettings> {
        let d = self.get(cmd::SOUND)?;
        let (bands, srs) = match d.len() {
            // Five bands, three reserved zero bytes, SRS.
            11 => (&d[2..7], d[10]),
            // Seven bands, SRS.
            10 => (&d[2..9], d[9]),
            n => return Err(unexpected(format!("sound settings of {n} bytes"))),
        };
        Ok(SoundSettings {
            volume: d[0],
            balance: d[1],
            equalizer: bands.to_vec(),
            srs,
        })
    }

    /// Auto Motion Plus.
    pub fn auto_motion_plus(&mut self) -> Result<AutoMotionPlus> {
        let d = self.get(cmd::AUTO_MOTION_PLUS)?;
        let [mode, blur_reduction, judder_reduction] = *exact::<3>(&d, "auto motion plus")?;
        Ok(AutoMotionPlus {
            mode: MotionPlusMode::from_value(mode),
            blur_reduction,
            judder_reduction,
        })
    }

    /// Change Auto Motion Plus.
    pub fn set_auto_motion_plus(&mut self, value: AutoMotionPlus) -> Result<()> {
        let data = [
            value.mode.value(),
            range("blur reduction", value.blur_reduction, 0..=10)?,
            range("judder reduction", value.judder_reduction, 0..=10)?,
        ];
        self.set(cmd::AUTO_MOTION_PLUS, &data).map(drop)
    }

    /// Pixel shift.
    pub fn pixel_shift(&mut self) -> Result<PixelShift> {
        let d = self.get(cmd::PIXEL_SHIFT)?;
        let [on, horizontal, vertical, time] = *exact::<4>(&d, "pixel shift")?;
        Ok(PixelShift {
            on: on != 0,
            horizontal,
            vertical,
            time,
        })
    }

    /// Change pixel shift.
    pub fn set_pixel_shift(&mut self, value: PixelShift) -> Result<()> {
        let data = [
            u8::from(value.on),
            range("horizontal dots", value.horizontal, 0..=4)?,
            range("vertical lines", value.vertical, 0..=4)?,
            range("shift time", value.time, 1..=4)?,
        ];
        self.set(cmd::PIXEL_SHIFT, &data).map(drop)
    }

    /// Ambient light sensor reading in lux.
    pub fn light_sensor(&mut self) -> Result<u16> {
        let d = self.get(cmd::LIGHT_SENSOR)?;
        Ok(u16::from_be_bytes(*exact::<2>(&d, "light sensor")?))
    }

    /// Heat exchanger temperature in °C (outdoor models).
    pub fn heatex_temperature(&mut self) -> Result<i8> {
        self.signed_byte(cmd::HEATEX_TEMPERATURE)
    }

    /// LED plate temperature in °C (LED models).
    pub fn led_plate_temperature(&mut self) -> Result<i8> {
        self.signed_byte(cmd::LED_PLATE_TEMPERATURE)
    }

    /// Final backlight duty.
    pub fn final_duty(&mut self) -> Result<u16> {
        let d = self.get(cmd::FINAL_DUTY)?;
        Ok(u16::from_be_bytes(*exact::<2>(&d, "final duty")?))
    }

    fn signed_byte(&mut self, command: crate::protocol::Command) -> Result<i8> {
        Ok(i8::from_ne_bytes([self.get_byte(command)?]))
    }

    /// Ambient brightness mode.
    pub fn ambient_brightness(&mut self) -> Result<AmbientBrightness> {
        let d = self.get(cmd::AMBIENT_BRIGHTNESS)?;
        let [on, lamp] = *exact::<2>(&d, "ambient brightness")?;
        Ok(AmbientBrightness { on: on != 0, lamp })
    }

    /// Turn ambient brightness mode on or off, and set the lamp value if
    /// `lamp` is given.
    pub fn set_ambient_brightness(&mut self, on: bool, lamp: Option<u8>) -> Result<()> {
        let lamp = lamp.map(|l| range("lamp", l, 0..=100)).transpose()?;
        let data = [u8::from(on), u8::from(lamp.is_some()), lamp.unwrap_or(0)];
        self.set(cmd::AMBIENT_BRIGHTNESS, &data).map(drop)
    }

    /// Which OSD message types are shown.
    pub fn osd_types(&mut self) -> Result<OsdTypes> {
        self.get_byte(cmd::OSD_TYPE).map(OsdTypes)
    }

    /// Show or hide one OSD message type.
    pub fn set_osd_type(&mut self, osd: OsdType, on: bool) -> Result<()> {
        self.set(cmd::OSD_TYPE, &[osd.value(), u8::from(on)])
            .map(drop)
    }

    /// Automatic source switching.
    pub fn auto_source(&mut self) -> Result<AutoSource> {
        let d = self.get(cmd::AUTO_SOURCE)?;
        let [recovery, primary, secondary] = *exact::<3>(&d, "auto source")?;
        Ok(AutoSource {
            primary_recovery: recovery != 0,
            primary: InputSource::from_value(primary),
            secondary: InputSource::from_value(secondary),
        })
    }

    /// Change automatic source switching. Turn the switch itself on with
    /// [`set_auto_source_switch`](Self::set_auto_source_switch).
    pub fn set_auto_source(&mut self, value: AutoSource) -> Result<()> {
        let data = [
            u8::from(value.primary_recovery),
            value.primary.value(),
            value.secondary.value(),
        ];
        self.set(cmd::AUTO_SOURCE, &data).map(drop)
    }

    /// Video wall layout. Needs the video wall on.
    pub fn video_wall_model(&mut self) -> Result<VideoWallModel> {
        let d = self.get(cmd::VIDEO_WALL_MODEL)?;
        let [model, position] = *exact::<2>(&d, "video wall model")?;
        Ok(VideoWallModel {
            columns: model & 0x0F,
            rows: model >> 4,
            position,
        })
    }

    /// Change the video wall layout. Needs the video wall on.
    pub fn set_video_wall_model(&mut self, value: VideoWallModel) -> Result<()> {
        let columns = range("video wall columns", value.columns, 1..=15)?;
        let rows = range("video wall rows", value.rows, 1..=15)?;
        let position = range("video wall position", value.position, 1..=255)?;
        self.set(cmd::VIDEO_WALL_MODEL, &[rows << 4 | columns, position])
            .map(drop)
    }

    /// The ticker.
    pub fn ticker(&mut self) -> Result<Ticker> {
        Ticker::parse(&self.get(cmd::TICKER)?)
    }

    /// Change the ticker.
    pub fn set_ticker(&mut self, ticker: &Ticker) -> Result<()> {
        self.set(cmd::TICKER, &ticker.pack()).map(drop)
    }

    /// Add a Wi-Fi network to the connection history. The display may
    /// switch network and never reply.
    pub fn add_wifi_network(&mut self, ssid: &str, password: &str) -> Result<()> {
        let mut data = coded(0x00, ssid)?;
        data.extend(coded(0x01, password)?);
        self.set(cmd::NETWORK_AP_CONFIG, &data).map(drop)
    }

    /// Switch `MagicInfo` Player S to channel `channel` (set only).
    pub fn set_magicinfo_channel(&mut self, channel: u16) -> Result<()> {
        self.set(cmd::MAGICINFO_CHANNEL, &channel.to_be_bytes())
            .map(drop)
    }

    /// `MagicInfo` server URL.
    pub fn magicinfo_server(&mut self) -> Result<String> {
        self.get_text(cmd::MAGICINFO_SERVER)
    }

    /// Change the `MagicInfo` server URL, for example
    /// `http://example.com:80`.
    pub fn set_magicinfo_server(&mut self, url: &str) -> Result<()> {
        self.set(cmd::MAGICINFO_SERVER, url.as_bytes()).map(drop)
    }

    /// URL Launcher address.
    pub fn launcher_url(&mut self) -> Result<String> {
        self.get_text(cmd::LAUNCHER_URL)
    }

    /// Change the URL Launcher address.
    pub fn set_launcher_url(&mut self, url: &str) -> Result<()> {
        self.set(cmd::LAUNCHER_URL, url.as_bytes()).map(drop)
    }

    /// Download and play content from `url` (set only).
    pub fn download_content(&mut self, url: &str) -> Result<()> {
        self.set(cmd::CONTENT_DOWNLOAD, &coded(0x80, url)?)
            .map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;

    fn run(mock: MockTransport, f: impl FnOnce(&mut Display<MockTransport>)) {
        let mut d = Display::new(mock);
        f(&mut d);
        d.into_transport().assert_done();
    }

    #[test]
    fn picture_summaries() {
        run(
            MockTransport::new()
                .expect_ack(cmd::VIDEO, 0, &[], &[50, 45, 60, 55, 50, 2, 3, 0])
                .expect_ack(cmd::RGB, 0, &[], &[50, 45, 2, 3, 0, 0xFF, 0xFF, 0xFF])
                .expect_ack(cmd::RGB, 0, &[], &[50, 45, 2, 3, 0, 1, 2, 3]),
            |d| {
                let v = d.video_settings().unwrap();
                assert_eq!((v.contrast, v.sharpness, v.color_temperature), (50, 60, 3));
                assert_eq!(v.color_tone, ColorTone::from_value(2));
                assert_eq!(d.rgb_settings().unwrap().gain, None);
                assert_eq!(d.rgb_settings().unwrap().gain, Some([1, 2, 3]));
            },
        );
    }

    #[test]
    fn sound_settings_both_types() {
        run(
            MockTransport::new()
                .expect_ack(cmd::SOUND, 0, &[], &[20, 10, 1, 2, 3, 4, 5, 0, 0, 0, 1])
                .expect_ack(cmd::SOUND, 0, &[], &[20, 10, 1, 2, 3, 4, 5, 6, 7, 0])
                .expect_ack(cmd::SOUND, 0, &[], &[1, 2, 3]),
            |d| {
                let a = d.sound_settings().unwrap();
                assert_eq!(a.equalizer, [1, 2, 3, 4, 5]);
                assert_eq!(a.srs, 1);
                let b = d.sound_settings().unwrap();
                assert_eq!(b.equalizer, [1, 2, 3, 4, 5, 6, 7]);
                assert_eq!(b.srs, 0);
                assert!(matches!(d.sound_settings(), Err(Error::UnexpectedReply(_))));
            },
        );
    }

    #[test]
    fn motion_and_pixel_shift() {
        let amp = AutoMotionPlus {
            mode: MotionPlusMode::Custom,
            blur_reduction: 3,
            judder_reduction: 10,
        };
        let ps = PixelShift {
            on: true,
            horizontal: 2,
            vertical: 4,
            time: 1,
        };
        run(
            MockTransport::new()
                .expect_ack(cmd::AUTO_MOTION_PLUS, 0, &[4, 3, 10], &[4, 3, 10])
                .expect_ack(cmd::AUTO_MOTION_PLUS, 0, &[], &[4, 3, 10])
                .expect_ack(cmd::PIXEL_SHIFT, 0, &[1, 2, 4, 1], &[1, 2, 4, 1])
                .expect_ack(cmd::PIXEL_SHIFT, 0, &[], &[1, 2, 4, 1]),
            |d| {
                d.set_auto_motion_plus(amp).unwrap();
                assert_eq!(d.auto_motion_plus().unwrap(), amp);
                assert!(
                    d.set_auto_motion_plus(AutoMotionPlus {
                        blur_reduction: 11,
                        ..amp
                    })
                    .is_err()
                );
                d.set_pixel_shift(ps).unwrap();
                assert_eq!(d.pixel_shift().unwrap(), ps);
                assert!(d.set_pixel_shift(PixelShift { time: 0, ..ps }).is_err());
            },
        );
    }

    #[test]
    fn sensors() {
        run(
            MockTransport::new()
                .expect_ack(cmd::LIGHT_SENSOR, 0, &[], &[0x01, 0x2C])
                .expect_ack(cmd::HEATEX_TEMPERATURE, 0, &[], &[0xF6])
                .expect_ack(cmd::LED_PLATE_TEMPERATURE, 0, &[], &[45])
                .expect_ack(cmd::FINAL_DUTY, 0, &[], &[0x03, 0xE8]),
            |d| {
                assert_eq!(d.light_sensor().unwrap(), 300);
                assert_eq!(d.heatex_temperature().unwrap(), -10);
                assert_eq!(d.led_plate_temperature().unwrap(), 45);
                assert_eq!(d.final_duty().unwrap(), 1000);
            },
        );
    }

    #[test]
    fn ambient_osd_auto_source() {
        run(
            MockTransport::new()
                .expect_ack(cmd::AMBIENT_BRIGHTNESS, 0, &[1, 1, 70], &[1, 70])
                .expect_ack(cmd::AMBIENT_BRIGHTNESS, 0, &[0, 0, 0], &[0, 70])
                .expect_ack(cmd::AMBIENT_BRIGHTNESS, 0, &[], &[1, 70])
                .expect_ack(cmd::OSD_TYPE, 0, &[2, 0], &[0b1_1011])
                .expect_ack(cmd::OSD_TYPE, 0, &[], &[0b1_1011])
                .expect_ack(cmd::AUTO_SOURCE, 0, &[1, 0x21, 0x14], &[1, 0x21, 0x14])
                .expect_ack(cmd::AUTO_SOURCE, 0, &[], &[0, 0x21, 0x14]),
            |d| {
                d.set_ambient_brightness(true, Some(70)).unwrap();
                d.set_ambient_brightness(false, None).unwrap();
                assert_eq!(
                    d.ambient_brightness().unwrap(),
                    AmbientBrightness { on: true, lamp: 70 }
                );
                d.set_osd_type(OsdType::NoSignal, false).unwrap();
                let osd = d.osd_types().unwrap();
                assert!(osd.contains(OsdType::Source));
                assert!(!osd.contains(OsdType::NoSignal));
                assert!(osd.contains(OsdType::ScheduleChannel));
                d.set_auto_source(AutoSource {
                    primary_recovery: true,
                    primary: InputSource::Hdmi1,
                    secondary: InputSource::Pc,
                })
                .unwrap();
                assert!(!d.auto_source().unwrap().primary_recovery);
            },
        );
    }

    #[test]
    fn video_wall_model_packs_rows_high() {
        // python-samsung-mdc: byte = y * 16 + x.
        let m = VideoWallModel {
            columns: 4,
            rows: 2,
            position: 5,
        };
        run(
            MockTransport::new()
                .expect_ack(cmd::VIDEO_WALL_MODEL, 0, &[0x24, 5], &[0x24, 5])
                .expect_ack(cmd::VIDEO_WALL_MODEL, 0, &[], &[0x24, 5]),
            |d| {
                d.set_video_wall_model(m).unwrap();
                assert_eq!(d.video_wall_model().unwrap(), m);
                assert!(
                    d.set_video_wall_model(VideoWallModel { rows: 0, ..m })
                        .is_err()
                );
            },
        );
    }

    #[test]
    fn ticker_round_trip() {
        let t = Ticker {
            on: true,
            start: TimeOfDay::new(9, 0).unwrap(),
            end: TimeOfDay::new(17, 30).unwrap(),
            horizontal: TickerHorizontal::Center,
            vertical: TickerVertical::Bottom,
            motion: true,
            direction: TickerDirection::Left,
            speed: TickerSpeed::Fast,
            font_size: TickerFontSize::Large,
            foreground: TickerColor::White,
            background: TickerColor::Black,
            text_effect: TickerTextEffect::Off,
            opacity: TickerOpacity::Translucent,
            message: "Hi".into(),
        };
        let wire = [
            1, 9, 0, 1, 5, 30, 0, 0, 2, 1, 0, 2, 2, 1, 0, 5, 2, b'H', b'i',
        ];
        run(
            MockTransport::new()
                .expect_ack(cmd::TICKER, 0, &wire, &wire)
                .expect_ack(cmd::TICKER, 0, &[], &wire),
            |d| {
                d.set_ticker(&t).unwrap();
                assert_eq!(d.ticker().unwrap(), t);
            },
        );
    }

    #[test]
    fn strings() {
        run(
            MockTransport::new()
                .expect_ack(
                    cmd::NETWORK_AP_CONFIG,
                    0,
                    &[0, 3, b'n', b'e', b't', 1, 2, b'p', b'w'],
                    &[],
                )
                .expect_ack(cmd::MAGICINFO_CHANNEL, 0, &[0x01, 0x02], &[0x01, 0x02])
                .expect_ack(cmd::MAGICINFO_SERVER, 0, &[], b"http://m:80\0")
                .expect_ack(cmd::LAUNCHER_URL, 0, b"http://x", b"http://x")
                .expect_ack(cmd::CONTENT_DOWNLOAD, 0, &[0x80, 3, b'u', b'r', b'l'], &[]),
            |d| {
                d.add_wifi_network("net", "pw").unwrap();
                d.set_magicinfo_channel(0x0102).unwrap();
                assert_eq!(d.magicinfo_server().unwrap(), "http://m:80");
                d.set_launcher_url("http://x").unwrap();
                d.download_content("url").unwrap();
            },
        );
    }
}
