use super::*;
use crate::api::mock::{MemorySink, ScriptedTransport, Step, TestClock, reply, reply_retry_after};
use crate::api::{ApiConfig, DeviceInfo, DeviceType};
use crate::crypto::CryptoError;
use std::sync::Arc;

const EMAIL: &str = "user@example.com";
const PASSWORD: &str = "correct horse battery staple";
const SALT: &str = "AAECAwQFBgcICQoLDA0ODw==";
const PRELOGIN_OK: &str = r#"{"kdf":{"alg":"argon2id13","mKiB":65536,"t":3,"p":1},"salt":"AAECAwQFBgcICQoLDA0ODw==","v":1}"#;
const LOGIN_KEYS: Option<&[&str]> =
    Some(&["email", "authHash", "deviceId", "deviceName", "deviceType"]);
const LOGIN_2FA_KEYS: Option<&[&str]> = Some(&[
    "email",
    "authHash",
    "deviceId",
    "deviceName",
    "deviceType",
    "twoFactorCode",
]);
const SIGNED_IN: &str = r#"{"message":"Login successful","accessToken":"acc-1","refreshToken":"ref-1","expiresIn":900,
    "user":{"id":"65f0a1b2c3d4e5f6a7b8c9d0","email":"user@example.com","preferences":{},"devices":[],
    "twoFactorEnabled":false,"isVerified":true,"lastLogin":"2026-11-10T00:00:00.000Z"}}"#;
const NEEDS_2FA: &str =
    r#"{"requiresTwoFactor":true,"message":"Two-factor authentication required"}"#;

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

fn new_client(transport: &ScriptedTransport, sink: &MemorySink, clock: &TestClock) -> ApiClient {
    ApiClient::with_clock(
        config(),
        Box::new(transport.clone()),
        Box::new(sink.clone()),
        Arc::new(clock.clone()),
    )
}

fn prelogin_step(body: &str) -> Step {
    Step::new(
        Method::Post,
        "/api/auth/prelogin",
        Some(&["email"]),
        reply(200, body),
    )
}

fn expected_auth_hash() -> String {
    let prelogin: Prelogin = serde_json::from_str(PRELOGIN_OK).unwrap();
    derive_auth_hash(PASSWORD, &prelogin).unwrap().as_wire()
}

/// Signs in to the second-factor step.
fn pending(transport: &ScriptedTransport, client: &ApiClient) -> PendingLogin {
    transport.push([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply(200, NEEDS_2FA),
        ),
    ]);
    match client.login(EMAIL, PASSWORD).expect("login") {
        LoginOutcome::SecondFactorRequired(p) => p,
        other => panic!("expected a second factor, got {other:?}"),
    }
}

#[test]
fn login_sends_auth_hash_never_password() {
    let transport = ScriptedTransport::new([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply(200, SIGNED_IN),
        ),
    ]);
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());

    let outcome = client.login(EMAIL, PASSWORD).expect("login");
    let LoginOutcome::SignedIn(user) = outcome else {
        panic!("not signed in: {outcome:?}");
    };
    assert_eq!(
        user,
        SignedInUser {
            user_id: "65f0a1b2c3d4e5f6a7b8c9d0".to_owned(),
            email: EMAIL.to_owned(),
            two_factor_enabled: false,
            kdf_upgrade: false,
        }
    );
    transport.assert_done();
    let sent = transport.sent();
    assert_eq!(sent[0].body_str("email"), EMAIL);
    let login = &sent[1];
    assert_eq!(login.body_str("email"), EMAIL);
    assert_eq!(login.body_str("authHash"), expected_auth_hash());
    assert_eq!(login.body_str("authHash").len(), 43);
    assert_eq!(login.body_str("deviceId"), "android-test");
    assert_eq!(login.body_str("deviceName"), "Test phone");
    assert_eq!(login.body_str("deviceType"), "mobile");
    for s in &sent {
        assert!(
            !s.raw_body.contains(PASSWORD),
            "password sent to {}",
            s.path
        );
        assert!(
            !s.raw_body.contains("correct"),
            "password sent to {}",
            s.path
        );
        assert_eq!(s.bearer, None);
    }
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["ref-1"]);
}

