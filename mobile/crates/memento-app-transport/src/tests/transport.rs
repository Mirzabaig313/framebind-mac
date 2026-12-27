//! What crosses the channel for a request: the URL, the method, the headers, the kept names,
//! the body and the deadline; the token and deadline `TransportControl` switches; `Debug`.

use std::fs;
use std::path::Path;
use std::time::Duration;

use framebind_core::plugin::CancelToken;
use memento_core::api::{ApiError, HttpRequest, Method, NetworkError};
use zeroize::Zeroizing;

use super::{HANG_GUARD, HOST, Rig, base, error_of, get, reply};
use crate::USER_AGENT;

/// Text that must never appear in any `Debug` output.
const SECRET_HEADER: &str = "Bearer hidden-token";
const SECRET_BODY: &[u8] = b"{\"refreshToken\":\"hidden-refresh\"}";

/// A platform half that answers every call with a 200 and no kept value.
fn ok_rig(base_url: &str) -> Rig {
    let answer = Box::new(|_: u32, _: &[u8]| Ok(reply(200, None, None, b"{}")));
    Rig::new(base_url, CancelToken::new(), Some(answer))
}

/// A `POST` with a bearer header and a JSON body.
fn secret_post(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Post, path)
        .with_header("Authorization", Zeroizing::new(SECRET_HEADER.to_owned()))
        .with_json_body(Zeroizing::new(SECRET_BODY.to_vec()))
}

#[test]
fn a_request_crosses_with_every_part() {
    let rig = ok_rig(&base());
    rig.send(secret_post("/api/auth/refresh?x=1"))
        .expect("a response");
    let (calls, cancels) = rig.take_calls();
    assert_eq!((calls.len(), cancels), (1, 0));
    let sent = &calls[0];
    assert_eq!((sent.host.as_str(), sent.port), (HOST, 443));
    assert_eq!(sent.method, 1, "POST");
    assert_eq!(sent.path, "/api/auth/refresh?x=1");
    assert_eq!(sent.header("Authorization"), Some(SECRET_HEADER));
    assert_eq!(sent.header("Content-Type"), Some("application/json"));
    assert_eq!(sent.kept, ["Retry-After", "Idempotent-Replayed"]);
    assert_eq!(sent.body.as_deref(), Some(SECRET_BODY));
    assert_eq!(sent.deadline_ms, 30_000, "the session's deadline");
}

#[test]
fn each_method_crosses_as_its_byte() {
    let rig = ok_rig(&base());
    let methods = [
        Method::Get,
        Method::Post,
        Method::Put,
        Method::Patch,
        Method::Delete,
    ];
    for method in methods {
        rig.send(HttpRequest::new(method, "/api/notes"))
            .expect("a response");
    }
    let (calls, _) = rig.take_calls();
    let bytes: Vec<u8> = calls.iter().map(|sent| sent.method).collect();
    assert_eq!(bytes, [0, 1, 2, 3, 4]);
    assert!(calls.iter().all(|sent| sent.body.is_none()));
}

#[test]
fn the_base_prefix_and_port_are_kept() {
    let rig = ok_rig("https://API.example.com/v2/");
    rig.send(get("/api/notes")).expect("a response");
    let (calls, _) = rig.take_calls();
    assert_eq!(calls[0].host, HOST);
    assert_eq!(calls[0].path, "/v2/api/notes");
    // A port no allowed entry names is the plugin's refusal.
    let rig = ok_rig("https://api.example.com:8443");
    assert_eq!(
        error_of(rig.send(get("/api/notes"))),
        ApiError::InvalidInput("request")
    );
    assert_eq!(rig.take_calls().0.len(), 0);
}

#[test]
fn an_upper_case_scheme_still_crosses() {
    let rig = ok_rig("HTTPS://api.example.com");
    rig.send(get("/api/notes")).expect("a response");
    assert_eq!(rig.take_calls().0.len(), 1);
}

#[test]
fn a_bad_path_is_refused_before_the_join() {
    let rig = ok_rig("https://api.example.com/v2");
    let paths = [
        "//evil.example/x",
        "api/notes",
        "",
        "/a b",
        "/a#b",
        "/a\\b",
        "/a\nb",
        "/é",
    ];
    for path in paths {
        assert_eq!(
            error_of(rig.send(get(path))),
            ApiError::InvalidInput("path"),
            "{path:?}"
        );
    }
    assert_eq!(rig.take_calls().0.len(), 0, "nothing is sent");
}

#[test]
fn user_agent_is_the_app_version() {
    let rig = ok_rig(&base());
    rig.send(get("/api/notes")).expect("a response");
    let expected = format!("Memento/android/{}", env!("CARGO_PKG_VERSION"));
    assert_eq!(USER_AGENT, expected);
    assert_eq!(
        rig.take_calls().0[0].header("User-Agent"),
        Some(expected.as_str())
    );
    // This crate's version is the app's: both take the workspace's.
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for name in ["memento-app-transport", "memento-app"] {
        let path = crates.join(name).join("Cargo.toml");
        let manifest = fs::read_to_string(&path).expect("the manifest");
        assert!(manifest.contains("\nversion.workspace = true\n"), "{name}");
    }
}

#[test]
fn use_token_switches_later_calls_only() {
    let first = CancelToken::new();
    let rig = Rig::new(&base(), first.clone(), None);
    let announced = rig.announce();
    let parked = rig.send_on_worker(get("/api/first"));
    announced
        .recv_timeout(HANG_GUARD)
        .expect("the first call is handed over");
    let second = CancelToken::new();
    rig.control
        .use_token(second.clone(), Duration::from_secs(10));
    // The parked call keeps the token it was sent with.
    first.cancel();
    let parked = parked
        .recv_timeout(HANG_GUARD)
        .expect("the first call ends");
    assert_eq!(error_of(parked), ApiError::Network(NetworkError::Cancelled));
    rig.native
        .answer("framebind.https", |_, _| Ok(reply(204, None, None, b"")));
    let later = rig
        .send(get("/api/second"))
        .expect("a later call uses the new token");
    assert_eq!(later.status, 204);
    let (calls, cancels) = rig.take_calls();
    let deadlines: Vec<u32> = calls.iter().map(|sent| sent.deadline_ms).collect();
    assert_eq!(deadlines, [30_000, 10_000]);
    assert_eq!(cancels, 1, "only the parked call is cancelled");
    second.cancel();
    let after = rig.send(get("/api/third"));
    assert_eq!(error_of(after), ApiError::Network(NetworkError::Cancelled));
    assert_eq!(rig.take_calls().0.len(), 0);
}

#[test]
fn transport_and_control_are_send_and_sync() {
    // A session's worker owns the transport while the UI thread holds the control.
    fn send_sync<T: Send + Sync>() {}
    send_sync::<crate::PluginTransport>();
    send_sync::<crate::TransportControl>();
}

#[test]
fn debug_shows_no_request() {
    let rig = ok_rig("https://api.example.com/hidden-prefix");
    rig.send(secret_post("/api/hidden-path"))
        .expect("a response");
    let shown = format!("{:?} {:?}", rig.transport, rig.control);
    for secret in ["hidden", "Bearer", HOST, "refresh"] {
        assert!(!shown.contains(secret), "{secret}: {shown}");
    }
    assert!(shown.contains("framebind.https"), "{shown}");
}
