# samsung-rs

Synchronous Rust control and diagnostics for Samsung displays, over RS-232C and Ethernet, in both of Samsung's control protocols:

- **MDC** (Multiple Display Control), for commercial and signage displays. Read power, input, health and identity, change them, or send any other MDC command raw. The protocol follows the MDC specification v15.0 (2020-11-06), with [python-samsung-mdc](https://github.com/vgavro/samsung-mdc) as the reference implementation. Codes from the 2007 v2.0 specification for older Samsung LFDs (the `SyncMaster` DX range) are available as raw commands.
- **EX-Link**, for consumer TVs over RS-232C. It covers power, volume, mute, inputs, channels and remote keys from Samsung's 2009–2019 command tables, and status queries on sets from 2011 on.

No command has been tested on a display yet: everything is backed by Samsung documents and other implementations, and unit-tested against a mock transport. Every source, and which commands each one backs, is listed in [`docs/sources.md`](docs/sources.md).

## Using the library

`Display<T>` takes any transport that implements `Transport` and its `protocol::ReadExact` supertrait. The built-in transports are a POSIX serial port at 9600 baud, 8N1, and MDC over Ethernet (TCP port 1515, with optional TLS and PIN authentication). Use `Display::open` with a serial port path or a `tcp://` URL, or pass a concrete transport to `Display::new`. Calls return `samsung_rs::Result` with a typed `samsung_rs::Error`; a command the display refuses is `Error::Nak` with Samsung's error code. Support varies by model, and most commands are refused while the display is off, so check the result of each command.

```rust,no_run
# #[cfg(all(unix, feature = "serial"))]
# fn main() -> samsung_rs::Result<()> {
use samsung_rs::{Display, PowerState};

// Display ID 0 is the common factory default; 1 is the other usual one.
let mut display = Display::open("/dev/ttyUSB0", 0)?;
if display.power()? != PowerState::On {
    display.set_power(PowerState::On)?;
}
let report = samsung_rs::diagnostics::snapshot(&mut display)?;
println!("{}", report.to_json());
# Ok(())
# }
# #[cfg(not(all(unix, feature = "serial")))]
# fn main() {}
```

`MockTransport` is a scripted display for tests without hardware. It checks every request byte for byte and answers with the scripted reply:

```rust
use samsung_rs::{Display, InputSource, MockTransport, commands};

let mock = MockTransport::new()
    .expect_ack(commands::INPUT_SOURCE, 0, &[], &[0x21])
    .expect_nak(commands::INPUT_SOURCE, 0, &[0x25], 0x01);
let mut display = Display::new(mock);
assert_eq!(display.input_source().unwrap(), InputSource::Hdmi1);
assert!(display.set_input_source(InputSource::DisplayPort1).is_err());
display.into_transport().assert_done();
```

Beyond the basics above, every command in MDC spec v15.0 and python-samsung-mdc has a typed method. The single-byte settings (picture, sound, OSD, power, LED and outdoor options) are in the `settings` module. Timers, holidays, daylight saving, weekly restart and auto lamp are in `schedule`. The remaining multi-field commands (ticker, video wall layout, sensors, pixel shift, auto source, and the `MagicInfo` and launcher URLs) are in `signage`. The few commands left untyped have layouts that change between model years; send them, or any other command, with `Display::get` and `Display::set`:

```rust,no_run
# fn demo<T: samsung_rs::Transport>(display: &mut samsung_rs::Display<T>) -> samsung_rs::Result<()> {
use samsung_rs::protocol::Command;

// PIP status (0x07): size and source.
let pip = display.get(Command::new(0x07))?;
# Ok(())
# }
```

### EX-Link

`ExLink<T>` drives a consumer TV over the same transports. EX-Link is mostly write-only: commands are acknowledged but not echoed, and only sets from 2011 on answer status queries.

```rust
use samsung_rs::exlink::{self, ExLink, ExLinkInput};
use samsung_rs::MockTransport;

let mock = MockTransport::new()
    .expect_raw(&exlink::commands::POWER_ON.encode(), Some(&exlink::ACK))
    .expect_raw(&ExLinkInput::Hdmi(2).command().unwrap().encode(), Some(&exlink::ACK));
let mut tv = ExLink::new(mock);
tv.power_on().unwrap();
tv.set_input(ExLinkInput::Hdmi(2)).unwrap();
tv.into_transport().assert_done();
```

The TV's `EX-LINK` / `RS-232C (SERVICE)` jack usually has to be switched to UART in the service menu first; `docs/sources.md` has the wiring and setup notes.

### Transports

`Target::parse`, and so `Display::open` and the CLI's `--target`, accepts:

| Target | Transport |
| --- | --- |
| `/dev/ttyUSB0` (any path) | `SerialTransport`, RS-232C |
| `tcp://192.0.2.10` or `tcp://host:1515` | `TcpTransport::connect`, plain TCP; the port defaults to 1515 |
| `tcp://PIN@host[:port]` | `TcpTransport::connect_tls`, TLS authenticated with the display's MDC PIN (feature `tls`) |

Displays with "Secured Protocol" on (the default on recent models) send `MDCSTART<<TLS>>` when a connection opens. Over plain TCP that shows up as `Error::TlsRequired` on the first command. Connect with the PIN instead; a wrong PIN is `Error::AuthFailed` with Samsung's code. The display's certificate is self-signed and not verified, so the PIN is what authenticates. Displays close idle connections, so `TcpTransport` reconnects (and authenticates again) when it finds its connection closed before a command. Set the display's MDC connection to RJ45 in its menu for Ethernet control.

The transport is a trait, so callers can bring their own (a serial server, a test double).

## Cargo features

| Feature | Default | Provides |
| --- | --- | --- |
| `serial` | On | 9600 baud, 8N1 POSIX serial transport on Unix |
| `tcp` | On | MDC over Ethernet (TCP port 1515), standard library only |
| `tls` | Off | TLS with PIN authentication for `tcp`, via rustls (ring) |
| `cli` | Off | The `samsung-rs` command-line tool |

The protocol, types and mock transport also work with default features disabled. On Windows, `tcp` and `tls` work; `serial` does not.

## Wiring

MDC uses the display's `RS232C IN` port (a 3.5 mm stereo jack or a DE-9, depending on the model) at 9600 baud, 8 data bits, no parity, 1 stop bit, no flow control. A USB-to-serial adapter works. Set the display's MDC connection to RS-232C in its menu; when it is set to RJ45, serial MDC does not answer. Displays daisy-chained from `RS232C OUT` are told apart by their display ID.

## Using the CLI from a checkout

```sh
cargo run --features cli -- --target /dev/ttyUSB0 status
cargo run --features cli -- --target /dev/ttyUSB0 --display-id 1 power on
cargo run --features cli -- --target /dev/ttyUSB0 diagnostics
cargo run --features cli -- --target /dev/ttyUSB0 exlink input hdmi1
cargo run --features cli,tls -- --target tcp://0000@192.0.2.10 status
```

`samsung-rs --help` lists every command. Set `RUST_LOG=trace` to see every frame sent and received.

## Releases

Each `vYYYY.M.PATCH` tag publishes:

- **A GitHub Release** with the `samsung-rs` CLI prebuilt for Linux (static musl: `x86_64`, `aarch64`, `armv7`) macOS (Apple Silicon and Intel), and Windows (`x86_64`, TCP only), built with the `tls` feature. It also has `SHA256SUMS`, a cosign `.sigstore.json` bundle for each file, and build-provenance attestations (`gh attestation verify <file> --repo Screenly-Labs/samsung-rs`).
- **A container image** of the Linux CLI, `ghcr.io/screenly-labs/samsung-rs`, for amd64, arm64 and arm/v7, tagged with the version, `YYYY.M` and `latest`:

  ```sh
  docker run --rm --device /dev/ttyUSB0 ghcr.io/screenly-labs/samsung-rs --target /dev/ttyUSB0 status
  ```

The crate isn't on crates.io. To use the library, depend on a release tag:

```toml
samsung-rs = { git = "https://github.com/Screenly-Labs/samsung-rs", tag = "v2026.12.0" }
```

## Versioning

samsung-rs uses calendar versioning like Anthias: `YYYY.M.PATCH`, with no leading zero on the month (for example `2026.12.0`), tagged `vYYYY.M.PATCH`. `PATCH` counts releases within the month, starting from 0. Cargo treats the year as the major version, so `samsung-rs = "2026.12"` accepts any later release in the same year. Use `samsung-rs = "~2026.12"` to stay within one month.

## License

Apache-2.0; see `LICENSE`.

## Acknowledgements

The MDC framing, command codes and value tables follow Victor Gavro's [python-samsung-mdc](https://github.com/vgavro/samsung-mdc), which is BSD-3-Clause licensed and implements MDC specification v15.0 (2020-11-06). Its license is included in `data/LICENSE-python-samsung-mdc.txt`. The EX-Link status query handling follows the Home Assistant project's [samsung-exlink](https://github.com/home-assistant-libs/samsung-exlink) (MIT). Samsung does not publish the MDC specification openly; it is normally obtained through Samsung's B2B and partner channels.
