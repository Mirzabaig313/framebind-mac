//! The session's tokens, where the refresh token is kept between app runs ([`TokenSink`]),
//! and the client's time ([`Clock`]).
//!
//! Both tokens are wiped on drop, and their `Debug` prints `<redacted>`. The client reads its
//! clock through `NeverBack`, which returns the latest reading so far, so a clock that goes
//! back cannot extend a token or the second-factor window. `SystemClock` (`Instant` since one
//! origin per process) is the clock of [`ApiClient::new`](super::ApiClient::new) and
//! [`ApiClient::resume`](super::ApiClient::resume).

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use zeroize::Zeroizing;

/// The short-lived bearer token (15 minutes on the backend). Held only in memory, wiped on
/// drop; no `Display` or `Clone`, and `Debug` prints `<redacted>`.
pub struct AccessToken(Zeroizing<String>);

impl AccessToken {
    pub(crate) fn new(token: Zeroizing<String>) -> Self {
        Self(token)
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// The long-lived token that gets new access tokens (30 days on the backend). It rotates on
/// every use, so a stored copy goes stale after each refresh: the client hands every new one
/// to the [`TokenSink`]. Wiped on drop; no `Display` or `Clone`, and `Debug` prints
/// `<redacted>`.
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::api::RefreshToken>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_display<T: std::fmt::Display>() {}
/// needs_display::<memento_core::api::RefreshToken>();
/// ```
pub struct RefreshToken(Zeroizing<String>);

impl RefreshToken {
    pub(crate) fn new(token: Zeroizing<String>) -> Self {
        Self(token)
    }

    /// A token read back from the app's secure storage, to [`resume`](super::ApiClient::resume)
    /// a session.
    pub fn from_stored(s: String) -> Self {
        Self(Zeroizing::new(s))
    }

    /// The token, for the app to write to its secure storage. Never log it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for RefreshToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Where the app keeps the refresh token between runs (on Android, encrypted with a Keystore
/// key).
///
/// The client calls `store_refresh_token` with every new refresh token *before* it uses the
/// tokens that came with it, so a crash never leaves only a consumed token in storage. It
/// calls `clear` when the session ends (sign-out, revocation, a rejected refresh token).
///
/// Both methods run while the client holds its internal session lock, so every other
/// sign-in, refresh and sign-out waits for them. They must return promptly and must not call
/// back into the [`ApiClient`](super::ApiClient) (directly or by waiting on a thread that
/// does): that can deadlock.
pub trait TokenSink: Send + Sync {
    /// Saves `token` in place of the previous one. An `Err`:
    ///
    /// - on a refresh, makes that call return
    ///   [`ApiError::TokenStore`](super::ApiError::TokenStore); the new tokens are still used
    ///   for this run;
    /// - on a sign-in, rolls the sign-in back: the client drops the new session, asks the
    ///   server to revoke it, and returns `TokenStore` (signed out).
    // The plan fixes this signature: a sink has no detail the client could act on.
    #[allow(clippy::result_unit_err)]
    fn store_refresh_token(&self, token: &RefreshToken) -> Result<(), ()>;

    /// Deletes the stored token.
    fn clear(&self);
}

/// The signed-in state: the latest token pair.
pub(crate) struct Session {
    /// `None` after [`resume`](super::ApiClient::resume), until the first refresh.
    pub(crate) access: Option<Access>,
    pub(crate) refresh: RefreshToken,
    /// Changes whenever the tokens change (sign-in or refresh), so a caller that waited for
    /// the refresh lock can tell another caller already refreshed.
    pub(crate) generation: u64,
    /// Changes only on sign-in or resume: which session a revocation belongs to.
    pub(crate) login_id: u64,
}

pub(crate) struct Access {
    pub(crate) token: AccessToken,
    /// When the backend said the token expires, on the client's clock; `None` when it did not
    /// say (then only a 401 triggers a refresh).
    pub(crate) expires_at: Option<Duration>,
}

impl Access {
    /// How long the token has left at `now` (zero once expired); `None` with no expiry.
    pub(crate) fn time_left(&self, now: Duration) -> Option<Duration> {
        self.expires_at.map(|at| at.saturating_sub(now))
    }
}

/// The client's time source, for the access token's expiry, the 5-minute second-factor
/// window and the 20 s window of the refresh retry. Pass one to
/// [`ApiClient::with_clock`](super::ApiClient::with_clock) or
/// [`ApiClient::resume_with_clock`](super::ApiClient::resume_with_clock);
/// [`ApiClient::new`](super::ApiClient::new) and [`resume`](super::ApiClient::resume) use the
/// process's monotonic clock.
///
/// [`now`](Self::now) is the time since an arbitrary origin, the same for every call, and
/// never goes back. On Android, pass a clock that counts deep sleep (`CLOCK_BOOTTIME`): the
/// standard library's monotonic clock follows `CLOCK_MONOTONIC` there, which stops while the
/// phone sleeps, so a token or a window would outlive the time slept.
///
/// A clock that does go back extends nothing the client has seen: each client keeps the
/// latest reading it has read, and takes an earlier one as that reading, as if the clock had
/// stopped. The limit: a jump forward and back between two of a client's reads is not
/// caught, and one client never sees another's readings.
///
/// The client calls `now` while it holds its state lock, so `now` must not block or call the
/// client.
///
/// ```
/// use std::sync::Arc;
/// use std::time::Duration;
///
/// use memento_core::api::{
///     ApiClient, ApiConfig, ApiError, Clock, DeviceInfo, DeviceType, HttpRequest, HttpResponse,
///     NetworkError, RefreshToken, TokenSink, Transport,
/// };
///
/// /// The app's clock. On Android it reads `CLOCK_BOOTTIME`, which counts deep sleep.
/// struct AppClock;
///
/// impl Clock for AppClock {
///     fn now(&self) -> Duration {
///         Duration::from_secs(42) // the platform's reading goes here
///     }
/// }
///
/// struct Offline;
///
/// impl Transport for Offline {
///     fn send(&self, _: HttpRequest) -> Result<HttpResponse, ApiError> {
///         Err(ApiError::Network(NetworkError::Connect))
///     }
/// }
///
/// struct NoStore;
///
/// impl TokenSink for NoStore {
///     fn store_refresh_token(&self, _: &RefreshToken) -> Result<(), ()> {
///         Ok(())
///     }
///
///     fn clear(&self) {}
/// }
///
/// let device = DeviceInfo::new("android-doc", "Phone", DeviceType::Mobile, None)?;
/// let config = ApiConfig::new("https://api.example.test", device)?;
/// let clock = Arc::new(AppClock);
///
/// // A new sign-in, and a session resumed from the app's secure storage, on the same clock.
/// let client = ApiClient::with_clock(
///     config.clone(),
///     Box::new(Offline),
///     Box::new(NoStore),
///     clock.clone(),
/// );
/// assert!(!client.is_signed_in());
/// let stored = RefreshToken::from_stored("refresh-token-from-storage".to_owned());
/// let resumed =
///     ApiClient::resume_with_clock(config, Box::new(Offline), Box::new(NoStore), stored, clock);
/// assert!(resumed.is_signed_in());
/// # Ok::<(), ApiError>(())
/// ```
pub trait Clock: Send + Sync {
    /// The time since this clock's origin; never less than an earlier reading.
    fn now(&self) -> Duration;
}

/// The default clock: `Instant` since one origin for the whole process, so every client in
/// it reads the same time.
pub(crate) struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        static ORIGIN: OnceLock<Instant> = OnceLock::new();
        ORIGIN.get_or_init(Instant::now).elapsed()
    }
}

/// The client's reading of its [`Clock`]: the latest reading so far, so a clock that goes
/// back reads as stopped and cannot extend a token or the second-factor window.
pub(crate) struct NeverBack {
    clock: Arc<dyn Clock>,
    /// The latest reading, in nanoseconds (`u64` lasts 584 years; longer saturates).
    latest: AtomicU64,
}

impl NeverBack {
    pub(crate) fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            latest: AtomicU64::new(0),
        }
    }

    pub(crate) fn now(&self) -> Duration {
        let reading = u64::try_from(self.clock.now().as_nanos()).unwrap_or(u64::MAX);
        // One atomic: every thread agrees on its order of updates, so `Relaxed` is enough.
        let before = self.latest.fetch_max(reading, Ordering::Relaxed);
        Duration::from_nanos(before.max(reading))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_never_print() {
        let access = AccessToken::new(Zeroizing::new("secret-access".to_owned()));
        let refresh = RefreshToken::from_stored("secret-refresh".to_owned());
        assert_eq!(format!("{access:?}"), "<redacted>");
        assert_eq!(format!("{refresh:?}"), "<redacted>");
        assert_eq!(refresh.expose(), "secret-refresh");
        assert_eq!(access.expose(), "secret-access");
    }
}
