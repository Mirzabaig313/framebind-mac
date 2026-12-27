//! DEK wrap string (formats §5.2): libsodium `crypto_secretbox_easy` (XSalsa20-Poly1305) of
//! the 32-byte DEK under the account key, written as `"<b64url(tag16 ‖ ct32)>:<b64url(nonce24)>"`.
//!
//! Mirrors `wrapDataEncryptionKey` / `unwrapDataEncryptionKey` in
//! `website/src/shared/lib/crypto/encryption.ts`.

use crypto_secretbox::aead::{Aead, AeadInPlace, KeyInit};
use crypto_secretbox::{Nonce, XSalsa20Poly1305};
use zeroize::Zeroizing;

use super::encoding::{b64url_decode, b64url_encode};
use super::keys::{KEY_BYTES, zeroed_secret};
use super::{AccountKey, CryptoError, Dek, fill_random};

/// `crypto_secretbox_NONCEBYTES`.
pub const WRAP_NONCE_BYTES: usize = 24;

/// Wraps `dek` under `account_key` with a fresh random nonce.
pub fn wrap_dek(dek: &Dek, account_key: &AccountKey) -> String {
    let mut nonce = [0; WRAP_NONCE_BYTES];
    fill_random(&mut nonce);
    seal(dek, account_key, &nonce)
}

/// [`wrap_dek`] with a caller-chosen nonce, for the frozen vector tests only. Reusing a nonce
/// under the same account key breaks XSalsa20-Poly1305, so app code must never call this.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn wrap_dek_with_nonce(
    dek: &Dek,
    account_key: &AccountKey,
    nonce: &[u8; WRAP_NONCE_BYTES],
) -> String {
    seal(dek, account_key, nonce)
}

/// Crate-private: the item formats (`crate::items`) draw their own nonces for each seal.
pub(crate) fn seal(dek: &Dek, account_key: &AccountKey, nonce: &[u8; WRAP_NONCE_BYTES]) -> String {
    // Sized for tag16 ‖ ct32 up front, so making room for the tag cannot reallocate and leave
    // a copy of the DEK in freed memory; encryption overwrites the DEK in place.
    let mut boxed = Vec::with_capacity(XSalsa20Poly1305::TAG_SIZE + KEY_BYTES);
    boxed.extend_from_slice(dek.secret_bytes());
    // `crypto_secretbox`'s combined output is libsodium's `_easy` layout, tag16 ‖ ct; the
    // `dek_wrap.json` vectors pin this.
    XSalsa20Poly1305::new(account_key.secret_bytes().into())
        .encrypt_in_place(Nonce::from_slice(nonce), b"", &mut boxed)
        // Only a message over the cipher's length limit fails; a DEK is 32 bytes.
        .expect("32-byte DEK within the XSalsa20-Poly1305 length limit");
    format!("{}:{}", b64url_encode(&boxed), b64url_encode(nonce))
}

/// Unwraps a DEK the way the website does: split on `':'` and use the first two parts
/// (anything after a second `':'` is ignored; no `':'` is `MissingSeparator`), decode both
/// strictly, open the secretbox. Unlike the website, the opened key must be exactly 32 bytes.
pub fn unwrap_dek(wrapped: &str, account_key: &AccountKey) -> Result<Dek, CryptoError> {
    let mut parts = wrapped.split(':');
    let (Some(boxed), Some(nonce)) = (parts.next(), parts.next()) else {
        return Err(CryptoError::MissingSeparator);
    };
    let boxed = b64url_decode(boxed)?;
    let nonce = b64url_decode(nonce)?;
    if nonce.len() != WRAP_NONCE_BYTES {
        return Err(CryptoError::BadLength);
    }
    let opened = Zeroizing::new(
        XSalsa20Poly1305::new(account_key.secret_bytes().into())
            .decrypt(Nonce::from_slice(&nonce), boxed.as_slice())
            .map_err(|_| CryptoError::Decrypt)?,
    );
    if opened.len() != KEY_BYTES {
        return Err(CryptoError::BadLength);
    }
    let mut dek = zeroed_secret();
    dek.copy_from_slice(&opened);
    Ok(Dek::from_secret(dek))
}
