//! `samsung-rs`: talk to a Samsung display from a shell.
//!
//! For checking a display by hand:
//!
//! ```text
//! samsung-rs --target /dev/ttyUSB0 status
//! samsung-rs --target /dev/ttyUSB0 --display-id 1 power on
//! samsung-rs --target /dev/ttyUSB0 diagnostics
//! samsung-rs --target /dev/ttyUSB0 get 0x1B:0x85
//! samsung-rs --target tcp://192.0.2.10 status
//! samsung-rs --target tcp://0000@192.0.2.10:1515 status
//! ```

use std::process::ExitCode;
use std::time::Duration;

use samsung_rs::exlink::{ExLinkInput, ExLinkKey, ExLinkPower};
use samsung_rs::protocol::{self, Command};
use samsung_rs::transport::DEFAULT_REPLY_TIMEOUT;
use samsung_rs::{
    Display, ExLink, InputSource, PowerState, RemoteKey, Target, Transport, diagnostics,
};

const USAGE: &str = "\
usage: samsung-rs --target TARGET [--display-id ID] [--timeout MS] COMMAND
       samsung-rs --version

TARGET is a serial port path (RS-232C, 9600 8N1), tcp://HOST[:PORT] for
MDC over Ethernet (port 1515 by default), or tcp://PIN@HOST[:PORT] for
displays with Secured Protocol on (TLS, authenticated with the MDC PIN).
--display-id is 0-254 (default 0); 254 (0xFE) reaches any single display
whose ID is unknown.

commands:
  status                    power, volume, mute, input and picture size
  info                      model, serial number, firmware
  diagnostics               everything above plus health, as JSON
  power [on|off|reboot]     read or set the power state
  panel [on|off]            read or switch the panel, leaving the display powered
  input [SOURCE]            read or switch the input (see `inputs`)
  volume [0-100]            read or set the volume
  mute [on|off]             read or set audio mute
  backlight [0-100]         read or set the backlight level
  key KEY...                press remote control keys (see `keys`)
  clock                     the display's clock
  get CMD[:SUB]             send a raw get, e.g. get 0x1B:0x85
  set CMD[:SUB] BYTE...     send a raw set, e.g. set 0x11 0x01
  inputs                    list input source names
  keys                      list remote control key names

EX-Link, for Samsung consumer TVs (--display-id is ignored):
  exlink power [on|off]     read (2011+ sets) or set the power state
  exlink volume [0-100]     read (2011+ sets) or set the volume
  exlink mute on|off        set audio mute (reads it first; 2011+ sets)
  exlink input SOURCE       tv, av1-3, s_video1-3, component1-3, pc1-3, hdmi1-4, dvi1-3
  exlink channel N[-M]      tune to a channel
  exlink key KEY...         press remote keys (see `exlink keys`)
  exlink raw B1 B2 B3 B4    send any command, e.g. exlink raw 0x0B 0x0A 0x01 0x00
  exlink keys               list key names";

struct Args {
    target: Option<String>,
    display_id: u8,
    timeout: Duration,
    command: Vec<String>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        target: None,
        display_id: 0,
        timeout: DEFAULT_REPLY_TIMEOUT,
        command: Vec::new(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--target" => args.target = Some(it.next().ok_or("--target needs a value")?),
            "--display-id" => {
                let value = it.next().ok_or("--display-id needs a value")?;
                args.display_id =
                    parse_byte(&value).map_err(|_| "--display-id must be 0-254 (or 0xFE)")?;
            }
            "--timeout" => {
                let ms: u64 = it
                    .next()
                    .ok_or("--timeout needs a value")?
                    .parse()
                    .map_err(|_| "--timeout must be milliseconds")?;
                args.timeout = Duration::from_millis(ms);
            }
            "-h" | "--help" => return Err(String::new()),
            "-V" | "--version" => {
                println!("samsung-rs {}", samsung_rs::VERSION);
                std::process::exit(0);
            }
            _ => {
                args.command.push(arg);
                args.command.extend(it.by_ref());
            }
        }
    }
    if args.command.is_empty() {
        return Err(String::new());
    }
    Ok(args)
}

fn parse_byte(value: &str) -> Result<u8, String> {
    let value = value.trim();
    let parsed = match value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        Some(hex) => u8::from_str_radix(hex, 16),
        None => value.parse(),
    };
    parsed.map_err(|_| format!("{value:?} is not a byte (0-255 or 0x00-0xFF)"))
}

