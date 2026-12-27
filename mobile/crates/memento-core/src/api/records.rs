//! The items the list, create and update routes answer with, read leniently from JSON (protocol
//! doc §4). The server returns whole Mongoose documents and its shapes drift between
//! collections and versions, so each record is read field by field:
//!
//! - unknown fields are ignored;
//! - `metadata.version` missing (a legacy row, or a collection that never had one) counts as 1;
//! - `folderId` is a string, an object `{_id: …}` (a populated folder) or null/missing;
//! - a link's `encryptedNotes` is a string or, as the schema stores it, an array of strings
//!   (the first non-empty element is taken: the clients write exactly one);
//! - times are kept as the server's strings, never reformatted (a delta cursor must be
//!   byte-for-byte what the server sent).
//!
//! Records hold only plaintext metadata and ciphertext (never keys or decrypted content).
//! Their `Debug` prints `<redacted>` for the encrypted fields all the same: an item saved by an
//! old client can hold legacy plaintext there.

use std::fmt;

use serde_json::{Map, Value};

use super::ApiError;

/// What every item has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    pub id: String,
    /// `metadata.version`, 1 when missing. Send it back as `expectedVersion` on an update.
    pub version: u64,
    pub created_at: String,
    pub updated_at: String,
    pub folder_id: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct NoteRecord {
    pub meta: Meta,
    /// The plaintext label (the real title is inside the encrypted envelope).
    pub title: String,
    pub encrypted_content: Option<String>,
}

/// One vault field as the server stores it: its name and type in plaintext, its value
/// encrypted.
#[derive(Clone, PartialEq, Eq)]
pub struct VaultField {
    pub name: String,
    pub encrypted_value: String,
    pub field_type: String,
    pub masked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultRecord {
    pub meta: Meta,
    pub item_type: String,
    pub name: String,
    pub fields: Vec<VaultField>,
    pub is_favorite: bool,
    pub expiration_date: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct PromptRecord {
    pub meta: Meta,
    pub title: String,
    pub description: Option<String>,
    pub encrypted_prompt_text: Option<String>,
    pub category: Option<String>,
    pub is_favorite: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct LinkRecord {
    pub meta: Meta,
    pub url: String,
    pub title: String,
    pub description: Option<String>,
    pub encrypted_notes: Option<String>,
    pub category: Option<String>,
    pub is_favorite: bool,
}

/// Prints `<redacted>` in place of an encrypted value (or legacy plaintext) in a `Debug`.
pub(crate) struct Redacted;

impl Redacted {
    /// `Some(<redacted>)` or `None`: whether the field is set, never its value.
    pub(crate) fn option<T>(value: &Option<T>) -> Option<Redacted> {
        value.as_ref().map(|_| Redacted)
    }
}

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

impl fmt::Debug for NoteRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NoteRecord")
            .field("meta", &self.meta)
            .field("title", &self.title)
            .field(
                "encrypted_content",
                &Redacted::option(&self.encrypted_content),
            )
            .finish()
    }
}

impl fmt::Debug for VaultField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VaultField")
            .field("name", &self.name)
            .field("encrypted_value", &Redacted)
            .field("field_type", &self.field_type)
            .field("masked", &self.masked)
            .finish()
    }
}

impl fmt::Debug for PromptRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PromptRecord")
            .field("meta", &self.meta)
            .field("title", &self.title)
            .field("description", &self.description)
            .field(
                "encrypted_prompt_text",
                &Redacted::option(&self.encrypted_prompt_text),
            )
            .field("category", &self.category)
            .field("is_favorite", &self.is_favorite)
            .finish()
    }
}

impl fmt::Debug for LinkRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinkRecord")
            .field("meta", &self.meta)
            .field("url", &self.url)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("encrypted_notes", &Redacted::option(&self.encrypted_notes))
            .field("category", &self.category)
            .field("is_favorite", &self.is_favorite)
            .finish()
    }
}

fn object(value: &Value) -> Result<&Map<String, Value>, ApiError> {
    value.as_object().ok_or(ApiError::Decode)
}

