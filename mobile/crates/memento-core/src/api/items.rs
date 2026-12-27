//! Notes, vault items, AI prompts and links (protocol doc §4): list (by `ids`, or the delta
//! query), create (with an idempotency key), update (with the version check) and delete, plus
//! the deletions feed.
//!
//! ```text
//! list_*(..)     GET    /api/{notes,vault,ai-prompts,links}?limit=..[&ids=..|&updatedSince=..&sinceId=..]
//! create_*(..)   POST   /api/<collection>                Idempotency-Key
//! update_*(..)   PUT    /api/<collection>/<id>           expectedVersion
//! delete_*(..)   DELETE /api/<collection>/<id>           404 is success
//! deletions(..)  GET    /api/sync/deletions?since=..&sinceId=..&limit=..
//! ```
//!
//! The four collections share one implementation over a [`Collection`] description; the
//! public per-type methods are thin wrappers. Reads never use `GET /:id` (it writes usage
//! counters and so syncs to every device): use `ids` or the delta query.
//!
//! An update never sends `attachmentIds` or `outgoingLinkIds` (omitted means "unknown" to the
//! server; `[]` would release every attachment), and a link create never sends `preview`.

use std::fmt;

use serde::Serialize;
use serde_json::{Map, Value};

use super::client::{ApiClient, json_body};
use super::records::{
    self, LinkRecord, Meta, NoteRecord, PromptRecord, Redacted, VaultField, VaultRecord,
};
use super::{ApiError, ConflictReason, HttpRequest, IdempotencyKey, Method};

/// What differs between the four item routes.
struct Collection {
    path: &'static str,
    /// The array key of a list answer.
    list_key: &'static str,
    /// The object key of a create or update answer.
    single_key: &'static str,
    /// The largest `limit` the route accepts.
    max_limit: u32,
    /// Whether the route has the `ids` filter (not vault).
    supports_ids: bool,
    /// Whether create and update bodies must carry `deviceId` (not vault).
    needs_device_id: bool,
}

const NOTES: Collection = Collection {
    path: "/api/notes",
    list_key: "notes",
    single_key: "note",
    max_limit: 1000,
    supports_ids: true,
    needs_device_id: true,
};

const VAULT: Collection = Collection {
    path: "/api/vault",
    list_key: "vaultItems",
    single_key: "vaultItem",
    max_limit: 100,
    supports_ids: false,
    needs_device_id: false,
};

const PROMPTS: Collection = Collection {
    path: "/api/ai-prompts",
    list_key: "aiPrompts",
    single_key: "aiPrompt",
    max_limit: 100,
    supports_ids: true,
    needs_device_id: true,
};

const LINKS: Collection = Collection {
    path: "/api/links",
    list_key: "links",
    single_key: "link",
    max_limit: 100,
    supports_ids: true,
    needs_device_id: true,
};

/// The deletions route's largest `limit`.
const DELETIONS_MAX_LIMIT: u32 = 1000;
/// Most ids one `ids` filter may name.
const MAX_IDS: usize = 100;
/// The longest link URL the server accepts, in characters (its `isLength`, which counts
/// UTF-16 code units; a URL is ASCII once the website has encoded it).
const MAX_URL_LEN: usize = 2000;

/// A list request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListQuery {
    /// Items per page, clamped to 1..=the route's maximum (notes 1000, the others 100), and
    /// raised to at least the number of `ids` when they are given.
    ///
    /// Every response body is capped at 32 MiB, and a page of large items (notes with long
    /// content or attachments listed inline, vault items with many fields) can exceed it at
    /// the route's maximum: the request then fails with
    /// [`NetworkError::TooLarge`](super::NetworkError::TooLarge). The caller must not retry
    /// it as it is: ask again with `limit` halved, down to 1, and carry on from the same
    /// cursor. Only a single item over the cap cannot be read.
    pub limit: u32,
    /// Fetch exactly these items (1 to 100 MongoDB ids, each 24 lowercase hex characters,
    /// else `InvalidInput("ids")`; foreign ids are omitted by the server). Not on the vault
    /// route, and not together with `delta`.
    pub ids: Option<Vec<String>>,
    /// Everything changed after this cursor, oldest first, a page at a time.
    pub delta: Option<DeltaCursor>,
}

/// Where a delta read (or the deletions feed) continues: the last item's `updatedAt` as the
/// server sent it, and its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaCursor {
    pub updated_since: String,
    pub since_id: Option<String>,
}

/// One page of a list answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub has_more: bool,
    /// The server's clock when it started reading (`serverTime`), as sent. The next delta
    /// starts here once every page was read.
    pub server_time: Option<String>,
    /// Where the next page of a delta read starts: the last item's `updatedAt` (as sent) and
    /// id. Set only for a delta query whose answer has `has_more`; `None` otherwise.
    pub next: Option<DeltaCursor>,
}

/// The answer to an update that carried `expectedVersion`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateOutcome<T> {
    /// Saved: the item as the server now has it.
    Updated(T),
    /// The item changed since that version (409 `VERSION_CONFLICT`): the server's current item.
    /// Nothing was saved.
    Conflict(T),
}

/// One page of `GET /api/sync/deletions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionsPage {
    pub deletions: Vec<Deletion>,
    pub has_more: bool,
    pub server_time: String,
    /// The cursor is older than the server keeps records (90 days), or a collection was reset
    /// since it: walk `resync_collections` in full instead of trusting `deletions` alone.
    pub resync_required: bool,
    /// Server collection names: `notes`, `vaultitems`, `aiprompts`, `links`.
    pub resync_collections: Vec<String>,
    /// Where to read the next page from when `has_more`: the last record of this page (the
    /// `since` and `sinceId` to pass). It also counts the `reset` records this list leaves
    /// out, which `resync_collections` already reports.
    pub next: Option<DeltaCursor>,
}

/// One deleted item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deletion {
    /// The record's own id (the `sinceId` cursor of the feed), not the item's.
    pub id: String,
    /// `notes`, `vaultitems`, `aiprompts` or `links`.
    pub collection: String,
    /// The deleted item's id.
    pub entity_id: String,
    pub deleted_at: String,
}

