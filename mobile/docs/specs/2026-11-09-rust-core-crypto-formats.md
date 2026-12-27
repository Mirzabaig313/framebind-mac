# M1 research: client crypto formats and key flows (for `memento-core`)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `framebind/docs/decisions.md` ([D-OSS-14](../../../framebind/docs/decisions.md#d-oss-14)) for the mapping.

Source of truth: the TypeScript clients as of branch `redesign` (HEAD `d9a35155`), 2026-11-09.
`docs/SECURITY.md` is **not** trusted where it disagrees (see §11).

Path prefixes used below:

- `W/` = `website/src/`
- `C/` = `website/src/shared/lib/crypto/` (shared with the extension through the `@memento/crypto` alias, `browser-extension/aliases.ts:7-12`)
- `X/` = `browser-extension/`
- `B/` = `backend/src/`

Library versions in use: `libsodium-wrappers` / `-sumo` `^0.8.4` (lockfile: 0.8.4), `@noble/hashes` `1.8.0` (exact), `wasm-argon2id-simd` `0.1.0-experimental.0` (in-repo workspace package). The extension aliases `libsodium-wrappers` to the sumo build (`X/aliases.ts:24-29`), so both surfaces run identical libsodium code.

---

## 0. One-page summary

| # | What | Primitive | Key | Nonce | AAD | Wire layout / encoding |
|---|------|-----------|-----|-------|-----|------------------------|
| 1 | Login `authHash` | Argon2id v1.3 (m=65536 KiB, t=3..4, p=1, 32 B) over NFKC-UTF-8 password, then `crypto_kdf_derive_from_key(32, 1, "mmauth01")` = keyed BLAKE2b-256 | n/a | n/a | n/a | base64url, no padding, 43 chars |
| 2 | Field encryption (`EncryptionResult`) | `crypto_aead_xchacha20poly1305_ietf_encrypt` | 32 B (DEK or account key) | 24 B random | none | JSON object `{version:"v2", ciphertext, nonce}`; ciphertext = ct‖tag16; both base64url no padding |
| 3 | DEK wrap (`wrappedDek`, `wrappedKey`) | `crypto_secretbox_easy` = XSalsa20-Poly1305 | 32 B account key | 24 B random | n/a | string `"<b64url(tag16‖ct32)>:<b64url(nonce24)>"` (64 + 1 + 32 chars) |
| 4 | Account signing key | seed = `crypto_generichash(32, "memento/account-signing/v1", key=accountKey)`; `crypto_sign_seed_keypair(seed)` = Ed25519 | 32 B account key | n/a | n/a | `signingPublicKey` = b64url(32 B pk), 43 chars |
| 5 | Signed protocol messages | `crypto_sign_detached` (Ed25519) over UTF-8 of `JSON.stringify([...])` | signing key from #4 | n/a | n/a | `signature` = b64url(64 B), 86 chars |
| 6 | Device identity | `crypto_box_keypair` (X25519) | 32 B sk / 32 B pk | n/a | n/a | `publicKey` = b64url(32 B), 43 chars |
| 7 | Account-key grant | `crypto_box_seal(accountKey, devicePk)` | recipient X25519 pk | derived: BLAKE2b-192(epk‖pk) | n/a | `sealedAccountKey` = b64url(epk32‖tag16‖ct32 = 80 B), 107 chars |
| 8 | Device fingerprint / approval code | `crypto_generichash(16, pk)` (unkeyed BLAKE2b, **outlen 16**), first 8 bytes | n/a | n/a | n/a | uppercase hex in 4 groups: `"ABCD EF01 2345 6789"` |
| 9 | Media/attachments | XChaCha20-Poly1305 IETF, raw bytes | per-file DEK | 24 B random | `UTF-8(filename + "\0" + mimeType [+ "\0" + algorithm])` | raw ct‖tag body; `crypto.iv` = b64url nonce |
| 10 | Extension at-rest unlock wrap | Argon2id (64 MiB, t=4, p=1) over UTF-8 (no NFKC) of PIN/password → `crypto_secretbox_easy(accountKey)` | 32 B | 24 B random | n/a | same `"<ct>:<nonce>"` string as #3 |

The **"device key" in `encryptionService` is the account key.** `account-key-bootstrap.ts` installs the account key with `encryptionService.setDeviceKey(key)` (`W/features/account/services/account-key-bootstrap.ts:165`), and every `wrapDataEncryptionKey`/`unwrapDataEncryptionKey` call uses it (`C/encryption.ts:299-331`). There is no separate per-device data key, no UKEK and no multi-wrap.

What the server holds: authHash verifier (server-side Argon2id, opaque to clients), auth salt + KDF params, `accountKey.signingPublicKey` + `version`, per-device X25519 public keys, one-time sealed grants (`encryptedDeviceKey`), and item ciphertexts. It never holds the account key, a DEK, or a device private key (except opt-in "easy recovery" escrow, out of M1 scope).

---

## 1. Sign-in credential (password + TOTP)

### 1.1 Prelogin

- Request: `POST /api/auth/prelogin` body `{"email": "<as typed>"}` (`W/features/account/api/authApiSlice.ts:63-70`, `X/lib/api.ts:98-105`). Rate-limited per IP (`B/platform/middleware/rateLimiter.middleware.ts:74-79`).
- Response (`B/modules/identity/auth/AuthenticationManager.ts:1141-1170`):

```json
{ "kdf": { "alg": "argon2id13", "mKiB": 65536, "t": 3, "p": 1 },
  "salt": "o/HAfludLkhh8MO32V4qFA==",   // standard base64 WITH padding, 16 bytes (= the vector salt a3f1c07e…2a14)
  "v": 1 }
```

  - `salt` is **standard** base64 (`+/`, `==` padding), exactly 16 bytes; client regex `^[A-Za-z0-9+/]{22}==$` (`C/authHash.ts:276-281`), server `isAuthSalt` (`B/modules/identity/auth/authCredential.ts:37-43`).
  - Unknown/OAuth-only email → fake salt `HMAC-SHA256(derive(PRELOGIN_SALT_SECRET), lower(trim(email)))[0..16]` with default params (`B/modules/identity/auth/PasswordService.ts:178-190`). Indistinguishable; client does nothing special.
  - `v` is ignored by both clients (typed `unknown`, `W/features/account/services/auth-api.ts:63-68`).

### 1.2 Parameter checks (client MUST enforce before deriving)

`assertAuthParams` (`C/authHash.ts:110-135`):

- `kdf.alg === "argon2id13"`; `kdf.p === 1`;
- `kdf.mKiB` safe integer in **[65536, 65536]** (floor = ceiling, `C/authHash.ts:46-47`);
- `kdf.t` safe integer in **[3, 4]**;
- salt decodes to exactly 16 bytes.

Server accepts up to mKiB 262144 / t 10 (`B/modules/identity/auth/authCredential.ts:17-19`), but the **client ceiling is the binding one**: an account with mKiB > 65536 cannot sign in on today's clients. Rust must mirror the client floor/ceiling, not the server's.

