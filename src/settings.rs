//! Typed get/set for every single-byte MDC setting in spec v15.0.
//!
//! Each setting is one byte on the wire: an on/off flag, a level with a
//! range, or one of a set of named values. Value tables are from MDC
//! spec v15.0 (2020-11-06), cross-checked with python-samsung-mdc
//! where it implements the command. Support varies by model: a model
//! without the feature answers [`Error::Nak`].

use crate::Display;
use crate::commands as cmd;
use crate::protocol::{Error, Result};
use crate::transport::Transport;
use crate::types::{InputSource, wire_enum};

wire_enum! {
    /// Screen mode (`0x18`).
    ScreenMode {
        /// 16:9.
        Wide16x9 = 0x01 => "16_9",
        /// Zoom.
        Zoom = 0x04 => "zoom",
        /// 4:3.
        Standard4x3 = 0x0B => "4_3",
        /// Wide zoom.
        WideZoom = 0x31 => "wide_zoom",
    }
}

wire_enum! {
    /// Screen orientation (`0x1C:83`, `0xC8:81`, `0xC8:82`, `0xC8:84`).
    Orientation {
        /// Landscape.
        Landscape = 0x00 => "landscape",
        /// Portrait, rotated 270°.
        Portrait270 = 0x01 => "portrait_270",
        /// Landscape, rotated 180°.
        Landscape180 = 0x02 => "landscape_180",
        /// Portrait, rotated 90°.
        Portrait90 = 0x03 => "portrait_90",
    }
}

wire_enum! {
    /// LED picture size (`0x21:01`).
    LedPictureSize {
        /// Original.
        Original = 0x00 => "original",
        /// Custom.
        Custom = 0x01 => "custom",
    }
}

wire_enum! {
    /// Output resolution (`0x21:08`).
    OutputResolution {
        /// Full HD.
        Fhd = 0x00 => "fhd",
        /// Ultra HD.
        Uhd = 0x01 => "uhd",
    }
}

wire_enum! {
    /// Live mode (`0x21:09`).
    LiveMode {
        /// Normal.
        Normal = 0x00 => "normal",
        /// Live.
        Live = 0x01 => "live",
    }
}

wire_enum! {
    /// Off/low/medium/high strength (`0x21:0A` HDR dynamic range
    /// extension, `0x87` dynamic contrast, `0x95` black adjust).
    Strength {
        /// Off.
        Off = 0x00 => "off",
        /// Low (on).
        Low = 0x01 => "low",
        /// Medium.
        Medium = 0x02 => "medium",
        /// High.
        High = 0x03 => "high",
    }
}

wire_enum! {
    /// Dynamic backlight (`0x21:51`).
    DynamicBacklight {
        /// Off.
        Off = 0x00 => "off",
        /// Low (on).
        Low = 0x01 => "low",
        /// Standard.
        Standard = 0x02 => "standard",
        /// High.
        High = 0x03 => "high",
    }
}

wire_enum! {
    /// Off/on/auto (`0x21:52` fit to screen, `0x8C:81` frame alignment).
    OffOnAuto {
        /// Off.
        Off = 0x00 => "off",
        /// On.
        On = 0x01 => "on",
        /// Auto.
        Auto = 0x02 => "auto",
    }
}

wire_enum! {
    /// HDR transfer function (`0x21:54`).
    GammaMode {
        /// Hybrid log-gamma.
        Hlg = 0x00 => "hlg",
        /// SMPTE ST 2084 (PQ).
        St2084 = 0x01 => "st2084",
        /// ITU-R BT.1886.
        Bt1886 = 0x02 => "bt1886",
        /// S curve.
        SCurve = 0x03 => "s_curve",
    }
}

wire_enum! {
    /// Black equaliser (`0x21:55`).
    BlackEqualizer {
        /// Off.
        Off = 0x00 => "off",
        /// Low.
        Low = 0x01 => "low",
        /// High.
        High = 0x02 => "high",
    }
}

wire_enum! {
    /// PIP size (`0x42`).
    PipSize {
        /// PIP off (get only).
        Off = 0x00 => "off",
        /// Double 1 (double window).
        Double1 = 0x04 => "double_1",
        /// Double 2 (double wide).
        Double2 = 0x05 => "double_2",
        /// Medium.
        Medium = 0x06 => "medium",
        /// Large.
        Large = 0x07 => "large",
        /// Small.
        Small = 0x08 => "small",
        /// Double 3 (picture-outside-picture).
        Double3 = 0x09 => "double_3",
        /// Custom.
        Custom = 0x10 => "custom",
    }
}

wire_enum! {
    /// PIP position (`0x43`).
    PipPosition {
        /// PIP off (get only).
        Off = 0x00 => "off",
        /// Upper left.
        UpperLeft = 0x01 => "upper_left",
        /// Upper right.
        UpperRight = 0x02 => "upper_right",
        /// Lower right.
        LowerRight = 0x03 => "lower_right",
        /// Lower left.
        LowerLeft = 0x04 => "lower_left",
    }
}

