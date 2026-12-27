//! New-device approval (protocol doc §3): this device asks for the account key, the user
//! approves it on a device that has the key, and this device opens the sealed key it receives.
//!
//! ```text
//! account_key_state()     GET  /api/devices/authorization/account-key
//! request_approval(..)    POST /api/devices/authorization/request
//! approval_status(..)     GET  /api/devices/authorization/status/<deviceId>
//!                         GET  /api/devices/authorization/account-key   (approved, with a grant)
//! ```
//!
//! Approving another device (sealing and signing) is not part of v1: this module only opens
//! grants.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::client::{ApiClient, json_body};
use super::{ApiError, ConflictReason, HttpRequest, HttpResponse, Method};
use crate::crypto::encoding::b64url_decode_canonical;
use crate::crypto::{
    AccountKey, CryptoError, DeviceIdentity, fingerprint, open_sealed_account_key,
};

const BASE: &str = "/api/devices/authorization";
/// The only account-key version the protocol has (`ACCOUNT_KEY_VERSION`).
const ACCOUNT_KEY_VERSION: u64 = 1;
/// An Ed25519 public key.
const SIGNING_PUBLIC_KEY_BYTES: usize = 32;

/// Whether the account has an account key (`GET …/account-key`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccountKeyState {
    /// The account key exists: another device can approve this one.
    Active {
        /// The account's signing public key, canonical base64url (43 characters).
        signing_public_key: String,
    },
    /// No device has set up the account key yet. The app asks the user to finish setup on
    /// the website first (spec §6.1); Android never creates the account key.
    Uninitialized,
    /// An account from before account keys. The app asks the user to finish setup on the
    /// website (spec §6.1).
    LegacyUnknown,
}

/// The answer to [`ApiClient::request_approval`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalRequest {
    /// The request is waiting for another device. Show `verification_code` so the user can
    /// compare it with the one the approving device shows, then poll
    /// [`ApiClient::approval_status`].
    Pending {
        request_id: String,
        /// When the request lapses, as the server sent it (an ISO 8601 UTC timestamp, 15
        /// minutes after the request).
        expires_at: String,
        verification_code: String,
    },
    /// This device, with this identity, is approved already. Call
    /// [`ApiClient::approval_status`] for the key.
    AlreadyApproved,
}

/// Where this device's approval stands ([`ApiClient::approval_status`]).
#[non_exhaustive]
pub enum ApprovalStatus {
    /// Waiting for another device. Keep showing `verification_code`, and poll again.
    Pending { verification_code: String },
    /// Approved: the account key, opened from the grant and checked against the account's
    /// signing key. Keep it (sealed storage): the grant is only served for 15 minutes.
    Approved(AccountKey),
    /// Approved, but the server no longer serves the grant (15 minutes after the approval).
    /// Call [`ApiClient::request_approval`] with `force_reissue: true` and have it approved
    /// again.
    GrantExpired,
    /// The request was rejected on another device: sign out and forget this device's
    /// identity.
    Rejected,
    /// The server has no request for this device (or it lapsed): call
    /// [`ApiClient::request_approval`].
    Unknown,
}

/// Never prints the key.
impl fmt::Debug for ApprovalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending { verification_code } => f
                .debug_struct("Pending")
                .field("verification_code", verification_code)
                .finish(),
            Self::Approved(_) => f.write_str("Approved(<redacted>)"),
            Self::GrantExpired => f.write_str("GrantExpired"),
            Self::Rejected => f.write_str("Rejected"),
            Self::Unknown => f.write_str("Unknown"),
        }
    }
}

/// Why [`ApiClient::approval_status`] failed. Carries no key, grant or token.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApprovalError {
    /// The request failed, or the server's answers do not fit together. In particular,
    /// `Conflict(AccountKeyNotActive)`: `/status` said approved with a grant, but
    /// `/account-key` is not `active`, so there is no second signing key to check the grant
    /// against; the grant is not opened.
    Api(ApiError),
    /// The grant did not open to this account's key. `SigningKeyMismatch`: it opened, but the
    /// key inside does not derive the signing public key both `/status` and `/account-key`
    /// report (or one of them reported none); the key was wiped. `Decrypt`, `BadEncoding`,
    /// `BadLength`: not a grant sealed to this device. Never retry with the same grant.
    Crypto(CryptoError),
}

