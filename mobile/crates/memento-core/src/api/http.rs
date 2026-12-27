//! `UreqTransport` (feature `http-ureq`): ureq on rustls with the `ring` provider, certificates
//! checked against the OS trust store, no redirects, no proxy from the environment. For
//! desktop, the CLI and tests; on Android, the app supplies a platform `Transport`.

use std::io::{self, Read};
use std::sync::Arc;
use std::time::Duration;

use ureq::Agent;
use ureq::http::{self, HeaderName, HeaderValue};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use zeroize::Zeroizing;

use super::{
    ApiConfig, ApiError, DeviceType, HttpRequest, HttpResponse, Method, NetworkError, Transport,
};

/// DNS, TCP and the TLS handshake.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The whole request, from DNS to the last byte of the response body.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// A bigger response body is [`NetworkError::TooLarge`].
const MAX_BODY_BYTES: usize = 32 * 1024 * 1024;
/// `Memento/<platform>/<crate version>`: `android` for [`DeviceType::Mobile`], `desktop` for
/// [`DeviceType::Desktop`]. Stored by the backend in the device's metadata only (protocol doc
/// §0.1).
fn user_agent(device_type: DeviceType) -> String {
    format!(
        "Memento/{}/{}",
        device_type.platform_tag(),
        env!("CARGO_PKG_VERSION")
    )
}

/// Sends requests to one backend. Make one and share it (`Send + Sync`): it keeps a connection
/// pool.
///
/// Request and response bodies are read and written from zeroizing buffers, but ureq's and
/// rustls's own I/O buffers and the `http` crate's header values hold copies that are freed
/// without being wiped (see the crate's known residue).
pub struct UreqTransport {
    agent: Agent,
    base_url: String,
}

impl UreqTransport {
    /// Builds the agent for `config.base_url()`, with the `User-Agent` of
    /// `config.device().device_type()`.
    pub fn new(config: &ApiConfig) -> Result<Self, ApiError> {
        let base_url = config.base_url().to_owned();
        let https = base_url
            .get(..6)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https:"));
        let tls = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .root_certs(RootCerts::PlatformVerifier)
            // Explicit, so a process-wide rustls default installed by other code is not used.
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .https_only(https)
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(REQUEST_TIMEOUT))
            .user_agent(user_agent(config.device().device_type()))
            .build()
            .new_agent();
        Ok(Self { agent, base_url })
    }
}

impl Transport for UreqTransport {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        if !is_valid_path(&req.path_and_query) {
            return Err(ApiError::InvalidInput("path"));
        }
        let url = format!("{}{}", self.base_url, req.path_and_query);
        let mut builder = http::Request::builder()
            .method(to_http_method(req.method))
            .uri(url);
        for (name, value) in &req.headers {
            let name = HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| ApiError::InvalidInput("header"))?;
            let mut value = HeaderValue::from_bytes(value.as_bytes())
                .map_err(|_| ApiError::InvalidInput("header"))?;
            value.set_sensitive(true);
            builder = builder.header(name, value);
        }
        let result = match &req.body {
            Some(body) => builder
                .body(body.as_slice())
                .map_err(|_| ApiError::InvalidInput("request"))
                .and_then(|request| self.agent.run(request).map_err(map_ureq_error)),
            None => builder
                .body(())
                .map_err(|_| ApiError::InvalidInput("request"))
                .and_then(|request| self.agent.run(request).map_err(map_ureq_error)),
        };
        let response = result?;

        let status = response.status().as_u16();
        let headers = response.headers();
        let retry_after = headers
            .get(http::header::RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .and_then(parse_retry_after);
        let idempotent_replayed = headers
            .get("idempotent-replayed")
            .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"true"));
        let length_hint = response.body().content_length();
        let mut reader = response.into_body().into_reader();
        let body = read_capped(&mut reader, MAX_BODY_BYTES, length_hint).map_err(map_io_error)?;
        Ok(HttpResponse {
            status,
            retry_after,
            idempotent_replayed,
            body,
        })
    }
}

fn to_http_method(method: Method) -> http::Method {
    match method {
        Method::Get => http::Method::GET,
        Method::Post => http::Method::POST,
        Method::Put => http::Method::PUT,
        Method::Patch => http::Method::PATCH,
        Method::Delete => http::Method::DELETE,
    }
}

