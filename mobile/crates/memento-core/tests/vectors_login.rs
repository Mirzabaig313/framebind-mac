//! The login credential (formats §1) against the website's frozen known-answer vectors
//! (`website/src/shared/lib/crypto/__tests__/authHash.vectors.json`, read in place) and the
//! `crypto_kdf_derive_from_key` vectors (`tests/vectors/kdf_subkey.json`).

mod common;

use std::path::PathBuf;

use common::{hex, hex_array, load_cases};
use memento_core::crypto::encoding::{b64std_decode_exact, b64url_decode_canonical};
use memento_core::crypto::login::derive_stretched;
use memento_core::crypto::{
    AuthHash, CryptoError, KdfParams, Prelogin, check_params, derive_auth_hash, kdf_subkey,
};
use serde::Deserialize;

/// The vectors' salt `a3f1c07e…2a14` as the server sends it (formats §1.1).
const SALT_B64: &str = "o/HAfludLkhh8MO32V4qFA==";

// ---------------------------------------------------------------------------------------------
// authHash.vectors.json (the website's own KAT; "do not regenerate")

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthVectors {
    kdf: KdfParams,
    salt_hex: String,
    cases: Vec<AuthCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthCase {
    name: String,
    password: String,
    stretched_hex: String,
    auth_hash: String,
}

fn auth_vectors() -> AuthVectors {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "..",
        "website",
        "src",
        "shared",
        "lib",
        "crypto",
        "__tests__",
        "authHash.vectors.json",
    ]
    .iter()
    .collect();
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read fixture {}: {e}", path.display()));
    let vectors: AuthVectors = serde_json::from_str(&text).expect("parse authHash.vectors.json");
    assert_eq!(vectors.cases.len(), 6, "authHash.vectors.json case count");
    vectors
}

/// The prelogin answer the vectors correspond to, with the salt in the server's encoding.
fn vector_prelogin(vectors: &AuthVectors) -> Prelogin {
    assert_eq!(
        b64std_decode_exact::<16>(SALT_B64).expect("salt decodes"),
        hex_array::<16>(&vectors.salt_hex),
        "SALT_B64 is the vectors' saltHex"
    );
    Prelogin {
        kdf: vectors.kdf.clone(),
        salt: SALT_B64.to_owned(),
    }
}

fn prelogin(alg: &str, m_kib: u32, t: u32, p: u32, salt: &str) -> Prelogin {
    Prelogin {
        kdf: KdfParams {
            alg: alg.to_owned(),
            m_kib,
            t,
            p,
        },
        salt: salt.to_owned(),
    }
}

fn default_prelogin() -> Prelogin {
    prelogin("argon2id13", 65536, 3, 1, SALT_B64)
}

#[test]
fn vectors_stretch_to_the_exact_argon2id_output() {
    let vectors = auth_vectors();
    let prelogin = vector_prelogin(&vectors);
    for case in &vectors.cases {
        let stretched = derive_stretched(&case.password, &prelogin)
            .unwrap_or_else(|e| panic!("{}: {e}", case.name));
        assert_eq!(
            stretched.expose_bytes()[..],
            hex(&case.stretched_hex)[..],
            "{}: stretchedHex",
            case.name
        );
    }
}

#[test]
fn vectors_derive_the_exact_auth_hash() {
    let vectors = auth_vectors();
    let prelogin = vector_prelogin(&vectors);
    for case in &vectors.cases {
        let auth = derive_auth_hash(&case.password, &prelogin)
            .unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let wire = auth.as_wire();
        assert_eq!(wire, case.auth_hash, "{}: authHash", case.name);
        // The server's canonical check: 43 chars of b64url that round-trips to 32 bytes.
        assert_eq!(wire.len(), 43, "{}", case.name);
        b64url_decode_canonical(&wire, 32).unwrap_or_else(|e| panic!("{}: {e}", case.name));
    }
}

