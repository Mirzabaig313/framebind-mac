//! A refresh whose answer is lost is sent once more, at once, with the same refresh token
//! (decision 9 (a)): the server has already rotated the token, but takes the old one again
//! for 30 s.

use super::*;

fn refresh_answer(answer: Result<HttpResponse, ApiError>) -> Step {
    Step::new(Method::Post, REFRESH, REFRESH_KEYS, answer)
}

/// A refresh that fails with `err` before any answer arrives.
fn lost(err: NetworkError) -> Step {
    refresh_answer(Err(ApiError::Network(err)))
}

fn expired(path: &'static str) -> Step {
    Step::new(
        Method::Get,
        path,
        None,
        reply(401, r#"{"error":"Token expired"}"#),
    )
}

/// A step that moves `clock` by `secs` while it is in flight.
fn taking(step: Step, clock: &TestClock, secs: u64) -> Step {
    let clock = clock.clone();
    step.during(move || clock.advance(Duration::from_secs(secs)))
}

/// After the warm-up's two requests: `/api/notes` got 401, the refresh with `r1` was sent
/// twice, and `/api/notes` went out again with `a2`, which is stored first.
fn assert_retried_once(transport: &ScriptedTransport, sink: &MemorySink) {
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent.len(), 6);
    for refresh in &sent[3..5] {
        assert_eq!(refresh.path, REFRESH);
        assert_eq!(refresh.body_str("refreshToken"), "r1");
    }
    assert_eq!(sent[5].bearer.as_deref(), Some("a2"));
    assert_eq!(sink.stored(), ["r1", "r2"]);
    assert_eq!(sink.clears(), 0);
}

/// `/api/notes` gets 401, then the refresh fails with `first` and is retried with success.
fn retried_after(first: Step, transport: &ScriptedTransport, client: &ApiClient) {
    transport.push([expired("/api/notes"), first, renewed(), get("/api/notes")]);
    assert_eq!(call(client, "/api/notes").expect("notes").status, 200);
}

#[test]
fn a_lost_refresh_answer_is_retried_once_and_the_session_survives() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    retried_after(lost(NetworkError::Io), &transport, &client);
    assert_retried_once(&transport, &sink);
    assert!(client.is_signed_in());
}

#[test]
fn a_connect_failure_is_retried_once() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    retried_after(lost(NetworkError::Connect), &transport, &client);
    assert_retried_once(&transport, &sink);
}

#[test]
fn a_timeout_inside_the_window_is_retried() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // A connect timeout (10 s): the request never reached the server.
    let first = taking(lost(NetworkError::Timeout), &clock, 10);
    retried_after(first, &transport, &client);
    assert_retried_once(&transport, &sink);
}

#[test]
fn a_failure_after_the_window_is_not_retried() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 21 s and then exactly 20 s since the first send: neither is under the window.
    for (secs, sent) in [(21, 4), (20, 6)] {
        transport.push([
            expired("/api/notes"),
            taking(lost(NetworkError::Io), &clock, secs),
        ]);
        assert_eq!(
            call(&client, "/api/notes").unwrap_err(),
            ApiError::Network(NetworkError::Io)
        );
        transport.assert_done();
        assert_eq!(transport.sent().len(), sent, "one refresh after {secs} s");
    }
    assert!(client.is_signed_in());
    assert_eq!(sink.clears(), 0);
    assert_eq!(sink.stored(), ["r1"]);

    // The refresh token is kept: the next refresh sends it again.
    transport.push([expired("/api/notes"), renewed(), get("/api/notes")]);
    assert_eq!(call(&client, "/api/notes").expect("ok").status, 200);
    transport.assert_done();
    assert_eq!(transport.sent()[7].body_str("refreshToken"), "r1");
}

