# Milestone 1b: `memento-core` crypto and item formats (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `framebind/docs/decisions.md` ([D-OSS-14](../../../framebind/docs/decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

> **Updated after execution (2026-11-10):** the interfaces below describe the shipped API (sealed `SymmetricKey`, typed `CryptoError` variants, `NoteEnvelope` as ordered raw fields, `VaultValue::Empty`/`Whitespace`, the `test-vectors` feature).

**Goal:** A pure-Rust crypto layer in a new `memento-core` crate that is byte-identical to the website and extension: login hash, field encryption, DEK wrap, device identity and the sealed account key, and the note, prompt and vault formats, proven by libsodium-generated vectors that both Rust and the website check.

**Architecture:** A Node script in `website/` uses the repo's own `libsodium-wrappers` 0.8.4 with fixed keys and nonces to write JSON fixtures into `mobile/crates/memento-core/tests/vectors/`. Rust tests check every fixture; a website Vitest test runs the website's real decrypt code on the same files. The crate exposes small typed functions; key material sits in zeroizing types without `Debug`.

**Tech Stack:** Rust 1.99 (workspace in `mobile/`), RustCrypto stable line (`chacha20poly1305` 0.10.x, `crypto_secretbox` 0.1.x, `crypto_box` 0.9.x with `seal` + `salsa20`, `argon2` 0.5.x, `blake2` 0.10.x), `ed25519-dalek` 2.x, `base64` 0.22.x, `unicode-normalization` 0.1.x, `zeroize` 1.x, `getrandom` 0.2 or 0.3 (whichever the RustCrypto line uses, to avoid duplicates), `serde` + `serde_json` 1.x. Website: Vitest via `vp`, `libsodium-wrappers` 0.8.4.

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §6.1. Byte layouts and call sites: `mobile/docs/specs/2026-11-09-rust-core-crypto-formats.md` (the implementer reads the section named in each task).

## Global Constraints

- Byte-identical to the TypeScript clients. No new algorithms, no parameter changes. Source of truth is the TS code cited in the formats doc, not `docs/SECURITY.md`.
- Use one RustCrypto generation (stable, non-pre-release) so `aead`/`cipher`/`getrandom` are not duplicated; check with `cargo tree -d` and measure the size cost (spec §4.3: flag growth > 1 MB). `memento-core` is not linked into the Android app yet, so build a tiny temporary `cdylib` wrapper that calls every public function, outside the repo (scratch directory), for `aarch64-linux-android` in release with the workspace profile, and report its stripped `.so` size. Do not commit the wrapper.
- Exact version pins (`=x.y.z`) in `mobile/Cargo.toml` `[workspace.dependencies]`, referenced with `.workspace = true`. Licences permissive (MIT/Apache/BSD/ISC/Unicode).
- Base64: libsodium default `URLSAFE_NO_PADDING`, strict (no padding, no whitespace, canonical: decode→encode must round-trip) unless the formats doc says standard base64 (prelogin salt, `newAuthSalt`).
- Key types: `AccountKey`, `Dek`, `DeviceSecretKey`, `Stretched` wrap `[u8; 32]` in `zeroize::Zeroizing` (or `secrecy`), implement neither `Debug` nor `Display` nor `Clone` unless a test needs it (then `Clone` only), and expose bytes only through explicitly named functions.
- No logging. Errors are a typed `CryptoError` enum with no secret data in any variant.
- Randomness only from the OS (`getrandom`); every function that needs a nonce has a `*_with_nonce` variant (crate-private or `#[doc(hidden)]` + `#[cfg(any(test, feature = "test-vectors"))]`) used by the vector tests.
- Decrypted text: `String::from_utf8` (fatal on invalid UTF-8, like `TextDecoder({fatal:true})`), then drop one leading U+FEFF.
- `mobile/` checks: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Website checks for the touched files: `bun x vp test run <files>` and `bun x vp check` from `website/`.
- No commits; each task ends by listing changed files.

## Review Focus

