//! The client's clock is the app's (decision 10 (a)): time the phone slept counts against the
//! access token, and a clock that goes back extends nothing.

use super::*;

fn busy_refresh() -> Step {
    Step::new(
        Method::Post,
        REFRESH,
        REFRESH_KEYS,
        reply_retry_after(503, r#"{"error":"Service temporarily unavailable"}"#, 5),
    )
}

#[test]
fn time_asleep_expires_the_access_token() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 15 minutes asleep, no request: the 900 s token `a1` has expired. A refresh that fails
    // for a passing reason is the answer; `a1` does not go out.
    clock.advance(Duration::from_secs(15 * 60));
    transport.push([busy_refresh()]);
    assert_eq!(
        call(&client, "/api/notes").unwrap_err(),
        ApiError::ServiceBusy {
            retry_after: Some(Duration::from_secs(5))
        }
    );
    transport.assert_done();

    // The next call refreshes first and sends only the new token.
    transport.push([renewed(), get("/api/notes")]);
    assert_eq!(call(&client, "/api/notes").expect("notes").status, 200);
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent.len(), 5);
    assert_eq!(sent[2].body_str("refreshToken"), "r1");
    assert_eq!(sent[3].body_str("refreshToken"), "r1");
    assert_eq!(sent[4].bearer.as_deref(), Some("a2"));
    assert!(sent[2..].iter().all(|s| s.bearer.as_deref() != Some("a1")));
}

#[test]
fn a_clock_that_goes_back_extends_nothing() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = signed_in(&transport, &sink, &clock);

    // 850 s in, `a1` has 50 s left: the next call refreshes first.
    clock.advance(Duration::from_secs(850));
    transport.push([busy_refresh(), get("/api/a")]);
    assert_eq!(call(&client, "/api/a").expect("sent with a1").status, 200);
    transport.assert_done();

    // The clock goes back 10 minutes: `a1` still has 50 s left at most, so the client still
    // refreshes first rather than take it as good for 650 s more.
    clock.set_back(Duration::from_secs(10 * 60));
    transport.push([renewed(), get("/api/b")]);
    assert_eq!(call(&client, "/api/b").expect("b").status, 200);
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent[4].body_str("refreshToken"), "r1");
    assert_eq!(sent[5].bearer.as_deref(), Some("a2"));

    // Past `a2`'s expiry the client has seen it expire; back 10 minutes, it stays expired:
    // a failed refresh is the answer each time, and `a2` does not go out.
    clock.advance(Duration::from_secs(10 * 60 + 900));
    for _ in 0..2 {
        transport.push([busy_refresh()]);
        assert!(matches!(
            call(&client, "/api/c"),
            Err(ApiError::ServiceBusy { .. })
        ));
        transport.assert_done();
        clock.set_back(Duration::from_secs(10 * 60));
    }
    assert_eq!(transport.sent().len(), 8);
}