#[test]
fn desktop_device_signs_in_as_desktop() {
    let transport = ScriptedTransport::new([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply(200, SIGNED_IN),
        ),
    ]);
    let device =
        DeviceInfo::new("desktop-test", "Laptop", DeviceType::Desktop, None).expect("device");
    let config = ApiConfig::new("https://api.example.test", device).expect("config");
    let client = ApiClient::with_clock(
        config,
        Box::new(transport.clone()),
        Box::new(MemorySink::default()),
        Arc::new(TestClock::new()),
    );
    assert!(matches!(
        client.login(EMAIL, PASSWORD),
        Ok(LoginOutcome::SignedIn(_))
    ));
    let login = &transport.sent()[1];
    assert_eq!(login.body_str("deviceType"), "desktop");
    assert_eq!(login.body_str("deviceId"), "desktop-test");
}

#[test]
fn login_surfaces_kdf_upgrade_without_acting() {
    let body = SIGNED_IN.replace(
        r#""expiresIn":900,"#,
        r#""expiresIn":900,"kdfUpgrade":true,"#,
    );
    let transport = ScriptedTransport::new([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply(200, &body),
        ),
    ]);
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());
    let LoginOutcome::SignedIn(user) = client.login(EMAIL, PASSWORD).expect("login") else {
        panic!("not signed in");
    };
    assert!(user.kdf_upgrade);
    // Nothing else was sent.
    transport.assert_done();
}

#[test]
fn login_two_factor_round_trip() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());

    let pending = pending(&transport, &client);
    assert!(!client.is_signed_in());
    assert!(sink.stored().is_empty());
    assert!(!format!("{pending:?}").contains(EMAIL));

    let body = SIGNED_IN.replace(r#""twoFactorEnabled":false"#, r#""twoFactorEnabled":true"#);
    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(200, &body),
    )]);
    let LoginOutcome::SignedIn(user) = client
        .login_second_factor(pending, " 123 456 ")
        .expect("2fa")
    else {
        panic!("not signed in");
    };
    assert!(user.two_factor_enabled);
    transport.assert_done();
    let sent = transport.sent();
    let (first, second) = (&sent[1], &sent[2]);
    assert_eq!(second.body_str("twoFactorCode"), "123456");
    assert_eq!(second.body_str("authHash"), first.body_str("authHash"));
    assert_eq!(second.body_str("email"), EMAIL);
    assert_eq!(second.body_str("deviceType"), "mobile");
    assert!(client.is_signed_in());
    assert_eq!(sink.stored(), ["ref-1"]);
}

#[test]
fn second_factor_code_is_checked_locally() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());
    for code in ["12345", "1234567890", "", "  "] {
        let p = pending(&transport, &client);
        assert_eq!(
            client.login_second_factor(p, code).unwrap_err(),
            ApiError::InvalidInput("two_factor_code"),
            "{code:?}"
        );
        transport.assert_done();
    }
    // A backup code is 9 characters with its dash.
    let p = pending(&transport, &client);
    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(401, r#"{"error":"Invalid two-factor authentication code"}"#),
    )]);
    assert!(matches!(
        client.login_second_factor(p, "ABCD-EF12"),
        Ok(LoginOutcome::SecondFactorRejected(_))
    ));
    assert_eq!(
        transport.sent().last().unwrap().body_str("twoFactorCode"),
        "ABCD-EF12"
    );
}