1. **secretbox layout:** libsodium `crypto_secretbox_easy` output is `tag16 ‖ ct`. The Rust wrap must produce exactly the fixture string for a fixed key and nonce, and open a website-made wrap. Task 2 fixture `dek_wrap.json`.
2. **BLAKE2b parameter-block variants:** `crypto_kdf` (salt = LE64(id)‖0^8, personal = ctx‖0^8, keyed, outlen 32), keyed BLAKE2b-256 for the signing seed (message = domain string, key = account key), unkeyed outlen-16 fingerprint (not truncated BLAKE2b-512), and the sealed-box nonce (outlen 24 over epk‖pk). Each has its own fixture (Tasks 3, 4).
3. **Strict decoding:** padded, whitespace-containing, non-canonical (trailing bits) or wrong-length base64 must be rejected exactly where libsodium rejects it. Negative fixtures in Task 2.
4. **Legacy data:** plaintext prompt text, plaintext vault values, a vault value that looks encrypted but fails (kept verbatim and written back), a note without `encryptedContent`. Task 5 tests.
5. **Unknown envelope fields:** a note envelope with fields Rust does not know must re-serialise with them intact after an edit. Task 5 test `edit_keeps_unknown_envelope_fields`.

---

### Task 1: Vector generator and the website-side check

**Files:**
- Create: `website/scripts/gen-rust-core-vectors.ts`, `website/src/shared/lib/crypto/__tests__/rust-core.vectors.test.ts`, `mobile/crates/memento-core/tests/vectors/README.md` (how to regenerate; "do not regenerate unless a format changes"), and the fixtures: `xchacha_field.json`, `dek_wrap.json`, `base64_negative.json`, `kdf_subkey.json`, `signing_key.json`, `fingerprint.json`, `sealed_account_key.json`, `note_envelope.json`, `prompt_envelope.json`, `vault_fields.json`
- Modify: `website/package.json` only if a script entry is useful (`"gen:rust-vectors": "bun scripts/gen-rust-core-vectors.ts"`); no other website code changes

**Interfaces:**
- Produces fixture files, each `{ "description": "...", "generator": "libsodium-wrappers 0.8.4", "cases": [ ... ] }` with hex for raw bytes and the exact wire strings. Required cases (formats doc sections in brackets):
  - `xchacha_field` [§5.1]: ≥ 4 cases (empty string, ASCII, multi-byte UTF-8 incl. emoji, a string starting with U+FEFF) → `{keyHex, nonceHex, plaintext, wire: {version:"v2", ciphertext, nonce}}`.
  - `dek_wrap` [§5.2]: `{accountKeyHex, dekHex, nonceHex, wrapped}` ≥ 2 cases.
  - `base64_negative`: strings libsodium's default variant rejects (padding, `+`/`/`, whitespace, non-canonical trailing bits) and accepts — `{input, valid}`; generated by calling `sodium.from_base64` and recording whether it throws.
  - `kdf_subkey` [§1.3 step 4]: `{keyHex, subkeyId, context, outLen: 32, outputHex}` for ids 0, 1, 2, 255, 256, 2^32+5 with context `mmauth01`.
  - `signing_key` [§3]: account key bytes 1..32 → `ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8`, plus one random-but-fixed key.
  - `fingerprint` [§4.3]: `{publicKeyHex, code}` ≥ 3 cases.
  - `sealed_account_key` [§4.4–4.5]: fixed recipient key pair (`crypto_box_seed_keypair` from a fixed seed, recording both `pkHex` and `skHex`), the account key, and a `sealed` blob produced by `crypto_box_seal` (random ephemeral key is fine: the case records the blob, Rust only opens it) and its `sealedHashB64` (unkeyed BLAKE2b-256).
  - `note_envelope` [§6.1]: account key, DEK, nonces; the full `encryptedContent` JSON string built exactly like the website (`version: 2`, `wrappedDek`, `title`, `content`, optional `ocrText`, `tags`, `createdAt`, `updatedAt`, plus one case with an extra unknown field), and the expected decrypted title/content.
  - `prompt_envelope` [§6.2]: `{"data": EncryptionResult, "wrappedDek"}` string and expected text; plus legacy cases (non-JSON string; JSON without `data`).
  - `vault_fields` [§6.3]: encrypted value strings with the account key; the `" "` placeholder; a plaintext legacy value; an "encrypted-looking but undecryptable" value.
- The website test loads each fixture from `../../../../../../mobile/crates/memento-core/tests/vectors/` (resolve with `new URL(..., import.meta.url)`; fail clearly if the file is missing) and runs the website's own code: `encryptionService.decryptData` / `unwrapDataEncryptionKey` (with the account key set), `openSealedAccountKey`, `publicKeyFingerprint`, `accountSigningPublicKey`, `openValue` (vault), `decryptPromptForDisplay` (prompts). For the note envelope, the website's `decryptServerNote` is private to `useNotes.ts`; reproduce its steps with the exported services in the test and say so in a comment (do not refactor website code).

