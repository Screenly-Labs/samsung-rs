//! Command codes from MDC spec v15.0 (2020-11-06), named as in
//! python-samsung-mdc's `samsung_mdc/commands.py`.
//!
//! [`Display`](crate::Display) has a typed method for each of these. Any
//! other spec command can be sent with [`Display::get`](crate::Display::get)
//! and [`Display::set`](crate::Display::set).

use crate::protocol::Command;

/// Power, volume, mute, input and picture size in one reply.
pub const STATUS: Command = Command::new(0x00);
/// Serial number.
pub const SERIAL_NUMBER: Command = Command::new(0x0B);
/// Lamp, temperature, sensor, signal and fan health.
pub const ERROR_STATUS: Command = Command::new(0x0D);
/// Firmware version.
pub const SOFTWARE_VERSION: Command = Command::new(0x0E);
/// Panel kind and model code.
pub const MODEL_NUMBER: Command = Command::new(0x10);
/// Power state.
pub const POWER: Command = Command::new(0x11);
/// Volume 0-100.
pub const VOLUME: Command = Command::new(0x12);
/// Audio mute.
pub const MUTE: Command = Command::new(0x13);
/// Input source.
pub const INPUT_SOURCE: Command = Command::new(0x14);
/// Picture size.
pub const PICTURE_ASPECT: Command = Command::new(0x15);
/// Screen diagonal in inches.
pub const SCREEN_SIZE: Command = Command::new(0x19);
/// Wired IP configuration.
pub const NETWORK_CONFIGURATION: Command = Command::with_sub(0x1B, 0x82);
/// DHCP or static addressing.
pub const NETWORK_MODE: Command = Command::with_sub(0x1B, 0x85);
/// Whether MDC listens on RS-232C or RJ45.
pub const MDC_CONNECTION: Command = Command::new(0x1D);
/// Contrast 0-100.
pub const CONTRAST: Command = Command::new(0x24);
/// Brightness 0-100.
pub const BRIGHTNESS: Command = Command::new(0x25);
/// Sharpness 0-100.
pub const SHARPNESS: Command = Command::new(0x26);
/// Colour 0-100.
pub const COLOR: Command = Command::new(0x27);
/// Tint 0-100 (red; green is 100 minus it), in steps of 2.
pub const TINT: Command = Command::new(0x28);
/// Power on automatically when mains power returns.
pub const AUTO_POWER: Command = Command::new(0x33);
/// Remote control (IR) receiver enabled.
pub const IR_STATE: Command = Command::new(0x36);
/// Colour tone.
pub const COLOR_TONE: Command = Command::new(0x3E);
/// Colour temperature in hundreds of kelvin.
pub const COLOR_TEMPERATURE: Command = Command::new(0x3F);
/// Standby mode.
pub const STANDBY: Command = Command::new(0x4A);
/// Backlight level 0-100 ("manual lamp").
pub const MANUAL_LAMP: Command = Command::new(0x58);
/// Safety lock.
pub const SAFETY_LOCK: Command = Command::new(0x5D);
/// Front panel key lock.
pub const PANEL_LOCK: Command = Command::new(0x5F);
/// Volume one step up or down.
pub const VOLUME_CHANGE: Command = Command::new(0x62);
/// Network device name.
pub const DEVICE_NAME: Command = Command::new(0x67);
/// On-screen display enabled.
pub const OSD: Command = Command::new(0x70);
/// Picture mode.
pub const PICTURE_MODE: Command = Command::new(0x71);
/// Sound mode.
pub const SOUND_MODE: Command = Command::new(0x72);
/// Remote control and panel keys locked together.
pub const ALL_KEYS_LOCK: Command = Command::new(0x77);
/// Total panel-on time in 10-minute units.
pub const PANEL_ON_TIME: Command = Command::new(0x83);
/// Model name.
pub const MODEL_NAME: Command = Command::new(0x8A);
/// Energy saving level.
pub const ENERGY_SAVING: Command = Command::new(0x92);
/// Reset settings.
pub const RESET: Command = Command::new(0x9F);
/// Press a remote control key.
pub const VIRTUAL_REMOTE: Command = Command::new(0xB0);
/// Keep the network up in standby.
pub const NETWORK_STANDBY: Command = Command::new(0xB5);
/// Show the display ID on screen.
pub const DISPLAY_ID: Command = Command::new(0xB9);
/// Clock with seconds (models from 2013 on).
pub const CLOCK_S: Command = Command::new(0xC5);
/// Panel (backlight and picture) on or off, leaving the display powered.
/// Note the inverted wire values: `0x00` is on, `0x01` off.
pub const PANEL: Command = Command::new(0xF9);

