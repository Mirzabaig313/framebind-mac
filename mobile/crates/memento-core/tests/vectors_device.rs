//! Device identity, verification code, account signing key and the sealed account-key grant
//! against the frozen libsodium vectors (formats §3, §4).

mod common;

use blake2::Blake2b;
use blake2::digest::Digest;
use blake2::digest::consts::{U16, U24};
use common::{hex, hex_array, load_cases};
use crypto_box::aead::Aead;
use curve25519_dalek::montgomery::MontgomeryPoint;
use memento_core::crypto::device::{
    DeviceIdentity, SEALED_ACCOUNT_KEY_BYTES, account_signing_public_key, account_signing_seed,
    fingerprint, open_sealed_account_key, sealed_hash,
};
use memento_core::crypto::encoding::{b64url_decode, b64url_decode_canonical, b64url_encode};
use memento_core::crypto::{AccountKey, CryptoError};
use serde::Deserialize;

const MISMATCH: CryptoError = CryptoError::SigningKeyMismatch;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SigningCase {
    name: String,
    account_key_hex: String,
    seed_hex: String,
    public_key_hex: String,
    signing_public_key: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FingerprintCase {
    name: String,
    public_key_hex: String,
    digest16_hex: String,
    code: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SealedCase {
    name: String,
    pk_hex: String,
    sk_hex: String,
    account_key_hex: String,
    sealed: String,
    canonical: bool,
    #[serde(default)]
    open_path_only: bool,
    sealed_hash_b64: Option<String>,
    signing_public_key: String,
}

#[derive(Deserialize)]
struct Base64Case {
    name: String,
    decoder: String,
    input: String,
    valid: bool,
    #[serde(rename = "expectedBytes")]
    expected_bytes: Option<usize>,
}

fn sealed_cases() -> Vec<SealedCase> {
    load_cases("sealed_account_key.json")
}

fn identity(case: &SealedCase) -> DeviceIdentity {
    DeviceIdentity::from_secret_bytes(hex_array(&case.sk_hex))
}

/// The first canonical grant, with its recipient.
fn canonical_grant() -> (SealedCase, DeviceIdentity) {
    let case = sealed_cases()
        .into_iter()
        .find(|c| c.canonical)
        .expect("a canonical case");
    let me = identity(&case);
    (case, me)
}

fn open(case_sealed: &str, me: &DeviceIdentity, pk: &str) -> Result<AccountKey, CryptoError> {
    open_sealed_account_key(case_sealed, me, pk, pk)
}

/// A grant sealed with crypto_box's own `crypto_box_seal` (random ephemeral key).
fn rust_seal(payload: &[u8], recipient: &DeviceIdentity) -> String {
    let pk = crypto_box::PublicKey::from_bytes(*recipient.public_key());
    b64url_encode(
        &pk.seal(&mut crypto_box::aead::OsRng, payload)
            .expect("seal"),
    )
}

/// `epk ‖ crypto_box(payload, nonce = BLAKE2b-24(epk ‖ pk))` with the box key crypto_box
/// itself derives from `epk` and the recipient's secret, so without the ephemeral-key check
/// `unseal` would open it. For `epk = 0` that key is the all-zero shared secret, which anyone
/// can compute without the recipient's secret.
fn seal_with_epk(epk: [u8; 32], payload: &[u8], recipient: &DeviceIdentity) -> String {
    let epk_pub = crypto_box::PublicKey::from_bytes(epk);
    let sk = crypto_box::SecretKey::from_bytes(*recipient.secret_bytes());
    let mut nonce_input = epk.to_vec();
    nonce_input.extend_from_slice(recipient.public_key());
    let nonce = Blake2b::<U24>::digest(&nonce_input);
    let boxed = crypto_box::SalsaBox::new(&epk_pub, &sk)
        .encrypt(&nonce, payload)
        .expect("box");
    let mut blob = epk.to_vec();
    blob.extend_from_slice(&boxed);
    assert_eq!(blob.len(), SEALED_ACCOUNT_KEY_BYTES);
    b64url_encode(&blob)
}

/// An order-8 point from libsodium's X25519 small-order blocklist
/// (`crypto_scalarmult/curve25519/ref10/x25519_ref10.c`).
const ORDER_8_U: &str = "e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800";

// ---- Account signing key (formats §3) ----

#[test]
fn signing_key_vectors_derive_the_exact_public_key() {
    let cases: Vec<SigningCase> = load_cases("signing_key.json");
    assert!(
        cases.iter().any(
            |c| c.signing_public_key == "ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8"
                && c.account_key_hex
                    == "0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20"
        ),
        "the bytes 1..32 known answer is in the fixture"
    );
    for case in &cases {
        let key = AccountKey::from_bytes(hex_array(&case.account_key_hex));
        assert_eq!(
            account_signing_seed(&key).to_vec(),
            hex(&case.seed_hex),
            "{}: seed",
            case.name
        );
        let wire = account_signing_public_key(&key);
        assert_eq!(wire, case.signing_public_key, "{}: wire", case.name);
        assert_eq!(
            b64url_decode_canonical(&wire, 32).unwrap(),
            hex(&case.public_key_hex),
            "{}: public key bytes",
            case.name
        );
    }
}

#[test]
fn signing_key_depends_on_every_key_bit() {
    let base = account_signing_public_key(&AccountKey::from_bytes([7; 32]));
    for byte in [0, 31] {
        let mut bytes = [7; 32];
        bytes[byte] ^= 1;
        assert_ne!(
            account_signing_public_key(&AccountKey::from_bytes(bytes)),
            base,
            "byte {byte}"
        );
    }
}

// ---- Verification code (formats §4.3) ----

#[test]
fn fingerprint_vectors_give_the_exact_code() {
    let cases: Vec<FingerprintCase> = load_cases("fingerprint.json");
    for case in &cases {
        let pk: [u8; 32] = hex_array(&case.public_key_hex);
        // The fixture's digest is BLAKE2b with outlen 16 in the parameter block.
        assert_eq!(
            Blake2b::<U16>::digest(pk).to_vec(),
            hex(&case.digest16_hex),
            "{}: digest",
            case.name
        );
        assert_eq!(fingerprint(&pk), case.code, "{}", case.name);
    }
}

#[test]
fn fingerprint_shape_is_four_uppercase_groups() {
    let me = DeviceIdentity::generate();
    let code = fingerprint(me.public_key());
    assert_eq!(code.len(), 19, "{code}");
    let groups: Vec<&str> = code.split(' ').collect();
    assert_eq!(groups.len(), 4, "{code}");
    for g in groups {
        assert_eq!(g.len(), 4, "{code}");
        assert!(
            g.bytes()
                .all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)),
            "{code}"
        );
    }
}