fn string(m: &Map<String, Value>, key: &str) -> Option<String> {
    m.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn non_empty(m: &Map<String, Value>, key: &str) -> Option<String> {
    string(m, key).filter(|s| !s.is_empty())
}

fn flag(m: &Map<String, Value>, key: &str) -> bool {
    m.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn meta(m: &Map<String, Value>) -> Result<Meta, ApiError> {
    let id = non_empty(m, "_id").ok_or(ApiError::Decode)?;
    let version = m
        .get("metadata")
        .and_then(|metadata| metadata.get("version"))
        .and_then(Value::as_u64)
        .filter(|v| *v >= 1)
        .unwrap_or(1);
    let folder_id = match m.get("folderId") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Object(folder)) => non_empty(folder, "_id"),
        _ => None,
    };
    let tags = m
        .get("tags")
        .and_then(Value::as_array)
        .map(|tags| {
            tags.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    Ok(Meta {
        id,
        version,
        created_at: string(m, "createdAt").unwrap_or_default(),
        updated_at: string(m, "updatedAt").unwrap_or_default(),
        folder_id,
        tags,
    })
}

pub(crate) fn note(value: &Value) -> Result<NoteRecord, ApiError> {
    let m = object(value)?;
    Ok(NoteRecord {
        meta: meta(m)?,
        title: string(m, "title").unwrap_or_default(),
        encrypted_content: string(m, "encryptedContent"),
    })
}

pub(crate) fn vault(value: &Value) -> Result<VaultRecord, ApiError> {
    let m = object(value)?;
    let fields = m
        .get("fields")
        .and_then(Value::as_array)
        .map(|fields| {
            fields
                .iter()
                .filter_map(Value::as_object)
                .map(|f| VaultField {
                    name: string(f, "name").unwrap_or_default(),
                    encrypted_value: string(f, "encryptedValue").unwrap_or_default(),
                    field_type: string(f, "fieldType").unwrap_or_else(|| "text".to_owned()),
                    masked: flag(f, "masked"),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(VaultRecord {
        meta: meta(m)?,
        item_type: string(m, "type").unwrap_or_default(),
        name: string(m, "name").unwrap_or_default(),
        fields,
        is_favorite: flag(m, "isFavorite"),
        expiration_date: non_empty(m, "expirationDate"),
    })
}

pub(crate) fn prompt(value: &Value) -> Result<PromptRecord, ApiError> {
    let m = object(value)?;
    Ok(PromptRecord {
        meta: meta(m)?,
        title: string(m, "title").unwrap_or_default(),
        description: non_empty(m, "description"),
        encrypted_prompt_text: non_empty(m, "encryptedPromptText"),
        category: non_empty(m, "category"),
        is_favorite: flag(m, "isFavorite"),
    })
}

pub(crate) fn link(value: &Value) -> Result<LinkRecord, ApiError> {
    let m = object(value)?;
    let encrypted_notes = match m.get("encryptedNotes") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(Value::as_str)
            .find(|s| !s.is_empty())
            .map(str::to_owned),
        _ => None,
    };
    Ok(LinkRecord {
        meta: meta(m)?,
        url: string(m, "url").unwrap_or_default(),
        title: string(m, "title").unwrap_or_default(),
        description: non_empty(m, "description"),
        encrypted_notes,
        category: non_empty(m, "category"),
        is_favorite: flag(m, "isFavorite"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEGACY: &str = "legacy plaintext hunter2";

    fn meta() -> Meta {
        Meta {
            id: "6730aaaaaaaaaaaaaaaaaaaa".to_owned(),
            version: 1,
            created_at: String::new(),
            updated_at: String::new(),
            folder_id: None,
            tags: Vec::new(),
        }
    }

    #[test]
    fn debug_never_prints_encrypted_or_legacy_values() {
        let vault = VaultRecord {
            meta: meta(),
            item_type: "login".to_owned(),
            name: "Example".to_owned(),
            fields: vec![VaultField {
                name: "password".to_owned(),
                encrypted_value: LEGACY.to_owned(),
                field_type: "password".to_owned(),
                masked: true,
            }],
            is_favorite: false,
            expiration_date: None,
        };
        let debug = format!("{vault:?}");
        assert!(!debug.contains("hunter2"), "{debug}");
        // The plaintext metadata is still there to debug with.
        assert!(
            debug.contains("Example") && debug.contains("password"),
            "{debug}"
        );

        let note = NoteRecord {
            meta: meta(),
            title: "T".to_owned(),
            encrypted_content: Some(LEGACY.to_owned()),
        };
        let prompt = PromptRecord {
            meta: meta(),
            title: "T".to_owned(),
            description: None,
            encrypted_prompt_text: Some(LEGACY.to_owned()),
            category: None,
            is_favorite: false,
        };
        let link = LinkRecord {
            meta: meta(),
            url: "https://a.test".to_owned(),
            title: "T".to_owned(),
            description: None,
            encrypted_notes: Some(LEGACY.to_owned()),
            category: None,
            is_favorite: false,
        };
        for debug in [
            format!("{note:?}"),
            format!("{prompt:?}"),
            format!("{link:?}"),
        ] {
            assert!(!debug.contains("hunter2"), "{debug}");
            assert!(debug.contains("<redacted>"), "{debug}");
        }
    }
}
