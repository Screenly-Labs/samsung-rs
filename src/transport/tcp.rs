//! MDC over Ethernet: TCP port 1515, optionally TLS with a PIN.
//!
//! Displays with "Secured Protocol" turned on (the default on newer
//! models) open each connection by sending `MDCSTART<<TLS>>`, then
//! expect a TLS handshake followed by the four-digit PIN set in the
//! display's menu. They answer `MDCAUTH<<PASS>>` or
//! `MDCAUTH<<FAIL:xxxx>>`. After that the frames are the same as on
//! RS-232C. This follows python-samsung-mdc's `MDCConnection`.

use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use super::{CONNECT_TIMEOUT, LAN_PORT, Transport, remaining};
use crate::protocol::{Error, ReadExact, Result};

/// What a display in secured mode sends first on every connection.
pub const TLS_BANNER: &[u8; 15] = b"MDCSTART<<TLS>>";
#[cfg(feature = "tls")]
const AUTH_PASS: &[u8; 15] = b"MDCAUTH<<PASS>>";
#[cfg(feature = "tls")]
const AUTH_FAIL: &[u8; 14] = b"MDCAUTH<<FAIL:";

/// A display's MDC port over TCP, plain or TLS.
pub struct TcpTransport {
    address: SocketAddr,
    pin: Option<String>,
    stream: Stream,
    timeout: Duration,
    /// The first bytes of a plain connection, until they are known not
    /// to be [`TLS_BANNER`].
    banner: Option<Vec<u8>>,
}

impl std::fmt::Debug for TcpTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TcpTransport")
            .field("address", &self.address)
            .field("tls", &self.pin.is_some())
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl TcpTransport {
    /// Connect to `address` (`host[:port]`; the port defaults to 1515)
    /// without TLS. A display that requires TLS makes the first command
    /// fail with [`Error::TlsRequired`].
    pub fn connect(address: &str, timeout: Duration) -> Result<Self> {
        Self::open(address, None, timeout)
    }

    /// Connect to `address` with TLS and authenticate with `pin`, the
    /// display's four-digit MDC PIN (shorter PINs are zero-padded, as
    /// python-samsung-mdc does). The display's certificate is
    /// self-signed and is not verified; the PIN is what authenticates.
    #[cfg(feature = "tls")]
    pub fn connect_tls(address: &str, pin: &str, timeout: Duration) -> Result<Self> {
        Self::open(address, Some(pin_bytes(pin)?), timeout)
    }

    fn open(address: &str, pin: Option<String>, timeout: Duration) -> Result<Self> {
        let address = resolve(address, CONNECT_TIMEOUT.min(timeout))?;
        let stream = Stream::connect(address, pin.as_deref(), timeout)?;
        let banner = matches!(stream, Stream::Plain(_)).then(Vec::new);
        Ok(Self {
            address,
            pin,
            stream,
            timeout,
            banner,
        })
    }

    /// The resolved socket address of the display.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Whether the connection uses TLS.
    #[must_use]
    pub fn is_tls(&self) -> bool {
        self.pin.is_some()
    }

    /// Check bytes that arrived on a plain connection for the TLS
    /// banner.
    fn check_banner(&mut self, bytes: &[u8]) -> Result<()> {
        let Some(seen) = &mut self.banner else {
            return Ok(());
        };
        let take = bytes.len().min(TLS_BANNER.len() - seen.len());
        seen.extend_from_slice(&bytes[..take]);
        if !TLS_BANNER.starts_with(seen) {
            self.banner = None;
        } else if seen.len() == TLS_BANNER.len() {
            return Err(Error::TlsRequired);
        }
        Ok(())
    }

    /// Discard unread input. Returns false if the display closed the
    /// connection.
    fn drain(&mut self) -> Result<bool> {
        let mut buf = [0; 256];
        self.stream.tcp().set_nonblocking(true)?;
        let result = loop {
            match self.stream.read(&mut buf) {
                Ok(0) => break Ok(false),
                Ok(n) => {
                    log::debug!("discarding {}", crate::protocol::hex(&buf[..n]));
                    if let Err(e) = self.check_banner(&buf[..n]) {
                        break Err(e);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break Ok(true),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                // A reset connection is treated like a closed one.
                Err(e) if e.kind() == io::ErrorKind::ConnectionReset => break Ok(false),
                Err(e) => break Err(e.into()),
            }
        };
        self.stream.tcp().set_nonblocking(false)?;
        result
    }
}

#[cfg(feature = "tls")]
fn pin_bytes(pin: &str) -> Result<String> {
    if pin.is_empty() || pin.len() > 4 || !pin.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidArgument(format!(
            "PIN must be 1-4 digits, got {pin:?}"
        )));
    }
    Ok(format!("{pin:0>4}"))
}