/// Starts with a single `/` (so the URL keeps the configured host) and holds no whitespace,
/// control characters, fragment or backslash.
fn is_valid_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace() || matches!(b, b'#' | b'\\'))
}

/// `Retry-After` as delay-seconds. The HTTP-date form is not used by the backend and reads as
/// absent.
fn parse_retry_after(value: &str) -> Option<Duration> {
    let value = value.trim();
    if value.is_empty() || value.len() > 10 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok().map(Duration::from_secs)
}

/// Reads the whole body into a zeroizing buffer of at most `cap` bytes. The buffer never
/// reallocates in place: when it must grow, the bytes move to a bigger zeroizing buffer and
/// the old one is wiped, so no unwiped copy of the body is left on the heap.
fn read_capped(
    reader: &mut impl Read,
    cap: usize,
    length_hint: Option<u64>,
) -> Result<Zeroizing<Vec<u8>>, BodyError> {
    // A length the server claims is only a hint: start no bigger than 1 MiB and grow.
    let initial = length_hint
        .map_or(8 * 1024, |hint| usize::try_from(hint).unwrap_or(usize::MAX))
        .min(cap)
        .min(1024 * 1024);
    let mut body = Zeroizing::new(Vec::with_capacity(initial));
    let mut chunk = Zeroizing::new([0u8; 16 * 1024]);
    loop {
        let n = match reader.read(chunk.as_mut_slice()) {
            Ok(0) => return Ok(body),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(BodyError::Io(e)),
        };
        if body.len() + n > cap {
            return Err(BodyError::TooLarge);
        }
        if body.len() + n > body.capacity() {
            let wanted = (body.capacity() * 2).max(body.len() + n).min(cap);
            let mut bigger = Zeroizing::new(Vec::with_capacity(wanted));
            bigger.extend_from_slice(&body);
            body = bigger;
        }
        body.extend_from_slice(&chunk[..n]);
    }
}

#[derive(Debug)]
enum BodyError {
    TooLarge,
    Io(io::Error),
}

fn map_io_error(error: BodyError) -> ApiError {
    match error {
        BodyError::TooLarge => ApiError::Network(NetworkError::TooLarge),
        BodyError::Io(e) => ApiError::Network(network_error_of_io(&e)),
    }
}

fn network_error_of_io(error: &io::Error) -> NetworkError {
    let inner = error.get_ref();
    // rustls reports a failed handshake or a bad record as an io::Error around its own error.
    if inner.is_some_and(|e| e.is::<rustls::Error>()) {
        return NetworkError::Tls;
    }
    // ureq reports its own errors while reading the body as io::Error wrapping a ureq::Error.
    if let Some(inner) = inner.and_then(|e| e.downcast_ref::<ureq::Error>()) {
        if let ApiError::Network(kind) = map_ureq_error_ref(inner) {
            return kind;
        }
        return NetworkError::Io;
    }
    match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => NetworkError::Timeout,
        io::ErrorKind::ConnectionRefused
        | io::ErrorKind::HostUnreachable
        | io::ErrorKind::NetworkUnreachable
        | io::ErrorKind::AddrNotAvailable => NetworkError::Connect,
        _ => NetworkError::Io,
    }
}

fn map_ureq_error(error: ureq::Error) -> ApiError {
    map_ureq_error_ref(&error)
}

