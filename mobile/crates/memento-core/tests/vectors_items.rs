//! Item formats against the frozen libsodium-wrappers 0.8.4 vectors (formats §6.1–6.3):
//! `tests/vectors/note_envelope.json`, `prompt_envelope.json` and `vault_fields.json`, plus the
//! website's rules for legacy plaintext, undecryptable data and unknown envelope fields.

mod common;

use common::{hex, hex_array, load_cases};
use memento_core::crypto::encoding::b64url_decode;
use memento_core::crypto::{
    AccountKey, Dek, EncryptedField, decrypt_field, encrypt_field, unwrap_dek,
};
use memento_core::items::note::{
    NoteNonces, seal_new_note_with_nonces, seal_note_edit_with_nonces,
};
use memento_core::items::prompt::seal_prompt_with_nonces;
use memento_core::items::vault::{EMPTY_PLACEHOLDER, seal_vault_value_with_nonce};
use memento_core::items::{
    NoteBody, NoteEnvelope, NoteOpen, PromptText, VaultValue, open_note, open_prompt,
    open_vault_value, seal_new_note, seal_note_edit, seal_prompt, seal_vault_value,
};
use serde::Deserialize;
use zeroize::Zeroizing;

const NOW: &str = "2026-11-10T08:15:00.125Z";

fn account_key(hex_key: &str) -> AccountKey {
    AccountKey::from_bytes(hex_array(hex_key))
}

fn other_key() -> AccountKey {
    AccountKey::from_bytes([0x42; 32])
}

fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

fn tags(list: &[&str]) -> Vec<String> {
    list.iter().map(|t| (*t).to_owned()).collect()
}

