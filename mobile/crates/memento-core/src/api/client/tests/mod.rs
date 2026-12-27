use super::*;
use crate::api::mock::{MemorySink, ScriptedTransport, Step, TestClock, reply, reply_retry_after};
use crate::api::{DeviceInfo, DeviceType, NetworkError};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};

mod clock;
mod retry;

const REFRESH: &str = "/api/auth/refresh";
const REFRESH_KEYS: Option<&[&str]> = Some(&["refreshToken"]);

fn config() -> ApiConfig {
    let device = DeviceInfo::new(
        "android-test",
        "Test phone",
        DeviceType::Mobile,
        Some("android".to_owned()),
    )
    .expect("device");
    ApiConfig::new("https://api.example.test", device).expect("config")
}

fn tokens(access: &str, refresh: &str) -> String {
    format!(
        r#"{{"message":"Token refreshed successfully","accessToken":"{access}","refreshToken":"{refresh}","expiresIn":900}}"#
    )
}

/// A refresh answered with new tokens (a2, r2); the retry and clock tests share it.
fn renewed() -> Step {
    Step::new(
        Method::Post,
        REFRESH,
        REFRESH_KEYS,
        reply(200, &tokens("a2", "r2")),
    )
}

fn get(path: &'static str) -> Step {
    Step::new(Method::Get, path, None, reply(200, r#"{"ok":true}"#))
}

/// A resumed client (`r0`) whose first request refreshes to `a1`/`r1` and then succeeds.
fn signed_in(transport: &ScriptedTransport, sink: &MemorySink, clock: &TestClock) -> ApiClient {
    transport.push([
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a1", "r1")),
        ),
        get("/api/warmup"),
    ]);
    let client = ApiClient::resume_with_clock(
        config(),
        Box::new(transport.clone()),
        Box::new(sink.clone()),
        RefreshToken::from_stored("r0".to_owned()),
        Arc::new(clock.clone()),
    );
    let resp = client
        .send_authorized(HttpRequest::new(Method::Get, "/api/warmup"))
        .expect("warmup");
    assert_eq!(resp.status, 200);
    client
}

fn call(client: &ApiClient, path: &'static str) -> Result<HttpResponse, ApiError> {
    client.send_authorized(HttpRequest::new(Method::Get, path))
}

#[test]
fn resume_refreshes_on_first_call() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());
    let sent = transport.sent();
    assert_eq!(sent[0].body_str("refreshToken"), "r0");
    assert_eq!(sent[0].bearer, None);
    assert_eq!(sent[1].bearer.as_deref(), Some("a1"));
    assert_eq!(sink.stored(), ["r1"]);
    assert!(client.is_signed_in());
    transport.assert_done();
}

#[test]
fn refreshes_before_expiry() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 900 s token: at 839 s it still has 61 s left, so no refresh.
    clock.advance(Duration::from_secs(839));
    transport.push([get("/api/a")]);
    call(&client, "/api/a").expect("a");
    // At 841 s it has 59 s left: refresh first.
    clock.advance(Duration::from_secs(2));
    transport.push([
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a2", "r2")),
        ),
        get("/api/b"),
    ]);
    call(&client, "/api/b").expect("b");
    let sent = transport.sent();
    assert_eq!(sent[2].bearer.as_deref(), Some("a1"));
    assert_eq!(sent[3].body_str("refreshToken"), "r1");
    assert_eq!(sent[4].bearer.as_deref(), Some("a2"));
    assert_eq!(sink.stored(), ["r1", "r2"]);
    transport.assert_done();
}

#[test]
fn token_revoked_ends_session_and_clears_sink() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([Step::new(
        Method::Get,
        "/api/notes",
        None,
        reply(401, r#"{"error":"Token revoked"}"#),
    )]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
    // No refresh was tried.
    transport.assert_done();
    assert_eq!(transport.sent().len(), 3);
    assert_eq!(sink.clears(), 1);
    assert!(!client.is_signed_in());
    // Later calls send nothing.
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
    assert_eq!(transport.sent().len(), 3);
}

#[test]
fn rejected_refresh_token_ends_session() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(401, r#"{"error":"Invalid refresh token"}"#),
        ),
    ]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
    transport.assert_done();
    assert_eq!(sink.clears(), 1);
    assert!(!client.is_signed_in());
}

