//! New-device approval against a real local backend (protocol doc §3): a test-only first
//! device (`support::Approver`, `web-<uuid>`) sets up the account key and approves or rejects,
//! and an Android client asks for approval and opens its grant. Ignored unless
//! `mobile/scripts/e2e-local.sh` runs them (except the timestamp helper's own check).
//!
//! The grant's real 15-minute expiry is not waited for (no sleeps in tests). An approval
//! without a grant is reached here through the account's first device, which the server
//! enrolls with none; `GrantExpired` itself is covered by the unit tests in `src/api/devices.rs`
//! (`approved_without_grant_is_grant_expired`).

mod support;

use std::time::{Duration, UNIX_EPOCH};

use memento_core::api::{
    AccountKeyState, ApiClient, ApiError, ApprovalRequest, ApprovalStatus, ConflictReason,
    ForbiddenReason, HttpRequest, LoginOutcome, Method,
};
use memento_core::crypto::{AccountKey, DeviceIdentity};
use support::Approver;

const PASSWORD: &str = "e2e correct horse battery staple";

/// A verified account, and its first device signed in with the account key set up.
fn initialized_account(env: &support::E2eEnv, tag: &str) -> (Approver, String) {
    let email = support::unique_email(tag);
    support::register_and_verify(&support::transport(env), env, &email, PASSWORD)
        .expect("register");
    let approver = Approver::sign_in(env, &email, PASSWORD);
    approver.initialize().expect("initialize the account key");
    (approver, email)
}

/// A new Android device signed in to `email`, and its device id.
fn android(env: &support::E2eEnv, email: &str) -> (ApiClient, String) {
    let config = support::config(env);
    let device_id = config.device().device_id().to_owned();
    let client = ApiClient::new(
        config,
        Box::new(support::transport(env)),
        Box::new(support::TestSink::default()),
    );
    match client.login(email, PASSWORD).expect("android login") {
        LoginOutcome::SignedIn(_) => (client, device_id),
        other => panic!("android not signed in: {other:?}"),
    }
}

/// `GET /api/notes`: the device-gated data route.
fn list_notes(client: &ApiClient) -> Result<u16, ApiError> {
    let resp = client.send_authorized_for_tests(HttpRequest::new(Method::Get, "/api/notes"))?;
    if resp.is_success() {
        Ok(resp.status)
    } else {
        Err(ApiError::from_response(&resp))
    }
}

/// Requests approval and returns the request's verification code.
fn request(client: &ApiClient, identity: &DeviceIdentity, force_reissue: bool) -> (String, String) {
    match client
        .request_approval(identity, force_reissue)
        .expect("request approval")
    {
        ApprovalRequest::Pending {
            request_id,
            verification_code,
            expires_at,
        } => {
            assert!(expires_at.ends_with('Z'), "{expires_at}");
            (request_id, verification_code)
        }
        other => panic!("expected a pending request, got {other:?}"),
    }
}

fn approved_key(client: &ApiClient, identity: &DeviceIdentity) -> AccountKey {
    match client.approval_status(identity).expect("approval status") {
        ApprovalStatus::Approved(key) => key,
        other => panic!("expected approved, got {other:?}"),
    }
}