/// A note to create. The website also sends `attachmentIds: []` and `outgoingLinkIds: []`; so
/// does this.
///
/// `Debug` prints `<redacted>` for `encrypted_content`, as for every encrypted field of the
/// request and record types: an old item can hold legacy plaintext there.
#[derive(Clone, PartialEq, Eq)]
pub struct NewNote {
    pub title: String,
    pub encrypted_content: String,
    pub folder_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

/// A note edit. `None` is "not sent"; `folder_id: Some(None)` moves the note out of its folder.
/// There are no attachment or outgoing-link fields on purpose.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct NoteUpdate {
    pub title: Option<String>,
    pub encrypted_content: Option<String>,
    pub folder_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewVaultItem {
    pub item_type: String,
    pub name: String,
    pub fields: Vec<VaultField>,
    pub folder_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub expiration_date: Option<String>,
    pub is_favorite: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VaultUpdate {
    pub item_type: Option<String>,
    pub name: Option<String>,
    pub fields: Option<Vec<VaultField>>,
    pub folder_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
    pub expiration_date: Option<String>,
    pub is_favorite: Option<bool>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct NewPrompt {
    pub title: String,
    pub description: Option<String>,
    pub encrypted_prompt_text: String,
    pub category: Option<String>,
    pub folder_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_favorite: Option<bool>,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct PromptUpdate {
    pub title: Option<String>,
    pub description: Option<String>,
    pub encrypted_prompt_text: Option<String>,
    pub category: Option<String>,
    pub folder_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
    pub is_favorite: Option<bool>,
}

/// A link to save. The client derives the `metadata` the route requires (`domain`, `isSecure`)
/// from `url`, which must start with `http://` or `https://`; `preview` is never sent.
#[derive(Clone, PartialEq, Eq)]
pub struct NewLink {
    pub url: String,
    pub title: String,
    pub description: Option<String>,
    pub encrypted_notes: Option<String>,
    pub category: Option<String>,
    pub platform: Option<String>,
    pub folder_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_favorite: Option<bool>,
}

/// A link edit. A new `url` also sends its derived `metadata`. No attachment-like or `preview`
/// fields.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct LinkUpdate {
    pub url: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub encrypted_notes: Option<String>,
    pub category: Option<String>,
    pub platform: Option<String>,
    pub folder_id: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
    pub is_favorite: Option<bool>,
}

impl fmt::Debug for NewNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewNote")
            .field("title", &self.title)
            .field("encrypted_content", &Redacted)
            .field("folder_id", &self.folder_id)
            .field("tags", &self.tags)
            .finish()
    }
}

impl fmt::Debug for NoteUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NoteUpdate")
            .field("title", &self.title)
            .field(
                "encrypted_content",
                &Redacted::option(&self.encrypted_content),
            )
            .field("folder_id", &self.folder_id)
            .field("tags", &self.tags)
            .finish()
    }
}

impl fmt::Debug for NewPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewPrompt")
            .field("title", &self.title)
            .field("description", &self.description)
            .field("encrypted_prompt_text", &Redacted)
            .field("category", &self.category)
            .field("folder_id", &self.folder_id)
            .field("tags", &self.tags)
            .field("is_favorite", &self.is_favorite)
            .finish()
    }
}

impl fmt::Debug for PromptUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PromptUpdate")
            .field("title", &self.title)
            .field("description", &self.description)
            .field(
                "encrypted_prompt_text",
                &Redacted::option(&self.encrypted_prompt_text),
            )
            .field("category", &self.category)
            .field("folder_id", &self.folder_id)
            .field("tags", &self.tags)
            .field("is_favorite", &self.is_favorite)
            .finish()
    }
}

impl fmt::Debug for NewLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewLink")
            .field("url", &self.url)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("encrypted_notes", &Redacted::option(&self.encrypted_notes))
            .field("category", &self.category)
            .field("platform", &self.platform)
            .field("folder_id", &self.folder_id)
            .field("tags", &self.tags)
            .field("is_favorite", &self.is_favorite)
            .finish()
    }
}

impl fmt::Debug for LinkUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinkUpdate")
            .field("url", &self.url)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("encrypted_notes", &Redacted::option(&self.encrypted_notes))
            .field("category", &self.category)
            .field("platform", &self.platform)
            .field("folder_id", &self.folder_id)
            .field("tags", &self.tags)
            .field("is_favorite", &self.is_favorite)
            .finish()
    }
}

/// The fields of a create or update body, before `deviceId` and `expectedVersion`.
trait ItemBody {
    fn fields(&self) -> Result<Map<String, Value>, ApiError>;
}

fn put<T: Serialize>(m: &mut Map<String, Value>, key: &str, value: &Option<T>) {
    if let Some(value) = value {
        m.insert(
            key.to_owned(),
            serde_json::to_value(value).expect("strings, bools and lists serialize"),
        );
    }
}

/// `Some(None)` is `null`: "no folder".
fn put_folder(m: &mut Map<String, Value>, folder: &Option<Option<String>>) {
    if let Some(folder) = folder {
        m.insert(
            "folderId".to_owned(),
            folder.clone().map_or(Value::Null, Value::String),
        );
    }
}

fn put_fields(m: &mut Map<String, Value>, fields: &[VaultField]) {
    let fields = fields
        .iter()
        .map(|f| {
            // The server needs a value of at least one character: the website's `" "`.
            let value = if f.encrypted_value.is_empty() {
                " "
            } else {
                &f.encrypted_value
            };
            serde_json::json!({
                "name": f.name,
                "encryptedValue": value,
                "fieldType": f.field_type,
                "masked": f.masked,
            })
        })
        .collect();
    m.insert("fields".to_owned(), Value::Array(fields));
}

/// The `domain` (lowercase host) and `isSecure` (`https`) the link routes require, from a URL
/// with an `http` or `https` scheme. As WHATWG URL parses these special schemes, the
/// authority ends at the first `/`, `\`, `?` or `#`.
///
/// Known difference from the website: an internationalized host is lowercased but not
/// converted to punycode (the website's `new URL(..).hostname` sends `xn--…`), so the same
/// link saved from both stores two spellings of its domain. `domain` is display metadata only.
fn link_metadata(url: &str) -> Result<Value, ApiError> {
    if url.chars().count() > MAX_URL_LEN {
        return Err(ApiError::InvalidInput("url"));
    }
    let (scheme, rest) = url.split_once("://").ok_or(ApiError::InvalidInput("url"))?;
    let is_secure = if scheme.eq_ignore_ascii_case("https") {
        true
    } else if scheme.eq_ignore_ascii_case("http") {
        false
    } else {
        return Err(ApiError::InvalidInput("url"));
    };
    let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or_default();
    // Drop `user:password@`, then the port; an IPv6 literal keeps its brackets.
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let host = if host_port.starts_with('[') {
        host_port.find(']').map(|end| &host_port[..=end])
    } else {
        host_port.split(':').next()
    }
    .filter(|host| !host.is_empty())
    .ok_or(ApiError::InvalidInput("url"))?;
    Ok(serde_json::json!({ "domain": host.to_ascii_lowercase(), "isSecure": is_secure }))
}

impl ItemBody for NewNote {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        m.insert("title".to_owned(), self.title.clone().into());
        m.insert(
            "encryptedContent".to_owned(),
            self.encrypted_content.clone().into(),
        );
        put(&mut m, "folderId", &self.folder_id);
        put(&mut m, "tags", &self.tags);
        m.insert("attachmentIds".to_owned(), Value::Array(Vec::new()));
        m.insert("outgoingLinkIds".to_owned(), Value::Array(Vec::new()));
        Ok(m)
    }
}

impl ItemBody for NoteUpdate {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        put(&mut m, "title", &self.title);
        put(&mut m, "encryptedContent", &self.encrypted_content);
        put_folder(&mut m, &self.folder_id);
        put(&mut m, "tags", &self.tags);
        Ok(m)
    }
}

impl ItemBody for NewVaultItem {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        m.insert("type".to_owned(), self.item_type.clone().into());
        m.insert("name".to_owned(), self.name.clone().into());
        put_fields(&mut m, &self.fields);
        put(&mut m, "folderId", &self.folder_id);
        put(&mut m, "tags", &self.tags);
        put(&mut m, "expirationDate", &self.expiration_date);
        put(&mut m, "isFavorite", &self.is_favorite);
        Ok(m)
    }
}

impl ItemBody for VaultUpdate {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        put(&mut m, "type", &self.item_type);
        put(&mut m, "name", &self.name);
        if let Some(fields) = &self.fields {
            put_fields(&mut m, fields);
        }
        put_folder(&mut m, &self.folder_id);
        put(&mut m, "tags", &self.tags);
        put(&mut m, "expirationDate", &self.expiration_date);
        put(&mut m, "isFavorite", &self.is_favorite);
        Ok(m)
    }
}