- [ ] **Step 1: Write the website test first** against fixtures that do not exist yet. Run `bun x vp test run src/shared/lib/crypto/__tests__/rust-core.vectors.test.ts` from `website/`. Expected: FAIL (missing fixtures).
- [ ] **Step 2: Write the generator** and run it from `website/` (`bun scripts/gen-rust-core-vectors.ts`). Generators use only `libsodium-wrappers` (and `@noble/hashes` where the website itself uses it for `crypto_kdf`) with explicit nonces, never the website services, so the website test is an independent check.
- [ ] **Step 3: Run** the website test. Expected: PASS. Run `bun x vp check` (website) for the new files.
- [ ] **Step 4: List changed files.**

---

### Task 2: Crate skeleton, strict base64, key types, field encryption, DEK wrap

**Files:**
- Create: `mobile/crates/memento-core/Cargo.toml`, `src/lib.rs`, `src/crypto/mod.rs`, `src/crypto/encoding.rs`, `src/crypto/keys.rs`, `src/crypto/field.rs`, `src/crypto/dek.rs`, `src/crypto/error.rs`, `tests/vectors_field_dek.rs`, `tests/common/mod.rs` (fixture loading)
- Modify: `mobile/Cargo.toml` (member + pinned deps)

**Interfaces:**
- Produces:
  - `encoding`: `b64url_encode(&[u8]) -> String`, `b64url_decode(&str) -> Result<Vec<u8>, CryptoError>` (strict, canonical), `b64std_decode_exact::<N>(&str) -> Result<[u8; N], CryptoError>` (standard with padding, for the prelogin salt).
  - `keys`: `AccountKey`, `Dek` (32 bytes, zeroizing, no Debug); `AccountKey::from_bytes([u8; 32])`, `AccountKey::bytes_for_sealed_storage(&self) -> &[u8; 32]` (Keystore-sealed storage only), `Dek::generate()`.
  - `field`: `#[derive(Serialize, Deserialize, PartialEq, Debug)] pub struct EncryptedField { pub version: String /* "v2" */, pub ciphertext: String, pub nonce: String }`; `encrypt_field<K: SymmetricKey>(plaintext: &str, key: &K) -> EncryptedField`; `decrypt_field<K: SymmetricKey>(field: &EncryptedField, key: &K) -> Result<String, CryptoError>` (rejects `version != "v2"`, strips one leading U+FEFF). Key parameter takes `&AccountKey` or `&Dek` via a sealed `trait SymmetricKey` with no public bytes method: its supertrait's `key_bytes` needs a token only the crate can construct, so other crates cannot read a key through a generic bound.
  - `dek`: `wrap_dek(dek: &Dek, account_key: &AccountKey) -> String`; `unwrap_dek(wrapped: &str, account_key: &AccountKey) -> Result<Dek, CryptoError>` (split on the first `:`, ignore extra parts like the website, require 32-byte output).
  - `CryptoError` variants: `BadEncoding`, `BadLength`, `UnsupportedVersion`, `Decrypt` (MAC failure), `BadUtf8`, `ParamsOutOfRange`, `OutOfMemory` (Argon2id memory), `Unavailable` (primitive failed; retry), `PasswordTooLong`, `MissingSeparator` (wrapped DEK without `:`), `SigningKeyMismatch` (grant). No string-carrying `Format` variant.

- [ ] **Step 1: Write the failing tests:** every `xchacha_field` and `dek_wrap` case (encrypt with the fixture nonce → exact wire; decrypt the wire → plaintext); every `base64_negative` case; tamper (flip a ciphertext byte, a nonce byte, a wrap byte) → `Decrypt`; wrong key → `Decrypt`; `version: "v1"` → `UnsupportedVersion`; random-nonce round trip; a `Debug`-absence compile check (`static_assertions::assert_not_impl_any!` is a new crate — instead write a doc test with `compile_fail`).
- [ ] **Step 2: Run** `cargo test -p memento-core`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the tests, clippy, fmt, `cargo tree -d -p memento-core` (no duplicate crypto crates). Record the size measurement. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: Login hash

**Files:**
- Create: `mobile/crates/memento-core/src/crypto/login.rs`, `tests/vectors_login.rs`
- Test fixtures: reuse `website/src/shared/lib/crypto/__tests__/authHash.vectors.json` by path (do not copy) and `kdf_subkey.json`