enum Stream {
    Plain(TcpStream),
    #[cfg(feature = "tls")]
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Stream {
    fn connect(address: SocketAddr, pin: Option<&str>, timeout: Duration) -> Result<Self> {
        let tcp = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT.min(timeout))?;
        tcp.set_read_timeout(Some(timeout))?;
        tcp.set_write_timeout(Some(timeout))?;
        tcp.set_nodelay(true)?;
        match pin {
            None => Ok(Self::Plain(tcp)),
            #[cfg(feature = "tls")]
            Some(pin) => tls::handshake(tcp, address, pin),
            #[cfg(not(feature = "tls"))]
            Some(_) => Err(Error::TransportUnavailable("tls")),
        }
    }

    fn tcp(&self) -> &TcpStream {
        match self {
            Self::Plain(tcp) => tcp,
            #[cfg(feature = "tls")]
            Self::Tls(tls) => tls.get_ref(),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.read(buf),
            #[cfg(feature = "tls")]
            Self::Tls(tls) => tls.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.write(buf),
            #[cfg(feature = "tls")]
            Self::Tls(tls) => tls.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(tcp) => tcp.flush(),
            #[cfg(feature = "tls")]
            Self::Tls(tls) => tls.flush(),
        }
    }
}

/// Read exactly `buf.len()` bytes before `deadline`.
fn read_until(stream: &mut Stream, buf: &mut [u8], deadline: Instant) -> Result<()> {
    let mut filled = 0;
    while filled < buf.len() {
        stream.tcp().set_read_timeout(Some(remaining(deadline)?))?;
        match stream.read(&mut buf[filled..]) {
            Ok(0) => return Err(Error::Io(io::ErrorKind::UnexpectedEof.into())),
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

impl ReadExact for TcpTransport {
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
        let deadline = Instant::now() + self.timeout;
        read_until(&mut self.stream, buf, deadline)?;
        self.check_banner(buf)
    }
}

impl Transport for TcpTransport {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        if !self.drain()? {
            // Displays close idle connections; one closed since the last
            // command is reopened rather than reported.
            log::debug!("{} closed the connection; reconnecting", self.address);
            self.reopen()?;
        }
        let deadline = Instant::now() + self.timeout;
        let mut unsent = data;
        while !unsent.is_empty() {
            self.stream
                .tcp()
                .set_write_timeout(Some(remaining(deadline)?))?;
            match self.stream.write(unsent) {
                Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero).into()),
                Ok(n) => unsent = &unsent[n..],
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e.into()),
            }
        }
        self.stream.flush()?;
        Ok(())
    }

    fn reopen(&mut self) -> Result<()> {
        self.stream = Stream::connect(self.address, self.pin.as_deref(), self.timeout)?;
        self.banner = matches!(self.stream, Stream::Plain(_)).then(Vec::new);
        Ok(())
    }

    fn timeout(&self) -> Duration {
        self.timeout
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }
}