wire_enum! {
    /// Which picture's sound plays (`0x47`, `0x65`).
    SoundSource {
        /// The PIP (sub) picture.
        Sub = 0x00 => "sub",
        /// The main picture.
        Main = 0x01 => "main",
    }
}

wire_enum! {
    /// Auto volume (`0x48`).
    AutoVolume {
        /// Off.
        Off = 0x00 => "off",
        /// Normal (on).
        Normal = 0x01 => "normal",
        /// Night.
        Night = 0x02 => "night",
    }
}

wire_enum! {
    /// Safety screen pattern to run now (`0x59`). Signal pattern and all
    /// white work on PDP models only.
    SafetyScreen {
        /// Off.
        Off = 0x00 => "off",
        /// Signal pattern.
        SignalPattern = 0x01 => "signal_pattern",
        /// All white.
        AllWhite = 0x02 => "all_white",
        /// Scroll.
        Scroll = 0x03 => "scroll",
        /// Bar.
        Bar = 0x04 => "bar",
        /// Eraser.
        Eraser = 0x06 => "eraser",
        /// Pixel.
        Pixel = 0x07 => "pixel",
        /// Rolling bar.
        RollingBar = 0x10 => "rolling_bar",
        /// Fading screen.
        FadingScreen = 0x11 => "fading_screen",
    }
}

wire_enum! {
    /// Video wall scaling (`0x5C`).
    VideoWallMode {
        /// Keep the source's aspect ratio.
        Natural = 0x00 => "natural",
        /// Stretch to fill the wall.
        Full = 0x01 => "full",
    }
}

wire_enum! {
    /// Speaker (`0x68`).
    Speaker {
        /// Built-in speakers.
        Internal = 0x00 => "internal",
        /// External speakers.
        External = 0x01 => "external",
    }
}

wire_enum! {
    /// Digital noise reduction (`0x73`).
    DigitalNr {
        /// Off.
        Off = 0x00 => "off",
        /// Low (on).
        Low = 0x01 => "low",
        /// Medium.
        Medium = 0x02 => "medium",
        /// High.
        High = 0x03 => "high",
        /// Auto.
        Auto = 0x04 => "auto",
        /// Auto visualisation.
        AutoVisualization = 0x05 => "auto_visualization",
    }
}

wire_enum! {
    /// PC colour tone (`0x75`).
    PcColorTone {
        /// Custom.
        Custom = 0x00 => "custom",
        /// Cool.
        Cool = 0x01 => "cool",
        /// Normal.
        Normal = 0x02 => "normal",
        /// Warm.
        Warm = 0x03 => "warm",
        /// Off.
        Off = 0x50 => "off",
    }
}

wire_enum! {
    /// Film mode (`0x79`).
    FilmMode {
        /// Off.
        Off = 0x00 => "off",
        /// Auto 1.
        Auto1 = 0x01 => "auto_1",
        /// Auto 2.
        Auto2 = 0x02 => "auto_2",
        /// Cinema smooth.
        CinemaSmooth = 0x03 => "cinema_smooth",
    }
}

wire_enum! {
    /// Fan control (`0x8F`).
    FanControl {
        /// Manual speed (see `fan_speed`).
        Manual = 0x00 => "manual",
        /// Automatic.
        Auto = 0x01 => "auto",
        /// Off.
        Off = 0x02 => "off",
        /// On.
        On = 0x03 => "on",
    }
}

wire_enum! {
    /// HDMI black level (`0x94`).
    HdmiBlackLevel {
        /// Normal.
        Normal = 0x00 => "normal",
        /// Low.
        Low = 0x01 => "low",
        /// Auto.
        Auto = 0x02 => "auto",
    }
}

wire_enum! {
    /// Gamma (`0x96`).
    Gamma {
        /// Natural.
        Natural = 0x00 => "natural",
        /// Mode 1.
        Mode1 = 0x01 => "mode_1",
        /// Mode 2.
        Mode2 = 0x02 => "mode_2",
        /// Mode 3.
        Mode3 = 0x03 => "mode_3",
        /// Mode 4.
        Mode4 = 0x04 => "mode_4",
        /// Mode 5.
        Mode5 = 0x05 => "mode_5",
        /// Custom.
        Custom = 0x20 => "custom",
    }
}

wire_enum! {
    /// Colour space (`0x9D`).
    ColorSpace {
        /// Auto.
        Auto = 0x00 => "auto",
        /// Native.
        Native = 0x01 => "native",
        /// Custom.
        Custom = 0x02 => "custom",
        /// DCI-P3.
        DciP3 = 0x03 => "dci_p3",
        /// Adobe RGB.
        AdobeRgb = 0x04 => "adobe_rgb",
        /// BT.709.
        Bt709 = 0x05 => "bt709",
    }
}