impl From<ApiError> for ApprovalError {
    fn from(err: ApiError) -> Self {
        Self::Api(err)
    }
}

impl From<CryptoError> for ApprovalError {
    fn from(err: CryptoError) -> Self {
        Self::Crypto(err)
    }
}

/// Fixed English, as the inner error's.
impl fmt::Display for ApprovalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(err) => err.fmt(f),
            Self::Crypto(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for ApprovalError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Api(err) => Some(err),
            Self::Crypto(err) => Some(err),
        }
    }
}

impl ApiClient {
    /// `GET /api/devices/authorization/account-key`. `active` needs version 1 and a canonical
    /// 32-byte signing key. Another version is [`ApiError::Unsupported`] (this client cannot
    /// use that account key: the app asks the user to update it); a missing version, a bad
    /// signing key or an unknown `state` is [`ApiError::Decode`].
    pub fn account_key_state(&self) -> Result<AccountKeyState, ApiError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Answer {
            state: String,
            #[serde(default)]
            version: Option<u64>,
            #[serde(default)]
            signing_public_key: Option<String>,
        }
        let resp = self.authorized(HttpRequest::new(Method::Get, format!("{BASE}/account-key")))?;
        let answer: Answer = parse(&resp)?;
        match answer.state.as_str() {
            "active" => match (answer.version, answer.signing_public_key) {
                (Some(version), _) if version != ACCOUNT_KEY_VERSION => Err(ApiError::Unsupported),
                (Some(ACCOUNT_KEY_VERSION), Some(signing_public_key))
                    if b64url_decode_canonical(&signing_public_key, SIGNING_PUBLIC_KEY_BYTES)
                        .is_ok() =>
                {
                    Ok(AccountKeyState::Active { signing_public_key })
                }
                _ => Err(ApiError::Decode),
            },
            "uninitialized" => Ok(AccountKeyState::Uninitialized),
            "legacy_unknown" => Ok(AccountKeyState::LegacyUnknown),
            _ => Err(ApiError::Decode),
        }
    }

    /// `POST /api/devices/authorization/request` for this device (`deviceId`, `deviceName`,
    /// `deviceType` and `platform` from [`DeviceInfo`](super::DeviceInfo)) with
    /// `identity`'s public key. `force_reissue` asks for a new request even when this device
    /// is approved or has a live one: use it after [`ApprovalStatus::GrantExpired`]. It takes
    /// back an approval this device had until it is approved again.
    ///
    /// Errors include `Conflict(AccountKeyNotActive)` (see [`account_key_state`]),
    /// `Conflict(DeviceIdentityChanged)` (approved with another identity),
    /// `Conflict(DeviceRequestPending)` (another sign-in holds this device's live request),
    /// `Forbidden(DeviceRevoked)` and `RateLimited` (10 live requests per account). An answer
    /// that is neither a pending request for key version 1 nor an approval is `Decode`.
    ///
    /// [`account_key_state`]: Self::account_key_state
    pub fn request_approval(
        &self,
        identity: &DeviceIdentity,
        force_reissue: bool,
    ) -> Result<ApprovalRequest, ApiError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            device_id: &'a str,
            device_name: &'a str,
            device_type: &'a str,
            public_key: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            platform: Option<&'a str>,
            force_reissue: bool,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Answer {
            status: String,
            #[serde(default)]
            request_id: Option<String>,
            #[serde(default)]
            account_key_version: Option<u64>,
            #[serde(default)]
            expires_at: Option<String>,
        }
        let device = self.config.device();
        let public_key = identity.public_key_wire();
        let body = json_body(&Body {
            device_id: device.device_id(),
            device_name: device.device_name(),
            device_type: device.device_type().as_str(),
            public_key: &public_key,
            platform: device.platform(),
            force_reissue,
        });
        let resp = self.authorized(
            HttpRequest::new(Method::Post, format!("{BASE}/request")).with_json_body(body),
        )?;
        let answer: Answer = parse(&resp)?;
        match answer.status.as_str() {
            "pending" => match (
                answer.request_id,
                answer.expires_at,
                answer.account_key_version,
            ) {
                (Some(request_id), Some(expires_at), Some(ACCOUNT_KEY_VERSION)) => {
                    Ok(ApprovalRequest::Pending {
                        request_id,
                        expires_at,
                        verification_code: fingerprint(identity.public_key()),
                    })
                }
                _ => Err(ApiError::Decode),
            },
            "approved" => Ok(ApprovalRequest::AlreadyApproved),
            _ => Err(ApiError::Decode),
        }
    }

    /// `GET /api/devices/authorization/status/<deviceId>`, and when it says approved with a
    /// grant, `GET …/account-key` too: the grant is opened with `identity` and the key is
    /// returned only if it derives the signing public key both answers report (the website's
    /// check). The approving device shows the user the same verification code as
    /// [`ApprovalStatus::Pending`] carries (the website's `listPending` and `DeviceAccess`).
    ///
    /// - `/account-key` not `active` → `Api(Conflict(AccountKeyNotActive))`, the grant is not
    ///   opened (never against one signing key alone);
    /// - approved with a grant and an `accountKeyVersion` other than 1, or `/account-key` at
    ///   another version → `Api(Unsupported)` (update the app); without one → `Api(Decode)`;
    /// - a signing key mismatch, or `/status` without a signing key →
    ///   `Crypto(SigningKeyMismatch)`, the key wiped;
    /// - an unknown `status` → `Api(Decode)`.
    pub fn approval_status(
        &self,
        identity: &DeviceIdentity,
    ) -> Result<ApprovalStatus, ApprovalError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Answer {
            status: String,
            #[serde(default)]
            sealed_account_key: Option<String>,
            #[serde(default)]
            account_key_version: Option<u64>,
            #[serde(default)]
            signing_public_key: Option<String>,
        }
        // The device id is `[A-Za-z0-9._:-]` only (`DeviceInfo::new`): safe in a path.
        let path = format!("{BASE}/status/{}", self.config.device().device_id());
        let resp = self.authorized(HttpRequest::new(Method::Get, path))?;
        let answer: Answer = parse(&resp)?;
        match answer.status.as_str() {
            "pending" => Ok(ApprovalStatus::Pending {
                verification_code: fingerprint(identity.public_key()),
            }),
            "rejected" => Ok(ApprovalStatus::Rejected),
            "unknown" => Ok(ApprovalStatus::Unknown),
            "approved" => {
                // Absent, `null` or empty: the grant lapsed (the website's `!sealedAccountKey`).
                let Some(grant) = answer.sealed_account_key.filter(|g| !g.is_empty()) else {
                    return Ok(ApprovalStatus::GrantExpired);
                };
                match answer.account_key_version {
                    Some(ACCOUNT_KEY_VERSION) => {}
                    Some(_) => return Err(ApiError::Unsupported.into()),
                    None => return Err(ApiError::Decode.into()),
                }
                let AccountKeyState::Active {
                    signing_public_key: account_signing_pk,
                } = self.account_key_state()?
                else {
                    return Err(ApiError::Conflict(ConflictReason::AccountKeyNotActive).into());
                };
                // No signing key from `/status` matches no key: `SigningKeyMismatch`.
                let status_signing_pk = answer.signing_public_key.unwrap_or_default();
                let key = open_sealed_account_key(
                    &grant,
                    identity,
                    &status_signing_pk,
                    &account_signing_pk,
                )?;
                Ok(ApprovalStatus::Approved(key))
            }
            _ => Err(ApiError::Decode.into()),
        }
    }
}

