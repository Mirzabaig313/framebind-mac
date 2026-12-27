//! `EncryptionResult` text fields (formats §5.1): XChaCha20-Poly1305 IETF, no associated data,
//! `{"version":"v2","ciphertext":b64url(ct ‖ tag16),"nonce":b64url(nonce24)}`.
//!
//! Mirrors `encryptData` / `decryptData` in `website/src/shared/lib/crypto/encryption.ts`.

use chacha20poly1305::aead::{Aead, AeadInPlace, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use super::encoding::{b64url_decode, b64url_encode};
use super::fill_random;
use super::keys::sealed::Token;
use super::{CryptoError, SymmetricKey};

/// The only `version` the clients write and accept.
pub const FIELD_VERSION: &str = "v2";

/// XChaCha20-Poly1305 nonce length.
pub const FIELD_NONCE_BYTES: usize = 24;

/// Poly1305 tag length.
const TAG_BYTES: usize = 16;

/// One encrypted text field as it appears on the wire. Field order matches the website's
/// object literal, so `serde_json` output is byte-identical to `JSON.stringify`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct EncryptedField {
    /// Always `"v2"`.
    pub version: String,
    /// `b64url(ct ‖ tag16)`, URL-safe without padding.
    pub ciphertext: String,
    /// `b64url(nonce24)`, URL-safe without padding.
    pub nonce: String,
}

/// Encrypts the UTF-8 bytes of `plaintext` under `key` with a fresh random nonce.
pub fn encrypt_field<K: SymmetricKey>(plaintext: &str, key: &K) -> EncryptedField {
    let mut nonce = [0; FIELD_NONCE_BYTES];
    fill_random(&mut nonce);
    seal(plaintext, key.key_bytes(Token(())), &nonce)
}

/// [`encrypt_field`] with a caller-chosen nonce, for the frozen vector tests only. Reusing a
/// nonce under the same key breaks XChaCha20-Poly1305, so app code must never call this.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn encrypt_field_with_nonce<K: SymmetricKey>(
    plaintext: &str,
    key: &K,
    nonce: &[u8; FIELD_NONCE_BYTES],
) -> EncryptedField {
    seal(plaintext, key.key_bytes(Token(())), nonce)
}

/// Crate-private: the item formats (`crate::items`) draw their own nonces for each seal.
pub(crate) fn seal(
    plaintext: &str,
    key: &[u8; 32],
    nonce: &[u8; FIELD_NONCE_BYTES],
) -> EncryptedField {
    // Room for the tag up front, so appending it cannot reallocate and leave a plaintext copy
    // in freed memory. Encryption overwrites the plaintext in place.
    let mut ciphertext = Vec::with_capacity(plaintext.len() + TAG_BYTES);
    ciphertext.extend_from_slice(plaintext.as_bytes());
    XChaCha20Poly1305::new(key.into())
        .encrypt_in_place(XNonce::from_slice(nonce), b"", &mut ciphertext)
        // The only failure is a message over the AEAD's length limit (~256 GiB), which a
        // `&str` in a client cannot reach.
        .expect("plaintext within the XChaCha20-Poly1305 length limit");
    EncryptedField {
        version: FIELD_VERSION.to_owned(),
        ciphertext: b64url_encode(&ciphertext),
        nonce: b64url_encode(nonce),
    }
}

/// Decrypts a field the way the website's `decryptData` does: only `version: "v2"`, strict
/// base64, a 24-byte nonce, fatal UTF-8 decoding, then one leading U+FEFF dropped (what
/// `TextDecoder` does inside libsodium-wrappers' `to_string`).
///
/// The returned `String` is the user's plaintext. Wipe it with [`zeroize::Zeroize`] (or hold
/// it in `zeroize::Zeroizing<String>`) once it is no longer needed. `Zeroize` on a `String`
/// clears its whole capacity, including the dropped U+FEFF's bytes past the current length;
/// overwriting only `len()` bytes would leave those behind.
pub fn decrypt_field<K: SymmetricKey>(
    field: &EncryptedField,
    key: &K,
) -> Result<String, CryptoError> {
    if field.version != FIELD_VERSION {
        return Err(CryptoError::UnsupportedVersion);
    }
    let ciphertext = b64url_decode(&field.ciphertext)?;
    let nonce = b64url_decode(&field.nonce)?;
    if nonce.len() != FIELD_NONCE_BYTES {
        return Err(CryptoError::BadLength);
    }
    let plaintext = XChaCha20Poly1305::new(key.key_bytes(Token(())).into())
        .decrypt(XNonce::from_slice(&nonce), ciphertext.as_slice())
        .map_err(|_| CryptoError::Decrypt)?;

    let mut text = String::from_utf8(plaintext).map_err(|err| {
        // The bytes authenticated, so they are the user's plaintext: wipe them.
        err.into_bytes().zeroize();
        CryptoError::BadUtf8
    })?;
    if text.starts_with('\u{feff}') {
        text.drain(..'\u{feff}'.len_utf8());
    }
    Ok(text)
}
