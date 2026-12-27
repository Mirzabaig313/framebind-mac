//! Items CRUD against a real local backend (protocol doc §4, §6, §7): create, list by `ids` and
//! by the delta cursor, the `expectedVersion` check, the idempotency key and the deletions
//! feed, with content sealed and opened by the M1b item formats. Ignored unless
//! `mobile/scripts/e2e-local.sh` runs them.

mod support;

use std::time::SystemTime;

use memento_core::api::{
    ApiClient, ApiError, ApprovalRequest, ApprovalStatus, DeltaCursor, IdempotencyKey, ListQuery,
    LoginOutcome, NewLink, NewNote, NewPrompt, NewVaultItem, NotFoundReason, NoteUpdate,
    PromptUpdate, UpdateOutcome, VaultField, VaultUpdate,
};
use memento_core::crypto::{AccountKey, DeviceIdentity};
use memento_core::items::{
    NoteBody, NoteOpen, PromptText, VaultValue, iso_millis, open_note, open_prompt,
    open_vault_value, seal_new_note, seal_note_edit, seal_prompt, seal_vault_value,
};
use support::Approver;
use zeroize::Zeroizing;

const PASSWORD: &str = "e2e correct horse battery staple";
const EPOCH: &str = "1970-01-01T00:00:00.000Z";

/// A verified account whose first device set up the account key, and an Android device of it
/// that was approved and holds the key.
fn approved_android(env: &support::E2eEnv, tag: &str) -> (ApiClient, AccountKey) {
    let email = support::unique_email(tag);
    support::register_and_verify(&support::transport(env), env, &email, PASSWORD)
        .expect("register");
    let approver = Approver::sign_in(env, &email, PASSWORD);
    approver.initialize().expect("initialize the account key");

    let config = support::config(env);
    let device_id = config.device().device_id().to_owned();
    let client = ApiClient::new(
        config,
        Box::new(support::transport(env)),
        Box::new(support::TestSink::default()),
    );
    match client.login(&email, PASSWORD).expect("android login") {
        LoginOutcome::SignedIn(_) => {}
        other => panic!("android not signed in: {other:?}"),
    }
    let identity = DeviceIdentity::generate();
    match client
        .request_approval(&identity, false)
        .expect("request approval")
    {
        ApprovalRequest::Pending { .. } => {}
        other => panic!("expected a pending request, got {other:?}"),
    }
    approver
        .approve(&approver.pending_for(&device_id))
        .expect("approve");
    match client.approval_status(&identity).expect("status") {
        ApprovalStatus::Approved(key) => (client, key),
        other => panic!("expected approved, got {other:?}"),
    }
}

fn now() -> String {
    iso_millis(SystemTime::now())
}

fn ids_query(id: &str) -> ListQuery {
    ListQuery {
        limit: 100,
        ids: Some(vec![id.to_owned()]),
        delta: None,
    }
}

fn delta_query(updated_since: &str, since_id: Option<&str>) -> ListQuery {
    ListQuery {
        limit: 100,
        ids: None,
        delta: Some(DeltaCursor {
            updated_since: updated_since.to_owned(),
            since_id: since_id.map(str::to_owned),
        }),
    }
}

fn new_note(key: &AccountKey, title: &str, content: &str) -> NewNote {
    let body = NoteBody::new(title.to_owned(), content.to_owned(), None);
    NewNote {
        title: title.to_owned(),
        encrypted_content: seal_new_note(&body, None, &[], &now(), key),
        folder_id: None,
        tags: Some(vec!["e2e".to_owned()]),
    }
}

