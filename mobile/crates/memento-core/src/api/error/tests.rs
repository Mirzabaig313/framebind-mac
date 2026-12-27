use super::*;
use zeroize::Zeroizing;

fn resp(status: u16, body: &str) -> HttpResponse {
    HttpResponse {
        status,
        retry_after: None,
        idempotent_replayed: false,
        body: Zeroizing::new(body.as_bytes().to_vec()),
    }
}

fn map(status: u16, body: &str) -> ApiError {
    ApiError::from_response(&resp(status, body))
}

#[test]
fn maps_device_approval_required() {
    assert_eq!(
        map(
            403,
            r#"{"error":"This device is waiting for approval","code":"DEVICE_APPROVAL_REQUIRED"}"#
        ),
        ApiError::Forbidden(ForbiddenReason::DeviceApprovalRequired)
    );
}

#[test]
fn maps_token_revoked_vs_expired() {
    assert_eq!(
        map(401, r#"{"error":"Token revoked"}"#),
        ApiError::Unauthorized(AuthFailure::TokenRevoked)
    );
    assert_eq!(
        map(401, r#"{"error":"Token expired"}"#),
        ApiError::Unauthorized(AuthFailure::TokenExpired)
    );
}

#[test]
fn maps_401_messages() {
    let cases = [
        ("Access token required", AuthFailure::TokenInvalid),
        ("Invalid token", AuthFailure::TokenInvalid),
        ("Invalid token - user not found", AuthFailure::TokenInvalid),
        ("Invalid credentials", AuthFailure::InvalidCredentials),
        (
            "Invalid two-factor authentication code",
            AuthFailure::InvalidTwoFactorCode,
        ),
        (
            "Email not verified. Please check your inbox for the verification link.",
            AuthFailure::EmailNotVerified,
        ),
        ("Invalid refresh token", AuthFailure::InvalidRefreshToken),
        ("Something else", AuthFailure::Other),
        // Exact messages only: a near miss is not a revocation.
        ("Token revoked!", AuthFailure::Other),
    ];
    for (message, expected) in cases {
        let body = format!(r#"{{"error":"{message}"}}"#);
        assert_eq!(
            map(401, &body),
            ApiError::Unauthorized(expected),
            "{message}"
        );
    }
    assert_eq!(map(401, ""), ApiError::Unauthorized(AuthFailure::Other));
}

#[test]
fn maps_text_429_with_retry_after() {
    let mut r = resp(429, "Too many requests, please try again later.");
    r.retry_after = Some(Duration::from_secs(42));
    assert_eq!(
        ApiError::from_response(&r),
        ApiError::RateLimited {
            retry_after: Some(Duration::from_secs(42))
        }
    );
    assert_eq!(
        map(429, "<html>slow down</html>"),
        ApiError::RateLimited { retry_after: None }
    );
    // The JSON limiters and the account-wide re-auth cap map the same way.
    assert_eq!(
        map(
            429,
            r#"{"error":"Too many login attempts, please try again later","retryAfter":900}"#
        ),
        ApiError::RateLimited { retry_after: None }
    );
    assert_eq!(
        map(429, r#"{"error":"x","code":"REAUTH_GUESS_CAP"}"#),
        ApiError::RateLimited { retry_after: None }
    );
}

#[test]
fn maps_password_service_busy() {
    let mut r = resp(
        503,
        r#"{"error":"Password service busy","code":"PASSWORD_SERVICE_BUSY"}"#,
    );
    r.retry_after = Some(Duration::from_secs(2));
    assert_eq!(
        ApiError::from_response(&r),
        ApiError::ServiceBusy {
            retry_after: Some(Duration::from_secs(2))
        }
    );
    assert_eq!(
        map(503, r#"{"error":"Service temporarily unavailable"}"#),
        ApiError::ServiceBusy { retry_after: None }
    );
}

#[test]
fn maps_conflict_codes() {
    let cases = [
        ("SESSION_CHANGED", ConflictReason::SessionChanged),
        (
            "IDEMPOTENCY_IN_PROGRESS",
            ConflictReason::IdempotencyInProgress,
        ),
        (
            "DEVICE_IDENTITY_CHANGED",
            ConflictReason::DeviceIdentityChanged,
        ),
        (
            "DEVICE_REQUEST_PENDING",
            ConflictReason::DeviceRequestPending,
        ),
        (
            "ACCOUNT_KEY_NOT_ACTIVE",
            ConflictReason::AccountKeyNotActive,
        ),
        ("VERSION_CONFLICT", ConflictReason::VersionConflict),
    ];
    for (code, expected) in cases {
        let body = format!(r#"{{"error":"x","code":"{code}","current":{{"_id":"1"}}}}"#);
        assert_eq!(map(409, &body), ApiError::Conflict(expected), "{code}");
    }
    assert_eq!(
        map(409, r#"{"error":"Account key is not active"}"#),
        ApiError::Conflict(ConflictReason::AccountKeyNotActive)
    );
    assert_eq!(
        map(409, r#"{"error":"Device request changed; retry"}"#),
        ApiError::Conflict(ConflictReason::Other)
    );
}

#[test]
fn maps_forbidden_messages() {
    let cases = [
        (
            r#"{"error":"Email verification required"}"#,
            ForbiddenReason::EmailVerificationRequired,
        ),
        (
            r#"{"error":"This device has been revoked","code":"DEVICE_REVOKED"}"#,
            ForbiddenReason::DeviceRevoked,
        ),
        (
            r#"{"error":"This device has been revoked"}"#,
            ForbiddenReason::DeviceRevoked,
        ),
        (
            r#"{"error":"Device identity does not match"}"#,
            ForbiddenReason::DeviceIdentityMismatch,
        ),
        (
            r#"{"error":"Authorized device required"}"#,
            ForbiddenReason::Other,
        ),
    ];
    for (body, expected) in cases {
        assert_eq!(map(403, body), ApiError::Forbidden(expected), "{body}");
    }
}

#[test]
fn maps_validation_details_paths_only() {
    let body = r#"{"error":"Validation failed","details":[
        {"type":"field","msg":"Invalid value","path":"email","location":"body","value":"a@b"},
        {"type":"field","msg":"Invalid value","path":"authHash","location":"body"},
        {"type":"field","msg":"no path"},
        {"type":"field","path":12}
    ]}"#;
    let err = map(400, body);
    assert_eq!(
        err,
        ApiError::Validation {
            fields: vec!["email".to_owned(), "authHash".to_owned()]
        }
    );
    let debug = format!("{err:?}");
    assert!(
        !debug.contains("Invalid value") && !debug.contains("a@b"),
        "{debug}"
    );

    // A 400 without details (a body parse error) is still a validation failure.
    assert_eq!(
        map(400, r#"{"error":"Unexpected token"}"#),
        ApiError::Validation { fields: vec![] }
    );
    // At most MAX_FIELDS paths are kept.
    let many: Vec<String> = (0..100).map(|i| format!(r#"{{"path":"f{i}"}}"#)).collect();
    let body = format!(
        r#"{{"error":"Validation failed","details":[{}]}}"#,
        many.join(",")
    );
    let ApiError::Validation { fields } = map(400, &body) else {
        panic!("not validation");
    };
    assert_eq!(fields.len(), MAX_FIELDS);
    assert_eq!(fields[0], "f0");
}

#[test]
fn keeps_only_path_shaped_fields() {
    let long = "x".repeat(MAX_PATH_LEN + 1);
    let max = "y".repeat(MAX_PATH_LEN);
    let body = format!(
        r#"{{"error":"Validation failed","details":[
            {{"path":"items[0].title"}},
            {{"path":"meta.tag-name_2"}},
            {{"path":""}},
            {{"path":"{long}"}},
            {{"path":"{max}"}},
            {{"path":"a b"}},
            {{"path":"user@example.com"}},
            {{"path":"<script>"}},
            {{"path":"caf\u00e9"}}
        ]}}"#
    );
    assert_eq!(
        map(400, &body),
        ApiError::Validation {
            fields: vec![
                "items[0].title".to_owned(),
                "meta.tag-name_2".to_owned(),
                max
            ]
        }
    );
}

#[test]
fn malformed_details_never_hide_the_code() {
    for details in [
        r#""x""#,
        "null",
        "7",
        r#"{"path":"email"}"#,
        r#"["x", 1, null, [1], {"path":{"a":1}}]"#,
    ] {
        let body = format!(r#"{{"error":"x","code":"VERSION_CONFLICT","details":{details}}}"#);
        assert_eq!(
            map(409, &body),
            ApiError::Conflict(ConflictReason::VersionConflict),
            "{details}"
        );
        // The same details on a 400 without a code: a validation error with no fields.
        let body = format!(r#"{{"error":"Validation failed","details":{details}}}"#);
        assert_eq!(
            map(400, &body),
            ApiError::Validation { fields: vec![] },
            "{details}"
        );
    }
    // Good entries next to bad ones are still kept.
    assert_eq!(
        map(
            400,
            r#"{"details":["x", {"path":"email"}, 3, {"msg":"m","path":"authHash"}]}"#
        ),
        ApiError::Validation {
            fields: vec!["email".to_owned(), "authHash".to_owned()]
        }
    );
}

#[test]
fn maps_duplicate_url_existing_id() {
    assert_eq!(
        map(
            400,
            r#"{"error":"Link with this URL already exists","existingId":"65f0a1b2c3d4e5f6a7b8c9d0"}"#
        ),
        ApiError::DuplicateUrl {
            existing_id: Some("65f0a1b2c3d4e5f6a7b8c9d0".to_owned())
        }
    );
    // An id that does not look like one is dropped, not passed on.
    assert_eq!(
        map(
            400,
            r#"{"error":"Link with this URL already exists","existingId":"<script>"}"#
        ),
        ApiError::DuplicateUrl { existing_id: None }
    );
}

#[test]
fn maps_plaintext_password_refused_with_its_code() {
    assert_eq!(
        map(
            400,
            r#"{"error":"Send authHash, not a password","code":"PLAINTEXT_PASSWORD_REFUSED"}"#
        ),
        ApiError::Server {
            status: 400,
            code: Some("PLAINTEXT_PASSWORD_REFUSED".to_owned())
        }
    );
}

#[test]
fn maps_not_found_and_idempotency_key_reuse() {
    assert_eq!(
        map(404, r#"{"error":"Route not found","path":"/api/x"}"#),
        ApiError::NotFound(NotFoundReason::Other)
    );
    for message in [
        "Note not found",
        "Vault item not found",
        "AI prompt not found",
        "Link not found",
    ] {
        let body = format!(r#"{{"error":"{message}"}}"#);
        assert_eq!(
            map(404, &body),
            ApiError::NotFound(NotFoundReason::Item),
            "{message}"
        );
    }
    assert_eq!(
        map(404, r#"{"error":"Folder not found"}"#),
        ApiError::NotFound(NotFoundReason::Folder)
    );
    for body in [
        "",
        "<html>Not Found</html>",
        r#"{"error":"Folder not found!"}"#,
        r#"{"error":"not found"}"#,
        r#"{"error":"Item 7 not found"}"#,
        r#"{"error":"x","code":"NOT_FOUND"}"#,
    ] {
        assert_eq!(
            map(404, body),
            ApiError::NotFound(NotFoundReason::Other),
            "{body}"
        );
    }
    assert_eq!(
        map(
            422,
            r#"{"error":"Idempotency-Key was already used for a different request"}"#
        ),
        ApiError::Server {
            status: 422,
            code: None
        }
    );
}

#[test]
fn unknown_5xx_is_server() {
    assert_eq!(
        map(500, r#"{"error":"Internal server error"}"#),
        ApiError::Server {
            status: 500,
            code: None
        }
    );
    assert_eq!(
        map(500, r#"{"error":"x","code":"RESET_EXECUTING"}"#),
        ApiError::Server {
            status: 500,
            code: Some("RESET_EXECUTING".to_owned())
        }
    );
    assert_eq!(
        map(502, "<html>Bad gateway</html>"),
        ApiError::Server {
            status: 502,
            code: None
        }
    );
    // A code that is not code-shaped (server data, not a constant) is not kept.
    assert_eq!(
        map(500, r#"{"error":"x","code":"user@example.com"}"#),
        ApiError::Server {
            status: 500,
            code: None
        }
    );
    assert_eq!(
        map(500, r#"{"error":"x","code":7}"#),
        ApiError::Server {
            status: 500,
            code: None
        }
    );
    // A redirect is not followed and is an error too.
    assert_eq!(
        map(302, ""),
        ApiError::Server {
            status: 302,
            code: None
        }
    );
}

#[test]
fn display_has_no_server_data() {
    let errors = [
        map(
            400,
            r#"{"error":"Validation failed","details":[{"path":"secretField"}]}"#,
        ),
        map(400, r#"{"error":"dup","existingId":"secretid"}"#),
        map(500, r#"{"error":"secret message","code":"SECRET_CODE"}"#),
        map(401, r#"{"error":"Token revoked"}"#),
    ];
    for err in errors {
        let text = err.to_string();
        assert!(!text.to_lowercase().contains("secret"), "{text}");
        assert!(!text.is_empty());
    }
}

#[test]
fn cancelled_has_fixed_text() {
    assert_eq!(
        ApiError::Network(NetworkError::Cancelled).to_string(),
        "the request was cancelled"
    );
}
