//! From the plugin's answers to memento-core's: an `HttpsError` to an `ApiError`, and a
//! `Response` to an `HttpResponse` with the adapter's strict parse of the two kept headers.

use std::time::Duration;

use framebind_plugin_https::{HttpsError, Response};
use memento_core::api::{ApiError, HttpResponse, NetworkError};

/// The kept response header that says how long to wait after a 429 or a 503.
pub(crate) const RETRY_AFTER: &str = "Retry-After";

/// The kept response header the backend sets when it replays a stored answer for the same
/// `Idempotency-Key`.
pub(crate) const IDEMPOTENT_REPLAYED: &str = "Idempotent-Replayed";

/// The longest `Retry-After` taken, one day: a longer wait is no answer the backend gives.
const MAX_RETRY_AFTER_SECS: u64 = 86_400;

/// The most digits of a `Retry-After` read as seconds.
const MAX_RETRY_AFTER_DIGITS: usize = 10;

/// What memento-core gets when the plugin answers `error`.
pub(crate) fn to_api_error(error: HttpsError) -> ApiError {
    let kind = match error {
        HttpsError::Refused(_) => return ApiError::InvalidInput("request"),
        // A busy queue means the call never reached the plugin and nothing was sent, so its
        // retry is an ordinary one, as after a failed connect.
        HttpsError::Connect | HttpsError::Busy => NetworkError::Connect,
        HttpsError::Timeout => NetworkError::Timeout,
        // A platform stack set up to store cookies or responses is refused like an untrusted
        // connection: the call cannot be made safely on this device.
        HttpsError::Tls | HttpsError::PlatformStores => NetworkError::Tls,
        HttpsError::TooLarge => NetworkError::TooLarge,
        // The host going away ends the session's calls as a cancel does.
        HttpsError::Cancelled | HttpsError::Closed => NetworkError::Cancelled,
        HttpsError::Io | HttpsError::Malformed | HttpsError::Mismatch | HttpsError::Unavailable => {
            NetworkError::Io
        }
        // `HttpsError` is `#[non_exhaustive]`: an error added later is a failure this crate
        // does not know.
        _ => NetworkError::Io,
    };
    ApiError::Network(kind)
}

/// `response` as memento-core's, its kept headers parsed before the body moves out.
pub(crate) fn to_http_response(response: Response) -> Result<HttpResponse, ApiError> {
    let status = response.status();
    let retry_after = parse_retry_after(response.header(RETRY_AFTER))?;
    let idempotent_replayed = response.header(IDEMPOTENT_REPLAYED) == Some("true");
    Ok(HttpResponse {
        status,
        retry_after,
        idempotent_replayed,
        body: response.into_body(),
    })
}

/// `Retry-After` as seconds: 1 to 10 ASCII digits, nothing around them. Over one day is
/// refused as `Network(Io)`, since no backend answer says so and a client must not stall on
/// it. Any other form, the HTTP-date one included, which the backend does not send, is none.
fn parse_retry_after(value: Option<&str>) -> Result<Option<Duration>, ApiError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let digits = (1..=MAX_RETRY_AFTER_DIGITS).contains(&value.len())
        && value.bytes().all(|b| b.is_ascii_digit());
    if !digits {
        return Ok(None);
    }
    // Ten digits fit a u64, so the parse cannot fail.
    let secs: u64 = value
        .parse()
        .map_err(|_| ApiError::Network(NetworkError::Io))?;
    if secs > MAX_RETRY_AFTER_SECS {
        return Err(ApiError::Network(NetworkError::Io));
    }
    Ok(Some(Duration::from_secs(secs)))
}
