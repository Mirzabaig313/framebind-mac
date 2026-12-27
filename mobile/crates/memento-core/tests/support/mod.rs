//! Helpers for the integration tests against a local backend (`mobile/scripts/e2e-local.sh`
//! starts it and sets `MEMENTO_E2E_API` and `MEMENTO_E2E_DEV_SECRET`).

// Each integration test binary compiles this module on its own and uses a different subset.
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use hmac::{Hmac, Mac};
use memento_core::api::{
    ApiClient, ApiConfig, ApiError, DeviceInfo, DeviceType, HttpRequest, HttpResponse,
    LoginOutcome, Method, RefreshToken, TokenSink, Transport, UreqTransport, new_device_id,
};
use memento_core::crypto::device::account_signing_seed;
use memento_core::crypto::encoding::{b64url_decode_canonical, b64url_encode};
use memento_core::crypto::{
    AccountKey, DeviceIdentity, KdfParams, Prelogin, account_signing_public_key, derive_auth_hash,
    fingerprint, sealed_hash,
};
use sha1::Sha1;
use zeroize::Zeroizing;

const HOW_TO_RUN: &str = "run the e2e tests with mobile/scripts/e2e-local.sh";

/// Where the local backend is, and the secret its dev routes want.
pub struct E2eEnv {
    pub api: String,
    pub dev_secret: Zeroizing<String>,
}

/// Reads the harness's variables. Panics, rather than passing, when one is missing. (The
/// e2e test targets are built only with `loopback-http` and `http-ureq`: `required-features`
/// in Cargo.toml.)
pub fn e2e_env() -> E2eEnv {
    let read = |name: &str| match std::env::var(name) {
        Ok(value) if !value.is_empty() => value,
        _ => panic!("{name} is not set; {HOW_TO_RUN}"),
    };
    E2eEnv {
        api: read("MEMENTO_E2E_API"),
        dev_secret: Zeroizing::new(read("MEMENTO_E2E_DEV_SECRET")),
    }
}

/// A config for a new device on the local backend.
pub fn config(env: &E2eEnv) -> ApiConfig {
    config_for(env, new_device_id())
}

/// A config for the device `device_id` on the local backend.
pub fn config_for(env: &E2eEnv, device_id: String) -> ApiConfig {
    let device = DeviceInfo::new(
        device_id,
        "memento-core e2e",
        DeviceType::Mobile,
        Some("android".to_owned()),
    )
    .expect("device");
    ApiConfig::new(&env.api, device).expect("MEMENTO_E2E_API is a loopback http:// URL")
}

/// A ureq transport to the local backend behind [`ForwardedFor`].
pub fn transport(env: &E2eEnv) -> ForwardedFor<UreqTransport> {
    let inner = UreqTransport::new(&config(env)).expect("transport");
    ForwardedFor::new(inner)
}

/// Adds `X-Forwarded-For` with an address of its own to every request, so the sign-ins of one
/// test get their own rate-limit bucket (login allows 5 per 15 minutes per address). The
/// harness's backend trusts the header only from loopback (`TRUST_PROXY=loopback`).
pub struct ForwardedFor<T> {
    inner: T,
    address: String,
}

impl<T> ForwardedFor<T> {
    /// A random address in 10.0.0.0/8.
    pub fn new(inner: T) -> Self {
        let mut bytes = [0u8; 3];
        getrandom::getrandom(&mut bytes).expect("OS random number generator");
        let address = format!("10.{}.{}.{}", bytes[0], bytes[1], bytes[2]);
        Self { inner, address }
    }

    pub fn address(&self) -> &str {
        &self.address
    }
}

impl<T: Transport> Transport for ForwardedFor<T> {
    fn send(&self, mut req: HttpRequest) -> Result<HttpResponse, ApiError> {
        req.headers.push((
            "X-Forwarded-For".to_owned(),
            Zeroizing::new(self.address.clone()),
        ));
        self.inner.send(req)
    }
}

/// A JSON request body.
pub fn json(value: serde_json::Value) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(serde_json::to_vec(&value).expect("JSON"))
}