#[cfg(feature = "tls")]
mod tls {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
    use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
    use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme};

    use super::{AUTH_FAIL, AUTH_PASS, Stream, TLS_BANNER, read_until};
    use crate::protocol::{Error, Result, hex, unexpected};

    /// Displays present a self-signed certificate; the PIN is the
    /// credential. Signatures are still checked so the handshake itself
    /// is sound.
    #[derive(Debug)]
    struct AnyCertificate(Arc<CryptoProvider>);

    impl ServerCertVerifier for AnyCertificate {
        fn verify_server_cert(
            &self,
            _end_entity: &CertificateDer<'_>,
            _intermediates: &[CertificateDer<'_>],
            _server_name: &ServerName<'_>,
            _ocsp_response: &[u8],
            _now: UnixTime,
        ) -> std::result::Result<ServerCertVerified, rustls::Error> {
            Ok(ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            dss: &DigitallySignedStruct,
        ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
            verify_tls12_signature(
                message,
                cert,
                dss,
                &self.0.signature_verification_algorithms,
            )
        }

        fn verify_tls13_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            dss: &DigitallySignedStruct,
        ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
            verify_tls13_signature(
                message,
                cert,
                dss,
                &self.0.signature_verification_algorithms,
            )
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            self.0.signature_verification_algorithms.supported_schemes()
        }
    }

    fn tls_error(e: rustls::Error) -> Error {
        Error::Io(std::io::Error::other(e))
    }

    pub(super) fn handshake(tcp: TcpStream, address: SocketAddr, pin: &str) -> Result<Stream> {
        let timeout = tcp.read_timeout()?.unwrap_or(Duration::from_secs(5));
        let deadline = Instant::now() + timeout;
        let mut stream = Stream::Plain(tcp);

        let mut banner = [0; TLS_BANNER.len()];
        read_until(&mut stream, &mut banner, deadline)?;
        if &banner != TLS_BANNER {
            return Err(unexpected(format!(
                "expected the TLS banner, got {}",
                hex(&banner)
            )));
        }

        // ring is deprecated in rustls only for lacking post-quantum key
        // exchange, which displays do not offer. aws-lc-rs would need a C
        // toolchain for every cross target.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(tls_error)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AnyCertificate(provider)))
            .with_no_client_auth();
        let name = ServerName::IpAddress(address.ip().into());
        let connection = ClientConnection::new(Arc::new(config), name).map_err(tls_error)?;
        let Stream::Plain(tcp) = stream else {
            unreachable!("the stream is plain until here")
        };
        let mut stream = Stream::Tls(Box::new(rustls::StreamOwned::new(connection, tcp)));

        stream.write_all(pin.as_bytes())?;
        stream.flush()?;
        let mut reply = [0; AUTH_PASS.len()];
        read_until(&mut stream, &mut reply, deadline)?;
        if &reply == AUTH_PASS {
            return Ok(stream);
        }
        if reply.starts_with(AUTH_FAIL) {
            let mut rest = [0; 5];
            read_until(&mut stream, &mut rest, deadline)?;
            let code = [reply[14], rest[0], rest[1], rest[2]];
            if &rest[3..] == b">>"
                && let Some(code) = std::str::from_utf8(&code)
                    .ok()
                    .and_then(|c| u16::from_str_radix(c, 16).ok())
            {
                return Err(Error::AuthFailed(code));
            }
        }
        Err(unexpected(format!(
            "unexpected TLS authentication reply {}",
            hex(&reply)
        )))
    }
}

/// Resolve `address`, adding the default port. A literal IP address is
/// used as is; a host name is looked up on a worker thread, bounded by
/// `limit`, because the system resolver has no timeout of its own.
fn resolve(address: &str, limit: Duration) -> Result<SocketAddr> {
    resolve_with(address, limit, |host| {
        host.to_socket_addrs().map(Iterator::collect)
    })
}

fn resolve_with(
    address: &str,
    limit: Duration,
    lookup: impl FnOnce(String) -> io::Result<Vec<SocketAddr>> + Send + 'static,
) -> Result<SocketAddr> {
    if let Ok(literal) = address.parse::<SocketAddr>() {
        return Ok(literal);
    }
    let bare = address.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = bare.parse::<IpAddr>() {
        return Ok(SocketAddr::new(ip, LAN_PORT));
    }
    if address.is_empty() {
        return Err(Error::InvalidArgument("empty address".into()));
    }
    let with_port = if has_port(address) {
        address.to_string()
    } else {
        format!("{address}:{LAN_PORT}")
    };
    let (tx, rx) = mpsc::channel();
    // A stalled lookup is abandoned rather than waited for; the thread
    // exits on its own once the resolver gives up.
    thread::Builder::new()
        .name("samsung-rs-resolve".into())
        .spawn(move || {
            let _ = tx.send(lookup(with_port));
        })?;
    let addresses = match rx.recv_timeout(limit) {
        Ok(result) => result?,
        Err(RecvTimeoutError::Timeout) => return Err(Error::Timeout),
        Err(RecvTimeoutError::Disconnected) => Vec::new(),
    };
    addresses
        .into_iter()
        .next()
        .ok_or_else(|| Error::InvalidArgument(format!("cannot resolve {address:?}")))
}

