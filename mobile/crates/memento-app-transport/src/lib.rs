#![forbid(unsafe_code)]
//! memento-core's [`Transport`] over the framework's HTTPS plugin, `framebind-plugin-https`:
//! the Android app's HTTP stack.
//!
//! [`PluginTransport`] joins [`ApiConfig::base_url`] and a request's path into the plugin's
//! full URL, adds the app's `User-Agent`, asks the plugin to keep `Retry-After` and
//! `Idempotent-Replayed`, and sends the request with the session's [`CancelToken`] and
//! deadline, which [`TransportControl`] switches. It reads those two headers strictly and maps
//! each [`HttpsError`](framebind_plugin_https::HttpsError) to memento-core's [`ApiError`].
//!
//! It carries bearer tokens, refresh tokens and auth hashes: it keeps nothing of a request
//! longer than the call, wipes what it builds from one, and logs nothing.

mod control;
mod map;

use std::fmt;
use std::time::Duration;

use framebind_core::plugin::CancelToken;
use framebind_plugin_https::{CHANNEL, Https, Method as HttpsMethod, Request};
use memento_core::api::{ApiConfig, ApiError, HttpRequest, HttpResponse, Method, Transport};
use zeroize::Zeroizing;

pub use control::{REQUEST_DEADLINE, TransportControl};

use control::Shared;
use map::{IDEMPOTENT_REPLAYED, RETRY_AFTER};

/// The `User-Agent` of every request, `Memento/android/<version>`. The version is the
/// workspace's, which every app crate shares, so it is the app's version. The backend keeps it
/// in the device's metadata only.
pub const USER_AGENT: &str = concat!("Memento/android/", env!("CARGO_PKG_VERSION"));

/// The scheme of every base URL the plugin accepts, in the lower case it requires.
const HTTPS: &str = "https://";

/// memento-core's [`Transport`] over [`Https`]. `Send + Sync`; never called on the UI thread,
/// where the plugin's blocking call asserts.
///
/// Each call takes the token and the deadline its [`TransportControl`] holds at that moment.
/// `Debug` shows the plugin's channel name only.
pub struct PluginTransport {
    https: Https,
    base_url: String,
    shared: Shared,
}

impl PluginTransport {
    /// A transport for `config.base_url()`, sending through `https` with `token` and
    /// [`REQUEST_DEADLINE`] until the returned control switches them.
    ///
    /// A base URL's scheme is put in lower case, which the plugin requires and memento-core
    /// does not; a base URL that is not `https`, such as the loopback `http` of memento-core's
    /// test builds, makes every call fail `ApiError::InvalidInput("request")` with nothing
    /// sent.
    pub fn new(
        https: Https,
        config: &ApiConfig,
        token: CancelToken,
    ) -> (PluginTransport, TransportControl) {
        let base_url = config.base_url();
        let base_url = match base_url.get(..HTTPS.len()) {
            Some(scheme) if scheme.eq_ignore_ascii_case(HTTPS) => {
                format!("{HTTPS}{}", &base_url[HTTPS.len()..])
            }
            _ => base_url.to_owned(),
        };
        let shared = Shared::new(token);
        let control = TransportControl::new(shared.clone());
        let transport = PluginTransport {
            https,
            base_url,
            shared,
        };
        (transport, control)
    }

    /// The plugin's request for `req`: the joined URL, the method, memento-core's headers and
    /// the `User-Agent`, the two kept names, the body and the deadline. Header values and the
    /// body move over, so no copy of them is left here.
    fn to_request(&self, req: HttpRequest, deadline: Duration) -> Result<Request, ApiError> {
        let HttpRequest {
            method,
            path_and_query,
            headers,
            body,
        } = req;
        let path = Zeroizing::new(path_and_query);
        if !is_valid_path(&path) {
            return Err(ApiError::InvalidInput("path"));
        }
        let mut url = Zeroizing::new(String::with_capacity(self.base_url.len() + path.len()));
        url.push_str(&self.base_url);
        url.push_str(&path);
        let mut request = Request::new(to_https_method(method), url)
            .header("User-Agent", Zeroizing::new(USER_AGENT.to_owned()))
            .keep_header(RETRY_AFTER)
            .keep_header(IDEMPOTENT_REPLAYED)
            .deadline(deadline);
        for (name, value) in headers {
            request = request.header(&name, value);
        }
        if let Some(body) = body {
            request = request.body(body);
        }
        Ok(request)
    }
}

impl Transport for PluginTransport {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        let (token, deadline) = self.shared.current();
        let request = self.to_request(req, deadline)?;
        let response = self
            .https
            .send(request, &token)
            .map_err(map::to_api_error)?;
        map::to_http_response(response)
    }
}

/// The plugin's channel name only: never the base URL, a token or a request.
impl fmt::Debug for PluginTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PluginTransport")
            .field("channel", &CHANNEL.name())
            .finish()
    }
}

fn to_https_method(method: Method) -> HttpsMethod {
    match method {
        Method::Get => HttpsMethod::Get,
        Method::Post => HttpsMethod::Post,
        Method::Put => HttpsMethod::Put,
        Method::Patch => HttpsMethod::Patch,
        Method::Delete => HttpsMethod::Delete,
    }
}

/// Starts with a single `/` and holds only printable ASCII other than space, `#` and `\`:
/// memento-core's transport contract, checked before the join. The plugin checks the joined
/// URL's path too, but behind a base URL's prefix a `//` no longer starts it.
fn is_valid_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && path
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'#' | b'\\'))
}

#[cfg(test)]
mod tests;