// ---- Device identity (formats §4.1) ----

#[test]
fn fixture_secret_keys_restore_the_fixture_public_keys() {
    for case in &sealed_cases() {
        let me = identity(case);
        assert_eq!(me.public_key().to_vec(), hex(&case.pk_hex), "{}", case.name);
        assert_eq!(
            me.secret_bytes().to_vec(),
            hex(&case.sk_hex),
            "{}",
            case.name
        );
        assert_eq!(
            me.public_key_wire(),
            b64url_encode(&hex(&case.pk_hex)),
            "{}",
            case.name
        );
    }
}

#[test]
fn generated_identities_are_fresh_and_restorable() {
    let a = DeviceIdentity::generate();
    let b = DeviceIdentity::generate();
    assert_ne!(a.secret_bytes(), b.secret_bytes());
    assert_ne!(a.public_key(), b.public_key());

    let wire = a.public_key_wire();
    assert_eq!(wire.len(), 43);
    assert_eq!(
        b64url_decode_canonical(&wire, 32).unwrap(),
        a.public_key().to_vec()
    );

    let restored = DeviceIdentity::from_secret_bytes(*a.secret_bytes());
    assert_eq!(restored.public_key(), a.public_key());
}

#[test]
fn a_generated_identity_opens_a_grant_sealed_to_it() {
    let me = DeviceIdentity::generate();
    let key_bytes = [0x42; 32];
    let pk = account_signing_public_key(&AccountKey::from_bytes(key_bytes));
    let sealed = rust_seal(&key_bytes, &me);
    assert_eq!(sealed.len(), 107);
    let opened = open(&sealed, &me, &pk).expect("opens");
    assert_eq!(opened.expose_bytes(), &key_bytes);
}

// ---- Sealed grant (formats §4.4–4.5) ----

#[test]
fn sealed_vectors_open_to_the_account_key() {
    let cases = sealed_cases();
    assert!(
        cases.iter().any(|c| c.open_path_only),
        "whitespace case present"
    );
    for case in &cases {
        let me = identity(case);
        let key = open_sealed_account_key(
            &case.sealed,
            &me,
            &case.signing_public_key,
            &case.signing_public_key,
        )
        .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        assert_eq!(
            key.expose_bytes().to_vec(),
            hex(&case.account_key_hex),
            "{}",
            case.name
        );
    }
}