**Interfaces:**
- Produces:
  - `#[derive(Deserialize)] pub struct Prelogin { pub kdf: KdfParams, pub salt: String }`, `pub struct KdfParams { pub alg: String, #[serde(rename = "mKiB")] pub m_kib: u32, pub t: u32, pub p: u32 }`.
  - `check_params(p: &KdfParams) -> Result<(), CryptoError>`: `alg == "argon2id13"`, `p == 1`, `m_kib == 65536`, `t ∈ {3, 4}` (the client range, [formats §1.2]).
  - `derive_auth_hash(password: &str, prelogin: &Prelogin) -> Result<AuthHash, CryptoError>`: NFKC → UTF-8 → Argon2id v1.3 (m KiB, t, p = 1, 32 bytes, no secret/AD) → `kdf_subkey(stretched, 1, b"mmauth01")` → `AuthHash` (zeroizing; `as_wire() -> String` base64url no padding, 43 chars, encoded in constant time with `base64ct`). Intermediate buffers zeroized.
  - `kdf_subkey(key: &[u8; 32], subkey_id: u64, context: &[u8; 8]) -> [u8; 32]`, test-only (`test-vectors`, `#[doc(hidden)]`; the crate uses a private in-place variant) (BLAKE2b, outlen 32 in the parameter block, keyed, salt `LE64(id) ‖ 0^8`, personal `ctx ‖ 0^8`, empty message).
  - Doc comment on `derive_auth_hash`: callers on Android must reject malformed UTF-16 before converting to `&str` (spec §6.1).

- [ ] **Step 1: Write the failing tests:** all 6 `authHash.vectors.json` cases (check `stretchedHex` via a test-only `derive_stretched` and the final `authHash`), all `kdf_subkey` cases, the NFKC pair gives the same hash, params out of range (m 65535/65537/262144, t 2/5, p 2, alg other) → `ParamsOutOfRange`, salt not 16 bytes or not standard-padded → `BadEncoding`/`BadLength`.
- [ ] **Step 2: Run.** Expected: FAIL. (Argon2id at 64 MiB in tests: run in `--release` if debug is too slow; add `[profile.test] opt-level = 3` for `argon2`/`blake2` via `[profile.dev.package.argon2]` overrides in the workspace instead of making tests slow.)
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** tests, clippy, fmt. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 4: Device identity and receiving the account key

**Files:**
- Create: `mobile/crates/memento-core/src/crypto/device.rs`, `tests/vectors_device.rs`

