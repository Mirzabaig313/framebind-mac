//! Note `encryptedContent` (formats §6.1): the v2 envelope, a JSON string of
//! `{version: 2, wrappedDek, title, content, ocrText?, folderId?, tags, createdAt, updatedAt}`
//! with `title`, `content` and `ocrText` each an [`EncryptedField`] under the note's own DEK and
//! `wrappedDek` that DEK wrapped under the account key.
//!
//! Mirrors `decryptServerNote`, `createNote` and `updateNote` in
//! `website/src/features/notes/hooks/useNotes.ts`.

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::{RawValue, to_raw_value};
use zeroize::Zeroizing;

use super::{is_truthy, random_nonce};
use crate::crypto::dek::seal as wrap_with_nonce;
use crate::crypto::field::{FIELD_NONCE_BYTES, seal as encrypt_with_nonce};
use crate::crypto::{AccountKey, CryptoError, Dek, EncryptedField, decrypt_field, unwrap_dek};

/// The envelope `version` the clients write. Reading does not check it, like the website.
pub const NOTE_ENVELOPE_VERSION: u32 = 2;

/// A note's decrypted text. Every string wipes itself on drop (see the [module
/// docs](super) for the copies a caller makes).
pub struct NoteBody {
    /// The note's real title (the top-level plaintext `title` is only a label for the server).
    pub title: Zeroizing<String>,
    /// The editor's HTML or Markdown.
    pub content: Zeroizing<String>,
    /// Text recognised in a scanned image, when the note has any.
    pub ocr_text: Option<Zeroizing<String>>,
}

impl NoteBody {
    /// A body from plain strings; they are moved into wiping wrappers.
    pub fn new(title: String, content: String, ocr_text: Option<String>) -> Self {
        Self {
            title: Zeroizing::new(title),
            content: Zeroizing::new(content),
            ocr_text: ocr_text.map(Zeroizing::new),
        }
    }
}

/// Never prints the plaintext.
impl fmt::Debug for NoteBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NoteBody(<redacted>)")
    }
}

/// The parsed envelope. It holds only ciphertext and the metadata the formats keep in
/// plaintext (folder, tags, timestamps), so it may be kept and printed.
///
/// Like the website's `decryptServerNote`, reading checks only what opening needs: `wrappedDek`
/// (a string), `title` and `content` (encrypted fields) and `ocrText` (an encrypted field when
/// it is JavaScript-truthy, otherwise ignored). Every top-level field, `version`, `folderId`,
/// `tags`, the timestamps and fields from newer clients included, is kept as its exact JSON
/// text in its original order, so a missing field stays missing and an unexpected type is
/// written back unchanged, as the website's `{ ...existingNoteEnvelope, … }` does. A repeated
/// key keeps its first position and its last value, as `JSON.parse` does.
///
/// The website shows a note's folder, tags and dates from the server's note document, never
/// from the envelope: the envelope copies can be stale (a bulk move or tag change updates only
/// the server document). Use the accessors below for inspection only, and pass the server's
/// folder and tags to [`seal_note_edit`].
///
/// It reads and writes only through `serde_json`.
#[derive(Clone, Debug)]
pub struct NoteEnvelope {
    /// Every top-level field, in envelope order, as raw JSON.
    fields: Vec<(String, Box<RawValue>)>,
    wrapped_dek: String,
    title: EncryptedField,
    content: EncryptedField,
    ocr_text: Option<EncryptedField>,
}

impl NoteEnvelope {
    /// The note DEK wrapped under the account key (formats §5.2).
    pub fn wrapped_dek(&self) -> &str {
        &self.wrapped_dek
    }

    pub fn title(&self) -> &EncryptedField {
        &self.title
    }

    pub fn content(&self) -> &EncryptedField {
        &self.content
    }

    /// `None` when the envelope has no `ocrText` or a JavaScript-falsy one.
    pub fn ocr_text(&self) -> Option<&EncryptedField> {
        self.ocr_text.as_ref()
    }