#[test]
fn wrong_code_then_right_code_reuses_the_password_step() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = new_client(&transport, &sink, &clock);
    let p = pending(&transport, &client);
    let after_password_step = transport.sent().len();

    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(401, r#"{"error":"Invalid two-factor authentication code"}"#),
    )]);
    let LoginOutcome::SecondFactorRejected(p) =
        client.login_second_factor(p, "111111").expect("rejected")
    else {
        panic!("expected a rejected code");
    };
    assert!(!client.is_signed_in());
    assert!(sink.stored().is_empty());

    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(200, SIGNED_IN),
    )]);
    assert!(matches!(
        client.login_second_factor(p, "222222"),
        Ok(LoginOutcome::SignedIn(_))
    ));
    transport.assert_done();
    let sent = transport.sent();
    // Exactly two login requests after the password step, no prelogin, and the same
    // credential each time.
    let after: Vec<_> = sent[after_password_step..].iter().collect();
    assert_eq!(after.len(), 2);
    assert!(after.iter().all(|s| s.path == "/api/auth/login"));
    assert_eq!(after[0].body_str("twoFactorCode"), "111111");
    assert_eq!(after[1].body_str("twoFactorCode"), "222222");
    assert_eq!(after[0].body_str("authHash"), sent[1].body_str("authHash"));
    assert_eq!(after[1].body_str("authHash"), sent[1].body_str("authHash"));
    assert!(client.is_signed_in());

    // A rejected pending login still expires 5 minutes after the password step.
    let p = pending(&transport, &client);
    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(401, r#"{"error":"Invalid two-factor authentication code"}"#),
    )]);
    clock.advance(Duration::from_secs(4 * 60));
    let LoginOutcome::SecondFactorRejected(p) =
        client.login_second_factor(p, "111111").expect("rejected")
    else {
        panic!("expected a rejected code");
    };
    clock.advance(Duration::from_secs(60));
    let sent_before = transport.sent().len();
    assert_eq!(
        client.login_second_factor(p, "222222").unwrap_err(),
        ApiError::InvalidInput("second factor expired")
    );
    assert_eq!(transport.sent().len(), sent_before);

    // Any other error consumes it (the caller gets the error).
    let p = pending(&transport, &client);
    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply_retry_after(429, r#"{"error":"Too many login attempts"}"#, 60),
    )]);
    assert_eq!(
        client.login_second_factor(p, "333333").unwrap_err(),
        ApiError::RateLimited {
            retry_after: Some(Duration::from_secs(60))
        }
    );
}

#[test]
fn second_factor_expired_after_5_minutes() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = new_client(&transport, &sink, &clock);

    // Just inside 5 minutes: sent.
    let p = pending(&transport, &client);
    clock.advance(Duration::from_secs(5 * 60 - 1));
    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(200, SIGNED_IN),
    )]);
    assert!(matches!(
        client.login_second_factor(p, "123456"),
        Ok(LoginOutcome::SignedIn(_))
    ));
    transport.assert_done();

    // At 5 minutes: refused, nothing sent.
    let p = pending(&transport, &client);
    let sent_before = transport.sent().len();
    clock.advance(Duration::from_secs(5 * 60));
    assert_eq!(
        client.login_second_factor(p, "123456").unwrap_err(),
        ApiError::InvalidInput("second factor expired")
    );
    assert_eq!(transport.sent().len(), sent_before);
}

#[test]
fn time_asleep_ends_the_second_factor_window() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = new_client(&transport, &sink, &clock);

    // The password step, then 5 minutes asleep with no request: refused, nothing sent.
    let p = pending(&transport, &client);
    let sent_before = transport.sent().len();
    clock.advance(Duration::from_secs(5 * 60));
    assert_eq!(
        client.login_second_factor(p, "123456").unwrap_err(),
        ApiError::InvalidInput("second factor expired")
    );
    assert_eq!(transport.sent().len(), sent_before);
    assert!(!client.is_signed_in());
}

#[test]
fn a_clock_that_goes_back_extends_nothing() {
    let transport = ScriptedTransport::default();
    let sink = MemorySink::default();
    let clock = TestClock::new();
    let client = new_client(&transport, &sink, &clock);

    // `first`'s window ends while the client reads its clock for `second`'s password step.
    let first = pending(&transport, &client);
    clock.advance(Duration::from_secs(5 * 60));
    let second = pending(&transport, &client);

    // Back 1 minute: `first`'s window stays closed, nothing sent.
    clock.set_back(Duration::from_secs(60));
    let sent_before = transport.sent().len();
    assert_eq!(
        client.login_second_factor(first, "123456").unwrap_err(),
        ApiError::InvalidInput("second factor expired")
    );
    assert_eq!(transport.sent().len(), sent_before);

    // `second`'s window still holds 4:59 after its own password step.
    clock.advance(Duration::from_secs(5 * 60 + 59));
    transport.push([Step::new(
        Method::Post,
        "/api/auth/login",
        LOGIN_2FA_KEYS,
        reply(200, SIGNED_IN),
    )]);
    assert!(matches!(
        client.login_second_factor(second, "123456"),
        Ok(LoginOutcome::SignedIn(_))
    ));
    transport.assert_done();
}