#[test]
fn sealed_hash_matches_the_canonical_vectors() {
    let mut checked = 0;
    for case in &sealed_cases() {
        match (&case.sealed_hash_b64, case.canonical) {
            (Some(expected), true) => {
                // The approval path decodes strictly: canonical, exactly 80 bytes.
                let blob = b64url_decode_canonical(&case.sealed, SEALED_ACCOUNT_KEY_BYTES)
                    .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
                assert_eq!(&sealed_hash(&blob), expected, "{}", case.name);
                checked += 1;
            }
            (None, false) => {
                assert!(case.open_path_only, "{}", case.name);
                // The approval path refuses what the open path trims.
                assert_eq!(
                    b64url_decode_canonical(&case.sealed, SEALED_ACCOUNT_KEY_BYTES),
                    Err(CryptoError::BadEncoding),
                    "{}",
                    case.name
                );
            }
            _ => panic!("{}: sealedHashB64 iff canonical", case.name),
        }
    }
    assert_eq!(checked, 2);
}

#[test]
fn a_grant_for_another_device_does_not_open() {
    let (case, _) = canonical_grant();
    let other_case = sealed_cases()
        .into_iter()
        .find(|c| c.sk_hex != case.sk_hex)
        .expect("a second recipient");
    for wrong in [identity(&other_case), DeviceIdentity::generate()] {
        assert_eq!(
            open(&case.sealed, &wrong, &case.signing_public_key).err(),
            Some(CryptoError::Decrypt)
        );
    }
}

#[test]
fn a_tampered_grant_does_not_open() {
    let (case, me) = canonical_grant();
    let blob = b64url_decode(&case.sealed).unwrap();
    // Ephemeral key, tag and ciphertext.
    for i in [0, 31, 32, 47, 48, 79] {
        let mut bad = blob.clone();
        bad[i] ^= 0x01;
        assert_eq!(
            open(&b64url_encode(&bad), &me, &case.signing_public_key).err(),
            Some(CryptoError::Decrypt),
            "byte {i}"
        );
    }
}

#[test]
fn a_grant_must_be_exactly_80_bytes() {
    let (case, me) = canonical_grant();
    let blob = b64url_decode(&case.sealed).unwrap();
    let mut long = blob.clone();
    long.push(0);
    for bad in [&blob[..79], &long[..], &blob[..48], &[][..]] {
        assert_eq!(
            open(&b64url_encode(bad), &me, &case.signing_public_key).err(),
            Some(CryptoError::BadLength),
            "{} bytes",
            bad.len()
        );
    }
}

#[test]
fn a_sealed_payload_that_is_not_32_bytes_is_refused() {
    let me = DeviceIdentity::generate();
    let pk = account_signing_public_key(&AccountKey::from_bytes([1; 32]));
    for len in [31, 33, 0, 64] {
        let sealed = rust_seal(&vec![1; len], &me);
        assert_eq!(
            open(&sealed, &me, &pk).err(),
            Some(CryptoError::BadLength),
            "{len}-byte payload"
        );
    }
}

#[test]
fn the_signing_key_must_match_both_server_answers() {
    let (case, me) = canonical_grant();
    let right = case.signing_public_key.as_str();
    let other = account_signing_public_key(&AccountKey::from_bytes([9; 32]));
    for (status, account) in [
        (other.as_str(), right),
        (right, other.as_str()),
        (other.as_str(), other.as_str()),
        ("", right),
        (right, ""),
        ("", ""),
        // Same key, not the same string: no normalisation.
        (format!("{right}=").as_str(), right),
        (right, format!(" {right}").as_str()),
    ] {
        assert_eq!(
            open_sealed_account_key(&case.sealed, &me, status, account).err(),
            Some(MISMATCH),
            "status {status:?}, account {account:?}"
        );
    }
}

#[test]
fn a_non_canonical_grant_encoding_is_refused() {
    let (case, me) = canonical_grant();
    let s = &case.sealed;
    let std_alphabet: String = s
        .chars()
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            c => c,
        })
        .collect();
    assert_ne!(&std_alphabet, s, "the fixture uses '-' or '_'");
    for bad in [
        format!("{s}="),
        format!("{s}=="),
        format!("{}={}", &s[..50], &s[50..]),
        format!("{} {}", &s[..50], &s[50..]),
        format!("{}\n{}", &s[..50], &s[50..]),
        std_alphabet,
        format!("{s}\u{85}"), // NEL: JavaScript's trim keeps it
        format!("\u{200b}{s}"),
    ] {
        assert_eq!(
            open(&bad, &me, &case.signing_public_key).err(),
            Some(CryptoError::BadEncoding),
            "{bad:?}"
        );
    }
}