**Interfaces:**
- Produces:
  - `DeviceIdentity { secret: DeviceSecretKey, public: [u8; 32] }`; `DeviceIdentity::generate()`; `DeviceIdentity::from_secret_bytes([u8; 32]) -> DeviceIdentity` (recomputes the public key; for restoring from storage); `public_key_wire(&self) -> String` (b64url, 43 chars); `secret_bytes(&self) -> &[u8; 32]` (for sealed storage only, documented).
  - `fingerprint(public_key: &[u8; 32]) -> String` → `"ABCD EF01 2345 6789"` (unkeyed BLAKE2b outlen 16, first 8 bytes, uppercase hex, 4 groups).
  - `account_signing_public_key(account_key: &AccountKey) -> String` (seed = keyed BLAKE2b-256 with message `b"memento/account-signing/v1"` and key = account key; Ed25519 public key from the seed; b64url).
  - `open_sealed_account_key(sealed_wire: &str, me: &DeviceIdentity, status_signing_pk: &str, account_signing_pk: &str) -> Result<AccountKey, CryptoError>`: trim, strict decode, must be 80 bytes, `crypto_box` sealed-box open, result exactly 32 bytes, and its derived signing public key must equal both `status_signing_pk` and `account_signing_pk` (the website's stricter check) → otherwise `CryptoError::SigningKeyMismatch`.
  - `sealed_hash(sealed: &[u8]) -> String` (unkeyed BLAKE2b-256, b64url) — only for completeness of vectors; mark `#[allow(dead_code)]`-free by testing it.

- [ ] **Step 1: Write the failing tests:** `signing_key.json` (incl. bytes 1..32 → `ejr2qana…`), `fingerprint.json`, `sealed_account_key.json` open with the fixture key pair → the account key, `sealedHashB64` matches; negatives: wrong recipient key, tampered blob, blob of 79/81 bytes, sealed payload of 31/33 bytes (generate with the Rust sealer in-test), mismatching `status_signing_pk`, mismatching `account_signing_pk`, padded base64.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement** with `crypto_box` (`seal` + `salsa20`) and `ed25519-dalek` (`SigningKey::from_bytes(&seed).verifying_key()`).
- [ ] **Step 4: Run** tests, clippy, fmt, `cargo tree -d`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 5: Item formats: notes, prompts, vault fields

**Files:**
- Create: `mobile/crates/memento-core/src/items/mod.rs`, `src/items/note.rs`, `src/items/prompt.rs`, `src/items/vault.rs`, `tests/vectors_items.rs`

**Interfaces:**
- Consumes: `encrypt_field`, `decrypt_field`, `wrap_dek`, `unwrap_dek`, `AccountKey`, `Dek` (Task 2).
- Produces:
  - Note [formats §6.1]: `NoteEnvelope` keeps every top-level field privately as raw JSON in envelope order (`Vec<(String, Box<RawValue>)>`, no `#[serde(flatten)]`), plus typed views of `wrappedDek`, `title`, `content` and a truthy `ocrText`; read through accessors (`wrapped_dek()`, `title()`, `content()`, `ocr_text()`, `folder_id()`, `tags()`, `created_at()`, `updated_at()`, `field()`, `fields()`, `unknown_fields()`). `NoteBody { title: String, content: String, ocr_text: Option<String> }` (plaintext, zeroized on drop). `open_note(encrypted_content: Option<&str>, key: &AccountKey) -> NoteOpen` where `enum NoteOpen { Opened { envelope: NoteEnvelope, body: NoteBody }, NoContent, Undecryptable }` (envelope `version` not checked on read, like the website). `seal_new_note(body: &NoteBody, folder_id, tags, now_iso: &str, key: &AccountKey) -> String` (fresh DEK). `seal_note_edit(previous: &NoteEnvelope, body: &NoteBody, folder_id, tags, now_iso, key) -> Result<String, CryptoError>` (reuses the DEK and `wrappedDek`, re-encrypts title/content and `ocrText` when given, keeps every other field in place, `folder_id: None` keeps the stored `folderId`, sets `tags` and `updatedAt`).
  - Prompt [§6.2]: `open_prompt(encrypted_prompt_text: Option<&str>, plaintext_prompt_text: Option<&str>, key) -> PromptText` where `enum PromptText { Decrypted(String), LegacyPlaintext(String), Undecryptable }`; `seal_prompt(text: &str, key) -> String` (fresh DEK every time, `{"data": …, "wrappedDek": …}`).
  - Vault [§6.3]: `enum VaultValue { Empty, Whitespace(Zeroizing<String>), Decrypted(Zeroizing<String>), LegacyPlaintext(Zeroizing<String>), Undecryptable { stored: String } }`; `open_vault_value(stored: &str, key: &AccountKey) -> VaultValue` (`" "` or `""` → `Empty`; whitespace-only → `Whitespace`, verbatim; "looks encrypted" = JSON with truthy `version`, `ciphertext`, `nonce`); `seal_vault_value(value: &VaultValue, key) -> String` (`Empty` → `" "`; `Whitespace` and whitespace-only text written back as is; `Decrypted(s)` and `LegacyPlaintext(s)` → encrypted JSON string; `Undecryptable { stored }` → `stored` unchanged).
  - Links: no crypto (plaintext by design); nothing in this task.
  - Timestamps: `now_iso` is passed in (`YYYY-MM-DDTHH:mm:ss.sssZ`); a helper `iso_millis(SystemTime) -> String` with a test against fixed instants.

- [ ] **Step 1: Write the failing tests:** decrypt every `note_envelope`, `prompt_envelope`, `vault_fields` fixture case to the expected values; `edit_keeps_unknown_envelope_fields`; `edit_reuses_wrapped_dek`; `new_note_round_trips_and_has_version_number_2_and_inner_v2`; `prompt_legacy_non_json_is_plaintext`, `prompt_without_encrypted_text_uses_plaintext_field`; `vault_placeholder_space_is_empty`; `vault_undecryptable_is_written_back_verbatim`; `note_without_encrypted_content_is_no_content`; tampered envelope → `Undecryptable`; `iso_millis` fixed instants.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`, clippy, fmt, and the website vectors test again (nothing in the website changed, but confirm). Expected: PASS.
- [ ] **Step 5: List changed files and the final arm64 size measurement.**

---

## Execution notes (2026-11-10)

All 5 tasks built and reviewed; whole-milestone review → one fix wave → re-review clean. memento-core costs ≈ +335 KiB on arm64. Every fixture matches libsodium; the website runs its own code on the same fixtures (118 tests).

### Decisions taken during execution

- website vector check split into 3 test files (shared/ may import only shared/ — lint boundary) — follows the website's own rules — cost if wrong: none.
- Task 5 "looks encrypted" rule for vault values = the website's isEncryptedValue (version, ciphertext, nonce present and non-empty, any JSON type), not "strings only" — the website code is the source of truth — Task 5 dispatch must carry this — cost if wrong: one predicate.
- undecryptable prompt → Undecryptable (decryptPromptForDisplay returns null); the website's other path (decryptAIPrompt returns ciphertext as text) is a website inconsistency, reported to the maintainer, not fixed here.
- promote all Task 1 minors into fix round 1 — fixtures are frozen ground truth for the Rust core, so cheap hardening now avoids teaching Rust the wrong edge cases — cost if wrong: a little extra fixture work.
- one more small round before the fixtures freeze: derive keys/nonces from stable per-case labels (not indexes) and pin JS-trim whitespace edge cases for vault (U+FEFF, U+00A0, U+0085) — Rust tests are about to consume these files — cost if wrong: one regeneration.
- Rust must use JavaScript String.prototype.trim whitespace semantics wherever the website trims (vault "whitespace", sealed-blob open path) — carried into Tasks 4 and 5 dispatches.
- fold Task 2 Minors 1 (enable poly1305 zeroize via feature unification), 2 (keys as Zeroizing<Box<[u8;32]>> so moves copy a pointer), 6 (doc: callers wipe decrypted String with Zeroize, not by overwriting len bytes) into the Task 3 dispatch — same crate, cheap hardening — cost if wrong: none.
- fold Task 3 Minors 1 (argon2 zeroize comment accuracy) and 2 (unexpected argon2 error → a distinct "unavailable" error, not ParamsOutOfRange) into Task 4 dispatch — cost if wrong: none.
- crypto_box 0.9.1 reduces the clamped scalar, so for non-subgroup epks it diverges from libsodium; reject before unseal any epk that is a twist point, not torsion-free or small-order (stricter than libsodium only for epks an honest crypto_box_seal never produces) — cost if wrong: none for honest grants.
- promote Task 5 Minors 1 (docs: display metadata from the server document, callers pass server folder/tags) and 2 (wipe parsed legacy-plaintext JSON or comment) into fix round 1 — cost if wrong: none.
- final fix wave = all 4 Important + Minors 1 (base64ct for AuthHash::as_wire), 2 (kdf_subkey pub(crate)/test-vectors), 3 (one "known residue" doc section), 5 (Dek !Display doctest); Minor 4 (no "folderId": null on edit) accepted — matches the website — cost if wrong: small API change.
- CI guard that release builds never enable test-vectors moves to "when the first app/FFI crate depends on memento-core" (1d), not M4.

### Deferred

- Task 2: minor (deferred): feature is named `test-vectors` (plan said `vectors`) — later briefs use `test-vectors`
- Task 2: minor (deferred → M4): guard that release builds never enable `test-vectors` (cargo tree check)
- Task 2: minor (deferred): compile_fail doctests can't pin E0277 on stable; Dek lacks !Display check
- Task 2: minor (deferred): report licence table incomplete (all permissive)
- Task 3: minor (deferred → Task 5/M1c): kdf_subkey returns bare [u8;32]; zeroizing variant when a consumer appears
- Task 3: minor (deferred): OutOfMemory path untested; dependency stack residue (blake2 padded key, TinyVec spill) not wipeable in safe Rust
- Task 4: minor (deferred): crypto_box SecretKey and blake2/Sha512 state residue (same class as argon2 residue)
- Task 4: minor (deferred): post-open 32-byte check unreachable after the 80-byte check (documented)
- Task 5: minor (deferred): serde_json stricter than JSON.parse at the edges (nesting 128, lone surrogates, huge numbers) — no client writes such data
- Task 5: minor (deferred → final fix wave): plan line ~136 and formats spec ~510 still describe the old NoteEnvelope (public fields, flatten)
- Task 5: minor (deferred): EncryptedField derive rejects repeated keys inside a field object (JSON.parse takes last)