/// A 2xx body as `T`, else [`ApiError::Decode`].
fn parse<T: DeserializeOwned>(resp: &HttpResponse) -> Result<T, ApiError> {
    serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::mock::{
        MemorySink, ScriptedTransport, Step, refresh_step, reply, resumed_client,
    };
    use crate::api::{ApiConfig, DeviceInfo, DeviceType, ForbiddenReason, RefreshToken};
    use crate::crypto::account_signing_public_key;
    use crate::crypto::encoding::b64url_encode;

    const ACCOUNT_KEY: &str = "/api/devices/authorization/account-key";
    const REQUEST: &str = "/api/devices/authorization/request";
    const STATUS: &str = "/api/devices/authorization/status/android-test";
    const REQUEST_KEYS: Option<&[&str]> = Some(&[
        "deviceId",
        "deviceName",
        "deviceType",
        "publicKey",
        "platform",
        "forceReissue",
    ]);

    /// An account key, a device identity, and a grant of the key sealed to that identity.
    struct Fixture {
        key: AccountKey,
        identity: DeviceIdentity,
        grant: String,
        signing_pk: String,
    }

    fn fixture() -> Fixture {
        let key_bytes = [7u8; 32];
        let identity = DeviceIdentity::generate();
        let recipient = crypto_box::PublicKey::from_bytes(*identity.public_key());
        let grant = b64url_encode(
            &recipient
                .seal(&mut crypto_box::aead::OsRng, &key_bytes)
                .expect("seal"),
        );
        let key = AccountKey::from_bytes(key_bytes);
        let signing_pk = account_signing_public_key(&key);
        Fixture {
            key,
            identity,
            grant,
            signing_pk,
        }
    }

    /// Another account's signing public key.
    fn other_signing_pk() -> String {
        account_signing_public_key(&AccountKey::from_bytes([9u8; 32]))
    }

    fn get(path: &'static str, body: &str) -> Step {
        Step::new(Method::Get, path, None, reply(200, body))
    }

    fn status_approved(grant: &str, signing_pk: &str) -> String {
        format!(
            r#"{{"status":"approved","sealedAccountKey":"{grant}","accountKeyVersion":1,"signingPublicKey":"{signing_pk}"}}"#
        )
    }

    fn account_key_active(signing_pk: &str) -> String {
        format!(r#"{{"state":"active","version":1,"signingPublicKey":"{signing_pk}"}}"#)
    }

    /// A signed-in client whose script is `steps` after the first refresh.
    fn client(steps: impl IntoIterator<Item = Step>) -> (ApiClient, ScriptedTransport) {
        let transport = ScriptedTransport::new([refresh_step()]);
        transport.push(steps);
        (resumed_client(&transport), transport)
    }

    fn assert_code_shape(code: &str) {
        let groups: Vec<&str> = code.split(' ').collect();
        assert_eq!(groups.len(), 4, "{code}");
        for group in groups {
            assert_eq!(group.len(), 4, "{code}");
            assert!(
                group
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, 'A'..='F')),
                "{code}"
            );
        }
    }

    #[test]
    fn pending_status_shows_fingerprint() {
        let f = fixture();
        let (client, transport) = client([get(
            STATUS,
            &format!(
                r#"{{"status":"pending","accountKeyVersion":1,"signingPublicKey":"{}"}}"#,
                f.signing_pk
            ),
        )]);
        let status = client.approval_status(&f.identity).expect("status");
        let ApprovalStatus::Pending { verification_code } = status else {
            panic!("expected pending, got {status:?}");
        };
        assert_eq!(verification_code, fingerprint(f.identity.public_key()));
        assert_code_shape(&verification_code);
        // Pending needs no account-key lookup.
        transport.assert_done();
        assert_eq!(transport.sent()[1].bearer.as_deref(), Some("a1"));
    }

    #[test]
    fn approved_grant_opens_and_checks_both_signing_keys() {
        let f = fixture();
        let (client, transport) = client([
            get(STATUS, &status_approved(&f.grant, &f.signing_pk)),
            get(ACCOUNT_KEY, &account_key_active(&f.signing_pk)),
        ]);
        let status = client.approval_status(&f.identity).expect("status");
        let ApprovalStatus::Approved(key) = status else {
            panic!("expected approved, got {status:?}");
        };
        assert_eq!(key.expose_bytes(), f.key.expose_bytes());
        transport.assert_done();
    }

    #[test]
    fn grant_with_wrong_signing_key_is_refused() {
        let f = fixture();
        let other = other_signing_pk();
        let no_status_key = format!(
            r#"{{"status":"approved","sealedAccountKey":"{}","accountKeyVersion":1}}"#,
            f.grant
        );
        let cases = [
            // `/status` lies, `/account-key` is right.
            (status_approved(&f.grant, &other), f.signing_pk.clone()),
            // `/status` is right, `/account-key` lies.
            (status_approved(&f.grant, &f.signing_pk), other.clone()),
            // Both agree, on another account's key.
            (status_approved(&f.grant, &other), other.clone()),
            // `/status` names no signing key at all.
            (no_status_key, f.signing_pk.clone()),
        ];
        for (status_body, account_pk) in cases {
            let (client, transport) = client([
                get(STATUS, &status_body),
                get(ACCOUNT_KEY, &account_key_active(&account_pk)),
            ]);
            let err = client.approval_status(&f.identity).unwrap_err();
            assert_eq!(
                err,
                ApprovalError::Crypto(CryptoError::SigningKeyMismatch),
                "{status_body} / {account_pk}"
            );
            // No key in the error, nor in its text.
            assert!(!err.to_string().contains(&f.grant));
            transport.assert_done();
        }
    }

    #[test]
    fn grant_needs_an_active_account_key() {
        let f = fixture();
        for account_key in [
            r#"{"state":"uninitialized"}"#,
            r#"{"state":"legacy_unknown","canAdopt":false,"legacyProof":null}"#,
        ] {
            let (client, transport) = client([
                get(STATUS, &status_approved(&f.grant, &f.signing_pk)),
                get(ACCOUNT_KEY, account_key),
            ]);
            assert_eq!(
                client.approval_status(&f.identity).unwrap_err(),
                ApprovalError::Api(ApiError::Conflict(ConflictReason::AccountKeyNotActive))
            );
            transport.assert_done();
        }
    }

    #[test]
    fn grant_with_another_key_version_is_unsupported() {
        let f = fixture();
        for version in ["2", "0"] {
            let body = format!(
                r#"{{"status":"approved","sealedAccountKey":"{}","accountKeyVersion":{version},"signingPublicKey":"{}"}}"#,
                f.grant, f.signing_pk
            );
            let (client, transport) = client([get(STATUS, &body)]);
            assert_eq!(
                client.approval_status(&f.identity).unwrap_err(),
                ApprovalError::Api(ApiError::Unsupported),
                "{version}"
            );
            // Refused before the account-key lookup and before opening the grant.
            transport.assert_done();
        }
        // A grant without any version is malformed, not newer.
        let body = format!(
            r#"{{"status":"approved","sealedAccountKey":"{}","signingPublicKey":"{}"}}"#,
            f.grant, f.signing_pk
        );
        let (api, transport) = client([get(STATUS, &body)]);
        assert_eq!(
            api.approval_status(&f.identity).unwrap_err(),
            ApprovalError::Api(ApiError::Decode)
        );
        transport.assert_done();
        // `/account-key` at another version while opening a version-1 grant: unsupported too.
        let (client, transport) = client([
            get(STATUS, &status_approved(&f.grant, &f.signing_pk)),
            get(
                ACCOUNT_KEY,
                &format!(
                    r#"{{"state":"active","version":2,"signingPublicKey":"{}"}}"#,
                    f.signing_pk
                ),
            ),
        ]);
        assert_eq!(
            client.approval_status(&f.identity).unwrap_err(),
            ApprovalError::Api(ApiError::Unsupported)
        );
        transport.assert_done();
    }

    #[test]
    fn account_key_at_another_version_is_unsupported() {
        for body in [
            r#"{"state":"active","version":2,"signingPublicKey":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}"#,
            r#"{"state":"active","version":0}"#,
        ] {
            let (client, transport) = client([get(ACCOUNT_KEY, body)]);
            assert_eq!(
                client.account_key_state(),
                Err(ApiError::Unsupported),
                "{body}"
            );
            transport.assert_done();
        }
    }

    #[test]
    fn grant_for_another_device_is_refused() {
        let f = fixture();
        let someone_else = DeviceIdentity::generate();
        let (client, _) = client([
            get(STATUS, &status_approved(&f.grant, &f.signing_pk)),
            get(ACCOUNT_KEY, &account_key_active(&f.signing_pk)),
        ]);
        assert_eq!(
            client.approval_status(&someone_else).unwrap_err(),
            ApprovalError::Crypto(CryptoError::Decrypt)
        );
    }

    #[test]
    fn approved_without_grant_is_grant_expired() {
        let f = fixture();
        let (client, transport) = client([get(
            STATUS,
            &format!(
                r#"{{"status":"approved","accountKeyVersion":1,"signingPublicKey":"{}"}}"#,
                f.signing_pk
            ),
        )]);
        let status = client.approval_status(&f.identity).expect("status");
        assert!(matches!(status, ApprovalStatus::GrantExpired), "{status:?}");
        transport.assert_done();

        // `null` and `""` read the same way, as the website's `!sealedAccountKey`.
        for grant in ["null", "\"\""] {
            transport.push([get(
                STATUS,
                &format!(
                    r#"{{"status":"approved","sealedAccountKey":{grant},"accountKeyVersion":1,"signingPublicKey":"{}"}}"#,
                    f.signing_pk
                ),
            )]);
            let status = client.approval_status(&f.identity).expect("status");
            assert!(
                matches!(status, ApprovalStatus::GrantExpired),
                "{grant}: {status:?}"
            );
        }
        transport.assert_done();

        // The caller then asks again with `forceReissue`.
        transport.push([Step::new(
            Method::Post,
            REQUEST,
            REQUEST_KEYS,
            reply(
                202,
                r#"{"status":"pending","deviceId":"android-test","requestId":"8b0e9a52-6d2c-4f53-9a8e-1c2d3e4f5a6b","accountKeyVersion":1,"expiresAt":"2026-11-10T10:15:00.000Z"}"#,
            ),
        )]);
        let request = client.request_approval(&f.identity, true).expect("request");
        assert!(
            matches!(request, ApprovalRequest::Pending { .. }),
            "{request:?}"
        );
        let sent = transport.sent();
        assert_eq!(sent[4].body.as_ref().unwrap()["forceReissue"], true);
        transport.assert_done();
    }

    #[test]
    fn rejected_and_unknown_statuses() {
        let f = fixture();
        let (client, transport) = client([
            get(
                STATUS,
                &format!(
                    r#"{{"status":"rejected","accountKeyVersion":1,"signingPublicKey":"{}"}}"#,
                    f.signing_pk
                ),
            ),
            get(STATUS, r#"{"status":"unknown"}"#),
            get(STATUS, r#"{"status":"something-new"}"#),
        ]);
        let status = client.approval_status(&f.identity).expect("rejected");
        assert!(matches!(status, ApprovalStatus::Rejected), "{status:?}");
        let status = client.approval_status(&f.identity).expect("unknown");
        assert!(matches!(status, ApprovalStatus::Unknown), "{status:?}");
        assert_eq!(
            client.approval_status(&f.identity).unwrap_err(),
            ApprovalError::Api(ApiError::Decode)
        );
        transport.assert_done();
    }

    #[test]
    fn status_errors_are_mapped() {
        let f = fixture();
        let (client, _) = client([Step::new(
            Method::Get,
            STATUS,
            None,
            reply(403, r#"{"error":"Email verification required"}"#),
        )]);
        assert_eq!(
            client.approval_status(&f.identity).unwrap_err(),
            ApprovalError::Api(ApiError::Forbidden(
                ForbiddenReason::EmailVerificationRequired
            ))
        );
    }

    #[test]
    fn uninitialized_account_is_a_state() {
        let f = fixture();
        let (client, transport) = client([
            get(ACCOUNT_KEY, r#"{"state":"uninitialized"}"#),
            get(
                ACCOUNT_KEY,
                &format!(
                    r#"{{"state":"uninitialized","retiredSigningPublicKeys":["{}"]}}"#,
                    f.signing_pk
                ),
            ),
            get(
                ACCOUNT_KEY,
                r#"{"state":"legacy_unknown","canAdopt":false,"legacyProof":null}"#,
            ),
            get(ACCOUNT_KEY, &account_key_active(&f.signing_pk)),
        ]);
        assert_eq!(
            client.account_key_state(),
            Ok(AccountKeyState::Uninitialized)
        );
        assert_eq!(
            client.account_key_state(),
            Ok(AccountKeyState::Uninitialized)
        );
        assert_eq!(
            client.account_key_state(),
            Ok(AccountKeyState::LegacyUnknown)
        );
        assert_eq!(
            client.account_key_state(),
            Ok(AccountKeyState::Active {
                signing_public_key: f.signing_pk.clone()
            })
        );
        transport.assert_done();
    }

    #[test]
    fn odd_account_key_answers_are_decode_errors() {
        let bodies = [
            r#"{"state":"active","signingPublicKey":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}"#,
            r#"{"state":"active","version":1}"#,
            r#"{"state":"active","version":1,"signingPublicKey":"not base64!"}"#,
            r#"{"state":"active","version":1,"signingPublicKey":"AAAA"}"#,
            r#"{"state":"resetting"}"#,
            r#"{}"#,
        ];
        for body in bodies {
            let (client, transport) = client([get(ACCOUNT_KEY, body)]);
            assert_eq!(client.account_key_state(), Err(ApiError::Decode), "{body}");
            transport.assert_done();
        }
    }

    #[test]
    fn request_approval_body_shape() {
        let f = fixture();
        let (client, transport) = client([
            Step::new(
                Method::Post,
                REQUEST,
                REQUEST_KEYS,
                reply(
                    202,
                    r#"{"status":"pending","deviceId":"android-test","requestId":"8b0e9a52-6d2c-4f53-9a8e-1c2d3e4f5a6b","accountKeyVersion":1,"expiresAt":"2026-11-10T10:15:00.000Z"}"#,
                ),
            ),
            Step::new(
                Method::Post,
                REQUEST,
                REQUEST_KEYS,
                reply(
                    200,
                    &format!(
                        r#"{{"status":"approved","deviceId":"android-test","accountKeyVersion":1,"signingPublicKey":"{}"}}"#,
                        f.signing_pk
                    ),
                ),
            ),
        ]);
        let request = client
            .request_approval(&f.identity, false)
            .expect("request");
        assert_eq!(
            request,
            ApprovalRequest::Pending {
                request_id: "8b0e9a52-6d2c-4f53-9a8e-1c2d3e4f5a6b".to_owned(),
                expires_at: "2026-11-10T10:15:00.000Z".to_owned(),
                verification_code: fingerprint(f.identity.public_key()),
            }
        );
        let sent = &transport.sent()[1];
        assert_eq!(sent.bearer.as_deref(), Some("a1"));
        assert_eq!(sent.body_str("deviceId"), "android-test");
        assert_eq!(sent.body_str("deviceName"), "Test phone");
        assert_eq!(sent.body_str("deviceType"), "mobile");
        assert_eq!(sent.body_str("publicKey"), f.identity.public_key_wire());
        assert_eq!(sent.body_str("platform"), "android");
        assert_eq!(sent.body.as_ref().unwrap()["forceReissue"], false);

        assert_eq!(
            client.request_approval(&f.identity, false),
            Ok(ApprovalRequest::AlreadyApproved)
        );
        transport.assert_done();
    }

    #[test]
    fn desktop_device_requests_approval_as_desktop() {
        let f = fixture();
        let transport = ScriptedTransport::new([
            refresh_step(),
            Step::new(
                Method::Post,
                REQUEST,
                REQUEST_KEYS,
                reply(
                    202,
                    r#"{"status":"pending","deviceId":"desktop-test","requestId":"8b0e9a52-6d2c-4f53-9a8e-1c2d3e4f5a6b","accountKeyVersion":1,"expiresAt":"2026-11-10T10:15:00.000Z"}"#,
                ),
            ),
        ]);
        let device = DeviceInfo::new(
            "desktop-test",
            "Laptop",
            DeviceType::Desktop,
            Some("macos".to_owned()),
        )
        .unwrap();
        let config = ApiConfig::new("https://api.example.test", device).unwrap();
        let client = ApiClient::resume(
            config,
            Box::new(transport.clone()),
            Box::new(MemorySink::default()),
            RefreshToken::from_stored("r0".to_owned()),
        );
        assert!(matches!(
            client.request_approval(&f.identity, false),
            Ok(ApprovalRequest::Pending { .. })
        ));
        transport.assert_done();
        let sent = &transport.sent()[1];
        assert_eq!(sent.body_str("deviceType"), "desktop");
        assert_eq!(sent.body_str("deviceId"), "desktop-test");
        assert_eq!(sent.body_str("platform"), "macos");
    }

    #[test]
    fn request_approval_without_platform_omits_it() {
        let f = fixture();
        let transport = ScriptedTransport::new([
            refresh_step(),
            Step::new(
                Method::Post,
                REQUEST,
                Some(&[
                    "deviceId",
                    "deviceName",
                    "deviceType",
                    "publicKey",
                    "forceReissue",
                ]),
                reply(409, r#"{"error":"Account key is not active"}"#),
            ),
        ]);
        let device =
            DeviceInfo::new("android-test", "Test phone", DeviceType::Mobile, None).unwrap();
        let config = ApiConfig::new("https://api.example.test", device).unwrap();
        let client = ApiClient::resume(
            config,
            Box::new(transport.clone()),
            Box::new(MemorySink::default()),
            RefreshToken::from_stored("r0".to_owned()),
        );
        assert_eq!(
            client.request_approval(&f.identity, false),
            Err(ApiError::Conflict(ConflictReason::AccountKeyNotActive))
        );
        transport.assert_done();
    }

    #[test]
    fn odd_request_answers_are_decode_errors() {
        let f = fixture();
        let bodies = [
            r#"{"status":"pending","deviceId":"android-test","accountKeyVersion":1,"expiresAt":"2026-11-10T10:15:00.000Z"}"#,
            r#"{"status":"pending","deviceId":"android-test","requestId":"8b0e9a52-6d2c-4f53-9a8e-1c2d3e4f5a6b","accountKeyVersion":2,"expiresAt":"2026-11-10T10:15:00.000Z"}"#,
            r#"{"status":"rejected"}"#,
        ];
        for body in bodies {
            let (client, transport) = client([Step::new(
                Method::Post,
                REQUEST,
                REQUEST_KEYS,
                reply(202, body),
            )]);
            assert_eq!(
                client.request_approval(&f.identity, false),
                Err(ApiError::Decode),
                "{body}"
            );
            transport.assert_done();
        }
    }

    #[test]
    fn debug_and_display_never_show_the_key() {
        let f = fixture();
        let debug = format!("{:?}", ApprovalStatus::Approved(f.key));
        assert_eq!(debug, "Approved(<redacted>)");
        let err = ApprovalError::from(CryptoError::SigningKeyMismatch);
        assert_eq!(err.to_string(), CryptoError::SigningKeyMismatch.to_string());
        assert!(std::error::Error::source(&err).is_some());
        let err = ApprovalError::from(ApiError::Decode);
        assert_eq!(err.to_string(), ApiError::Decode.to_string());
    }
}