wire_enum! {
    /// Label for the current input (`0xAF`, "edit name").
    InputLabel {
        /// None.
        None = 0x00 => "none",
        /// VCR.
        Vcr = 0x01 => "vcr",
        /// DVD.
        Dvd = 0x02 => "dvd",
        /// Cable set-top box.
        CableStb = 0x03 => "cable_stb",
        /// Satellite set-top box.
        SatelliteStb = 0x04 => "satellite_stb",
        /// PVR set-top box.
        PvrStb = 0x05 => "pvr_stb",
        /// AV receiver.
        AvReceiver = 0x06 => "av_receiver",
        /// Game console.
        Game = 0x07 => "game",
        /// Camcorder.
        Camcorder = 0x08 => "camcorder",
        /// PC.
        Pc = 0x09 => "pc",
        /// DVI PC.
        DviPc = 0x0A => "dvi_pc",
        /// DVI devices.
        DviDevices = 0x0B => "dvi_devices",
        /// TV.
        Tv = 0x0C => "tv",
        /// IPTV.
        Iptv = 0x0D => "iptv",
        /// Blu-ray.
        BluRay = 0x0E => "blu_ray",
        /// HD DVD.
        HdDvd = 0x0F => "hd_dvd",
        /// DMA.
        Dma = 0x10 => "dma",
        /// DVD receiver.
        DvdReceiver = 0x11 => "dvd_receiver",
        /// HD set-top box.
        HdStb = 0x12 => "hd_stb",
        /// DVD combo.
        DvdCombo = 0x13 => "dvd_combo",
        /// DHR.
        Dhr = 0x14 => "dhr",
    }
}

wire_enum! {
    /// `DisplayPort` daisy chain (`0xB1`).
    DaisyChain {
        /// Every display shows the same picture.
        Clone = 0x00 => "clone",
        /// The picture spans the displays.
        Expand = 0x01 => "expand",
    }
}

wire_enum! {
    /// What plays content (`0xC7:81`).
    LauncherMode {
        /// `MagicInfo`.
        MagicInfo = 0x00 => "magic_info",
        /// URL Launcher.
        UrlLauncher = 0x01 => "url_launcher",
        /// `MagicIWB`.
        MagicIwb = 0x02 => "magic_iwb",
    }
}

wire_enum! {
    /// Aspect ratio when rotated (`0xC8:83`).
    RotatedAspect {
        /// Full screen.
        FullScreen = 0x00 => "full_screen",
        /// Original.
        Original = 0x01 => "original",
    }
}

wire_enum! {
    /// On-screen menu size (`0xC8:85`).
    MenuSize {
        /// Original.
        Original = 0x00 => "original",
        /// Medium.
        Medium = 0x01 => "medium",
        /// Small.
        Small = 0x02 => "small",
    }
}

wire_enum! {
    /// Sound with an HDMI source (`0xC9:81`).
    HdmiSound {
        /// Audio from the HDMI signal.
        Hdmi = 0x00 => "hdmi",
        /// Audio from the audio input.
        AudioIn = 0x01 => "audio_in",
    }
}

wire_enum! {
    /// SBOX installation (`0xCA:60`).
    SboxMode {
        /// Indoor.
        Indoor = 0x00 => "indoor",
        /// Outdoor.
        Outdoor = 0x01 => "outdoor",
    }
}

wire_enum! {
    /// Dimming mode (`0xCA:61`).
    DimmingMode {
        /// Auto.
        Auto = 0x00 => "auto",
        /// Light sensor.
        LightSensor = 0x01 => "light_sensor",
        /// Sunrise and sunset at the configured location.
        SunriseSunset = 0x02 => "sunrise_sunset",
        /// Off.
        Off = 0x03 => "off",
    }
}

wire_enum! {
    /// Power button behaviour (`0xCA:91`).
    PowerButton {
        /// Power on only.
        OnOnly = 0x00 => "on_only",
        /// Power on and off.
        OnOff = 0x01 => "on_off",
    }
}

wire_enum! {
    /// Where video wall settings apply (`0xE4`).
    ApplyTo {
        /// The current source.
        CurrentSource = 0x00 => "current_source",
        /// `MagicInfo` Player S.
        MagicInfoPlayer = 0x01 => "magic_info_player",
    }
}

wire_enum! {
    /// White balance mode (`0xFE:62`).
    WhiteBalanceMode {
        /// Custom.
        Custom = 0x00 => "custom",
        /// Color Expert.
        ColorExpert = 0x01 => "color_expert",
    }
}

/// `$get` reads an on/off flag; `$set` writes it.
macro_rules! on_off {
    ($what:literal, $get:ident, $set:ident, $cmd:expr) => {
        #[doc = concat!("Whether ", $what, " is on.")]
        pub fn $get(&mut self) -> Result<bool> {
            self.get_bool($cmd)
        }
        #[doc = concat!("Turn ", $what, " on or off.")]
        pub fn $set(&mut self, on: bool) -> Result<()> {
            self.set_bool($cmd, on)
        }
    };
}

