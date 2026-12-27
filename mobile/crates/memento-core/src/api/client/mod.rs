//! The API client: one session, its tokens, and every authorized request.
//!
//! It refreshes before a request when the access token is missing or expires within 60 s, and
//! once after a 401 for an expired or invalid token; one refresh serves every waiting caller.
//! The refresh and its one retry of a lost answer are in the child module `refresh`. Time is
//! read only from the client's clock, and a [`PendingLogin`](super::PendingLogin) is finished
//! only on the client that issued it (each client has its own id).

use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use zeroize::Zeroizing;

use super::session::{
    Access, AccessToken, Clock, NeverBack, RefreshToken, Session, SystemClock, TokenSink,
};
use super::{
    ApiConfig, ApiError, AuthFailure, HttpRequest, HttpResponse, Method, NetworkError, Transport,
};

mod refresh;

/// Refresh before a request when the access token expires within this long.
const REFRESH_AHEAD: Duration = Duration::from_secs(60);
/// The longest `expiresIn` taken as given (the backend sends 900 s).
const MAX_EXPIRES_IN: Duration = Duration::from_secs(24 * 60 * 60);
/// The next [`ApiClient::id`]; `u64` never wraps within a process.
static NEXT_CLIENT_ID: AtomicU64 = AtomicU64::new(0);

/// The client for one backend and one device. Share one per account (`Send + Sync`): it holds
/// the session, and refreshes it once for all callers.
///
/// ```
/// fn needs_send_sync<T: Send + Sync>() {}
/// needs_send_sync::<memento_core::api::ApiClient>();
/// ```
pub struct ApiClient {
    pub(crate) config: ApiConfig,
    pub(crate) transport: Box<dyn Transport>,
    pub(crate) sink: Box<dyn TokenSink>,
    /// Every read of time in the client goes through this.
    pub(crate) clock: NeverBack,
    /// This client among the process's clients: a [`PendingLogin`](super::PendingLogin) is
    /// finished only on the client that issued it.
    pub(crate) id: u64,
    /// The session. Held only for short reads and writes, never across I/O.
    state: Mutex<State>,
    /// Held for a whole refresh, and for every change of session (sign-in, sign-out, ending
    /// it), so they happen one at a time and in order with the sink's writes.
    refresh_lock: Mutex<()>,
}

#[derive(Default)]
struct State {
    session: Option<Session>,
    /// The last generation or login id handed out.
    counter: u64,
    /// Refreshes finished so far, successful or not.
    refresh_attempts: u64,
    /// The last refresh's failure: the generation it tried to refresh, and the error (fixed
    /// reasons only, no token). A caller that waited on that very attempt gets the same error
    /// instead of sending another refresh.
    last_failure: Option<(u64, ApiError)>,
}

impl State {
    fn next(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }
}

/// A snapshot of the access token to send, and which tokens it came from.
struct Current {
    bearer: Zeroizing<String>,
    seen: Seen,
}

/// What a caller saw before it decided to refresh: which tokens, and how many refreshes had
/// finished.
#[derive(Clone, Copy)]
struct Seen {
    generation: u64,
    login_id: u64,
    attempts: u64,
}

/// A new token pair from sign-in or refresh.
pub(crate) struct TokenPair {
    pub(crate) access: AccessToken,
    pub(crate) refresh: RefreshToken,
    pub(crate) expires_in: Option<u64>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panicking `TokenSink` or `Transport` must not wedge the client. Neither is ever
    // called with the state lock held, and no update of the state can panic halfway, so a
    // poisoned lock still holds a consistent value.
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ApiClient {
    /// A client with no session; sign in with [`login`](Self::login).
    pub fn new(config: ApiConfig, transport: Box<dyn Transport>, sink: Box<dyn TokenSink>) -> Self {
        Self::with_clock(config, transport, sink, Arc::new(SystemClock))
    }

    /// A client that continues a session from a stored refresh token. Nothing is sent now:
    /// the first authorized request refreshes, and ends the session
    /// ([`ApiError::SessionEnded`]) if the token is no longer valid.
    pub fn resume(
        config: ApiConfig,
        transport: Box<dyn Transport>,
        sink: Box<dyn TokenSink>,
        refresh: RefreshToken,
    ) -> Self {
        let client = Self::new(config, transport, sink);
        client.install_resumed(refresh);
        client
    }

    /// A client with no session, like [`new`](Self::new), that reads time from `clock`: on
    /// Android, a clock that counts deep sleep (see [`Clock`]).
    pub fn with_clock(
        config: ApiConfig,
        transport: Box<dyn Transport>,
        sink: Box<dyn TokenSink>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            config,
            transport,
            sink,
            clock: NeverBack::new(clock),
            id: NEXT_CLIENT_ID.fetch_add(1, Ordering::Relaxed),
            state: Mutex::new(State::default()),
            refresh_lock: Mutex::new(()),
        }
    }