    /// The raw JSON text of top-level field `name` (for example `version`, which is not
    /// checked: current clients write the number `2`).
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.get())
    }

    /// Every top-level field's name and raw JSON text, in envelope order.
    pub fn fields(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields
            .iter()
            .map(|(key, value)| (key.as_str(), value.get()))
    }

    /// The fields no current client writes (a newer client's), in envelope order.
    pub fn unknown_fields(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields().filter(|(key, _)| !KNOWN_FIELDS.contains(key))
    }

    /// `folderId` when it is a string. A stale copy: see the type docs.
    pub fn folder_id(&self) -> Option<String> {
        self.typed_field("folderId")
    }

    /// `tags` when it is an array of strings. A stale copy: see the type docs.
    pub fn tags(&self) -> Option<Vec<String>> {
        self.typed_field("tags")
    }

    /// `createdAt` when it is a string.
    pub fn created_at(&self) -> Option<String> {
        self.typed_field("createdAt")
    }

    /// `updatedAt` when it is a string.
    pub fn updated_at(&self) -> Option<String> {
        self.typed_field("updatedAt")
    }

    fn typed_field<T: de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_str(self.field(name)?).ok()
    }

    /// Builds the envelope from its raw fields, checking what opening needs.
    fn from_fields(fields: Vec<(String, Box<RawValue>)>) -> Result<Self, &'static str> {
        let get = |name: &str| {
            fields
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.get())
        };
        let wrapped_dek = get("wrappedDek")
            .and_then(|raw| serde_json::from_str(raw).ok())
            .ok_or("wrappedDek is not a string")?;
        let title = get("title")
            .and_then(|raw| serde_json::from_str(raw).ok())
            .ok_or("title is not an encrypted field")?;
        let content = get("content")
            .and_then(|raw| serde_json::from_str(raw).ok())
            .ok_or("content is not an encrypted field")?;
        // `noteEnvelope.ocrText ? decryptData(noteEnvelope.ocrText, dek) : undefined`.
        let ocr_text = match get("ocrText") {
            Some(raw) if is_truthy_text(raw) => {
                Some(serde_json::from_str(raw).map_err(|_| "ocrText is not an encrypted field")?)
            }
            _ => None,
        };
        Ok(Self {
            fields,
            wrapped_dek,
            title,
            content,
            ocr_text,
        })
    }
}

/// The top-level fields the clients write (formats §6.1).
const KNOWN_FIELDS: [&str; 9] = [
    "version",
    "wrappedDek",
    "title",
    "content",
    "ocrText",
    "folderId",
    "tags",
    "createdAt",
    "updatedAt",
];

fn is_truthy_text(raw: &str) -> bool {
    serde_json::from_str::<&RawValue>(raw).is_ok_and(is_truthy)
}

/// Sets field `name` the way an object literal after a spread does: in place if the envelope
/// has it, otherwise appended.
fn set_field(fields: &mut Vec<(String, Box<RawValue>)>, name: &str, value: Box<RawValue>) {
    match fields.iter_mut().find(|(key, _)| key == name) {
        Some(slot) => slot.1 = value,
        None => fields.push((name.to_owned(), value)),
    }
}

/// `value` as raw JSON. Strings, string lists and encrypted fields always serialise.
fn raw<T: Serialize + ?Sized>(value: &T) -> Box<RawValue> {
    to_raw_value(value).expect("an envelope field serialises to JSON")
}

impl PartialEq for NoteEnvelope {
    /// Two envelopes are equal when their fields are (the typed views derive from them).
    fn eq(&self, other: &Self) -> bool {
        self.fields().eq(other.fields())
    }
}

impl Eq for NoteEnvelope {}

impl Serialize for NoteEnvelope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Fields(&self.fields).serialize(serializer)
    }
}

/// Hand-written rather than derived with `#[serde(flatten)]`: flatten buffers values into
/// serde's own representation, which cannot hold [`RawValue`]; a `serde_json::Map` would
/// re-sort the keys inside an object; and derive rejects a repeated key that `JSON.parse`
/// accepts.
impl<'de> Deserialize<'de> for NoteEnvelope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = deserializer.deserialize_map(FieldsVisitor)?;
        NoteEnvelope::from_fields(fields).map_err(de::Error::custom)
    }
}

struct FieldsVisitor;

impl<'de> Visitor<'de> for FieldsVisitor {
    type Value = Vec<(String, Box<RawValue>)>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a note envelope object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut fields = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value()?;
            set_field(&mut fields, &key, value);
        }
        Ok(fields)
    }
}

/// What a note's `encryptedContent` opened to.
pub enum NoteOpen {
    /// The envelope (keep it: an edit reuses its DEK and unknown fields) and the text. The
    /// envelope is boxed so the other variants stay small.
    Opened {
        envelope: Box<NoteEnvelope>,
        body: NoteBody,
    },
    /// No `encryptedContent` (or an empty one). The website never shows such a note's
    /// server-side text and shows `"[No content]"` instead.
    NoContent,
    /// Not an envelope, or it does not open under this account key (another account's key,
    /// tampered data). The website shows a "cannot decrypt" placeholder, never stored text.
    Undecryptable,
}

/// Never prints the plaintext.
impl fmt::Debug for NoteOpen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Opened { envelope, .. } => f
                .debug_struct("Opened")
                .field("envelope", envelope)
                .finish_non_exhaustive(),
            Self::NoContent => f.write_str("NoContent"),
            Self::Undecryptable => f.write_str("Undecryptable"),
        }
    }
}