/// A level checked against `$min..=$max` before it is sent.
macro_rules! level {
    ($what:literal, $get:ident, $set:ident, $cmd:expr, $min:literal, $max:literal) => {
        #[doc = concat!($what, ", ", stringify!($min), "-", stringify!($max), ".")]
        pub fn $get(&mut self) -> Result<u8> {
            self.get_byte($cmd)
        }
        #[doc = concat!("Set ", $what, ", ", stringify!($min), "-", stringify!($max), ".")]
        pub fn $set(&mut self, value: u8) -> Result<()> {
            check_range($cmd, value, $min, $max)?;
            self.set_byte($cmd, value)
        }
    };
}

/// A raw byte whose range the spec leaves to the model.
macro_rules! value {
    ($what:literal, $get:ident, $set:ident, $cmd:expr) => {
        #[doc = concat!($what, ". The valid range depends on the model.")]
        pub fn $get(&mut self) -> Result<u8> {
            self.get_byte($cmd)
        }
        #[doc = concat!("Set ", $what, ". The valid range depends on the model.")]
        pub fn $set(&mut self, value: u8) -> Result<()> {
            self.set_byte($cmd, value)
        }
    };
}

/// One of a [`wire_enum!`] type.
macro_rules! choice {
    ($what:literal, $get:ident, $set:ident, $cmd:expr, $ty:ty) => {
        #[doc = concat!($what, ".")]
        pub fn $get(&mut self) -> Result<$ty> {
            self.get_byte($cmd).map(<$ty>::from_value)
        }
        #[doc = concat!("Set ", $what, ".")]
        pub fn $set(&mut self, value: $ty) -> Result<()> {
            self.set_byte($cmd, value.value())
        }
    };
}

fn check_range(command: crate::protocol::Command, value: u8, min: u8, max: u8) -> Result<()> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(Error::InvalidArgument(format!(
            "{command}: {value} not in {min}..={max}"
        )))
    }
}

