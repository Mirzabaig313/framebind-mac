# Memento client protocol inventory (for `memento-core`, Android M1)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `framebind/docs/decisions.md` ([D-OSS-14](../../../framebind/docs/decisions.md#d-oss-14)) for the mapping.

Date: 2026-11-09. Read-only research against the working tree on branch `redesign`.
Code wins over `docs/API_REFERENCE.md`; every difference found is listed in §9.

All paths below are relative to the repo root. Backend paths start at `backend/src/`.

---

## 0. Transport basics (applies to every endpoint)

| Item | Value | Source |
| --- | --- | --- |
| Base URL (prod) | `https://api.mementosite.me` (extension: `API_BASE`), all REST under `/api/...` | `browser-extension/lib/api.ts:33-38` |
| Router | Hono, `strict: false` (trailing slash ignored), case-insensitive | `platform/http/app.ts:111` |
| Content type | requests `application/json`; responses `application/json; charset=utf-8` | `platform/http/app.ts:126-131` |
| CORS | only matters for browsers; a native client sends no `Origin`, which every check accepts | `platform/http/app.ts:114-122`, `modules/identity/auth/refreshCookie.ts:58-62` |
| JSON body limit | 100 KB globally; **5 MB** under `/api/notes`, `/api/vault`, `/api/links`, `/api/ai-prompts` (after auth) | `honoApp.ts:67-79`, `platform/http/body.ts:13-16` |
| Body errors | `413 {"error":"request entity too large"}`, `408 {"error":"request timeout"}` (60 s to send a JSON body), `400 {"error":"<parse msg>"}` | `platform/http/body.ts:41,64,150` |
| Key sanitising | any body key starting with `$` or containing `.` is **silently removed** at any depth (fail-closed 400 if it can't be cleaned) | `platform/http/body.ts:286-307` |
| ETag | every 2xx JSON `GET` gets a weak `ETag`; sending `If-None-Match` yields `304` with no body. Optional for the client | `platform/http/app.ts:23-86` |
| 404 for unknown route | `404 {"error":"Route not found","path":"/api/..."}` | `platform/http/errors.ts:170-181` |
| Health | `GET /health` → `200 {"status":"OK","timestamp","service":"Memento Backend"}` (no `/api` prefix) | `platform/http/app.ts:135-145` |

### 0.1 Headers a client sends

| Header | When | Notes |
| --- | --- | --- |
| `Authorization: Bearer <accessToken>` | every authenticated request | parsed as `header.split(' ')[1]` (`modules/identity/auth/auth.middleware.ts:57-61`) |
| `Content-Type: application/json` | requests with a body | |
| `Idempotency-Key: <≤200 chars>` | creates that may be retried (see §6) | `platform/http/idempotency.ts:24-34` |
| `X-Refresh-Transport: cookie` | **never** for mobile. Opting in moves the refresh token into an HttpOnly cookie and out of the JSON body (website only) | `modules/identity/auth/refreshCookie.ts:1-25,52-55,141-159` |
| `X-Device-ID` | website/desktop send it on every request; the backend reads it **only** on the client audit-events route as a hint (`modules/audit/audit.routes.ts:52`). The authoritative device id is the `deviceId` claim in the access token | `website/src/shared/lib/api/api-client.ts:234-235` |
| `User-Agent` | non-web website builds send `Memento/<platform>/<version>`; stored in device metadata only. No client-version header exists or is checked | `website/src/shared/lib/api/api-client.ts:153-157,250-253` |

There is **no** device-id header requirement, **no** client-version header and **no** API version header.

### 0.2 Error response shapes (code wins; they are not uniform)

| Shape | Where |
| --- | --- |
| `{"error": "<English sentence>"}` | most routes; central handler (`platform/http/errors.ts:85-124`); in production 500s say `"Internal server error"` |
| `{"error": "...", "code": "<CODE>"}` | routes with machine codes (table below) |
| `{"error": "Validation failed", "details": [{type:"field", msg, path, location, value?}]}` (400) | every `validate(...)` (`platform/validation/rules.ts:887-899`). `value` is omitted for credential fields |
| `{"success": false, "error": "...", "timestamp": "..."}` | folders and tags routes (`modules/notes/folders.routes.ts`, `modules/notes/tags.routes.ts`) |
| `{"error": "...", "retryAfter": <s>}` (429) | login and prelogin limiters |
| plain **text/html** string body (429) | `registrationRateLimiter` and `apiRateLimiter` (`platform/middleware/rateLimiter.middleware.ts:92-112`, `platform/http/limiter.ts:59-70`) |

Error `code`s a client should act on (all found in code):

| Code | Status | Meaning / client action | Source |
| --- | --- | --- | --- |
| `DEVICE_APPROVAL_REQUIRED` | 403 | data route refused: this device isn't approved → run the approval flow (§3) | `modules/identity/auth/auth.middleware.ts:168-180` |
| *(message)* `Email verification required` | 403 | account email unverified (no code) | `auth.middleware.ts:132,163` |
| *(message)* `Access token required` / `Token expired` / `Invalid token` / `Invalid token - user not found` | 401 | refresh once and retry | `auth.middleware.ts:60,81,84,90` |
| *(message)* `Token revoked` | 401 | session revoked (logout-all, password change, device revoke) → wipe and sign out; the extension does exactly this | `auth.middleware.ts:100`, `browser-extension/lib/api.ts:39,322-334` |
| `SESSION_CHANGED` | 409 | login raced a revocation → sign in again | `modules/identity/auth/auth.routes.ts:680-682` |
| `PLAINTEXT_PASSWORD_REFUSED` | 400 | a `password`/`currentPassword`/`newPassword` key was sent | `modules/identity/auth/authCredential.validation.ts:13-49` |
| `PASSWORD_SERVICE_BUSY` | 503 + `Retry-After` | hash queue full → retry after delay; not a failed attempt | `authCredential.validation.ts:69-89` |
| `IDEMPOTENCY_IN_PROGRESS` | 409 | same key still running → retry later with same key | `platform/http/idempotency.ts:65-73` |
| *(message)* `Idempotency-Key was already used for a different request` | 422 | key reused for another method/path | `platform/http/idempotency.ts:53-58` |
| `DEVICE_IDENTITY_CHANGED` | 409 | approved device presented a new public key → needs re-enroll or a new deviceId | `modules/identity/devices/deviceAuthorization.routes.ts:804-814` |
| `DEVICE_REQUEST_PENDING` | 409 | another session already holds this deviceId's pending request | `deviceAuthorization.routes.ts:869-878` |
| *(message)* `Account key is not active` | 409 | account has no active account key (first device must initialize) | `deviceAuthorization.routes.ts:786-792` |
| `RESET_EXECUTING` | 500 | encryption reset finishing → retry shortly | `deviceAuthorization.routes.ts:192-201` |
| `REAUTH_GUESS_CAP` | 429 | account-wide wrong re-auth guesses (kdf-upgrade etc.) | `platform/middleware/reauthGuessCap.middleware.ts` |
| *(field)* `existingId` | 400 | link create: URL already saved, id of the existing link | `modules/links/links.routes.ts:290-299` |

---

## 1. Sign-in

Router `modules/identity/auth/auth.routes.ts`, mounted at `/api/auth` **without** the `verified()` gate (`honoApp.ts:138`).

### 1.1 Credential derivation (client side, for context)

`stretched = Argon2id(NFKC(password) UTF-8, salt, kdf)` (32 B, stays on device); `authHash = crypto_kdf_derive_from_key(32, 1, "mmauth01", stretched)`, sent as base64url **without padding** (43 chars). `website/src/shared/lib/crypto/authHash.ts:5-6,217-240`. Server accepts `kdf = {alg:"argon2id13", mKiB 65536..262144, t 3..10, p:1}`, no other keys (`modules/identity/auth/authCredential.ts:9-20,55-74`). Clients must refuse a prelogin answer below the floor (`browser-extension/lib/sign-in.ts` → `authHashFromPrelogin`).

### 1.2 `POST /api/auth/prelogin`

- Auth: none. Limiter `preloginRateLimiter`: 30 per 15 min per client IP (IPv6 /56), every call counts; 429 `{"error":"Too many requests, please try again later","retryAfter":N}` + `Retry-After` (`platform/middleware/rateLimiter.middleware.ts:73-89`).
- Body: `email` string, valid email, normalised (`auth.routes.ts:615-625`). Plaintext password keys → 400.
- 200 (always same shape; unknown and OAuth-only emails get a stable fake salt): `{"kdf":{"alg":"argon2id13","mKiB":65536,"t":3,"p":1},"salt":"<std base64 16 B, 24 chars with ==>","v":1}`; header `Cache-Control: no-store` (`AuthenticationManager.ts:1141-1170`).

### 1.3 `POST /api/auth/login` (password + optional TOTP)

- Auth: none. Limiter `loginRateLimiter`: **5 per 15 min per IP+path, no refunds** (successes and the 2FA step each spend a token); 429 `{"error":"Too many login attempts, please try again later","retryAfter":N}` + `Retry-After` (`rateLimiter.middleware.ts:58-71`).
- Body (`auth.routes.ts:628-642`):

| Field | Rule |
| --- | --- |
| `email` | email, normalised |
| `authHash` | base64url (no pad) of exactly 32 bytes |
| `deviceId` | string, length ≥ 1 (no max here, but device-authorization routes cap at 128, so keep ≤128; `[A-Za-z0-9._:-]` is safest — OAuth state allows only that, `oauthState.ts:49`) |
| `deviceName` | string, length ≥ 1 |
| `deviceType` | one of `desktop` `mobile` `web` `extension` → Android sends `mobile` |
| `twoFactorCode` | optional string, 6..9 chars (6-digit TOTP or backup code `XXXX-XXXX`) |

- Responses:
  - 200 two-factor needed: `{"requiresTwoFactor":true,"message":"Two-factor authentication required"}` — no tokens. Re-send the **same** body plus `twoFactorCode`. The extension keeps the authHash in memory ≤5 min for this step (`browser-extension/lib/sign-in.ts:1-12`).
  - 200 success (`auth.routes.ts:686-704`):
    ```json
    {"message":"Login successful","accessToken":"<JWT>","refreshToken":"<JWT>","expiresIn":900,
     "user":{"id":"…","email":"…","preferences":{…},"devices":[…],"twoFactorEnabled":true,"isVerified":true,"lastLogin":"…"},
     "kdfUpgrade":true}
    ```
    `refreshToken` is present because mobile does not send `X-Refresh-Transport: cookie`. `kdfUpgrade` appears only when true → call `POST /api/auth/kdf-upgrade` (§1.6). `expiresIn` is seconds (access TTL 15 min; refresh TTL 30 days, `modules/identity/auth/tokens.ts:31-32`).
  - 401 `{"error":"Invalid credentials"}` (wrong email/hash, unknown user, locked from unfamiliar network); 401 `{"error":"Invalid two-factor authentication code"}`; 401 `{"error":"Email not verified. Please check your inbox for the verification link."}` (server re-sends the email) — `AuthenticationManager.ts:585-790`. **All 401, distinguish by message only.**
  - 409 `SESSION_CHANGED`; 503 `PASSWORD_SERVICE_BUSY` + `Retry-After`; 400 validation / `PLAINTEXT_PASSWORD_REFUSED`.
- Side effects: records the device in `user.devices`, emails a new-device alert on first sign-in from that deviceId (`AuthenticationManager.ts:806-843`).

Example:
```http
POST /api/auth/login
Content-Type: application/json

{"email":"a@example.com","authHash":"q1…43chars","deviceId":"android-3f2c…","deviceName":"Pixel 9 · Android","deviceType":"mobile"}
→ 200 {"requiresTwoFactor":true,"message":"Two-factor authentication required"}
POST /api/auth/login  (same body + "twoFactorCode":"123456")
→ 200 {"message":"Login successful","accessToken":"eyJ…","refreshToken":"eyJ…","expiresIn":900,"user":{…}}
```

### 1.4 `POST /api/auth/refresh` (refresh token in body)

- Auth: none (no bearer). **No rate limiter.** (`auth.routes.ts:714-780`)
- Body: `{"refreshToken":"<JWT>"}` (non-empty string). Missing → 400 `{"error":"Validation failed","details":[{"type":"field","msg":"Refresh token is required","path":"refreshToken","location":"body"}]}`.
- 200: `{"message":"Token refreshed successfully","accessToken","refreshToken","expiresIn":900}`. The refresh token **rotates on every use**; persist the new one before using the access token.
- 401 `{"error":"Invalid refresh token"}` → session over, wipe. 503 `{"error":"Service temporarily unavailable"}` → infra failure, **keep** the token and retry (`auth.routes.ts:765-779`).
- Replay rule: re-using a consumed refresh token within **30 s** returns a fresh pair (benign concurrent refresh); after 30 s it revokes the whole device family (`AuthenticationManager.ts:198-290`). The core must single-flight refresh (both clients do: `browser-extension/lib/api.ts:338-345`, `website/.../api-client.ts:347-366`).
- **Note (2026-12-11), `memento-core`'s one retry inside the grace** (milestone 2.5 part F, decision 9 (a); `mobile/crates/memento-core/src/api/client/refresh.rs`): when a refresh gets no answer (`NetworkError::Connect`, `Io` or `Timeout`), the client sends the same refresh token once more, at once, if less than 20 s (`REFRESH_RETRY_WINDOW`) has passed since the first send on the client's clock; the retry's result is the answer, whatever it is. 20 s leaves 10 s, the connect timeout, for the retry to reach the server inside the 30 s grace (`REFRESH_REUSE_GRACE_MS`). The retry runs inside the single-flight refresh, so callers that waited share its result. A status answer is never retried: a 503 is returned as `ApiError::ServiceBusy` and the token is kept, and a 401 `Invalid refresh token` ends the session. `Cancelled`, `Tls` and `TooLarge` are not retried, nor is a first send that ran into the 30 s whole-request deadline.

### 1.5 `POST /api/auth/logout`, `POST /api/auth/logout-all`

- Auth: **Bearer access token required** in body-transport mode (the cookie-only path `cookieLogout` is skipped without `X-Refresh-Transport: cookie`; `auth.routes.ts:787-833`). With an expired access token, refresh first, then log out.
- Body: none. 200 `{"message":"Logout successful"}` / `{"message":"Logged out from all devices successfully"}`. Revokes the device's tokens (device `tokenVersion` bump) and closes its sockets (`modules/identity/auth/socketSessions.ts:20-38`).

### 1.6 Other sign-in-adjacent routes a client uses

| Route | Auth | Body / result | Source |
| --- | --- | --- | --- |
| `POST /api/auth/kdf-upgrade` | Bearer + `reauthGuessCap` + 5/h/user (every call counts) | `{authHash,newAuthHash,newAuthSalt,newAuthKdf}`; 403 wrong authHash, 409 `KDF_UPGRADE_NOT_NEEDED`, 400 `SALT_REUSED`/`KDF_LOWER` | `auth.routes.ts:996-1075`, `rateLimiter.middleware.ts:271-281` |
| `GET /api/auth/profile` | Bearer | `{user:{hasPassword,id,email,preferences,devices,twoFactorEnabled,isVerified,lastLogin,createdAt,updatedAt,providers}}` | `auth.routes.ts:876-908` |
| `GET /api/auth/validate-session` | Bearer | `{message,valid:true}` or 401 | `auth.routes.ts:1078-1097` |
| `POST /api/auth/register` | none, 20/h/IP (text body on 429) | `{email,authHash,authSalt,authKdf,deviceId,deviceName,deviceType}` → 201 `{message,email,userId}`, **no tokens** (email must be verified first) | `auth.routes.ts:547-606` |
| Google sign-in `GET /api/auth/google?client=…` | — | only `web`, `desktop` (deep link `memento://`) and `extension` targets exist; **no mobile target** | `auth.routes.ts:90-93,155-460` |

---

## 2. Authorization model on data routes

Mount order (`honoApp.ts:135-232`): `/api/notes`, `/api/vault`, `/api/links`, `/api/ai-prompts` = `verified()` + 5 MB body + sanitize; `/api/folders`, `/api/tags`, `/api/search` = `verified()`; `/api/devices/authorization` = `authMiddleware` + `requireVerified` (**no** device gate); `/api/auth`, `/api/devices` = per-route auth.

`verified()` (`modules/identity/auth/auth.middleware.ts:148-182`), in order:
1. Bearer token valid, user exists, not revoked (`tokenRevocationReason`: user `tv`, device `dtv`, device active) → else 401.
2. `isVerified === false` → 403 `{"error":"Email verification required"}`.
3. If `user.accountKey.state === 'active'` and the token's `deviceId` has no `DeviceKey` row `{authorizationStatus:'approved', accountKeyVersion:1, isActive:true, revokedAt absent}` → **403 `{"error":"This device is waiting for approval","code":"DEVICE_APPROVAL_REQUIRED"}`**. Approvals are cached 30 s per process; refusals never are (`modules/identity/devices/deviceApproval.ts:1-57`).

Accounts without an active account key (new or legacy) pass step 3; but the socket (§5) still requires an approved device.

Every data query is filtered by `userId` from the token (ownership); ids not owned answer 404 as "not found".

---

## 3. Device registration and new-device approval

Router `modules/identity/devices/deviceAuthorization.routes.ts`, mounted at `/api/devices/authorization` (auth + verified email, **not** device-gated). No rate limiters on these core routes. Protocol constants: `ACCOUNT_KEY_VERSION = 1`, `AUTHORIZATION_TTL_MS = 15 min` (`deviceAuthorizationProtocol.routes.ts:6-7`). All key material is **canonical base64url without padding** (re-encoding must round-trip; `deviceAuthorizationProtocol.routes.ts:16-57`).

There is no separate "register device" step: the login's `deviceId` is the device. (`POST /api/devices/register` exists but no client uses it — legacy key-sync path, `modules/identity/devices/devices.routes.ts:26-130`.)

### 3.1 Flow (what the website and extension do)

1. Sign in (§1.3) with a stable `deviceId` (extension `ext-<uuid>` in `storage.local`, `browser-extension/lib/device-id.ts:4-11`; website `web-<uuid>`).
2. `GET /account-key` → `state`:
   - `active` → step 3.
   - `uninitialized` → this is the first device: generate the 32-byte account key and call `POST /account-key/initialize` (§3.3). (`website/src/features/account/services/account-key-bootstrap.ts:450-478`)
   - `legacy_unknown` → legacy adopt / reset flows (out of scope for M1; see risks).
3. `GET /status/:deviceId`:
   - `approved` **with** `sealedAccountKey` → open it with the device's X25519 private key (`crypto_box_seal_open`), check `signingPublicKey(accountKey) === signingPublicKey` from the response and from `GET /account-key`, then hold the key (`website/src/shared/lib/crypto/device-authorization-crypto.ts:55-72`).
   - `approved` without `sealedAccountKey` (grant expired) → `POST /request` with `forceReissue:true`.
   - `pending` → poll (extension: every 3 s with popup open, 1-minute alarm otherwise; `browser-extension/lib/device.ts:9-11,268-274`).
   - `rejected` → wipe and sign out.
   - `unknown` → `POST /request`.
4. Another approved device lists `GET /pending`, shows the fingerprint of the requester's public key, seals the account key to it and calls `POST /:deviceId/approve`.

### 3.2 Endpoints

**`GET /api/devices/authorization/account-key`** (`:166-237`)
- 200 one of: `{"state":"active","version":1,"signingPublicKey":"<b64url 32B>"}` · `{"state":"uninitialized","retiredSigningPublicKeys?":[…]}` · `{"state":"legacy_unknown","canAdopt":bool,"legacyProof":{noteId,legacyProofHash,encryptedContent}|null}`.
- 500 `RESET_EXECUTING`; 404 user not found.

**`POST /api/devices/authorization/request`** (`:759-985`)
- Body: `deviceId` string 1..128 (**must equal the token's deviceId**, else 403 `Device identity does not match`), `deviceName` 1..100 trimmed, `deviceType` ∈ desktop/mobile/web/extension, `publicKey` b64url of exactly 32 bytes (X25519), `platform` optional ≤100, `forceReissue` optional boolean.
- 202 `{"status":"pending","deviceId","requestId":"<uuid v4>","accountKeyVersion":1,"expiresAt":"<ISO>"}` (idempotent while a matching request is live).
- 200 `{"status":"approved","deviceId","accountKeyVersion":1,"signingPublicKey"}` (already approved, same key, no `forceReissue`).
- 409 `Account key is not active` · 403 `This device has been revoked` · 409 `DEVICE_IDENTITY_CHANGED` · 409 `DEVICE_REQUEST_PENDING` · 409 `Device request changed; retry` · 429 `{"error":"Too many pending device requests"}` (10 live per user, no Retry-After) · 400 `{"error":"Could not register this device"}` for a non-canonical key.

**`GET /api/devices/authorization/status/:deviceId`** (`:1226-1302`)
- `:deviceId` 1..128; if it is not the token's deviceId → `200 {"status":"unknown"}`.
- 200 `{"status":"pending"|"rejected"|"unknown","accountKeyVersion":1,"signingPublicKey"}` or `{"status":"approved","sealedAccountKey?":"<b64url 80 B>","accountKeyVersion":1,"signingPublicKey"}`. `sealedAccountKey` is present only while `grantExpiresAt > now` (≤15 min after approval).

**`GET /api/devices/authorization/pending`** (`:988-1015`) — caller must itself be an approved device (else 403 `Authorized device required`). 200 `{"devices":[{deviceId,deviceName,deviceType,requestId,accountKeyVersion,publicKey,platform,requestedAt,expiresAt,ipAddress}]}` (≤10, newest first).

**`POST /api/devices/authorization/:deviceId/approve`** (`:1017-1168`) — needed only if Android approves other devices.
- Body: `requestId` uuid v4, `publicKey` (b64url 32 B, the requester's), `accountKeyVersion` === 1, `sealedAccountKey` (b64url, exactly 80 B = `crypto_box_seal` of the 32-byte key), `issuedAt`/`expiresAt` (exact `Date.toISOString()` strings, issued ≤ now < expires, span ≤ 15 min), `signature` (b64url 64 B Ed25519 by the account signing key over the canonical message).
- Canonical message (`deviceAuthorizationProtocol.routes.ts:297-320`): `JSON.stringify(["memento.account-key",1,"device-approval",userId,accountKeyVersion,requestId,deviceId,publicKey,b64url(BLAKE2b-256(sealedBytes)),issuedAt,expiresAt])`.
- 200 `{"status":"approved","deviceId","accountKeyVersion":1}`; 403 self-approval / not authorized / bad signature; 409 stale request; 400 bad lifetime or encoding.

**`POST /api/devices/authorization/:deviceId/reject`** (`:1170-1224`) — body `{requestId}`; 200 `{"status":"rejected","deviceId"}`; 404 `No such pending device`.

**`POST /api/devices/authorization/account-key/initialize`** (`:430-563`) — first device only. Body `signingPublicKey` (b64url 32 B), `deviceId` (= token's, 1..128), `publicKey` (b64url 32 B), `signature` over `JSON.stringify(["memento.account-key",1,"initialize",userId,1,signingPublicKey,deviceId,publicKey])` (`deviceAuthorizationProtocol.routes.ts:59-75`). 200 `{"state":"active","version":1,"signingPublicKey"}`; 403 `Invalid account key proof`.

Other account-key routes mounted under the same prefix (recovery, recovery-options, enroll, passkey, kit, escrow, reset; `deviceAuthorization.routes.ts:1304-1310`) are out of M1 scope.

Example:
```http
POST /api/devices/authorization/request
Authorization: Bearer eyJ…
{"deviceId":"android-3f2c…","deviceName":"Pixel 9","deviceType":"mobile","publicKey":"Xk…43chars","platform":"Android 15"}
→ 202 {"status":"pending","deviceId":"android-3f2c…","requestId":"8b0e…","accountKeyVersion":1,"expiresAt":"2026-11-09T10:15:00.000Z"}
GET /api/devices/authorization/status/android-3f2c…
→ 200 {"status":"approved","sealedAccountKey":"…107chars","accountKeyVersion":1,"signingPublicKey":"…"}
```

---

## 4. Content CRUD

Common rules for notes, vault, prompts, links (all `verified()`-gated, 5 MB body):

- **No per-route rate limiter** on list/get/create/update/delete of these four. (Only `/api/links/:id/image` has `linkImageRateLimiter`, 120 burst / 600 per 15 min / user.)
- Pagination: `limit` and `skip` query params, each must appear **once** (`?limit=1&limit=2` → 400), `limit` integer 1..max, `skip` integer ≥0 (`platform/validation/pageQuery.ts:9-21`). Out-of-range values that slip past validation fall back to the default (`platform/http/pageQuery.ts:17-30`).
- List response: `{"<collection>":[…],"pagination":{"total","limit","skip","hasMore"}}`. Sort is `sortBy` (default `updatedAt`) + `sortOrder` (default `desc`), with `_id` as tiebreaker so `skip` pages are stable.
- `ids` query (notes, prompts, links only — **not vault**): one comma-separated list of 1..100 24-hex ObjectIds; foreign ids are silently omitted. Used to fetch exactly the items a `sync_update` names (`platform/validation/pageQuery.ts:23-40`).
- Ownership: every query filters by token `userId`; foreign or missing id → 404 `{"error":"<Thing> not found"}`. Malformed id → 400 validation.
- `folderId` must name a folder the user owns, else 404 `{"error":"Folder not found"}` (`modules/notes/folderOwnership.ts:59`). `null` on update means "no folder".
- Creates take `Idempotency-Key` (§6). Updates/deletes do not (they are naturally idempotent apart from the version counter).
- `GET /:id` on vault, prompts and links **writes** (usage/access counters) → triggers a change-stream `sync_update` to every device (same `updatedAt`, so clients treat it as an echo). Prefer the list route with `ids=` for reads.
- All responses return whole Mongoose documents: `_id`, `userId`, plaintext fields, ciphertext fields, `metadata`, `createdAt`, `updatedAt`, `__v`.

### 4.1 Notes — `/api/notes` (`modules/notes/notes.routes.ts`)

| Method + path | Body / query | Response | Line |
| --- | --- | --- | --- |
| `GET /` | `folderId?` (ObjectId), `tags?` (comma list, `$in`), `search?` ($text over plaintext), `limit` 1..**1000** (default 20), `skip`, `ids?`, `sortBy` ∈ createdAt/updatedAt/title, `sortOrder` | `{notes:[…],pagination}` | 32-111 |
| `GET /:id` | — | `{note}`; audit `note_accessed` | 113-148 |
| `POST /` | `title` string 1..200 (trimmed, **plaintext**); `encryptedContent` string ≥1 (**ciphertext**, JSON envelope); `folderId?`; `tags?` string[] each ≤50; `outgoingLinkIds?` ObjectId[]; `attachmentIds?` ObjectId[] ≤500; **`deviceId` required** string ≥1. Idempotency. | 201 `{message:"Note created successfully",note}` | 150-251 |
| `PUT /:id` | all optional: `title`, `encryptedContent`, `folderId` (nullable), `tags`, `outgoingLinkIds`, `attachmentIds` (omit = "unknown", never send `[]` unless the note truly has none — `[]` releases every attachment); **`deviceId` required** | 200 `{message:"Note updated successfully",note}`; server sets `metadata.version += 1`, `metadata.lastModified`, `metadata.deviceId`, `updatedAt` | 253-367 |
| `DELETE /:id` | — | 200 `{message:"Note deleted successfully"}`; emits delete `sync_update` | 369-421 |
| `POST /bulk` | `operation` ∈ delete/move/tag, `noteIds` ObjectId[] (no max), `folderId?` (nullable, move), `tags?` (tag), `deviceId` | 200 `{message:"Bulk <op> completed successfully"}`; 400 if any id isn't the user's | 423-541 |
| `GET /search/text` | `q` ≥1, `limit` 1..100 | `{notes,query,pagination}` | 543-596 |

Note envelope inside `encryptedContent` (website/extension parity, `browser-extension/lib/notes.ts:24-33`): `{"version":2,"wrappedDek":"…:…","title":{EncryptionResult},"content":{EncryptionResult},"folderId?","tags":[…],"createdAt","updatedAt"}`. The server only checks it is a non-empty string (legacy-adopt reads `version===2`, `wrappedDek` containing `:`, and `title/content.{ciphertext,nonce}`; `deviceAuthorizationProtocol.routes.ts:351-374`).

Plaintext top-level `title` is required non-empty: clients send the real title (≤200 code points) or `"Untitled"`; on update the website sends `title` only on a rename (`website/src/features/notes/hooks/useNotes.ts:846-850`).

Example:
```http
POST /api/notes
Authorization: Bearer eyJ…
Idempotency-Key: 6a1f…
{"title":"Groceries","encryptedContent":"{\"version\":2,\"wrappedDek\":\"…\",…}","tags":["home"],"deviceId":"android-3f2c…","outgoingLinkIds":[],"attachmentIds":[]}
→ 201 {"message":"Note created successfully","note":{"_id":"6730…","userId":"…","title":"Groceries","encryptedContent":"…","tags":["home"],"outgoingLinkIds":[],"attachments":[],"metadata":{"wordCount":0,"version":1,"lastModified":"…","deviceId":"android-3f2c…","syncStatus":"synced"},"createdAt":"…","updatedAt":"…","__v":0}}
```

### 4.2 Vault items — `/api/vault` (`modules/vault/vault.routes.ts`)

| Method + path | Body / query | Response | Line |
| --- | --- | --- | --- |
| `GET /` | `type?`, `folderId?`, `tags?`, `search?`, `limit` 1..**100**, `skip`, `sortBy` ∈ createdAt/updatedAt/name/type, `sortOrder`. **No `ids`** | `{vaultItems:[…],pagination}` | 18-99 |
| `GET /:id` | — | `{vaultItem}`; increments `metadata.usageCount` (a write) | 101-139 |
| `POST /` | `type` 1..50 (plaintext); `name` 1..200 (plaintext); `fields` array of `{name 1..100 (plaintext), encryptedValue ≥1 (ciphertext), fieldType ∈ text/password/email/url/number/date/boolean, masked bool}`; `folderId?`; `tags?` ≤50 each; `expirationDate?` ISO8601; `isFavorite?`. **No `deviceId`.** Idempotency. | 201 `{message:"Vault item created successfully",vaultItem}` | 141-238 |
| `PUT /:id` | body must be an object; same fields all optional (`folderId` nullable) | 200 `{message:"Vault item updated successfully",vaultItem}`; sets `updatedAt` only — **no version field at all** | 240-358 |
| `DELETE /:id` | — | 200 `{message:"Vault item deleted successfully"}` | 360-404 |

Website quirk to copy: an empty field value is sent as the single-space placeholder `" "` because the server needs length ≥1 (`website/src/features/vault/lib/vaultItemConvert.ts:7-9`). `encryptedValue` is a JSON string `{version, ciphertext, nonce, …}` (`website/src/features/vault/lib/vaultFieldCrypto.ts:24-31`); some very old items may still hold plaintext values.

### 4.3 AI prompts — `/api/ai-prompts` (`modules/prompts/aiPrompts.routes.ts`)

| Method + path | Body / query | Response | Line |
| --- | --- | --- | --- |
| `GET /` | `category?`, `aiTool?`, `useCase?`, `folderId?`, `tags?`, `isFavorite?`, `search?`, `limit` 1..100, `skip`, `ids?`, `sortBy` ∈ createdAt/updatedAt/title/usageCount/lastUsed, `sortOrder` | `{aiPrompts:[…],pagination}` | 28-133 |
| `GET /:id` | — | `{aiPrompt}`; increments usage | 135-173 |
| `POST /` | `title` 1..200; `description?` ≤500; `encryptedPromptText` ≥1 (ciphertext); `category?`; `aiTool?` ≤50; `useCase?` ≤50; `tags?`; `folderId?`; `isFavorite?`; `variables?` array of `{name 1..50, description ≤200, defaultValue ≤500, required bool, type ∈ text/number/boolean/select, options[]}`; **`deviceId` required**. Idempotency. | 201 `{message:"AI prompt created successfully",aiPrompt}` | 175-298 |
| `PUT /:id` | same, all optional (`variables` unvalidated beyond array on update); `deviceId` required | 200 `{message:"AI prompt updated successfully",aiPrompt}`; `metadata.version += 1` | 300-421 |
| `PATCH /:id/favorite` | `isFavorite` bool, `deviceId` | 200 `{message,aiPrompt}` | 469-526 |
| `DELETE /:id` | — | 200 `{message:"AI prompt deleted successfully"}` | 423-467 |

Note: the prompt `metadata` sub-schema holds only `version`; `lastModified`/`deviceId` written by the route are dropped by Mongoose (`modules/prompts/AIPrompt.model.ts:43-51`). A legacy plaintext `promptText` field (default `""`) still exists on the model.

### 4.4 Links — `/api/links` (`modules/links/links.routes.ts`)

| Method + path | Body / query | Response | Line |
| --- | --- | --- | --- |
| `GET /` | `category?`, `platform?`, `folderId?`, `tags?`, `domain?`, `isFavorite?`, `search?`, `limit` 1..100, `skip`, `ids?`, `sortBy`, `sortOrder` | `{links:[…],pagination}` | 38-143 |
| `GET /:id` | — | `{link}`; increments `accessCount` | 192-230 |
| `POST /` | `url` with protocol, ≤2000 (plaintext); `title` 1..**300**; `description?` ≤1000 (plaintext); `encryptedNotes?` string (ciphertext; schema stores `[String]`); `category?`; `platform?` ≤50; `tags?`; `folderId?`; `isFavorite?`; **`metadata` object required with `domain` string ≥1 and `isSecure` bool**; `preview?` object (schema field is `String` — avoid sending); **`deviceId` required**. Idempotency. | 201 `{message:"Link created successfully",link}`; **400 `{"error":"Link with this URL already exists","existingId":"<id>"}`** for a duplicate URL | 232-400 |
| `PUT /:id` | same, optional; `metadata` merged into stored metadata | 200 `{message:"Link updated successfully",link}`; `metadata.version += 1`; 400 duplicate URL (no `existingId`) | 402-540 |
| `PATCH /:id/favorite` | `isFavorite`, `deviceId` | 200 `{message,link}` | 586-642 |
| `DELETE /:id` | — | 200 `{message:"Link deleted successfully"}` | 542-584 |
| `POST /bulk` | `linkIds` 1..100, `operation` ∈ delete/move/tag/favorite/unfavorite, `folderId?`, `tags?`, `deviceId` | 200 | 745-859 |

After a create the server fetches the URL in the background (SSRF-guarded metadata extraction) and updates `metadata.*` and `updatedAt` → a second `sync_update` shortly after the create (`links.routes.ts:345-386`).

### 4.5 Folders — `/api/folders` (`modules/notes/folders.routes.ts`) and tags — `/api/tags`

Folders (all bodies are `{success, …, timestamp}`):

| Method + path | Body | Response | Line |
| --- | --- | --- | --- |
| `GET /` | — (**unpaginated**, sorted by `path`) | `{success:true,data:{folders:[{_id,userId,name,parentId,path,level,color,…}]},timestamp}` | 92-113 |
| `GET /tree` | — | `{success,data:{folders:<tree>},timestamp}` | 16-37 |
| `POST /` | `name` 1..100 (plaintext), `parentId?` ObjectId, `color?` `#rgb`/`#rrggbb`. Idempotency. | 201 `{success,message,data:{folder},timestamp}`; 400 "already exists" | 214-271 |
| `PUT /:id` | `name?`, `parentId?` (null → top level), `color?` | 200 `{success,message,data:{folder},timestamp}`; 400 not found / exists | 273-335 |
| `DELETE /:id` | — | 200; contents of every type and child folders move to the parent (or root) — each moved item produces an update `sync_update` | 337-374, `FolderManager.ts:279-340` |

Items reference folders by `folderId` (string). The list routes call `.populate('folderId','name path')`, but the content schemas declare `folderId: String` without `ref`, so expect a plain id string (verify against a live response).

Tags: items carry `tags: string[]` (plaintext, ≤50 chars each). A separate `/api/tags` collection exists (`GET /` → `{success,data:[…],timestamp}`, unpaginated; `POST /` `{name 1..50, color?}` with idempotency) — `modules/notes/tags.routes.ts:20-140`. Clients can build the tag list from item tags; whether the Android app needs `/api/tags` is a product question.

### 4.6 Plaintext vs ciphertext (what the server sees)

| Item | Plaintext by design | Ciphertext (opaque to server) |
| --- | --- | --- |
| Note | `title` (≤200), `tags`, `folderId`, `outgoingLinkIds`, `attachmentIds`, timestamps | `encryptedContent` (envelope with encrypted title + content, wrapped DEK) |
| Vault item | `name`, `type`, `tags`, `isFavorite`, `expirationDate`, **each field's `name`, `fieldType`, `masked`** | `fields[].encryptedValue` |
| AI prompt | `title`, **`description`, `category`, `aiTool`, `useCase`, `variables` (names, defaults, options)**, `tags`, `isFavorite` | `encryptedPromptText` |
| Link | `url`, `title`, **`description`**, `category`, `platform`, `tags`, server-extracted `metadata.*` | `encryptedNotes` |
| Folder | `name`, `color`, hierarchy | — |

Bold entries are plaintext in practice but not named in `docs/SECURITY.md` "Plaintext Metadata" (which lists titles, tags, folder names, links, vault name/type/tags/isFavorite; `docs/SECURITY.md:133-137`).

---

## 5. Live sync (socket.io)

### 5.1 Connection

- Server: socket.io **4.8** on Bun via `@socket.io/bun-engine` 0.1.2 (Engine.IO protocol v4). Client libs: `socket.io-client ^4.8.4` (`backend/package.json:60,79`, `website/package.json:102`).
- URL: same origin as REST (`https://api.mementosite.me`), path **exactly `/socket.io/`** (Bun routes by `pathname === "/socket.io/"`, `httpServer.ts:60`, `socketServer.ts:20`). Default namespace `/`.
- Transports: websocket and polling. Website browser: `['websocket','polling']`; desktop: websocket only (`website/src/features/sync/services/socket-service.ts:122-131`).
- Engine settings: ping every 25 s, timeout 20 s, upgrade 10 s, max message 1 MB, connect timeout 45 s (`socketServer.ts:26-42`).
- **Auth handshake**: access token in the socket.io `auth` payload `{"token":"<accessToken>"}` (preferred) or `Authorization: Bearer` header on the handshake. **Query-string tokens are ignored** (`socketServer.ts:47-81`). The website also sends `auth.userId`, which is ignored.
- Accepted only if the token verifies, has `userId` and `deviceId`, the device has an **approved active `DeviceKey`** row (accountKeyVersion 1), and the session isn't revoked. Otherwise the namespace connect fails with `connect_error` message `"unauthorized"` (`socketServer.ts:100-106`). A device awaiting approval (or an account without an active account key) gets no live sync.
- On connect the server joins the socket to rooms `user-<userId>` and `device-<userId>-<deviceId>` itself; the client chooses nothing (`socketServer.ts:108-133`).
- The token is checked only at the handshake. A 15-minute access-token expiry does **not** drop a live socket; revocation (logout, logout-all, password change, device revoke) disconnects it server-side (`modules/identity/auth/socketSessions.ts:20-38`), which the client sees as `disconnect` reason `"io server disconnect"`.

### 5.2 Events the server emits that matter

Only one content event exists: **`sync_update`**, sent to `user-<userId>` (`modules/sync/changeStreams.ts:97-124`):

```json
{"collection":"notes","operation":"insert","entityId":"6730…","timestamp":"2026-11-09T10:00:00.000Z","updatedAt":"2026-11-09T10:00:00.000Z"}
```

| Field | Values |
| --- | --- |
| `collection` | `notes`, `folders`, `vaultitems`, `aiprompts`, `links`, `tags`, `templates`, `encryptedsavedsearches`, `sealedinboxitems` (`changeStreams.ts:51-63`) |
| `operation` | from MongoDB change streams: `insert`, `update`, `replace`; deletes come only from route-emitted events with `operation: "delete"` (`changeStreams.ts:231-276`) |
| `entityId` | ObjectId (serialised as string) |
| `timestamp` | server time of emit |
| `updatedAt` | ISO string, only when the changed document has a Date `updatedAt` (never on deletes) |

Payloads carry ids only, never content. The sender's own writes are echoed back to it too (no exclusion); compare `updatedAt` with the cached copy to skip the echo (`website/src/shared/lib/api/listPatches.ts:96-139`).

Delete coverage: single deletes for notes/folders/tags/vault/templates/prompts/links/saved searches/sealed inbox, plus `notes_bulk_delete` and `links_bulk_deleted` (one event per id). Bulk move/tag and folder-delete moves arrive as per-document `update` events from the change stream.

Other server events (key-sync module, `modules/identity/keys/keyRealtimeSync.ts`): `device-revoked` `{message,timestamp}` before a device's sockets are closed (`:255-261`); `sync-status`, `sync-error`, `key-sync-*`, `key-rotation-*`, `device-revocation-*`, `device-synced` respond to client requests the content clients don't send. **Never emitted** by the backend although the website listens: `sync_event`, `change_stream_event`, `sync_conflict`, `conflict_resolved`, `sync_progress`, `sync_complete`, `note_created`, `note_updated`, … (`socket-service.ts:216-276`). Route calls like `emitSyncEvent(userId,'note_created',…)` only log (`changeStreams.ts:251-276`).

Client → server events the website emits: `join-user-room` (harmless; re-checks approval, disconnects if no longer approved, `socketServer.ts:117-128`), `subscribe_to_change_streams`, `subscribe_to_entity_streams`, `unsubscribe_from_entity_streams` (no server handler — ignored). A mobile client needs to emit nothing.

### 5.3 What the clients do on events

- Website (`website/src/features/sync/services/sync-service.ts:313-360`): map `collection` → cache tag; `applyListChange` (`shared/lib/api/listPatches.ts:96-139`): `delete` → drop id from cached list; same `updatedAt` as cached → ignore (echo); otherwise batch ids for 250 ms and refetch them via `GET /api/<type>?ids=<≤100 ids>`, upsert returned items, and treat named-but-missing ids as deleted. Collections without a patcher (vault, folders, tags) → refetch the whole list. Sealed inbox items go to a feature handler.
- On socket (re)connect: replay the offline queue, then refresh cached lists (`sync-service.ts:191-233`).
- Reconnect: socket.io's own backoff (5 attempts, 1 s base, max 5 s web / 30 s desktop); on `"io server disconnect"` or a rejected handshake the website schedules its own exponential retry with a **fresh token** from a token provider (`socket-service.ts:118-131,152-203,280-305`). Desktop drops the socket after 60 s hidden and reconnects when visible.
- Extension: **no socket at all**; it only creates notes/links.
- There is **no delta / "changes since" endpoint and no tombstones** (searched `updatedSince`, `since`, `deletedAt` — none). Catch-up after offline is a full list walk; deletes that happened while disconnected are found only by diffing a full list. The website walks pages with `limit` 200 (notes) / 100 (prompts, links) and restarts once if `total` shifts (`website/src/shared/lib/api/walkAllPages.ts:36-80`).
- Change streams need a MongoDB replica set (Atlas). If they are down, creates/updates emit nothing; deletes still emit (route-driven).

Example:
```text
connect  https://api.mementosite.me  path=/socket.io/  auth={"token":"eyJ…"}
← sync_update {"collection":"links","operation":"update","entityId":"6731…","timestamp":"…","updatedAt":"…"}
→ GET /api/links?ids=6731…&limit=100
```

---

## 6. Idempotency

- Header `Idempotency-Key`, ≤200 chars (400 `Idempotency-Key is too long` above), per user (`platform/http/idempotency.ts:22-115`, `platform/middleware/idempotency.middleware.ts:18-19`).
- Routes with it: `POST /api/notes`, `POST /api/vault`, `POST /api/ai-prompts`, `POST /api/links`, `POST /api/folders`, `POST /api/tags` (plus saved searches and some others). **Not** on PUT, PATCH, DELETE or bulk routes.
- Semantics: fingerprint = `METHOD path`. First request claims; a 2xx JSON answer is stored and replayed with header `Idempotent-Replayed: true`; any non-2xx releases the key so the same key can retry. Concurrent duplicate → 409 `IDEMPOTENCY_IN_PROGRESS`; a pending claim older than 60 s is taken over. Same key on another path → 422. Records expire after 24 h (`IdempotencyRecord.model.ts:27`). If the store is down the request runs without idempotency.
- Clients: the website's offline queue generates one UUID per queued create and reuses it on every retry (`website/src/features/sync/services/offlineQueue.ts:13,189,455-467`); the extension passes one per capture and retries once on a transient error (`browser-extension/lib/notes.ts:113-124`, `lib/api.ts:78-91`).
- Website offline-queue status classification (good model for the core): 2xx success; 401 → auth; 404 on DELETE → success; 409 with `IDEMPOTENCY_IN_PROGRESS` → retry; 408/425/429/5xx → retry with backoff; 404 → fail "no longer exists"; 413 → fail "too large"; other → fail (`website/src/features/sync/services/offlineQueue.core.ts:56-78`).

---

## 7. Conflict handling

**There is none on the server.**

- Notes, prompts and links have `metadata.version`; the server increments it on every PUT/PATCH/bulk update and returns it, but **no request field, header or `If-Match` is read and no 409/412 conflict response exists** (searched `If-Match`, `expectedVersion`, `baseVersion`, `VERSION_CONFLICT`; only unrelated `INBOX_KEY_CONFLICT`). PUT is last-writer-wins on whole fields (`modules/notes/notes.routes.ts:304-316`, `aiPrompts.routes.ts:367-383`, `links.routes.ts:480-496`).
- Vault items have **no** version field at all; only `updatedAt` (`modules/vault/vault.routes.ts:313-321`, `VaultItem.model.ts:40-47`).
- Website: a `ConflictResolutionModal`, `useSyncConflicts` and a "newest / oldest / ask" preference exist, but they are fed only by the `sync_conflict` socket event, which the backend never emits (`website/src/app/App.tsx:71-97`, `features/sync/services/sync-service.ts:158-165`). In practice the website's offline queue coalesces local edits per entity and replays them; the last write to reach the server wins. Encrypted note envelopes carry their own `updatedAt`, but the server never compares it.

Implication for the core: implement LWW to match today's behaviour, and surface "remote changed since my base" locally (compare server `updatedAt`/`metadata.version` from the last fetch against a fresh `?ids=` fetch before a PUT) if the product wants to warn the user. A real server-side check would be a backend change (see §10).

---

## 8. Rate limits that touch the M1 flows

All limiters are in-memory token buckets per process; 429 always carries `Retry-After: <seconds>` (`platform/http/limiter.ts:59-70`, `platform/middleware/tokenBucketLimiter.middleware.ts:179-196`).

| Route | Bucket | Key | Counts | 429 body |
| --- | --- | --- | --- | --- |
| `POST /api/auth/prelogin` | 30 / 15 min | IP (/56) | every call | `{error,retryAfter}` |
| `POST /api/auth/login` | 5 / 15 min | IP + path | every call (no refund; 2FA = 2 calls) | `{error,retryAfter}` |
| `POST /api/auth/register` | 20 / h | IP | every call | text |
| `POST /api/auth/refresh`, `/logout` | none | — | — | — |
| `POST /api/auth/kdf-upgrade` | 5 / h + reauth guess cap | user | every call | `{error}` |
| `/api/devices/authorization/*` (request, status, approve) | none (only "10 pending per user" → 429 without Retry-After) | — | — | `{error}` |
| notes / vault / prompts / links / folders CRUD | none | — | — | — |
| `GET /api/links/:id/image` | 120 burst, 600 / 15 min | user | every call | `{error}` |

Account lock after repeated failures applies only to sign-ins from networks none of the user's devices used; it answers like a wrong password (401 `Invalid credentials`) (`AuthenticationManager.ts:617-644`).

---

## 9. Differences between `docs/API_REFERENCE.md` and the code

| Doc says | Code does |
| --- | --- |
| WebSocket at `wss://api.memento.app/socket.io/?token=<access_token>` (`API_REFERENCE.md:2261-2265`) | Host is `api.mementosite.me`; query-string tokens are ignored; token goes in the handshake `auth.token` or `Authorization` header (`socketServer.ts:47-61`) |
| Client events `subscribe` / `unsubscribe`; server events `resource.created/updated/deleted`, `sync.conflict`, `user.connected/disconnected` (`API_REFERENCE.md:2269-2286`) | None exist. Only `sync_update` (plus key-sync events) is emitted; no client event is required |
| "All WebSocket events are encrypted end-to-end" (`API_REFERENCE.md:2288`) | Events are plain JSON over TLS carrying ids only; nothing to decrypt |
| `sync_update` row is accurate (`API_REFERENCE.md:2284`) | matches `changeStreams.ts:105-117` |
| Sync conflict concept documented | No server conflict detection (§7) |

The REST rows checked (prelogin, login, refresh, `ids` filter, idempotency, busy/`Retry-After`, 2FA error codes) match the code.

---

## 10. Open questions / risks

Any backend change below must be **backward compatible** (additive optional fields, no renamed or removed fields) and needs the **maintainer's approval first** (CLAUDE.md §3 "Ask first", §8 "API evolution").

1. **No server-side conflict detection (data-loss risk with offline edits).** A phone that edits offline and syncs later silently overwrites newer edits from other devices; vault items have no version at all. Options: (a) ship M1 with LWW plus a client-side pre-PUT freshness check (no backend change; still racy); (b) propose an optional `expectedVersion` / `If-Match` on PUT for notes, prompts, links (and a version for vault) that returns 409 `VERSION_CONFLICT` with the current document, ignored when absent so old clients keep working. Needs approval.
2. **No delta sync, no tombstones.** Catch-up is a full list walk every reconnect; deletes made while offline are only visible by diffing. Vault list caps at 100 per page and lacks `ids=`; folders and tags are unpaginated. For mobile data/battery, consider an additive `updatedSince` filter plus a deletion log, and `ids=` on `/api/vault`. Needs approval (new query pattern needs an index, CLAUDE.md §8).
3. **Approval prerequisites.** The Android device can reach data only after another approved device approves it (or via recovery flows not in M1). If Android is the account's first device (`uninitialized`) the core must implement `/account-key/initialize`; `legacy_unknown` accounts can't be served without the legacy flows. The socket refuses any non-approved device, so a pending device gets no live updates.
4. **Login limiter is per IP + path, 5 per 15 minutes, no refunds.** Mobile users behind carrier-grade NAT share an IPv4 address; a few users (or one user retrying 2FA) can lock each other out for minutes. The core should honour `Retry-After` and never auto-retry login. A per-account or refund-on-success variant would be a backend change.
5. **Google sign-in has no mobile target** (`client` ∈ web/desktop/extension; desktop uses a `memento://` deep link and is recorded as `deviceType: 'web'`). Android Google sign-in needs a new client type and redirect allowlist entry. Backend change, needs approval.
6. **Plaintext surface is wider than `docs/SECURITY.md` says**: vault field labels, prompt description/category/aiTool/useCase/variables, link description. Android must send exactly what the other clients send (not more), and the maintainer may want the security page updated.
7. **Reads that write.** `GET /:id` on vault, prompts and links bumps counters, writes audit events and fans a `sync_update` out to every device. The core should read through list routes with `ids=` (vault: full list) and use `updatedAt` echo-suppression on events.
8. **Access token vs socket.** The socket is authenticated only at the handshake; after a 15-minute token expiry, any reconnect must use a refreshed token. Revocation arrives as a server disconnect (`"io server disconnect"`), optionally preceded by `device-revoked`; treat repeated `unauthorized` handshakes as "refresh, then if refresh 401s, sign out".
9. **Change streams are the only create/update signal.** If the backend's change streams fail (they restart after 5 s), creates/updates are missed silently; the core should also re-list on app foreground and on socket reconnect, as the website does.
10. **Schema quirks to avoid**: link `preview` is validated as an object but stored as `String` (cast failure risk — don't send it); link `encryptedNotes` is a string in requests but `[String]` in the schema (expect an array back); prompt `metadata` keeps only `version`; vault empty values use the `" "` placeholder; note `attachmentIds: []` releases every attachment of the note.
11. **Error shapes are inconsistent** (`{error}`, `{error,code}`, `{success:false,…}`, text/html 429s, validation `details`). The core's error type should parse JSON leniently, fall back to the status code, and key behaviour off `code` where present and off a small set of exact messages otherwise (`Token revoked`, `Account key is not active`, `Invalid refresh token`), as the extension does (`browser-extension/lib/api.ts:405-430`, `lib/device.ts:253-268`).
12. **`deviceId` validation is inconsistent** (login: any non-empty string; device-authorization: ≤128; OAuth: `[A-Za-z0-9._:-]{1,128}`). Use something like `android-<uuid>` and persist it for the life of the install; a new deviceId means a new approval.
13. **Unverified:** whether `.populate('folderId','name path')` returns a string or an object in practice (schemas have no `ref`), and whether Caddy forwards WebSocket upgrades on `/socket.io/` for non-browser clients (`backend/deploy/Caddyfile:11`). Both should be checked against a live or local server before the core fixes its types.
