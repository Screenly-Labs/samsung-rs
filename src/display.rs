//! [`Display`]: one Samsung display, and its typed commands.

use std::time::Duration;

use crate::commands as cmd;
use crate::protocol::{self, BROADCAST_ID, Command, Error, Result, unexpected};
use crate::transport::{DEFAULT_REPLY_TIMEOUT, Target, Transport};
use crate::types::{
    ColorTone, DateTime, EnergySaving, ErrorStatus, InputSource, MdcConnection, ModelNumber,
    MuteState, NetworkConfig, NetworkMode, PictureAspect, PictureMode, PowerState, RemoteKey,
    ResetTarget, SoundMode, StandbyMode, Status, exact, text,
};

/// One display, reached over `T`.
///
/// Every method sends one request and waits for its reply; nothing is
/// retried. After an error, the next request flushes whatever is left
/// on the line first, so one bad reply does not poison the next. Call
/// [`reopen`](Self::reopen) if the port itself went away (a USB adapter
/// unplugged and replugged).
///
/// Most commands are refused with [`Error::Nak`] while the display is
/// off; [`power`](Self::power), [`set_power`](Self::set_power) and
/// [`status`](Self::status) work in standby on the models we know of.
pub struct Display<T: Transport> {
    transport: T,
    id: u8,
    last_command: Option<String>,
}

impl Display<Box<dyn Transport>> {
    /// Open `target` (see [`Target::parse`]) and address `display_id`.
    pub fn open(target: &str, display_id: u8) -> Result<Self> {
        Self::open_with_timeout(target, display_id, DEFAULT_REPLY_TIMEOUT)
    }

    /// Open `target` with the given reply and write timeout.
    pub fn open_with_timeout(target: &str, display_id: u8, timeout: Duration) -> Result<Self> {
        let mut display = Display::new(Target::parse(target)?.open(timeout)?);
        display.id = display_id;
        Ok(display)
    }
}

