//! Field encryption, DEK wrap and base64 against the frozen libsodium-wrappers 0.8.4 vectors
//! (`tests/vectors/xchacha_field.json`, `dek_wrap.json`, `base64_negative.json`).

mod common;

use common::{hex, hex_array, load_cases};
use memento_core::crypto::dek::wrap_dek_with_nonce;
use memento_core::crypto::encoding::{b64url_decode, b64url_decode_canonical, b64url_encode};
use memento_core::crypto::field::encrypt_field_with_nonce;
use memento_core::crypto::{
    AccountKey, CryptoError, Dek, EncryptedField, decrypt_field, encrypt_field, unwrap_dek,
    wrap_dek,
};
use serde::Deserialize;

const BOM_UTF8: [u8; 3] = [0xef, 0xbb, 0xbf];

// ---------------------------------------------------------------------------------------------
// xchacha_field.json

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FieldCase {
    id: String,
    key_hex: String,
    nonce_hex: String,
    plaintext: Option<String>,
    plaintext_utf8_hex: Option<String>,
    decrypted: Option<String>,
    wire: EncryptedField,
    negative: Option<String>,
    expected_error: Option<String>,
}

fn field_cases() -> Vec<FieldCase> {
    load_cases("xchacha_field.json")
}

fn field_key(case: &FieldCase) -> AccountKey {
    AccountKey::from_bytes(hex_array(&case.key_hex))
}

#[test]
fn field_vectors_encrypt_to_the_exact_wire() {
    let mut checked = 0;
    for case in field_cases().iter().filter(|c| c.negative.is_none()) {
        let id = &case.id;
        let plaintext = case
            .plaintext
            .as_deref()
            .expect("positive case has plaintext");
        let utf8 = hex(case
            .plaintext_utf8_hex
            .as_deref()
            .expect("plaintextUtf8Hex"));
        assert_eq!(
            plaintext.as_bytes(),
            utf8,
            "{id}: fixture plaintext vs plaintextUtf8Hex"
        );

        let wire =
            encrypt_field_with_nonce(plaintext, &field_key(case), &hex_array(&case.nonce_hex));
        assert_eq!(wire, case.wire, "{id}: wire");
        assert_eq!(wire.version, "v2", "{id}: version");
        checked += 1;
    }
    assert_eq!(checked, 6, "positive xchacha cases");
}

#[test]
fn field_vectors_decrypt_and_drop_exactly_one_leading_bom() {
    for case in field_cases().iter().filter(|c| c.negative.is_none()) {
        let id = &case.id;
        let decrypted = decrypt_field(&case.wire, &field_key(case))
            .unwrap_or_else(|e| panic!("{id}: decrypt failed: {e:?}"));

        // Compare bytes, not text: the BOM cases are invisible in an editor.
        let utf8 = hex(case
            .plaintext_utf8_hex
            .as_deref()
            .expect("plaintextUtf8Hex"));
        let expected = utf8.strip_prefix(&BOM_UTF8[..]).unwrap_or(&utf8);
        assert_eq!(decrypted.as_bytes(), expected, "{id}: decrypted bytes");
        assert_eq!(
            Some(decrypted.as_str()),
            case.decrypted.as_deref(),
            "{id}: decrypted"
        );
    }
}

#[test]
fn double_bom_keeps_the_second_bom() {
    let case = field_cases()
        .into_iter()
        .find(|c| c.id == "double-bom")
        .expect("double-bom case");
    let decrypted = decrypt_field(&case.wire, &field_key(&case)).expect("double-bom decrypts");
    assert_eq!(decrypted.chars().collect::<Vec<_>>(), ['\u{feff}', 'x']);
}

#[test]
fn field_negative_vectors_fail_with_the_mapped_error() {
    let mut checked = 0;
    for case in field_cases().iter().filter(|c| c.negative.is_some()) {
        let id = &case.id;
        let negative = case.negative.as_deref().unwrap();
        // The website throws one "Decryption failed" for all of these; Rust tells a MAC failure
        // apart from text that opened but is not UTF-8.
        let expected = match (case.expected_error.as_deref(), negative) {
            (Some("decrypt"), "invalid_utf8") => CryptoError::BadUtf8,
            (Some("decrypt"), "tampered_ciphertext" | "tampered_tag" | "wrong_key") => {
                CryptoError::Decrypt
            }
            other => panic!("{id}: unmapped negative case {other:?}"),
        };
        assert_eq!(
            decrypt_field(&case.wire, &field_key(case)),
            Err(expected),
            "{id}"
        );
        checked += 1;
    }
    assert_eq!(checked, 4, "negative xchacha cases");
}