#[test]
fn a_pending_login_from_another_client_is_refused() {
    // One clock for both clients: only the issuing client tells them apart.
    let clock = TestClock::new();
    let transport_a = ScriptedTransport::default();
    let a = new_client(&transport_a, &MemorySink::default(), &clock);
    let transport_b = ScriptedTransport::default();
    let sink_b = MemorySink::default();
    let b = new_client(&transport_b, &sink_b, &clock);

    let p = pending(&transport_a, &a);
    let sent_by_a = transport_a.sent().len();
    assert_eq!(
        b.login_second_factor(p, "123456").unwrap_err(),
        ApiError::InvalidInput("second factor expired")
    );
    assert!(transport_b.sent().is_empty());
    assert_eq!(transport_a.sent().len(), sent_by_a);
    assert!(!b.is_signed_in());
    assert!(sink_b.stored().is_empty());
}

#[test]
fn login_429_returns_retry_after_without_retry() {
    let transport = ScriptedTransport::new([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply_retry_after(
                429,
                r#"{"error":"Too many login attempts, please try again later","retryAfter":42}"#,
                42,
            ),
        ),
    ]);
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());
    assert_eq!(
        client.login(EMAIL, PASSWORD).unwrap_err(),
        ApiError::RateLimited {
            retry_after: Some(Duration::from_secs(42))
        }
    );
    transport.assert_done();
    assert_eq!(transport.sent().len(), 2);
    assert!(!client.is_signed_in());

    // A 429 or 503 on prelogin stops before any hashing or login request.
    transport.push([Step::new(
        Method::Post,
        "/api/auth/prelogin",
        Some(&["email"]),
        reply_retry_after(503, r#"{"error":"busy","code":"PASSWORD_SERVICE_BUSY"}"#, 3),
    )]);
    assert_eq!(
        client.login(EMAIL, PASSWORD).unwrap_err(),
        ApiError::ServiceBusy {
            retry_after: Some(Duration::from_secs(3))
        }
    );
    transport.assert_done();
    assert_eq!(transport.sent().len(), 3);
}

#[test]
fn wrong_password_is_invalid_credentials() {
    let transport = ScriptedTransport::new([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply(401, r#"{"error":"Invalid credentials"}"#),
        ),
    ]);
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());
    assert_eq!(
        client.login(EMAIL, "wrong").unwrap_err(),
        ApiError::Unauthorized(crate::api::AuthFailure::InvalidCredentials)
    );
    assert!(!client.is_signed_in());
    assert!(sink.stored().is_empty());
}