impl ItemBody for NewPrompt {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        m.insert("title".to_owned(), self.title.clone().into());
        put(&mut m, "description", &self.description);
        m.insert(
            "encryptedPromptText".to_owned(),
            self.encrypted_prompt_text.clone().into(),
        );
        put(&mut m, "category", &self.category);
        put(&mut m, "folderId", &self.folder_id);
        put(&mut m, "tags", &self.tags);
        put(&mut m, "isFavorite", &self.is_favorite);
        Ok(m)
    }
}

impl ItemBody for PromptUpdate {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        put(&mut m, "title", &self.title);
        put(&mut m, "description", &self.description);
        put(&mut m, "encryptedPromptText", &self.encrypted_prompt_text);
        put(&mut m, "category", &self.category);
        put_folder(&mut m, &self.folder_id);
        put(&mut m, "tags", &self.tags);
        put(&mut m, "isFavorite", &self.is_favorite);
        Ok(m)
    }
}

impl ItemBody for NewLink {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        m.insert("url".to_owned(), self.url.clone().into());
        m.insert("title".to_owned(), self.title.clone().into());
        put(&mut m, "description", &self.description);
        put(&mut m, "encryptedNotes", &self.encrypted_notes);
        put(&mut m, "category", &self.category);
        put(&mut m, "platform", &self.platform);
        put(&mut m, "folderId", &self.folder_id);
        put(&mut m, "tags", &self.tags);
        put(&mut m, "isFavorite", &self.is_favorite);
        m.insert("metadata".to_owned(), link_metadata(&self.url)?);
        Ok(m)
    }
}

impl ItemBody for LinkUpdate {
    fn fields(&self) -> Result<Map<String, Value>, ApiError> {
        let mut m = Map::new();
        if let Some(url) = &self.url {
            m.insert("url".to_owned(), url.clone().into());
            m.insert("metadata".to_owned(), link_metadata(url)?);
        }
        put(&mut m, "title", &self.title);
        put(&mut m, "description", &self.description);
        put(&mut m, "encryptedNotes", &self.encrypted_notes);
        put(&mut m, "category", &self.category);
        put(&mut m, "platform", &self.platform);
        put_folder(&mut m, &self.folder_id);
        put(&mut m, "tags", &self.tags);
        put(&mut m, "isFavorite", &self.is_favorite);
        Ok(m)
    }
}

/// `value` with everything outside the unreserved set (`A-Za-z0-9-._~`) as `%XX`.
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// A MongoDB object id as the server writes it: 24 lowercase hex characters.
fn is_object_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn list_path(c: &Collection, q: &ListQuery) -> Result<String, ApiError> {
    // Every id named must fit on the one page (at most 100 ids, below every route's maximum).
    let at_least = q
        .ids
        .as_ref()
        .map_or(1, |ids| u32::try_from(ids.len()).unwrap_or(u32::MAX).max(1));
    let limit = q.limit.max(at_least).clamp(1, c.max_limit);
    let mut path = format!("{}?limit={limit}", c.path);
    match (&q.ids, &q.delta) {
        (Some(_), Some(_)) => return Err(ApiError::InvalidInput("ids_with_delta")),
        (Some(ids), None) => {
            if !c.supports_ids
                || ids.is_empty()
                || ids.len() > MAX_IDS
                || !ids.iter().all(|id| is_object_id(id))
            {
                return Err(ApiError::InvalidInput("ids"));
            }
            path.push_str("&ids=");
            path.push_str(&ids.join(","));
        }
        (None, Some(cursor)) => {
            path.push_str("&updatedSince=");
            path.push_str(&encode(&cursor.updated_since));
            if let Some(since_id) = &cursor.since_id {
                path.push_str("&sinceId=");
                path.push_str(&encode(since_id));
            }
        }
        (None, None) => {}
    }
    Ok(path)
}

fn item_path(c: &Collection, id: &str) -> Result<String, ApiError> {
    if id.is_empty() {
        return Err(ApiError::InvalidInput("id"));
    }
    Ok(format!("{}/{}", c.path, encode(id)))
}

