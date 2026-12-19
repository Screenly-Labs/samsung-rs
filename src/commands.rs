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