#[test]
fn auth_hash_is_the_mmauth01_subkey_of_the_stretched_key() {
    let vectors = auth_vectors();
    for case in &vectors.cases {
        let stretched = hex_array::<32>(&case.stretched_hex);
        let wire = b64url_decode_canonical(&case.auth_hash, 32).expect("fixture authHash");
        assert_eq!(
            kdf_subkey(&stretched, 1, b"mmauth01")[..],
            wire[..],
            "{}",
            case.name
        );
    }
}

#[test]
fn nfkc_equivalent_passwords_give_the_same_auth_hash() {
    let vectors = auth_vectors();
    let prelogin = vector_prelogin(&vectors);
    let password = |name: &str| {
        vectors
            .cases
            .iter()
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("case {name}"))
            .password
            .as_str()
    };
    let decomposed = password("nfkc-pair-decomposed");
    let plain = password("nfkc-pair-plain");
    // Not vacuous: the two inputs differ before normalisation.
    assert_ne!(decomposed, plain);
    let a = derive_auth_hash(decomposed, &prelogin).expect("decomposed");
    let b = derive_auth_hash(plain, &prelogin).expect("plain");
    assert_eq!(a.as_wire(), b.as_wire());
}

#[test]
fn prelogin_parses_the_server_response() {
    // formats §1.1, including the `v` field both clients ignore.
    let json = r#"{ "kdf": { "alg": "argon2id13", "mKiB": 65536, "t": 3, "p": 1 },
                    "salt": "o/HAfludLkhh8MO32V4qFA==", "v": 1 }"#;
    let parsed: Prelogin = serde_json::from_str(json).expect("prelogin JSON");
    assert_eq!(parsed, default_prelogin());
    check_params(&parsed.kdf).expect("default parameters are accepted");
}

#[test]
fn t_4_is_accepted_and_changes_the_hash() {
    let t3 = derive_auth_hash("correct horse battery staple", &default_prelogin()).expect("t=3");
    let t4 = derive_auth_hash(
        "correct horse battery staple",
        &prelogin("argon2id13", 65536, 4, 1, SALT_B64),
    )
    .expect("t=4");
    assert_ne!(t3.as_wire(), t4.as_wire());
}

#[test]
fn kdf_params_outside_the_client_range_are_rejected() {
    let bad = [
        ("argon2id13", 65535, 3, 1),
        ("argon2id13", 65537, 3, 1),
        ("argon2id13", 262144, 3, 1),
        ("argon2id13", 0, 3, 1),
        ("argon2id13", 65536, 2, 1),
        ("argon2id13", 65536, 5, 1),
        ("argon2id13", 65536, 0, 1),
        ("argon2id13", 65536, 10, 1),
        ("argon2id13", 65536, 3, 0),
        ("argon2id13", 65536, 3, 2),
        ("argon2id", 65536, 3, 1),
        ("argon2i13", 65536, 3, 1),
        ("ARGON2ID13", 65536, 3, 1),
        ("argon2id13 ", 65536, 3, 1),
        ("", 65536, 3, 1),
    ];
    for (alg, m, t, p) in bad {
        let pre = prelogin(alg, m, t, p, SALT_B64);
        let label = format!("alg={alg:?} mKiB={m} t={t} p={p}");
        assert_eq!(
            check_params(&pre.kdf),
            Err(CryptoError::ParamsOutOfRange),
            "{label}"
        );
        // Rejected before any hashing (otherwise m=262144 would allocate 256 MiB).
        assert!(
            matches!(
                derive_auth_hash("pw", &pre),
                Err(CryptoError::ParamsOutOfRange)
            ),
            "{label}"
        );
    }
    for t in [3, 4] {
        assert_eq!(
            check_params(&prelogin("argon2id13", 65536, t, 1, SALT_B64).kdf),
            Ok(())
        );
    }
}