/// Re-encodes `s` with byte `index` XOR 0x01.
fn flip_b64(s: &str, index: usize) -> String {
    let mut bytes = b64url_decode(s).expect("valid base64");
    bytes[index] ^= 0x01;
    b64url_encode(&bytes)
}

#[test]
fn tampering_with_any_part_of_a_field_fails_to_decrypt() {
    let key = AccountKey::from_bytes([7; 32]);
    let good = encrypt_field("secret note", &key);
    let ct_len = b64url_decode(&good.ciphertext).unwrap().len();
    for index in [0, ct_len - 17, ct_len - 16, ct_len - 1] {
        let field = EncryptedField {
            ciphertext: flip_b64(&good.ciphertext, index),
            ..good.clone()
        };
        assert_eq!(
            decrypt_field(&field, &key),
            Err(CryptoError::Decrypt),
            "ciphertext byte {index}"
        );
    }
    for index in [0, 12, 23] {
        let field = EncryptedField {
            nonce: flip_b64(&good.nonce, index),
            ..good.clone()
        };
        assert_eq!(
            decrypt_field(&field, &key),
            Err(CryptoError::Decrypt),
            "nonce byte {index}"
        );
    }
    assert_eq!(
        decrypt_field(&good, &AccountKey::from_bytes([8; 32])),
        Err(CryptoError::Decrypt)
    );
    assert_eq!(decrypt_field(&good, &key).as_deref(), Ok("secret note"));
}

#[test]
fn only_version_v2_is_accepted() {
    let key = AccountKey::from_bytes([7; 32]);
    let good = encrypt_field("x", &key);
    for version in ["v1", "", "V2", "v2 ", "2", "v3"] {
        let field = EncryptedField {
            version: version.to_owned(),
            ..good.clone()
        };
        assert_eq!(
            decrypt_field(&field, &key),
            Err(CryptoError::UnsupportedVersion),
            "{version:?}"
        );
    }
}

#[test]
fn malformed_field_encodings_are_rejected() {
    let key = AccountKey::from_bytes([7; 32]);
    let good = encrypt_field("x", &key);
    let with = |ciphertext: &str, nonce: &str| EncryptedField {
        version: "v2".to_owned(),
        ciphertext: ciphertext.to_owned(),
        nonce: nonce.to_owned(),
    };

    // Padded or standard-alphabet base64 is not what libsodium's default decoder accepts.
    let padded = format!("{}=", good.ciphertext);
    assert_eq!(
        decrypt_field(&with(&padded, &good.nonce), &key),
        Err(CryptoError::BadEncoding)
    );
    let spaced = format!(" {}", good.nonce);
    assert_eq!(
        decrypt_field(&with(&good.ciphertext, &spaced), &key),
        Err(CryptoError::BadEncoding)
    );

    // A nonce that is not 24 bytes.
    let short_nonce = b64url_encode(&[0; 23]);
    assert_eq!(
        decrypt_field(&with(&good.ciphertext, &short_nonce), &key),
        Err(CryptoError::BadLength)
    );
    let long_nonce = b64url_encode(&[0; 25]);
    assert_eq!(
        decrypt_field(&with(&good.ciphertext, &long_nonce), &key),
        Err(CryptoError::BadLength)
    );

    // Shorter than a tag, or empty: libsodium fails the decrypt.
    for ct in [String::new(), b64url_encode(&[0; 15])] {
        assert_eq!(
            decrypt_field(&with(&ct, &good.nonce), &key),
            Err(CryptoError::Decrypt),
            "{ct:?}"
        );
    }
}

#[test]
fn random_nonce_round_trip_with_both_key_types() {
    let account_key = AccountKey::from_bytes([3; 32]);
    let dek = Dek::generate();
    let text = "\u{feff}héllo 👋";

    let a = encrypt_field(text, &account_key);
    let b = encrypt_field(text, &account_key);
    assert_ne!(a.nonce, b.nonce, "fresh nonce per call");
    assert_ne!(a.ciphertext, b.ciphertext);
    assert_eq!(b64url_decode(&a.nonce).unwrap().len(), 24);
    // The BOM is dropped on the way out, as the website's to_string does.
    assert_eq!(decrypt_field(&a, &account_key).as_deref(), Ok("héllo 👋"));

    let c = encrypt_field(text, &dek);
    assert_eq!(decrypt_field(&c, &dek).as_deref(), Ok("héllo 👋"));
    assert_eq!(decrypt_field(&c, &account_key), Err(CryptoError::Decrypt));
}

