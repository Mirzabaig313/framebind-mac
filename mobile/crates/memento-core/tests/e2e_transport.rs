//! The ureq transport and the error mapping against a real local backend. Ignored unless
//! `mobile/scripts/e2e-local.sh` runs them.

mod support;

use memento_core::api::{ApiError, HttpRequest, Method, NotFoundReason, Transport};

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn health_is_ok() {
    let env = support::e2e_env();
    let transport = support::transport(&env);
    let resp = transport
        .send(HttpRequest::new(Method::Get, "/health"))
        .expect("GET /health");
    assert_eq!(resp.status, 200);
    let body: serde_json::Value = serde_json::from_slice(&resp.body).expect("JSON");
    assert_eq!(body["status"], "OK");
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn unknown_route_is_not_found() {
    let env = support::e2e_env();
    let transport = support::transport(&env);
    let resp = transport
        .send(HttpRequest::new(Method::Get, "/api/no-such-route"))
        .expect("GET");
    assert_eq!(resp.status, 404);
    assert_eq!(
        ApiError::from_response(&resp),
        ApiError::NotFound(NotFoundReason::Other)
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn login_validation_error_maps_to_validation() {
    let env = support::e2e_env();
    let transport = support::transport(&env);
    let req = HttpRequest::new(Method::Post, "/api/auth/login")
        .with_json_body(support::json(serde_json::json!({})));
    let resp = transport.send(req).expect("POST /api/auth/login");
    assert_eq!(resp.status, 400);
    let ApiError::Validation { fields } = ApiError::from_response(&resp) else {
        panic!(
            "not a validation error: {:?}",
            ApiError::from_response(&resp)
        );
    };
    for field in ["email", "authHash", "deviceId", "deviceName", "deviceType"] {
        assert!(
            fields.iter().any(|f| f == field),
            "{field} missing from {fields:?}"
        );
    }
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn dev_routes_answer_with_the_harness_secret() {
    let env = support::e2e_env();
    let transport = support::transport(&env);
    // The route is mounted and the secret accepted: an unknown user is 404 `User not found`,
    // not 403.
    assert_eq!(
        support::dev_verify_user(&transport, &env, "nobody@e2e.invalid"),
        Err(ApiError::NotFound(NotFoundReason::Item))
    );
}