fn parse_command(value: &str) -> Result<Command, String> {
    match value.split_once(':') {
        Some((code, sub)) => Ok(Command::with_sub(parse_byte(code)?, parse_byte(sub)?)),
        None => Ok(Command::new(parse_byte(value)?)),
    }
}

fn on_off(value: &str) -> Result<bool, String> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("expected on or off, got {value:?}")),
    }
}

fn level(value: &str) -> Result<u8, String> {
    value
        .parse::<u8>()
        .ok()
        .filter(|v| *v <= 100)
        .ok_or_else(|| format!("expected 0-100, got {value:?}"))
}

fn run<T: Transport>(display: &mut Display<T>, command: &[String]) -> Result<(), String> {
    let e = |err: samsung_rs::Error| err.to_string();
    let words: Vec<&str> = command.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["status"] => {
            let s = display.status().map_err(e)?;
            println!("power: {}", s.power);
            match s.volume {
                Some(v) => println!("volume: {v}"),
                None => println!("volume: unavailable"),
            }
            println!("mute: {}", s.mute);
            println!("input: {}", s.input);
            println!("aspect: {}", s.aspect);
        }
        ["info"] => {
            println!("model: {}", display.model_name().map_err(e)?);
            println!("serial: {}", display.serial_number().map_err(e)?);
            println!("firmware: {}", display.software_version().map_err(e)?);
        }
        ["diagnostics"] => {
            println!("{}", diagnostics::snapshot(display).map_err(e)?.to_json());
        }
        ["power"] => println!("{}", display.power().map_err(e)?),
        ["power", state] => {
            let state = match *state {
                "on" => PowerState::On,
                "off" => PowerState::Off,
                "reboot" => PowerState::Reboot,
                other => return Err(format!("unknown power state {other:?}")),
            };
            display.set_power(state).map_err(e)?;
        }
        ["panel"] => println!(
            "{}",
            if display.panel_on().map_err(e)? {
                "on"
            } else {
                "off"
            }
        ),
        ["panel", state] => display.set_panel_on(on_off(state)?).map_err(e)?,
        ["input"] => println!("{}", display.input_source().map_err(e)?),
        ["input", name] => {
            let source = InputSource::from_name(name)
                .ok_or_else(|| format!("unknown input {name:?}; see `inputs`"))?;
            display.set_input_source(source).map_err(e)?;
        }
        ["volume"] => println!("{}", display.volume().map_err(e)?),
        ["volume", v] => display.set_volume(level(v)?).map_err(e)?,
        ["mute"] => println!("{}", display.mute().map_err(e)?),
        ["mute", state] => display.set_mute(on_off(state)?).map_err(e)?,
        ["backlight"] => println!("{}", display.backlight().map_err(e)?),
        ["backlight", v] => display.set_backlight(level(v)?).map_err(e)?,
        ["key", keys @ ..] if !keys.is_empty() => {
            for name in keys {
                let key = RemoteKey::from_name(name)
                    .ok_or_else(|| format!("unknown key {name:?}; see `keys`"))?;
                display.press_key(key).map_err(e)?;
            }
        }
        ["clock"] => println!("{}", display.clock().map_err(e)?),
        ["get", code] => {
            let reply = display.get(parse_command(code)?).map_err(e)?;
            println!("{}", protocol::hex(&reply));
        }
        ["set", code, bytes @ ..] if !bytes.is_empty() => {
            let data = bytes
                .iter()
                .map(|b| parse_byte(b))
                .collect::<Result<Vec<u8>, _>>()?;
            let reply = display.set(parse_command(code)?, &data).map_err(e)?;
            println!("{}", protocol::hex(&reply));
        }
        _ => {
            return Err(format!(
                "unknown command {:?}\n\n{USAGE}",
                command.join(" ")
            ));
        }
    }
    Ok(())
}

