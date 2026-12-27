use super::*;

/// How long after a refresh's first send its one retry may still go out. The backend takes a
/// spent refresh token again for `REFRESH_REUSE_GRACE_MS` (30 s, in
/// `backend/src/modules/identity/auth/AuthenticationManager.ts`) after its first use, and
/// revokes the device's whole token family after that. 20 s leaves 10 s, the connect
/// timeout, for the retry's own trip to reach the server inside that grace.
const REFRESH_RETRY_WINDOW: Duration = Duration::from_secs(20);

impl ApiClient {
    /// Refreshes the tokens the caller saw, once for all callers: a caller that waited while
    /// another refreshed finds a newer generation and returns at once, and one that waited
    /// while that refresh failed returns the same error without sending another.
    pub(super) fn refresh(&self, seen: Seen) -> Result<(), ApiError> {
        let _refreshing = lock(&self.refresh_lock);
        let (refresh_token, login_id) = {
            let state = lock(&self.state);
            let session = state.session.as_ref().ok_or(ApiError::SessionEnded)?;
            if session.generation != seen.generation {
                return Ok(());
            }
            if state.refresh_attempts != seen.attempts
                && let Some((generation, err)) = &state.last_failure
                && *generation == seen.generation
            {
                return Err(err.clone());
            }
            (
                Zeroizing::new(session.refresh.expose().to_owned()),
                session.login_id,
            )
        };
        let result = self.send_refresh(&refresh_token, login_id);
        drop(refresh_token);
        let pair = match result {
            Ok(pair) => pair,
            Err(err) => {
                let mut state = lock(&self.state);
                state.refresh_attempts += 1;
                state.last_failure = Some((seen.generation, err.clone()));
                return Err(err);
            }
        };

        // Persist first: once the new access token is in use, the old refresh token is spent.
        let stored = self.sink.store_refresh_token(&pair.refresh);
        let access = self.access_of(pair.access, pair.expires_in);
        let mut state = lock(&self.state);
        state.refresh_attempts += 1;
        state.last_failure = None;
        let generation = state.next();
        if let Some(session) = state.session.as_mut() {
            session.access = Some(access);
            session.refresh = pair.refresh;
            session.generation = generation;
        }
        stored.map_err(|()| ApiError::TokenStore)
    }

    /// `POST /api/auth/refresh`. A rejected refresh token ends the session `login_id`; the
    /// caller holds the refresh lock, so a retry is part of the one refresh all callers share.
    ///
    /// When the answer is lost ([`worth_a_retry`]), the same token is sent once more at once:
    /// the server may have rotated it already, and takes it again for 30 s. The retry's
    /// result is the answer, whatever it is.
    fn send_refresh(&self, refresh_token: &str, login_id: u64) -> Result<TokenPair, ApiError> {
        #[derive(Serialize)]
        struct RefreshBody<'a> {
            #[serde(rename = "refreshToken")]
            refresh_token: &'a str,
        }
        let request = || {
            HttpRequest::new(Method::Post, "/api/auth/refresh")
                .with_json_body(json_body(&RefreshBody { refresh_token }))
        };
        let started = self.clock.now();
        let elapsed = || self.clock.now().saturating_sub(started);
        // A network error or a 503 keeps the refresh token: it may still be good.
        let resp = match self.transport.send(request()) {
            Err(err) if worth_a_retry(&err, elapsed()) => self.transport.send(request())?,
            sent => sent?,
        };
        if !resp.is_success() {
            return match ApiError::from_response(&resp) {
                ApiError::Unauthorized(AuthFailure::InvalidRefreshToken) => {
                    Err(self.end_session_locked(login_id))
                }
                other => Err(other),
            };
        }
        parse_token_pair(&resp.body)
    }
}

/// Whether a refresh that failed with `err`, `elapsed` after its first send, goes out once
/// more. Only a failure with no answer is retried: a connect failure (part D's `Busy`
/// included; it never reached the server, so its retry is an ordinary refresh), a broken
/// connection, or a timeout; and only under [`REFRESH_RETRY_WINDOW`], which a first send that
/// ran into the 30 s whole-request deadline is past. Any status answer, a cancel, a TLS
/// failure and an answer over the size cap are final.
fn worth_a_retry(err: &ApiError, elapsed: Duration) -> bool {
    matches!(
        err,
        ApiError::Network(NetworkError::Connect | NetworkError::Io | NetworkError::Timeout)
    ) && elapsed < REFRESH_RETRY_WINDOW
}