impl<T: Transport> Display<T> {
    // Picture.
    choice!(
        "Screen mode",
        screen_mode,
        set_screen_mode,
        cmd::SCREEN_MODE,
        ScreenMode
    );
    on_off!("the still (freeze) picture", still, set_still, cmd::STILL);
    choice!(
        "LED picture size",
        led_picture_size,
        set_led_picture_size,
        cmd::LED_PICTURE_SIZE,
        LedPictureSize
    );
    on_off!(
        "HDR inverse tone mapping",
        hdr_inverse_tone_mapping,
        set_hdr_inverse_tone_mapping,
        cmd::HDR_INVERSE_TONE_MAPPING
    );
    on_off!(
        "HDR dynamic peaking",
        hdr_dynamic_peaking,
        set_hdr_dynamic_peaking,
        cmd::HDR_DYNAMIC_PEAKING
    );
    on_off!(
        "HDR colour mapping",
        hdr_color_mapping,
        set_hdr_color_mapping,
        cmd::HDR_COLOR_MAPPING
    );
    on_off!(
        "picture size fit to screen",
        picture_fit_to_screen,
        set_picture_fit_to_screen,
        cmd::PICTURE_FIT_TO_SCREEN
    );
    choice!(
        "FHD/UHD output",
        output_resolution,
        set_output_resolution,
        cmd::OUTPUT_RESOLUTION,
        OutputResolution
    );
    choice!(
        "Live mode",
        live_mode,
        set_live_mode,
        cmd::LIVE_MODE,
        LiveMode
    );
    choice!(
        "HDR dynamic range extension",
        hdr_dynamic_range_extension,
        set_hdr_dynamic_range_extension,
        cmd::HDR_DYNAMIC_RANGE_EXTENSION,
        Strength
    );
    on_off!(
        "colour enhancement",
        color_enhancement,
        set_color_enhancement,
        cmd::COLOR_ENHANCEMENT
    );
    choice!(
        "Dynamic backlight",
        dynamic_backlight,
        set_dynamic_backlight,
        cmd::DYNAMIC_BACKLIGHT,
        DynamicBacklight
    );
    choice!(
        "Fit to screen",
        fit_to_screen,
        set_fit_to_screen,
        cmd::FIT_TO_SCREEN,
        OffOnAuto
    );
    on_off!(
        "uniformity correction",
        uniformity,
        set_uniformity,
        cmd::UNIFORMITY
    );
    choice!(
        "HDR gamma mode",
        gamma_mode,
        set_gamma_mode,
        cmd::GAMMA_MODE,
        GammaMode
    );
    choice!(
        "Black equaliser",
        black_equalizer,
        set_black_equalizer,
        cmd::BLACK_EQUALIZER,
        BlackEqualizer
    );
    on_off!("HDR+", hdr_plus, set_hdr_plus, cmd::HDR_PLUS);
    level!(
        "RGB contrast",
        rgb_contrast,
        set_rgb_contrast,
        cmd::RGB_CONTRAST,
        0,
        100
    );
    level!(
        "RGB brightness",
        rgb_brightness,
        set_rgb_brightness,
        cmd::RGB_BRIGHTNESS,
        0,
        100
    );
    on_off!("inverse picture", inverse, set_inverse, cmd::INVERSE);
    choice!(
        "Digital noise reduction",
        digital_nr,
        set_digital_nr,
        cmd::DIGITAL_NR,
        DigitalNr
    );
    choice!(
        "PC colour tone",
        pc_color_tone,
        set_pc_color_tone,
        cmd::PC_COLOR_TONE,
        PcColorTone
    );
    on_off!(
        "auto adjustment on source change",
        auto_auto_adjustment,
        set_auto_auto_adjustment,
        cmd::AUTO_AUTO_ADJUSTMENT
    );
    choice!(
        "Film mode",
        film_mode,
        set_film_mode,
        cmd::FILM_MODE,
        FilmMode
    );
    on_off!(
        "the brightness sensor",
        brightness_sensor,
        set_brightness_sensor,
        cmd::BRIGHTNESS_SENSOR
    );
    choice!(
        "Dynamic contrast",
        dynamic_contrast,
        set_dynamic_contrast,
        cmd::DYNAMIC_CONTRAST,
        Strength
    );
    on_off!("game mode", game_mode, set_game_mode, cmd::GAME_MODE);
    choice!(
        "HDMI black level",
        hdmi_black_level,
        set_hdmi_black_level,
        cmd::HDMI_BLACK_LEVEL,
        HdmiBlackLevel
    );
    choice!(
        "Black adjust",
        black_adjust,
        set_black_adjust,
        cmd::BLACK_ADJUST,
        Strength
    );
    choice!("Gamma", gamma, set_gamma, cmd::GAMMA, Gamma);
    on_off!(
        "edge enhancement",
        edge_enhancement,
        set_edge_enhancement,
        cmd::EDGE_ENHANCEMENT
    );
    choice!(
        "Colour space",
        color_space,
        set_color_space,
        cmd::COLOR_SPACE,
        ColorSpace
    );
    on_off!("xvYCC", xvycc, set_xvycc, cmd::XVYCC);
    choice!(
        "White balance mode",
        white_balance_mode,
        set_white_balance_mode,
        cmd::WHITE_BALANCE_MODE,
        WhiteBalanceMode
    );
    value!(
        "White balance red gain",
        wb_red_gain,
        set_wb_red_gain,
        cmd::WB_RED_GAIN
    );
    value!(
        "White balance green gain",
        wb_green_gain,
        set_wb_green_gain,
        cmd::WB_GREEN_GAIN
    );
    value!(
        "White balance blue gain",
        wb_blue_gain,
        set_wb_blue_gain,
        cmd::WB_BLUE_GAIN
    );
    value!(
        "White balance red offset",
        wb_red_offset,
        set_wb_red_offset,
        cmd::WB_RED_OFFSET
    );
    value!(
        "White balance green offset",
        wb_green_offset,
        set_wb_green_offset,
        cmd::WB_GREEN_OFFSET
    );
    value!(
        "White balance blue offset",
        wb_blue_offset,
        set_wb_blue_offset,
        cmd::WB_BLUE_OFFSET
    );

    // Picture-in-picture.
    on_off!("picture-in-picture", pip, set_pip, cmd::PIP);
    choice!("PIP size", pip_size, set_pip_size, cmd::PIP_SIZE, PipSize);
    choice!(
        "PIP position",
        pip_position,
        set_pip_position,
        cmd::PIP_POSITION,
        PipPosition
    );
    choice!(
        "PIP source (only while PIP is on)",
        pip_source,
        set_pip_source,
        cmd::PIP_SOURCE,
        InputSource
    );