#[test]
fn prelogin_below_floor_is_refused() {
    let below = [
        r#"{"kdf":{"alg":"argon2id13","mKiB":32768,"t":3,"p":1},"salt":"AAECAwQFBgcICQoLDA0ODw=="}"#,
        r#"{"kdf":{"alg":"argon2id13","mKiB":65536,"t":2,"p":1},"salt":"AAECAwQFBgcICQoLDA0ODw=="}"#,
        r#"{"kdf":{"alg":"argon2i13","mKiB":65536,"t":3,"p":1},"salt":"AAECAwQFBgcICQoLDA0ODw=="}"#,
        r#"{"kdf":{"alg":"argon2id13","mKiB":65536,"t":3,"p":2},"salt":"AAECAwQFBgcICQoLDA0ODw=="}"#,
    ];
    for body in below {
        let transport = ScriptedTransport::new([prelogin_step(body)]);
        let client = new_client(&transport, &MemorySink::default(), &TestClock::new());
        assert_eq!(
            client.prelogin(EMAIL).unwrap_err(),
            ApiError::Crypto(CryptoError::ParamsOutOfRange),
            "{body}"
        );
        // login stops there too: no login request (the script has none).
        transport.push([prelogin_step(body)]);
        assert_eq!(
            client.login(EMAIL, PASSWORD).unwrap_err(),
            ApiError::Crypto(CryptoError::ParamsOutOfRange),
            "{body}"
        );
        transport.assert_done();
    }

    // A malformed salt is refused too.
    for (salt, err) in [
        ("AAECAwQFBgcICQoLDA0ODw", CryptoError::BadEncoding),
        ("AAECAwQFBgcICQoLDA0O", CryptoError::BadLength),
        ("AAECAwQFBgcICQoLDA0ODxA=", CryptoError::BadLength),
    ] {
        let body = PRELOGIN_OK.replace(SALT, salt);
        let transport = ScriptedTransport::new([prelogin_step(&body)]);
        let client = new_client(&transport, &MemorySink::default(), &TestClock::new());
        assert_eq!(
            client.prelogin(EMAIL).unwrap_err(),
            ApiError::Crypto(err),
            "{salt}"
        );
    }

    // Not JSON, or the wrong shape: Decode.
    let transport = ScriptedTransport::new([prelogin_step(r#"{"kdf":{}}"#)]);
    let client = new_client(&transport, &MemorySink::default(), &TestClock::new());
    assert_eq!(client.prelogin(EMAIL).unwrap_err(), ApiError::Decode);

    // The accepted answer parses.
    let transport = ScriptedTransport::new([prelogin_step(PRELOGIN_OK)]);
    let client = new_client(&transport, &MemorySink::default(), &TestClock::new());
    assert_eq!(client.prelogin(EMAIL).expect("prelogin").salt, SALT);
}

#[test]
fn login_without_refresh_token_is_decode() {
    // A cookie-transport answer (no refreshToken in the body) cannot make a session.
    let body = SIGNED_IN.replace(r#""refreshToken":"ref-1","#, "");
    let transport = ScriptedTransport::new([
        prelogin_step(PRELOGIN_OK),
        Step::new(
            Method::Post,
            "/api/auth/login",
            LOGIN_KEYS,
            reply(200, &body),
        ),
    ]);
    let sink = MemorySink::default();
    let client = new_client(&transport, &sink, &TestClock::new());
    assert_eq!(client.login(EMAIL, PASSWORD).unwrap_err(), ApiError::Decode);
    assert!(!client.is_signed_in());
}

#[test]
fn login_sink_failure_rolls_back_and_returns_token_store() {
    for logout_reply in [
        reply(200, r#"{"message":"Logout successful"}"#),
        // The revocation is best effort: its failure changes nothing.
        Err(ApiError::Network(crate::api::NetworkError::Connect)),
    ] {
        let transport = ScriptedTransport::new([
            prelogin_step(PRELOGIN_OK),
            Step::new(
                Method::Post,
                "/api/auth/login",
                LOGIN_KEYS,
                reply(200, SIGNED_IN),
            ),
            Step::new(Method::Post, "/api/auth/logout", None, logout_reply),
        ]);
        let sink = MemorySink::default();
        sink.set_failing(true);
        let client = new_client(&transport, &sink, &TestClock::new());
        assert_eq!(
            client.login(EMAIL, PASSWORD).unwrap_err(),
            ApiError::TokenStore
        );
        transport.assert_done();
        // The new session is revoked with its own access token, and not kept.
        assert_eq!(transport.sent()[2].bearer.as_deref(), Some("acc-1"));
        assert!(!client.is_signed_in());
        assert_eq!(sink.clears(), 0);
        assert_eq!(
            client
                .send_authorized(HttpRequest::new(Method::Get, "/api/notes"))
                .unwrap_err(),
            ApiError::SessionEnded
        );
        assert_eq!(transport.sent().len(), 3);
    }
}

#[test]
fn signed_in_user_debug_hides_the_email() {
    let user = SignedInUser {
        user_id: "u-1".to_owned(),
        email: EMAIL.to_owned(),
        two_factor_enabled: true,
        kdf_upgrade: false,
    };
    let shown = format!("{user:?}");
    assert!(!shown.contains("example"), "no email in {shown}");
    assert!(!shown.contains(EMAIL), "no email in {shown}");
    assert!(shown.contains("email_len: 16"), "its length in {shown}");
}

#[test]
fn login_outcome_debug_hides_the_email() {
    let email = "zq.walrus@corp.invalid";
    let outcome = LoginOutcome::SignedIn(SignedInUser {
        user_id: "u-1".to_owned(),
        email: email.to_owned(),
        two_factor_enabled: false,
        kdf_upgrade: false,
    });
    let shown = format!("{outcome:?}");
    assert!(!shown.contains('@'), "no email in {shown}");
    for part in ["zq", "walrus", "corp", "invalid", email] {
        assert!(!shown.contains(part), "no {part:?} in {shown}");
    }
}
