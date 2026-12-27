//! Fixture loading for the frozen libsodium vectors in `tests/vectors/`.

// Each integration test binary compiles this module on its own and uses a different subset.
#![allow(dead_code)]

use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;

/// The shape every vector file shares: `{ "description", "generator", "cases": [...] }`.
#[derive(Deserialize)]
pub struct Fixture<T> {
    pub cases: Vec<T>,
}

/// Reads `tests/vectors/<name>` and returns its cases.
pub fn load_cases<T: DeserializeOwned>(name: &str) -> Vec<T> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "vectors", name]
        .iter()
        .collect();
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read fixture {}: {e}", path.display()));
    let fixture: Fixture<T> =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("parse fixture {name}: {e}"));
    assert!(!fixture.cases.is_empty(), "fixture {name} has no cases");
    fixture.cases
}

/// Decodes lowercase or uppercase hex; panics on anything else (fixtures are trusted input).
pub fn hex(s: &str) -> Vec<u8> {
    let (pairs, rest) = s.as_bytes().as_chunks::<2>();
    assert!(rest.is_empty(), "odd-length hex: {s:?}");
    pairs
        .iter()
        .map(|&[hi, lo]| (nibble(hi) << 4) | nibble(lo))
        .collect()
}

/// Decodes hex that must be exactly `N` bytes.
pub fn hex_array<const N: usize>(s: &str) -> [u8; N] {
    let bytes = hex(s);
    bytes
        .try_into()
        .unwrap_or_else(|b: Vec<u8>| panic!("expected {N} bytes of hex, got {}", b.len()))
}

fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => panic!("not a hex digit: {:?}", c as char),
    }
}