### 1.3 Derivation (`deriveAuthHash`, `C/authHash.ts:222-260`)

1. Reject passwords that are not well-formed UTF-16 (lone surrogates) (`C/authHash.ts:139-147, 227-229`).
2. `pw = UTF-8(password.normalize("NFKC"))` (`C/authHash.ts:236`).
3. `stretched = Argon2id_v1.3(pw, salt16, t=kdf.t, m=kdf.mKiB KiB, p=1, outLen=32)` — `deriveStretched` → `argon2idRaw({password, salt, t, m, p:1, outLen:32})` (`C/argon2.ts:66-79`). No secret, no associated data. Equivalent to libsodium `crypto_pwhash(32, pw, salt, opslimit=t, memlimit=m*1024, ALG_ARGON2ID13)`; the package's libsodium fallback literally calls that with `j.m * 1024` (`website/node_modules/wasm-argon2id-simd/dist/fallback.js:41`).
4. `authHash = crypto_kdf_derive_from_key(32, subkey_id=1, ctx="mmauth01", key=stretched)`, implemented with @noble BLAKE2b (`C/authHash.ts:157-183`):
   - BLAKE2b, **outlen = 32** (parameter block, not truncation), **key = stretched (32 B)**, message = empty,
   - **salt** (16 B) = `LE64(subkey_id) ‖ 00×8` → for id 1: `01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00`,
   - **personal** (16 B) = `ASCII(ctx) ‖ 00×8` → `"mmauth01" ‖ 00×8`.
5. Output `toBase64Url(authHash)` = base64url **without padding** (43 chars) (`C/authHash.ts:185-209`). Server enforces canonical form `^[A-Za-z0-9_-]{43}$` + round-trip (`B/modules/identity/auth/authCredential.ts:26-34`).

All of pw, stretched and authHash are wiped in `finally` (`C/authHash.ts:250-259`).

### 1.4 Login + TOTP

- `POST /api/auth/login` body (`W/features/account/services/auth-api.ts:27-34`; website sends at `W/features/account/hooks/useCredentialLogin.ts:117-127`; extension at `X/lib/api.ts:111-126`):

```json
{ "email": "a@b.c", "authHash": "VMYrDeDbawHNfN0_f5rCDfz0NB835i73-pE9rGd0zi4",
  "deviceId": "web-<uuid> | ext-<uuid>", "deviceName": "…",
  "deviceType": "web | extension | desktop | mobile", "twoFactorCode": "123456" }
```

  - Server validation: `deviceType ∈ {desktop, mobile, web, extension}`, `twoFactorCode` optional string length 6..9 (`B/modules/identity/auth/auth.routes.ts:629-640`). No `password` field is accepted.
  - 2FA: first call without `twoFactorCode` → `200 {"requiresTwoFactor": true, "message": …}` and **no tokens** (`B/modules/identity/auth/auth.routes.ts:667-676`). Second call repeats the **same authHash** plus `twoFactorCode`. TOTP is verified server-side only; there is no client-side TOTP crypto. Both clients keep the authHash in memory ≤ 5 min for the code step (`W/features/account/hooks/useCredentialLogin.ts:40, 100-115`; `X/lib/sign-in.ts:34, 47-96, 111-140`). The extension binds the kept hash to the password with a random-keyed BLAKE2b-256 digest (`X/lib/sign-in.ts:47-54`) — in-memory only, not a wire format.
  - Success: `{accessToken, refreshToken?, expiresIn, user:{id,email,…}, kdfUpgrade?}`. `refreshToken` is in the body unless the client sends `X-Refresh-Transport: cookie` (`B/modules/identity/auth/refreshCookie.ts:141-160`); the extension uses the body (`X/lib/api.ts:140-152`), a mobile client should too.
  - `kdfUpgrade: true` → client builds a new credential (fresh 16 B salt from `randombytes_buf`, default params) and calls `POST /api/auth/kdf-upgrade` `{authHash, newAuthHash, newAuthSalt, newAuthKdf}` (`C/authCredential.ts:80-87`, `C/authHash.ts:263-273`, `X/lib/sign-in.ts:154-173`). `newAuthSalt` is **standard base64 with padding** (`btoa`).
  - Refresh: `POST /api/auth/refresh` `{"refreshToken": "…"}`; rotating, single-use (`X/lib/api.ts:351-371`).

### 1.5 Device id

Client-chosen string, 1..128 chars, bound to the session at login; every device-authorization route checks `c.get('deviceId') === body.deviceId` (e.g. `B/modules/identity/devices/deviceAuthorization.routes.ts:296, 781`).

- Website: `"web-" + crypto.randomUUID()` in `localStorage['memento-device-id']` (`W/shared/lib/api/api-client.ts:159-199`).
- Extension: `"ext-" + crypto.randomUUID()` in `storage.local.deviceId` (`X/lib/device-id.ts:4-10`).
- Mobile: no existing convention (open question §12).

---

## 2. Account key (a.k.a. RMK, a.k.a. "device key" in code)

- 32 random bytes. Website mints with `crypto.getRandomValues(new Uint8Array(32))` (`W/features/account/services/account-key-bootstrap.ts:155-156`) **only** when `GET /api/devices/authorization/account-key` says `state: "uninitialized"` (`…/account-key-bootstrap.ts:450-481`).
- Never derived from the password. Never sent to the server in the clear.
- Identified by its **signing public key** (§3), not by an id. `accountKeyVersion` is always `1` (`W/features/account/services/device-authorization.ts:43`, `B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:6`).

### 2.1 Account-key state (`GET /api/devices/authorization/account-key`)

Types at `W/features/account/services/device-authorization.ts:58-73`, server at `B/modules/identity/devices/deviceAuthorization.routes.ts:166-245`:

```json
{ "state": "active", "version": 1, "signingPublicKey": "ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8" }
{ "state": "uninitialized", "retiredSigningPublicKeys": ["…"] }
{ "state": "legacy_unknown", "canAdopt": true, "legacyProof": { "noteId": "…", "legacyProofHash": "<b64url sha256>", "encryptedContent": "<note envelope JSON>" } }
```

- `legacyProofHash` = base64url(no pad) of SHA-256 over the UTF-8 of the note's `encryptedContent` string (`B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:337-339`, used at `…/deviceAuthorization.routes.ts:85`). A fresh mobile install can never adopt a legacy key (it has none), so `legacy_unknown` → "use another device".

### 2.2 First device of an account (initialize)

`accountProofBody` + `initializeAccountKey` (`W/features/account/services/device-authorization.ts:445-480`):

```json
POST /api/devices/authorization/account-key/initialize
{ "signingPublicKey": "<b64url 32B>", "deviceId": "…", "publicKey": "<b64url X25519 pk>",
  "signature": "<b64url 64B Ed25519 over canonicalInitializeMessage>" }
```