/// Calls a dev route (`backend/src/dev.routes.ts`) for the user with `email`.
fn dev_route(
    transport: &impl Transport,
    env: &E2eEnv,
    route: &str,
    email: &str,
) -> Result<(), ApiError> {
    let req = HttpRequest::new(Method::Post, format!("/api/dev/{route}"))
        .with_header("X-DEV-UNLOCK-SECRET", env.dev_secret.clone())
        .with_json_body(json(serde_json::json!({ "email": email })));
    let resp = transport.send(req)?;
    if resp.is_success() {
        Ok(())
    } else {
        Err(ApiError::from_response(&resp))
    }
}

/// Marks the user's email verified (`POST /api/dev/verify-user`).
pub fn dev_verify_user(
    transport: &impl Transport,
    env: &E2eEnv,
    email: &str,
) -> Result<(), ApiError> {
    dev_route(transport, env, "verify-user", email)
}

/// Clears the user's failed-login lock (`POST /api/dev/unlock-user`).
pub fn dev_unlock_user(
    transport: &impl Transport,
    env: &E2eEnv,
    email: &str,
) -> Result<(), ApiError> {
    dev_route(transport, env, "unlock-user", email)
}

/// A fresh address for a new account, unique per call.
pub fn unique_email(tag: &str) -> String {
    let mut bytes = [0u8; 8];
    getrandom::getrandom(&mut bytes).expect("OS random number generator");
    let suffix: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("e2e-{tag}-{suffix}@example.com")
}

/// Creates a verified account: `POST /api/auth/register` with a credential derived here
/// (random salt, the clients' default Argon2id parameters), then `POST /api/dev/verify-user`.
pub fn register_and_verify(
    transport: &impl Transport,
    env: &E2eEnv,
    email: &str,
    password: &str,
) -> Result<(), ApiError> {
    let mut salt = [0u8; 16];
    getrandom::getrandom(&mut salt).expect("OS random number generator");
    let prelogin = Prelogin {
        kdf: KdfParams {
            alg: "argon2id13".to_owned(),
            m_kib: 65536,
            t: 3,
            p: 1,
        },
        salt: base64::engine::general_purpose::STANDARD.encode(salt),
    };
    let auth_hash = Zeroizing::new(
        derive_auth_hash(password, &prelogin)
            .expect("derive the credential")
            .as_wire(),
    );
    let body = json(serde_json::json!({
        "email": email,
        "authHash": auth_hash.as_str(),
        "authSalt": prelogin.salt,
        "authKdf": { "alg": "argon2id13", "mKiB": 65536, "t": 3, "p": 1 },
        "deviceId": new_device_id(),
        "deviceName": "memento-core e2e",
        "deviceType": "mobile",
    }));
    let resp = transport
        .send(HttpRequest::new(Method::Post, "/api/auth/register").with_json_body(body))?;
    if resp.status != 201 {
        return Err(ApiError::from_response(&resp));
    }
    dev_verify_user(transport, env, email)
}

/// Remembers every refresh token stored and counts clears.
#[derive(Clone, Default)]
pub struct TestSink {
    stored: Arc<Mutex<Vec<String>>>,
    clears: Arc<AtomicUsize>,
}

impl TestSink {
    /// The latest stored token, as the app would read it back from storage.
    pub fn latest(&self) -> Option<RefreshToken> {
        self.stored
            .lock()
            .unwrap()
            .last()
            .map(|t| RefreshToken::from_stored(t.clone()))
    }

    pub fn stored_count(&self) -> usize {
        self.stored.lock().unwrap().len()
    }

    pub fn clears(&self) -> usize {
        self.clears.load(Ordering::SeqCst)
    }
}

impl TokenSink for TestSink {
    fn store_refresh_token(&self, token: &RefreshToken) -> Result<(), ()> {
        self.stored.lock().unwrap().push(token.expose().to_owned());
        Ok(())
    }

    fn clear(&self) {
        self.clears.fetch_add(1, Ordering::SeqCst);
    }
}

/// A client with no session, on its own transport (its own forwarded address), and its sink.
pub fn new_client(env: &E2eEnv) -> (ApiClient, TestSink) {
    let sink = TestSink::default();
    let client = ApiClient::new(
        config(env),
        Box::new(transport(env)),
        Box::new(sink.clone()),
    );
    (client, sink)
}