#[test]
fn second_401_after_refresh_is_returned_not_looped() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a2", "r2")),
        ),
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
    ]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Unauthorized(AuthFailure::TokenExpired)
    );
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent.len(), 5);
    assert_eq!(sent[4].bearer.as_deref(), Some("a2"));
    // The session is kept: it was not revoked.
    assert!(client.is_signed_in());
    assert_eq!(sink.clears(), 0);

    // An invalid token is refreshed once too.
    transport.push([
        Step::new(
            Method::Get,
            "/api/x",
            None,
            reply(401, r#"{"error":"Invalid token"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a3", "r3")),
        ),
        get("/api/x"),
    ]);
    assert_eq!(call(&client, "/api/x").expect("retried").status, 200);
    transport.assert_done();
}

#[test]
fn other_statuses_are_returned_as_responses() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());
    transport.push([Step::new(
        Method::Get,
        "/api/notes",
        None,
        reply(
            409,
            r#"{"error":"x","code":"VERSION_CONFLICT","current":{}}"#,
        ),
    )]);
    let resp = call(&client, "/api/notes").expect("response");
    assert_eq!(resp.status, 409);
    transport.assert_done();
}

#[test]
fn new_access_token_is_not_used_before_the_sink_has_it() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = Arc::new(signed_in(&transport, &sink, &TestClock::new()));

    // While the sink is storing r2, another caller sends a request: it must still use a1.
    // (Calling the client from the sink breaks `TokenSink`'s rule on purpose, to probe the
    // ordering; it cannot deadlock here because a request with a live token takes no lock
    // the sink's caller holds.)
    let peeker = client.clone();
    sink.on_store("r2", move || {
        let resp = peeker
            .send_authorized(HttpRequest::new(Method::Get, "/api/peek"))
            .expect("peek");
        assert_eq!(resp.status, 200);
    });
    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a2", "r2")),
        ),
        get("/api/peek"),
        get("/api/notes"),
    ]);
    assert_eq!(call(&client, "/api/notes").expect("notes").status, 200);
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent[4].path, "/api/peek");
    assert_eq!(sent[4].bearer.as_deref(), Some("a1"));
    assert_eq!(sent[5].bearer.as_deref(), Some("a2"));
    assert_eq!(sink.stored(), ["r1", "r2"]);
}

#[test]
fn refresh_503_keeps_token() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply_retry_after(503, r#"{"error":"Service temporarily unavailable"}"#, 5),
        ),
    ]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::ServiceBusy {
            retry_after: Some(Duration::from_secs(5))
        }
    );
    assert!(client.is_signed_in());
    assert_eq!(sink.clears(), 0);
    assert_eq!(sink.stored(), ["r1"]);

    // The next call refreshes with the same refresh token.
    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a2", "r2")),
        ),
        get("/api/notes"),
    ]);
    assert_eq!(call(&client, "/api/notes").expect("ok").status, 200);
    let sent = transport.sent();
    assert_eq!(sent[5].body_str("refreshToken"), "r1");
    assert_eq!(sent[6].bearer.as_deref(), Some("a2"));
    transport.assert_done();
}

#[test]
fn sink_failure_keeps_tokens_and_returns_token_store() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    sink.set_failing(true);
    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a2", "r2")),
        ),
    ]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::TokenStore
    );
    transport.assert_done();
    assert!(client.is_signed_in());

    // The new tokens are in use.
    sink.set_failing(false);
    transport.push([get("/api/notes")]);
    call(&client, "/api/notes").expect("ok");
    assert_eq!(transport.sent()[4].bearer.as_deref(), Some("a2"));
}

#[test]
fn logout_clears_even_on_network_error() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([Step::new(
        Method::Post,
        "/api/auth/logout",
        None,
        Err(ApiError::Network(NetworkError::Connect)),
    )]);
    assert_eq!(
        client.logout(),
        Err(ApiError::Network(NetworkError::Connect))
    );
    transport.assert_done();
    assert_eq!(transport.sent()[2].bearer.as_deref(), Some("a1"));
    assert!(!client.is_signed_in());
    assert_eq!(sink.clears(), 1);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
}

#[test]
fn logout_sends_bearer_and_clears() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([Step::new(
        Method::Post,
        "/api/auth/logout",
        None,
        reply(200, r#"{"message":"Logout successful"}"#),
    )]);
    assert_eq!(client.logout(), Ok(()));
    transport.assert_done();
    assert_eq!(transport.sent()[2].bearer.as_deref(), Some("a1"));
    assert!(!client.is_signed_in());
    assert_eq!(sink.clears(), 1);

    // Signed out already: nothing is sent, and the sink is cleared again.
    assert_eq!(client.logout(), Ok(()));
    assert_eq!(transport.sent().len(), 3);
}