/// The title and content a note's `encryptedContent` opens to.
fn open(content: Option<&str>, key: &AccountKey) -> (String, String) {
    match open_note(content, key) {
        NoteOpen::Opened { body, .. } => (body.title.to_string(), body.content.to_string()),
        other => panic!("note did not open: {other:?}"),
    }
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn note_round_trip() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "note");

    let created = client
        .create_note(
            &new_note(&key, "Groceries", "milk, eggs"),
            &IdempotencyKey::new(),
        )
        .expect("create");
    assert_eq!(created.meta.version, 1);
    assert_eq!(created.meta.tags, ["e2e"]);

    let page = client
        .list_notes(&ids_query(&created.meta.id))
        .expect("list by ids");
    assert_eq!(page.items.len(), 1);
    let listed = &page.items[0];
    assert_eq!(listed.meta.id, created.meta.id);
    assert!(page.server_time.is_some());
    assert_eq!(
        open(listed.encrypted_content.as_deref(), &key),
        ("Groceries".to_owned(), "milk, eggs".to_owned())
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn note_update_conflict() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "conflict");
    let created = client
        .create_note(&new_note(&key, "Plan", "v1"), &IdempotencyKey::new())
        .expect("create");
    let envelope = match open_note(created.encrypted_content.as_deref(), &key) {
        NoteOpen::Opened { envelope, .. } => envelope,
        other => panic!("note did not open: {other:?}"),
    };
    let edit = |content: &str| {
        let body = NoteBody::new("Plan".to_owned(), content.to_owned(), None);
        NoteUpdate {
            encrypted_content: Some(
                seal_note_edit(&envelope, &body, None, &["e2e".to_owned()], &now(), &key)
                    .expect("seal"),
            ),
            ..NoteUpdate::default()
        }
    };

    // Two edits from the same base version: the first wins, the second sees its content.
    let first = match client
        .update_note(&created.meta.id, &edit("first"), 1)
        .expect("first update")
    {
        UpdateOutcome::Updated(note) => note,
        other => panic!("expected Updated, got {other:?}"),
    };
    assert_eq!(first.meta.version, 2);
    match client
        .update_note(&created.meta.id, &edit("second"), 1)
        .expect("second update")
    {
        UpdateOutcome::Conflict(current) => {
            assert_eq!(current.meta.version, 2);
            assert_eq!(current.encrypted_content, first.encrypted_content);
            assert_eq!(
                open(current.encrypted_content.as_deref(), &key).1,
                "first".to_owned()
            );
        }
        other => panic!("expected Conflict, got {other:?}"),
    }
    // Nothing of the refused edit was saved.
    let page = client
        .list_notes(&ids_query(&created.meta.id))
        .expect("list");
    assert_eq!(page.items[0].encrypted_content, first.encrypted_content);
    // Retried from the version the conflict showed, it saves.
    assert!(matches!(
        client.update_note(&created.meta.id, &edit("second"), 2),
        Ok(UpdateOutcome::Updated(note)) if note.meta.version == 3
    ));
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn update_into_a_missing_folder_is_not_found_folder() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "folder");
    let created = client
        .create_note(&new_note(&key, "Filed", "x"), &IdempotencyKey::new())
        .expect("create");
    // A well-formed id that names no folder of this account.
    let move_it = NoteUpdate {
        folder_id: Some(Some("6730ffffffffffffffffffff".to_owned())),
        ..NoteUpdate::default()
    };
    assert_eq!(
        client.update_note(&created.meta.id, &move_it, 1),
        Err(ApiError::NotFound(NotFoundReason::Folder))
    );
    // A note that is gone is an item, not a folder.
    client.delete_note(&created.meta.id).expect("delete");
    let rename = NoteUpdate {
        title: Some("Renamed".to_owned()),
        ..NoteUpdate::default()
    };
    assert_eq!(
        client.update_note(&created.meta.id, &rename, 1),
        Err(ApiError::NotFound(NotFoundReason::Item))
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn vault_round_trip_with_version() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "vault");
    let secret = VaultValue::Decrypted(Zeroizing::new("hunter2".to_owned()));
    let field = |value: &VaultValue| VaultField {
        name: "password".to_owned(),
        encrypted_value: seal_vault_value(value, &key),
        field_type: "password".to_owned(),
        masked: true,
    };
    let created = client
        .create_vault_item(
            &NewVaultItem {
                item_type: "login".to_owned(),
                name: "Example".to_owned(),
                fields: vec![field(&secret)],
                folder_id: None,
                tags: None,
                expiration_date: None,
                is_favorite: Some(true),
            },
            &IdempotencyKey::new(),
        )
        .expect("create");
    assert_eq!(created.meta.version, 1);

    // The vault route has no `ids`: read it with the delta query.
    let page = client
        .list_vault(&delta_query(EPOCH, None))
        .expect("delta list");
    let listed = page
        .items
        .iter()
        .find(|item| item.meta.id == created.meta.id)
        .expect("created item listed");
    assert!(listed.is_favorite);
    assert_eq!(listed.item_type, "login");
    let value = open_vault_value(&listed.fields[0].encrypted_value, &key);
    assert_eq!(value.text(), Some("hunter2"));

    // An empty value goes out as the placeholder.
    let empty = VaultUpdate {
        fields: Some(vec![field(&VaultValue::Empty)]),
        ..VaultUpdate::default()
    };
    let updated = match client
        .update_vault_item(&created.meta.id, &empty, 1)
        .expect("update")
    {
        UpdateOutcome::Updated(item) => item,
        other => panic!("expected Updated, got {other:?}"),
    };
    assert_eq!(updated.meta.version, 2);
    assert_eq!(updated.fields[0].encrypted_value, " ");
    assert!(matches!(
        client.update_vault_item(&created.meta.id, &empty, 1),
        Ok(UpdateOutcome::Conflict(current)) if current.meta.version == 2
    ));
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn prompt_round_trip() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "prompt");
    let created = client
        .create_prompt(
            &NewPrompt {
                title: "Summarise".to_owned(),
                description: Some("short".to_owned()),
                encrypted_prompt_text: seal_prompt("Summarise {{text}}", &key),
                category: Some("writing".to_owned()),
                folder_id: None,
                tags: None,
                is_favorite: None,
            },
            &IdempotencyKey::new(),
        )
        .expect("create");
    let page = client
        .list_prompts(&ids_query(&created.meta.id))
        .expect("list by ids");
    let listed = &page.items[0];
    assert_eq!(listed.title, "Summarise");
    assert_eq!(listed.category.as_deref(), Some("writing"));
    let text = open_prompt(listed.encrypted_prompt_text.as_deref(), None, &key);
    assert!(matches!(&text, PromptText::Decrypted(t) if t.as_str() == "Summarise {{text}}"));

    let edit = PromptUpdate {
        encrypted_prompt_text: Some(seal_prompt("Summarise briefly", &key)),
        is_favorite: Some(true),
        ..PromptUpdate::default()
    };
    let updated = match client
        .update_prompt(&created.meta.id, &edit, created.meta.version)
        .expect("update")
    {
        UpdateOutcome::Updated(prompt) => prompt,
        other => panic!("expected Updated, got {other:?}"),
    };
    assert!(updated.meta.version > created.meta.version);
    assert!(updated.is_favorite);
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn link_round_trip_and_duplicate_url() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "link");
    // An IP literal in TEST-NET-1 (RFC 5737): the backend's SSRF guard
    // (`isPrivateOrReservedHost` in backend/src/platform/http/ssrfGuard.ts) refuses it by its
    // text, so the background metadata fetch after the create makes no DNS lookup and no
    // connection.
    let new = NewLink {
        url: "https://192.0.2.10/a?b=1".to_owned(),
        title: "Example".to_owned(),
        description: None,
        encrypted_notes: Some(seal_prompt("why I saved it", &key)),
        category: None,
        platform: None,
        folder_id: None,
        tags: None,
        is_favorite: None,
    };
    let created = client
        .create_link(&new, &IdempotencyKey::new())
        .expect("create");
    assert_eq!(created.url, new.url);

    let page = client
        .list_links(&ids_query(&created.meta.id))
        .expect("list by ids");
    let listed = &page.items[0];
    assert_eq!(listed.title, "Example");
    // The server stores `encryptedNotes` as an array; the record still has the one string.
    assert_eq!(listed.encrypted_notes, new.encrypted_notes);

    // The same URL again, with a new key, is a duplicate.
    assert_eq!(
        client.create_link(&new, &IdempotencyKey::new()),
        Err(ApiError::DuplicateUrl {
            existing_id: Some(created.meta.id.clone())
        })
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn create_retry_with_same_key_is_replayed_not_duplicated() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "replay");
    let new = new_note(&key, "Once", "only once");
    let idempotency = IdempotencyKey::new();
    let first = client.create_note(&new, &idempotency).expect("create");
    let again = client.create_note(&new, &idempotency).expect("retry");
    assert_eq!(again.meta.id, first.meta.id);

    let page = client
        .list_notes(&delta_query(EPOCH, None))
        .expect("delta list");
    assert_eq!(
        page.items.iter().filter(|n| n.title == "Once").count(),
        1,
        "the retry must not store a second note"
    );
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn delta_returns_changes_after_cursor() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "delta");
    let a = client
        .create_note(&new_note(&key, "A", "a"), &IdempotencyKey::new())
        .expect("create A");
    let all = client
        .list_notes(&delta_query(EPOCH, None))
        .expect("delta from the start");
    assert_eq!(
        all.items
            .iter()
            .map(|n| n.meta.id.as_str())
            .collect::<Vec<_>>(),
        [a.meta.id.as_str()]
    );
    assert!(!all.has_more);

    // The cursor is the last item's `updatedAt` and id, as sent.
    let last = all.items.last().expect("one item");
    let b = client
        .create_note(&new_note(&key, "B", "b"), &IdempotencyKey::new())
        .expect("create B");
    let after = client
        .list_notes(&delta_query(&last.meta.updated_at, Some(&last.meta.id)))
        .expect("delta after the cursor");
    assert_eq!(
        after
            .items
            .iter()
            .map(|n| n.meta.id.as_str())
            .collect::<Vec<_>>(),
        [b.meta.id.as_str()]
    );

    // An edit of A shows up in the next delta too.
    let envelope = match open_note(a.encrypted_content.as_deref(), &key) {
        NoteOpen::Opened { envelope, .. } => envelope,
        other => panic!("note did not open: {other:?}"),
    };
    let body = NoteBody::new("A".to_owned(), "a2".to_owned(), None);
    let edit = NoteUpdate {
        encrypted_content: Some(
            seal_note_edit(&envelope, &body, None, &["e2e".to_owned()], &now(), &key)
                .expect("seal"),
        ),
        ..NoteUpdate::default()
    };
    client.update_note(&a.meta.id, &edit, 1).expect("update A");
    let b_meta = &after.items[0].meta;
    let later = client
        .list_notes(&delta_query(&b_meta.updated_at, Some(&b_meta.id)))
        .expect("delta after B");
    assert_eq!(later.items.len(), 1);
    assert_eq!(later.items[0].meta.id, a.meta.id);
    assert_eq!(later.items[0].meta.version, 2);
}