/// Opens a note's `encryptedContent` the way the website's `decryptServerNote` does: parse the
/// envelope, unwrap the DEK, decrypt `title`, `content` and, when present, `ocrText`. The
/// envelope `version` is not checked. Any failure is [`NoteOpen::Undecryptable`].
pub fn open_note(encrypted_content: Option<&str>, key: &AccountKey) -> NoteOpen {
    match encrypted_content {
        None | Some("") => NoteOpen::NoContent,
        Some(text) => match open(text, key) {
            Some((envelope, body)) => NoteOpen::Opened {
                envelope: Box::new(envelope),
                body,
            },
            None => NoteOpen::Undecryptable,
        },
    }
}

fn open(encrypted_content: &str, key: &AccountKey) -> Option<(NoteEnvelope, NoteBody)> {
    let envelope: NoteEnvelope = serde_json::from_str(encrypted_content).ok()?;
    let dek = unwrap_dek(&envelope.wrapped_dek, key).ok()?;
    let title = Zeroizing::new(decrypt_field(&envelope.title, &dek).ok()?);
    let content = Zeroizing::new(decrypt_field(&envelope.content, &dek).ok()?);
    let ocr_text = match &envelope.ocr_text {
        Some(field) => Some(Zeroizing::new(decrypt_field(field, &dek).ok()?)),
        None => None,
    };
    let body = NoteBody {
        title,
        content,
        ocr_text,
    };
    Some((envelope, body))
}

/// The fixed nonces and DEK for one note seal, for the frozen vector tests only.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub struct NoteNonces {
    pub wrap: [u8; crate::crypto::dek::WRAP_NONCE_BYTES],
    pub title: [u8; FIELD_NONCE_BYTES],
    pub content: [u8; FIELD_NONCE_BYTES],
    pub ocr_text: [u8; FIELD_NONCE_BYTES],
}

/// The nonces for the fields one seal encrypts. Each seal draws fresh ones; only the vector
/// tests pass fixed ones.
struct FieldNonces {
    title: [u8; FIELD_NONCE_BYTES],
    content: [u8; FIELD_NONCE_BYTES],
    ocr_text: [u8; FIELD_NONCE_BYTES],
}

impl FieldNonces {
    fn random() -> Self {
        Self {
            title: random_nonce(),
            content: random_nonce(),
            ocr_text: random_nonce(),
        }
    }
}

#[cfg(any(test, feature = "test-vectors"))]
impl From<&NoteNonces> for FieldNonces {
    fn from(nonces: &NoteNonces) -> Self {
        Self {
            title: nonces.title,
            content: nonces.content,
            ocr_text: nonces.ocr_text,
        }
    }
}

/// The `encryptedContent` of a new note: a fresh DEK wrapped under `key`, `title` and
/// `content` encrypted under it, `ocrText` only when `body` has non-empty OCR text (the
/// website's create path), `folderId` only when given, and `createdAt` = `updatedAt` =
/// `now_iso` (see [`iso_millis`](super::iso_millis)).
pub fn seal_new_note(
    body: &NoteBody,
    folder_id: Option<&str>,
    tags: &[String],
    now_iso: &str,
    key: &AccountKey,
) -> String {
    let dek = Dek::generate();
    let wrapped_dek = wrap_with_nonce(&dek, key, &random_nonce());
    seal_new(
        body,
        folder_id,
        tags,
        now_iso,
        &dek,
        wrapped_dek,
        &FieldNonces::random(),
    )
}

/// [`seal_new_note`] with a caller-chosen DEK and nonces, for the frozen vector tests only.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn seal_new_note_with_nonces(
    body: &NoteBody,
    folder_id: Option<&str>,
    tags: &[String],
    now_iso: &str,
    key: &AccountKey,
    dek: &Dek,
    nonces: &NoteNonces,
) -> String {
    let wrapped_dek = wrap_with_nonce(dek, key, &nonces.wrap);
    seal_new(
        body,
        folder_id,
        tags,
        now_iso,
        dek,
        wrapped_dek,
        &nonces.into(),
    )
}