#[test]
fn iso_millis_matches_to_iso_string() {
    assert_eq!(support::iso_millis(UNIX_EPOCH), "1970-01-01T00:00:00.000Z");
    assert_eq!(
        support::iso_millis(UNIX_EPOCH + Duration::from_secs(951_782_400)),
        "2000-02-29T00:00:00.000Z"
    );
    assert_eq!(
        support::iso_millis(UNIX_EPOCH + Duration::from_millis(1_762_771_500_123)),
        "2025-11-10T10:45:00.123Z"
    );
    assert_eq!(
        support::iso_millis(UNIX_EPOCH + Duration::from_millis(4_107_542_399_999)),
        "2100-02-28T23:59:59.999Z"
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn full_approval_flow() {
    let env = support::e2e_env();
    // 1. The first device sets up the account key.
    let (approver, email) = initialized_account(&env, "approve");

    // 2. Android signs in; the data routes wait for approval.
    let (client, device_id) = android(&env, &email);
    assert_eq!(
        list_notes(&client),
        Err(ApiError::Forbidden(ForbiddenReason::DeviceApprovalRequired))
    );
    assert_eq!(
        client.account_key_state().expect("account key state"),
        AccountKeyState::Active {
            signing_public_key: approver.signing_public_key()
        }
    );
    let identity = DeviceIdentity::generate();
    assert!(matches!(
        client.approval_status(&identity).expect("status"),
        ApprovalStatus::Unknown
    ));

    // 3. Android asks for approval; asking again while it is live gives the same request.
    let (request_id, code) = request(&client, &identity, false);
    let (again, _) = request(&client, &identity, false);
    assert_eq!(again, request_id);
    match client.approval_status(&identity).expect("status") {
        ApprovalStatus::Pending { verification_code } => assert_eq!(verification_code, code),
        other => panic!("expected pending, got {other:?}"),
    }

    // 4. The approver sees the same code, and approves.
    let pending = approver.pending_for(&device_id);
    assert_eq!(pending.request_id, request_id);
    assert_eq!(pending.verification_code, code);
    approver.approve(&pending).expect("approve");

    // 5. Android opens the grant: the approver's key.
    let key = approved_key(&client, &identity);
    assert_eq!(key.expose_bytes(), approver.account_key().expose_bytes());
    assert_eq!(
        client.request_approval(&identity, false),
        Ok(ApprovalRequest::AlreadyApproved)
    );

    // 6. The data routes now answer.
    assert_eq!(list_notes(&client), Ok(200));
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn rejected_device() {
    let env = support::e2e_env();
    let (approver, email) = initialized_account(&env, "reject");
    let (client, device_id) = android(&env, &email);
    let identity = DeviceIdentity::generate();
    let (request_id, _) = request(&client, &identity, false);

    let pending = approver.pending_for(&device_id);
    assert_eq!(pending.request_id, request_id);
    approver.reject(&pending).expect("reject");

    assert!(matches!(
        client.approval_status(&identity).expect("status"),
        ApprovalStatus::Rejected
    ));
    assert_eq!(
        list_notes(&client),
        Err(ApiError::Forbidden(ForbiddenReason::DeviceApprovalRequired))
    );
    // The rejected request is gone from the approver's list.
    assert!(
        approver
            .pending()
            .expect("pending")
            .iter()
            .all(|d| d.request_id != request_id)
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn force_reissue_after_grant_expiry() {
    let env = support::e2e_env();
    let (approver, email) = initialized_account(&env, "reissue");

    // The server's "approved, no grant" answer, as a device whose grant expired gets it: the
    // first device was enrolled without one.
    assert!(matches!(
        approver
            .client
            .approval_status(approver.identity())
            .expect("status"),
        ApprovalStatus::GrantExpired
    ));

    // Android approved once, then asks again with `forceReissue`, as it does after
    // `GrantExpired`: a new request that takes the approval back until it is approved again.
    let (client, device_id) = android(&env, &email);
    let identity = DeviceIdentity::generate();
    let (first_request, code) = request(&client, &identity, false);
    approver
        .approve(&approver.pending_for(&device_id))
        .expect("approve");
    approved_key(&client, &identity);

    let (second_request, second_code) = request(&client, &identity, true);
    assert_ne!(second_request, first_request);
    assert_eq!(second_code, code, "same identity, same code");
    assert!(matches!(
        client.approval_status(&identity).expect("status"),
        ApprovalStatus::Pending { .. }
    ));
    assert_eq!(
        list_notes(&client),
        Err(ApiError::Forbidden(ForbiddenReason::DeviceApprovalRequired))
    );

    let pending = approver.pending_for(&device_id);
    assert_eq!(pending.request_id, second_request);
    approver.approve(&pending).expect("approve again");
    let key = approved_key(&client, &identity);
    assert_eq!(key.expose_bytes(), approver.account_key().expose_bytes());
    assert_eq!(list_notes(&client), Ok(200));
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn uninitialized_account_cannot_request() {
    let env = support::e2e_env();
    let email = support::unique_email("uninit");
    support::register_and_verify(&support::transport(&env), &env, &email, PASSWORD)
        .expect("register");
    let (client, _) = android(&env, &email);
    assert_eq!(
        client.account_key_state(),
        Ok(AccountKeyState::Uninitialized)
    );
    assert_eq!(
        client.request_approval(&DeviceIdentity::generate(), false),
        Err(ApiError::Conflict(ConflictReason::AccountKeyNotActive))
    );
}