fn run_exlink<T: Transport>(tv: &mut ExLink<T>, words: &[&str]) -> Result<(), String> {
    let e = |err: samsung_rs::Error| err.to_string();
    match words {
        ["power"] => {
            let state = match tv.power().map_err(e)? {
                ExLinkPower::On => "on".to_string(),
                ExLinkPower::Standby => "standby".to_string(),
                ExLinkPower::Off => "off".to_string(),
                ExLinkPower::FullOff => "full_off".to_string(),
                ExLinkPower::Other(v) => format!("unknown ({v:#04x})"),
            };
            println!("{state}");
        }
        ["power", "on"] => tv.power_on().map_err(e)?,
        ["power", "off"] => tv.power_off().map_err(e)?,
        ["volume"] => println!("{}", tv.volume().map_err(e)?),
        ["volume", v] => tv.set_volume(level(v)?).map_err(e)?,
        ["mute", state] => tv.set_mute(on_off(state)?).map_err(e)?,
        ["input", name] => {
            let input =
                ExLinkInput::from_name(name).ok_or_else(|| format!("unknown input {name:?}"))?;
            tv.set_input(input).map_err(e)?;
        }
        ["channel", channel] => {
            let parse = |v: &str| {
                v.parse::<u16>()
                    .map_err(|_| format!("bad channel {channel:?}"))
            };
            match channel.split_once('-') {
                Some((major, minor)) => tv.set_channel(parse(major)?, Some(parse(minor)?)),
                None => tv.set_channel(parse(channel)?, None),
            }
            .map_err(e)?;
        }
        ["key", keys @ ..] if !keys.is_empty() => {
            for name in keys {
                let key = ExLinkKey::from_name(name)
                    .ok_or_else(|| format!("unknown key {name:?}; see `exlink keys`"))?;
                tv.press_key(key).map_err(e)?;
            }
        }
        ["raw", b1, b2, b3, b4] => {
            let command = samsung_rs::exlink::ExLinkCommand::new(
                parse_byte(b1)?,
                parse_byte(b2)?,
                parse_byte(b3)?,
                parse_byte(b4)?,
            );
            tv.send(command).map_err(e)?;
        }
        _ => return Err(format!("unknown command {:?}\n\n{USAGE}", words.join(" "))),
    }
    Ok(())
}

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let args = match parse_args() {
        Ok(args) => args,
        Err(msg) => {
            if !msg.is_empty() {
                eprintln!("{msg}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match args.command.first().map(String::as_str) {
        Some("inputs") => {
            for source in InputSource::ALL {
                println!("{:<20} {:#04x}", source.name(), source.value());
            }
            return ExitCode::SUCCESS;
        }
        Some("exlink") if args.command.get(1).map(String::as_str) == Some("keys") => {
            for key in ExLinkKey::NAMED {
                println!("{:<20} {:#04x}", key.name(), key.code().unwrap_or_default());
            }
            println!("{:<20} 0-9", "digits");
            return ExitCode::SUCCESS;
        }
        Some("keys") => {
            for key in RemoteKey::ALL {
                println!("{:<20} {:#04x}", key.name(), key.value());
            }
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let Some(target) = args.target else {
        eprintln!("--target is required\n\n{USAGE}");
        return ExitCode::from(2);
    };
    let target = match Target::parse(&target) {
        Ok(target) => target,
        Err(err) => {
            eprintln!("--target: {err}");
            return ExitCode::from(2);
        }
    };
    if args.command.first().map(String::as_str) == Some("exlink") {
        let transport = match target.open(args.timeout) {
            Ok(transport) => transport,
            Err(err) => {
                eprintln!("{target}: {err}");
                return ExitCode::FAILURE;
            }
        };
        let mut tv = ExLink::new(transport);
        let words: Vec<&str> = args.command[1..].iter().map(String::as_str).collect();
        return match run_exlink(&mut tv, &words) {
            Ok(()) => ExitCode::SUCCESS,
            Err(msg) => {
                match tv.last_command() {
                    Some(last) => eprintln!("{msg} (command {last})"),
                    None => eprintln!("{msg}"),
                }
                ExitCode::FAILURE
            }
        };
    }
    let mut display = match target.open(args.timeout) {
        Ok(transport) => {
            let mut display = Display::new(transport);
            display.set_display_id(args.display_id);
            display
        }
        Err(err) => {
            eprintln!("{target}: {err}");
            return ExitCode::FAILURE;
        }
    };
    match run(&mut display, &args.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            match display.last_command() {
                Some(last) => eprintln!("{msg} (command {last})"),
                None => eprintln!("{msg}"),
            }
            ExitCode::FAILURE
        }
    }
}