    /// A client that continues a session from a stored refresh token, like
    /// [`resume`](Self::resume), that reads time from `clock`: on Android, a clock that counts
    /// deep sleep (see [`Clock`]).
    pub fn resume_with_clock(
        config: ApiConfig,
        transport: Box<dyn Transport>,
        sink: Box<dyn TokenSink>,
        refresh: RefreshToken,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let client = Self::with_clock(config, transport, sink, clock);
        client.install_resumed(refresh);
        client
    }

    fn install_resumed(&self, refresh: RefreshToken) {
        let mut state = lock(&self.state);
        let generation = state.next();
        let login_id = state.next();
        state.session = Some(Session {
            access: None,
            refresh,
            generation,
            login_id,
        });
    }

    /// Whether the client holds a session. It may still turn out to be revoked on the next
    /// request.
    pub fn is_signed_in(&self) -> bool {
        lock(&self.state).session.is_some()
    }

    /// Signs out: revokes this device's tokens on the server (`POST /api/auth/logout`), then
    /// drops the session and calls [`TokenSink::clear`] whatever the request's outcome. An
    /// error means the server may not have revoked the tokens; the client is signed out
    /// either way.
    ///
    /// Only the session that was current when `logout` started is dropped: if a sign-in
    /// replaced it while the request was in flight, that newer session and its stored token
    /// are kept.
    pub fn logout(&self) -> Result<(), ApiError> {
        let login_id = lock(&self.state).session.as_ref().map(|s| s.login_id);
        let result = match login_id {
            Some(_) => self
                .send_authorized(HttpRequest::new(Method::Post, "/api/auth/logout"))
                .and_then(HttpResponse::into_result)
                .map(drop),
            None => Ok(()),
        };
        {
            let _refreshing = lock(&self.refresh_lock);
            let mut state = lock(&self.state);
            if state.session.as_ref().map(|s| s.login_id) == login_id {
                state.session = None;
                drop(state);
                self.sink.clear();
            }
        }
        match result {
            // Revoked or rejected already: the server holds no live session for it.
            Err(ApiError::SessionEnded) => Ok(()),
            other => other,
        }
    }

    /// Sends `req` with the session's access token and returns the response whatever its
    /// status, except a 401, which it handles:
    ///
    /// - refreshes first when the access token expires within 60 s (or after a resume); if
    ///   that refresh fails for a reason that may pass (network, 503, an unreadable answer)
    ///   and the token has not expired yet, sends with it anyway; a cancelled refresh
    ///   ([`NetworkError::Cancelled`]) is returned as it is, with no fallback;
    /// - a transport error, [`NetworkError::Cancelled`] included, is returned without a
    ///   refresh or retry;
    /// - on 401 `Token expired` or an invalid token, refreshes once and retries once; a second
    ///   401 is returned as [`ApiError::Unauthorized`], not retried again; if another sign-in
    ///   replaced the session meanwhile, returns [`ApiError::SessionEnded`] instead of
    ///   retrying with the new session's token;
    /// - on 401 `Token revoked`, or a refresh token the server rejects, ends the session
    ///   (drops it and calls [`TokenSink::clear`]) and returns [`ApiError::SessionEnded`];
    /// - a refresh answered 503 is [`ApiError::ServiceBusy`], and the refresh token is kept;
    /// - a refresh with no answer (connect, I/O, timeout) under 20 s after its first send goes
    ///   out once more at once, with the same refresh token.
    ///
    /// Many callers may hit an expired token at once: only one refreshes, the others wait and
    /// use its tokens, or get its error if it failed. The new refresh token reaches the sink
    /// before any request uses the new access token; if the sink fails, the new tokens are
    /// still used, and the call that refreshed returns [`ApiError::TokenStore`].
    pub(crate) fn send_authorized(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        let current = self.fresh_access()?;
        let resp = self.transport.send(with_bearer(&req, &current.bearer))?;
        if resp.status != 401 {
            return Ok(resp);
        }
        match ApiError::from_response(&resp) {
            ApiError::Unauthorized(AuthFailure::TokenExpired | AuthFailure::TokenInvalid) => {}
            ApiError::Unauthorized(AuthFailure::TokenRevoked) => {
                return Err(self.end_session(current.seen.login_id));
            }
            other => return Err(other),
        }

        self.refresh(current.seen)?;
        let retry = self.current_access()?;
        // Someone signed in again meanwhile: this request belonged to the old session, and
        // must not go out with another sign-in's token.
        if retry.seen.login_id != current.seen.login_id {
            return Err(ApiError::SessionEnded);
        }
        let current = retry;
        let resp = self.transport.send(with_bearer(&req, &current.bearer))?;
        if resp.status != 401 {
            return Ok(resp);
        }
        // Once only: a second 401 is the answer, not a reason to refresh again.
        match ApiError::from_response(&resp) {
            ApiError::Unauthorized(AuthFailure::TokenRevoked) => {
                Err(self.end_session(current.seen.login_id))
            }
            other => Err(other),
        }
    }