#[test]
fn a_second_failure_is_not_retried_again() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([
        expired("/api/notes"),
        lost(NetworkError::Io),
        lost(NetworkError::Connect),
    ]);
    // The retry's own error is the answer.
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Network(NetworkError::Connect)
    );
    transport.assert_done();
    assert_eq!(transport.sent().len(), 5, "the refresh and its one retry");
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["r1"]);
}

#[test]
fn a_cancelled_refresh_is_not_retried() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([expired("/api/notes"), lost(NetworkError::Cancelled)]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::Network(NetworkError::Cancelled)
    );
    transport.assert_done();
    assert_eq!(transport.sent().len(), 4, "one refresh");
}

#[test]
fn tls_and_too_large_are_not_retried() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    for (err, sent) in [(NetworkError::Tls, 4), (NetworkError::TooLarge, 6)] {
        transport.push([expired("/api/notes"), lost(err)]);
        assert_eq!(
            call(&client, "/api/notes").unwrap_err(),
            ApiError::Network(err)
        );
        transport.assert_done();
        assert_eq!(transport.sent().len(), sent, "one refresh on {err:?}");
    }
    assert!(client.is_signed_in());
}

#[test]
fn a_rejected_token_on_the_retry_ends_the_session() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = signed_in(&transport, &sink, &TestClock::new());

    transport.push([
        expired("/api/notes"),
        lost(NetworkError::Io),
        refresh_answer(reply(401, r#"{"error":"Invalid refresh token"}"#)),
    ]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::SessionEnded
    );
    transport.assert_done();
    assert_eq!(transport.sent()[4].body_str("refreshToken"), "r1");
    assert!(!client.is_signed_in());
    assert_eq!(sink.clears(), 1);
}

#[test]
fn callers_that_waited_share_the_retried_answer() {
    const THREADS: usize = 2;
    let events = Arc::new(Mutex::new(Vec::new()));
    let race = Arc::new(RaceTransport::new(THREADS, events.clone()));
    race.lost_refreshes.store(1, Ordering::SeqCst);
    let sink = MemorySink::default();
    let client = race_client(&race, &sink);

    assert_eq!(in_threads(&client, THREADS), vec![Ok(200); THREADS]);
    // One refresh and its one retry, both with r1, under the refresh lock.
    assert_eq!(race.refreshes_with_r1.load(Ordering::SeqCst), 2);
    assert_eq!(sink.stored(), ["r1", "r2"]);
    let events = events.lock().unwrap().clone();
    assert_eq!(
        events.iter().filter(|e| *e == "get:a2").count(),
        THREADS,
        "{events:?}"
    );
}

#[test]
fn callers_that_waited_share_the_failed_retry() {
    const THREADS: usize = 2;
    let events = Arc::new(Mutex::new(Vec::new()));
    let race = Arc::new(RaceTransport::new(THREADS, events.clone()));
    race.lost_refreshes.store(2, Ordering::SeqCst);
    let sink = MemorySink::default();
    let client = race_client(&race, &sink);

    // The refresh and its retry both lose their answer: both callers get the retry's error,
    // and the caller that waited sends nothing more.
    let lost = Err(ApiError::Network(NetworkError::Io));
    assert_eq!(in_threads(&client, THREADS), vec![lost; THREADS]);
    assert_eq!(race.refreshes_with_r1.load(Ordering::SeqCst), 2);
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["r1"]);
    assert_eq!(sink.clears(), 0);
}

#[test]
fn the_proactive_refresh_retries_too() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 30 s left on a1: the early refresh loses its answer, and its retry renews the tokens.
    clock.advance(Duration::from_secs(870));
    transport.push([lost(NetworkError::Io), renewed(), get("/api/notes")]);
    assert_eq!(call(&client, "/api/notes").expect("notes").status, 200);
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent[2].body_str("refreshToken"), "r1");
    assert_eq!(sent[3].body_str("refreshToken"), "r1");
    assert_eq!(sent[4].bearer.as_deref(), Some("a2"));
    assert_eq!(sink.stored(), ["r1", "r2"]);
}