`canonicalInitializeMessage` = `JSON.stringify(["memento.account-key",1,"initialize",userId,1,signingPublicKey,deviceId,publicKey])` (`…/device-authorization.ts:129-145`; server copy `B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:59-75`). Website persists the key locally **before** calling initialize (`…/account-key-bootstrap.ts:539-565`).

---

## 3. Account signing key (Ed25519, derived)

`deriveAccountSigningKeyPair` (`C/device-authorization-crypto.ts:29-41`):

```
seed = crypto_generichash(32, message = UTF-8("memento/account-signing/v1"), key = accountKey)   // keyed BLAKE2b, outlen 32
(pk, sk64) = crypto_sign_seed_keypair(seed)                                                      // Ed25519; sk64 = seed ‖ pk
signingPublicKey = to_base64(pk, URLSAFE_NO_PADDING)                                             // C/device-authorization-crypto.ts:25-27, 45-49
```

Note argument order in libsodium-wrappers: `crypto_generichash(outlen, message, key)` — the domain string is the **message**, the account key is the **BLAKE2b key**.

Known-answer: account key `01 02 … 20` (bytes 1..32) → `signingPublicKey = "ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8"` (`C/__tests__/device-authorization-crypto.test.ts:17-24`).

Uses: verify a received grant (`accountSigningPublicKey(key) === server.signingPublicKey`, `C/device-authorization-crypto.ts:55-72`), offline unlock gate (`W/features/account/services/account-key-bootstrap.ts:403-415`, stored in `localStorage['memento-confirmed-signing-key-v1:<userId>']`, `W/features/account/services/secure-key-store.ts:836-858`), and signing all protocol messages (§4.4).

Signatures: `signAccountMessage(message, sk)` = `to_base64(crypto_sign_detached(UTF-8(message), sk64), URLSAFE_NO_PADDING)` (`W/features/account/services/device-authorization.ts:120-127`). Server verifies with libsodium `crypto_sign_verify_detached`, requiring canonical base64url 64-byte sig and 32-byte pk (`B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:323-336`).

---

## 4. Device identity and authorization

### 4.1 Identity key pair

- `generateDeviceIdentity()` = `crypto_box_keypair()` → X25519, 32 B public, 32 B private (raw scalar as libsodium stores it) (`C/device-identity.ts:44-57`).
- `publicKey` encoding: base64url no padding, must be exactly 32 bytes (`C/device-identity.ts:59-84`). Server requires canonical form (decode → re-encode equality) (`B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:16-57`).
- Never minted on the server. Kept per device; an identity loss orphans a pending grant.

### 4.2 Request approval (new device)

`requestAuthorization` (`W/features/account/services/device-authorization.ts:561-580`), extension `postRequest` (`X/lib/device.ts:185-222`):

```json
POST /api/devices/authorization/request
{ "deviceId": "…", "deviceName": "…(1..100)", "deviceType": "web|extension|desktop|mobile",
  "publicKey": "<b64url X25519 pk>", "platform": "…(≤100, optional)", "forceReissue": false }
→ 202 { "status": "pending", "deviceId": "…", "requestId": "<uuid v4>", "accountKeyVersion": 1, "expiresAt": "<ISO>" }
```

Server validation at `B/modules/identity/devices/deviceAuthorization.routes.ts:759-768`; request TTL 15 min (`…/deviceAuthorizationProtocol.routes.ts:7`). `409 "Account key is not active"` = no device has initialized the account (`X/lib/device.ts:224-241`). `409 code DEVICE_IDENTITY_CHANGED` = approved device id with a different pk; only a new device id recovers.

### 4.3 Verification code shown to the user

`publicKeyFingerprint(pk)` (`C/device-identity.ts:170-181`):

```
digest = crypto_generichash(16, pk, null)       // UNKEYED BLAKE2b with outlen = 16 (param block), not BLAKE2b-512 truncated
code   = upper(hex(digest[0..8]))  grouped in 4 → "XXXX XXXX XXXX XXXX"
```

New device shows it for its own pk (`X/lib/device.ts:219`, website `myFingerprint` `W/features/account/services/device-authorization.ts:415-417`); approving device computes it from the pending row's `publicKey` (`…/device-authorization.ts:582-600`). No fixed vector exists in the repo (tests only check stability/format: `C/__tests__/device-identity.test.ts:143-161`, `X/tests/crypto.test.ts:20`).

### 4.4 Approval (done by an already-approved device)

`approveDevice` (`W/features/account/services/device-authorization.ts:602-670`):

1. `sealedAccountKey = to_base64(crypto_box_seal(accountKey32, recipientPk), URLSAFE_NO_PADDING)` (`C/device-identity.ts:92-109`) → 80 bytes → 107 chars.
2. `issuedAt = new Date(now − 5 s).toISOString()`, `expiresAt = min(now + 10 min, request.expiresAt − 1 s).toISOString()` — **exact JS `toISOString()` format `YYYY-MM-DDTHH:mm:ss.sssZ`**; the server rejects anything that does not round-trip (`B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:341-347`).
3. `sealedHash = b64url(crypto_generichash(32, sealedBytes80, null))` (unkeyed BLAKE2b-256).
4. Message (`…/device-authorization.ts:364-382`; server `…/deviceAuthorizationProtocol.routes.ts:297-321`):
   `JSON.stringify(["memento.account-key",1,"device-approval",userId,accountKeyVersion,requestId,deviceId,publicKey,sealedHash,issuedAt,expiresAt])`