#[test]
fn encrypted_field_json_matches_the_website_shape() {
    let field = EncryptedField {
        version: "v2".to_owned(),
        ciphertext: "voOJAavPClywHIPeTT6aZRdHsX4b".to_owned(),
        nonce: "Bkz55f9zqMmIXuThX4MY0Bd_LWsfc1oE".to_owned(),
    };
    let json = serde_json::to_string(&field).unwrap();
    assert_eq!(
        json,
        r#"{"version":"v2","ciphertext":"voOJAavPClywHIPeTT6aZRdHsX4b","nonce":"Bkz55f9zqMmIXuThX4MY0Bd_LWsfc1oE"}"#
    );
    assert_eq!(
        serde_json::from_str::<EncryptedField>(&json).unwrap(),
        field
    );
}

// ---------------------------------------------------------------------------------------------
// dek_wrap.json

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WrapCase {
    id: String,
    account_key_hex: String,
    dek_hex: Option<String>,
    nonce_hex: String,
    boxed_hex: String,
    wrapped: String,
    negative: Option<String>,
    expected_error: Option<String>,
}

fn wrap_cases() -> Vec<WrapCase> {
    load_cases("dek_wrap.json")
}

#[test]
fn dek_wrap_vectors_wrap_to_the_exact_string() {
    let mut checked = 0;
    for case in wrap_cases().iter().filter(|c| c.negative.is_none()) {
        let id = &case.id;
        let account_key = AccountKey::from_bytes(hex_array(&case.account_key_hex));
        let dek = Dek::from_bytes(hex_array(case.dek_hex.as_deref().expect("dekHex")));
        let wrapped = wrap_dek_with_nonce(&dek, &account_key, &hex_array(&case.nonce_hex));
        assert_eq!(wrapped, case.wrapped, "{id}: wrapped");

        // The first part is libsodium's crypto_secretbox_easy output: tag16 ‖ ct32.
        let (boxed, nonce) = wrapped.split_once(':').unwrap();
        assert_eq!(
            b64url_decode(boxed).unwrap(),
            hex(&case.boxed_hex),
            "{id}: boxed"
        );
        assert_eq!(
            b64url_decode(nonce).unwrap(),
            hex(&case.nonce_hex),
            "{id}: nonce"
        );
        assert_eq!((boxed.len(), nonce.len()), (64, 32), "{id}: part lengths");
        checked += 1;
    }
    assert_eq!(checked, 3, "positive dek_wrap cases");
}

#[test]
fn dek_wrap_vectors_unwrap_to_the_dek() {
    for case in wrap_cases().iter().filter(|c| c.negative.is_none()) {
        let id = &case.id;
        let account_key = AccountKey::from_bytes(hex_array(&case.account_key_hex));
        let dek = unwrap_dek(&case.wrapped, &account_key)
            .unwrap_or_else(|e| panic!("{id}: unwrap failed: {e:?}"));
        assert_eq!(
            dek.expose_bytes()[..],
            hex(case.dek_hex.as_deref().unwrap()),
            "{id}: dek"
        );
    }
}

#[test]
fn dek_wrap_negative_vectors_fail_to_unwrap() {
    let mut checked = 0;
    for case in wrap_cases().iter().filter(|c| c.negative.is_some()) {
        let id = &case.id;
        assert_eq!(
            case.expected_error.as_deref(),
            Some("unwrap"),
            "{id}: expectedError"
        );
        let account_key = AccountKey::from_bytes(hex_array(&case.account_key_hex));
        assert_eq!(
            unwrap_dek(&case.wrapped, &account_key).err(),
            Some(CryptoError::Decrypt),
            "{id}: {:?}",
            case.negative
        );
        checked += 1;
    }
    assert_eq!(checked, 3, "negative dek_wrap cases");
}

#[test]
fn tampering_with_a_wrapped_dek_fails_to_unwrap() {
    let account_key = AccountKey::from_bytes([5; 32]);
    let wrapped = wrap_dek(&Dek::generate(), &account_key);
    let (boxed, nonce) = wrapped.split_once(':').unwrap();
    for index in [0, 15, 16, 47] {
        let tampered = format!("{}:{nonce}", flip_b64(boxed, index));
        assert_eq!(
            unwrap_dek(&tampered, &account_key).err(),
            Some(CryptoError::Decrypt),
            "box {index}"
        );
    }
    for index in [0, 23] {
        let tampered = format!("{boxed}:{}", flip_b64(nonce, index));
        assert_eq!(
            unwrap_dek(&tampered, &account_key).err(),
            Some(CryptoError::Decrypt),
            "nonce {index}"
        );
    }
    let other = AccountKey::from_bytes([6; 32]);
    assert_eq!(
        unwrap_dek(&wrapped, &other).err(),
        Some(CryptoError::Decrypt)
    );
}