// Spec v15.0 commands beyond python-samsung-mdc's core set. Typed
// methods for these are in `settings.rs`, `schedule.rs` and
// `signage.rs`.

/// Video settings in one reply (contrast .. colour temperature).
pub const VIDEO: Command = Command::new(0x04);
/// PC (RGB) settings in one reply.
pub const RGB: Command = Command::new(0x06);
/// Sound settings in one reply (volume, balance, equaliser, SRS).
pub const SOUND: Command = Command::new(0x09);
/// Auto Motion Plus (mode, blur and judder reduction).
pub const AUTO_MOTION_PLUS: Command = Command::new(0x0F);
/// Screen mode.
pub const SCREEN_MODE: Command = Command::new(0x18);
/// Outdoor mode.
pub const OUTDOOR_MODE: Command = Command::with_sub(0x1A, 0x81);
/// Internal heat-exchanger fan speed 0-100.
pub const HEATEX_FAN_SPEED: Command = Command::with_sub(0x1A, 0x82);
/// Add a Wi-Fi network (SSID and password).
pub const NETWORK_AP_CONFIG: Command = Command::with_sub(0x1B, 0x8A);
/// Weekly restart (weekdays and time).
pub const WEEKLY_RESTART: Command = Command::with_sub(0x1B, 0xA2);
/// `MagicInfo` channel number.
pub const MAGICINFO_CHANNEL: Command = Command::with_sub(0x1C, 0x81);
/// `MagicInfo` server URL.
pub const MAGICINFO_SERVER: Command = Command::with_sub(0x1C, 0x82);
/// `MagicInfo` content orientation.
pub const MAGICINFO_CONTENT_ORIENTATION: Command = Command::with_sub(0x1C, 0x83);
/// Still (freeze) picture.
pub const STILL: Command = Command::new(0x1F);
/// LED picture size.
pub const LED_PICTURE_SIZE: Command = Command::with_sub(0x21, 0x01);
/// HDR inverse tone mapping.
pub const HDR_INVERSE_TONE_MAPPING: Command = Command::with_sub(0x21, 0x03);
/// HDR dynamic peaking.
pub const HDR_DYNAMIC_PEAKING: Command = Command::with_sub(0x21, 0x04);
/// HDR colour mapping.
pub const HDR_COLOR_MAPPING: Command = Command::with_sub(0x21, 0x05);
/// Picture size "fit to screen" (picture control).
pub const PICTURE_FIT_TO_SCREEN: Command = Command::with_sub(0x21, 0x06);
/// FHD/UHD output.
pub const OUTPUT_RESOLUTION: Command = Command::with_sub(0x21, 0x08);
/// Live mode.
pub const LIVE_MODE: Command = Command::with_sub(0x21, 0x09);
/// HDR dynamic range extension.
pub const HDR_DYNAMIC_RANGE_EXTENSION: Command = Command::with_sub(0x21, 0x0A);
/// Colour enhancement.
pub const COLOR_ENHANCEMENT: Command = Command::with_sub(0x21, 0x50);
/// Dynamic backlight.
pub const DYNAMIC_BACKLIGHT: Command = Command::with_sub(0x21, 0x51);
/// Fit to screen.
pub const FIT_TO_SCREEN: Command = Command::with_sub(0x21, 0x52);
/// Uniformity correction.
pub const UNIFORMITY: Command = Command::with_sub(0x21, 0x53);
/// Gamma mode (HDR transfer function).
pub const GAMMA_MODE: Command = Command::with_sub(0x21, 0x54);
/// Black equaliser.
pub const BLACK_EQUALIZER: Command = Command::with_sub(0x21, 0x55);
/// HDR+.
pub const HDR_PLUS: Command = Command::with_sub(0x21, 0x56);
/// Coarse adjustment step (PC source).
pub const COARSE: Command = Command::new(0x2F);
/// Fine adjustment step (PC source).
pub const FINE: Command = Command::new(0x30);
/// Move the picture horizontally (PC source).
pub const H_POSITION: Command = Command::new(0x31);
/// Move the picture vertically (PC source).
pub const V_POSITION: Command = Command::new(0x32);
/// Close the on-screen menu.
pub const CLEAR_MENU: Command = Command::new(0x34);
/// RGB contrast 0-100.
pub const RGB_CONTRAST: Command = Command::new(0x37);
/// RGB brightness 0-100.
pub const RGB_BRIGHTNESS: Command = Command::new(0x38);
/// Picture-in-picture on/off.
pub const PIP: Command = Command::new(0x3C);
/// Run auto adjustment (PC source).
pub const AUTO_ADJUSTMENT: Command = Command::new(0x3D);
/// PIP source.
pub const PIP_SOURCE: Command = Command::new(0x40);
/// PIP size.
pub const PIP_SIZE: Command = Command::new(0x42);
/// PIP position.
pub const PIP_POSITION: Command = Command::new(0x43);
/// Fan speed 0-100.
pub const FAN_SPEED: Command = Command::new(0x44);
/// User auto colour (reset or run).
pub const USER_AUTO_COLOR: Command = Command::new(0x45);
/// Sound source: main or PIP (older code; see `SOUND_SELECT`).
pub const SOUND_SELECT_LEGACY: Command = Command::new(0x47);
/// Auto volume.
pub const AUTO_VOLUME: Command = Command::new(0x48);
/// Pixel shift (screen burn protection).
pub const PIXEL_SHIFT: Command = Command::new(0x4C);
/// Light sensor reading (lux).
pub const LIGHT_SENSOR: Command = Command::with_sub(0x50, 0x00);
/// Heat-exchanger temperature.
pub const HEATEX_TEMPERATURE: Command = Command::with_sub(0x50, 0x01);
/// LED plate temperature.
pub const LED_PLATE_TEMPERATURE: Command = Command::with_sub(0x50, 0x02);
/// Final duty (0-1023).
pub const FINAL_DUTY: Command = Command::with_sub(0x50, 0x03);
/// Equaliser 100 Hz, 0-20.
pub const EQ_100HZ: Command = Command::new(0x51);
/// Equaliser 300 Hz, 0-20.
pub const EQ_300HZ: Command = Command::new(0x52);
/// Equaliser 1 kHz, 0-20.
pub const EQ_1KHZ: Command = Command::new(0x53);
/// Equaliser 3 kHz, 0-20.
pub const EQ_3KHZ: Command = Command::new(0x54);
/// Equaliser 10 kHz, 0-20.
pub const EQ_10KHZ: Command = Command::new(0x55);
/// Energy saving on/off (LFD).
pub const ENERGY_SAVING_LFD: Command = Command::new(0x56);
/// Auto lamp (backlight schedule).
pub const AUTO_LAMP: Command = Command::new(0x57);
/// Run a safety screen now.
pub const SAFETY_SCREEN_RUN: Command = Command::new(0x59);
/// Inverse picture.
pub const INVERSE: Command = Command::new(0x5A);
/// Video wall mode (natural or full).
pub const VIDEO_WALL_MODE: Command = Command::new(0x5C);
/// Channel up/down.
pub const CHANNEL_CHANGE: Command = Command::new(0x61);
/// Ticker (scrolling message).
pub const TICKER: Command = Command::new(0x63);
/// Sound source: main or PIP.
pub const SOUND_SELECT: Command = Command::new(0x65);
/// Internal or external speaker.
pub const SPEAKER_SELECT: Command = Command::new(0x68);
/// Digital noise reduction.
pub const DIGITAL_NR: Command = Command::new(0x73);
/// PC colour tone.
pub const PC_COLOR_TONE: Command = Command::new(0x75);
/// Auto adjustment on source change.
pub const AUTO_AUTO_ADJUSTMENT: Command = Command::new(0x76);
/// SRS `TruSurround` XT.
pub const SRS_TSXT: Command = Command::new(0x78);
/// Film mode.
pub const FILM_MODE: Command = Command::new(0x79);
/// Video wall on/off.
pub const VIDEO_WALL: Command = Command::new(0x84);
/// Temperature limit 75-124 °C.
pub const TEMPERATURE_LIMIT: Command = Command::new(0x85);
/// Brightness sensor on/off.
pub const BRIGHTNESS_SENSOR: Command = Command::new(0x86);
/// Dynamic contrast.
pub const DYNAMIC_CONTRAST: Command = Command::new(0x87);
/// Video wall layout and position.
pub const VIDEO_WALL_MODEL: Command = Command::new(0x89);
/// Video wall frame alignment.
pub const FRAME_ALIGNMENT: Command = Command::with_sub(0x8C, 0x81);
/// Fan control mode.
pub const FAN_CONTROL: Command = Command::new(0x8F);
/// Game mode.
pub const GAME_MODE: Command = Command::new(0x90);
/// HDMI black level.
pub const HDMI_BLACK_LEVEL: Command = Command::new(0x94);
/// Black adjust.
pub const BLACK_ADJUST: Command = Command::new(0x95);
/// Gamma.
pub const GAMMA: Command = Command::new(0x96);
/// Edge enhancement.
pub const EDGE_ENHANCEMENT: Command = Command::new(0x9C);
/// Colour space.
pub const COLOR_SPACE: Command = Command::new(0x9D);
/// xvYCC.
pub const XVYCC: Command = Command::new(0x9E);
/// Ambient brightness mode and lamp value.
pub const AMBIENT_BRIGHTNESS: Command = Command::new(0xA1);
/// On-screen message types.
pub const OSD_TYPE: Command = Command::new(0xA3);
/// On/off timers 1-3 (`0xA4`-`0xA6`) and 4-7 (`0xAB`-`0xAE`).
pub const TIMERS: [Command; 7] = [
    Command::new(0xA4),
    Command::new(0xA5),
    Command::new(0xA6),
    Command::new(0xAB),
    Command::new(0xAC),
    Command::new(0xAD),
    Command::new(0xAE),
];
/// Clock with minutes (models up to 2013).
pub const CLOCK_M: Command = Command::new(0xA7);
/// Add or delete holidays.
pub const HOLIDAY_SET: Command = Command::new(0xA8);
/// Read holidays.
pub const HOLIDAY_GET: Command = Command::new(0xA9);
/// Input name (device type label) of the current source.
pub const EDIT_NAME: Command = Command::new(0xAF);
/// `DisplayPort` daisy chain mode.
pub const DP_DAISY_CHAIN: Command = Command::new(0xB1);
/// Video conference sound mode.
pub const VIDEO_CONFERENCE_SOUND: Command = Command::new(0xB3);
/// Daylight saving time.
pub const DST: Command = Command::new(0xB6);
/// Start or end Auto ID setting.
pub const AUTO_ID_SETTING: Command = Command::new(0xB8);
/// Auto power off after 4 hours without input.
pub const AUTO_POWER_OFF: Command = Command::with_sub(0xC6, 0x81);
/// Brightness limit.
pub const BRIGHTNESS_LIMIT: Command = Command::with_sub(0xC6, 0x82);
/// Content download URL (signage players, e-paper).
pub const CONTENT_DOWNLOAD: Command = Command::with_sub(0xC7, 0x53);
/// Launcher: play via `MagicInfo`, URL Launcher or `MagicIWB`.
pub const LAUNCHER_PLAY_VIA: Command = Command::with_sub(0xC7, 0x81);
/// URL Launcher address.
pub const LAUNCHER_URL: Command = Command::with_sub(0xC7, 0x82);
/// Menu orientation.
pub const OSD_MENU_ORIENTATION: Command = Command::with_sub(0xC8, 0x81);
/// Source content orientation.
pub const OSD_SOURCE_ORIENTATION: Command = Command::with_sub(0xC8, 0x82);
/// Aspect ratio when rotated.
pub const OSD_ROTATED_ASPECT: Command = Command::with_sub(0xC8, 0x83);
/// PIP orientation.
pub const OSD_PIP_ORIENTATION: Command = Command::with_sub(0xC8, 0x84);
/// Menu size.
pub const OSD_MENU_SIZE: Command = Command::with_sub(0xC8, 0x85);
/// HDMI sound source.
pub const HDMI_SOUND: Command = Command::with_sub(0xC9, 0x81);
/// Equaliser 200 Hz, 0-20.
pub const EQ_200HZ: Command = Command::with_sub(0xC9, 0x82);
/// Equaliser 500 Hz, 0-20.
pub const EQ_500HZ: Command = Command::with_sub(0xC9, 0x83);
/// Equaliser 2 kHz, 0-20.
pub const EQ_2KHZ: Command = Command::with_sub(0xC9, 0x84);
/// Equaliser 5 kHz, 0-20.
pub const EQ_5KHZ: Command = Command::with_sub(0xC9, 0x85);
/// SBOX indoor/outdoor mode.
pub const SBOX_MODE: Command = Command::with_sub(0xCA, 0x60);
/// Dimming mode.
pub const DIMMING_MODE: Command = Command::with_sub(0xCA, 0x61);
/// Constant brightness at night.
pub const NIGHT_TIME_CONSTANT_BRIGHTNESS: Command = Command::with_sub(0xCA, 0x62);
/// Brightness change period 10-70 minutes.
pub const BRIGHTNESS_CHANGE_PERIOD: Command = Command::with_sub(0xCA, 0x63);
/// HDMI-CEC.
pub const CEC: Command = Command::with_sub(0xCA, 0x70);
/// Auto source switching on/off.
pub const AUTO_SOURCE_SWITCH: Command = Command::with_sub(0xCA, 0x81);
/// Auto source switching sources.
pub const AUTO_SOURCE: Command = Command::with_sub(0xCA, 0x82);
/// Power-on delay in seconds.
pub const POWER_ON_DELAY: Command = Command::with_sub(0xCA, 0x83);
/// Power on the PC module with the display.
pub const SYNCED_POWER_ON: Command = Command::with_sub(0xCA, 0x84);
/// Power off the PC module with the display.
pub const SYNCED_POWER_OFF: Command = Command::with_sub(0xCA, 0x85);
/// What the power button does.
pub const POWER_BUTTON: Command = Command::with_sub(0xCA, 0x91);
/// Touch control admin lock.
pub const TOUCH_ADMIN_LOCK: Command = Command::with_sub(0xCA, 0x92);
/// DICOM picture mode.
pub const DICOM_MODE: Command = Command::with_sub(0xCA, 0x93);
/// Power off after 15 minutes without signal.
pub const NO_SIGNAL_POWER_OFF: Command = Command::with_sub(0xCA, 0xA1);
/// Minimum backlight for the eco sensor.
pub const ECO_SENSOR_MIN_BACKLIGHT: Command = Command::with_sub(0xCA, 0xB0);
/// Apply video wall settings to the current source or `MagicInfo`.
pub const VIDEO_WALL_APPLY_TO: Command = Command::new(0xE4);
/// Screen mute. Not documented even in v15.0; from python-samsung-mdc.
pub const SCREEN_MUTE: Command = Command::with_sub(0xFE, 0x51);
/// White balance mode.
pub const WHITE_BALANCE_MODE: Command = Command::with_sub(0xFE, 0x62);
/// White balance red gain.
pub const WB_RED_GAIN: Command = Command::with_sub(0xFE, 0x81);
/// White balance green gain.
pub const WB_GREEN_GAIN: Command = Command::with_sub(0xFE, 0x91);
/// White balance blue gain.
pub const WB_BLUE_GAIN: Command = Command::with_sub(0xFE, 0xA1);
/// White balance red offset.
pub const WB_RED_OFFSET: Command = Command::with_sub(0xFE, 0xB1);
/// White balance green offset.
pub const WB_GREEN_OFFSET: Command = Command::with_sub(0xFE, 0xC1);
/// White balance blue offset.
pub const WB_BLUE_OFFSET: Command = Command::with_sub(0xFE, 0xD1);