    /// [`send_authorized`](Self::send_authorized), with a non-2xx answer as its error.
    pub(crate) fn authorized(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        self.send_authorized(req)?.into_result()
    }

    /// [`send_authorized`](Self::send_authorized) for the integration tests' own requests
    /// (2FA setup, profile). Only with `loopback-http`, which app builds never enable.
    #[cfg(feature = "loopback-http")]
    #[doc(hidden)]
    pub fn send_authorized_for_tests(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        self.send_authorized(req)
    }

    /// Replaces the session with a new one from a sign-in: stores the refresh token, then
    /// publishes the pair.
    ///
    /// If the sink fails, the sign-in is rolled back: no session is kept (the client is
    /// signed out), the server is asked to revoke the new tokens (`POST /api/auth/logout`
    /// with the new access token; its outcome is ignored), and the result is `TokenStore`.
    /// A session the app could not save would be lost at the next start anyway.
    pub(crate) fn start_session(&self, pair: TokenPair) -> Result<(), ApiError> {
        {
            let _refreshing = lock(&self.refresh_lock);
            let stored = self.sink.store_refresh_token(&pair.refresh);
            let mut state = lock(&self.state);
            if stored.is_err() {
                state.session = None;
            } else {
                let access = self.access_of(pair.access, pair.expires_in);
                let generation = state.next();
                let login_id = state.next();
                state.session = Some(Session {
                    access: Some(access),
                    refresh: pair.refresh,
                    generation,
                    login_id,
                });
                state.last_failure = None;
                return Ok(());
            }
        }
        // Best effort, outside the locks: the tokens are wiped when `pair` drops either way.
        let req = HttpRequest::new(Method::Post, "/api/auth/logout")
            .with_header("Authorization", bearer(pair.access.expose()));
        let _ = self.transport.send(req);
        Err(ApiError::TokenStore)
    }

    fn access_of(&self, token: AccessToken, expires_in: Option<u64>) -> Access {
        let expires_at = expires_in.and_then(|secs| {
            let ttl = Duration::from_secs(secs).min(MAX_EXPIRES_IN);
            self.clock.now().checked_add(ttl)
        });
        Access { token, expires_at }
    }

    /// The access token to send, refreshing first when there is none (after a resume) or it
    /// expires within [`REFRESH_AHEAD`].
    ///
    /// If that early refresh fails for a reason that may pass (network, 503, an unreadable
    /// answer) while the current token has not expired yet, the current token is used. A
    /// cancelled refresh ([`NetworkError::Cancelled`]) is returned as it is, with no fallback.
    fn fresh_access(&self) -> Result<Current, ApiError> {
        let (seen, still_valid) = {
            let now = self.clock.now();
            let state = lock(&self.state);
            let session = state.session.as_ref().ok_or(ApiError::SessionEnded)?;
            match &session.access {
                Some(access)
                    if access
                        .time_left(now)
                        .is_none_or(|left| left > REFRESH_AHEAD) =>
                {
                    return Ok(current_of(&state, session, access));
                }
                Some(access) => {
                    let current = current_of(&state, session, access);
                    let unexpired = access.time_left(now).is_some_and(|left| !left.is_zero());
                    (current.seen, unexpired.then_some(current))
                }
                None => (seen_of(&state, session), None),
            }
        };
        match self.refresh(seen) {
            Ok(()) => self.current_access(),
            // A cancel means the app ended the session: the old token must not go out either.
            Err(err @ ApiError::Network(NetworkError::Cancelled)) => Err(err),
            Err(err @ (ApiError::Network(_) | ApiError::ServiceBusy { .. } | ApiError::Decode)) => {
                still_valid.ok_or(err)
            }
            Err(err) => Err(err),
        }
    }