    // Sound.
    choice!(
        "Which picture's sound plays",
        sound_select,
        set_sound_select,
        cmd::SOUND_SELECT,
        SoundSource
    );
    choice!(
        "Which picture's sound plays (older code `0x47`)",
        sound_select_legacy,
        set_sound_select_legacy,
        cmd::SOUND_SELECT_LEGACY,
        SoundSource
    );
    choice!(
        "Auto volume",
        auto_volume,
        set_auto_volume,
        cmd::AUTO_VOLUME,
        AutoVolume
    );
    choice!(
        "Speaker",
        speaker,
        set_speaker,
        cmd::SPEAKER_SELECT,
        Speaker
    );
    on_off!("SRS TruSurround XT", srs_tsxt, set_srs_tsxt, cmd::SRS_TSXT);
    on_off!(
        "video conference sound mode",
        video_conference_sound,
        set_video_conference_sound,
        cmd::VIDEO_CONFERENCE_SOUND
    );
    choice!(
        "HDMI sound source",
        hdmi_sound,
        set_hdmi_sound,
        cmd::HDMI_SOUND,
        HdmiSound
    );
    level!(
        "Equaliser 100 Hz (10 is flat)",
        eq_100hz,
        set_eq_100hz,
        cmd::EQ_100HZ,
        0,
        20
    );
    level!(
        "Equaliser 200 Hz (10 is flat)",
        eq_200hz,
        set_eq_200hz,
        cmd::EQ_200HZ,
        0,
        20
    );
    level!(
        "Equaliser 300 Hz (10 is flat)",
        eq_300hz,
        set_eq_300hz,
        cmd::EQ_300HZ,
        0,
        20
    );
    level!(
        "Equaliser 500 Hz (10 is flat)",
        eq_500hz,
        set_eq_500hz,
        cmd::EQ_500HZ,
        0,
        20
    );
    level!(
        "Equaliser 1 kHz (10 is flat)",
        eq_1khz,
        set_eq_1khz,
        cmd::EQ_1KHZ,
        0,
        20
    );
    level!(
        "Equaliser 2 kHz (10 is flat)",
        eq_2khz,
        set_eq_2khz,
        cmd::EQ_2KHZ,
        0,
        20
    );
    level!(
        "Equaliser 3 kHz (10 is flat)",
        eq_3khz,
        set_eq_3khz,
        cmd::EQ_3KHZ,
        0,
        20
    );
    level!(
        "Equaliser 5 kHz (10 is flat)",
        eq_5khz,
        set_eq_5khz,
        cmd::EQ_5KHZ,
        0,
        20
    );
    level!(
        "Equaliser 10 kHz (10 is flat)",
        eq_10khz,
        set_eq_10khz,
        cmd::EQ_10KHZ,
        0,
        20
    );

    // Power, energy and environment.
    on_off!(
        "energy saving (LFD)",
        energy_saving_lfd,
        set_energy_saving_lfd,
        cmd::ENERGY_SAVING_LFD
    );
    on_off!(
        "auto power off after 4 hours",
        auto_power_off,
        set_auto_power_off,
        cmd::AUTO_POWER_OFF
    );
    on_off!(
        "the brightness limit",
        brightness_limit,
        set_brightness_limit,
        cmd::BRIGHTNESS_LIMIT
    );
    on_off!(
        "power off after 15 minutes without signal",
        no_signal_power_off,
        set_no_signal_power_off,
        cmd::NO_SIGNAL_POWER_OFF
    );
    value!(
        "Power-on delay in seconds",
        power_on_delay,
        set_power_on_delay,
        cmd::POWER_ON_DELAY
    );
    on_off!(
        "powering the PC module on with the display",
        synced_power_on,
        set_synced_power_on,
        cmd::SYNCED_POWER_ON
    );
    on_off!(
        "powering the PC module off with the display",
        synced_power_off,
        set_synced_power_off,
        cmd::SYNCED_POWER_OFF
    );
    choice!(
        "Power button behaviour",
        power_button,
        set_power_button,
        cmd::POWER_BUTTON,
        PowerButton
    );
    on_off!(
        "outdoor mode",
        outdoor_mode,
        set_outdoor_mode,
        cmd::OUTDOOR_MODE
    );
    level!(
        "Internal heat-exchanger fan speed",
        heatex_fan_speed,
        set_heatex_fan_speed,
        cmd::HEATEX_FAN_SPEED,
        0,
        100
    );
    level!(
        "Fan speed",
        fan_speed,
        set_fan_speed,
        cmd::FAN_SPEED,
        0,
        100
    );
    choice!(
        "Fan control",
        fan_control,
        set_fan_control,
        cmd::FAN_CONTROL,
        FanControl
    );
    level!(
        "Temperature limit in °C",
        temperature_limit,
        set_temperature_limit,
        cmd::TEMPERATURE_LIMIT,
        75,
        124
    );
    choice!(
        "Dimming mode",
        dimming_mode,
        set_dimming_mode,
        cmd::DIMMING_MODE,
        DimmingMode
    );
    on_off!(
        "constant brightness at night",
        night_time_constant_brightness,
        set_night_time_constant_brightness,
        cmd::NIGHT_TIME_CONSTANT_BRIGHTNESS
    );
    level!(
        "Brightness change period in minutes",
        brightness_change_period,
        set_brightness_change_period,
        cmd::BRIGHTNESS_CHANGE_PERIOD,
        10,
        70
    );
    value!(
        "Minimum backlight for the eco sensor",
        eco_sensor_min_backlight,
        set_eco_sensor_min_backlight,
        cmd::ECO_SENSOR_MIN_BACKLIGHT
    );