fn seal_new(
    body: &NoteBody,
    folder_id: Option<&str>,
    tags: &[String],
    now_iso: &str,
    dek: &Dek,
    wrapped_dek: String,
    nonces: &FieldNonces,
) -> String {
    let dek_bytes = dek.secret_bytes();
    // `JSON.stringify` of the website's object literal: this key order, `undefined` omitted.
    let mut fields = vec![
        ("version".to_owned(), raw(&NOTE_ENVELOPE_VERSION)),
        ("wrappedDek".to_owned(), raw(&wrapped_dek)),
        (
            "title".to_owned(),
            raw(&encrypt_with_nonce(&body.title, dek_bytes, &nonces.title)),
        ),
        (
            "content".to_owned(),
            raw(&encrypt_with_nonce(
                &body.content,
                dek_bytes,
                &nonces.content,
            )),
        ),
    ];
    // The website's create path writes `ocrText` only for truthy (non-empty) text.
    if let Some(text) = body.ocr_text.as_deref().filter(|text| !text.is_empty()) {
        let field = encrypt_with_nonce(text, dek_bytes, &nonces.ocr_text);
        fields.push(("ocrText".to_owned(), raw(&field)));
    }
    if let Some(folder_id) = folder_id {
        fields.push(("folderId".to_owned(), raw(folder_id)));
    }
    fields.push(("tags".to_owned(), raw(tags)));
    fields.push(("createdAt".to_owned(), raw(now_iso)));
    fields.push(("updatedAt".to_owned(), raw(now_iso)));
    to_json(&fields)
}

/// The `encryptedContent` after an edit, like the website's `updateNote` with a stored
/// envelope (`{ ...existingNoteEnvelope, title, content, ocrText, folderId, tags, updatedAt }`):
/// every field of `previous` is kept as stored and in place (its `version`, `wrappedDek` and so
/// its DEK, `createdAt`, fields of unexpected types and fields from newer clients), and:
///
/// - `title` and `content` are encrypted again under the same DEK with fresh nonces;
/// - `body.ocr_text`: `Some` (even empty) is encrypted again; `None` keeps `ocrText` as stored,
///   as the website does when an edit does not touch it;
/// - `folder_id`: `Some` sets `folderId`; `None` keeps it as stored (the website's
///   `updates.folderId === undefined`);
/// - `tags` and `updatedAt` (`now_iso`) are always set.
///
/// A field the envelope did not have is appended after the others, as the object literal does.
/// Pass the folder and tags from the server's note document (what the website shows), not the
/// envelope's own copies, which can be stale (see [`NoteEnvelope`]).
///
/// Fails only if `previous`'s `wrappedDek` does not unwrap under `key`.
pub fn seal_note_edit(
    previous: &NoteEnvelope,
    body: &NoteBody,
    folder_id: Option<&str>,
    tags: &[String],
    now_iso: &str,
    key: &AccountKey,
) -> Result<String, CryptoError> {
    seal_edit(
        previous,
        body,
        folder_id,
        tags,
        now_iso,
        key,
        &FieldNonces::random(),
    )
}

/// [`seal_note_edit`] with caller-chosen nonces (`nonces.wrap` is unused), for the frozen
/// vector tests only.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn seal_note_edit_with_nonces(
    previous: &NoteEnvelope,
    body: &NoteBody,
    folder_id: Option<&str>,
    tags: &[String],
    now_iso: &str,
    key: &AccountKey,
    nonces: &NoteNonces,
) -> Result<String, CryptoError> {
    seal_edit(
        previous,
        body,
        folder_id,
        tags,
        now_iso,
        key,
        &nonces.into(),
    )
}

fn seal_edit(
    previous: &NoteEnvelope,
    body: &NoteBody,
    folder_id: Option<&str>,
    tags: &[String],
    now_iso: &str,
    key: &AccountKey,
    nonces: &FieldNonces,
) -> Result<String, CryptoError> {
    let dek = unwrap_dek(&previous.wrapped_dek, key)?;
    let dek_bytes = dek.secret_bytes();
    let mut fields = previous.fields.clone();
    let title = encrypt_with_nonce(&body.title, dek_bytes, &nonces.title);
    set_field(&mut fields, "title", raw(&title));
    let content = encrypt_with_nonce(&body.content, dek_bytes, &nonces.content);
    set_field(&mut fields, "content", raw(&content));
    if let Some(text) = &body.ocr_text {
        let ocr_text = encrypt_with_nonce(text, dek_bytes, &nonces.ocr_text);
        set_field(&mut fields, "ocrText", raw(&ocr_text));
    }
    if let Some(folder_id) = folder_id {
        set_field(&mut fields, "folderId", raw(folder_id));
    }
    set_field(&mut fields, "tags", raw(tags));
    set_field(&mut fields, "updatedAt", raw(now_iso));
    Ok(to_json(&fields))
}

/// Writes envelope fields as a JSON object, in order.
struct Fields<'a>(&'a [(String, Box<RawValue>)]);

impl Serialize for Fields<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

fn to_json(fields: &[(String, Box<RawValue>)]) -> String {
    // String keys and raw JSON that already parsed: cannot fail.
    serde_json::to_string(&Fields(fields)).expect("a note envelope serialises to JSON")
}