/// A client resumed from `refresh`, on its own transport, and its sink.
pub fn resumed_client(env: &E2eEnv, refresh: RefreshToken) -> (ApiClient, TestSink) {
    let sink = TestSink::default();
    let client = ApiClient::resume(
        config(env),
        Box::new(transport(env)),
        Box::new(sink.clone()),
        refresh,
    );
    (client, sink)
}

/// Turns on two-factor sign-in for the signed-in account through the backend's own routes
/// (`POST /api/2fa/setup` with the password-derived credential, then `POST /api/2fa/verify`
/// with a code) and returns the base32 TOTP secret.
///
/// The code it verifies with is the previous 30 s step's (the server accepts two steps either
/// way): the server then refuses any code of that step or older, so the current step's code is
/// still free for the sign-in that follows.
pub fn enable_totp(client: &ApiClient, email: &str, password: &str) -> Result<String, ApiError> {
    let prelogin = client.prelogin(email)?;
    let auth_hash = Zeroizing::new(
        derive_auth_hash(password, &prelogin)
            .expect("derive the credential")
            .as_wire(),
    );
    let req = HttpRequest::new(Method::Post, "/api/2fa/setup")
        .with_json_body(json(serde_json::json!({ "authHash": auth_hash.as_str() })));
    let resp = client.send_authorized_for_tests(req)?;
    if !resp.is_success() {
        return Err(ApiError::from_response(&resp));
    }
    let setup: serde_json::Value =
        serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)?;
    let secret = setup["secret"].as_str().ok_or(ApiError::Decode)?.to_owned();

    let req = HttpRequest::new(Method::Post, "/api/2fa/verify").with_json_body(json(
        serde_json::json!({ "token": totp_at_step_offset(&secret, -1) }),
    ));
    let resp = client.send_authorized_for_tests(req)?;
    if !resp.is_success() {
        return Err(ApiError::from_response(&resp));
    }
    Ok(secret)
}

/// The TOTP code for now (RFC 6238: HMAC-SHA-1, 30 s steps, 6 digits, as the backend's
/// `speakeasy` defaults).
pub fn totp_now(secret_base32: &str) -> String {
    totp_at_step_offset(secret_base32, 0)
}

/// The TOTP code `offset` steps from the current one.
pub fn totp_at_step_offset(secret_base32: &str, offset: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs();
    let step = i64::try_from(now / 30).expect("step") + offset;
    totp_at_step(secret_base32, u64::try_from(step).expect("step"))
}

/// The TOTP code of one 30 s step.
pub fn totp_at_step(secret_base32: &str, step: u64) -> String {
    let key = base32_decode(secret_base32);
    let mut mac = Hmac::<Sha1>::new_from_slice(&key).expect("HMAC takes any key length");
    mac.update(&step.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = usize::from(digest[19] & 0x0f);
    let bin = u32::from_be_bytes([
        digest[offset] & 0x7f,
        digest[offset + 1],
        digest[offset + 2],
        digest[offset + 3],
    ]);
    format!("{:06}", bin % 1_000_000)
}

/// RFC 4648 base32 (upper or lower case, `=` padding optional).
fn base32_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut buffer, mut bits) = (0u32, 0u32);
    for c in s.trim_end_matches('=').chars() {
        let value = match c.to_ascii_uppercase() {
            c @ 'A'..='Z' => c as u32 - 'A' as u32,
            c @ '2'..='7' => c as u32 - '2' as u32 + 26,
            other => panic!("not base32: {other:?}"),
        };
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    out
}

/// `POST`s `body` to `path` as `client` and returns the 2xx answer's JSON.
fn post_json(
    client: &ApiClient,
    path: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value, ApiError> {
    let req = HttpRequest::new(Method::Post, path).with_json_body(json(body));
    json_answer(client.send_authorized_for_tests(req)?)
}

fn json_answer(resp: HttpResponse) -> Result<serde_json::Value, ApiError> {
    if !resp.is_success() {
        return Err(ApiError::from_response(&resp));
    }
    serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)
}