impl<T: Transport> Display<T> {
    /// Talk to display ID 0 over `transport`.
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            id: 0,
            last_command: None,
        }
    }

    /// The display ID requests are addressed to.
    #[must_use]
    pub fn display_id(&self) -> u8 {
        self.id
    }

    /// Address another display ID. IDs are set in the display's menu
    /// (often 0 or 1 out of the box). With [`BROADCAST_ID`] a reply from
    /// any display is accepted; spec v2.0 displays do not answer
    /// broadcasts at all, so use [`send_without_reply`](Self::send_without_reply)
    /// for them. v2.0 displays also expect ID 0 as
    /// [`legacy::ID_ZERO`](crate::commands::legacy::ID_ZERO).
    pub fn set_display_id(&mut self, display_id: u8) {
        self.id = display_id;
    }

    /// The last command sent, as `<command>[:<subcommand>] <data>` in hex
    /// (`"11 01"` for power on), or `None` before the first. After an
    /// error it names the command that failed, for reports.
    #[must_use]
    pub fn last_command(&self) -> Option<&str> {
        self.last_command.as_deref()
    }

    /// Borrow the transport, e.g. to change its timeout.
    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Give the transport back.
    pub fn into_transport(self) -> T {
        self.transport
    }

    /// Close and open the transport again.
    pub fn reopen(&mut self) -> Result<()> {
        self.transport.reopen()
    }

    /// Send `command` with `data` and return the reply data after the
    /// command (and subcommand) echo. A NAK becomes [`Error::Nak`].
    pub fn exchange(&mut self, command: Command, data: &[u8]) -> Result<Vec<u8>> {
        let frame = protocol::encode(command, self.id, data)?;
        let label = if data.is_empty() {
            command.to_string()
        } else {
            format!("{command} {}", protocol::hex(data))
        };
        log::trace!("send {label} to ID {}: {}", self.id, protocol::hex(&frame));
        self.last_command = Some(label);
        self.transport.send(&frame)?;
        let reply = protocol::read_reply(&mut self.transport)?;
        log::trace!(
            "reply from ID {}: {} {:02X} {}",
            reply.display_id,
            if reply.ack { "ACK" } else { "NAK" },
            reply.command,
            protocol::hex(&reply.data)
        );
        if self.id != BROADCAST_ID && reply.display_id != self.id {
            return Err(unexpected(format!(
                "reply from display ID {}, expected {}",
                reply.display_id, self.id
            )));
        }
        if reply.command != command.code {
            return Err(unexpected(format!(
                "reply to command {:#04x}, expected {:#04x}",
                reply.command, command.code
            )));
        }
        if !reply.ack {
            let [code] = reply.data[..] else {
                return Err(unexpected(format!(
                    "NAK with {} data bytes",
                    reply.data.len()
                )));
            };
            log::debug!("{command}: NAK {code:#04x}");
            return Err(Error::Nak {
                command: command.code,
                code,
            });
        }
        let mut data = reply.data;
        if let Some(sub) = command.subcode {
            if data.first() != Some(&sub) {
                return Err(unexpected(format!("reply without subcommand {sub:#04x}")));
            }
            data.remove(0);
        }
        Ok(data)
    }

    /// Send `command` with `data` and do not wait for a reply. For
    /// [`BROADCAST_ID`], which v2.0 displays execute without
    /// acknowledging, so every display on a daisy chain acts at once.
    pub fn send_without_reply(&mut self, command: Command, data: &[u8]) -> Result<()> {
        let frame = protocol::encode(command, self.id, data)?;
        log::trace!(
            "send {command} to ID {} without reply: {}",
            self.id,
            protocol::hex(&frame)
        );
        self.last_command = Some(format!("{command} {}", protocol::hex(data)));
        self.transport.send(&frame)
    }

    /// Read a value: send `command` with no data. For any spec command
    /// without a typed method here.
    pub fn get(&mut self, command: Command) -> Result<Vec<u8>> {
        self.exchange(command, &[])
    }

    /// Write a value: send `command` with `data` (which must not be
    /// empty; an empty request is a get). Returns the reply data, which
    /// is usually the value now in effect.
    pub fn set(&mut self, command: Command, data: &[u8]) -> Result<Vec<u8>> {
        if data.is_empty() {
            return Err(Error::InvalidArgument(format!(
                "set {command} without data would be a get"
            )));
        }
        self.exchange(command, data)
    }

    pub(crate) fn get_byte(&mut self, command: Command) -> Result<u8> {
        let data = self.get(command)?;
        exact::<1>(&data, &format!("reply to {command}")).map(|[b]| *b)
    }

    pub(crate) fn set_byte(&mut self, command: Command, value: u8) -> Result<()> {
        self.set(command, &[value]).map(drop)
    }

    pub(crate) fn get_bool(&mut self, command: Command) -> Result<bool> {
        self.get_byte(command).map(|b| b != 0)
    }

    pub(crate) fn set_bool(&mut self, command: Command, on: bool) -> Result<()> {
        self.set_byte(command, u8::from(on))
    }

    pub(crate) fn get_level(&mut self, command: Command) -> Result<u8> {
        self.get_byte(command)
    }

    pub(crate) fn set_level(&mut self, command: Command, value: u8) -> Result<()> {
        if value > 100 {
            return Err(Error::InvalidArgument(format!(
                "{command}: level {value} not in 0..=100"
            )));
        }
        self.set_byte(command, value)
    }

    pub(crate) fn get_text(&mut self, command: Command) -> Result<String> {
        self.get(command).map(|data| text(&data))
    }

    // Identity and health.

    /// Power, volume, mute, input and picture size in one request.
    pub fn status(&mut self) -> Result<Status> {
        Status::parse(&self.get(cmd::STATUS)?)
    }

    /// Serial number.
    pub fn serial_number(&mut self) -> Result<String> {
        self.get_text(cmd::SERIAL_NUMBER)
    }

    /// Firmware version.
    pub fn software_version(&mut self) -> Result<String> {
        self.get_text(cmd::SOFTWARE_VERSION)
    }

    /// Model name, e.g. `"QM55R"`.
    pub fn model_name(&mut self) -> Result<String> {
        self.get_text(cmd::MODEL_NAME)
    }

    /// Panel kind and model code.
    pub fn model_number(&mut self) -> Result<ModelNumber> {
        ModelNumber::parse(&self.get(cmd::MODEL_NUMBER)?)
    }

    /// Screen diagonal in inches.
    pub fn screen_size(&mut self) -> Result<u8> {
        self.get_byte(cmd::SCREEN_SIZE)
    }

    /// Network device name.
    pub fn device_name(&mut self) -> Result<String> {
        self.get_text(cmd::DEVICE_NAME)
    }

    /// Lamp, temperature, sensor, signal and fan health.
    pub fn error_status(&mut self) -> Result<ErrorStatus> {
        ErrorStatus::parse(&self.get(cmd::ERROR_STATUS)?)
    }

    /// Total time the panel has been on, in minutes. The display counts
    /// in 10-minute steps. Newer models send more than two bytes; any
    /// length up to eight is read as one big-endian number.
    pub fn panel_on_time(&mut self) -> Result<u64> {
        let data = self.get(cmd::PANEL_ON_TIME)?;
        if data.is_empty() || data.len() > 8 {
            return Err(unexpected(format!("panel on time of {} bytes", data.len())));
        }
        let tens = data.iter().fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
        Ok(tens.saturating_mul(10))
    }

    // Power.

    /// Power state.
    pub fn power(&mut self) -> Result<PowerState> {
        self.get_byte(cmd::POWER).map(PowerState::from_value)
    }

    /// Turn the display on or off, or reboot it.
    pub fn set_power(&mut self, state: PowerState) -> Result<()> {
        self.set_byte(cmd::POWER, state.value())
    }

    /// Whether the panel (backlight and picture) is on. The display
    /// stays powered and answers commands either way.
    pub fn panel_on(&mut self) -> Result<bool> {
        self.get_byte(cmd::PANEL).map(|b| b == 0)
    }

    /// Turn the panel on or off without powering the display down.
    pub fn set_panel_on(&mut self, on: bool) -> Result<()> {
        self.set_byte(cmd::PANEL, u8::from(!on))
    }

    /// Standby mode.
    pub fn standby(&mut self) -> Result<StandbyMode> {
        self.get_byte(cmd::STANDBY).map(StandbyMode::from_value)
    }

    /// Set the standby mode.
    pub fn set_standby(&mut self, mode: StandbyMode) -> Result<()> {
        self.set_byte(cmd::STANDBY, mode.value())
    }

    /// Whether the display powers on by itself when mains power returns.
    pub fn auto_power(&mut self) -> Result<bool> {
        self.get_bool(cmd::AUTO_POWER)
    }

    /// Power on by itself when mains power returns.
    pub fn set_auto_power(&mut self, on: bool) -> Result<()> {
        self.set_bool(cmd::AUTO_POWER, on)
    }

    /// Whether the network stays up in standby.
    pub fn network_standby(&mut self) -> Result<bool> {
        self.get_bool(cmd::NETWORK_STANDBY)
    }

    /// Keep the network up in standby.
    pub fn set_network_standby(&mut self, on: bool) -> Result<()> {
        self.set_bool(cmd::NETWORK_STANDBY, on)
    }

    /// Energy saving level.
    pub fn energy_saving(&mut self) -> Result<EnergySaving> {
        self.get_byte(cmd::ENERGY_SAVING)
            .map(EnergySaving::from_value)
    }

    /// Set the energy saving level.
    pub fn set_energy_saving(&mut self, level: EnergySaving) -> Result<()> {
        self.set_byte(cmd::ENERGY_SAVING, level.value())
    }

    // Input and picture.

    /// Current input source.
    pub fn input_source(&mut self) -> Result<InputSource> {
        self.get_byte(cmd::INPUT_SOURCE)
            .map(InputSource::from_value)
    }

    /// Switch input source.
    pub fn set_input_source(&mut self, source: InputSource) -> Result<()> {
        self.set_byte(cmd::INPUT_SOURCE, source.value())
    }

    /// Picture size.
    pub fn picture_aspect(&mut self) -> Result<PictureAspect> {
        self.get_byte(cmd::PICTURE_ASPECT)
            .map(PictureAspect::from_value)
    }

    /// Set the picture size. Refused while the video wall is on.
    pub fn set_picture_aspect(&mut self, aspect: PictureAspect) -> Result<()> {
        self.set_byte(cmd::PICTURE_ASPECT, aspect.value())
    }

    /// Picture mode.
    pub fn picture_mode(&mut self) -> Result<PictureMode> {
        self.get_byte(cmd::PICTURE_MODE)
            .map(PictureMode::from_value)
    }

    /// Set the picture mode.
    pub fn set_picture_mode(&mut self, mode: PictureMode) -> Result<()> {
        self.set_byte(cmd::PICTURE_MODE, mode.value())
    }

    /// Backlight level 0-100 ("manual lamp").
    pub fn backlight(&mut self) -> Result<u8> {
        self.get_level(cmd::MANUAL_LAMP)
    }

    /// Set the backlight level 0-100. Turns automatic lamp control off.
    pub fn set_backlight(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::MANUAL_LAMP, level)
    }

    /// Brightness 0-100.
    pub fn brightness(&mut self) -> Result<u8> {
        self.get_level(cmd::BRIGHTNESS)
    }

    /// Set brightness 0-100.
    pub fn set_brightness(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::BRIGHTNESS, level)
    }

    /// Contrast 0-100.
    pub fn contrast(&mut self) -> Result<u8> {
        self.get_level(cmd::CONTRAST)
    }

    /// Set contrast 0-100.
    pub fn set_contrast(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::CONTRAST, level)
    }

    /// Sharpness 0-100.
    pub fn sharpness(&mut self) -> Result<u8> {
        self.get_level(cmd::SHARPNESS)
    }

    /// Set sharpness 0-100.
    pub fn set_sharpness(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::SHARPNESS, level)
    }

    /// Colour 0-100.
    pub fn color(&mut self) -> Result<u8> {
        self.get_level(cmd::COLOR)
    }

    /// Set colour 0-100.
    pub fn set_color(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::COLOR, level)
    }

    /// Tint 0-100 (red; green is 100 minus it).
    pub fn tint(&mut self) -> Result<u8> {
        self.get_level(cmd::TINT)
    }

    /// Set tint 0-100. The display only takes even values.
    pub fn set_tint(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::TINT, level)
    }

    /// Colour tone.
    pub fn color_tone(&mut self) -> Result<ColorTone> {
        self.get_byte(cmd::COLOR_TONE).map(ColorTone::from_value)
    }

    /// Set the colour tone.
    pub fn set_color_tone(&mut self, tone: ColorTone) -> Result<()> {
        self.set_byte(cmd::COLOR_TONE, tone.value())
    }

    /// Colour temperature in hundreds of kelvin (28 = 2800 K). Older
    /// models use a different scale; see the spec.
    pub fn color_temperature(&mut self) -> Result<u8> {
        self.get_byte(cmd::COLOR_TEMPERATURE)
    }

    /// Set the colour temperature in hundreds of kelvin.
    pub fn set_color_temperature(&mut self, hecto_kelvin: u8) -> Result<()> {
        self.set_byte(cmd::COLOR_TEMPERATURE, hecto_kelvin)
    }

    // Sound.

    /// Volume 0-100.
    pub fn volume(&mut self) -> Result<u8> {
        self.get_level(cmd::VOLUME)
    }

    /// Set the volume 0-100.
    pub fn set_volume(&mut self, level: u8) -> Result<()> {
        self.set_level(cmd::VOLUME, level)
    }

    /// One volume step up (`true`) or down.
    pub fn step_volume(&mut self, up: bool) -> Result<()> {
        self.set_byte(cmd::VOLUME_CHANGE, u8::from(!up))
    }

    /// Audio mute.
    pub fn mute(&mut self) -> Result<MuteState> {
        self.get_byte(cmd::MUTE).map(MuteState::from_value)
    }

    /// Mute or unmute.
    pub fn set_mute(&mut self, muted: bool) -> Result<()> {
        self.set_bool(cmd::MUTE, muted)
    }

    /// Sound mode.
    pub fn sound_mode(&mut self) -> Result<SoundMode> {
        self.get_byte(cmd::SOUND_MODE).map(SoundMode::from_value)
    }

    /// Set the sound mode.
    pub fn set_sound_mode(&mut self, mode: SoundMode) -> Result<()> {
        self.set_byte(cmd::SOUND_MODE, mode.value())
    }

    // Locks and on-screen display.

    /// Whether the remote control (IR) receiver is enabled.
    pub fn remote_control_enabled(&mut self) -> Result<bool> {
        self.get_bool(cmd::IR_STATE)
    }

    /// Enable or disable the remote control (IR) receiver. Works with
    /// the display on or off.
    pub fn set_remote_control_enabled(&mut self, enabled: bool) -> Result<()> {
        self.set_bool(cmd::IR_STATE, enabled)
    }

    /// Whether the front panel keys are locked.
    pub fn panel_lock(&mut self) -> Result<bool> {
        self.get_bool(cmd::PANEL_LOCK)
    }

    /// Lock or unlock the front panel keys.
    pub fn set_panel_lock(&mut self, locked: bool) -> Result<()> {
        self.set_bool(cmd::PANEL_LOCK, locked)
    }

    /// Whether both remote control and panel keys are locked.
    pub fn all_keys_lock(&mut self) -> Result<bool> {
        self.get_bool(cmd::ALL_KEYS_LOCK)
    }

    /// Lock or unlock remote control and panel keys together.
    pub fn set_all_keys_lock(&mut self, locked: bool) -> Result<()> {
        self.set_bool(cmd::ALL_KEYS_LOCK, locked)
    }

    /// Whether the safety lock is on.
    pub fn safety_lock(&mut self) -> Result<bool> {
        self.get_bool(cmd::SAFETY_LOCK)
    }

    /// Turn the safety lock on or off.
    pub fn set_safety_lock(&mut self, locked: bool) -> Result<()> {
        self.set_bool(cmd::SAFETY_LOCK, locked)
    }

    /// Whether on-screen display messages are enabled.
    pub fn osd_enabled(&mut self) -> Result<bool> {
        self.get_bool(cmd::OSD)
    }

    /// Enable or disable on-screen display messages.
    pub fn set_osd_enabled(&mut self, enabled: bool) -> Result<()> {
        self.set_bool(cmd::OSD, enabled)
    }

    /// Show or hide the display ID on screen, to find a display in a wall.
    pub fn show_display_id(&mut self, show: bool) -> Result<()> {
        self.set_bool(cmd::DISPLAY_ID, show)
    }

    /// Press a remote control key.
    pub fn press_key(&mut self, key: RemoteKey) -> Result<()> {
        self.set_byte(cmd::VIRTUAL_REMOTE, key.value())
    }

    // Clock, network and maintenance.

    /// The display's clock (models from 2013 on).
    pub fn clock(&mut self) -> Result<DateTime> {
        DateTime::parse(&self.get(cmd::CLOCK_S)?)
    }

    /// Set the display's clock.
    pub fn set_clock(&mut self, time: DateTime) -> Result<()> {
        self.set(cmd::CLOCK_S, &time.pack()).map(drop)
    }

    /// Wired IP configuration.
    pub fn network_configuration(&mut self) -> Result<NetworkConfig> {
        NetworkConfig::parse(&self.get(cmd::NETWORK_CONFIGURATION)?)
    }

    /// Set the wired IP configuration. Takes effect with
    /// [`NetworkMode::Static`].
    pub fn set_network_configuration(&mut self, config: NetworkConfig) -> Result<()> {
        self.set(cmd::NETWORK_CONFIGURATION, &config.pack())
            .map(drop)
    }

    /// DHCP or static addressing.
    pub fn network_mode(&mut self) -> Result<NetworkMode> {
        self.get_byte(cmd::NETWORK_MODE)
            .map(NetworkMode::from_value)
    }

    /// Switch between DHCP and static addressing.
    pub fn set_network_mode(&mut self, mode: NetworkMode) -> Result<()> {
        self.set_byte(cmd::NETWORK_MODE, mode.value())
    }

    /// Which port MDC listens on.
    pub fn mdc_connection(&mut self) -> Result<MdcConnection> {
        self.get_byte(cmd::MDC_CONNECTION)
            .map(MdcConnection::from_value)
    }

    /// Choose the port MDC listens on. Switching to
    /// [`MdcConnection::Rj45`] ends control over RS-232C.
    pub fn set_mdc_connection(&mut self, connection: MdcConnection) -> Result<()> {
        self.set_byte(cmd::MDC_CONNECTION, connection.value())
    }

    /// Reset a group of settings to factory defaults.
    pub fn reset(&mut self, target: ResetTarget) -> Result<()> {
        self.set_byte(cmd::RESET, target.value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;
    use std::net::Ipv4Addr;

    fn display(mock: MockTransport) -> Display<MockTransport> {
        Display::new(mock)
    }

    fn done(d: Display<MockTransport>) {
        d.into_transport().assert_done();
    }

    #[test]
    fn reads_status() {
        let mut d = display(MockTransport::new().expect_ack(
            cmd::STATUS,
            0,
            &[],
            &[0x01, 0x0A, 0x00, 0x21, 0x10, 0x00, 0x00],
        ));
        assert_eq!(
            d.status().unwrap(),
            Status {
                power: PowerState::On,
                volume: Some(10),
                mute: MuteState::Off,
                input: InputSource::Hdmi1,
                aspect: PictureAspect::Pc16x9,
            }
        );
        assert_eq!(d.last_command(), Some("00"));
        done(d);
    }

    #[test]
    fn exact_bytes_on_the_wire() {
        let mut d = display(MockTransport::new().expect_raw(
            &[0xAA, 0x11, 0x01, 0x01, 0x01, 0x14],
            Some(&[0xAA, 0xFF, 0x01, 0x03, b'A', 0x11, 0x01, 0x56]),
        ));
        d.set_display_id(1);
        d.set_power(PowerState::On).unwrap();
        assert_eq!(d.last_command(), Some("11 01"));
        done(d);
    }

    #[test]
    fn power_round_trip() {
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::POWER, 0, &[], &[0x00])
                .expect_ack(cmd::POWER, 0, &[0x01], &[0x01])
                .expect_ack(cmd::POWER, 0, &[0x02], &[0x02]),
        );
        assert_eq!(d.power().unwrap(), PowerState::Off);
        d.set_power(PowerState::On).unwrap();
        d.set_power(PowerState::Reboot).unwrap();
        done(d);
    }

    #[test]
    fn nak_is_an_error_with_its_code() {
        let mut d = display(MockTransport::new().expect_nak(cmd::INPUT_SOURCE, 0, &[0x21], 0x02));
        match d.set_input_source(InputSource::Hdmi1) {
            Err(Error::Nak { command, code }) => {
                assert_eq!(command, 0x14);
                assert_eq!(code, 0x02);
            }
            other => panic!("expected NAK, got {other:?}"),
        }
        assert_eq!(d.last_command(), Some("14 21"));
        done(d);
    }

    #[test]
    fn nak_on_a_subcommand_has_no_echo() {
        let mut d = display(MockTransport::new().expect_nak(cmd::NETWORK_MODE, 0, &[], 0x01));
        assert!(matches!(
            d.network_mode(),
            Err(Error::Nak {
                command: 0x1B,
                code: 0x01
            })
        ));
        done(d);
    }

    #[test]
    fn silence_is_a_timeout() {
        let mut d = display(MockTransport::new().expect_silence(cmd::POWER, 0, &[]));
        assert!(matches!(d.power(), Err(Error::Timeout)));
        done(d);
    }

    #[test]
    fn wrong_display_id_is_rejected() {
        let request = protocol::encode(cmd::POWER, 1, &[]).unwrap();
        let reply = protocol::encode_reply(2, true, 0x11, &[1]).unwrap();
        let mut d = display(MockTransport::new().expect_raw(&request, Some(&reply)));
        d.set_display_id(1);
        assert!(matches!(d.power(), Err(Error::UnexpectedReply(_))));
        done(d);
    }

    #[test]
    fn broadcast_accepts_any_display_id() {
        let request = protocol::encode(cmd::POWER, BROADCAST_ID, &[]).unwrap();
        let reply = protocol::encode_reply(3, true, 0x11, &[1]).unwrap();
        let mut d = display(MockTransport::new().expect_raw(&request, Some(&reply)));
        d.set_display_id(BROADCAST_ID);
        assert_eq!(d.power().unwrap(), PowerState::On);
        done(d);
    }

    #[test]
    fn reply_to_another_command_is_rejected() {
        let request = protocol::encode(cmd::POWER, 0, &[]).unwrap();
        let reply = protocol::encode_reply(0, true, 0x12, &[1]).unwrap();
        let mut d = display(MockTransport::new().expect_raw(&request, Some(&reply)));
        assert!(matches!(d.power(), Err(Error::UnexpectedReply(_))));
        done(d);
    }

    #[test]
    fn missing_subcommand_echo_is_rejected() {
        let request = protocol::encode(cmd::NETWORK_MODE, 0, &[]).unwrap();
        let reply = protocol::encode_reply(0, true, 0x1B, &[0x01]).unwrap();
        let mut d = display(MockTransport::new().expect_raw(&request, Some(&reply)));
        assert!(matches!(d.network_mode(), Err(Error::UnexpectedReply(_))));
        done(d);
    }

    #[test]
    fn wrong_reply_length_is_rejected() {
        let mut d = display(MockTransport::new().expect_ack(cmd::POWER, 0, &[], &[1, 2]));
        assert!(matches!(d.power(), Err(Error::UnexpectedReply(_))));
        done(d);
    }

    #[test]
    fn recovers_after_a_bad_reply() {
        let request = protocol::encode(cmd::POWER, 0, &[]).unwrap();
        let mut garbage = protocol::encode_reply(0, true, 0x11, &[1]).unwrap();
        *garbage.last_mut().unwrap() ^= 0x55;
        let mut d = display(
            MockTransport::new()
                .expect_raw(&request, Some(&garbage))
                .expect_ack(cmd::POWER, 0, &[], &[1]),
        );
        assert!(d.power().is_err());
        assert_eq!(d.power().unwrap(), PowerState::On);
        done(d);
    }

    #[test]
    fn levels_are_range_checked_before_sending() {
        let mut d = display(MockTransport::new().expect_ack(cmd::VOLUME, 0, &[100], &[100]));
        assert!(matches!(d.set_volume(101), Err(Error::InvalidArgument(_))));
        d.set_volume(100).unwrap();
        done(d);
    }

    #[test]
    fn picture_levels() {
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::MANUAL_LAMP, 0, &[], &[80])
                .expect_ack(cmd::MANUAL_LAMP, 0, &[40], &[40])
                .expect_ack(cmd::BRIGHTNESS, 0, &[], &[50])
                .expect_ack(cmd::CONTRAST, 0, &[75], &[75])
                .expect_ack(cmd::SHARPNESS, 0, &[], &[60])
                .expect_ack(cmd::COLOR, 0, &[], &[55])
                .expect_ack(cmd::TINT, 0, &[52], &[52]),
        );
        assert_eq!(d.backlight().unwrap(), 80);
        d.set_backlight(40).unwrap();
        assert_eq!(d.brightness().unwrap(), 50);
        d.set_contrast(75).unwrap();
        assert_eq!(d.sharpness().unwrap(), 60);
        assert_eq!(d.color().unwrap(), 55);
        d.set_tint(52).unwrap();
        done(d);
    }

    #[test]
    fn identity_strings() {
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::MODEL_NAME, 0, &[], b"QM55R\0\0")
                .expect_ack(cmd::SERIAL_NUMBER, 0, &[], b"0B2X3CAN500123")
                .expect_ack(cmd::SOFTWARE_VERSION, 0, &[], b"S-HKMLAKUC-2040.3")
                .expect_ack(cmd::DEVICE_NAME, 0, &[], b"Lobby")
                .expect_ack(cmd::SCREEN_SIZE, 0, &[], &[55])
                .expect_ack(cmd::MODEL_NUMBER, 0, &[], &[0x02, 0x47, 0x01]),
        );
        assert_eq!(d.model_name().unwrap(), "QM55R");
        assert_eq!(d.serial_number().unwrap(), "0B2X3CAN500123");
        assert_eq!(d.software_version().unwrap(), "S-HKMLAKUC-2040.3");
        assert_eq!(d.device_name().unwrap(), "Lobby");
        assert_eq!(d.screen_size().unwrap(), 55);
        let model = d.model_number().unwrap();
        assert_eq!(model.species, crate::types::ModelSpecies::Lcd);
        assert_eq!(model.code, 0x47);
        assert!(!model.tv_support);
        done(d);
    }

    #[test]
    fn error_status() {
        let mut d = display(MockTransport::new().expect_ack(
            cmd::ERROR_STATUS,
            0,
            &[],
            &[0x00, 0x00, 0x02, 0x01, 41, 0x02],
        ));
        let e = d.error_status().unwrap();
        assert!(!e.has_error());
        assert_eq!(e.temperature, 41);
        assert_eq!(e.signal, crate::types::SignalState::Error);
        assert_eq!(e.fan, crate::types::FanState::NotSupported);
        done(d);
    }

    #[test]
    fn panel_on_time_any_length() {
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::PANEL_ON_TIME, 0, &[], &[0x01, 0x00])
                .expect_ack(cmd::PANEL_ON_TIME, 0, &[], &[0x00, 0x01, 0x00, 0x00])
                .expect_ack(cmd::PANEL_ON_TIME, 0, &[], &[]),
        );
        assert_eq!(d.panel_on_time().unwrap(), 2560);
        assert_eq!(d.panel_on_time().unwrap(), 655_360);
        assert!(d.panel_on_time().is_err());
        done(d);
    }

    #[test]
    fn panel_on_is_inverted_on_the_wire() {
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::PANEL, 0, &[], &[0x00])
                .expect_ack(cmd::PANEL, 0, &[0x01], &[0x01])
                .expect_ack(cmd::PANEL, 0, &[0x00], &[0x00]),
        );
        assert!(d.panel_on().unwrap());
        d.set_panel_on(false).unwrap();
        d.set_panel_on(true).unwrap();
        done(d);
    }

    #[test]
    fn switches_and_modes() {
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::MUTE, 0, &[], &[0xFF])
                .expect_ack(cmd::MUTE, 0, &[0x01], &[0x01])
                .expect_ack(cmd::VOLUME_CHANGE, 0, &[0x00], &[11])
                .expect_ack(cmd::VOLUME_CHANGE, 0, &[0x01], &[10])
                .expect_ack(cmd::IR_STATE, 0, &[0x00], &[0x00])
                .expect_ack(cmd::PANEL_LOCK, 0, &[], &[0x01])
                .expect_ack(cmd::ALL_KEYS_LOCK, 0, &[0x01], &[0x01])
                .expect_ack(cmd::SAFETY_LOCK, 0, &[], &[0x00])
                .expect_ack(cmd::OSD, 0, &[0x00], &[0x00])
                .expect_ack(cmd::DISPLAY_ID, 0, &[0x01], &[0x01])
                .expect_ack(cmd::STANDBY, 0, &[], &[0x02])
                .expect_ack(cmd::AUTO_POWER, 0, &[0x01], &[0x01])
                .expect_ack(cmd::NETWORK_STANDBY, 0, &[], &[0x01])
                .expect_ack(cmd::ENERGY_SAVING, 0, &[0x04], &[0x04])
                .expect_ack(cmd::PICTURE_MODE, 0, &[], &[0x14])
                .expect_ack(cmd::SOUND_MODE, 0, &[0x01], &[0x01])
                .expect_ack(cmd::COLOR_TONE, 0, &[], &[0x02])
                .expect_ack(cmd::COLOR_TEMPERATURE, 0, &[65], &[65])
                .expect_ack(cmd::PICTURE_ASPECT, 0, &[0x01], &[0x01])
                .expect_ack(cmd::INPUT_SOURCE, 0, &[], &[0x25])
                .expect_ack(cmd::VIRTUAL_REMOTE, 0, &[0x1A], &[0x1A])
                .expect_ack(cmd::RESET, 0, &[0x00], &[0x00]),
        );
        assert_eq!(d.mute().unwrap(), MuteState::Unavailable);
        d.set_mute(true).unwrap();
        d.step_volume(true).unwrap();
        d.step_volume(false).unwrap();
        d.set_remote_control_enabled(false).unwrap();
        assert!(d.panel_lock().unwrap());
        d.set_all_keys_lock(true).unwrap();
        assert!(!d.safety_lock().unwrap());
        d.set_osd_enabled(false).unwrap();
        d.show_display_id(true).unwrap();
        assert_eq!(d.standby().unwrap(), StandbyMode::Auto);
        d.set_auto_power(true).unwrap();
        assert!(d.network_standby().unwrap());
        d.set_energy_saving(EnergySaving::PictureOff).unwrap();
        assert_eq!(d.picture_mode().unwrap(), PictureMode::Advertisement);
        d.set_sound_mode(SoundMode::Music).unwrap();
        assert_eq!(d.color_tone().unwrap(), ColorTone::Normal);
        d.set_color_temperature(65).unwrap();
        d.set_picture_aspect(PictureAspect::Video16x9).unwrap();
        assert_eq!(d.input_source().unwrap(), InputSource::DisplayPort1);
        d.press_key(RemoteKey::Menu).unwrap();
        d.reset(ResetTarget::Picture).unwrap();
        done(d);
    }

    #[test]
    fn clock() {
        let t = DateTime::new(2026, 12, 19, 0, 30, 5).unwrap();
        let wire = [19, 12, 30, 5, 12, 0x07, 0xEA, 1];
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::CLOCK_S, 0, &[], &wire)
                .expect_ack(cmd::CLOCK_S, 0, &wire, &[]),
        );
        assert_eq!(d.clock().unwrap(), t);
        d.set_clock(t).unwrap();
        done(d);
    }

    #[test]
    fn network() {
        let config = NetworkConfig {
            ip: Ipv4Addr::new(192, 0, 2, 10),
            subnet_mask: Ipv4Addr::new(255, 255, 255, 0),
            gateway: Ipv4Addr::new(192, 0, 2, 1),
            dns: Ipv4Addr::new(192, 0, 2, 1),
        };
        let mut d = display(
            MockTransport::new()
                .expect_ack(cmd::NETWORK_CONFIGURATION, 0, &[], &config.pack())
                .expect_ack(cmd::NETWORK_CONFIGURATION, 0, &config.pack(), &[])
                .expect_ack(cmd::NETWORK_MODE, 0, &[], &[0x00])
                .expect_ack(cmd::NETWORK_MODE, 0, &[0x01], &[0x01])
                .expect_ack(cmd::MDC_CONNECTION, 0, &[], &[0x00]),
        );
        assert_eq!(d.network_configuration().unwrap(), config);
        d.set_network_configuration(config).unwrap();
        assert_eq!(d.network_mode().unwrap(), NetworkMode::Dynamic);
        d.set_network_mode(NetworkMode::Static).unwrap();
        assert_eq!(d.mdc_connection().unwrap(), MdcConnection::Rs232c);
        done(d);
    }

    #[test]
    fn raw_get_and_set() {
        let launcher = Command::with_sub(0xC7, 0x82);
        let mut d = display(
            MockTransport::new()
                .expect_ack(launcher, 0, &[], b"http://192.0.2.1/")
                .expect_ack(launcher, 0, b"http://x/", b"http://x/"),
        );
        assert_eq!(d.get(launcher).unwrap(), b"http://192.0.2.1/");
        assert_eq!(d.set(launcher, b"http://x/").unwrap(), b"http://x/");
        assert!(matches!(
            d.set(launcher, &[]),
            Err(Error::InvalidArgument(_))
        ));
        assert_eq!(d.last_command(), Some("C7:82 68:74:74:70:3a:2f:2f:78:2f"));
        done(d);
    }

    #[test]
    fn broadcast_without_reply() {
        let mut d = display(MockTransport::new().expect_silence(cmd::POWER, BROADCAST_ID, &[1]));
        d.set_display_id(BROADCAST_ID);
        d.send_without_reply(cmd::POWER, &[1]).unwrap();
        done(d);
    }

    #[test]
    fn legacy_id_zero() {
        let mut d = display(MockTransport::new().expect_ack(
            cmd::legacy::TREBLE,
            cmd::legacy::ID_ZERO,
            &[],
            &[50],
        ));
        d.set_display_id(cmd::legacy::ID_ZERO);
        assert_eq!(d.get(cmd::legacy::TREBLE).unwrap(), [50]);
        done(d);
    }

    #[test]
    fn reopen_reaches_the_transport() {
        let mut d = display(MockTransport::new());
        d.reopen().unwrap();
        assert_eq!(d.into_transport().reopens(), 1);
    }
}
