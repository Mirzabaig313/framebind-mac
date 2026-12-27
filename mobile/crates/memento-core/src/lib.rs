//! Memento's client core: the encrypted formats every Memento client shares, byte-identical to
//! the website's libsodium code (`mobile/docs/specs/2026-11-09-rust-core-crypto-formats.md`),
//! and the HTTP layer to the backend ([`api`]).
//!
//! # Known residue
//!
//! Keys, the login credential and plaintext this crate owns are wiped on drop. Some copies sit
//! inside dependencies or the compiler's stack frames, where safe Rust cannot reach them; they
//! are freed or overwritten later, but not wiped:
//!
//! - **blake2** (0.10, no zeroize support): the 128-byte zero-padded key block and the MAC
//!   state in the `crypto_kdf` subkey (`mmauth01`) and the account signing seed, and argon2's
//!   internal BLAKE2b states.
//! - **argon2** (0.5.3): the temporary blocks on the stack inside `Block::compress`. The 64 MiB
//!   working memory itself is owned and wiped by this crate.
//! - **crypto_box** (0.9.1): `SecretKey` wipes its clamped scalar but not its copy of the raw
//!   device secret key; one is built per grant opening and dropped straight away.
//! - **ed25519-dalek** (2.2): the SHA-512 state over the signing seed while it expands the key
//!   (the `SigningKey` and the seed are wiped).
//! - **unicode-normalization**: NFKC buffers combining characters in a `TinyVec`, which spills
//!   to an unwiped heap allocation for a long run of them in a password.
//! - **serde_json**: a JSON object key with escapes is unescaped into a reused scratch buffer,
//!   freed unwiped (the legacy-plaintext probe of prompts and vault values).
//! - **ureq, rustls and http** (`api`, feature `http-ureq`): request and response bytes, tokens included, pass
//!   through ureq's and rustls's I/O buffers and the `http` crate's header values (marked
//!   sensitive, which only hides them from its `Debug`), which are freed unwiped. The URL and
//!   path are not secret.
//! - **Moved stack copies**: a key or secret passed or returned by value (`AccountKey::from_bytes`,
//!   `DeviceIdentity::from_secret_bytes`, intermediate arrays inside the primitives) can leave a
//!   copy in the stack slot it moved out of. Key types hold their bytes on the heap so moving
//!   them copies only a pointer.
//!
//! The website has the same class of residue (`@noble/hashes` padded keys and JavaScript
//! strings left to the garbage collector).
//!
//! # Accepted compatibility edges
//!
//! Item JSON is read with `serde_json`, which is stricter than the website's `JSON.parse` in
//! ways no client writes:
//!
//! - nesting deeper than 128 levels is rejected;
//! - lone-surrogate escapes (`"\ud800"`) are rejected;
//! - numbers beyond the `f64` range are rejected;
//! - a key repeated inside an `EncryptedField` object (`version`, `ciphertext`, `nonce`) is
//!   rejected, where `JSON.parse` takes the last value. (Repeated top-level note envelope keys
//!   do follow `JSON.parse`.)
//!
//! A note envelope like that reads as undecryptable. A prompt or vault value like that fails
//! the "looks encrypted" JSON check and reads as legacy plaintext (its stored text); a vault
//! save then encrypts it again, so the data is kept, wrapped twice, not lost.

#![forbid(unsafe_code)]

// Test-only features must never reach the Android app: `loopback-http` lets the client talk
// plain HTTP, `test-vectors` exposes fixed-nonce sealing and raw key bytes.
#[cfg(all(feature = "loopback-http", target_os = "android"))]
compile_error!("the `loopback-http` feature is for tests only and must not be built for Android");
#[cfg(all(feature = "test-vectors", target_os = "android"))]
compile_error!("the `test-vectors` feature is for tests only and must not be built for Android");

pub mod api;
pub mod crypto;
pub mod items;