const DEVICE_AUTHORIZATION: &str = "/api/devices/authorization";

/// The protocol's only account-key version (`ACCOUNT_KEY_VERSION`).
const ACCOUNT_KEY_VERSION: u64 = 1;

/// A test-only first device, as the website does it (protocol doc §3): it signs in as
/// `web-<uuid>`, creates the account key and approves or rejects other devices. Android never
/// does this itself, so the library has no sealing or signing; this does it with
/// `crypto_box` and `ed25519-dalek` directly.
pub struct Approver {
    pub client: ApiClient,
    device_id: String,
    user_id: String,
    identity: DeviceIdentity,
    account_key: AccountKey,
}

/// One entry of `GET …/pending`, and the verification code the approver shows for it.
#[derive(Debug, Clone)]
pub struct PendingDevice {
    pub device_id: String,
    pub request_id: String,
    pub public_key: String,
    pub account_key_version: u64,
    pub verification_code: String,
}

impl Approver {
    /// Signs in to the account `email` as a new `web-<uuid>` device. The account key is not
    /// set up yet: call [`initialize`](Self::initialize).
    pub fn sign_in(env: &E2eEnv, email: &str, password: &str) -> Self {
        let uuid = new_device_id()
            .strip_prefix("android-")
            .expect("android- prefix")
            .to_owned();
        let device_id = format!("web-{uuid}");
        let client = ApiClient::new(
            config_for(env, device_id.clone()),
            Box::new(transport(env)),
            Box::new(TestSink::default()),
        );
        let user_id = match client.login(email, password).expect("approver login") {
            LoginOutcome::SignedIn(user) => user.user_id,
            other => panic!("approver not signed in: {other:?}"),
        };
        let mut key = [0u8; 32];
        getrandom::getrandom(&mut key).expect("OS random number generator");
        Self {
            client,
            device_id,
            user_id,
            identity: DeviceIdentity::generate(),
            account_key: AccountKey::from_bytes(key),
        }
    }

    /// The account key this device holds.
    pub fn account_key(&self) -> &AccountKey {
        &self.account_key
    }

    /// This device's own identity (it is the account's first approved device).
    pub fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    pub fn signing_public_key(&self) -> String {
        account_signing_public_key(&self.account_key)
    }

    /// `POST …/account-key/initialize`: makes this device's account key the account's, signed
    /// over the canonical initialize message, and enrolls this device as approved.
    pub fn initialize(&self) -> Result<(), ApiError> {
        let signing_public_key = self.signing_public_key();
        let public_key = self.identity.public_key_wire();
        // `JSON.stringify` of the same array (`canonicalInitializeMessage`): serde_json writes
        // these ASCII strings and integers byte for byte the same.
        let message = serde_json::json!([
            "memento.account-key",
            ACCOUNT_KEY_VERSION,
            "initialize",
            self.user_id,
            ACCOUNT_KEY_VERSION,
            signing_public_key,
            self.device_id,
            public_key,
        ])
        .to_string();
        let answer = post_json(
            &self.client,
            &format!("{DEVICE_AUTHORIZATION}/account-key/initialize"),
            serde_json::json!({
                "signingPublicKey": signing_public_key,
                "deviceId": self.device_id,
                "publicKey": public_key,
                "signature": self.sign(&message),
            }),
        )?;
        assert_eq!(answer["state"], "active", "initialize answer");
        Ok(())
    }

    /// `GET …/pending`, each with the verification code of its public key, as the website
    /// lists them (`listPending`).
    pub fn pending(&self) -> Result<Vec<PendingDevice>, ApiError> {
        let resp = self.client.send_authorized_for_tests(HttpRequest::new(
            Method::Get,
            format!("{DEVICE_AUTHORIZATION}/pending"),
        ))?;
        let answer = json_answer(resp)?;
        let devices = answer["devices"].as_array().ok_or(ApiError::Decode)?;
        devices
            .iter()
            .map(|device| {
                let text = |name: &str| {
                    device[name]
                        .as_str()
                        .map(str::to_owned)
                        .ok_or(ApiError::Decode)
                };
                let public_key = text("publicKey")?;
                let raw: [u8; 32] = b64url_decode_canonical(&public_key, 32)
                    .map_err(|_| ApiError::Decode)?
                    .try_into()
                    .expect("32 bytes");
                Ok(PendingDevice {
                    device_id: text("deviceId")?,
                    request_id: text("requestId")?,
                    account_key_version: device["accountKeyVersion"]
                        .as_u64()
                        .ok_or(ApiError::Decode)?,
                    verification_code: fingerprint(&raw),
                    public_key,
                })
            })
            .collect()
    }