5. `POST /api/devices/authorization/<deviceId>/approve` body `{requestId, publicKey, accountKeyVersion, sealedAccountKey, issuedAt, expiresAt, signature}` (server validation `B/modules/identity/devices/deviceAuthorization.routes.ts:1017-1030`; `requestId` must be UUID v4; approver's session deviceId must differ from target).
6. Reject: `POST …/<deviceId>/reject {requestId}` (`…/device-authorization.ts:672-679`).
7. List: `GET …/pending` → `{devices:[{deviceId, deviceName, deviceType, requestId, accountKeyVersion, publicKey, platform?, requestedAt?, expiresAt, ipAddress?}]}` (`…/device-authorization.ts:75-87, 582-600`).

(M1 "receive the key" only needs §4.5; approving other devices from Android is a later feature but uses the same primitives.)

### 4.5 Claim (new device receives the account key)

`claimAuthorization` (`W/features/account/services/device-authorization.ts:681-721`), extension `checkStatus` (`X/lib/device.ts:119-183`):

```
GET /api/devices/authorization/status/<deviceId>
→ { "status": "pending" | "rejected" | "unknown", "accountKeyVersion": 1, "signingPublicKey": "…" }
→ { "status": "approved", "sealedAccountKey": "<b64url 80B>"?, "accountKeyVersion": 1, "signingPublicKey": "…" }
```

(server `B/modules/identity/devices/deviceAuthorization.routes.ts:1226-1300`; `sealedAccountKey` only while the one-time grant is current; otherwise re-request with `forceReissue: true`.)

Client steps (`C/device-identity.ts:119-159`, `C/device-authorization-crypto.ts:55-72`):

1. `blob = from_base64(trim(sealed), URLSAFE_NO_PADDING)`.
2. `key = crypto_box_seal_open(blob, myPk, mySk)`; must be exactly 32 bytes.
3. Require `accountKeyVersion === 1` and `b64url(Ed25519 pk derived from key) === response.signingPublicKey`; website additionally requires it to equal `GET …/account-key`'s `signingPublicKey` (`W/features/account/services/account-key-bootstrap.ts:368-386`).

Until approved, the device's session can't read or write user data (`docs/SECURITY.md:287`, commit `6e7646b8`).

### 4.6 Re-enrollment (website only, every bootstrap)

`reenrollDeviceIdentity` (`W/features/account/services/device-authorization.ts:518-559`): `POST …/account-key/reenroll/challenge {deviceId}` → `{challenge: 64 lowercase hex, expiresAt}` (60 s), then `POST …/account-key/reenroll {deviceId, publicKey, accountKeyVersion:1, challenge, signature}` over `["memento.account-key",1,"device-reenroll",userId,1,deviceId,publicKey,challenge]` (`…:167-183`). A 403 means "this device is no longer approved". **The extension never re-enrolls.** Optional for mobile; useful as a revocation check.

### 4.7 Other canonical signed messages (not M1, same pattern)

All are `JSON.stringify(["memento.account-key", 1, <op>, userId, 1, …])` (`W/features/account/services/device-authorization.ts:147-351`; server `B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:59-283`): `legacy-adopt`, `recovery-set`, `recovery-remove`, `recovery-enroll`, `passkey-prf-set`, `passkey-prf-remove`, `kit-email`, `kit-remove`, `escrow-set`, `escrow-remove`, `key-enroll` (method ∈ passkey|kit|escrow). Inbox key publication signs the plain string `mminbox-pk:v1:<userId>:<publicKey>` (`W/features/inbox/services/sealed-inbox.ts:66-71`).

---

## 5. Data encryption primitives

### 5.1 `EncryptionResult` (text fields)

`encryptData(plaintext, key)` (`C/encryption.ts:152-176`):

- `pt = sodium.from_string(plaintext)` = UTF-8 (TextEncoder; lone surrogates become U+FFFD).
- `nonce = randombytes_buf(24)`.
- `c = crypto_aead_xchacha20poly1305_ietf_encrypt(pt, ad = null, nsec = null, nonce, key32)` → `ct ‖ tag16` (combined mode).
- Returns `{ version: "v2", ciphertext: to_base64(c), nonce: to_base64(nonce) }` — **no variant argument → libsodium-wrappers default `URLSAFE_NO_PADDING`** (confirmed in `node_modules/.bun/libsodium-wrappers@0.8.4/…/libsodium-wrappers.js`: `if(void 0===e)return c.URLSAFE_NO_PADDING`).
- `version` is the **string `"v2"`**; the optional `salt` / `kdfParams` fields in the type (`C/encryption.ts:13-22`) are never written.

`decryptData` (`C/encryption.ts:182-217`): only `version === "v2"` is accepted (anything else throws "Legacy format not implemented yet"); decode with default variant (strict URL-safe, no padding); AD null; output decoded with `TextDecoder("utf-8", {fatal: true})` (libsodium-wrappers `to_string`), which **also strips a leading UTF-8 BOM**.

Example (plaintext `"Hello"`, 5 B → 21 B ciphertext):

```json
{"version":"v2","ciphertext":"<28 chars b64url>","nonce":"<32 chars b64url>"}
```

### 5.2 DEK wrap string

`wrapDataEncryptionKey(dek)` (`C/encryption.ts:299-307`):

```
nonce = randombytes_buf(crypto_secretbox_NONCEBYTES = 24)
boxed = crypto_secretbox_easy(dek32, nonce, accountKey32)      // XSalsa20-Poly1305, output = tag16 ‖ ct32 = 48 B
wrapped = to_base64(boxed) + ":" + to_base64(nonce)              // default variant = URL-safe, no padding
```

→ `"<64 chars>:<32 chars>"`. `unwrapDataEncryptionKey` splits on `:` (first two parts; extra parts silently ignored), decodes both with the default variant, `crypto_secretbox_open_easy` (`C/encryption.ts:312-331`). It does **not** check the result is 32 bytes; callers rely on XChaCha rejecting a wrong-length key.

DEKs: `randombytes_buf(32)` (`C/encryption.ts:143-146`).

### 5.3 `encryptJson` envelope string (other features)

`encryptJson(obj, key)` = `JSON.stringify(encryptData(JSON.stringify(obj), key))` (`C/encryption-utils.ts:10-24`); decrypt validates `version/ciphertext/nonce` are strings (`…:32-55`). Used with the **account key directly** by saved searches, local search index, clipboard history (`W/features/search/hooks/useSavedSearches.ts:192, 454`, `W/features/search/services/search-local.ts:170, 311`, `W/features/quick-capture/services/clipboard-history.ts:131, 244`). Not needed for M1 item types.

### 5.4 Media (attachments embedded in notes)

`encryptBytes`/`decryptBytes` (`C/encryption.ts:238-293`), used by `W/features/files/services/media-api.ts`:

- per-file DEK wrapped exactly like §5.2, stored as attachment `wrappedKey` (`media-api.ts:224`);
- `crypto: { algorithm: "xchacha20poly1305-ietf" | "gzip+xchacha20poly1305-ietf", iv: <b64url nonce24> }` (`C/encryption.ts:28`, `media-api.ts:29, 218-245`);
- **AAD** = `UTF-8(filename + "\u0000" + mimeType)` for plain, `UTF-8(filename + "\u0000" + mimeType + "\u0000" + algorithm)` for gzip (`media-api.ts:107-116`);
- object body = raw `ct ‖ tag16` (not base64); gzip variant is gunzipped after decryption (`media-api.ts:294-340`).

Needed in M1 only if Android renders images/attachments inside notes.

---

## 6. Item formats on the wire

### 6.1 Note (v2 envelope)

Per-note random DEK wrapped by the account key. Type `NoteEnvelope` (`W/features/notes/hooks/useNotes.ts:87-97`; extension copy `X/lib/notes.ts:23-32`):

```json
POST /api/notes          (Idempotency-Key: <uuid>)   W/features/notes/api/notesApiSlice.ts:135-147
{
  "title": "Plaintext title or 'Untitled' (1..200 chars, server-trimmed)",
  "encryptedContent": "{\"version\":2,\"wrappedDek\":\"<64>:<32>\",\"title\":{\"version\":\"v2\",\"ciphertext\":\"…\",\"nonce\":\"…\"},\"content\":{\"version\":\"v2\",\"ciphertext\":\"…\",\"nonce\":\"…\"},\"ocrText\":{…optional…},\"folderId\":\"…optional…\",\"tags\":[\"a\"],\"createdAt\":\"2026-11-09T10:00:00.000Z\",\"updatedAt\":\"2026-11-09T10:00:00.000Z\"}",
  "tags": ["a"],
  "deviceId": "…",
  "folderId": "<24-hex Mongo id, optional>",
  "outgoingLinkIds": [],
  "attachmentIds": []
}
```

- `encryptedContent` is a **JSON string** (double-encoded), built with `JSON.stringify(noteEnvelope)` (`useNotes.ts:587-597, 632`); `undefined` fields (`ocrText`, `folderId`) are omitted.
- Envelope `version` is the **number `2`**; inner fields use string `"v2"`.
- `title` and `content` inside are each a separate `EncryptionResult` under the same DEK, each with its own nonce. `content` is the editor HTML/markdown string. `ocrText` optional.
- Top-level `title` is plaintext by design (server requires non-empty; ≤ 200 chars; extension truncates by code points, `X/lib/notes.ts:80-88`). Envelope `tags`/`folderId` duplicate the plaintext top-level ones.
- Server validation: `B/modules/notes/notes.routes.ts:157-168` (create), `:258-278` (update). The server only checks `encryptedContent` is a non-empty string; it never writes envelopes (`grep wrappedDek` in `B/` finds only the parser at `B/modules/identity/devices/deviceAuthorizationProtocol.routes.ts:352-374`).

Read (`decryptServerNote`, `useNotes.ts:100-160`): `JSON.parse(encryptedContent)` → unwrap `wrappedDek` → decrypt `title`, `content`, optional `ocrText`. **The envelope `version` is not checked on read.** No `encryptedContent` → show `"[No content]"` (old server-side email import kept plaintext `content`; never displayed). Any failure → placeholder with `decryptFailed`.

Edit (`updateNote`, `useNotes.ts:724-940`):

- If a local envelope copy exists: **reuse** its DEK and `wrappedDek`, re-encrypt only changed fields, **spread the old envelope** (`...existingNoteEnvelope`, so unknown fields survive), bump `updatedAt` (`:754-788`).
- Server-only note: fresh DEK, new `wrappedDek`, re-encrypt title+content(+ocrText), keep `createdAt` (`:790-818`).
- `PUT /api/notes/:id` body `{title? (only on rename), encryptedContent, tags, deviceId, folderId, outgoingLinkIds, attachmentIds? (only when content changed)}` (`:847-865`; slice `notesApiSlice.ts:166-175`).

Delete: `DELETE /api/notes/:id` (`notesApiSlice.ts:199-205`), no crypto.

Sealed-inbox notes are converted on the website into ordinary v2 notes with a generic plaintext title (`"Email"`, `"Calendar event"`) (`W/features/inbox/services/sealed-inbox.ts:56-60`); Android reads them like any note.

### 6.2 AI prompt

Per-prompt random DEK; the encrypted text is a JSON string in `encryptedPromptText` (`W/features/prompts/hooks/usePrompts.ts:65-80`):

```json
POST /api/ai-prompts   (Idempotency-Key optional)    W/features/prompts/api/aiPromptsApiSlice.ts:193-206
{
  "title": "plaintext (1..200)", "description": "plaintext, optional",
  "encryptedPromptText": "{\"data\":{\"version\":\"v2\",\"ciphertext\":\"…\",\"nonce\":\"…\"},\"wrappedDek\":\"<64>:<32>\"}",
  "promptText": "<same string as encryptedPromptText — website quirk, ignored by server>",
  "category": "coding|writing|…|custom", "aiTool": "…", "useCase": "…",
  "tags": [], "isFavorite": false, "variables": [], "folderId": "…", "deviceId": "…"
}
```

- Server validates/stores only `encryptedPromptText` (`B/modules/prompts/aiPrompts.routes.ts:187, 227, 317, 369-370`). Mobile should send only `encryptedPromptText`.
- Update: `PUT /api/ai-prompts/:id`, `encryptedPromptText` only when text changed, always a **fresh DEK** (`usePrompts.ts:262-266`; slice `:245-258`). Delete: `DELETE /api/ai-prompts/:id`.
- Read (`W/features/prompts/services/ai-prompts-api.ts:125-183`, `W/features/prompts/lib/promptsText.ts:48-71`): parse JSON; if it has `data` and string `wrappedDek` → unwrap + `decryptData(data)`. **Legacy:** non-JSON or JSON without `{data, wrappedDek}` is plaintext and shown as-is; documents with no `encryptedPromptText` at all (imported via `B/modules/prompts/prompts.content.ts:31-45`, which writes plaintext `promptText`) are returned as-is.
- `title`, `description`, `category`, `aiTool`, `useCase`, `tags`, `variables` are plaintext.

### 6.3 Vault item

**No DEK.** Each field value is encrypted directly with the account key and stored as the JSON string of an `EncryptionResult` (`W/features/vault/pages/Vault.tsx:434-444`, decrypt `:261-269`):

```json
POST /api/vault   (Idempotency-Key)     W/features/vault/api/vaultApiSlice.ts:75-90
{
  "type": "login",                        // plaintext, 1..50
  "name": "GitHub",                       // plaintext, 1..200
  "fields": [
    { "name": "username", "fieldType": "text",     "masked": false,
      "encryptedValue": "{\"version\":\"v2\",\"ciphertext\":\"…\",\"nonce\":\"…\"}" },
    { "name": "password", "fieldType": "password", "masked": true,
      "encryptedValue": "{\"version\":\"v2\",\"ciphertext\":\"…\",\"nonce\":\"…\"}" },
    { "name": "notes",    "fieldType": "text",     "masked": false, "encryptedValue": " " }
  ],
  "tags": [], "isFavorite": false
}
```

- Field `name`, `fieldType` (∈ text|password|email|url|number|date|boolean), `masked`, item `type`, `name`, `tags`, `isFavorite`, `folderId`, `expirationDate` are plaintext (`W/features/vault/services/vault-api.ts:3-15, 41-58`; server `B/modules/vault/vault.routes.ts:146-169`).
- **Every non-empty value is encrypted regardless of `masked`** (`W/features/vault/lib/vaultFieldCrypto.ts:1-15, 72-84`). Empty value → sent as a single space `" "` and mapped back to `""` (`W/features/vault/lib/vaultItemConvert.ts:9, 23-55`).
- Read: a stored value that is not JSON with truthy `version`, `ciphertext`, `nonce` is **legacy plaintext** and shown as-is (`vaultFieldCrypto.ts:24-34, 54-65`); `hasPlaintextFields` drives a re-encrypt migration (`…:106-124`, `W/features/vault/hooks/useVault.ts:580-581, 656-807`). A value that looks encrypted but fails to decrypt is kept verbatim (`undecryptable.stored`) and written back unchanged on save (`vaultFieldCrypto.ts:42-98`).
- Update `PUT /api/vault/:id`; delete `DELETE /api/vault/:id` (`vaultApiSlice.ts:101-130`). Listing is paged `GET /api/vault?limit=100&skip=…&sortBy=createdAt&sortOrder=asc` (`…:35-56`).
- Templates (`/api/vault/templates`) are plaintext metadata.

### 6.4 Link

**Not encrypted.** Links are plaintext by contract (`X/lib/links.ts:1`):

```json
POST /api/links   (Idempotency-Key)    X/lib/links.ts:14-23, 77-100
{ "url": "https://…", "title": "…(≤300)", "description": "…(≤1000)", "tags": ["…(≤50)"],
  "folderId": "…", "metadata": { "domain": "example.com", "isSecure": true },
  "deviceId": "…", "platform": "web-clipper" }
```

Update `PUT /api/links/:id`, delete `DELETE /api/links/:id`, favourite `PUT|POST /api/links/:id/favorite` (`W/features/links/api/linksApiSlice.ts:131-242`). The `encryptedNotes` field exists in the API types (`W/features/links/services/links-api.ts:8, 33, 51`) but **no client ever produces it**; the backend validates it as a string (`B/modules/links/links.routes.ts:249, 425`) while the model declares `string[]` (`B/modules/links/Link.model.ts:15, 38`). Ignore it in M1.

---

## 7. Keys at rest between sessions

### 7.1 Website

IndexedDB `memento-secure-keys` / store `wrapped-keys` (`W/features/account/services/secure-key-store.ts:38-59`). Each record is `{wrappingKey: non-extractable AES-GCM-256 CryptoKey, ciphertext: ArrayBuffer, iv: 12 B}` (`:173-209`). No PIN/password involved; the lock screen is a software gate (an Argon2id `$argon2id$` check value at 64 MiB / t=4, `C/argon2.ts:22-25, 137-176`; `docs/SECURITY.md:301-307`).

| Record id | Content |
|-----------|---------|
| `vault-device-key-v1:<userId>` | account key (32 B), authoritative (`:827-830, 864-908, 996-1038`) |
| `vault-device-key-v1` | legacy unscoped key (pre-account-key era) (`:40, 243-293`) |
| `vault-device-key-v1-superseded`, `…:<userId>:retired` | parked keys, never auto-read (`:402, 860-958`) |
| `device-identity-v1` | X25519 `pk32 ‖ sk32` (64 B) (`:49, 630-731`) |
| `lock-{pin,password}-{v1,v2}:<userId>` | lock check strings (`:604-610, 757-785`) |

Legacy plaintext slots (migration input only): `localStorage['memento-device-key']` and `['memento-device-key:<userId>']`, `['vault_device_key']` — **standard base64** (`btoa`) of 32 bytes (`:50, 211-223, 394, 411-443, 822-825`).

### 7.2 Extension (closest model for Android)

`X/lib/session.ts:8-13`:

- `storage.local`: `wrappedAccountKey`, `unlockSalt`, `unlockKdf`, `sealedRefreshToken`, `userId`, `userEmail`, `deviceId`, `sealedDeviceIdentity`, `settings`.
- `storage.session` (memory, cleared on browser restart): `accountKeyB64` (libsodium default URL-safe no-pad), `accessToken`, `accessTokenExp`.

Unlock wrap (`X/lib/unlock.ts:26-137`, `X/lib/session.ts:140-225`):

```
salt      = randombytes_buf(crypto_pwhash_SALTBYTES = 16)      → unlockSalt = to_base64(salt)  (URL-safe, no pad)
unlockKdf = { "alg": "argon2id13", "mKiB": 65536, "t": 4 }      (exact match required, else discarded)
unlockKey = Argon2id(UTF-8(secret) — NO NFKC, salt, t=4, m=65536 KiB, p=1, 32 B)
wrappedAccountKey = "<to_base64(crypto_secretbox_easy(accountKey, nonce24, unlockKey))>:<to_base64(nonce24)>"
```

Wrong secret = secretbox MAC failure only (`X/lib/unlock.ts:116-137`).

Other local formats: refresh token and identity sealed with `sealLocal` = AES-GCM-256 (non-extractable key in IndexedDB), string `"<std-b64 iv12>:<std-b64 ct‖tag>"` (`X/lib/secret-box.ts:10, 62-84`); identity plaintext before sealing is JSON `{"publicKey": b64url, "privateKey": b64url}` (`X/lib/device.ts:7-9, 253-287`).

Android has no reason to reproduce these byte-for-byte (they never leave the device); the mobile design can use Android Keystore. Byte-compat matters only if we choose to copy the extension's PIN-wrap scheme (it is a sound, versioned template).

### 7.3 Desktop (for reference)

OS keychain copy of the account key and of `pk32 ‖ sk32`; on restore it checks `crypto_scalarmult_base(sk) == pk` (`W/features/account/services/desktop-keychain.ts:214-245`).

---

## 8. Where the extension differs from the website

| Area | Website | Extension |
|------|---------|-----------|
| Reads server data | Yes: decrypts notes, prompts, vault | **No**: write-only for notes (create), plaintext links; never decrypts anything from the server, has no vault or prompt code |
| First-device initialize | Yes (`account-key-bootstrap.ts:450-481`) | No: `409 Account key is not active` → error (`X/lib/device.ts:224-241`) |
| Re-enroll on start | Every bootstrap (`account-key-bootstrap.ts:296`) | Never |
| Account key at rest | AES-GCM under non-extractable WebCrypto key, no PIN | secretbox under Argon2id(PIN/password, 64 MiB, t=4) |
| Signing-key check on claim | vs `/status` **and** `/account-key` | vs `/status` only (`X/lib/device.ts:154-169`) |
| Identity storage | raw `pk‖sk` in IndexedDB | JSON of b64url strings, AES-GCM-sealed in `storage.local` |
| deviceId prefix | `web-` | `ext-` |
| Refresh token | HttpOnly cookie | body; AES-GCM-sealed in `storage.local` |
| Argon2id runtime | wasm worker, libsodium fallback | inline (no Worker in MV3 SW), same package (`C/argon2.ts:49-51`) |
| Note title cap | none client-side (server 200) | truncates to 200 code points (`X/lib/notes.ts:80-88`) |

So the **website** is the reference for (c) decrypt/edit/delete; the extension is the reference for (a), (b), (d).

---

## 9. Rust crate mapping

| Primitive | libsodium (as used) | Pure-Rust crate (exact name) | Byte-identity notes |
|-----------|--------------------|------------------------------|---------------------|
| Argon2id v1.3, raw | `crypto_pwhash(…, ALG_ARGON2ID13)` / wasm `argon2idRaw` | `argon2` (RustCrypto, 0.5.x): `Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::new(65536, t, 1, Some(32)))` + `hash_password_into` | RFC 9106 → identical. `m_cost` is KiB (libsodium memlimit/1024). No secret/AD. Verify with `authHash.vectors.json` `stretchedHex`. |
| KDF subkey (`mmauth01`, later `mminbox1`) | `crypto_kdf_derive_from_key` | `blake2b_simd` 1.x: `Params::new().hash_length(32).key(k).salt(&salt16).personal(&pers16).hash(b"")`; or `blake2` 0.10 `Blake2bMac::<U32>::new_with_salt_and_personal(k, salt, pers)` | **Non-obvious**: salt = `LE64(id) ‖ 0^8`, personal = `ctx ‖ 0^8`, outlen in param block, empty message, keyed. `blake2` zero-pads short salt/persona; pass full 16-byte arrays to be explicit. |
| Keyed BLAKE2b-256 (signing seed) | `crypto_generichash(32, msg, key)` | `blake2b_simd` (`hash_length(32).key(accountKey)`) or `blake2::Blake2bMac<U32>` | Message = domain string, key = account key (not the other way round). |
| Unkeyed BLAKE2b-128 (fingerprint) / -256 (sealedHash) | `crypto_generichash(16|32, data, null)` | `blake2::Blake2bVar::new(16)` / `Blake2b<U32>` or `blake2b_simd` | **Non-obvious**: outlen 16 is NOT `Blake2b512` truncated. Then take first 8 bytes for the fingerprint. |
| XChaCha20-Poly1305 IETF | `crypto_aead_xchacha20poly1305_ietf_*` | `chacha20poly1305` 0.10: `XChaCha20Poly1305` (`Aead::encrypt` with `Payload{msg, aad}`) | Output `ct ‖ tag16` in both. 24-byte nonce. AAD only for media. |
| XSalsa20-Poly1305 secretbox | `crypto_secretbox_easy` / `_open_easy` | `crypto_secretbox` 0.1: `XSalsa20Poly1305` | **Non-obvious**: libsodium `_easy` layout is `tag16 ‖ ct`. `crypto_secretbox` overrides `encrypt_in_place` to prepend the tag (NaCl-compatible); confirm with a cross-vector before relying on it (fallback: `encrypt_in_place_detached` and assemble `tag ‖ ct` manually). Must reject AAD. |
| X25519 key pair | `crypto_box_keypair` | `crypto_box` 0.9 `SecretKey::generate` / `x25519-dalek` 2.x `StaticSecret` | libsodium stores the raw 32-byte secret (clamping at use); both crates clamp at use → keys interoperate. Store/restore raw 32 B. Check `pk == X25519(sk, basepoint)` on load. |
| Sealed box | `crypto_box_seal` / `_seal_open` | `crypto_box` 0.9 with features `seal` + `salsa20` (`PublicKey::seal`, `SecretKey::unseal`) | **Non-obvious**: `epk32 ‖ crypto_box_easy(msg, nonce, pk, esk)`; nonce = BLAKE2b(**outlen 24**, `epk ‖ recipient_pk`); box = X25519 → HSalsa20 → XSalsa20-Poly1305 with tag first. 32 + 16 + 32 = 80 B for the account key. |
| Ed25519 from seed, sign, verify | `crypto_sign_seed_keypair`, `crypto_sign_detached` | `ed25519-dalek` 2.x: `SigningKey::from_bytes(&seed)`, `sign` | Deterministic (RFC 8032) → identical signatures. libsodium `sk64 = seed ‖ pk`; dalek keeps the 32-byte seed. Server verifies with libsodium (strict); dalek signatures are canonical. |
| `crypto_box_seed_keypair` (inbox, later) | — | `sha2::Sha512` + `crypto_box::SecretKey::from(first 32 B)` | **Non-obvious**: sk = `SHA-512(seed)[0..32]`, not the seed. |
| SHA-256 (`legacyProofHash`) | Node `createHash('sha256')` | `sha2` 0.10 | Server-side only; client just echoes it. |
| Base64 | `to_base64`/`from_base64` default URLSAFE_NO_PADDING; `btoa`/`atob` | `base64` 0.22: `URL_SAFE_NO_PAD`, `STANDARD` | libsodium decoding is strict (no padding, no whitespace; trailing-bit handling not verified here — add a test). Server additionally requires decode→encode round-trip for protocol fields. Use strict engines. |
| NFKC | `String.prototype.normalize('NFKC')` | `unicode-normalization` | Unicode-version skew possible (§12). |
| JSON canonical messages | `JSON.stringify([...])` | `serde_json::to_string(&json!([...]))` | Same escaping for these ASCII-only inputs (strings: hex ids, b64url, UUIDs, ISO times; numbers: `1`). Do not pretty-print. |
| ISO timestamps | `Date.prototype.toISOString()` | `chrono` `to_rfc3339_opts(SecondsFormat::Millis, true)` / `time` with custom format | Must be exactly `YYYY-MM-DDTHH:mm:ss.sssZ`. |
| RNG | `randombytes_buf`, `crypto.getRandomValues` | `rand_core::OsRng` / `getrandom` | — |
| Zeroing | `sodium.memzero` | `zeroize` | — |

Alternative all-in-one: `dryoc` (pure-Rust libsodium port: `crypto_box_seal`, `crypto_secretbox_easy`, `crypto_kdf_derive_from_key`, `crypto_generichash`, `crypto_pwhash`) — useful at least as a cross-check oracle in tests, but less audited than the RustCrypto/dalek crates.

---

## 10. Known-answer vectors and tests worth porting

| Source | What it pins | Port as |
|--------|--------------|---------|
| `C/__tests__/authHash.vectors.json` | 6 cases, salt hex `a3f1c07e5b9d2e4861f0c3b7d95e2a14`, m=65536 t=3 p=1: password → `stretchedHex` → `authHash`; includes NFKC pair (decomposed vs plain → same hash), CJK, emoji (ZWJ) | Direct KAT for Argon2id + KDF + base64url + NFKC. "Do not regenerate." |
| `C/__tests__/authHash.kdf.test.ts:9-64` | `deriveSubkey` == libsodium `crypto_kdf_derive_from_key` for ids 0, 1, 2, 255, 256, 0x01020304, 2^53−1; base64url for lengths 0..70; rejection of 31/33-byte keys, 7/9-char or non-ASCII contexts, negative/fractional ids | Property tests vs `dryoc`/libsodium; rejection tests |
| `C/__tests__/authHash.test.ts`, `authHash.errors.test.ts`, `authCredential.test.ts` | floor/ceiling rejection, salt regex, lone surrogate rejection, error classes | Negative tests |
| `C/__tests__/device-authorization-crypto.test.ts:17-45` | account key 1..32 → signing pk `ejr2qananKdthnNEEHXK-bcguojX9hlZppkpmbGiYt8`; grant round-trip; wrong signing key rejected | KAT + negative test |
| `C/__tests__/device-identity.test.ts:26-161` | seal/open round trip, wrong device, tampered blob, non-32-byte payload, garbage, fingerprint stability and 4 groups | Negative tests |
| `C/__tests__/encryption.test.ts`, `encryption-utils.json.test.ts:24-115` | XChaCha/secretbox round trips, wrong key, tampered ciphertext/nonce, bad base64, unsupported version, non-JSON plaintext | Negative tests |
| `C/__tests__/argon2.kit.test.ts:47-100` | wasm == libsodium `crypto_pwhash` at kit params | (kit is out of M1) |
| `X/tests/unlock.test.ts:44-121` | unlock KDF params, equality with `crypto_pwhash`, wrap/unwrap, wrong PIN | If Android copies the PIN wrap |
| `X/tests/notes.test.ts:48-126` | extension note envelope decrypts on the website path, version 2, ISO timestamps, no plaintext in body, title truncation | Format conformance |
| `W/features/import-export/services/backup-format/__tests__/known-vector.test.ts` + `fixtures/backup-v3-known.memento` | backup v3 (secretstream) frozen vector | Out of M1 |
| `W/features/account/services/recovery/__tests__/recovery-kit.legacy-fixture.ts` | legacy recovery-kit fixture | Out of M1 |

**Missing vectors (should be generated once with libsodium-wrappers 0.8.4 and committed before porting):** `encryptData` with fixed key/nonce; `wrapDataEncryptionKey` with fixed key/nonce; a full note envelope / prompt envelope / vault field; `crypto_box_seal_open` of a fixed sealed blob with fixed recipient keys; `publicKeyFingerprint` of a fixed pk; `canonicalApprovalMessage` + signature for fixed inputs; `crypto_kdf` for `mminbox1`. Fixed-nonce vectors need a test seam (libsodium-wrappers exposes `crypto_aead_xchacha20poly1305_ietf_encrypt` / `crypto_secretbox_easy` with explicit nonces, so a small Node script can produce them without touching app code).

---

## 11. `docs/SECURITY.md` drift (do not port from the doc)

- **Key hierarchy** (`docs/SECURITY.md:71-97`): describes RMK → UKEK → Device Key → DEK with "multi-wrap set" per device. Code has **account key → per-item DEK** only (notes, prompts, attachments); vault fields have **no DEK**; links are **not encrypted**. No UKEK, no device data key, no per-device wraps.
- **Data format** (`docs/SECURITY.md:101-130`): shows `{version:2, cipher, nonceB64, itemKeyWraps[{deviceId, alg:"XChaCha20-Poly1305", wrappedKeyB64}], ciphertextB64, authTagB64, meta}`. Real format: §6.1 (`wrappedDek` string, per-field `{version:"v2", ciphertext, nonce}`, tag inside ciphertext, no `authTagB64`).
- DEK wrap algorithm: doc implies XChaCha20-Poly1305; code uses **XSalsa20-Poly1305 secretbox** (`C/encryption.ts:303-304`).
- "DEK per item (note, vault item, prompt, link)" (`:94`) — false for vault and link.
- The Argon2id table and `mmauth01` description (`:315-327`) match code.
- `device-identity.ts:18-20` comment says "login posts the password to the server" — stale; login sends authHash only.

---

## 12. Open questions / risks

1. **Lone surrogates across the Kotlin↔Rust boundary (correctness, security).** JS rejects passwords with lone surrogates before hashing (`C/authHash.ts:139-147, 227-229`). Kotlin `String` can hold them, and the usual UniFFI/JNI conversion to UTF-8 silently replaces them (`?` or U+FFFD), producing a *different* authHash with no error. Rust cannot even represent them. Kotlin must validate (`Character.isSurrogate` pairing) before crossing, or pass UTF-16 code units to Rust.
2. **secretbox tag position in `crypto_secretbox`.** libsodium `_easy` is `tag ‖ ct`. Verify the RustCrypto crate's combined output with a libsodium-generated vector before shipping; a mismatch silently breaks every `wrappedDek` and the PIN wrap.
3. **Signing key trust is TOFU via the server.** On claim, the client checks the opened key against the `signingPublicKey` *the server returns* (`C/device-authorization-crypto.ts:55-72`). A malicious server can seal a key of its choosing to the new device's pk and return the matching signing pk; the new device cannot tell. The fingerprint protects the approver (it seals only to the shown pk), not the recipient. Inherent to the current design; Android inherits it.
4. **NFKC / Unicode version skew.** JS uses the engine's ICU tables; `unicode-normalization` has its own. Passwords containing code points whose NFKC mapping changed between Unicode versions would hash differently. Very rare; the vectors cover common scripts only. Consider pinning and testing against a broader corpus.
5. **Client KDF ceiling.** Clients accept only mKiB = 65536 and t ∈ {3, 4}; the server allows up to 262144 / 10. If the server default is ever raised, all current clients (and Android, if mirrored) lock users out. Mirror the client range and treat a change as a coordinated rollout.
6. **Note envelope round-tripping.** The website preserves unknown envelope fields on edit (`...existingNoteEnvelope`, `useNotes.ts:762-763`) and never checks envelope `version` on read. Rust should keep unknown fields and decide explicitly whether to accept `version != 2`. Shipped: every top-level field is kept as raw JSON in envelope order (`Vec<(String, Box<RawValue>)>`, private, with accessors), not `#[serde(flatten)]` into a map: `flatten` cannot carry `RawValue`, a `serde_json::Map` without `preserve_order` re-sorts keys, and derive rejects repeated keys that `JSON.parse` accepts. Raw ordered fields write a newer client's data back byte for byte; also handle `ocrText`, omit `None` fields, and keep inner `version` as the string `"v2"` vs envelope number `2`.
7. **Legacy plaintext reads.** Prompts (non-JSON `encryptedPromptText`, or plaintext `promptText` with no `encryptedPromptText`) and vault fields (non-envelope values) are shown as plaintext; notes without `encryptedContent` are hidden. Android must reproduce these rules exactly, including "looks encrypted but fails" → keep stored bytes and write them back unchanged (vault).
8. **TextDecoder BOM stripping.** libsodium-wrappers `to_string` (TextDecoder, `fatal: true`) drops a leading U+FEFF; `String::from_utf8` keeps it. Cosmetic, but a round-trip edit on Android would re-add a BOM the web never shows.
9. **Mobile deviceId format, deviceType and identity storage** are undecided. Server accepts any 1..128-char id and `deviceType: "mobile"`. Suggest `android-<uuid>`, identity `pk‖sk` in Keystore-wrapped storage, and re-enrollment like the website (the extension skips it).
10. **First-device and approve-others on Android** (initialize, `/pending`, approve) are not needed for M1 receive-only, but if Android can be the only device, it needs §2.2; approving others needs exact `toISOString()` timestamps and the 80-byte sealed-blob hash.
11. **Attachments in notes.** If M1 renders note images, media AAD (`filename\0mimeType[\0algorithm]`) and the gzip algorithm must be implemented; otherwise placeholders.
12. **Vault page fallback key.** `Vault.tsx:380-384` calls the unscoped `loadOrCreateDeviceKey()` if the singleton has no key, which could mint a non-account key. Not a format issue for Android, but worth a separate website check (reported, not fixed).
13. **Link `encryptedNotes` schema mismatch** (`string` in routes vs `string[]` in model). Unused by clients; ignore in M1, report separately.
14. **No fixed-nonce vectors exist** for XChaCha, secretbox, sealed box or the fingerprint; generating and committing them (§10) should precede the Rust port.