fn has_port(address: &str) -> bool {
    // host:port, but not a bare IPv6 address.
    match address.rsplit_once(':') {
        Some((host, port)) => !host.contains(':') && port.parse::<u16>().is_ok(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::encode_reply;
    use crate::{Display, PowerState, commands};
    use std::net::TcpListener;

    const SHORT: Duration = Duration::from_secs(2);

    /// Read one MDC request from `stream`.
    fn read_request(stream: &mut impl Read) -> io::Result<Vec<u8>> {
        let mut head = [0; 4];
        stream.read_exact(&mut head)?;
        let mut rest = vec![0; usize::from(head[3]) + 1];
        stream.read_exact(&mut rest)?;
        let mut frame = head.to_vec();
        frame.extend(rest);
        Ok(frame)
    }

    /// A display simulator: ACKs every request, echoing its data, and
    /// answers power gets with "on".
    fn serve(stream: &mut (impl Read + Write), requests: usize) {
        for _ in 0..requests {
            let Ok(frame) = read_request(stream) else {
                return;
            };
            let (command, id) = (frame[1], frame[2]);
            let data = if command == commands::POWER.code && frame[3] == 0 {
                vec![PowerState::On.value()]
            } else {
                frame[4..frame.len() - 1].to_vec()
            };
            let reply = encode_reply(id, true, command, &data).unwrap();
            stream.write_all(&reply).unwrap();
        }
    }

    fn listener() -> (TcpListener, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        (listener, address)
    }

    #[test]
    fn talks_mdc_over_tcp() {
        let (listener, address) = listener();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            serve(&mut stream, 2);
        });
        let transport = TcpTransport::connect(&address, SHORT).unwrap();
        assert!(!transport.is_tls());
        let mut display = Display::new(transport);
        assert_eq!(display.power().unwrap(), PowerState::On);
        display.set_volume(30).unwrap();
        server.join().unwrap();
    }

    #[test]
    fn reconnects_after_the_display_closes_the_connection() {
        let (listener, address) = listener();
        let server = thread::spawn(move || {
            let (mut first, _) = listener.accept().unwrap();
            serve(&mut first, 1);
            drop(first);
            let (mut second, _) = listener.accept().unwrap();
            serve(&mut second, 1);
        });
        let mut display = Display::new(TcpTransport::connect(&address, SHORT).unwrap());
        assert_eq!(display.power().unwrap(), PowerState::On);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(display.power().unwrap(), PowerState::On);
        server.join().unwrap();
    }

    #[test]
    fn a_secured_display_needs_tls() {
        for wait_for_request in [false, true] {
            let (listener, address) = listener();
            let server = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                if wait_for_request {
                    // The banner arrives after the command was sent.
                    read_request(&mut stream).unwrap();
                }
                stream.write_all(TLS_BANNER).unwrap();
                thread::sleep(Duration::from_millis(300));
            });
            let mut display = Display::new(TcpTransport::connect(&address, SHORT).unwrap());
            if !wait_for_request {
                thread::sleep(Duration::from_millis(100));
            }
            let error = display.power().unwrap_err();
            assert!(matches!(error, Error::TlsRequired), "{error:?}");
            server.join().unwrap();
        }
    }

    #[test]
    fn replies_that_merely_start_like_the_banner_are_fine() {
        let mut transport = {
            let (listener, address) = listener();
            let server = thread::spawn(move || listener.accept().unwrap());
            let t = TcpTransport::connect(&address, SHORT).unwrap();
            drop(server.join().unwrap());
            t
        };
        transport.check_banner(b"MDC").unwrap();
        transport.check_banner(&[0xAA]).unwrap();
        assert!(transport.banner.is_none());
        transport.check_banner(TLS_BANNER).unwrap();
    }

    #[test]
    fn connection_refused_is_an_error() {
        let (listener, address) = listener();
        drop(listener);
        // Linux and macOS report the refusal at once; Windows retries
        // until the connect timeout.
        let error = TcpTransport::connect(&address, SHORT).unwrap_err();
        assert!(matches!(error, Error::Io(_) | Error::Timeout), "{error:?}");
    }

    #[test]
    fn adds_the_default_port() {
        let limit = Duration::from_secs(1);
        assert_eq!(resolve("127.0.0.1", limit).unwrap().port(), LAN_PORT);
        assert_eq!(resolve("127.0.0.1:9", limit).unwrap().port(), 9);
        assert_eq!(resolve("::1", limit).unwrap().port(), LAN_PORT);
        assert_eq!(resolve("[::1]", limit).unwrap().port(), LAN_PORT);
        assert_eq!(resolve("[::1]:9", limit).unwrap().port(), 9);
        assert!(!has_port("::1"));
        assert!(resolve("", limit).is_err());
    }

    #[test]
    fn host_names_get_the_default_port() {
        let address = resolve_with("display.example", Duration::from_secs(1), |host| {
            assert_eq!(host, "display.example:1515");
            Ok(vec!["192.0.2.10:1515".parse().unwrap()])
        })
        .unwrap();
        assert_eq!(address.port(), LAN_PORT);
    }

    #[test]
    fn a_stalled_lookup_times_out() {
        let (release, wait) = mpsc::channel::<()>();
        let error = resolve_with("display.example", Duration::from_millis(50), move |_| {
            let _ = wait.recv();
            Ok(Vec::new())
        })
        .unwrap_err();
        assert!(matches!(error, Error::Timeout), "{error:?}");
        let _ = release.send(());
    }

    #[cfg(feature = "tls")]
    mod tls {
        use super::*;
        use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
        use rustls::{ServerConfig, ServerConnection, StreamOwned};
        use std::sync::Arc;

        fn server_config() -> Arc<ServerConfig> {
            let cert = rcgen::generate_simple_self_signed(vec!["display".into()]).unwrap();
            let key =
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der()));
            #[allow(deprecated)]
            let provider = Arc::new(rustls::crypto::ring::default_provider());
            Arc::new(
                ServerConfig::builder_with_provider(provider)
                    .with_safe_default_protocol_versions()
                    .unwrap()
                    .with_no_client_auth()
                    .with_single_cert(vec![cert.cert.der().clone()], key)
                    .unwrap(),
            )
        }

        /// A secured display with PIN `0042`.
        fn secured_display(requests: usize) -> (String, thread::JoinHandle<()>) {
            let (listener, address) = listener();
            let config = server_config();
            let server = thread::spawn(move || {
                let (mut tcp, _) = listener.accept().unwrap();
                tcp.write_all(TLS_BANNER).unwrap();
                let connection = ServerConnection::new(config).unwrap();
                let mut tls = StreamOwned::new(connection, tcp);
                let mut pin = [0; 4];
                tls.read_exact(&mut pin).unwrap();
                if &pin == b"0042" {
                    tls.write_all(AUTH_PASS).unwrap();
                    serve(&mut tls, requests);
                } else {
                    tls.write_all(b"MDCAUTH<<FAIL:0002>>").unwrap();
                }
                tls.flush().unwrap();
                tls.conn.send_close_notify();
                let _ = tls.flush();
            });
            (address, server)
        }

        #[test]
        fn authenticates_with_the_pin() {
            let (address, server) = secured_display(1);
            let transport = TcpTransport::connect_tls(&address, "42", SHORT).unwrap();
            assert!(transport.is_tls());
            let mut display = Display::new(transport);
            assert_eq!(display.power().unwrap(), PowerState::On);
            server.join().unwrap();
        }

        #[test]
        fn a_wrong_pin_is_refused() {
            let (address, server) = secured_display(0);
            let error = TcpTransport::connect_tls(&address, "1234", SHORT).unwrap_err();
            assert!(matches!(error, Error::AuthFailed(2)), "{error:?}");
            server.join().unwrap();
        }

        #[test]
        fn pins_are_digits() {
            assert_eq!(pin_bytes("7").unwrap(), "0007");
            assert!(pin_bytes("").is_err());
            assert!(pin_bytes("12345").is_err());
            assert!(pin_bytes("12a4").is_err());
        }

        #[test]
        fn a_plain_display_is_not_tls() {
            let (listener, address) = listener();
            let server = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.write_all(b"not a TLS banner").unwrap();
            });
            let error = TcpTransport::connect_tls(&address, "0000", SHORT).unwrap_err();
            assert!(matches!(error, Error::UnexpectedReply(_)), "{error:?}");
            server.join().unwrap();
        }
    }
}