fn map_ureq_error_ref(error: &ureq::Error) -> ApiError {
    use ureq::Error as E;
    match error {
        E::Timeout(_) => ApiError::Network(NetworkError::Timeout),
        E::HostNotFound | E::ConnectionFailed => ApiError::Network(NetworkError::Connect),
        E::Tls(_) | E::Rustls(_) | E::TlsRequired => ApiError::Network(NetworkError::Tls),
        E::BodyExceedsLimit(_) | E::LargeResponseHeader(_, _) => {
            ApiError::Network(NetworkError::TooLarge)
        }
        E::RequireHttpsOnly(_) => ApiError::InsecureUrl,
        E::Http(_) | E::BadUri(_) => ApiError::InvalidInput("request"),
        E::Io(e) => ApiError::Network(network_error_of_io(e)),
        _ => ApiError::Network(NetworkError::Io),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn retry_after_is_seconds_only() {
        assert_eq!(parse_retry_after("42"), Some(Duration::from_secs(42)));
        assert_eq!(parse_retry_after(" 7 "), Some(Duration::from_secs(7)));
        assert_eq!(parse_retry_after("Wed, 21 Oct 2015 07:28:00 GMT"), None);
        assert_eq!(parse_retry_after("-1"), None);
        assert_eq!(parse_retry_after(""), None);
        assert_eq!(parse_retry_after("99999999999"), None);
    }

    #[test]
    fn body_over_cap_is_too_large() {
        let data = vec![7u8; 100];
        assert_eq!(
            read_capped(&mut Cursor::new(&data), 100, None)
                .unwrap()
                .len(),
            100
        );
        assert!(matches!(
            read_capped(&mut Cursor::new(&data), 99, None),
            Err(BodyError::TooLarge)
        ));
        assert_eq!(
            map_io_error(BodyError::TooLarge),
            ApiError::Network(NetworkError::TooLarge)
        );
        // A lying length hint changes nothing.
        assert!(matches!(
            read_capped(&mut Cursor::new(&data), 99, Some(10)),
            Err(BodyError::TooLarge)
        ));
        let big = vec![1u8; 100_000];
        assert_eq!(
            *read_capped(&mut Cursor::new(&big), 1 << 20, Some(5)).unwrap(),
            big
        );
    }

    #[test]
    fn path_must_stay_on_the_configured_host() {
        assert!(is_valid_path("/health"));
        assert!(is_valid_path(
            "/api/notes?ids=a,b&since=2026-01-01T00:00:00.000Z"
        ));
        for bad in [
            "",
            "health",
            "//evil.example/x",
            "@evil.example/",
            "/a b",
            "/a#b",
            "/a\\b",
            "/a\n",
        ] {
            assert!(!is_valid_path(bad), "{bad:?}");
        }
    }

    fn device() -> super::super::DeviceInfo {
        super::super::DeviceInfo::new("android-test", "Test", DeviceType::Mobile, None).unwrap()
    }

    #[test]
    fn user_agent_names_the_platform() {
        let version = env!("CARGO_PKG_VERSION");
        assert_eq!(
            user_agent(DeviceType::Mobile),
            format!("Memento/android/{version}")
        );
        assert_eq!(
            user_agent(DeviceType::Desktop),
            format!("Memento/desktop/{version}")
        );
    }

    /// A transport to `https://127.0.0.1:<port>`; HTTPS to loopback needs no feature.
    fn loopback_https(port: u16) -> UreqTransport {
        let config = ApiConfig::new(&format!("https://127.0.0.1:{port}"), device()).unwrap();
        UreqTransport::new(&config).unwrap()
    }

    #[test]
    fn refused_connection_is_connect() {
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let err = loopback_https(port)
            .send(HttpRequest::new(Method::Get, "/health"))
            .unwrap_err();
        assert_eq!(err, ApiError::Network(NetworkError::Connect));
    }

    #[test]
    fn plain_http_answer_to_tls_is_tls_error() {
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut hello = [0u8; 512];
            let _ = stream.read(&mut hello);
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
        });
        let err = loopback_https(port)
            .send(HttpRequest::new(Method::Get, "/health"))
            .unwrap_err();
        server.join().unwrap();
        assert_eq!(err, ApiError::Network(NetworkError::Tls));
    }

    #[test]
    fn bad_path_or_header_is_refused_before_any_io() {
        // Port 9 on a TEST-NET-1 address: never reached, because the request is refused first.
        let config = ApiConfig::new("https://192.0.2.1:9", device()).unwrap();
        let transport = UreqTransport::new(&config).unwrap();
        assert_eq!(
            transport
                .send(HttpRequest::new(Method::Get, "@evil.example/"))
                .unwrap_err(),
            ApiError::InvalidInput("path")
        );
        let req = HttpRequest::new(Method::Get, "/health")
            .with_header("X-Bad", Zeroizing::new("a\r\nInjected: 1".to_owned()));
        assert_eq!(
            transport.send(req).unwrap_err(),
            ApiError::InvalidInput("header")
        );
    }
}
