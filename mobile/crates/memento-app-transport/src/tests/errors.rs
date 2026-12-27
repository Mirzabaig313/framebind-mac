//! Every row of the adapter's mapping: what the channel or the platform half answers, through
//! `HttpsError`, to what memento-core gets.

use framebind_core::plugin::{CancelToken, PluginError};
use framebind_plugin_https::{HttpsError, RequestError};
use memento_core::api::{ApiError, HttpRequest, Method, NetworkError, Transport};
use zeroize::Zeroizing;

use super::{Rig, base, error_of, get, network, reply, without_platform_half};
use crate::map::to_api_error;

/// A platform half's error with `code` and a fixed message.
fn code(code: i32) -> PluginError {
    PluginError::Plugin {
        code,
        message: "a fixed message".to_owned(),
    }
}

/// What memento-core gets when the platform half answers every call with `error`.
fn through_send(error: impl Fn() -> PluginError + Send + Sync + 'static) -> ApiError {
    let rig = Rig::answering(move |_, _| Err(error()));
    error_of(rig.send(get("/api/notes")))
}

#[test]
fn a_reply_that_decodes_is_a_response() {
    let rig = Rig::answering(|_, _| Ok(reply(201, None, None, b"{\"ok\":true}")));
    let response = rig.send(get("/api/notes")).expect("a response");
    assert_eq!(response.status, 201);
    assert_eq!(response.retry_after, None);
    assert!(!response.idempotent_replayed);
    assert_eq!(response.body.as_slice(), b"{\"ok\":true}");
}

#[test]
fn a_reply_that_does_not_decode_is_io() {
    assert_eq!(
        error_of(Rig::answering(|_, _| Ok(vec![1])).send(get("/api/notes"))),
        network(NetworkError::Io)
    );
}

#[test]
fn a_refused_request_is_invalid_input() {
    let rig = Rig::answering(|_, _| Ok(reply(200, None, None, b"")));
    // `Host` is a framing header the plugin refuses before any I/O.
    let request = get("/api/notes").with_header("Host", Zeroizing::new(super::HOST.to_owned()));
    assert_eq!(
        error_of(rig.send(request)),
        ApiError::InvalidInput("request")
    );
    let (calls, _) = rig.take_calls();
    assert_eq!(calls.len(), 0, "a refused request sends nothing");
    assert_eq!(through_send(|| code(6)), ApiError::InvalidInput("request"));
}

#[test]
fn a_body_without_content_type_is_invalid_input() {
    let rig = Rig::answering(|_, _| Ok(reply(200, None, None, b"")));
    // Built by hand: `with_json_body` would add the `Content-Type`.
    let mut request = HttpRequest::new(Method::Post, "/api/notes");
    request.body = Some(Zeroizing::new(b"{}".to_vec()));
    assert_eq!(
        error_of(rig.send(request)),
        ApiError::InvalidInput("request")
    );
    assert_eq!(rig.take_calls().0.len(), 0, "nothing crosses the channel");
}

#[test]
fn connect_and_busy_are_connect() {
    assert_eq!(through_send(|| code(1)), network(NetworkError::Connect));
    assert_eq!(
        through_send(|| PluginError::Busy),
        network(NetworkError::Connect)
    );
}

#[test]
fn timeouts_are_timeout() {
    assert_eq!(through_send(|| code(2)), network(NetworkError::Timeout));
    assert_eq!(
        through_send(|| PluginError::TimedOut),
        network(NetworkError::Timeout)
    );
}

#[test]
fn tls_and_platform_stores_are_tls() {
    assert_eq!(through_send(|| code(3)), network(NetworkError::Tls));
    assert_eq!(through_send(|| code(7)), network(NetworkError::Tls));
}

#[test]
fn io_code_is_io() {
    assert_eq!(through_send(|| code(4)), network(NetworkError::Io));
}

#[test]
fn too_large_is_too_large() {
    assert_eq!(through_send(|| code(5)), network(NetworkError::TooLarge));
    assert_eq!(
        through_send(|| PluginError::TooLarge),
        network(NetworkError::TooLarge)
    );
}

#[test]
fn cancelled_and_host_gone_are_cancelled() {
    assert_eq!(
        through_send(|| PluginError::Cancelled),
        network(NetworkError::Cancelled)
    );
    assert_eq!(
        through_send(|| PluginError::HostGone),
        network(NetworkError::Cancelled)
    );
    // The session's token, cancelled before the call: nothing is sent.
    let token = CancelToken::new();
    token.cancel();
    let rig = Rig::new(&base(), token, None);
    assert_eq!(
        error_of(rig.send(get("/api/notes"))),
        network(NetworkError::Cancelled)
    );
    assert_eq!(rig.take_calls().0.len(), 0);
    // A closed bridge is the host gone.
    let rig = Rig::new(&base(), CancelToken::new(), None);
    rig.app.app().plugin_bridge().close();
    assert_eq!(
        error_of(rig.send(get("/api/notes"))),
        network(NetworkError::Cancelled)
    );
}

#[test]
fn a_missing_platform_half_is_io() {
    assert_eq!(
        through_send(|| PluginError::Missing),
        network(NetworkError::Io)
    );
    // An app with no native side at all.
    let (_app, transport) = without_platform_half();
    let result = std::thread::spawn(move || transport.send(get("/api/notes")))
        .join()
        .expect("the worker returns");
    assert_eq!(error_of(result), network(NetworkError::Io));
}

#[test]
fn version_mismatch_is_io() {
    assert_eq!(
        through_send(|| PluginError::UnknownMethod),
        network(NetworkError::Io)
    );
    assert_eq!(
        through_send(|| PluginError::BadMessage),
        network(NetworkError::Io)
    );
}

#[test]
fn any_other_code_is_io() {
    for n in [-1, 0, 8, i32::MAX] {
        assert_eq!(
            through_send(move || code(n)),
            network(NetworkError::Io),
            "code {n}"
        );
    }
}

#[test]
fn every_https_error_maps_as_the_table_says() {
    let rows = [
        (HttpsError::Malformed, network(NetworkError::Io)),
        (
            HttpsError::Refused(RequestError::Path),
            ApiError::InvalidInput("request"),
        ),
        (
            HttpsError::Refused(RequestError::PlatformHalf),
            ApiError::InvalidInput("request"),
        ),
        (HttpsError::Connect, network(NetworkError::Connect)),
        (HttpsError::Busy, network(NetworkError::Connect)),
        (HttpsError::Timeout, network(NetworkError::Timeout)),
        (HttpsError::Tls, network(NetworkError::Tls)),
        (HttpsError::PlatformStores, network(NetworkError::Tls)),
        (HttpsError::Io, network(NetworkError::Io)),
        (HttpsError::TooLarge, network(NetworkError::TooLarge)),
        (HttpsError::Cancelled, network(NetworkError::Cancelled)),
        (HttpsError::Closed, network(NetworkError::Cancelled)),
        (HttpsError::Unavailable, network(NetworkError::Io)),
        (HttpsError::Mismatch, network(NetworkError::Io)),
    ];
    for (error, expected) in rows {
        assert_eq!(to_api_error(error), expected, "{error:?}");
    }
}
