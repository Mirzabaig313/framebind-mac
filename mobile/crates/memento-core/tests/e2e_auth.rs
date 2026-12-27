//! Sign-in, two-factor, refresh and sign-out against a real local backend. Ignored unless
//! `mobile/scripts/e2e-local.sh` runs them (except the TOTP helper's own check).

mod support;

use memento_core::api::{ApiClient, ApiError, AuthFailure, HttpRequest, LoginOutcome, Method};

const PASSWORD: &str = "e2e correct horse battery staple";

fn profile_email(client: &ApiClient) -> Result<String, ApiError> {
    let resp =
        client.send_authorized_for_tests(HttpRequest::new(Method::Get, "/api/auth/profile"))?;
    assert_eq!(resp.status, 200, "GET /api/auth/profile");
    let body: serde_json::Value = serde_json::from_slice(&resp.body).expect("JSON");
    Ok(body["user"]["email"]
        .as_str()
        .expect("user.email")
        .to_owned())
}

/// A verified account and a client signed in to it with the password.
fn signed_in(env: &support::E2eEnv, tag: &str) -> (ApiClient, support::TestSink, String) {
    let email = support::unique_email(tag);
    support::register_and_verify(&support::transport(env), env, &email, PASSWORD)
        .expect("register");
    let (client, sink) = support::new_client(env);
    match client.login(&email, PASSWORD).expect("login") {
        LoginOutcome::SignedIn(user) => assert_eq!(user.email, email),
        other => panic!("not signed in: {other:?}"),
    }
    (client, sink, email)
}

#[test]
fn totp_matches_rfc_6238() {
    // RFC 6238 appendix B, SHA-1, T = 59 s (step 1): 94287082, of which a 6-digit code keeps
    // the last six digits. The key is ASCII "12345678901234567890".
    assert_eq!(
        support::totp_at_step("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 1),
        "287082"
    );
    // T = 1111111109 s: 07081804.
    assert_eq!(
        support::totp_at_step("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 1111111109 / 30),
        "081804"
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn password_login_and_profile() {
    let env = support::e2e_env();
    let (client, sink, email) = signed_in(&env, "profile");
    assert!(client.is_signed_in());
    assert_eq!(
        sink.stored_count(),
        1,
        "the sign-in's refresh token is stored"
    );
    assert_eq!(profile_email(&client).expect("profile"), email);
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn totp_login() {
    let env = support::e2e_env();
    let (client, _sink, email) = signed_in(&env, "totp");
    let secret = support::enable_totp(&client, &email, PASSWORD).expect("enable 2FA");

    let (client, sink) = support::new_client(&env);
    let pending = match client.login(&email, PASSWORD).expect("password step") {
        LoginOutcome::SecondFactorRequired(pending) => pending,
        other => panic!("expected a second factor, got {other:?}"),
    };
    assert!(!client.is_signed_in());
    assert_eq!(sink.stored_count(), 0);

    // A wrong code first (one no step the server accepts would produce): the pending login
    // comes back, and the right code then needs no new password step.
    let accepted: Vec<String> = (-2..=2)
        .map(|offset| support::totp_at_step_offset(&secret, offset))
        .collect();
    let wrong = (0..1_000_000)
        .map(|n| format!("{n:06}"))
        .find(|c| !accepted.contains(c))
        .expect("a wrong code");
    let pending = match client
        .login_second_factor(pending, &wrong)
        .expect("wrong code")
    {
        LoginOutcome::SecondFactorRejected(pending) => pending,
        other => panic!("expected the code to be rejected, got {other:?}"),
    };
    assert!(!client.is_signed_in());

    let code = support::totp_now(&secret);
    // The way a user might type it.
    let typed = format!("{} {}", &code[..3], &code[3..]);
    match client
        .login_second_factor(pending, &typed)
        .expect("second factor")
    {
        LoginOutcome::SignedIn(user) => {
            assert_eq!(user.email, email);
            assert!(user.two_factor_enabled);
        }
        other => panic!("not signed in: {other:?}"),
    }
    assert_eq!(sink.stored_count(), 1);
    assert_eq!(profile_email(&client).expect("profile"), email);
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn wrong_password_is_invalid_credentials() {
    let env = support::e2e_env();
    let email = support::unique_email("wrong");
    support::register_and_verify(&support::transport(&env), &env, &email, PASSWORD)
        .expect("register");
    let (client, sink) = support::new_client(&env);
    assert_eq!(
        client.login(&email, "not the password").unwrap_err(),
        ApiError::Unauthorized(AuthFailure::InvalidCredentials)
    );
    assert!(!client.is_signed_in());
    assert_eq!(sink.stored_count(), 0);

    // An unknown account answers the same.
    assert_eq!(
        client
            .login(&support::unique_email("nobody"), PASSWORD)
            .unwrap_err(),
        ApiError::Unauthorized(AuthFailure::InvalidCredentials)
    );
}

/// The backend rotates the refresh token on every use. Replaying a consumed one within 30 s
/// returns a fresh pair (a benign concurrent refresh); after 30 s it revokes the device's
/// whole token family (`AuthenticationManager.refreshToken`). That grace needs a 30 s
/// wall-clock wait or a server clock the test does not control, so it is not exercised here:
/// this covers the rotation, the new token working, and the client using the newest.
#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn refresh_rotates_and_new_token_works() {
    let env = support::e2e_env();
    let (_client, sink, email) = signed_in(&env, "refresh");
    let first = sink.latest().expect("stored at sign-in");
    let first_text = first.expose().to_owned();

    // A resumed client refreshes on its first call and stores the rotated token.
    let (resumed, resumed_sink) = support::resumed_client(&env, first);
    assert_eq!(profile_email(&resumed).expect("profile"), email);
    let second = resumed_sink.latest().expect("rotated token stored");
    assert_ne!(second.expose(), first_text, "the refresh token rotates");
    assert_eq!(resumed_sink.stored_count(), 1);
    // The access token from that refresh is reused, not refreshed again.
    assert_eq!(profile_email(&resumed).expect("profile again"), email);
    assert_eq!(resumed_sink.stored_count(), 1);

    // The newest token works, and rotates again.
    let second_text = second.expose().to_owned();
    let (newest, newest_sink) = support::resumed_client(&env, second);
    assert_eq!(profile_email(&newest).expect("profile"), email);
    let third = newest_sink.latest().expect("rotated again");
    assert_ne!(third.expose(), second_text);
    assert_ne!(third.expose(), first_text);
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn logout_then_request_ends_session() {
    let env = support::e2e_env();
    let (client, sink, _email) = signed_in(&env, "logout");
    let stored = sink.latest().expect("stored at sign-in");

    client.logout().expect("logout");
    assert!(!client.is_signed_in());
    assert_eq!(sink.clears(), 1);
    assert_eq!(
        client
            .send_authorized_for_tests(HttpRequest::new(Method::Get, "/api/auth/profile"))
            .unwrap_err(),
        ApiError::SessionEnded
    );

    // The server revoked the device's tokens: the refresh token the app had stored is dead.
    let (resumed, resumed_sink) = support::resumed_client(&env, stored);
    assert_eq!(profile_email(&resumed).unwrap_err(), ApiError::SessionEnded);
    assert!(!resumed.is_signed_in());
    assert_eq!(resumed_sink.clears(), 1);
}