    // Inputs, menus and control.
    on_off!("HDMI-CEC", cec, set_cec, cmd::CEC);
    on_off!(
        "auto source switching",
        auto_source_switch,
        set_auto_source_switch,
        cmd::AUTO_SOURCE_SWITCH
    );
    on_off!(
        "the touch control admin lock",
        touch_admin_lock,
        set_touch_admin_lock,
        cmd::TOUCH_ADMIN_LOCK
    );
    on_off!("DICOM mode", dicom_mode, set_dicom_mode, cmd::DICOM_MODE);
    choice!(
        "Label of the current input",
        input_label,
        set_input_label,
        cmd::EDIT_NAME,
        InputLabel
    );
    choice!(
        "DisplayPort daisy chain mode",
        dp_daisy_chain,
        set_dp_daisy_chain,
        cmd::DP_DAISY_CHAIN,
        DaisyChain
    );
    choice!(
        "Launcher mode",
        launcher_mode,
        set_launcher_mode,
        cmd::LAUNCHER_PLAY_VIA,
        LauncherMode
    );
    choice!(
        "MagicInfo content orientation",
        magicinfo_content_orientation,
        set_magicinfo_content_orientation,
        cmd::MAGICINFO_CONTENT_ORIENTATION,
        Orientation
    );
    choice!(
        "Menu orientation",
        menu_orientation,
        set_menu_orientation,
        cmd::OSD_MENU_ORIENTATION,
        Orientation
    );
    choice!(
        "Source content orientation",
        source_orientation,
        set_source_orientation,
        cmd::OSD_SOURCE_ORIENTATION,
        Orientation
    );
    choice!(
        "Aspect ratio when rotated",
        rotated_aspect,
        set_rotated_aspect,
        cmd::OSD_ROTATED_ASPECT,
        RotatedAspect
    );
    choice!(
        "PIP orientation",
        pip_orientation,
        set_pip_orientation,
        cmd::OSD_PIP_ORIENTATION,
        Orientation
    );
    choice!(
        "Menu size",
        menu_size,
        set_menu_size,
        cmd::OSD_MENU_SIZE,
        MenuSize
    );

    // Video wall.
    on_off!(
        "the video wall",
        video_wall,
        set_video_wall,
        cmd::VIDEO_WALL
    );
    choice!(
        "Video wall scaling",
        video_wall_mode,
        set_video_wall_mode,
        cmd::VIDEO_WALL_MODE,
        VideoWallMode
    );
    choice!(
        "Video wall frame alignment",
        frame_alignment,
        set_frame_alignment,
        cmd::FRAME_ALIGNMENT,
        OffOnAuto
    );
    choice!(
        "Where video wall settings apply",
        video_wall_apply_to,
        set_video_wall_apply_to,
        cmd::VIDEO_WALL_APPLY_TO,
        ApplyTo
    );

    /// Safety screen pattern running now.
    pub fn safety_screen(&mut self) -> Result<SafetyScreen> {
        self.get_byte(cmd::SAFETY_SCREEN_RUN)
            .map(SafetyScreen::from_value)
    }

    /// Run a safety screen pattern now, or stop it with
    /// [`SafetyScreen::Off`].
    pub fn run_safety_screen(&mut self, pattern: SafetyScreen) -> Result<()> {
        self.set_byte(cmd::SAFETY_SCREEN_RUN, pattern.value())
    }

    /// SBOX installation (get only).
    pub fn sbox_mode(&mut self) -> Result<SboxMode> {
        self.get_byte(cmd::SBOX_MODE).map(SboxMode::from_value)
    }

    /// Whether the screen is muted (picture blanked). Not documented in
    /// spec v15.0; from python-samsung-mdc, where `0x00` is muted and
    /// `0xFF` is not.
    pub fn screen_mute(&mut self) -> Result<bool> {
        self.get_byte(cmd::SCREEN_MUTE).map(|b| b == 0x00)
    }

    /// Mute (blank) or unmute the picture. See [`screen_mute`](Self::screen_mute).
    pub fn set_screen_mute(&mut self, muted: bool) -> Result<()> {
        self.set_byte(cmd::SCREEN_MUTE, if muted { 0x00 } else { 0xFF })
    }

    // Actions (set only).

    /// Close the on-screen menu.
    pub fn clear_menu(&mut self) -> Result<()> {
        self.set_byte(cmd::CLEAR_MENU, 0x00)
    }

    /// Run auto adjustment (PC and BNC sources).
    pub fn auto_adjust(&mut self) -> Result<()> {
        self.set_byte(cmd::AUTO_ADJUSTMENT, 0x00)
    }

    /// Run user auto colour (`true`) or reset it (`false`).
    pub fn user_auto_color(&mut self, run: bool) -> Result<()> {
        self.set_bool(cmd::USER_AUTO_COLOR, run)
    }

    /// One coarse adjustment step up (`true`) or down (PC source).
    pub fn step_coarse(&mut self, up: bool) -> Result<()> {
        self.set_bool(cmd::COARSE, up)
    }

    /// One fine adjustment step up (`true`) or down (PC source).
    pub fn step_fine(&mut self, up: bool) -> Result<()> {
        self.set_bool(cmd::FINE, up)
    }