#[test]
fn random_dek_wrap_round_trip() {
    let account_key = AccountKey::from_bytes([9; 32]);
    let dek = Dek::generate();
    assert_ne!(
        dek.expose_bytes(),
        Dek::generate().expose_bytes(),
        "fresh DEK per call"
    );

    let a = wrap_dek(&dek, &account_key);
    let b = wrap_dek(&dek, &account_key);
    assert_ne!(a, b, "fresh nonce per wrap");
    let (boxed, nonce) = a.split_once(':').unwrap();
    assert_eq!((boxed.len(), nonce.len()), (64, 32));
    for wrapped in [a, b] {
        let unwrapped = unwrap_dek(&wrapped, &account_key).expect("round trip");
        assert_eq!(unwrapped.expose_bytes(), dek.expose_bytes());
    }
}

#[test]
fn wrapped_dek_string_is_split_like_the_website() {
    let account_key = AccountKey::from_bytes([5; 32]);
    let dek = Dek::from_bytes([0x42; 32]);
    let wrapped = wrap_dek(&dek, &account_key);
    let (boxed, nonce) = wrapped.split_once(':').unwrap();

    // `split(':')` keeps only the first two parts; the rest is ignored.
    for extra in [":", ":x", ":anything:else"] {
        let unwrapped = unwrap_dek(&format!("{wrapped}{extra}"), &account_key)
            .unwrap_or_else(|e| panic!("{extra:?}: {e:?}"));
        assert_eq!(unwrapped.expose_bytes(), &[0x42; 32]);
    }

    // No separator at all.
    for s in ["", boxed, "abc"] {
        assert_eq!(
            unwrap_dek(s, &account_key).err(),
            Some(CryptoError::MissingSeparator),
            "{s:?}"
        );
    }
    // Empty or bad parts.
    assert_eq!(
        unwrap_dek(&format!(":{nonce}"), &account_key).err(),
        Some(CryptoError::Decrypt)
    );
    assert_eq!(
        unwrap_dek(&format!("{boxed}:"), &account_key).err(),
        Some(CryptoError::BadLength)
    );
    assert_eq!(
        unwrap_dek(&format!("{boxed}=:{nonce}"), &account_key).err(),
        Some(CryptoError::BadEncoding)
    );
    assert_eq!(
        unwrap_dek(&format!("{boxed}:{nonce} "), &account_key).err(),
        Some(CryptoError::BadEncoding)
    );
    let short_nonce = b64url_encode(&[0; 23]);
    assert_eq!(
        unwrap_dek(&format!("{boxed}:{short_nonce}"), &account_key).err(),
        Some(CryptoError::BadLength)
    );
}

#[test]
fn unwrap_requires_a_32_byte_dek() {
    use crypto_secretbox::XSalsa20Poly1305;
    use crypto_secretbox::aead::{Aead, KeyInit};

    let key = [5; 32];
    let account_key = AccountKey::from_bytes(key);
    let nonce = [1; 24];
    let cipher = XSalsa20Poly1305::new(&key.into());
    for len in [0, 16, 31, 33, 64] {
        // A well-formed secretbox of the wrong length, made the way libsodium would.
        let boxed = cipher.encrypt(&nonce.into(), &vec![0xaa; len][..]).unwrap();
        let wrapped = format!("{}:{}", b64url_encode(&boxed), b64url_encode(&nonce));
        assert_eq!(
            unwrap_dek(&wrapped, &account_key).err(),
            Some(CryptoError::BadLength),
            "{len} bytes"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// base64_negative.json

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Base64Case {
    name: String,
    decoder: String,
    expected_bytes: Option<usize>,
    input: String,
    valid: bool,
    bytes_hex: Option<String>,
}

#[test]
fn base64_vectors_match_the_decoder_they_name() {
    let mut checked = (0, 0);
    for case in load_cases::<Base64Case>("base64_negative.json") {
        let label = format!("{} / {:?} ({:?})", case.decoder, case.name, case.input);
        let result = match case.decoder.as_str() {
            "sodium_default" => {
                checked.0 += 1;
                b64url_decode(&case.input)
            }
            "canonical" => {
                checked.1 += 1;
                let len = case
                    .expected_bytes
                    .expect("canonical case has expectedBytes");
                b64url_decode_canonical(&case.input, len)
            }
            other => panic!("{label}: unknown decoder {other}"),
        };
        if case.valid {
            let expected = hex(case.bytes_hex.as_deref().expect("valid case has bytesHex"));
            assert_eq!(result.as_deref(), Ok(&expected[..]), "{label}");
            assert_eq!(b64url_encode(&expected), case.input, "{label}: encode");
        } else {
            assert!(result.is_err(), "{label}: accepted, decoded to {result:?}");
        }
    }
    assert_eq!(checked, (25, 9), "(sodium_default, canonical) cases");
}