impl ApiClient {
    /// One page of a list. In delta mode every item must have a non-empty `updatedAt` (the
    /// cursor is built from it), else the page is [`ApiError::Decode`].
    fn list_in<T: HasMeta>(
        &self,
        c: &Collection,
        q: &ListQuery,
        parse: fn(&Value) -> Result<T, ApiError>,
    ) -> Result<Page<T>, ApiError> {
        let resp = self.authorized(HttpRequest::new(Method::Get, list_path(c, q)?))?;
        let answer: Value = serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)?;
        let items = answer
            .get(c.list_key)
            .and_then(Value::as_array)
            .ok_or(ApiError::Decode)?
            .iter()
            .map(parse)
            .collect::<Result<Vec<T>, ApiError>>()?;
        let delta = q.delta.is_some();
        if delta && items.iter().any(|item| item.meta().updated_at.is_empty()) {
            return Err(ApiError::Decode);
        }
        let has_more = answer
            .pointer("/pagination/hasMore")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let next = (delta && has_more)
            .then(|| items.last())
            .flatten()
            .map(|last| DeltaCursor {
                updated_since: last.meta().updated_at.clone(),
                since_id: Some(last.meta().id.clone()),
            });
        Ok(Page {
            items,
            has_more,
            server_time: answer
                .get("serverTime")
                .and_then(Value::as_str)
                .map(str::to_owned),
            next,
        })
    }

    /// The body of a create or update: the item's fields, `deviceId` where the route wants it,
    /// and `expectedVersion` when given.
    fn request_body(
        &self,
        c: &Collection,
        body: &dyn ItemBody,
        expected_version: Option<u64>,
    ) -> Result<zeroize::Zeroizing<Vec<u8>>, ApiError> {
        let mut m = body.fields()?;
        if c.needs_device_id {
            m.insert(
                "deviceId".to_owned(),
                self.config.device().device_id().into(),
            );
        }
        if let Some(version) = expected_version {
            m.insert("expectedVersion".to_owned(), version.into());
        }
        Ok(json_body(&Value::Object(m)))
    }

    fn create_in<T>(
        &self,
        c: &Collection,
        body: &dyn ItemBody,
        key: &IdempotencyKey,
        parse: fn(&Value) -> Result<T, ApiError>,
    ) -> Result<T, ApiError> {
        let req = HttpRequest::new(Method::Post, c.path)
            .with_header(
                "Idempotency-Key",
                zeroize::Zeroizing::new(key.as_str().to_owned()),
            )
            .with_json_body(self.request_body(c, body, None)?);
        // A 2xx with `Idempotent-Replayed` is the stored answer of the same create: a success.
        // 409 `IDEMPOTENCY_IN_PROGRESS` is returned: retry later with the same key.
        let resp = self.authorized(req)?;
        single(c, &resp.body, parse)
    }

    fn update_in<T>(
        &self,
        c: &Collection,
        id: &str,
        body: &dyn ItemBody,
        expected_version: u64,
        parse: fn(&Value) -> Result<T, ApiError>,
    ) -> Result<UpdateOutcome<T>, ApiError> {
        if expected_version < 1 {
            return Err(ApiError::InvalidInput("expected_version"));
        }
        let req = HttpRequest::new(Method::Put, item_path(c, id)?)
            .with_json_body(self.request_body(c, body, Some(expected_version))?);
        let resp = self.send_authorized(req)?;
        if resp.is_success() {
            return single(c, &resp.body, parse).map(UpdateOutcome::Updated);
        }
        match ApiError::from_response(&resp) {
            ApiError::Conflict(ConflictReason::VersionConflict) => {
                let answer: Value =
                    serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)?;
                let current = answer.get("current").ok_or(ApiError::Decode)?;
                parse(current).map(UpdateOutcome::Conflict)
            }
            other => Err(other),
        }
    }

    /// Any 404 is a success: the item is gone either way (the delete routes take no folder).
    fn delete_in(&self, c: &Collection, id: &str) -> Result<(), ApiError> {
        match self.authorized(HttpRequest::new(Method::Delete, item_path(c, id)?)) {
            Ok(_) | Err(ApiError::NotFound(_)) => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub fn list_notes(&self, q: &ListQuery) -> Result<Page<NoteRecord>, ApiError> {
        self.list_in(&NOTES, q, records::note)
    }

    /// Creates the note. Send the same `key` again on every retry of this create.
    pub fn create_note(&self, n: &NewNote, key: &IdempotencyKey) -> Result<NoteRecord, ApiError> {
        self.create_in(&NOTES, n, key, records::note)
    }

    /// Saves the edit if the note is still at `expected_version` (its `meta.version`).
    pub fn update_note(
        &self,
        id: &str,
        n: &NoteUpdate,
        expected_version: u64,
    ) -> Result<UpdateOutcome<NoteRecord>, ApiError> {
        self.update_in(&NOTES, id, n, expected_version, records::note)
    }

    /// Deletes the note. A note that is already gone (404) is a success.
    pub fn delete_note(&self, id: &str) -> Result<(), ApiError> {
        self.delete_in(&NOTES, id)
    }

    pub fn list_vault(&self, q: &ListQuery) -> Result<Page<VaultRecord>, ApiError> {
        self.list_in(&VAULT, q, records::vault)
    }

    pub fn create_vault_item(
        &self,
        n: &NewVaultItem,
        key: &IdempotencyKey,
    ) -> Result<VaultRecord, ApiError> {
        self.create_in(&VAULT, n, key, records::vault)
    }

    pub fn update_vault_item(
        &self,
        id: &str,
        n: &VaultUpdate,
        expected_version: u64,
    ) -> Result<UpdateOutcome<VaultRecord>, ApiError> {
        self.update_in(&VAULT, id, n, expected_version, records::vault)
    }

    pub fn delete_vault_item(&self, id: &str) -> Result<(), ApiError> {
        self.delete_in(&VAULT, id)
    }

    pub fn list_prompts(&self, q: &ListQuery) -> Result<Page<PromptRecord>, ApiError> {
        self.list_in(&PROMPTS, q, records::prompt)
    }

    pub fn create_prompt(
        &self,
        n: &NewPrompt,
        key: &IdempotencyKey,
    ) -> Result<PromptRecord, ApiError> {
        self.create_in(&PROMPTS, n, key, records::prompt)
    }

    pub fn update_prompt(
        &self,
        id: &str,
        n: &PromptUpdate,
        expected_version: u64,
    ) -> Result<UpdateOutcome<PromptRecord>, ApiError> {
        self.update_in(&PROMPTS, id, n, expected_version, records::prompt)
    }

    pub fn delete_prompt(&self, id: &str) -> Result<(), ApiError> {
        self.delete_in(&PROMPTS, id)
    }

    pub fn list_links(&self, q: &ListQuery) -> Result<Page<LinkRecord>, ApiError> {
        self.list_in(&LINKS, q, records::link)
    }

    /// Saves the link. A URL this account already saved is
    /// [`ApiError::DuplicateUrl`] with the existing item's id.
    pub fn create_link(&self, n: &NewLink, key: &IdempotencyKey) -> Result<LinkRecord, ApiError> {
        self.create_in(&LINKS, n, key, records::link)
    }

    pub fn update_link(
        &self,
        id: &str,
        n: &LinkUpdate,
        expected_version: u64,
    ) -> Result<UpdateOutcome<LinkRecord>, ApiError> {
        self.update_in(&LINKS, id, n, expected_version, records::link)
    }

    pub fn delete_link(&self, id: &str) -> Result<(), ApiError> {
        self.delete_in(&LINKS, id)
    }

    /// The deletions after the cursor `since` (and `since_id`), oldest first, at most `limit`
    /// (clamped to 1..=1000). `since` is an ISO time exactly as the server sent it.
    pub fn deletions(
        &self,
        since: &str,
        since_id: Option<&str>,
        limit: u32,
    ) -> Result<DeletionsPage, ApiError> {
        let mut path = format!("/api/sync/deletions?since={}", encode(since));
        if let Some(since_id) = since_id {
            path.push_str("&sinceId=");
            path.push_str(&encode(since_id));
        }
        path.push_str(&format!("&limit={}", limit.clamp(1, DELETIONS_MAX_LIMIT)));
        let resp = self.authorized(HttpRequest::new(Method::Get, path))?;
        let answer: Value = serde_json::from_slice(&resp.body).map_err(|_| ApiError::Decode)?;
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);

        let records = answer
            .get("deletions")
            .and_then(Value::as_array)
            .ok_or(ApiError::Decode)?;
        let mut deletions = Vec::with_capacity(records.len());
        let mut next = None;
        for record in records {
            let id = text(record, "id").ok_or(ApiError::Decode)?;
            let deleted_at = text(record, "deletedAt").ok_or(ApiError::Decode)?;
            next = Some(DeltaCursor {
                updated_since: deleted_at.clone(),
                since_id: Some(id.clone()),
            });
            // A `reset` record has no item: `resync_collections` reports it.
            if let Some(entity_id) = text(record, "entityId") {
                deletions.push(Deletion {
                    id,
                    collection: text(record, "collection").ok_or(ApiError::Decode)?,
                    entity_id,
                    deleted_at,
                });
            }
        }
        let resync_collections = answer
            .get("resyncCollections")
            .and_then(Value::as_array)
            .map(|names| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        Ok(DeletionsPage {
            deletions,
            has_more: answer
                .get("hasMore")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            server_time: text(&answer, "serverTime").ok_or(ApiError::Decode)?,
            resync_required: answer
                .get("resyncRequired")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            resync_collections,
            next,
        })
    }
}

/// The record types' common part, for the delta cursor.
trait HasMeta {
    fn meta(&self) -> &Meta;
}

impl HasMeta for NoteRecord {
    fn meta(&self) -> &Meta {
        &self.meta
    }
}

impl HasMeta for VaultRecord {
    fn meta(&self) -> &Meta {
        &self.meta
    }
}

impl HasMeta for PromptRecord {
    fn meta(&self) -> &Meta {
        &self.meta
    }
}

impl HasMeta for LinkRecord {
    fn meta(&self) -> &Meta {
        &self.meta
    }
}

/// The item under the collection's object key of a create or update answer.
fn single<T>(
    c: &Collection,
    body: &[u8],
    parse: fn(&Value) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    let answer: Value = serde_json::from_slice(body).map_err(|_| ApiError::Decode)?;
    parse(answer.get(c.single_key).ok_or(ApiError::Decode)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::NotFoundReason;
    use crate::api::mock::{ScriptedTransport, Step, refresh_step, reply, resumed_client};

    const ID: &str = "6730aaaaaaaaaaaaaaaaaaaa";

    /// A client whose first request is already authorized, and the transport's script.
    fn client(steps: impl IntoIterator<Item = Step>) -> (ApiClient, ScriptedTransport) {
        let transport = ScriptedTransport::new([refresh_step()]);
        transport.push(steps);
        (resumed_client(&transport), transport)
    }

    fn note_json(version: Option<u64>, extra: &str) -> String {
        let metadata = version.map_or(String::new(), |v| {
            format!(r#""metadata":{{"version":{v}}},"#)
        });
        format!(
            r#"{{"_id":"{ID}",{metadata}{extra}"title":"T","encryptedContent":"ct","tags":["a"],"createdAt":"2026-11-10T10:00:00.000Z","updatedAt":"2026-11-10T10:00:01.000Z","userId":"u","__v":0}}"#
        )
    }

    fn page_of(q: &ListQuery) -> ListQuery {
        q.clone()
    }

    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("{i:024x}")).collect()
    }

    fn list_query(limit: u32) -> ListQuery {
        ListQuery {
            limit,
            ids: None,
            delta: None,
        }
    }

    #[test]
    fn note_update_body_has_no_attachment_or_link_ids() {
        let update = NoteUpdate {
            title: Some("T".to_owned()),
            encrypted_content: Some("ct".to_owned()),
            folder_id: Some(Some("f1".to_owned())),
            tags: Some(vec!["a".to_owned()]),
        };
        let answer = format!(r#"{{"message":"ok","note":{}}}"#, note_json(Some(2), ""));
        let (client, transport) = client([Step::new(
            Method::Put,
            "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
            Some(&[
                "title",
                "encryptedContent",
                "folderId",
                "tags",
                "deviceId",
                "expectedVersion",
            ]),
            reply(200, &answer),
        )]);
        client.update_note(ID, &update, 1).expect("update");
        // Even an empty edit never names them.
        let answer = format!(r#"{{"note":{}}}"#, note_json(Some(3), ""));
        transport.push([Step::new(
            Method::Put,
            "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
            Some(&["deviceId", "expectedVersion"]),
            reply(200, &answer),
        )]);
        client
            .update_note(ID, &NoteUpdate::default(), 2)
            .expect("empty update");
        for sent in transport.sent().iter().skip(1) {
            assert!(
                !sent.raw_body.contains("attachmentIds"),
                "{}",
                sent.raw_body
            );
            assert!(
                !sent.raw_body.contains("outgoingLinkIds"),
                "{}",
                sent.raw_body
            );
        }
        // A create does send the empty lists, like the website.
        let answer = format!(r#"{{"note":{}}}"#, note_json(Some(1), ""));
        transport.push([Step::new(
            Method::Post,
            "/api/notes",
            Some(&[
                "title",
                "encryptedContent",
                "deviceId",
                "attachmentIds",
                "outgoingLinkIds",
            ]),
            reply(201, &answer),
        )]);
        let new = NewNote {
            title: "T".to_owned(),
            encrypted_content: "ct".to_owned(),
            folder_id: None,
            tags: None,
        };
        client
            .create_note(&new, &IdempotencyKey::new())
            .expect("create");
        transport.assert_done();
    }

    #[test]
    fn update_sends_expected_version() {
        let answer = format!(r#"{{"note":{}}}"#, note_json(Some(8), ""));
        let (client, transport) = client([Step::new(
            Method::Put,
            "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
            Some(&["title", "deviceId", "expectedVersion"]),
            reply(200, &answer),
        )]);
        let update = NoteUpdate {
            title: Some("T".to_owned()),
            ..NoteUpdate::default()
        };
        let outcome = client.update_note(ID, &update, 7).expect("update");
        let UpdateOutcome::Updated(note) = outcome else {
            panic!("expected Updated, got {outcome:?}");
        };
        assert_eq!(note.meta.version, 8);
        let sent = &transport.sent()[1];
        let body = sent.body.as_ref().expect("body");
        assert_eq!(body["expectedVersion"], 7);
        assert!(body["expectedVersion"].is_u64(), "a JSON integer");
        assert_eq!(body["deviceId"], "android-test");
        // A version of 0 never leaves the client (the server wants at least 1).
        assert_eq!(
            client.update_note(ID, &update, 0),
            Err(ApiError::InvalidInput("expected_version"))
        );
    }

    #[test]
    fn version_conflict_returns_current() {
        let current = note_json(Some(5), "").replace(r#""title":"T""#, r#""title":"theirs""#);
        let body = format!(
            r#"{{"error":"Item changed on another device","code":"VERSION_CONFLICT","current":{current}}}"#
        );
        let (client, _) = client([Step::new(
            Method::Put,
            "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
            Some(&["title", "deviceId", "expectedVersion"]),
            reply(409, &body),
        )]);
        let update = NoteUpdate {
            title: Some("mine".to_owned()),
            ..NoteUpdate::default()
        };
        match client.update_note(ID, &update, 4).expect("outcome") {
            UpdateOutcome::Conflict(note) => {
                assert_eq!(note.title, "theirs");
                assert_eq!(note.meta.version, 5);
            }
            other => panic!("expected Conflict, got {other:?}"),
        }

        // A conflict without a readable `current` is a decode error, not a guess.
        let (client, _) = client_with_conflict(r#"{"code":"VERSION_CONFLICT"}"#);
        assert_eq!(client.update_note(ID, &update, 4), Err(ApiError::Decode));
        let (client, _) = client_with_conflict(r#"{"code":"VERSION_CONFLICT","current":"x"}"#);
        assert_eq!(client.update_note(ID, &update, 4), Err(ApiError::Decode));
        // Any other 409 stays the plain error.
        let (client, _) = client_with_conflict(r#"{"error":"nope"}"#);
        assert_eq!(
            client.update_note(ID, &update, 4),
            Err(ApiError::Conflict(ConflictReason::Other))
        );
    }

    #[test]
    fn update_into_a_missing_folder_is_not_found_folder() {
        let (client, transport) = client([
            Step::new(
                Method::Put,
                "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
                Some(&["folderId", "deviceId", "expectedVersion"]),
                reply(404, r#"{"error":"Folder not found"}"#),
            ),
            Step::new(
                Method::Put,
                "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
                Some(&["folderId", "deviceId", "expectedVersion"]),
                reply(404, r#"{"error":"Note not found"}"#),
            ),
        ]);
        let update = NoteUpdate {
            folder_id: Some(Some("6730bbbbbbbbbbbbbbbbbbbb".to_owned())),
            ..NoteUpdate::default()
        };
        // The folder is gone, not the note: the caller can save without the folder.
        assert_eq!(
            client.update_note(ID, &update, 1),
            Err(ApiError::NotFound(NotFoundReason::Folder))
        );
        assert_eq!(
            client.update_note(ID, &update, 1),
            Err(ApiError::NotFound(NotFoundReason::Item))
        );
        transport.assert_done();
    }

    fn client_with_conflict(body: &str) -> (ApiClient, ScriptedTransport) {
        client([Step::new(
            Method::Put,
            "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
            Some(&["title", "deviceId", "expectedVersion"]),
            reply(409, body),
        )])
    }

    #[test]
    fn missing_version_counts_as_1() {
        let answer = format!(
            r#"{{"notes":[{}],"pagination":{{"hasMore":false}}}}"#,
            note_json(None, "")
        );
        let (client, _) = client([Step::new(
            Method::Get,
            "/api/notes?limit=20",
            None,
            reply(200, &answer),
        )]);
        let page = client.list_notes(&list_query(20)).expect("list");
        assert_eq!(page.items[0].meta.version, 1);
        // Unknown fields (`userId`, `__v`) are ignored, times are kept as sent.
        assert_eq!(page.items[0].meta.updated_at, "2026-11-10T10:00:01.000Z");
        assert_eq!(page.items[0].meta.tags, ["a"]);
        assert_eq!(page.server_time, None);
        assert!(!page.has_more);
        // `metadata` without a version, or a version of 0 or a string, counts as 1 too.
        for metadata in [r#"{}"#, r#"{"version":0}"#, r#"{"version":"3"}"#, "null"] {
            let json = format!(r#"{{"_id":"{ID}","metadata":{metadata}}}"#);
            let value: Value = serde_json::from_str(&json).unwrap();
            assert_eq!(records::note(&value).unwrap().meta.version, 1, "{metadata}");
        }
    }

    #[test]
    fn folder_id_string_object_or_null() {
        let parse = |folder: &str| {
            let json = format!(r#"{{"_id":"{ID}",{folder}"title":"T"}}"#);
            let value: Value = serde_json::from_str(&json).unwrap();
            records::note(&value).unwrap().meta.folder_id
        };
        assert_eq!(parse(r#""folderId":"f1","#), Some("f1".to_owned()));
        assert_eq!(
            parse(r#""folderId":{"_id":"f2","name":"Work","path":"/Work"},"#),
            Some("f2".to_owned())
        );
        assert_eq!(parse(r#""folderId":null,"#), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse(r#""folderId":"","#), None);
        assert_eq!(parse(r#""folderId":{"name":"x"},"#), None);
        // An item without an id is not an item.
        let value: Value = serde_json::from_str(r#"{"title":"T"}"#).unwrap();
        assert_eq!(records::note(&value), Err(ApiError::Decode));
    }

    #[test]
    fn link_encrypted_notes_string_or_array() {
        let parse = |notes: &str| {
            let json = format!(r#"{{"_id":"{ID}",{notes}"url":"https://a.test","title":"T"}}"#);
            let value: Value = serde_json::from_str(&json).unwrap();
            records::link(&value).unwrap().encrypted_notes
        };
        assert_eq!(parse(r#""encryptedNotes":"n1","#), Some("n1".to_owned()));
        assert_eq!(parse(r#""encryptedNotes":["n2"],"#), Some("n2".to_owned()));
        assert_eq!(
            parse(r#""encryptedNotes":["","n3","n4"],"#),
            Some("n3".to_owned())
        );
        assert_eq!(parse(r#""encryptedNotes":[],"#), None);
        assert_eq!(parse(r#""encryptedNotes":"","#), None);
        assert_eq!(parse(r#""encryptedNotes":null,"#), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn list_query_builds_delta_and_ids_params() {
        let (client, _) = client([
            Step::new(
                Method::Get,
                "/api/notes?limit=1000&updatedSince=2026-11-10T10%3A00%3A00.123Z&sinceId=6730aaaaaaaaaaaaaaaaaaaa",
                None,
                reply(
                    200,
                    r#"{"notes":[],"pagination":{"limit":1000,"hasMore":true},"serverTime":"2026-11-10T10:05:00.000Z"}"#,
                ),
            ),
            Step::new(
                Method::Get,
                "/api/links?limit=100&updatedSince=2026-11-10T10%3A00%3A00.123Z",
                None,
                reply(200, r#"{"links":[],"pagination":{"hasMore":false}}"#),
            ),
            Step::new(
                Method::Get,
                "/api/ai-prompts?limit=2&ids=6730aaaaaaaaaaaaaaaaaaaa,6730bbbbbbbbbbbbbbbbbbbb",
                None,
                reply(200, r#"{"aiPrompts":[],"pagination":{"hasMore":false}}"#),
            ),
        ]);
        let cursor = DeltaCursor {
            updated_since: "2026-11-10T10:00:00.123Z".to_owned(),
            since_id: Some(ID.to_owned()),
        };
        // `limit` is clamped to the route's maximum.
        let page = client
            .list_notes(&ListQuery {
                limit: 5000,
                ids: None,
                delta: Some(cursor.clone()),
            })
            .expect("notes delta");
        assert!(page.has_more);
        assert_eq!(
            page.server_time.as_deref(),
            Some("2026-11-10T10:05:00.000Z")
        );
        client
            .list_links(&ListQuery {
                limit: 5000,
                ids: None,
                delta: Some(DeltaCursor {
                    since_id: None,
                    ..cursor
                }),
            })
            .expect("links delta");
        client
            .list_prompts(&ListQuery {
                limit: 0,
                ids: Some(vec![ID.to_owned(), "6730bbbbbbbbbbbbbbbbbbbb".to_owned()]),
                delta: None,
            })
            .expect("prompts ids");

        assert_eq!(encode("a b/c:d~e-f_g.h"), "a%20b%2Fc%3Ad~e-f_g.h");
        assert_eq!(encode("é"), "%C3%A9");
    }

    #[test]
    fn vault_ids_rejected() {
        // No request is scripted: the client refuses before sending one.
        let (client, _) = client([]);
        let with_ids = |ids: Vec<String>| ListQuery {
            limit: 20,
            ids: Some(ids),
            delta: None,
        };
        assert_eq!(
            client.list_vault(&with_ids(ids(1))).map(|_| ()),
            Err(ApiError::InvalidInput("ids"))
        );
        assert_eq!(
            client.list_notes(&with_ids(ids(101))).map(|_| ()),
            Err(ApiError::InvalidInput("ids"))
        );
        assert_eq!(
            client.list_notes(&with_ids(Vec::new())).map(|_| ()),
            Err(ApiError::InvalidInput("ids"))
        );
        let both = ListQuery {
            limit: 20,
            ids: Some(ids(1)),
            delta: Some(DeltaCursor {
                updated_since: "2026-11-10T10:00:00.000Z".to_owned(),
                since_id: None,
            }),
        };
        assert_eq!(
            client.list_links(&page_of(&both)).map(|_| ()),
            Err(ApiError::InvalidInput("ids_with_delta"))
        );
    }

    #[test]
    fn create_sends_idempotency_key() {
        let answer = format!(r#"{{"message":"ok","note":{}}}"#, note_json(Some(1), ""));
        let (client, transport) = client([
            Step::new(
                Method::Post,
                "/api/notes",
                Some(&[
                    "title",
                    "encryptedContent",
                    "tags",
                    "deviceId",
                    "attachmentIds",
                    "outgoingLinkIds",
                ]),
                reply(201, &answer),
            ),
            Step::new(
                Method::Post,
                "/api/notes",
                Some(&[
                    "title",
                    "encryptedContent",
                    "tags",
                    "deviceId",
                    "attachmentIds",
                    "outgoingLinkIds",
                ]),
                reply(
                    409,
                    r#"{"error":"A request with this key is still running","code":"IDEMPOTENCY_IN_PROGRESS"}"#,
                ),
            ),
        ]);
        let new = NewNote {
            title: "T".to_owned(),
            encrypted_content: "ct".to_owned(),
            folder_id: None,
            tags: Some(vec!["a".to_owned()]),
        };
        let key = IdempotencyKey::new();
        let note = client.create_note(&new, &key).expect("create");
        assert_eq!(note.meta.id, ID);
        // Still running on the server: the error comes back and the caller retries later.
        assert_eq!(
            client.create_note(&new, &key),
            Err(ApiError::Conflict(ConflictReason::IdempotencyInProgress))
        );
        let sent = transport.sent();
        assert_eq!(sent.len(), 3);
        // Both attempts carry the one key, and it is a UUID.
        assert_eq!(sent[1].idempotency_key.as_deref(), Some(key.as_str()));
        assert_eq!(sent[2].idempotency_key.as_deref(), Some(key.as_str()));
        // A different create gets a different key.
        assert_ne!(IdempotencyKey::new(), key);
    }

    #[test]
    fn delete_404_is_ok() {
        let (client, _) = client([
            Step::new(
                Method::Delete,
                "/api/notes/6730aaaaaaaaaaaaaaaaaaaa",
                None,
                reply(404, r#"{"error":"Note not found"}"#),
            ),
            Step::new(
                Method::Delete,
                "/api/links/6730aaaaaaaaaaaaaaaaaaaa",
                None,
                reply(200, r#"{"message":"Link deleted successfully"}"#),
            ),
            Step::new(
                Method::Delete,
                "/api/vault/6730aaaaaaaaaaaaaaaaaaaa",
                None,
                reply(500, r#"{"error":"Internal server error"}"#),
            ),
        ]);
        assert_eq!(client.delete_note(ID), Ok(()));
        assert_eq!(client.delete_link(ID), Ok(()));
        assert_eq!(
            client.delete_vault_item(ID),
            Err(ApiError::Server {
                status: 500,
                code: None
            })
        );
        // An id cannot change the path.
        assert_eq!(client.delete_note(""), Err(ApiError::InvalidInput("id")));
        assert_eq!(
            item_path(&NOTES, "a/../b").unwrap(),
            "/api/notes/a%2F..%2Fb"
        );
    }

    #[test]
    fn deletions_page_parses() {
        let body = r#"{"deletions":[
            {"id":"r1","collection":"notes","entityId":"e1","kind":"delete","deletedAt":"2026-11-10T10:00:00.000Z"},
            {"id":"r2","collection":"links","entityId":null,"kind":"reset","deletedAt":"2026-11-10T10:00:01.000Z"}
          ],"hasMore":true,"serverTime":"2026-11-10T10:05:00.000Z","resyncRequired":true,"resyncCollections":["links"]}"#;
        let (client, _) = client([Step::new(
            Method::Get,
            "/api/sync/deletions?since=2026-11-09T10%3A00%3A00.000Z&sinceId=r0&limit=1000",
            None,
            reply(200, body),
        )]);
        let page = client
            .deletions("2026-11-09T10:00:00.000Z", Some("r0"), 5000)
            .expect("deletions");
        assert_eq!(
            page.deletions,
            [Deletion {
                id: "r1".to_owned(),
                collection: "notes".to_owned(),
                entity_id: "e1".to_owned(),
                deleted_at: "2026-11-10T10:00:00.000Z".to_owned(),
            }]
        );
        assert!(page.has_more && page.resync_required);
        assert_eq!(page.server_time, "2026-11-10T10:05:00.000Z");
        assert_eq!(page.resync_collections, ["links"]);
        // The cursor counts the reset record too.
        assert_eq!(
            page.next,
            Some(DeltaCursor {
                updated_since: "2026-11-10T10:00:01.000Z".to_owned(),
                since_id: Some("r2".to_owned()),
            })
        );
    }

    #[test]
    fn link_metadata_is_derived_from_the_url() {
        let meta = |url: &str| link_metadata(url);
        assert_eq!(
            meta("https://Example.com:8443/a?b#c").unwrap(),
            serde_json::json!({"domain": "example.com", "isSecure": true})
        );
        assert_eq!(
            meta("http://user:pw@host.test").unwrap(),
            serde_json::json!({"domain": "host.test", "isSecure": false})
        );
        assert_eq!(
            meta("http://[::1]:3000/x").unwrap(),
            serde_json::json!({"domain": "[::1]", "isSecure": false})
        );
        for bad in [
            "example.com",
            "ftp://x.test",
            "javascript:alert(1)",
            "https://",
            "https:///p",
        ] {
            assert_eq!(meta(bad), Err(ApiError::InvalidInput("url")), "{bad}");
        }
        assert_eq!(
            meta(&format!("https://a.test/{}", "x".repeat(2000))),
            Err(ApiError::InvalidInput("url"))
        );
    }

    #[test]
    fn request_debug_never_prints_encrypted_values() {
        const LEGACY: &str = "legacy plaintext hunter2";
        let field = VaultField {
            name: "password".to_owned(),
            encrypted_value: LEGACY.to_owned(),
            field_type: "password".to_owned(),
            masked: true,
        };
        let debugs = [
            format!(
                "{:?}",
                NewNote {
                    title: "T".to_owned(),
                    encrypted_content: LEGACY.to_owned(),
                    folder_id: None,
                    tags: None,
                }
            ),
            format!(
                "{:?}",
                NoteUpdate {
                    encrypted_content: Some(LEGACY.to_owned()),
                    ..NoteUpdate::default()
                }
            ),
            format!(
                "{:?}",
                NewVaultItem {
                    item_type: "login".to_owned(),
                    name: "N".to_owned(),
                    fields: vec![field.clone()],
                    folder_id: None,
                    tags: None,
                    expiration_date: None,
                    is_favorite: None,
                }
            ),
            format!(
                "{:?}",
                VaultUpdate {
                    fields: Some(vec![field]),
                    ..VaultUpdate::default()
                }
            ),
            format!(
                "{:?}",
                NewPrompt {
                    title: "T".to_owned(),
                    description: None,
                    encrypted_prompt_text: LEGACY.to_owned(),
                    category: None,
                    folder_id: None,
                    tags: None,
                    is_favorite: None,
                }
            ),
            format!(
                "{:?}",
                PromptUpdate {
                    encrypted_prompt_text: Some(LEGACY.to_owned()),
                    ..PromptUpdate::default()
                }
            ),
            format!(
                "{:?}",
                NewLink {
                    url: "https://a.test".to_owned(),
                    title: "T".to_owned(),
                    description: None,
                    encrypted_notes: Some(LEGACY.to_owned()),
                    category: None,
                    platform: None,
                    folder_id: None,
                    tags: None,
                    is_favorite: None,
                }
            ),
            format!(
                "{:?}",
                LinkUpdate {
                    encrypted_notes: Some(LEGACY.to_owned()),
                    ..LinkUpdate::default()
                }
            ),
        ];
        for debug in debugs {
            assert!(!debug.contains("hunter2"), "{debug}");
            assert!(debug.contains("<redacted>"), "{debug}");
        }
    }

    #[test]
    fn link_metadata_treats_backslash_as_a_delimiter() {
        // WHATWG URL ends a special scheme's authority at `\` as at `/`: the host is the
        // part before it, whatever follows (an `@` after it is path, not user info).
        assert_eq!(
            link_metadata("https://a.test\\path").unwrap(),
            serde_json::json!({"domain": "a.test", "isSecure": true})
        );
        assert_eq!(
            link_metadata("http://evil.test\\@good.test/").unwrap(),
            serde_json::json!({"domain": "evil.test", "isSecure": false})
        );
        assert_eq!(
            link_metadata("https://\\a.test"),
            Err(ApiError::InvalidInput("url"))
        );
    }

    #[test]
    fn link_url_length_counts_characters() {
        // 2000 characters of which many are multi-byte: within the server's limit.
        let prefix = "https://a.test/";
        let url = format!(
            "{prefix}{}",
            "é".repeat(MAX_URL_LEN - prefix.chars().count())
        );
        assert_eq!(url.chars().count(), MAX_URL_LEN);
        assert!(url.len() > MAX_URL_LEN);
        assert!(link_metadata(&url).is_ok());
        let over = format!("{url}é");
        assert_eq!(link_metadata(&over), Err(ApiError::InvalidInput("url")));
    }

    #[test]
    fn ids_must_be_object_ids() {
        // No request is scripted: the client refuses before sending one.
        let (client, _) = client([]);
        for bad in [
            "6730AAAAAAAAAAAAAAAAAAAA",
            "6730aaaaaaaaaaaaaaaaaaa",
            "6730aaaaaaaaaaaaaaaaaaaaa",
            "6730aaaaaaaaaaaaaaaaaaag",
            "a,b",
            "",
        ] {
            let q = ListQuery {
                limit: 20,
                ids: Some(vec![ID.to_owned(), bad.to_owned()]),
                delta: None,
            };
            assert_eq!(
                client.list_notes(&q).map(|_| ()),
                Err(ApiError::InvalidInput("ids")),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn ids_raise_the_limit_to_their_count() {
        let path = |limit: u32, n: usize| {
            list_path(
                &LINKS,
                &ListQuery {
                    limit,
                    ids: Some(ids(n)),
                    delta: None,
                },
            )
            .unwrap()
        };
        assert!(path(1, 3).starts_with("/api/links?limit=3&ids="));
        assert!(path(0, 100).starts_with("/api/links?limit=100&ids="));
        // A larger limit is kept.
        assert!(path(50, 3).starts_with("/api/links?limit=50&ids="));
    }

    #[test]
    fn delta_page_carries_the_next_cursor() {
        let delta = ListQuery {
            limit: 2,
            ids: None,
            delta: Some(DeltaCursor {
                updated_since: "2026-11-10T10:00:00.000Z".to_owned(),
                since_id: None,
            }),
        };
        let item = |id: &str, at: &str| format!(r#"{{"_id":"{id}","updatedAt":"{at}"}}"#);
        let page = |has_more: bool| {
            format!(
                r#"{{"notes":[{},{}],"pagination":{{"hasMore":{has_more}}}}}"#,
                item(ID, "2026-11-10T10:00:01.000Z"),
                item("6730bbbbbbbbbbbbbbbbbbbb", "2026-11-10T10:00:02.500Z")
            )
        };
        let path = "/api/notes?limit=2&updatedSince=2026-11-10T10%3A00%3A00.000Z";
        let (client, transport) = client([
            Step::new(Method::Get, path, None, reply(200, &page(true))),
            Step::new(Method::Get, path, None, reply(200, &page(false))),
            Step::new(
                Method::Get,
                "/api/notes?limit=2",
                None,
                reply(200, &page(true)),
            ),
        ]);
        // More to read: the cursor is the last item's `updatedAt`, as sent, and its id.
        assert_eq!(
            client.list_notes(&delta).expect("page").next,
            Some(DeltaCursor {
                updated_since: "2026-11-10T10:00:02.500Z".to_owned(),
                since_id: Some("6730bbbbbbbbbbbbbbbbbbbb".to_owned()),
            })
        );
        // The last page has none.
        assert_eq!(client.list_notes(&delta).expect("page").next, None);
        // Nor does a plain list, even with more to read.
        assert_eq!(client.list_notes(&list_query(2)).expect("page").next, None);
        transport.assert_done();
    }

    #[test]
    fn delta_item_without_updated_at_is_decode() {
        let delta = ListQuery {
            limit: 100,
            ids: None,
            delta: Some(DeltaCursor {
                updated_since: "2026-11-10T10:00:00.000Z".to_owned(),
                since_id: None,
            }),
        };
        let no_time = format!(r#"{{"_id":"{ID}","title":"T"}}"#);
        let empty_time = format!(r#"{{"_id":"{ID}","title":"T","updatedAt":""}}"#);
        for item in [no_time, empty_time] {
            let answer = format!(r#"{{"notes":[{item}],"pagination":{{"hasMore":false}}}}"#);
            let (client, transport) = client([Step::new(
                Method::Get,
                "/api/notes?limit=100&updatedSince=2026-11-10T10%3A00%3A00.000Z",
                None,
                reply(200, &answer),
            )]);
            assert_eq!(
                client.list_notes(&delta).map(|_| ()),
                Err(ApiError::Decode),
                "{item}"
            );
            transport.assert_done();
        }
    }

    #[test]
    fn link_create_sends_metadata_and_no_preview() {
        let answer = format!(
            r#"{{"link":{{"_id":"{ID}","url":"https://a.test/","title":"L","encryptedNotes":["n"],"metadata":{{"version":1}}}}}}"#
        );
        let (client, transport) = client([
            Step::new(
                Method::Post,
                "/api/links",
                Some(&["url", "title", "metadata", "deviceId"]),
                reply(201, &answer),
            ),
            Step::new(
                Method::Post,
                "/api/links",
                Some(&["url", "title", "metadata", "deviceId"]),
                reply(
                    400,
                    &format!(
                        r#"{{"error":"Link with this URL already exists","existingId":"{ID}"}}"#
                    ),
                ),
            ),
        ]);
        let new = NewLink {
            url: "https://a.test/".to_owned(),
            title: "L".to_owned(),
            description: None,
            encrypted_notes: None,
            category: None,
            platform: None,
            folder_id: None,
            tags: None,
            is_favorite: None,
        };
        let link = client
            .create_link(&new, &IdempotencyKey::new())
            .expect("create");
        assert_eq!(link.encrypted_notes.as_deref(), Some("n"));
        assert_eq!(
            client.create_link(&new, &IdempotencyKey::new()),
            Err(ApiError::DuplicateUrl {
                existing_id: Some(ID.to_owned())
            })
        );
        let body = transport.sent()[1].body.clone().expect("body");
        assert_eq!(body["metadata"]["domain"], "a.test");
        assert_eq!(body["metadata"]["isSecure"], true);
        assert!(body.get("preview").is_none());
        // A URL the client cannot derive metadata from is refused before any request.
        let bad = NewLink {
            url: "ftp://a.test".to_owned(),
            ..new
        };
        assert_eq!(
            client.create_link(&bad, &IdempotencyKey::new()),
            Err(ApiError::InvalidInput("url"))
        );
    }

    #[test]
    fn vault_body_has_no_device_id_and_pads_empty_values() {
        let answer = format!(
            r#"{{"vaultItem":{{"_id":"{ID}","type":"login","name":"N","fields":[{{"name":"pw","encryptedValue":" ","fieldType":"password","masked":true}}],"isFavorite":false,"metadata":{{"version":2}}}}}}"#
        );
        let (client, transport) = client([Step::new(
            Method::Put,
            "/api/vault/6730aaaaaaaaaaaaaaaaaaaa",
            Some(&["fields", "expectedVersion"]),
            reply(200, &answer),
        )]);
        let update = VaultUpdate {
            fields: Some(vec![VaultField {
                name: "pw".to_owned(),
                encrypted_value: String::new(),
                field_type: "password".to_owned(),
                masked: true,
            }]),
            ..VaultUpdate::default()
        };
        let UpdateOutcome::Updated(item) = client.update_vault_item(ID, &update, 1).expect("ok")
        else {
            panic!("expected Updated");
        };
        assert_eq!(item.meta.version, 2);
        assert_eq!(item.fields[0].encrypted_value, " ");
        let body = transport.sent()[1].body.clone().expect("body");
        assert_eq!(body["fields"][0]["encryptedValue"], " ");
    }
}
