//! The blocking HTTP seam under the API client. The Android app implements [`Transport`] over
//! the platform HTTPS stack; `UreqTransport` (feature `http-ureq`) is the one for desktop, the
//! CLI and tests, which also put their own `Transport` around it or in its place.

use std::fmt;
use std::time::Duration;

use zeroize::Zeroizing;

use super::ApiError;

/// The HTTP methods the backend's routes use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    /// The method's name on the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// One request to the backend, relative to the configured base URL.
///
/// Header values and the body are zeroizing: they carry the access token, refresh token and
/// auth hash. `Debug` prints the method, the path and the header names only.
pub struct HttpRequest {
    pub method: Method,
    /// Starts with `/`, for example `/api/notes?ids=a,b`. Anything else is refused before any
    /// I/O, so a path can never name another host.
    pub path_and_query: String,
    pub headers: Vec<(String, Zeroizing<String>)>,
    pub body: Option<Zeroizing<Vec<u8>>>,
}

impl HttpRequest {
    /// A request with no headers and no body.
    pub fn new(method: Method, path_and_query: impl Into<String>) -> Self {
        Self {
            method,
            path_and_query: path_and_query.into(),
            headers: Vec::new(),
            body: None,
        }
    }

    /// Adds a header.
    pub fn with_header(mut self, name: impl Into<String>, value: Zeroizing<String>) -> Self {
        self.headers.push((name.into(), value));
        self
    }

    /// Sets a JSON body and its `Content-Type`.
    pub fn with_json_body(mut self, body: Zeroizing<Vec<u8>>) -> Self {
        self.headers.push((
            "Content-Type".to_owned(),
            Zeroizing::new("application/json".to_owned()),
        ));
        self.body = Some(body);
        self
    }
}

/// Never prints a header value or the body.
impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let header_names: Vec<&str> = self.headers.iter().map(|(name, _)| name.as_str()).collect();
        f.debug_struct("HttpRequest")
            .field("method", &self.method)
            .field("path_and_query", &self.path_and_query)
            .field("headers", &header_names)
            .field("body", &self.body.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

/// A response with any status. Only `2xx` is success; [`ApiError::from_response`] turns the
/// rest into an error.
pub struct HttpResponse {
    pub status: u16,
    /// `Retry-After` in seconds, when the server sent it in that form.
    pub retry_after: Option<Duration>,
    /// `Idempotent-Replayed: true`: the backend replayed a stored answer for the same
    /// `Idempotency-Key`.
    pub idempotent_replayed: bool,
    pub body: Zeroizing<Vec<u8>>,
}

impl HttpResponse {
    /// `200..=299`.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The response if it is a 2xx, else its error ([`ApiError::from_response`]). The one
    /// place a non-2xx answer becomes an error.
    pub(crate) fn into_result(self) -> Result<HttpResponse, ApiError> {
        if self.is_success() {
            Ok(self)
        } else {
            Err(ApiError::from_response(&self))
        }
    }
}

/// Never prints the body.
impl fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpResponse")
            .field("status", &self.status)
            .field("retry_after", &self.retry_after)
            .field("idempotent_replayed", &self.idempotent_replayed)
            .field("body", &"<redacted>")
            .finish()
    }
}

/// Sends one request and returns the response, whatever its status. Errors are for requests
/// that got no complete answer (network, TLS, timeouts, a body over the cap) or that were
/// refused before any I/O.
///
/// # Security contract
///
/// The client relies on every implementation, `UreqTransport` and the Android app's Kotlin
/// one alike, to keep all of these:
///
/// - **HTTPS only, to the configured base.** Send to [`ApiConfig::base_url`] followed by
///   [`HttpRequest::path_and_query`], nowhere else. Refuse a path that does not start with a
///   single `/` or holds whitespace, control characters, `#` or `\` (as
///   [`ApiError::InvalidInput`], before any I/O). Never fall back to plain HTTP; `http://` is
///   only ever the loopback base of the `loopback-http` test builds.
/// - **No redirects.** A 3xx is returned as a response like any other status (the client
///   maps it to an error); it is never followed, to the same host or another.
/// - **Timeouts:** 10 s to connect (DNS, TCP and the TLS handshake) and 30 s for the whole
///   request, to the last byte of the body, as [`NetworkError::Timeout`].
/// - **Body cap:** a response body over 32 MiB is [`NetworkError::TooLarge`]
///   (`ApiError::Network(TooLarge)`), not truncated. Stop reading at the cap; never trust
///   `Content-Length` alone.
/// - **No logging.** Never log, print or report header values (they carry the access
///   token) or request and response bodies (they carry tokens, the auth hash and
///   ciphertext), including in crash reports and network inspectors. The method, the path
///   and the status may be logged.
/// - Certificates are checked against the platform's trust store; a failed check is
///   [`NetworkError::Tls`](super::NetworkError::Tls), never a prompt or a bypass.
///
/// [`ApiConfig::base_url`]: super::ApiConfig::base_url
/// [`NetworkError::Timeout`]: super::NetworkError::Timeout
/// [`NetworkError::TooLarge`]: super::NetworkError::TooLarge
pub trait Transport: Send + Sync {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, ApiError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_of_request_redacts_authorization_and_body() {
        let req = HttpRequest::new(Method::Post, "/api/auth/refresh")
            .with_header(
                "Authorization",
                Zeroizing::new("Bearer secret-access-token".to_owned()),
            )
            .with_json_body(Zeroizing::new(
                br#"{"refreshToken":"secret-refresh-token"}"#.to_vec(),
            ));
        let debug = format!("{req:?}");
        assert!(!debug.contains("secret"), "{debug}");
        assert!(!debug.contains("Bearer"), "{debug}");
        assert!(debug.contains("Authorization"), "{debug}");
        assert!(debug.contains("/api/auth/refresh"), "{debug}");
        assert!(debug.contains("Post"), "{debug}");

        let resp = HttpResponse {
            status: 200,
            retry_after: None,
            idempotent_replayed: false,
            body: Zeroizing::new(br#"{"accessToken":"secret-token"}"#.to_vec()),
        };
        let debug = format!("{resp:?}");
        assert!(!debug.contains("secret"), "{debug}");
        assert!(debug.contains("200"), "{debug}");
    }
}