    /// The pending request of `device_id`. Panics if there is none.
    pub fn pending_for(&self, device_id: &str) -> PendingDevice {
        self.pending()
            .expect("pending list")
            .into_iter()
            .find(|device| device.device_id == device_id)
            .unwrap_or_else(|| panic!("no pending request for {device_id}"))
    }

    /// `POST …/<deviceId>/approve`: seals the account key to the device's public key and
    /// signs the canonical approval message, as the website's `approveDevice`. The approval
    /// runs from 5 s ago for 10 minutes (the website's lifetime), well inside the request's
    /// 15 minutes since it was just made.
    pub fn approve(&self, device: &PendingDevice) -> Result<(), ApiError> {
        let raw: [u8; 32] = b64url_decode_canonical(&device.public_key, 32)
            .expect("canonical public key")
            .try_into()
            .expect("32 bytes");
        let sealed = crypto_box::PublicKey::from_bytes(raw)
            .seal(
                &mut crypto_box::aead::OsRng,
                self.account_key.expose_bytes(),
            )
            .expect("seal");
        let sealed_account_key = b64url_encode(&sealed);
        let now = SystemTime::now();
        let issued_at = iso_millis(now - Duration::from_secs(5));
        let expires_at = iso_millis(now + Duration::from_secs(10 * 60));
        let message = serde_json::json!([
            "memento.account-key",
            ACCOUNT_KEY_VERSION,
            "device-approval",
            self.user_id,
            device.account_key_version,
            device.request_id,
            device.device_id,
            device.public_key,
            sealed_hash(&sealed),
            issued_at,
            expires_at,
        ])
        .to_string();
        let answer = post_json(
            &self.client,
            &format!("{DEVICE_AUTHORIZATION}/{}/approve", device.device_id),
            serde_json::json!({
                "requestId": device.request_id,
                "publicKey": device.public_key,
                "accountKeyVersion": device.account_key_version,
                "sealedAccountKey": sealed_account_key,
                "issuedAt": issued_at,
                "expiresAt": expires_at,
                "signature": self.sign(&message),
            }),
        )?;
        assert_eq!(answer["status"], "approved", "approve answer");
        Ok(())
    }

    /// `POST …/<deviceId>/reject`.
    pub fn reject(&self, device: &PendingDevice) -> Result<(), ApiError> {
        let answer = post_json(
            &self.client,
            &format!("{DEVICE_AUTHORIZATION}/{}/reject", device.device_id),
            serde_json::json!({ "requestId": device.request_id }),
        )?;
        assert_eq!(answer["status"], "rejected", "reject answer");
        Ok(())
    }

    /// Ed25519 over `message` with the account signing key (`crypto_sign_detached`), base64url.
    fn sign(&self, message: &str) -> String {
        let signing = SigningKey::from_bytes(&account_signing_seed(&self.account_key));
        b64url_encode(&signing.sign(message.as_bytes()).to_bytes())
    }
}

/// `t` as JavaScript's `Date.prototype.toISOString` writes it (`2026-11-10T10:15:00.000Z`),
/// the only form the approve route accepts. Years 0..=9999 only.
pub fn iso_millis(t: SystemTime) -> String {
    let since = t.duration_since(UNIX_EPOCH).expect("clock after 1970");
    let secs = since.as_secs();
    let days = i64::try_from(secs / 86_400).expect("days");
    let (year, month, day) = civil_from_days(days);
    let rest = secs % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60,
        since.subsec_millis()
    )
}

/// Days since 1970-01-01 to a proleptic Gregorian (year, month, day) (H. Hinnant's
/// `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