// ---------------------------------------------------------------------------------------------
// note_envelope.json

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoteCase {
    id: String,
    account_key_hex: String,
    dek_hex: String,
    wrap_nonce_hex: String,
    title_nonce_hex: String,
    content_nonce_hex: String,
    ocr_text_nonce_hex: Option<String>,
    encrypted_content: String,
    expected: NoteExpected,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoteExpected {
    kind: String,
    title: Option<String>,
    content: Option<String>,
    ocr_text: Option<String>,
}

fn note_cases() -> Vec<NoteCase> {
    load_cases("note_envelope.json")
}

fn note_nonces(case: &NoteCase) -> NoteNonces {
    NoteNonces {
        wrap: hex_array(&case.wrap_nonce_hex),
        title: hex_array(&case.title_nonce_hex),
        content: hex_array(&case.content_nonce_hex),
        // A case without OCR text never uses this nonce.
        ocr_text: case
            .ocr_text_nonce_hex
            .as_deref()
            .map_or([0; 24], hex_array),
    }
}

fn expected_body(case: &NoteCase) -> NoteBody {
    let e = &case.expected;
    NoteBody::new(
        e.title.clone().expect("opened case has a title"),
        e.content.clone().expect("opened case has content"),
        e.ocr_text.clone(),
    )
}

fn opened(open: NoteOpen, what: &str) -> (NoteEnvelope, NoteBody) {
    match open {
        NoteOpen::Opened { envelope, body } => (*envelope, body),
        other => panic!("{what}: expected Opened, got {other:?}"),
    }
}

fn assert_body(body: &NoteBody, title: &str, content: &str, ocr_text: Option<&str>, what: &str) {
    assert!(body.title.as_str() == title, "{what}: title differs");
    assert!(body.content.as_str() == content, "{what}: content differs");
    assert!(
        body.ocr_text.as_deref().map(String::as_str) == ocr_text,
        "{what}: ocrText differs"
    );
}

#[test]
fn note_vectors_open_to_the_expected_text() {
    let cases = note_cases();
    let kinds: Vec<&str> = cases.iter().map(|c| c.expected.kind.as_str()).collect();
    assert!(kinds.contains(&"opened") && kinds.contains(&"undecryptable"));
    for case in &cases {
        let key = account_key(&case.account_key_hex);
        let open = open_note(Some(&case.encrypted_content), &key);
        match case.expected.kind.as_str() {
            "opened" => {
                let (envelope, body) = opened(open, &case.id);
                let e = &case.expected;
                assert_body(
                    &body,
                    e.title.as_deref().unwrap(),
                    e.content.as_deref().unwrap(),
                    e.ocr_text.as_deref(),
                    &case.id,
                );
                assert_eq!(envelope.field("version"), Some("2"), "{}", case.id);
                assert_eq!(envelope.title().version, "v2", "{}", case.id);
                // The fixture's DEK is the one inside wrappedDek.
                let dek = unwrap_dek(envelope.wrapped_dek(), &key).unwrap();
                assert_eq!(
                    dek.expose_bytes(),
                    &hex_array::<32>(&case.dek_hex),
                    "{}",
                    case.id
                );
            }
            "undecryptable" => {
                assert!(
                    matches!(open, NoteOpen::Undecryptable),
                    "{}: {open:?}",
                    case.id
                );
            }
            kind => panic!("{}: unknown kind {kind}", case.id),
        }
    }
}

#[test]
fn note_envelopes_reserialise_byte_for_byte() {
    for case in &note_cases() {
        let envelope: NoteEnvelope = serde_json::from_str(&case.encrypted_content).unwrap();
        assert_eq!(
            serde_json::to_string(&envelope).unwrap(),
            case.encrypted_content,
            "{}",
            case.id
        );
    }
}

// An edit with the fixture's own text, nonces and `updatedAt` must give back the fixture
// string exactly: same wrappedDek, createdAt and unknown fields, in the website's key order.
#[test]
fn note_edit_vectors_seal_to_the_exact_wire() {
    for case in note_cases().iter().filter(|c| c.expected.kind == "opened") {
        let key = account_key(&case.account_key_hex);
        let (previous, _) = opened(open_note(Some(&case.encrypted_content), &key), &case.id);
        let folder_id = previous.folder_id();
        let sealed = seal_note_edit_with_nonces(
            &previous,
            &expected_body(case),
            folder_id.as_deref(),
            &previous.tags().unwrap(),
            &previous.updated_at().unwrap(),
            &key,
            &note_nonces(case),
        )
        .unwrap();
        assert_eq!(sealed, case.encrypted_content, "{}", case.id);
    }
}

// A new note with the fixture's DEK and nonces is the fixture string with createdAt =
// updatedAt = now (cases without unknown fields; a new note has none).
#[test]
fn new_note_vectors_seal_to_the_exact_wire() {
    let mut checked = 0;
    for case in note_cases().iter().filter(|c| c.expected.kind == "opened") {
        let key = account_key(&case.account_key_hex);
        let previous: NoteEnvelope = serde_json::from_str(&case.encrypted_content).unwrap();
        if previous.unknown_fields().next().is_some() {
            continue;
        }
        let expected = case.encrypted_content.replace(
            &format!("\"updatedAt\":\"{}\"", previous.updated_at().unwrap()),
            &format!("\"updatedAt\":\"{}\"", previous.created_at().unwrap()),
        );
        let sealed = seal_new_note_with_nonces(
            &expected_body(case),
            previous.folder_id().as_deref(),
            &previous.tags().unwrap(),
            &previous.created_at().unwrap(),
            &key,
            &Dek::from_bytes(hex_array(&case.dek_hex)),
            &note_nonces(case),
        );
        assert_eq!(sealed, expected, "{}", case.id);
        checked += 1;
    }
    assert_eq!(checked, 3);
}

#[test]
fn edit_keeps_unknown_envelope_fields() {
    let case = note_cases()
        .into_iter()
        .find(|c| c.id == "unknown-field")
        .unwrap();
    let key = account_key(&case.account_key_hex);
    let (previous, _) = opened(
        open_note(Some(&case.encrypted_content), &key),
        "unknown-field",
    );
    assert_eq!(previous.unknown_fields().count(), 1);
    assert_eq!(
        previous.field("futureField"),
        Some(r#"{"kind":"checklist","items":[1,2,3]}"#)
    );

    let body = NoteBody::new("Edited on Android".into(), "<p>new</p>".into(), None);
    let sealed =
        seal_note_edit(&previous, &body, None, &tags(&["future", "x"]), NOW, &key).unwrap();
    // The unknown field survives byte for byte (inner key order too), after the known fields.
    assert!(
        sealed.ends_with(
            r#","updatedAt":"2026-11-10T08:15:00.125Z","futureField":{"kind":"checklist","items":[1,2,3]}}"#
        ),
        "{sealed}"
    );
    let (edited, body) = opened(open_note(Some(&sealed), &key), "edited");
    assert_body(&body, "Edited on Android", "<p>new</p>", None, "edited");
    assert!(edited.unknown_fields().eq(previous.unknown_fields()));
    assert_eq!(edited.tags(), Some(tags(&["future", "x"])));

    // Several unknown fields keep their order, values and types (no number rewriting).
    let many = case.encrypted_content.replace(
        r#""futureField":"#,
        r#""zeta":1.50,"alpha":[true,null,"é\n"],"big":12345678901234567890,"futureField":"#,
    );
    let previous: NoteEnvelope = serde_json::from_str(&many).unwrap();
    let names: Vec<&str> = previous.unknown_fields().map(|(k, _)| k).collect();
    assert_eq!(names, ["zeta", "alpha", "big", "futureField"]);
    let sealed = seal_note_edit(&previous, &body, None, &tags(&[]), NOW, &key).unwrap();
    assert!(
        sealed.ends_with(concat!(
            r#""updatedAt":"2026-11-10T08:15:00.125Z","zeta":1.50,"alpha":[true,null,"é\n"],"#,
            r#""big":12345678901234567890,"futureField":{"kind":"checklist","items":[1,2,3]}}"#
        )),
        "{sealed}"
    );
}

#[test]
fn edit_reuses_wrapped_dek() {
    let key = account_key(&note_cases()[0].account_key_hex);
    for case in note_cases().iter().filter(|c| c.expected.kind == "opened") {
        let (previous, _) = opened(open_note(Some(&case.encrypted_content), &key), &case.id);
        let body = NoteBody::new("New title".into(), "New content".into(), None);
        let sealed = seal_note_edit(
            &previous,
            &body,
            Some("64b7f0c2e4a1b2c3d4e5f611"),
            &tags(&["a"]),
            NOW,
            &key,
        )
        .unwrap();
        let (edited, body) = opened(open_note(Some(&sealed), &key), &case.id);
        assert_eq!(edited.wrapped_dek(), previous.wrapped_dek(), "{}", case.id);
        assert_eq!(edited.field("version"), previous.field("version"));
        assert_eq!(edited.created_at(), previous.created_at());
        assert_eq!(edited.updated_at().as_deref(), Some(NOW));
        assert_eq!(
            edited.folder_id().as_deref(),
            Some("64b7f0c2e4a1b2c3d4e5f611")
        );
        // Fresh nonces: the ciphertext changed even though the DEK did not.
        assert_ne!(edited.title().nonce, previous.title().nonce);
        assert_ne!(edited.content().nonce, previous.content().nonce);
        // `ocr_text: None` keeps the previous OCR ciphertext untouched.
        assert_eq!(edited.ocr_text(), previous.ocr_text(), "{}", case.id);
        assert_body(
            &body,
            "New title",
            "New content",
            case.expected.ocr_text.as_deref(),
            &case.id,
        );
        // The title and content are under the fixture DEK.
        let dek = Dek::from_bytes(hex_array(&case.dek_hex));
        assert_eq!(&*decrypt_field(edited.title(), &dek).unwrap(), "New title");
    }
}

#[test]
fn edit_with_ocr_text_encrypts_it_even_when_empty() {
    let case = note_cases()
        .into_iter()
        .find(|c| c.id == "ocr-folder-multibyte")
        .unwrap();
    let key = account_key(&case.account_key_hex);
    let (previous, _) = opened(open_note(Some(&case.encrypted_content), &key), "ocr");
    let body = NoteBody::new("t".into(), "c".into(), Some(String::new()));
    let sealed = seal_note_edit(&previous, &body, None, &[], NOW, &key).unwrap();
    let (edited, body) = opened(open_note(Some(&sealed), &key), "ocr edit");
    assert_ne!(edited.ocr_text(), previous.ocr_text());
    assert_eq!(body.ocr_text.as_deref().map(String::as_str), Some(""));
    // `folder_id: None` keeps folderId as stored (the website's `updates.folderId` undefined).
    assert_eq!(
        edited.folder_id().as_deref(),
        Some("64b7f0c2e4a1b2c3d4e5f610")
    );
    assert_eq!(edited.field("folderId"), previous.field("folderId"));
}

#[test]
fn edit_under_another_account_key_fails() {
    let case = &note_cases()[0];
    let previous: NoteEnvelope = serde_json::from_str(&case.encrypted_content).unwrap();
    let body = NoteBody::new("t".into(), "c".into(), None);
    assert!(seal_note_edit(&previous, &body, None, &[], NOW, &other_key()).is_err());
}

#[test]
fn new_note_round_trips_and_has_version_number_2_and_inner_v2() {
    let key = AccountKey::from_bytes([7; 32]);
    let body = NoteBody::new(
        "Reisepläne 🗺\u{fe0f}".into(),
        "<p>\"quoted\" \\ back\u{1}slash \u{2028}</p>".into(),
        Some("OCR".into()),
    );
    let sealed = seal_new_note(
        &body,
        Some("64b7f0c2e4a1b2c3d4e5f610"),
        &tags(&["a", "b"]),
        NOW,
        &key,
    );
    assert!(
        sealed.starts_with(r#"{"version":2,"wrappedDek":""#),
        "{sealed}"
    );
    let json: serde_json::Value = serde_json::from_str(&sealed).unwrap();
    for field in ["title", "content", "ocrText"] {
        assert_eq!(json[field]["version"], "v2", "{field}");
    }
    let mut keys: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    let mut sorted = vec![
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
    sorted.sort_unstable();
    assert_eq!(keys, sorted);
    assert!(sealed.ends_with(&format!(
        r#""folderId":"64b7f0c2e4a1b2c3d4e5f610","tags":["a","b"],"createdAt":"{NOW}","updatedAt":"{NOW}"}}"#
    )));
    let (envelope, opened_body) = opened(open_note(Some(&sealed), &key), "new");
    assert_body(&opened_body, &body.title, &body.content, Some("OCR"), "new");
    assert_eq!(envelope.field("version"), Some("2"));
    assert_eq!(envelope.unknown_fields().count(), 0);

    // A fresh DEK each time.
    let again = seal_new_note(&body, None, &[], NOW, &key);
    let (second, _) = opened(open_note(Some(&again), &key), "again");
    assert_ne!(
        unwrap_dek(second.wrapped_dek(), &key)
            .unwrap()
            .expose_bytes(),
        unwrap_dek(envelope.wrapped_dek(), &key)
            .unwrap()
            .expose_bytes()
    );
}

#[test]
fn new_note_omits_empty_ocr_text_and_missing_folder() {
    let key = AccountKey::from_bytes([7; 32]);
    let body = NoteBody::new(String::new(), String::new(), Some(String::new()));
    let sealed = seal_new_note(&body, None, &[], NOW, &key);
    assert!(
        !sealed.contains("ocrText") && !sealed.contains("folderId"),
        "{sealed}"
    );
    assert!(sealed.contains(r#""tags":[]"#));
    let (_, body) = opened(open_note(Some(&sealed), &key), "empty");
    assert_body(&body, "", "", None, "empty");
}

#[test]
fn note_without_encrypted_content_is_no_content() {
    let key = AccountKey::from_bytes([7; 32]);
    assert!(matches!(open_note(None, &key), NoteOpen::NoContent));
    // An empty string is falsy on the website, so it is no content too.
    assert!(matches!(open_note(Some(""), &key), NoteOpen::NoContent));
}

#[test]
fn tampered_or_malformed_envelopes_are_undecryptable() {
    let case = &note_cases()[0];
    let key = account_key(&case.account_key_hex);
    let envelope: NoteEnvelope = serde_json::from_str(&case.encrypted_content).unwrap();

    let mut bad = Vec::new();
    let mut flip = |field: &str, text: &str| {
        let mut chars: Vec<char> = text.chars().collect();
        chars[3] = if chars[3] == 'A' { 'B' } else { 'A' };
        let tampered: String = chars.into_iter().collect();
        bad.push((
            field.to_owned(),
            case.encrypted_content.replace(text, &tampered),
        ));
    };
    flip("title ciphertext", &envelope.title().ciphertext);
    flip("content ciphertext", &envelope.content().ciphertext);
    flip("content nonce", &envelope.content().nonce);
    flip("wrappedDek", envelope.wrapped_dek());
    bad.push((
        "inner version".into(),
        case.encrypted_content
            .replacen(r#""version":"v2""#, r#""version":"v3""#, 1),
    ));
    bad.push(("missing title".into(), {
        let mut v: serde_json::Value = serde_json::from_str(&case.encrypted_content).unwrap();
        v.as_object_mut().unwrap().remove("title");
        v.to_string()
    }));
    for text in ["not json", "null", "42", "[]", "{}", r#"{"version":2}"#] {
        bad.push((text.into(), text.into()));
    }
    // What opening needs, with the wrong type: the website's decrypt throws on each.
    let tags = r#""tags":["home"],"#;
    for (what, to) in [
        ("truthy ocrText string", r#""ocrText":"abc","#),
        ("truthy ocrText number", r#""ocrText":1,"#),
        ("truthy ocrText array", r#""ocrText":[],"#),
        (
            "ocrText with numeric version",
            r#""ocrText":{"version":2,"ciphertext":"AAAA","nonce":"AAAA"},"#,
        ),
    ] {
        bad.push((
            what.into(),
            case.encrypted_content
                .replacen(tags, &format!("{to}{tags}"), 1),
        ));
    }
    let wrapped = format!(r#""wrappedDek":"{}","#, envelope.wrapped_dek());
    bad.push((
        "wrappedDek number".into(),
        case.encrypted_content
            .replacen(&wrapped, r#""wrappedDek":7,"#, 1),
    ));
    bad.push((
        "wrappedDek missing".into(),
        case.encrypted_content.replacen(&wrapped, "", 1),
    ));
    bad.push(("title a string".into(), {
        let title = serde_json::to_string(envelope.title()).unwrap();
        case.encrypted_content
            .replacen(&title, r#""Shopping list""#, 1)
    }));
    for (what, text) in &bad {
        assert!(
            matches!(open_note(Some(text), &key), NoteOpen::Undecryptable),
            "{what}"
        );
    }
    assert!(matches!(
        open_note(Some(&case.encrypted_content), &other_key()),
        NoteOpen::Undecryptable
    ));
}

/// Envelope shapes no current client writes but the website's `decryptServerNote` still opens:
/// it reads only `wrappedDek`, `title`, `content` and a truthy `ocrText`. Built from the
/// `basic` fixture by editing its JSON text, so the key order stays the fixture's.
fn odd_envelopes(basic: &str) -> Vec<(&'static str, String)> {
    let edit = |from: &str, to: &str| {
        assert_eq!(basic.matches(from).count(), 1, "{from}");
        basic.replacen(from, to, 1)
    };
    let tags = r#""tags":["home"],"#;
    vec![
        (
            "version \"2\"",
            edit(r#"{"version":2,"#, r#"{"version":"2","#),
        ),
        (
            "version 2.0",
            edit(r#"{"version":2,"#, r#"{"version":2.0,"#),
        ),
        (
            "version null",
            edit(r#"{"version":2,"#, r#"{"version":null,"#),
        ),
        ("version missing", edit(r#"{"version":2,"#, "{")),
        ("tags missing", edit(tags, "")),
        ("tags not strings", edit(tags, r#""tags":["home",7,null],"#)),
        ("tags a string", edit(tags, r#""tags":"home","#)),
        (
            "createdAt missing",
            edit(r#""createdAt":"2026-11-09T10:00:00.000Z","#, ""),
        ),
        (
            "updatedAt missing",
            edit(r#","updatedAt":"2026-11-09T10:05:30.250Z""#, ""),
        ),
        (
            "folderId number",
            edit(tags, &format!(r#""folderId":42,{tags}"#)),
        ),
        (
            "folderId object",
            edit(tags, &format!(r#""folderId":{{"id":"x"}},{tags}"#)),
        ),
        (
            "folderId null",
            edit(tags, &format!(r#""folderId":null,{tags}"#)),
        ),
        (
            "ocrText \"\"",
            edit(tags, &format!(r#""ocrText":"",{tags}"#)),
        ),
        ("ocrText 0", edit(tags, &format!(r#""ocrText":0,{tags}"#))),
        (
            "ocrText -0.0",
            edit(tags, &format!(r#""ocrText":-0.0,{tags}"#)),
        ),
        (
            "ocrText false",
            edit(tags, &format!(r#""ocrText":false,{tags}"#)),
        ),
        (
            "ocrText null",
            edit(tags, &format!(r#""ocrText":null,{tags}"#)),
        ),
    ]
}

#[test]
fn envelopes_the_website_opens_open_here_too() {
    let case = note_cases().into_iter().find(|c| c.id == "basic").unwrap();
    let key = account_key(&case.account_key_hex);
    for (what, text) in odd_envelopes(&case.encrypted_content) {
        let (envelope, body) = opened(open_note(Some(&text), &key), what);
        assert_body(
            &body,
            "Shopping list",
            "<p>Milk, eggs, bread</p>",
            None,
            what,
        );
        assert_eq!(envelope.ocr_text(), None, "{what}");
        // Read back byte for byte, odd fields included.
        assert_eq!(serde_json::to_string(&envelope).unwrap(), text, "{what}");
    }
    let odd = odd_envelopes(&case.encrypted_content);
    let get = |name: &str| {
        let text = &odd.iter().find(|(what, _)| *what == name).unwrap().1;
        serde_json::from_str::<NoteEnvelope>(text).unwrap()
    };
    // The typed accessors say "not there" for a field of another type.
    assert_eq!(get("folderId number").folder_id(), None);
    assert_eq!(get("folderId number").field("folderId"), Some("42"));
    assert_eq!(get("tags not strings").tags(), None);
    assert_eq!(get("tags missing").tags(), None);
    assert_eq!(get("createdAt missing").created_at(), None);
    assert_eq!(get("version missing").field("version"), None);
    assert_eq!(get("version 2.0").field("version"), Some("2.0"));
}

#[test]
fn editing_an_odd_envelope_keeps_its_fields_as_stored() {
    let case = note_cases().into_iter().find(|c| c.id == "basic").unwrap();
    let key = account_key(&case.account_key_hex);
    for (what, text) in odd_envelopes(&case.encrypted_content) {
        let (previous, _) = opened(open_note(Some(&text), &key), what);
        let body = NoteBody::new("Edited".into(), "<p>edited</p>".into(), None);
        let sealed = seal_note_edit(&previous, &body, None, &tags(&["t"]), NOW, &key).unwrap();
        let (edited, body) = opened(open_note(Some(&sealed), &key), what);
        assert_body(&body, "Edited", "<p>edited</p>", None, what);

        // `{ ...existing, title, content, ocrText, folderId, tags, updatedAt }`: existing keys
        // keep their place, missing ones are appended in that order.
        let mut expected_names: Vec<&str> = previous.fields().map(|(name, _)| name).collect();
        for name in ["tags", "updatedAt"] {
            if !expected_names.contains(&name) {
                expected_names.push(name);
            }
        }
        let names: Vec<&str> = edited.fields().map(|(name, _)| name).collect();
        assert_eq!(names, expected_names, "{what}");
        for (name, value) in previous.fields() {
            if !["title", "content", "tags", "updatedAt"].contains(&name) {
                assert_eq!(edited.field(name), Some(value), "{what}: {name}");
            }
        }
        assert_eq!(edited.tags(), Some(tags(&["t"])), "{what}");
        assert_eq!(edited.updated_at().as_deref(), Some(NOW), "{what}");
        // A field the envelope did not have is still missing.
        for name in ["version", "createdAt", "folderId", "ocrText"] {
            if previous.field(name).is_none() {
                assert_eq!(edited.field(name), None, "{what}: {name}");
            }
        }
    }
}

#[test]
fn envelope_version_is_not_checked_on_read() {
    let case = &note_cases()[0];
    let key = account_key(&case.account_key_hex);
    let v3 = case
        .encrypted_content
        .replacen(r#"{"version":2,"#, r#"{"version":3,"#, 1);
    let (envelope, body) = opened(open_note(Some(&v3), &key), "v3");
    assert_eq!(envelope.field("version"), Some("3"));
    assert_body(
        &body,
        "Shopping list",
        "<p>Milk, eggs, bread</p>",
        None,
        "v3",
    );
    // An edit keeps the version it found, like the website's spread.
    let sealed = seal_note_edit(&envelope, &body, None, &[], NOW, &key).unwrap();
    assert!(sealed.starts_with(r#"{"version":3,"#));
}

#[test]
fn repeated_envelope_keys_take_the_last_value_like_json_parse() {
    let case = &note_cases()[0];
    let key = account_key(&case.account_key_hex);
    let repeated = case.encrypted_content.replacen(
        r#""tags":["home"]"#,
        r#""tags":["first"],"x":1,"tags":["home"],"x":2"#,
        1,
    );
    let (envelope, _) = opened(open_note(Some(&repeated), &key), "repeated");
    assert_eq!(envelope.tags(), Some(tags(&["home"])));
    assert_eq!(envelope.unknown_fields().collect::<Vec<_>>(), [("x", "2")]);
}

// ---------------------------------------------------------------------------------------------
// prompt_envelope.json

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PromptCase {
    id: String,
    account_key_hex: String,
    dek_hex: Option<String>,
    data_nonce_hex: Option<String>,
    wrap_nonce_hex: Option<String>,
    stored: String,
    expected: TextExpected,
}

#[derive(Deserialize)]
struct TextExpected {
    kind: String,
    value: Option<String>,
}

fn prompt_cases() -> Vec<PromptCase> {
    load_cases("prompt_envelope.json")
}

fn assert_prompt(text: &PromptText, kind: &str, value: Option<&str>, what: &str) {
    let actual_kind = match text {
        PromptText::Decrypted(_) => "decrypted",
        PromptText::LegacyPlaintext(_) => "legacyPlaintext",
        PromptText::Undecryptable => "undecryptable",
    };
    assert_eq!(actual_kind, kind, "{what}");
    assert!(text.text() == value, "{what}: text differs");
}

#[test]
fn prompt_vectors_open_to_the_expected_text() {
    let cases = prompt_cases();
    let stored: Vec<&str> = cases.iter().map(|c| c.stored.as_str()).collect();
    assert!(stored.contains(&"null") && stored.contains(&"42"));
    for case in &cases {
        let key = account_key(&case.account_key_hex);
        let text = open_prompt(Some(&case.stored), None, &key);
        assert_prompt(
            &text,
            &case.expected.kind,
            case.expected.value.as_deref(),
            &case.id,
        );
        // A plaintext promptText next to an encryptedPromptText is ignored.
        let text = open_prompt(Some(&case.stored), Some("ignored"), &key);
        assert_prompt(
            &text,
            &case.expected.kind,
            case.expected.value.as_deref(),
            &case.id,
        );
    }
}

#[test]
fn prompt_vectors_seal_to_the_exact_wire() {
    let mut checked = 0;
    for case in prompt_cases()
        .iter()
        .filter(|c| c.expected.kind == "decrypted")
    {
        let key = account_key(&case.account_key_hex);
        let sealed = seal_prompt_with_nonces(
            case.expected.value.as_deref().unwrap(),
            &key,
            &Dek::from_bytes(hex_array(case.dek_hex.as_deref().unwrap())),
            &hex_array(case.data_nonce_hex.as_deref().unwrap()),
            &hex_array(case.wrap_nonce_hex.as_deref().unwrap()),
        );
        assert_eq!(sealed, case.stored, "{}", case.id);
        checked += 1;
    }
    assert_eq!(checked, 2);
}

#[test]
fn seal_prompt_uses_a_fresh_dek_every_time() {
    let key = AccountKey::from_bytes([9; 32]);
    let text = "Explain {{topic}} like I'm five 🙂";
    let (a, b) = (seal_prompt(text, &key), seal_prompt(text, &key));
    let wrapped = |s: &str| {
        let v: serde_json::Value = serde_json::from_str(s).unwrap();
        assert_eq!(
            v.as_object().unwrap().keys().collect::<Vec<_>>(),
            ["data", "wrappedDek"]
        );
        assert!(
            s.starts_with(r#"{"data":{"version":"v2","ciphertext":""#),
            "{s}"
        );
        v["wrappedDek"].as_str().unwrap().to_owned()
    };
    let (dek_a, dek_b) = (
        unwrap_dek(&wrapped(&a), &key).unwrap(),
        unwrap_dek(&wrapped(&b), &key).unwrap(),
    );
    assert_ne!(dek_a.expose_bytes(), dek_b.expose_bytes());
    for sealed in [a, b] {
        assert_prompt(
            &open_prompt(Some(&sealed), None, &key),
            "decrypted",
            Some(text),
            "fresh",
        );
    }
}

#[test]
fn prompt_legacy_non_json_is_plaintext() {
    let key = AccountKey::from_bytes([9; 32]);
    for stored in [
        "Write a haiku",
        "{not json",
        "null",
        "42",
        "true",
        r#""a JSON string""#,
        "[1,2]",
        r#"{"data":0,"wrappedDek":"a:b"}"#,      // falsy data
        r#"{"data":"","wrappedDek":"a:b"}"#,     // falsy data
        r#"{"data":null,"wrappedDek":"a:b"}"#,   // falsy data
        r#"{"data":{"x":1},"wrappedDek":null}"#, // wrappedDek not a string
        r#"{"data":{"x":1}}"#,
        r#"{"data":-0.0e5,"wrappedDek":"a:b"}"#, // zero, however it is spelled
        r#"{"data":{"x":1},"wrappedDek":"a:b","data":false}"#, // the last `data` wins
        " ",
    ] {
        assert_prompt(
            &open_prompt(Some(stored), None, &key),
            "legacyPlaintext",
            Some(stored),
            stored,
        );
    }
}

#[test]
fn prompt_envelope_shapes_that_do_not_open_are_undecryptable() {
    let case = prompt_cases()
        .into_iter()
        .find(|c| c.id == "encrypted")
        .unwrap();
    let key = account_key(&case.account_key_hex);
    let v: serde_json::Value = serde_json::from_str(&case.stored).unwrap();
    let wrapped = v["wrappedDek"].as_str().unwrap();
    let data = &v["data"];
    let ciphertext = data["ciphertext"].as_str().unwrap();
    let mut tampered = ciphertext.to_owned();
    tampered.replace_range(5..6, if &ciphertext[5..6] == "A" { "B" } else { "A" });
    for stored in [
        // Truthy `data` that is not an EncryptedField.
        format!(r#"{{"data":"text","wrappedDek":"{wrapped}"}}"#),
        format!(r#"{{"data":[],"wrappedDek":"{wrapped}"}}"#),
        format!(r#"{{"data":1,"wrappedDek":"{wrapped}"}}"#),
        format!(
            r#"{{"data":{{"version":2,"ciphertext":"{ciphertext}","nonce":"{}"}},"wrappedDek":"{wrapped}"}}"#,
            data["nonce"].as_str().unwrap()
        ),
        // Tampered ciphertext; a wrappedDek that is not a wrap at all.
        case.stored.replace(ciphertext, &tampered),
        case.stored.replace(wrapped, "nope"),
        case.stored.replace(wrapped, ""),
    ] {
        assert_prompt(
            &open_prompt(Some(&stored), None, &key),
            "undecryptable",
            None,
            &stored,
        );
    }
    assert_prompt(
        &open_prompt(Some(&case.stored), None, &other_key()),
        "undecryptable",
        None,
        "other key",
    );
}

#[test]
fn prompt_without_encrypted_text_uses_plaintext_field() {
    let key = AccountKey::from_bytes([9; 32]);
    let imported = "Imported prompt {{x}}";
    assert_prompt(
        &open_prompt(None, Some(imported), &key),
        "legacyPlaintext",
        Some(imported),
        "none",
    );
    // An empty encryptedPromptText is falsy on the website.
    assert_prompt(
        &open_prompt(Some(""), Some(imported), &key),
        "legacyPlaintext",
        Some(imported),
        "empty",
    );
    assert_prompt(
        &open_prompt(None, None, &key),
        "legacyPlaintext",
        Some(""),
        "neither",
    );
}

// ---------------------------------------------------------------------------------------------
// vault_fields.json

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VaultCase {
    id: String,
    account_key_hex: String,
    nonce_hex: Option<String>,
    encrypted_value: String,
    encrypted_value_utf8_hex: Option<String>,
    expected: TextExpected,
}

fn vault_cases() -> Vec<VaultCase> {
    load_cases("vault_fields.json")
}

fn vault_kind(value: &VaultValue) -> &'static str {
    match value {
        VaultValue::Empty => "empty",
        VaultValue::Whitespace(_) => "whitespace",
        VaultValue::Decrypted(_) => "decrypted",
        VaultValue::LegacyPlaintext(_) => "legacyPlaintext",
        VaultValue::Undecryptable { .. } => "undecryptable",
    }
}

#[test]
fn vault_vectors_open_to_the_expected_kind() {
    let cases = vault_cases();
    let mut kinds: Vec<&str> = cases.iter().map(|c| c.expected.kind.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            "decrypted",
            "empty",
            "legacyPlaintext",
            "undecryptable",
            "whitespace"
        ]
    );
    for case in &cases {
        if let Some(utf8) = &case.encrypted_value_utf8_hex {
            assert_eq!(
                case.encrypted_value.as_bytes(),
                hex(utf8),
                "{}: fixture bytes",
                case.id
            );
        }
        let key = account_key(&case.account_key_hex);
        let value = open_vault_value(&case.encrypted_value, &key);
        assert_eq!(vault_kind(&value), case.expected.kind, "{}", case.id);
        match &value {
            VaultValue::Empty => assert_eq!(value.text(), Some("")),
            VaultValue::Undecryptable { stored } => {
                assert_eq!(stored, &case.encrypted_value, "{}", case.id);
                assert_eq!(value.text(), None);
            }
            _ => assert!(
                value.text() == case.expected.value.as_deref(),
                "{}: text",
                case.id
            ),
        }
    }
}

#[test]
fn vault_vectors_seal_to_the_exact_wire() {
    let mut checked = 0;
    for case in vault_cases()
        .iter()
        .filter(|c| c.expected.kind == "decrypted")
    {
        let key = account_key(&case.account_key_hex);
        let value = VaultValue::Decrypted(z(case.expected.value.as_deref().unwrap()));
        let sealed = seal_vault_value_with_nonce(
            &value,
            &key,
            &hex_array(case.nonce_hex.as_deref().unwrap()),
        );
        // The stored value may carry leading whitespace another writer added; ours is compact.
        assert_eq!(sealed, case.encrypted_value.trim_start(), "{}", case.id);
        checked += 1;
    }
    assert_eq!(checked, 3);
}

// What the website's save path (`encryptFields` + `localToServerVaultBody`) writes for each
// opened fixture value.
#[test]
fn vault_vectors_save_like_the_website() {
    for case in &vault_cases() {
        let key = account_key(&case.account_key_hex);
        let value = open_vault_value(&case.encrypted_value, &key);
        let sealed = seal_vault_value(&value, &key);
        match case.expected.kind.as_str() {
            // Never encrypted: written back as stored.
            "empty" | "whitespace" | "undecryptable" => {
                assert_eq!(sealed, case.encrypted_value, "{}", case.id)
            }
            // Encrypted (again) with a fresh nonce; it opens to the same text.
            "decrypted" | "legacyPlaintext" => {
                let field: EncryptedField = serde_json::from_str(&sealed).unwrap();
                assert_eq!(
                    serde_json::to_string(&field).unwrap(),
                    sealed,
                    "{}: compact JSON",
                    case.id
                );
                let reopened = open_vault_value(&sealed, &key);
                assert_eq!(vault_kind(&reopened), "decrypted", "{}", case.id);
                assert!(
                    reopened.text() == case.expected.value.as_deref(),
                    "{}",
                    case.id
                );
            }
            kind => panic!("{}: unknown kind {kind}", case.id),
        }
    }
}

#[test]
fn vault_placeholder_space_is_empty() {
    let key = AccountKey::from_bytes([3; 32]);
    assert_eq!(EMPTY_PLACEHOLDER, " ");
    assert_eq!(open_vault_value(" ", &key), VaultValue::Empty);
    // The server never stores "", but the website reads it as empty too.
    assert_eq!(open_vault_value("", &key), VaultValue::Empty);
    assert_eq!(seal_vault_value(&VaultValue::Empty, &key), " ");
    assert_eq!(seal_vault_value(&VaultValue::Decrypted(z("")), &key), " ");
    assert_eq!(
        seal_vault_value(&VaultValue::LegacyPlaintext(z("")), &key),
        " "
    );
}

#[test]
fn vault_whitespace_is_never_encrypted() {
    let key = AccountKey::from_bytes([3; 32]);
    for text in ["  ", "\t", "\u{feff}", "\u{a0} \u{a0}", "\u{3000}\n"] {
        assert_eq!(
            open_vault_value(text, &key),
            VaultValue::Whitespace(z(text)),
            "{text:?}"
        );
        // The website's encryptFields leaves a whitespace-only value as it is, typed or not.
        for value in [
            VaultValue::Whitespace(z(text)),
            VaultValue::Decrypted(z(text)),
            VaultValue::LegacyPlaintext(z(text)),
        ] {
            assert_eq!(seal_vault_value(&value, &key), text, "{text:?}");
        }
    }
    // U+0085 is not JavaScript whitespace: it is legacy plaintext and gets encrypted.
    let nel = open_vault_value("\u{85}", &key);
    assert_eq!(nel, VaultValue::LegacyPlaintext(z("\u{85}")));
    let sealed = seal_vault_value(&nel, &key);
    assert_eq!(
        open_vault_value(&sealed, &key),
        VaultValue::Decrypted(z("\u{85}"))
    );
}

#[test]
fn vault_undecryptable_is_written_back_verbatim() {
    let key = AccountKey::from_bytes([3; 32]);
    let foreign = serde_json::to_string(&encrypt_field("secret", &other_key())).unwrap();
    let field: EncryptedField = serde_json::from_str(&foreign).unwrap();
    let mut tampered = field.clone();
    tampered.ciphertext.replace_range(
        0..1,
        if field.ciphertext.starts_with('A') {
            "B"
        } else {
            "A"
        },
    );
    let tampered = serde_json::to_string(&tampered).unwrap();
    for stored in [
        foreign.clone(),
        tampered,
        format!(" \n{foreign}\t"),
        r#"{"version":2,"ciphertext":"AAAA","nonce":"AAAA"}"#.to_owned(),
        r#"{"version":"v1","ciphertext":"AAAA","nonce":"AAAA"}"#.to_owned(),
        r#"{"version":true,"ciphertext":1,"nonce":[]}"#.to_owned(),
        r#"{"version":"v2","ciphertext":"AAAA","nonce":"AAAA"}"#.to_owned(), // nonce too short
        r#"{"version":"v2","ciphertext":"A A","nonce":"AAAA"}"#.to_owned(),  // not base64
    ] {
        let value = open_vault_value(&stored, &key);
        assert_eq!(
            value,
            VaultValue::Undecryptable {
                stored: stored.clone()
            },
            "{stored}"
        );
        assert_eq!(value.text(), None);
        assert_eq!(seal_vault_value(&value, &key), stored);
    }
}

#[test]
fn vault_looks_encrypted_follows_javascript_truthiness() {
    let key = AccountKey::from_bytes([3; 32]);
    for stored in [
        r#"{"version":"","ciphertext":"AAAA","nonce":"AAAA"}"#,
        r#"{"version":0,"ciphertext":"AAAA","nonce":"AAAA"}"#,
        r#"{"version":"v2","ciphertext":null,"nonce":"AAAA"}"#,
        r#"{"version":"v2","ciphertext":"AAAA","nonce":false}"#,
        r#"{"version":"v2","ciphertext":"AAAA","nonce":-0e0}"#,
        r#"{"version":"v2","ciphertext":"AAAA","nonce":"AAAA","nonce":""}"#, // last one wins
        r#"{"version":"v2","ciphertext":"AAAA"}"#,
        r#"{"version":"v2","ciphertext":"AAAA","nonce":"AAAA"} trailing"#,
        // JS trim() strips U+FEFF / U+00A0 before the `{` check, but JSON.parse rejects them.
        "\u{feff}{\"version\":\"v2\",\"ciphertext\":\"AAAA\",\"nonce\":\"AAAA\"}",
        "\u{a0}{\"version\":\"v2\",\"ciphertext\":\"AAAA\",\"nonce\":\"AAAA\"}",
        "[1]",
        "hunter2",
    ] {
        assert_eq!(
            open_vault_value(stored, &key),
            VaultValue::LegacyPlaintext(z(stored)),
            "{stored}"
        );
    }
}

#[test]
fn vault_repeated_keys_take_the_last_value_like_json_parse() {
    let key = AccountKey::from_bytes([3; 32]);
    let field = encrypt_field("opens", &key);
    let stored = format!(
        r#"{{"nonce":"","version":"v1","ciphertext":"x","version":"{}","ciphertext":"{}","nonce":"{}"}}"#,
        field.version, field.ciphertext, field.nonce
    );
    assert_eq!(
        open_vault_value(&stored, &key),
        VaultValue::Decrypted(z("opens"))
    );
}

// Known bug #44: text the user types is encrypted even when it is shaped like a stored value.
#[test]
fn typed_text_shaped_like_an_envelope_is_encrypted() {
    let key = AccountKey::from_bytes([3; 32]);
    let typed = serde_json::to_string(&encrypt_field("inner", &key)).unwrap();
    let sealed = seal_vault_value(&VaultValue::Decrypted(z(&typed)), &key);
    assert_ne!(sealed, typed);
    assert_eq!(
        open_vault_value(&sealed, &key),
        VaultValue::Decrypted(z(&typed))
    );
}

#[test]
fn vault_seal_uses_a_fresh_nonce_under_the_account_key() {
    let key = AccountKey::from_bytes([3; 32]);
    let value = VaultValue::Decrypted(z("pä$$wörd"));
    let (a, b) = (
        seal_vault_value(&value, &key),
        seal_vault_value(&value, &key),
    );
    assert_ne!(a, b);
    let field: EncryptedField = serde_json::from_str(&a).unwrap();
    assert_eq!(b64url_decode(&field.nonce).unwrap().len(), 24);
    // No DEK: the account key opens it directly.
    assert_eq!(&*decrypt_field(&field, &key).unwrap(), "pä$$wörd");
}
