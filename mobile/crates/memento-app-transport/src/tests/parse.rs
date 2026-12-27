//! The adapter's strict parse of the two kept response headers, `Retry-After` and
//! `Idempotent-Replayed`, through a reply of the platform half.

use std::time::Duration;

use memento_core::api::{ApiError, HttpResponse, NetworkError};

use super::{Rig, get, reply};

/// What memento-core gets for a 429 whose kept headers hold `retry_after` and `replayed`.
fn answer_with(
    retry_after: Option<&str>,
    replayed: Option<&str>,
) -> Result<HttpResponse, ApiError> {
    let reply = reply(429, retry_after, replayed, b"{}");
    Rig::answering(move |_, _| Ok(reply.clone())).send(get("/api/notes"))
}

/// The parsed `Retry-After` of a reply that carries `value`.
fn retry_after(value: &str) -> Option<Duration> {
    answer_with(Some(value), None)
        .expect("a response")
        .retry_after
}

/// The parsed `Idempotent-Replayed` of a reply that carries `value`.
fn replayed(value: Option<&str>) -> bool {
    answer_with(None, value)
        .expect("a response")
        .idempotent_replayed
}

#[test]
fn retry_after_in_seconds_is_kept() {
    assert_eq!(retry_after("5"), Some(Duration::from_secs(5)));
    assert_eq!(retry_after("0"), Some(Duration::ZERO));
    assert_eq!(retry_after("0000000007"), Some(Duration::from_secs(7)));
}

#[test]
fn retry_after_of_one_day_is_kept() {
    assert_eq!(retry_after("86400"), Some(Duration::from_secs(86_400)));
}

#[test]
fn retry_after_over_one_day_is_refused() {
    assert_eq!(
        answer_with(Some("86401"), None).map(drop),
        Err(ApiError::Network(NetworkError::Io))
    );
    assert_eq!(
        answer_with(Some("9999999999"), None).map(drop),
        Err(ApiError::Network(NetworkError::Io))
    );
}

#[test]
fn retry_after_as_http_date_is_none() {
    assert_eq!(retry_after("Wed, 21 Oct 2026 07:28:00 GMT"), None);
}

#[test]
fn retry_after_of_eleven_digits_is_none() {
    assert_eq!(retry_after("00000000005"), None);
    assert_eq!(retry_after("12345678901"), None);
}

#[test]
fn retry_after_in_any_other_form_is_none() {
    for value in ["", " 5", "5 ", "+5", "-5", "5.0", "\t5", "0x10"] {
        assert_eq!(retry_after(value), None, "{value:?}");
    }
    assert_eq!(
        answer_with(None, None).expect("a response").retry_after,
        None
    );
}

#[test]
fn idempotent_replayed_only_for_exactly_true() {
    assert!(replayed(Some("true")));
    for value in ["TRUE", "True", " true", "true ", "1", "yes", ""] {
        assert!(!replayed(Some(value)), "{value:?}");
    }
    assert!(!replayed(None));
}