#[test]
fn the_open_path_trims_like_javascript() {
    let (case, me) = canonical_grant();
    let s = &case.sealed;
    for padded in [
        format!(" {s} "),
        format!("\t\n{s}\r\n"),
        format!("\u{feff}{s}"),
        format!("{s}\u{feff}"),
        format!("\u{a0}{s}\u{a0}"),
        format!("\u{3000}\u{2028}{s}\u{2029}\u{b}\u{c}"),
    ] {
        let key = open(&padded, &me, &case.signing_public_key)
            .unwrap_or_else(|e| panic!("{padded:?}: {e:?}"));
        assert_eq!(key.expose_bytes().to_vec(), hex(&case.account_key_hex));
    }
}

/// The `canonical` base64 cases are 80-byte blobs. The open path trims and then decodes like
/// libsodium, so whitespace-only differences pass decoding (and then fail to open: the blob
/// was not sealed to anyone), while the other rejections stay rejections.
#[test]
fn canonical_base64_cases_on_the_open_path() {
    let (case, me) = canonical_grant();
    let cases: Vec<Base64Case> = load_cases("base64_negative.json");
    let mut checked = 0;
    for b in cases.iter().filter(|b| b.decoder == "canonical") {
        assert_eq!(
            b.expected_bytes,
            Some(SEALED_ACCOUNT_KEY_BYTES),
            "{}",
            b.name
        );
        let expected = match b.name.as_str() {
            "80 bytes" | "80 bytes, leading space" | "80 bytes, trailing newline" => {
                CryptoError::Decrypt
            }
            "empty" | "79 bytes" | "81 bytes" => CryptoError::BadLength,
            "80 bytes, padded"
            | "80 bytes, standard alphabet"
            | "80 bytes, non-canonical trailing bits" => CryptoError::BadEncoding,
            other => panic!("unmapped canonical case {other:?}"),
        };
        assert_eq!(b.valid, b.name == "80 bytes", "{}", b.name);
        assert_eq!(
            open(&b.input, &me, &case.signing_public_key).err(),
            Some(expected),
            "{}",
            b.name
        );
        checked += 1;
    }
    assert_eq!(checked, 9);
}

#[test]
fn sealed_hash_is_unkeyed_blake2b_256() {
    // libsodium crypto_generichash(32, "", null), the BLAKE2b-256 of the empty string.
    assert_eq!(
        b64url_decode(&sealed_hash(b"")).unwrap(),
        hex("0e5751c026e543b2e8ab2eb06099daa1d1e5df47778f7787faab45cdf12fe3a8")
    );
}

// ---- Ephemeral-key check (libsodium refuses small-order keys; crypto_box 0.9.1 does not) ----

/// Each blob is a well-formed box that crypto_box's `unseal` alone would open to the fixture
/// account key (with the right signing key), but libsodium's `crypto_box_seal_open` refuses or
/// computes a different shared secret for.
#[test]
fn a_grant_with_a_non_prime_order_ephemeral_key_is_refused() {
    let (case, me) = canonical_grant();
    let account_key = hex(&case.account_key_hex);

    let order_8 = MontgomeryPoint(hex_array(ORDER_8_U))
        .to_edwards(0)
        .expect("order-8 point is on the curve");
    assert!(order_8.is_small_order());

    // An honest ephemeral key (as `crypto_box_keypair` makes) plus the order-8 point.
    let honest = crypto_box::SecretKey::from_bytes([0x5a; 32]).public_key();
    let honest_edwards = MontgomeryPoint(*honest.as_bytes())
        .to_edwards(0)
        .expect("honest key is on the curve");
    assert!(honest_edwards.is_torsion_free());
    let mixed = (honest_edwards + order_8).to_montgomery().0;
    // The control: the honest key itself still opens.
    let control = seal_with_epk(*honest.as_bytes(), &account_key, &me);
    let opened = open(&control, &me, &case.signing_public_key).expect("honest epk opens");
    assert_eq!(opened.expose_bytes().to_vec(), account_key);

    let wrong: Vec<String> = [
        ("epk = 0 (all-zero shared secret)", [0; 32]),
        ("order-8 point", hex_array(ORDER_8_U)),
        ("honest key + order-8 point", mixed),
    ]
    .into_iter()
    .filter_map(|(what, epk)| {
        let sealed = seal_with_epk(epk, &account_key, &me);
        match open(&sealed, &me, &case.signing_public_key) {
            Err(CryptoError::Decrypt) => None,
            Err(e) => Some(format!("{what}: {e:?}")),
            Ok(_) => Some(format!("{what}: opened")),
        }
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