#[test]
fn logout_keeps_a_sign_in_that_lands_during_it() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = Arc::new(signed_in(&transport, &sink, &TestClock::new()));

    // While the logout request is in flight, another sign-in replaces the session.
    let other = Arc::downgrade(&client);
    transport.push([Step::new(
        Method::Post,
        "/api/auth/logout",
        None,
        reply(200, r#"{"message":"Logout successful"}"#),
    )
    .during(move || {
        let client = other.upgrade().expect("client");
        client
            .start_session(TokenPair {
                access: AccessToken::new(Zeroizing::new("b1".to_owned())),
                refresh: RefreshToken::from_stored("s1".to_owned()),
                expires_in: Some(900),
            })
            .expect("second sign-in");
    })]);
    assert_eq!(client.logout(), Ok(()));
    transport.assert_done();
    // The old session's token went out; the new session is kept, and its token too.
    assert_eq!(transport.sent()[2].bearer.as_deref(), Some("a1"));
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["r1", "s1"]);
    assert_eq!(sink.clears(), 0);

    transport.push([get("/api/notes")]);
    call(&client, "/api/notes").expect("new session");
    assert_eq!(transport.sent()[3].bearer.as_deref(), Some("b1"));
}

/// The single-flight transport: `GET /api/data` with the old token answers 401 `Token
/// expired`; the refresh with `r1` waits until every thread has had its 401, so all of
/// them are refreshing at once; the new token answers 200.
struct RaceTransport {
    threads: usize,
    expired_sent: Mutex<usize>,
    all_expired: Condvar,
    refreshes_with_r1: AtomicUsize,
    events: Arc<Mutex<Vec<String>>>,
    /// The refresh with `r1` answers 503 instead.
    refresh_fails: AtomicBool,
    /// This many refreshes with `r1`, the first ones, lose their answer (`Io`); later ones
    /// answer as usual.
    lost_refreshes: AtomicUsize,
}

impl RaceTransport {
    fn new(threads: usize, events: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            threads,
            expired_sent: Mutex::new(0),
            all_expired: Condvar::new(),
            refreshes_with_r1: AtomicUsize::new(0),
            events,
            refresh_fails: AtomicBool::new(false),
            lost_refreshes: AtomicUsize::new(0),
        }
    }
}

struct Shared(Arc<RaceTransport>);
impl Transport for Shared {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        self.0.send(req)
    }
}

/// A client on `race`, resumed and warmed up, so it holds a live `a1`.
fn race_client(race: &Arc<RaceTransport>, sink: &MemorySink) -> ApiClient {
    let client = ApiClient::resume_with_clock(
        config(),
        Box::new(Shared(race.clone())),
        Box::new(sink.clone()),
        RefreshToken::from_stored("r0".to_owned()),
        Arc::new(TestClock::new()),
    );
    // Resume's own refresh (r0 → a1/r1).
    assert_eq!(call(&client, "/api/warmup").map(|r| r.status), Ok(200));
    race.events.lock().unwrap().clear();
    client
}