#[test]
#[ignore = "needs the local backend: mobile/scripts/e2e-local.sh"]
fn delete_shows_in_deletions_feed() {
    let env = support::e2e_env();
    let (client, key) = approved_android(&env, "deletions");
    let since = client
        .list_notes(&delta_query(EPOCH, None))
        .expect("delta")
        .server_time
        .expect("serverTime");
    let note = client
        .create_note(&new_note(&key, "Gone", "soon"), &IdempotencyKey::new())
        .expect("create");

    client.delete_note(&note.meta.id).expect("delete");
    // Already gone: still a success.
    client.delete_note(&note.meta.id).expect("delete again");

    let feed = client.deletions(&since, None, 100).expect("deletions");
    assert!(!feed.resync_required, "{feed:?}");
    assert!(!feed.has_more);
    let gone = feed
        .deletions
        .iter()
        .find(|d| d.entity_id == note.meta.id)
        .unwrap_or_else(|| panic!("no deletion record: {feed:?}"));
    assert_eq!(gone.collection, "notes");
    assert!(feed.next.is_some());

    // From the feed's own cursor there is nothing more.
    let next = feed.next.expect("cursor");
    let rest = client
        .deletions(&next.updated_since, next.since_id.as_deref(), 100)
        .expect("deletions after");
    assert!(rest.deletions.is_empty(), "{rest:?}");
}
