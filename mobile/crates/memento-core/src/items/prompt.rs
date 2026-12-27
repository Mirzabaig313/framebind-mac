//! AI prompt `encryptedPromptText` (formats §6.2): the JSON string of
//! `{"data": EncryptedField under a per-prompt DEK, "wrappedDek": that DEK under the account key}`.
//!
//! Mirrors `encryptPromptText` (`website/src/features/prompts/hooks/usePrompts.ts`) and the read
//! path `decryptPromptForDisplay` / `promptTextForClipboard`
//! (`website/src/features/prompts/lib/promptsText.ts`), with `decryptAIPrompt`'s rule for a
//! document that has no `encryptedPromptText` (`services/ai-prompts-api.ts`).

use std::fmt;

use serde::Serialize;
use serde_json::value::RawValue;
use zeroize::Zeroizing;

use super::{is_truthy, probe_object, random_nonce};
use crate::crypto::dek::seal as wrap_with_nonce;
use crate::crypto::field::{FIELD_NONCE_BYTES, seal as encrypt_with_nonce};
use crate::crypto::{AccountKey, Dek, EncryptedField, decrypt_field, unwrap_dek};

/// A prompt's text for display, copying or editing.
#[derive(PartialEq, Eq)]
pub enum PromptText {
    /// Opened from an encrypted envelope.
    Decrypted(Zeroizing<String>),
    /// Stored before prompts were encrypted (or not an envelope): shown as stored. Saving it
    /// again encrypts it.
    LegacyPlaintext(Zeroizing<String>),
    /// An envelope that does not open (another account's key, tampered data). The website
    /// shows an error and never the stored text.
    Undecryptable,
}

impl PromptText {
    /// The text to show, or `None` for [`PromptText::Undecryptable`].
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Decrypted(text) | Self::LegacyPlaintext(text) => Some(text),
            Self::Undecryptable => None,
        }
    }
}

/// Never prints the text.
impl fmt::Debug for PromptText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Decrypted(_) => "Decrypted(<redacted>)",
            Self::LegacyPlaintext(_) => "LegacyPlaintext(<redacted>)",
            Self::Undecryptable => "Undecryptable",
        })
    }
}

/// Reads a prompt's text from the server's `encryptedPromptText` and (for old imported
/// documents) plaintext `promptText`.
///
/// - No `encryptedPromptText`, or an empty one: `promptText` as stored (`""` if neither).
/// - Not JSON, or JSON that is not an object with a truthy `data` and a string `wrappedDek`
///   (this includes `null` and `42`): the stored text, as legacy plaintext.
/// - Otherwise the envelope: unwrap the DEK and decrypt `data`; any failure is
///   [`PromptText::Undecryptable`].
pub fn open_prompt(
    encrypted_prompt_text: Option<&str>,
    plaintext_prompt_text: Option<&str>,
    key: &AccountKey,
) -> PromptText {
    let stored = match encrypted_prompt_text {
        Some(stored) if !stored.is_empty() => stored,
        _ => return legacy(plaintext_prompt_text.unwrap_or("")),
    };
    // Only `data` and `wrappedDek` are looked at; the rest of a legacy text is never copied.
    let Some([Some(data), Some(wrapped_dek)]) = probe_object(stored, ["data", "wrappedDek"]) else {
        return legacy(stored);
    };
    if !is_truthy(data) || !wrapped_dek.get().starts_with('"') {
        return legacy(stored);
    }
    match open(data, wrapped_dek, key) {
        Some(text) => PromptText::Decrypted(text),
        None => PromptText::Undecryptable,
    }
}

fn legacy(text: &str) -> PromptText {
    PromptText::LegacyPlaintext(Zeroizing::new(text.to_owned()))
}

/// The website's `decryptData(data, unwrapDataEncryptionKey(wrappedDek))`: `wrappedDek` is a
/// string, and `data` must be an object with the string `version` `"v2"` and string
/// `ciphertext` and `nonce`.
fn open(data: &RawValue, wrapped_dek: &RawValue, key: &AccountKey) -> Option<Zeroizing<String>> {
    let wrapped_dek: String = serde_json::from_str(wrapped_dek.get()).ok()?;
    let dek = unwrap_dek(&wrapped_dek, key).ok()?;
    let field: EncryptedField = serde_json::from_str(data.get()).ok()?;
    decrypt_field(&field, &dek).ok().map(Zeroizing::new)
}

/// The `encryptedPromptText` for `text`: a fresh DEK on every call (the website never reuses a
/// prompt's DEK), `{"data":…,"wrappedDek":…}`.
pub fn seal_prompt(text: &str, key: &AccountKey) -> String {
    seal(
        text,
        key,
        &Dek::generate(),
        &random_nonce(),
        &random_nonce(),
    )
}

/// [`seal_prompt`] with a caller-chosen DEK and nonces, for the frozen vector tests only.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn seal_prompt_with_nonces(
    text: &str,
    key: &AccountKey,
    dek: &Dek,
    data_nonce: &[u8; FIELD_NONCE_BYTES],
    wrap_nonce: &[u8; crate::crypto::dek::WRAP_NONCE_BYTES],
) -> String {
    seal(text, key, dek, data_nonce, wrap_nonce)
}

fn seal(
    text: &str,
    key: &AccountKey,
    dek: &Dek,
    data_nonce: &[u8; FIELD_NONCE_BYTES],
    wrap_nonce: &[u8; crate::crypto::dek::WRAP_NONCE_BYTES],
) -> String {
    /// `JSON.stringify({ data, wrappedDek })`, in that key order.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Envelope<'a> {
        data: &'a EncryptedField,
        wrapped_dek: &'a str,
    }
    let data = encrypt_with_nonce(text, dek.secret_bytes(), data_nonce);
    let wrapped_dek = wrap_with_nonce(dek, key, wrap_nonce);
    serde_json::to_string(&Envelope {
        data: &data,
        wrapped_dek: &wrapped_dek,
    })
    .expect("a prompt envelope serialises to JSON")
}
