//! The API client ([`ApiClient`]: sign-in, the session and its single-flight refresh) and the
//! HTTP layer under it: the blocking [`Transport`] seam, the [`ApiError`] model of the
//! backend's error answers, and the client's configuration
//! (`mobile/docs/specs/2026-11-09-rust-core-api-protocol.md` §0, §1).
//!
//! On Android, the app supplies a platform `Transport` (the system HTTPS stack); the
//! `http-ureq` feature's `UreqTransport` (ureq on rustls, the OS trust store) is for desktop,
//! the CLI and tests.
//!
//! HTTPS only: `http://` is accepted for loopback alone, and only with the `loopback-http`
//! feature, which app builds never enable. A transport never follows redirects: a 3xx is an
//! error.

mod auth;
mod client;
mod config;
mod devices;
mod error;
#[cfg(feature = "http-ureq")]
mod http;
mod items;
#[cfg(test)]
mod mock;
mod records;
mod session;
mod transport;

use std::fmt::Write as _;

pub use auth::{LoginOutcome, PendingLogin, SignedInUser};
pub use client::ApiClient;
pub use config::{ApiConfig, DeviceInfo, DeviceType};
pub use devices::{AccountKeyState, ApprovalError, ApprovalRequest, ApprovalStatus};
pub use error::{
    ApiError, AuthFailure, ConflictReason, ForbiddenReason, NetworkError, NotFoundReason,
};
#[cfg(feature = "http-ureq")]
pub use http::UreqTransport;
pub use items::{
    Deletion, DeletionsPage, DeltaCursor, LinkUpdate, ListQuery, NewLink, NewNote, NewPrompt,
    NewVaultItem, NoteUpdate, Page, PromptUpdate, UpdateOutcome, VaultUpdate,
};
pub use records::{LinkRecord, Meta, NoteRecord, PromptRecord, VaultField, VaultRecord};
pub use session::{AccessToken, Clock, RefreshToken, TokenSink};
pub use transport::{HttpRequest, HttpResponse, Method, Transport};

/// A new Android device id, `android-` and a lowercase UUID v4 from the OS random generator.
/// Generate it once per installation and keep it.
pub fn new_device_id() -> String {
    new_device_id_for(DeviceType::Mobile)
}

/// A new device id for `device_type`: `android-<uuid>` ([`DeviceType::Mobile`]) or
/// `desktop-<uuid>` ([`DeviceType::Desktop`]), the UUID a lowercase v4 from the OS random
/// generator. Generate it once per installation and keep it.
pub fn new_device_id_for(device_type: DeviceType) -> String {
    format!("{}-{}", device_type.platform_tag(), uuid_v4())
}

/// The `Idempotency-Key` of one create: a UUID v4. Keep it and send it again on every retry
/// of that create, so the backend stores the item once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdempotencyKey(String);

impl IdempotencyKey {
    pub fn new() -> Self {
        Self(uuid_v4())
    }

    /// A key read back from the app's storage (a create queued before the app stopped), as
    /// [`as_str`](Self::as_str) gave it. Only the lowercase UUID v4 shape
    /// `xxxxxxxx-xxxx-4xxx-[89ab]xxx-xxxxxxxxxxxx` is accepted; anything else is
    /// `InvalidInput("idempotency_key")`.
    pub fn from_stored(stored: &str) -> Result<Self, ApiError> {
        if is_uuid_v4(stored) {
            Ok(Self(stored.to_owned()))
        } else {
            Err(ApiError::InvalidInput("idempotency_key"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for IdempotencyKey {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether `s` is a lowercase RFC 9562 version 4 UUID, as [`uuid_v4`] writes them.
fn is_uuid_v4(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// A lowercase RFC 9562 version 4 UUID (`xxxxxxxx-xxxx-4xxx-[89ab]xxx-xxxxxxxxxxxx`).
fn uuid_v4() -> String {
    let mut bytes = [0u8; 16];
    crate::crypto::fill_random(&mut bytes);
    bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // variant 10
    let mut out = String::with_capacity(36);
    for (i, byte) in bytes.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            out.push('-');
        }
        // Writing to a String cannot fail.
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_uuid_v4(s: &str) {
        assert_eq!(s.len(), 36, "{s}");
        for (i, c) in s.char_indices() {
            match i {
                8 | 13 | 18 | 23 => assert_eq!(c, '-', "{s}"),
                14 => assert_eq!(c, '4', "{s}"),
                19 => assert!(matches!(c, '8' | '9' | 'a' | 'b'), "{s}"),
                _ => assert!(matches!(c, '0'..='9' | 'a'..='f'), "{s}"),
            }
        }
    }

    #[test]
    fn device_id_format() {
        let id = new_device_id();
        let uuid = id.strip_prefix("android-").expect("android- prefix");
        assert_uuid_v4(uuid);
        assert!(config::is_valid_device_id(&id));
        assert_ne!(new_device_id(), id);
    }

    #[test]
    fn device_id_for_each_type() {
        let mobile = new_device_id_for(DeviceType::Mobile);
        assert_uuid_v4(mobile.strip_prefix("android-").expect("android- prefix"));
        let desktop = new_device_id_for(DeviceType::Desktop);
        assert_uuid_v4(desktop.strip_prefix("desktop-").expect("desktop- prefix"));
        assert!(config::is_valid_device_id(&desktop));
        assert_ne!(new_device_id_for(DeviceType::Desktop), desktop);
    }

    #[test]
    fn idempotency_key_from_stored() {
        let key = IdempotencyKey::new();
        assert_eq!(IdempotencyKey::from_stored(key.as_str()), Ok(key.clone()));
        let good = "0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5b";
        assert_eq!(
            IdempotencyKey::from_stored(good).map(|k| k.as_str().to_owned()),
            Ok(good.to_owned())
        );
        for bad in [
            "",
            "0F8E2C4A-1B3D-4E5F-8A9B-0C1D2E3F4A5B", // uppercase
            "0f8e2c4a-1b3d-1e5f-8a9b-0c1d2e3f4a5b", // version 1
            "0f8e2c4a-1b3d-4e5f-ca9b-0c1d2e3f4a5b", // variant 110
            "0f8e2c4a1b3d4e5f8a9b0c1d2e3f4a5b",     // no hyphens
            "0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5",  // short
            "0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5bc", // long
            "0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5g", // not hex
            " 0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5b",
            "0f8e2c4a_1b3d-4e5f-8a9b-0c1d2e3f4a5b",
            "0f8e2c4a-1b3d-4e5f-8a9b-0c1d2e3f4a5\u{e9}",
        ] {
            assert_eq!(
                IdempotencyKey::from_stored(bad),
                Err(ApiError::InvalidInput("idempotency_key")),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn idempotency_key_is_uuid_v4() {
        let key = IdempotencyKey::new();
        assert_uuid_v4(key.as_str());
        assert_ne!(IdempotencyKey::new(), key);
        assert_eq!(key.clone(), key);
    }
}
