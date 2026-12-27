//! Cryptographic primitives and wire encodings.

pub mod dek;
pub mod device;
pub mod encoding;
mod error;
pub mod field;
pub mod keys;
pub mod login;

pub use dek::{unwrap_dek, wrap_dek};
pub use device::{
    DeviceIdentity, account_signing_public_key, fingerprint, open_sealed_account_key, sealed_hash,
};
pub use error::CryptoError;
pub use field::{EncryptedField, decrypt_field, encrypt_field};
pub use keys::{AccountKey, Dek, SymmetricKey};
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub use login::kdf_subkey;
pub use login::{AuthHash, KdfParams, Prelogin, check_params, derive_auth_hash};

/// Fills `buf` from the OS random generator.
///
/// Panics if the OS generator fails, as libsodium's `randombytes_buf` aborts: there is no
/// safe fallback for a key or nonce, and on Android and desktop the call does not fail once
/// the system has booted.
pub(crate) fn fill_random(buf: &mut [u8]) {
    getrandom::getrandom(buf).expect("OS random number generator failed");
}