    /// Move the picture one step right (`true`) or left (PC source).
    pub fn step_h_position(&mut self, right: bool) -> Result<()> {
        self.set_bool(cmd::H_POSITION, right)
    }

    /// Move the picture one step down (`true`) or up (PC source).
    pub fn step_v_position(&mut self, down: bool) -> Result<()> {
        self.set_bool(cmd::V_POSITION, down)
    }

    /// One channel up (`true`) or down.
    pub fn step_channel(&mut self, up: bool) -> Result<()> {
        self.set_byte(cmd::CHANNEL_CHANGE, u8::from(!up))
    }

    /// Start (`true`) or end Auto ID setting on a daisy chain.
    pub fn auto_id_setting(&mut self, start: bool) -> Result<()> {
        self.set_byte(cmd::AUTO_ID_SETTING, u8::from(!start))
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
    fn on_off_and_levels() {
        run(
            MockTransport::new()
                .expect_ack(cmd::GAME_MODE, 0, &[], &[1])
                .expect_ack(cmd::GAME_MODE, 0, &[0], &[0])
                .expect_ack(cmd::EQ_200HZ, 0, &[], &[10])
                .expect_ack(cmd::EQ_200HZ, 0, &[20], &[20])
                .expect_ack(cmd::TEMPERATURE_LIMIT, 0, &[80], &[80])
                .expect_ack(cmd::CEC, 0, &[1], &[1]),
            |d| {
                assert!(d.game_mode().unwrap());
                d.set_game_mode(false).unwrap();
                assert_eq!(d.eq_200hz().unwrap(), 10);
                d.set_eq_200hz(20).unwrap();
                assert!(matches!(d.set_eq_200hz(21), Err(Error::InvalidArgument(_))));
                assert!(d.set_temperature_limit(74).is_err());
                d.set_temperature_limit(80).unwrap();
                d.set_cec(true).unwrap();
            },
        );
    }

    #[test]
    fn choices() {
        run(
            MockTransport::new()
                .expect_ack(cmd::SCREEN_MODE, 0, &[], &[0x31])
                .expect_ack(cmd::GAMMA, 0, &[0x20], &[0x20])
                .expect_ack(cmd::OSD_MENU_ORIENTATION, 0, &[], &[0x01])
                .expect_ack(cmd::DIMMING_MODE, 0, &[0x02], &[0x02])
                .expect_ack(cmd::PIP_SOURCE, 0, &[0x21], &[0x21])
                .expect_ack(cmd::PC_COLOR_TONE, 0, &[], &[0x50]),
            |d| {
                assert_eq!(d.screen_mode().unwrap(), ScreenMode::WideZoom);
                d.set_gamma(Gamma::Custom).unwrap();
                assert_eq!(d.menu_orientation().unwrap(), Orientation::Portrait270);
                d.set_dimming_mode(DimmingMode::SunriseSunset).unwrap();
                d.set_pip_source(InputSource::Hdmi1).unwrap();
                assert_eq!(d.pc_color_tone().unwrap(), PcColorTone::Off);
            },
        );
    }

    #[test]
    fn actions_and_inverted_values() {
        run(
            MockTransport::new()
                .expect_ack(cmd::CLEAR_MENU, 0, &[0], &[0])
                .expect_ack(cmd::AUTO_ADJUSTMENT, 0, &[0], &[0])
                .expect_ack(cmd::CHANNEL_CHANGE, 0, &[0], &[0])
                .expect_ack(cmd::AUTO_ID_SETTING, 0, &[1], &[1])
                .expect_ack(cmd::H_POSITION, 0, &[1], &[1])
                .expect_ack(cmd::SCREEN_MUTE, 0, &[], &[0x00])
                .expect_ack(cmd::SCREEN_MUTE, 0, &[0xFF], &[0xFF])
                .expect_ack(cmd::SAFETY_SCREEN_RUN, 0, &[0x10], &[0x10]),
            |d| {
                d.clear_menu().unwrap();
                d.auto_adjust().unwrap();
                d.step_channel(true).unwrap();
                d.auto_id_setting(false).unwrap();
                d.step_h_position(true).unwrap();
                assert!(d.screen_mute().unwrap());
                d.set_screen_mute(false).unwrap();
                d.run_safety_screen(SafetyScreen::RollingBar).unwrap();
            },
        );
    }

    #[test]
    fn subcommand_settings_frame_correctly() {
        // Spec example frame for HDR+ set on: AA 21 00 02 56 01 cs.
        let frame = crate::protocol::encode(cmd::HDR_PLUS, 0, &[1]).unwrap();
        assert_eq!(frame, [0xAA, 0x21, 0x00, 0x02, 0x56, 0x01, 0x7A]);
        run(
            MockTransport::new().expect_ack(cmd::HDR_PLUS, 0, &[1], &[1]),
            |d| d.set_hdr_plus(true).unwrap(),
        );
    }
}