    /// The access token as it is now, without refreshing.
    fn current_access(&self) -> Result<Current, ApiError> {
        let state = lock(&self.state);
        let session = state.session.as_ref().ok_or(ApiError::SessionEnded)?;
        let access = session.access.as_ref().ok_or(ApiError::SessionEnded)?;
        Ok(current_of(&state, session, access))
    }

    /// Ends the session `login_id` (if it is still the current one) and returns
    /// `SessionEnded`.
    fn end_session(&self, login_id: u64) -> ApiError {
        let _refreshing = lock(&self.refresh_lock);
        self.end_session_locked(login_id)
    }

    /// [`end_session`](Self::end_session) for a caller that holds the refresh lock.
    fn end_session_locked(&self, login_id: u64) -> ApiError {
        let ended = {
            let mut state = lock(&self.state);
            let current = state
                .session
                .as_ref()
                .is_some_and(|s| s.login_id == login_id);
            if current {
                state.session = None;
            }
            current
        };
        // A newer sign-in (another login_id) keeps its session and its stored token.
        if ended {
            self.sink.clear();
        }
        ApiError::SessionEnded
    }
}

fn seen_of(state: &State, session: &Session) -> Seen {
    Seen {
        generation: session.generation,
        login_id: session.login_id,
        attempts: state.refresh_attempts,
    }
}

fn current_of(state: &State, session: &Session, access: &Access) -> Current {
    Current {
        bearer: bearer(access.token.expose()),
        seen: seen_of(state, session),
    }
}

/// A copy of `req` with `Authorization` set.
fn with_bearer(req: &HttpRequest, bearer: &Zeroizing<String>) -> HttpRequest {
    let mut headers = Vec::with_capacity(req.headers.len() + 1);
    headers.push(("Authorization".to_owned(), bearer.clone()));
    headers.extend(
        req.headers
            .iter()
            .filter(|(name, _)| !name.eq_ignore_ascii_case("authorization"))
            .cloned(),
    );
    HttpRequest {
        method: req.method,
        path_and_query: req.path_and_query.clone(),
        headers,
        body: req.body.clone(),
    }
}

/// The token fields of a sign-in or refresh answer. Each token is moved into a zeroizing
/// buffer as soon as it is read.
#[derive(serde::Deserialize)]
pub(crate) struct TokenFields {
    #[serde(rename = "accessToken", default, deserialize_with = "secret")]
    pub(crate) access_token: Option<Zeroizing<String>>,
    #[serde(rename = "refreshToken", default, deserialize_with = "secret")]
    pub(crate) refresh_token: Option<Zeroizing<String>>,
    #[serde(rename = "expiresIn", default)]
    pub(crate) expires_in: Option<u64>,
}

pub(crate) fn secret<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Zeroizing<String>>, D::Error> {
    use serde::Deserialize;
    Ok(Option::<String>::deserialize(d)?.map(Zeroizing::new))
}

/// The token pair of a 2xx sign-in or refresh answer. Both tokens must be there, non-empty: a
/// refresh token only in a cookie (the website's transport) is no use here.
pub(crate) fn parse_token_pair(body: &[u8]) -> Result<TokenPair, ApiError> {
    let fields: TokenFields = serde_json::from_slice(body).map_err(|_| ApiError::Decode)?;
    token_pair_of(fields)
}

pub(crate) fn token_pair_of(fields: TokenFields) -> Result<TokenPair, ApiError> {
    match (fields.access_token, fields.refresh_token) {
        (Some(access), Some(refresh)) if !access.is_empty() && !refresh.is_empty() => {
            Ok(TokenPair {
                access: AccessToken::new(access),
                refresh: RefreshToken::new(refresh),
                expires_in: fields.expires_in,
            })
        }
        _ => Err(ApiError::Decode),
    }
}

/// Serializes `value` into a zeroizing buffer of exactly its size (measured first), so the
/// buffer never reallocates and leaves a copy of a secret behind.
pub(crate) fn json_body<T: Serialize>(value: &T) -> Zeroizing<Vec<u8>> {
    struct Count(usize);
    impl io::Write for Count {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0 += buf.len();
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // Serializing plain structs of strings and numbers cannot fail.
    serde_json::to_writer(&mut count, value).expect("JSON body");
    let mut out = Zeroizing::new(Vec::with_capacity(count.0));
    serde_json::to_writer(&mut *out, value).expect("JSON body");
    out
}

/// `Bearer <token>` in a buffer allocated at its final length.
fn bearer(token: &str) -> Zeroizing<String> {
    let mut value = Zeroizing::new(String::with_capacity(7 + token.len()));
    value.push_str("Bearer ");
    value.push_str(token);
    value
}

#[cfg(test)]
mod tests;