/// Commands from MDC protocol v2.0 (2007-04-17, `SyncMaster`
/// 820DX/570DX/400DX/460DX/320DX/46TX) that later specs dropped or
/// renumbered. They have no typed methods; send them with
/// [`Display::get`](crate::Display::get) and
/// [`Display::set`](crate::Display::set). None has been tried on
/// hardware.
///
/// v2.0 addresses display ID 0 as `0xFF` on the wire, and displays do
/// not acknowledge broadcasts to [`BROADCAST_ID`](crate::protocol::BROADCAST_ID)
/// (see [`Display::send_without_reply`](crate::Display::send_without_reply)).
pub mod legacy {
    use crate::protocol::Command;

    /// Display ID 0 as v2.0 displays expect it on the wire.
    pub const ID_ZERO: u8 = 0xFF;

    /// Current time, 12-hour (replaced by `0xA7` and later `0xC5`).
    pub const TIME: Command = Command::new(0x01);
    /// On timer (replaced by the `0xA4`.. timers).
    pub const ON_TIME: Command = Command::new(0x02);
    /// Off timer (replaced by the `0xA4`.. timers).
    pub const OFF_TIME: Command = Command::new(0x03);
    /// Treble, bass and balance in one reply.
    pub const AUDIO: Command = Command::new(0x05);
    /// Direct channel (DTV); later specs moved it to `0x17`.
    pub const DIRECT_CHANNEL: Command = Command::new(0x16);
    /// Red gain 0-100 (PC/BNC).
    pub const RED_GAIN: Command = Command::new(0x29);
    /// Green gain 0-100 (PC/BNC).
    pub const GREEN_GAIN: Command = Command::new(0x2A);
    /// Blue gain 0-100 (PC/BNC).
    pub const BLUE_GAIN: Command = Command::new(0x2B);
    /// Treble 0-100.
    pub const TREBLE: Command = Command::new(0x2C);
    /// Bass 0-100.
    pub const BASS: Command = Command::new(0x2D);
    /// Balance 0-100.
    pub const BALANCE: Command = Command::new(0x2E);
    /// Main/PIP swap.
    pub const MAIN_PIP_SWAP: Command = Command::new(0x41);
    /// Video wall (v14.4 marks it unsupported; see `0x84`/`0x89`).
    pub const VIDEO_WALL: Command = Command::new(0x4F);
    /// Signal balance on/off (PC/BNC).
    pub const SIGNAL_BALANCE: Command = Command::new(0x7A);
    /// Signal balance gain 0-100.
    pub const SB_GAIN: Command = Command::new(0x7E);
    /// Signal balance sharpness 0-100.
    pub const SB_SHARPNESS: Command = Command::new(0x7F);
    /// Temperature limit, 0-125 °C in v2.0 (75-124 in v14.4).
    pub const TEMPERATURE: Command = Command::new(0x85);
}
