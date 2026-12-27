# Rust-core test vectors

Shared ground truth for `memento-core` and the TypeScript clients. The Rust tests in
`../` must reproduce these bytes exactly. The website checks the same files with its own
code in four tests (the fixture loader is
`website/src/shared/lib/crypto/__tests__/rust-core-vectors.ts`):

- `src/shared/lib/crypto/__tests__/rust-core.vectors.test.ts`: field, DEK wrap, base64
  (`sodium_default`), KDF, signing key, fingerprint, sealed grant (open path), notes
- `src/features/account/services/__tests__/rust-core.device-vectors.test.ts`: sealed
  grant on the approval path (`sealedHashB64` via `canonicalApprovalMessage`), base64
  (`canonical`)
- `src/features/vault/lib/__tests__/rust-core.vault-vectors.test.ts`: vault values
- `src/features/prompts/lib/__tests__/rust-core.prompt-vectors.test.ts`: prompts

**Do not regenerate unless a format changes.** If a test fails here, fix the code, not the
fixtures.

## Regenerating

From `website/` (so the website's `libsodium-wrappers` 0.8.4 resolves):

```sh
bun run gen:rust-vectors          # = bun scripts/gen-rust-core-vectors.ts
bun x vp test run src/shared/lib/crypto/__tests__/rust-core.vectors.test.ts \
  src/features/account/services/__tests__/rust-core.device-vectors.test.ts \
  src/features/vault/lib/__tests__/rust-core.vault-vectors.test.ts \
  src/features/prompts/lib/__tests__/rust-core.prompt-vectors.test.ts
```

The generator calls `libsodium-wrappers` directly with fixed keys and nonces (and
`@noble/hashes` only to double-check the `crypto_kdf` parameter block). It never calls the
website's services, so the website tests are an independent check. It refuses to run with a
libsodium-wrappers version other than 0.8.4.

Every key, nonce and seed is the unkeyed BLAKE2b of
`"memento-rust-core-vectors/v1/<label>"`, so a rerun writes identical files, with one
exception: `crypto_box_seal` uses a fresh random ephemeral key, so `sealed` and
`sealedHashB64` in `sealed_account_key.json` change on every run (the Rust side only opens
the recorded blob, so any blob is valid).

Negative cases carry `negative` (what was broken) and `expectedError`; positive cases have
neither.

Per-case keys, nonces and DEKs are derived from the case's `id`
(`"<file>/<id>/<purpose>"`), not its position, so adding a case never changes an existing
one. Never rename an `id`; add new cases with new ids.

## Invisible characters

Some strings are built around code points an editor does not show: `xchacha_field.json`
plaintexts that start with one or two U+FEFF, and `vault_fields.json` values that are only
U+FEFF, U+00A0 with spaces, or U+0085. The generator writes these (and other invisible or
look-alike code points, e.g. U+FE0F in a note title) as JSON `\uXXXX` escapes, so the
files contain no literal U+FEFF, but a JSON parser turns them back into the real
characters. Consumers must compare against the explicit bytes (`plaintextUtf8Hex`,
`encryptedValueUtf8Hex`) or code points, never against text copied out of an editor or a
terminal, and must not let an editor or formatter rewrite the files.

`vault_fields.json`'s `whitespace` kind means "empty after JavaScript
`String.prototype.trim()`". That set includes U+FEFF and U+00A0 but not U+0085, unlike
Rust's `char::is_whitespace`; the same JS semantics apply to the trim before decoding a
sealed grant.

## Files

Each file is `{ "description", "generator": "libsodium-wrappers 0.8.4", "cases": [...] }`.
Raw bytes are lowercase hex (`…Hex`); wire strings are exactly what the clients send.
Base64 is libsodium's default variant (URL-safe, no padding) unless stated. Section numbers
refer to `mobile/docs/specs/2026-11-09-rust-core-crypto-formats.md`.

| File                      | Format                                                                                                                                                           |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `xchacha_field.json`      | §5.1 `EncryptionResult`; `decrypted` drops one leading U+FEFF; negatives: invalid UTF-8, tampered ciphertext, tampered tag, wrong key                            |
| `dek_wrap.json`           | §5.2 `wrappedDek` (secretbox, `tag16 ‖ ct`); negatives: tampered tag, tampered ciphertext, wrong key                                                             |
| `base64_negative.json`    | accept/reject per `decoder`: `sodium_default` (libsodium `from_base64`, `""` valid) or `canonical` (signed-protocol fields: non-empty, exact length, round-trip) |
| `kdf_subkey.json`         | §1.3 step 4 `crypto_kdf_derive_from_key` (`mmauth01`, `mminbox1`)                                                                                                |
| `signing_key.json`        | §3 account signing key (incl. bytes 1..32 → `ejr2qana…`)                                                                                                         |
| `fingerprint.json`        | §4.3 device verification code                                                                                                                                    |
| `sealed_account_key.json` | §4.4–4.5 sealed grant; `sealedHashB64` only on `canonical: true` cases; the whitespace case is open-path only                                                    |
| `note_envelope.json`      | §6.1 note `encryptedContent`, incl. an unknown field and a wrong-key case                                                                                        |
| `prompt_envelope.json`    | §6.2 `encryptedPromptText`, incl. legacy plaintext (`null`, `42`, …) and undecryptable envelopes                                                                 |
| `vault_fields.json`       | §6.3 vault `encryptedValue`: `decrypted`, `empty` (`" "`), `whitespace` (JS `trim()`), `legacyPlaintext`, `undecryptable`                                        |

`expected.kind` in the note and prompt fixtures is `opened` / `decrypted`,
`legacyPlaintext` or `undecryptable`; vault values add `empty` and `whitespace`.