#[test]
fn prelogin_salt_must_be_padded_standard_base64_of_16_bytes() {
    let encoding = [
        "o/HAfludLkhh8MO32V4qFA",     // no padding
        "o/HAfludLkhh8MO32V4qFA=",    // short padding
        "o/HAfludLkhh8MO32V4qFA===",  // extra padding
        "o_HAfludLkhh8MO32V4qFA==",   // URL-safe alphabet
        " o/HAfludLkhh8MO32V4qFA==",  // whitespace
        "o/HAfludLkhh8MO32V4qFA==\n", // trailing newline
        "o/HAfludLkhh8MO32V4qFB==",   // non-zero trailing bits
        "not base64!",
    ];
    for salt in encoding {
        assert!(
            matches!(
                derive_auth_hash("pw", &prelogin("argon2id13", 65536, 3, 1, salt)),
                Err(CryptoError::BadEncoding)
            ),
            "{salt:?}"
        );
    }
    let length = [
        "",                             // 0 bytes
        "AAAAAAAAAAAAAAAAAAAA",         // 15 bytes
        "AAAAAAAAAAAAAAAAAAAAAAA=",     // 17 bytes
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAA", // 21 bytes
    ];
    for salt in length {
        assert!(
            matches!(
                derive_auth_hash("pw", &prelogin("argon2id13", 65536, 3, 1, salt)),
                Err(CryptoError::BadLength)
            ),
            "{salt:?}"
        );
    }
    // Control: the same shape at 16 bytes is accepted.
    assert!(
        derive_auth_hash(
            "pw",
            &prelogin("argon2id13", 65536, 3, 1, "AAAAAAAAAAAAAAAAAAAAAA==")
        )
        .is_ok()
    );
}

#[test]
fn bad_params_are_reported_before_a_bad_salt() {
    assert!(matches!(
        derive_auth_hash("pw", &prelogin("argon2id13", 65536, 2, 1, "bad")),
        Err(CryptoError::ParamsOutOfRange)
    ));
}

#[test]
fn auth_hash_moves_as_a_pointer() {
    assert_eq!(size_of::<AuthHash>(), size_of::<usize>());
}

// ---------------------------------------------------------------------------------------------
// kdf_subkey.json (crypto_kdf_derive_from_key)

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KdfCase {
    key_hex: String,
    subkey_id: u64,
    context: String,
    out_len: usize,
    salt_hex: String,
    personal_hex: String,
    output_hex: String,
}

#[test]
fn kdf_subkey_vectors_match_libsodium() {
    let cases: Vec<KdfCase> = load_cases("kdf_subkey.json");
    assert_eq!(cases.len(), 9);
    for case in &cases {
        let label = format!("{}/{}", case.context, case.subkey_id);
        assert_eq!(case.out_len, 32, "{label}");
        // The fixture's parameter block is the documented construction.
        let mut salt = [0u8; 16];
        salt[..8].copy_from_slice(&case.subkey_id.to_le_bytes());
        assert_eq!(salt[..], hex(&case.salt_hex)[..], "{label}: salt");
        let context: [u8; 8] = case.context.as_bytes().try_into().expect("8-byte context");
        let mut personal = [0u8; 16];
        personal[..8].copy_from_slice(&context);
        assert_eq!(
            personal[..],
            hex(&case.personal_hex)[..],
            "{label}: personal"
        );

        let out = kdf_subkey(&hex_array(&case.key_hex), case.subkey_id, &context);
        assert_eq!(out[..], hex(&case.output_hex)[..], "{label}");
    }
}

#[test]
fn kdf_subkey_depends_on_every_input() {
    let key = [7u8; 32];
    let base = kdf_subkey(&key, 1, b"mmauth01");
    let mut other_key = key;
    other_key[31] ^= 1;
    assert_ne!(base, kdf_subkey(&other_key, 1, b"mmauth01"));
    assert_ne!(base, kdf_subkey(&key, 1 << 63, b"mmauth01"));
    assert_ne!(base, kdf_subkey(&key, 1, b"mmauth02"));
    assert_eq!(base, kdf_subkey(&key, 1, b"mmauth01"));
}
