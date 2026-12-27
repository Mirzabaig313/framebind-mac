//! Vault field `encryptedValue` (formats §6.3): the JSON string of an [`EncryptedField`] under
//! the account key itself (no DEK), with the website's rules for empty, whitespace-only, legacy
//! plaintext and undecryptable values.
//!
//! Mirrors `isEncryptedValue`, `openValue` and `encryptFields`
//! (`website/src/features/vault/lib/vaultFieldCrypto.ts`), the `" "` placeholder in
//! `serverToLocalVaultItem` / `localToServerVaultBody` (`vaultItemConvert.ts`) and the
//! `decryptValue` / `encryptValue` callbacks in `website/src/features/vault/pages/Vault.tsx`.

use std::fmt;

use serde_json::value::RawValue;
use zeroize::Zeroizing;

use super::{is_truthy, probe_object, random_nonce};
use crate::crypto::encoding::js_trim;
use crate::crypto::field::{FIELD_NONCE_BYTES, seal as encrypt_with_nonce};
use crate::crypto::{AccountKey, EncryptedField, decrypt_field};

/// What the website sends for an empty value: the server requires a non-empty string.
pub const EMPTY_PLACEHOLDER: &str = " ";

/// One vault field value, opened.
#[derive(PartialEq, Eq)]
pub enum VaultValue {
    /// The `" "` placeholder (or `""`): an empty value. Never decrypted; saved as `" "`.
    Empty,
    /// Only JavaScript `trim()` whitespace (other than the placeholder): shown and written back
    /// exactly as stored, never decrypted or encrypted (the website's rule).
    Whitespace(Zeroizing<String>),
    /// Opened from an encrypted value. Also what a caller builds for text the user typed.
    Decrypted(Zeroizing<String>),
    /// Stored before every field was encrypted: shown as stored, encrypted on the next save.
    LegacyPlaintext(Zeroizing<String>),
    /// Looks encrypted but does not open (another account's key, tampered, a non-`"v2"`
    /// version). Its plaintext was never known: it is never shown or copied, and a save writes
    /// `stored` back unchanged.
    Undecryptable { stored: String },
}

impl VaultValue {
    /// The text to show, or `None` for [`VaultValue::Undecryptable`].
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Empty => Some(""),
            Self::Whitespace(text) | Self::Decrypted(text) | Self::LegacyPlaintext(text) => {
                Some(text)
            }
            Self::Undecryptable { .. } => None,
        }
    }
}

/// Never prints a value.
impl fmt::Debug for VaultValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "Empty",
            Self::Whitespace(_) => "Whitespace(<redacted>)",
            Self::Decrypted(_) => "Decrypted(<redacted>)",
            Self::LegacyPlaintext(_) => "LegacyPlaintext(<redacted>)",
            Self::Undecryptable { .. } => "Undecryptable { .. }",
        })
    }
}

/// Opens a stored `encryptedValue`.
///
/// - `" "` or `""`: [`VaultValue::Empty`].
/// - Empty after JavaScript `trim()`: [`VaultValue::Whitespace`], verbatim.
/// - Not "looks encrypted" (after trimming it starts with `{`, it parses as JSON, and its
///   `version`, `ciphertext` and `nonce` are all truthy): [`VaultValue::LegacyPlaintext`].
/// - Otherwise decrypted under the account key; any failure (including a `version` other than
///   the string `"v2"`) is [`VaultValue::Undecryptable`] holding the stored text.
pub fn open_vault_value(stored: &str, key: &AccountKey) -> VaultValue {
    if stored.is_empty() || stored == EMPTY_PLACEHOLDER {
        return VaultValue::Empty;
    }
    if js_trim(stored).is_empty() {
        return VaultValue::Whitespace(Zeroizing::new(stored.to_owned()));
    }
    let Some(fields) = looks_encrypted(stored) else {
        return VaultValue::LegacyPlaintext(Zeroizing::new(stored.to_owned()));
    };
    // `decryptData(JSON.parse(value), key)`: only the string version "v2", string ciphertext
    // and nonce; anything else throws, so it is undecryptable.
    let [version, ciphertext, nonce] =
        fields.map(|raw| serde_json::from_str::<String>(raw.get()).ok());
    let field = version
        .zip(ciphertext)
        .zip(nonce)
        .map(|((version, ciphertext), nonce)| EncryptedField {
            version,
            ciphertext,
            nonce,
        });
    match field.and_then(|field| decrypt_field(&field, key).ok()) {
        Some(text) => VaultValue::Decrypted(Zeroizing::new(text)),
        None => VaultValue::Undecryptable {
            stored: stored.to_owned(),
        },
    }
}

/// The website's `isEncryptedValue`: after JavaScript `trim()` the value starts with `{`, the
/// untrimmed value parses as JSON (`JSON.parse` and `serde_json` allow the same surrounding
/// whitespace), and `version`, `ciphertext` and `nonce` are truthy, whatever their type.
/// Returns those three raw values. Only they are looked at: the rest of a value that turns out
/// to be legacy plaintext is never copied.
fn looks_encrypted(stored: &str) -> Option<[&RawValue; 3]> {
    if !js_trim(stored).starts_with('{') {
        return None;
    }
    let [Some(version), Some(ciphertext), Some(nonce)] =
        probe_object(stored, ["version", "ciphertext", "nonce"])?
    else {
        return None;
    };
    let fields = [version, ciphertext, nonce];
    fields.iter().all(|raw| is_truthy(raw)).then_some(fields)
}

/// The `encryptedValue` to send for `value`, as the website's save path writes it.
///
/// - Empty text (and [`VaultValue::Empty`]): `" "`.
/// - Text that is empty after JavaScript `trim()`: the text itself, unencrypted (the website
///   never encrypts such a value).
/// - Any other text ([`VaultValue::Decrypted`], [`VaultValue::LegacyPlaintext`], and
///   [`VaultValue::Whitespace`] if it was built with other text): the JSON of its
///   [`EncryptedField`] under `key`, with a fresh nonce, even if the text itself looks like
///   an encrypted value.
/// - [`VaultValue::Undecryptable`]: `stored`, unchanged.
pub fn seal_vault_value(value: &VaultValue, key: &AccountKey) -> String {
    seal(value, key, random_nonce)
}

/// [`seal_vault_value`] with a caller-chosen nonce, for the frozen vector tests only.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn seal_vault_value_with_nonce(
    value: &VaultValue,
    key: &AccountKey,
    nonce: &[u8; FIELD_NONCE_BYTES],
) -> String {
    seal(value, key, || *nonce)
}

fn seal(
    value: &VaultValue,
    key: &AccountKey,
    nonce: impl FnOnce() -> [u8; FIELD_NONCE_BYTES],
) -> String {
    let as_stored = match value {
        VaultValue::Empty => "",
        VaultValue::Undecryptable { stored } => stored,
        VaultValue::Whitespace(text)
        | VaultValue::Decrypted(text)
        | VaultValue::LegacyPlaintext(text) => {
            if js_trim(text).is_empty() {
                text
            } else {
                let field = encrypt_with_nonce(text, key.secret_bytes(), &nonce());
                return serde_json::to_string(&field)
                    .expect("an EncryptedField serialises to JSON");
            }
        }
    };
    // `localToServerVaultBody`: the server requires a non-empty value.
    if as_stored.is_empty() {
        EMPTY_PLACEHOLDER.to_owned()
    } else {
        as_stored.to_owned()
    }
}