fn in_threads(client: &ApiClient, threads: usize) -> Vec<Result<u16, ApiError>> {
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| s.spawn(|| call(client, "/api/data").map(|r| r.status)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

impl Transport for RaceTransport {
    fn send(&self, req: HttpRequest) -> Result<HttpResponse, ApiError> {
        let sent = crate::api::mock::Sent::of_request(&req);
        match (sent.method, sent.path.as_str()) {
            (Method::Post, REFRESH) => match sent.body_str("refreshToken") {
                "r0" => reply(200, &tokens("a1", "r1")),
                "r1" => {
                    self.refreshes_with_r1.fetch_add(1, Ordering::SeqCst);
                    let n = self.expired_sent.lock().unwrap();
                    let (n, waited) = self
                        .all_expired
                        .wait_timeout_while(n, Duration::from_secs(10), |n| *n < self.threads)
                        .unwrap();
                    assert!(!waited.timed_out(), "only {} of the threads hit 401", *n);
                    drop(n);
                    self.events.lock().unwrap().push("refresh:r1".to_owned());
                    let lose = |n: usize| n.checked_sub(1);
                    if self
                        .lost_refreshes
                        .try_update(Ordering::SeqCst, Ordering::SeqCst, lose)
                        .is_ok()
                    {
                        return Err(ApiError::Network(NetworkError::Io));
                    }
                    if self.refresh_fails.load(Ordering::SeqCst) {
                        return reply_retry_after(
                            503,
                            r#"{"error":"Service temporarily unavailable"}"#,
                            5,
                        );
                    }
                    reply(200, &tokens("a2", "r2"))
                }
                other => panic!("refresh with unexpected token {other}"),
            },
            (Method::Get, "/api/data") => {
                let bearer = sent.bearer.expect("bearer");
                self.events.lock().unwrap().push(format!("get:{bearer}"));
                match bearer.as_str() {
                    "a1" => {
                        *self.expired_sent.lock().unwrap() += 1;
                        self.all_expired.notify_all();
                        reply(401, r#"{"error":"Token expired"}"#)
                    }
                    "a2" => reply(200, "{}"),
                    other => panic!("unexpected bearer {other}"),
                }
            }
            (Method::Get, "/api/warmup") => {
                assert_eq!(sent.bearer.as_deref(), Some("a1"));
                reply(200, "{}")
            }
            other => panic!("unexpected request {other:?}"),
        }
    }
}

#[test]
fn refresh_is_single_flight_and_persisted_first() {
    const THREADS: usize = 10;
    let events = Arc::new(Mutex::new(Vec::new()));
    let race = Arc::new(RaceTransport::new(THREADS, events.clone()));
    let sink = MemorySink::default();
    sink.log_to(events.clone());
    let client = race_client(&race, &sink);

    let results = in_threads(&client, THREADS);

    assert_eq!(results, vec![Ok(200); THREADS]);
    assert_eq!(race.refreshes_with_r1.load(Ordering::SeqCst), 1);
    assert_eq!(sink.stored(), ["r1", "r2"]);
    let events = events.lock().unwrap().clone();
    let stored_at = events
        .iter()
        .position(|e| e == "store:r2")
        .expect("r2 stored");
    let new_gets: Vec<usize> = events
        .iter()
        .enumerate()
        .filter(|(_, e)| *e == "get:a2")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(new_gets.len(), THREADS, "{events:?}");
    assert!(new_gets.iter().all(|&i| i > stored_at), "{events:?}");
    assert_eq!(
        events.iter().filter(|e| *e == "get:a1").count(),
        THREADS,
        "{events:?}"
    );
}

#[test]
fn failed_refresh_is_shared_by_waiters() {
    const THREADS: usize = 10;
    let events = Arc::new(Mutex::new(Vec::new()));
    let race = Arc::new(RaceTransport::new(THREADS, events.clone()));
    race.refresh_fails.store(true, Ordering::SeqCst);
    let sink = MemorySink::default();
    let client = race_client(&race, &sink);

    let busy = Err(ApiError::ServiceBusy {
        retry_after: Some(Duration::from_secs(5)),
    });
    // Ten callers hit 401 at once; the one refresh answers 503; all ten get its error.
    assert_eq!(in_threads(&client, THREADS), vec![busy.clone(); THREADS]);
    assert_eq!(race.refreshes_with_r1.load(Ordering::SeqCst), 1);
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["r1"]);
    assert_eq!(sink.clears(), 0);

    // The failure is not sticky: a later call tries its own refresh.
    assert_eq!(call(&client, "/api/data").map(|r| r.status), busy);
    assert_eq!(race.refreshes_with_r1.load(Ordering::SeqCst), 2);
    race.refresh_fails.store(false, Ordering::SeqCst);
    assert_eq!(call(&client, "/api/data").map(|r| r.status), Ok(200));
    assert_eq!(race.refreshes_with_r1.load(Ordering::SeqCst), 3);
    assert_eq!(sink.stored(), ["r1", "r2"]);
}

#[test]
fn failed_proactive_refresh_uses_unexpired_token() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 50 s left: the early refresh fails for a passing reason, so a1 is used.
    clock.advance(Duration::from_secs(850));
    for failure in [
        reply_retry_after(503, r#"{"error":"Service temporarily unavailable"}"#, 5),
        Err(ApiError::Network(NetworkError::Timeout)),
        reply(200, r#"{"message":"Token refreshed successfully"}"#), // no tokens: Decode
    ] {
        let timeout = matches!(failure, Err(ApiError::Network(NetworkError::Timeout)));
        let mut refresh = Step::new(Method::Post, REFRESH, REFRESH_KEYS, failure);
        if timeout {
            // A Timeout is the 30 s whole-request deadline running out: outside the retry window.
            let clock = clock.clone();
            refresh = refresh.during(move || clock.advance(Duration::from_secs(30)));
        }
        transport.push([refresh, get("/api/notes")]);
        assert_eq!(
            call(&client, "/api/notes").expect("sent with a1").status,
            200
        );
        transport.assert_done();
        let sent = transport.sent();
        assert_eq!(sent[sent.len() - 2].body_str("refreshToken"), "r1");
        assert_eq!(sent[sent.len() - 1].bearer.as_deref(), Some("a1"));
    }

    // Once a1 has expired, the same failure is the answer and nothing else is sent.
    clock.advance(Duration::from_secs(50));
    transport.push([Step::new(
        Method::Post,
        REFRESH,
        REFRESH_KEYS,
        reply_retry_after(503, r#"{"error":"Service temporarily unavailable"}"#, 5),
    )]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::ServiceBusy {
            retry_after: Some(Duration::from_secs(5))
        }
    );
    transport.assert_done();

    // A terminal failure is never papered over, even with time left.
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);
    clock.advance(Duration::from_secs(850));
    transport.push([Step::new(
        Method::Post,
        REFRESH,
        REFRESH_KEYS,
        reply(401, r#"{"error":"Invalid refresh token"}"#),
    )]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
    transport.assert_done();
    assert_eq!(sink.clears(), 1);
}

#[test]
fn retry_after_new_sign_in_is_session_ended() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = Arc::new(signed_in(&transport, &sink, &TestClock::new()));

    // While the request is in flight, another sign-in replaces the session.
    let other = Arc::downgrade(&client);
    transport.push([Step::new(
        Method::Get,
        "/api/notes",
        None,
        reply(401, r#"{"error":"Token expired"}"#),
    )
    .during(move || {
        let client = other.upgrade().expect("client");
        client
            .start_session(TokenPair {
                access: AccessToken::new(Zeroizing::new("b1".to_owned())),
                refresh: RefreshToken::from_stored("s1".to_owned()),
                expires_in: Some(900),
            })
            .expect("second sign-in");
    })]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
    transport.assert_done();
    // No refresh and no retry with b1; the new session is untouched.
    assert_eq!(transport.sent().len(), 3);
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["r1", "s1"]);
    assert_eq!(sink.clears(), 0);

    transport.push([get("/api/notes")]);
    call(&client, "/api/notes").expect("new session");
    assert_eq!(transport.sent()[3].bearer.as_deref(), Some("b1"));
}

#[test]
fn a_network_error_on_an_authorized_request_is_not_retried() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([Step::new(
        Method::Get,
        "/api/notes",
        None,
        Err(ApiError::Network(NetworkError::Io)),
    )]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Network(NetworkError::Io)
    );
    transport.assert_done();
    // One send: the warm-up's two, then this one, and no refresh or retry after it.
    assert_eq!(transport.sent().len(), 3);
    assert!(client.is_signed_in());
    assert_eq!(sink.clears(), 0);
}

#[test]
fn a_cancelled_proactive_refresh_does_not_fall_back_to_the_old_token() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 30 s left on a1: the early refresh is cancelled, and a1 must not go out instead.
    clock.advance(Duration::from_secs(870));
    transport.push([Step::new(
        Method::Post,
        REFRESH,
        REFRESH_KEYS,
        Err(ApiError::Network(NetworkError::Cancelled)),
    )]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Network(NetworkError::Cancelled)
    );
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent.len(), 3, "the refresh only, nothing after it");
    assert_eq!(sent[2].path, REFRESH);
    assert!(
        sent[2..].iter().all(|s| s.bearer.as_deref() != Some("a1")),
        "no request after the warm-up carries a1"
    );
}

#[test]
fn a_cancelled_refresh_keeps_the_refresh_token() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            Err(ApiError::Network(NetworkError::Cancelled)),
        ),
    ]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Network(NetworkError::Cancelled)
    );
    transport.assert_done();
    assert!(client.is_signed_in());
    assert_eq!(sink.clears(), 0);
    assert_eq!(sink.stored(), ["r1"]);

    // The next call refreshes with the same refresh token.
    transport.push([
        Step::new(
            Method::Get,
            "/api/notes",
            None,
            reply(401, r#"{"error":"Token expired"}"#),
        ),
        Step::new(
            Method::Post,
            REFRESH,
            REFRESH_KEYS,
            reply(200, &tokens("a2", "r2")),
        ),
        get("/api/notes"),
    ]);
    assert_eq!(call(&client, "/api/notes").expect("ok").status, 200);
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent[5].body_str("refreshToken"), "r1");
    assert_eq!(sent[6].bearer.as_deref(), Some("a2"));
    assert_eq!(sink.stored(), ["r1", "r2"]);
}

#[test]
fn a_cancelled_request_is_returned_not_retried() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([Step::new(
        Method::Get,
        "/api/notes",
        None,
        Err(ApiError::Network(NetworkError::Cancelled)),
    )]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Network(NetworkError::Cancelled)
    );
    transport.assert_done();
    assert_eq!(transport.sent().len(), 3, "one send, no refresh, no retry");
    assert!(client.is_signed_in());
    assert_eq!(sink.clears(), 0);
}
