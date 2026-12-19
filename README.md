# samsung-rs

Synchronous Rust control and diagnostics for Samsung commercial displays over MDC (Multiple Display Control) on RS-232C. Read power, input, health and identity, change them, or send any other MDC command raw. The protocol follows the MDC specification v15.0 (2020-11-06), with [python-samsung-mdc](https://github.com/vgavro/samsung-mdc) as the reference implementation. Every source used, and which commands each one backs, is listed in [`docs/sources.md`](docs/sources.md).

## Using the library

`Display<T>` takes any transport that implements `Transport` and its `protocol::ReadExact` supertrait. The built-in transport is a POSIX serial port at 9600 baud, 8N1. Use `Display::open` to open a serial port by path, or pass a concrete transport to `Display::new`. Calls return `samsung_rs::Result` with a typed `samsung_rs::Error`; a command the display refuses is `Error::Nak` with Samsung's error code. Support varies by model, and most commands are refused while the display is off, so check the result of each command.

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

Commands without a typed method can be sent with `Display::get` and `Display::set`:

```rust,no_run
# fn demo<T: samsung_rs::Transport>(display: &mut samsung_rs::Display<T>) -> samsung_rs::Result<()> {
use samsung_rs::protocol::Command;

// URL Launcher address (0xC7, subcommand 0x82).
let url = display.get(Command::with_sub(0xC7, 0x82))?;
# Ok(())
# }
```

### Transports

The transport is a trait so that MDC over Ethernet (TCP port 1515, optionally TLS with a PIN) can be added later. It uses the same frames, so it only needs a new `Transport` implementation and a new `Target` variant. `Target::parse` already reserves `tcp://` and reports it as unavailable.

## Cargo features

| Feature | Default | Provides |
| --- | --- | --- |
| `serial` | On | 9600 baud, 8N1 POSIX serial transport on Unix |
| `cli` | Off | The `samsung-rs` command-line tool |

The protocol, types and mock transport also work with default features disabled, and on Windows.

## Wiring

MDC uses the display's `RS232C IN` port (a 3.5 mm stereo jack or a DE-9, depending on the model) at 9600 baud, 8 data bits, no parity, 1 stop bit, no flow control. A USB-to-serial adapter works. Set the display's MDC connection to RS-232C in its menu; when it is set to RJ45, serial MDC does not answer. Displays daisy-chained from `RS232C OUT` are told apart by their display ID.

## Using the CLI from a checkout

```sh
cargo run --features cli -- --target /dev/ttyUSB0 status
cargo run --features cli -- --target /dev/ttyUSB0 --display-id 1 power on
cargo run --features cli -- --target /dev/ttyUSB0 diagnostics
```

`samsung-rs --help` lists every command. Set `RUST_LOG=trace` to see every frame sent and received.

## Releases

Each `vYYYY.M.PATCH` tag publishes:

- **A GitHub Release** with the `samsung-rs` CLI prebuilt for Linux (static musl: `x86_64`, `aarch64`, `armv7`) and macOS (Apple Silicon and Intel). It also has `SHA256SUMS`, a cosign `.sigstore.json` bundle for each file, and build-provenance attestations (`gh attestation verify <file> --repo Screenly-Labs/samsung-rs`). There is no Windows build, since the only transport is the POSIX serial port.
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

The MDC framing, command codes and value tables follow Victor Gavro's [python-samsung-mdc](https://github.com/vgavro/samsung-mdc), which is BSD-3-Clause licensed and implements MDC specification v15.0 (2020-11-06). Its license is included in `data/LICENSE-python-samsung-mdc.txt`. Samsung does not publish the MDC specification openly; it is normally obtained through Samsung's B2B and partner channels.
