# Rust native clients on our own GPU UI framework (design)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

**Date:** 2026-11-09
**Status:** design approved by the maintainer 2026-11-09. Partly built (2026-11-15): milestones 0, 1a–1c, 2a–2c, 2d-1 and 2d-3 are done; where the work stands is in `docs/status.md`, and every decision since is in `docs/decisions.md`.
**Surfaces:** new `mobile/` (Android first); desktop and iOS later. Website, browser extension and backend are unchanged by this spec.

## 1. What was decided, and why

What the maintainer said (2026-11-09, brainstorming):

- Mobile and desktop move to Rust. The website, browser extension and backend stay TypeScript.
- No React Native, no Flutter, no webview. Our own UI framework, in the spirit of GPUI (Zed), not a GPUI fork.
- A hybrid of "own everything" and "reuse proven blocks": we build what decides look, feel and speed; we reuse what is correctness-heavy and standards-bound.
- Lightest memory and best performance win over convenience: our own Vulkan and Metal backends, no `wgpu`.
- **Added 2026-11-11 (maintainer):**
  - **OpenGL backend:** our own, beside Vulkan and Metal. It is the fallback where Vulkan is missing or broken: older or buggy Android GPU drivers, virtual machines, remote desktops, and Windows and Linux machines without a working Vulkan driver. Targets: OpenGL ES 3.0 on Android, OpenGL 3.3 core on Windows and Linux. Apple platforms use Metal only, because Apple deprecated OpenGL there.
  - **Target platforms:** Android, iOS, Windows, macOS and Linux. Web is not a target.
  - **Ambition:** the framework is meant to grow into a general alternative to Flutter. Memento's Android v1 comes first.
- Android first (the maintainer is an Android user).
- First Android release = full editing (create, edit, delete, offline queue) of notes, vault, prompts and links.
- Pure-Rust crypto in the Rust apps only (no libsodium C library). Website and extension keep libsodium; the formats stay byte-identical.
- No CI workflow for now.

Assumptions (not said, correct me if wrong):

- The reason for our own framework is control over look, motion and resource use, with one Rust codebase for every native client.
- The Tauri desktop app keeps shipping until the Rust desktop app does everything it does.

## 2. Scope

### Android v1

- **Content:** notes, vault secrets, AI prompts, links. Create, edit, delete. Encrypted offline queue. Search and tags/folders over the synced data.
- **Account:** password sign-in (login hash, never the password), TOTP 2FA, new-device approval, biometric unlock (key held in Android Keystore), auto-lock, screenshot blocking.

### Not in v1

Files and attachments, inbox, sharing, calendar, sign-up, Google sign-in, passkeys, settings, import/export and backups, Android Autofill (its own milestone), desktop, iOS. These are signed in on the website or come in later milestones.

> Note (2026-11-16): "Android Autofill" means the app acting as an autofill provider that fills other apps. The framework provides that capability as a package (roadmap R-OFF-23) and this app uses it after v1 (R-APP-6); the framework's own fields receiving autofill is a separate, low-priority item (R-APP-5). Decision: [`decisions.md`](../decisions.md) D-PLUGIN-10.

## 3. Architecture and repo layout

```
mobile/
  Cargo.toml              workspace
  crates/
    memento-core/         crypto, key hierarchy, API client, sync, encrypted local store,
                          offline queue, data formats. No UI, no platform code.
    ui-render/            renderer interface, display list, batching, our own Vulkan
                          backend (Metal later). Shaders compiled at build time.
    ui-text/              shaping (rustybuzz), rasterising (swash), our glyph atlas,
                          text layout, editing model (caret, selection, IME composition)
    ui-layout/            our own flexbox subset plus stacks
    ui-core/              element tree, signals, events, gestures, animation,
                          accessibility tree (AccessKit)
    ui-widgets/           buttons, fields, lists, sheets, navigation
    ui-gallery/           the widget gallery: the demo app that runs today
    platform-android/     generic Android host (rlib): surface, input, lifecycle, JNI bridge
    gallery-android/      the gallery's Android library (cdylib): links platform-android
                          and ui-gallery
  plugins/                plugins: a Rust crate and a Gradle module each
  examples/widget-pack/   widgets built from the public API only
  android/                Gradle project: :host (generic Kotlin host) and :app (the gallery)
```

Dependency rule (one way only):

```
gallery-android ──► platform-android, ui-gallery
ui-gallery ──► ui-widgets ──► ui-core ──► ui-layout, ui-text ──► ui-render
platform-android ──► ui-core, ui-text, ui-render   (never an app crate)
memento-core                                       (never imports ui-* or platform-*)
```

`ui-*` crates know nothing about Memento, and nothing about Android except three pieces kept until the open-source split by decision (see the review backlog, "Android code still in the `ui-*` crates"). `memento-core` knows nothing about the UI. Only the Memento app crate (planned for milestone 2.5, with its own `cdylib` like `gallery-android`) will join them. Desktop later adds `platform-macos` (Metal) beside `platform-android`; no `ui-*` crate changes for that.

Changed 2026-11-13 (P1): the 2026-11-09 layout had a `memento-app` crate for the screens and `platform-android` depending on it, so the host could run only that app. P1 made `platform-android` a generic library that runs whatever root view an app crate declares with `platform_android::app!`; the gallery is the first such app (`gallery-android`). See `2026-11-13-components-plugins-design.md` §5.1 and `docs/plans/2026-11-13-p1-generic-host-plugin-channel.md`.

**Kotlin shell.** One `Activity`, one content view (`UiView`) over the window's own surface, `Choreographer` frame callbacks, an `InputConnection` for the keyboard, `BiometricPrompt`, Keystore, `FLAG_SECURE`, lifecycle events. It holds no app logic, never logs, and never keeps keys (see §7.1 for the one short-lived exception). `BiometricPrompt` and Keystore are not built yet (milestone 1d).

Changed 2026-11-14 (memory work): the shell had a `SurfaceView`; the host now draws into the activity window's own surface (`Window.takeSurface`), which saved graphics memory; see `docs/plans/2026-11-14-memory-optimisation.md`.

**Targets.** Android 11+ (API 30) with Vulkan 1.1, `arm64-v8a` for phones, `x86_64` for the emulator. API 30 rather than 29 because Keystore keys that accept either biometrics or the device PIN (`setUserAuthenticationParameters`) need API 30.

## 4. Drawing a frame

### 4.1 Threads

| Thread | Does | Never |
| --- | --- | --- |
| UI | input, signal updates, layout, paint into a display list | waits on the GPU or the network |
| Render | display list → Vulkan command buffers → present | touches app state |
| Core | network, sync, crypto (Argon2id runs here), local store | touches UI state |
| Socket | live-sync WebSocket read loop | anything but forward events to Core |

Threads talk through bounded channels. Core is plain blocking code on its own threads (no async runtime): fewer dependencies, less memory, easy to reason about.

### 4.2 Frame pipeline

1. `Choreographer` vsync → collect touch and key events.
2. Update only signals that changed; only their readers run.
3. Re-layout only dirty subtrees; the rest comes from cache.
4. Paint into a display list of primitives: quads (rounded corners, borders, solid fill), shadows, lines (P2), grey glyph runs and colour glyph runs. Planned, not built: gradient fills and blur regions (no plan or roadmap item yet), and images (roadmap item 1 in `2026-11-13-components-plugins-future.md`).
5. Batch by primitive kind and texture; each batch is one instanced draw. Rounded rects and shadows are signed-distance-field shaders (the GPUI technique).
6. Render thread uploads instance data into a ring buffer, draws, presents.

No change, no frame: when nothing animates and no input arrives, no frame is drawn.

**Shaders** are written once in WGSL and compiled at build time with `naga` (a build dependency only) to SPIR-V for Vulkan, and later to MSL for Metal and GLSL (ES 3.00 and 330 core) for OpenGL. No shader compiler ships in the app.

**Vulkan access** goes through `ash` (thin, generated bindings with no abstraction). Allocation, pipelines, synchronisation and the swapchain are ours.

### 4.3 Budgets

Starting targets. Real numbers are fixed after Milestone 0 runs on the maintainer's phone.

Measured on a POCO X8 Pro (Redmi Turbo 5), 2026-11-09, Milestone 0 demo, release build (debug-signed, screenshots allowed), read from the on-screen stats line.

| Item | Budget | Measured (M0 demo) |
| --- | --- | --- |
| Glyph atlas (grayscale) | 1 MiB, grows to at most 4 MiB, least-recently-used eviction | 1024² (1 MiB) texture, plus a 1 MiB CPU copy and staging buffers (the final review counted up to ~16 MiB at worst; revisit in Milestone 2) |
| Colour emoji atlas | created on first emoji | RGBA, 512² (1 MiB) texture created on the first colour glyph, growing to at most 1024² (4 MiB), plus a CPU copy of the same size (M2a). Holds bitmap (CBDT/sbix) and COLRv1 emoji; COLRv1 glyphs are drawn on the CPU once per glyph size (about 0.1 ms per 48 px emoji on the Mac) and cached here |
| Instance ring buffer | 2–4 MiB, reused | 4 MiB (2 MiB per frame in flight) |
| Blur targets | at most ¼ screen resolution | not built yet |
| Decrypted items | visible rows plus a small cache, wiped on lock | not built yet (Milestone 1) |
| Argon2id at unlock or sign-in | 64 MiB for the hash, freed and zeroed after | not built yet (Milestone 1) |
| Whole app, unlocked and idle | under 100 MB PSS (`dumpsys meminfo`) | not measured for the app (no Memento screens yet). The widget gallery, settled, debug build: 102 MB PSS (2026-11-14, memory plan, retest table), 99.3–104.1 MB with P2 (2026-11-15, P2 plan Task 8) |
| CPU work per frame | under 4 ms (120 Hz headroom) | UI 0.29 ms + GPU submit 0.15 ms while animating. M2a widget gallery (maintainer's phone, 2026-11-10, on-screen footer): UI 0.45 ms + GPU submit 0.35 ms. M2b list fling (maintainer's phone, 2026-11-11): UI 0.45 ms + GPU 0.40 ms. Since P1 the stats line gives UI-thread time per frame: `ui_avg_us` 816–930 on the List fling with P2 (2026-11-15, debug `android-dev` build, P2 plan Task 8) |
| APK size, per phone (arm64-v8a only, as Play delivers it) | **at most 5 MB for the v1 app; flag any milestone that grows it by more than 1 MB.** Maintainer goal (2026-11-09): smaller than a Flutter app (Flutter's engine alone is several MB per ABI) and close to a native Kotlin app | 2.2 MB Rust library + about 0.1 MB shell; the sideload APK with both ABIs is 4.8 MB. After M2a (widget gallery, 2026-11-10): stripped arm64 `.so` 2,482,672 bytes (2.48 MB) at the M2a final (2,477,384 was measured before M2a's last fixes), up 248,264 bytes (+0.25 MB) from 2,234,408 measured just before; the sideload APK with both ABIs is 5.3 MB. After M2b (final, 2026-11-11): stripped arm64 `.so` 2,902,976 bytes (2.90 MB), up 420,304 bytes (+0.42 MB) from the M2a 2,482,672, under the 1 MB flag; with COLRv1 colour emoji (2026-11-11): stripped arm64 `.so` 3,082,832 bytes (3.08 MB), up 178,496 bytes (+0.18 MB) from 2,904,336; the sideload APK with both ABIs was 6.2 MB. After M2c (text editing and the keyboard, 2026-11-11): stripped arm64 `.so` 3,413,960 bytes (3.41 MB), up 331,128 bytes (+0.33 MB) from 3,082,832, under the 1 MB flag; the difference includes `zeroize`, whose wipe loops LTO inlines into their callers, so its share is not measured separately; the sideload APK with both ABIs is 7.3 MB. After M2d-1 (accessibility, 2026-11-12): stripped arm64 `.so` 4,035,064 bytes (4.04 MB), up 621,104 bytes (+0.62 MB) from 3,413,960, under the 1 MB flag. New in it: `accesskit` 0.25.2, the vendored, patched `accesskit_android` 0.9.1, `jni` 0.21.1 (which it brings beside our 0.22.4), `cesu8` and `uuid`; LTO mixes them with the framework's own accessibility code, so their shares are not measured separately. The sideload APK with both ABIs is 8.7 MB (8,674,269 bytes). Later sizes are for one phone (library plus Kotlin): after 2d-3 (release build of 2026-11-12, before P1) about 3.9 MB (3.85 MB library + 0.02 MB Kotlin; memory plan, "App size and battery"); after P1 and the memory work (2026-11-14) about 4.2 MB (4.14 MB library + 0.06 MB Kotlin; memory plan, retest table); with P2 (2026-11-15) about 4.84 MB (4.78 MB library + 0.06 MB Kotlin), up about 0.64 MB, under the 1 MB flag (P2 plan, Task 8) |

**Size headroom.** About 4.1 MB of the 5 MB per-phone budget is used (the 4.0 MB M2d-1 library, AccessKit included, and the shell) before SQLite lands; rustls is desktop only, so not in the APK. Updated 2026-11-15: with P2 about 4.84 MB is used, so about 0.16 MB is left before SQLite and the crypto crates land.

Also checked on that phone by the maintainer: smooth animation, tap stops and restarts it, rotation redraws correctly, home/back and screen off/on recover.

**Keeping the APK small.** Store builds ship as an Android App Bundle, so each phone downloads only its own ABI; `x86_64` is for the emulator only. Every new crate's size cost is measured when it is added, using the arm64 release `.so` size before and after. Prefer crates that cost less: `ring` over `aws-lc-rs` as the `rustls` provider, and no async runtime. The size is recorded in each milestone's measured column.

**Fonts** come from the system (`/system/fonts`, fallback chain from `/system/etc/fonts.xml`), so the APK carries no font files.

## 5. The UI framework model

**Fine-grained signals** (the model SolidJS and Floem use). A component function runs once and builds its part of the element tree. State lives in signals; a change updates only the properties that read it. No virtual DOM, no diffing, no per-frame rebuild.

```rust
fn note_row(note: Memo<NoteSummary>, cx: &Theme) -> impl View {
    let pressed = signal(false);

    row((
        text(move || note.get().title.clone()).style(Type::Body),
        spacer(),
        text(move || note.get().updated_relative()).style(Type::Caption),
    ))
    .padding(16)
    .background(move || if pressed.get() { cx.surface_pressed } else { cx.surface })
    .scale(spring(move || if pressed.get() { 0.98 } else { 1.0 }))
    .on_press(move |p| pressed.set(p))
    .a11y(Role::Button, move || note.get().title.clone())
}
```

The sketch above is from the design; the real API differs. See `docs/reference/ui-core.md` and `docs/guides/building-an-app.md`.

- **Signals** are `Copy` handles into an arena (generational ids); each node is owned by a scope and freed when the scope ends. A signal handle holds no `Rc<RefCell<…>>`, but the runtime does: the arena sits behind a `RefCell` in an `Rc`-shared runtime (`ui-core/src/reactive/runtime.rs`), and the element tree is an `Rc<RefCell<Tree>>` owned by the `App` (`ui-core/src/element.rs`).
- **Style** is chained methods and theme tokens (colour, type, spacing, radius, motion) for light and dark. No CSS parser, no string lookups.
- **Animation.** Springs by default (interruptible, they keep velocity when retargeted), timed tweens where a fixed duration is needed. An animated value is a signal; it requests frames only while moving.
- **Gestures.** Tap, long press, pan, swipe, fling. A gesture arena decides which recognizer wins a touch (list scroll versus row swipe).
- **Scrolling.** Platform-like fling and overscroll. Lists are virtualised.
- **Navigation.** A screen stack with animated transitions and Android predictive back.
- **Text input.** `TextField` gets IME composition through the shell's `InputConnection`; we draw caret, selection handles and the copy/paste menu. A secret field (`secret_field()`, which returns a `TextField` with its secret flag set; there is no `SecretField` type) is masked by default with an explicit reveal, asks the keyboard not to learn or suggest (`TYPE_TEXT_VARIATION_PASSWORD`, `IME_FLAG_NO_PERSONALIZED_LEARNING`), and copied secrets are cleared from the clipboard after a timeout.
- **Accessibility** from day one: every widget sets role and label by default, fed to TalkBack through AccessKit. Secret fields are marked sensitive.
- **Desktop input from day one** (cheap now, costly later): hover, cursor shapes, scroll wheel and trackpad, keyboard focus and shortcuts, context menus, resizable windows, high-DPI scaling. As built (2026-11-15): keyboard focus, shortcuts and context menus exist; hover, mouse buttons and the wheel do not (backlog item O-M26).

## 6. `memento-core`

### 6.1 Crypto: pure Rust, byte-identical to the TypeScript clients

Same primitives, same parameters, same encodings. No new algorithms, no parameter changes.

The exact byte layouts, field names and call sites are in [`2026-11-09-rust-core-crypto-formats.md`](../../../mobile/docs/specs/2026-11-09-rust-core-crypto-formats.md) (research from the code, 2026-11-09). Summary of what the code really does (it differs from `docs/SECURITY.md`): one random 32-byte **account key**; notes and prompts use a per-item DEK wrapped with `crypto_secretbox` as `"<b64url tag‖ct>:<b64url nonce>"`; vault field values are encrypted directly with the account key; links are plaintext; every text field is `{version:"v2", ciphertext, nonce}` (XChaCha20-Poly1305, no AAD, base64url without padding); the note envelope's own `version` is the number `2`.

| libsodium call used by the TS clients | Use | Rust crate |
| --- | --- | --- |
| `crypto_aead_xchacha20poly1305_ietf_*` | field encryption | `chacha20poly1305` (RustCrypto) |
| `crypto_secretbox_easy` (tag before ciphertext) | DEK wrap | `crypto_secretbox` (RustCrypto); layout pinned by a libsodium vector |
| `crypto_pwhash` (Argon2id 1.3) | login hash: 64 MiB, t ∈ {3, 4}, p = 1 (client range, stricter than the server's) | `argon2` (RustCrypto) |
| `crypto_generichash`, `crypto_kdf_derive_from_key` | `mmauth01` login subkey, account signing seed, fingerprint (BLAKE2b with outlen 16, not truncated), sealed-blob hash | `blake2` (RustCrypto) |
| `crypto_box_keypair`, `crypto_box_seal_open` | device identity (X25519) and receiving the sealed account key | `crypto_box` (RustCrypto, `seal` + `salsa20` features) |
| `crypto_sign_seed_keypair`, `crypto_sign_detached` | account signing key derived from the account key (checks a received key) | `ed25519-dalek` |
| `randombytes_buf` | randomness | `getrandom` (OS RNG) |
| `crypto_secretstream_xchacha20poly1305_*` | backups only | not in v1; when needed, a separate crypto spec |

Rules:

- Key material lives in types that zeroize on drop and do not implement `Debug` or `Display` (`zeroize`, `secrecy`).
- Base64 uses libsodium's default variant where the TS code does (`sodium.to_base64`: URL-safe, no padding). Every encoding is pinned by vectors.
- The source of truth for every format is the TypeScript code (`website/src/shared/lib/crypto/`, feature services), not `docs/SECURITY.md`, which has drifted in places.
- Passwords: Rust decodes every string from Java as UTF-16, strictly, and rejects a lone surrogate, matching the JS check; otherwise the JNI conversion would silently change the password and the login hash. Rust then applies NFKC.
- Decrypted text drops a leading U+FEFF, as the JS `TextDecoder` does.
- Legacy reads follow the website exactly: plaintext prompt text and plaintext vault values are shown as they are, and a vault value that looks encrypted but does not decrypt is kept and written back unchanged.
- Unknown note-envelope fields are kept on edit, as the website does.
- Not in v1: note attachments and images (shown as placeholders), approving other devices from Android, making Android the first device of an account (such accounts are told to finish setup on the website), and re-enrolment.
- Device id `android-<uuid v4>`, kept for the life of the install; `deviceType: "mobile"`.

**Compatibility is proven by known-answer vectors.** A small Node script using the repo's own `libsodium-wrappers` 0.8.4 (fixed keys and nonces through the explicit-nonce APIs) generates fixtures into `mobile/crates/memento-core/tests/vectors/*.json`. A Rust test checks every fixture, and a TypeScript test in the website suite runs the website's real decrypt and parse code on the same files, so neither side can drift silently. The existing `website/src/shared/lib/crypto/__tests__/authHash.vectors.json` and the signing-key value in `device-authorization-crypto.test.ts` are reused, not copied. Every primitive also gets tamper, wrong-key and malformed-input tests.

### 6.2 API client

- HTTPS only, through a blocking `Transport` trait with a fixed contract (HTTPS to the configured base, no redirects, 10 s connect / 30 s request timeouts, 32 MiB response cap, nothing logged). On Android the app supplies it over the platform HTTPS stack (`HttpsURLConnection` through JNI: system TLS and trust store, no TLS code in the APK). Desktop, the CLI and tests use `ureq` on `rustls` (`ring`) with the platform verifier, behind the off-by-default `http-ureq` feature; on Android it would have cost +1.5 MiB (measured in M1c).
- Refresh token in the JSON body (the default transport for non-website clients; `backend/src/modules/identity/auth/refreshCookie.ts`). No backend change. Stored sealed (§7.1).
- Idempotency keys on creates (the backend supports them on creates only); one key per queued create, reused on every retry.
- Device approval follows the extension's flow: sign in, `POST /api/devices/authorization/request` with the X25519 public key, show the verification code, poll `/status/:deviceId`, open the sealed account key and check it against `signingPublicKey` from both `/status` and `/account-key` (the website's stricter check). Data routes are used only after approval (`403 DEVICE_APPROVAL_REQUIRED` otherwise).
- Reads use list routes (with `ids=` or the delta query, §6.7), never `GET /:id`, which writes usage counters on vault, prompts and links.
- Login is rate-limited to 5 per 15 minutes per IP: the core never retries a login automatically and honours `Retry-After`.
- Errors come in several shapes; the client parses leniently and acts on `code` where present, then on the status. Full endpoint table in [`2026-11-09-rust-core-api-protocol.md`](../../../mobile/docs/specs/2026-11-09-rust-core-api-protocol.md).

### 6.3 Live sync

The backend pushes changes with socket.io 4 (Engine.IO v4) at path `/socket.io/`, authenticated by the access token in the handshake `auth.token`. Only approved devices may connect. `memento-core` has a minimal client over `tungstenite` (WebSocket only, no long-polling): connect, auth, ping/pong, and the one content event `sync_update {collection, operation, entityId, timestamp, updatedAt?}`, which carries ids only. On an event the core asks the delta query (§6.7) for changes; its own writes are recognised by `updatedAt` and skipped. On reconnect it refreshes the access token first. The protocol subset is pinned by tests against recorded frames.

### 6.4 Local store and offline queue

- SQLite (`rusqlite`, bundled) holds the synced items and the offline queue.
- Every value at rest is encrypted, including titles and tags, with a random local-store key. That key is kept only inside the same Keystore-sealed blob as the account key (§7.1), so the database is unreadable while the app is locked. No new key derivation from the account key.
- Offline edits are encrypted before they are queued, then replayed in order. Each update carries the `expectedVersion` the edit was based on (§6.7). A `409 VERSION_CONFLICT` is shown to the user with both versions ("keep mine" sends again with the new version, "keep theirs" drops the local edit); it is never resolved silently.
- v1 syncs only while unlocked.

### 6.5 Search

An in-memory index over decrypted titles, tags and folders, built after unlock, wiped on lock. Only what is visible is decrypted for display.

### 6.6 Catch-up after being offline

The core keeps a sync cursor per collection (notes, vault, prompts, links). On start, on reconnect and on each `sync_update` it asks the delta query (§6.7) for everything changed or deleted after the cursor, then moves the cursor to the server's `serverTime` from that response minus 5 seconds (without `sinceId`), so a write still in flight while the list was read is fetched next time; items seen twice are de-duplicated by id and `updatedAt`. Within one catch-up, pages are walked with the exact `(updatedSince, sinceId)` cursor of the last item. If the server answers `resyncRequired` (the cursor is older than the deletion-record horizon), the core does one full list walk for that collection. As a safety net against a missed deletion record, the core also walks every collection fully at least once a week. Folders and tags are small and unpaginated, so they are re-listed whole.

### 6.7 Backend changes for mobile (approved by the maintainer 2026-11-09)

Both changes are additive and optional: clients that do not send the new fields behave exactly as today (the website is unchanged).

**Version check on update.** `PUT` on notes, AI prompts, links and vault items accepts an optional `expectedVersion` (integer ≥ 1). When present, the update succeeds only if the stored `metadata.version` equals it, as one atomic conditional update; otherwise the answer is `409 {error, code: "VERSION_CONFLICT", current: <item>}`. Without it, the update is last-writer-wins as today. Vault items gain `metadata.version` (existing items without it count as version 1; every update increments it, starting from 1 when missing). Favourite toggles and bulk operations keep bumping the version without a check.

**Delta query and deletion records.**
- The list routes of notes, vault, prompts and links accept `updatedSince` (ISO time) and `sinceId` (ObjectId, the tie-breaker). They return items with `(updatedAt, _id)` greater than `(updatedSince, sinceId)`, oldest first, with the usual `limit` (same maximums) and `pagination.hasMore`, plus `serverTime`. This needs an index `{userId, updatedAt, _id}` on each collection.
- A new `DeletionRecord` collection `{userId, collection, entityId, deletedAt}` is written by every delete path of those four types (single, bulk, and any other path that removes such items), in the same operation as the delete. It holds ids only, never content or titles.
- `GET /api/sync/deletions?since=<ISO>&limit=` (authenticated, approved device, paginated, max 1000) returns `{deletions: [{collection, entityId, deletedAt}], hasMore, serverTime, resyncRequired}`.
- **Retention: deletion records are kept 90 days** (TTL index). A client whose cursor is older gets `resyncRequired: true` and walks the full list once. Account deletion removes the user's deletion records with everything else.
- `docs/API_REFERENCE.md` documents both changes and fixes the WebSocket section (wrong host, query-string token and event names; see the API research §9).

## 7. Android platform and security

### 7.1 Keys on the device

- **Sealed blob:** the account key and the local-store key, encrypted with an AES-256-GCM Keystore key (StrongBox when present), created with `setUserAuthenticationParameters(0, BIOMETRIC_STRONG | DEVICE_CREDENTIAL)` and `setInvalidatedByBiometricEnrollment(true)`. Unlocking means `BiometricPrompt` with a `CryptoObject`: biometrics unlock a hardware key; they are not a yes/no check in app code.
- **Honest limit:** the decrypted blob passes through a Java `byte[]` before it reaches Rust. The shell copies it into Rust and overwrites the array immediately. Rust then holds it in zeroizing memory.
- **Refresh token:** sealed with a second Keystore key that needs no user authentication, so the session can refresh in the background only to keep it alive (no decryption happens while locked).
- If the Keystore key is invalidated (new fingerprint enrolled, PIN removed), the app asks for device approval or the recovery key again; it never falls back to something weaker.

### 7.2 App behaviour

- `FLAG_SECURE` on the whole app: no screenshots, blank in the app switcher.
- Auto-lock after a timeout and when backgrounded past it: zero keys, clear display lists and decrypted caches, drop the search index.
- Clipboard: secrets copied with `ClipDescription.EXTRA_IS_SENSITIVE` (Android 13+) and cleared after a timeout.
- `android:allowBackup="false"` and data-extraction rules that exclude app data. A network security config that forbids cleartext.
- Release builds strip debug logging. Nothing logs plaintext, keys, tokens, OTPs or passwords (CLAUDE.md §7).
- Every call across JNI is validated in Rust (type, length, state). The Kotlin side is treated as untrusted input.
- Permissions: `INTERNET`, `USE_BIOMETRIC`, and, added on 2026-12-06 for the first-party app's milestone 2.5 slice, `HIDE_OVERLAY_WINDOWS` (the maintainer's answer to question G6 of the app-slice plan). The reason: on API 31 and later the host hides other apps' overlay windows while the app is in front, which stops an overlay repainting the device-approval code ([D-SEC-15](../decisions.md#d-sec-15)). Nothing else in v1.

### 7.3 Threat model

| Threat | Protection |
| --- | --- |
| Stolen phone, app locked | DB and keys sealed by Keystore behind biometrics or PIN |
| File dump of app data (root, backup) | every value encrypted; backup off; keys not in files |
| Screen recording, app switcher, shoulder surfing | `FLAG_SECURE`, masked secrets, explicit reveal |
| Malicious keyboard | no-learning flags on secret fields; v1 cannot prevent a keylogging IME |
| Network attacker | HTTPS only, platform trust store; pinning considered for Milestone 4 |
| Format drift between clients | shared known-answer vectors checked by Rust and TS |
| Memory-safety bug leaking keys | Rust, no C crypto, zeroizing key types, minimal Kotlin |
| Compromised server | zero-knowledge: server sees ciphertext and the plaintext metadata the security page already discloses |
| Accessibility services reading the screen | masked secrets read as bullets only; the data-sensitive flag on API 34+; a revealed password re-masks quickly (below) |

**Accessibility services** (Milestone 2d-1):

- Accessibility services read what is on screen.
- On API 34+ only accessibility tools can, through the data-sensitive flag (the view is `ACCESSIBILITY_DATA_SENSITIVE_YES`, and the vendored adapter marks every node info and event it creates, since its events bypass `View.sendAccessibilityEvent`).
- On API 30–33 any enabled accessibility service can. That is an Android limit that no app can close, and it is the same for every Android app. A revealed password is readable to them while revealed, and it re-masks on focus loss and on background.
- **What they get of a password.** Masked, a password is read only as bullets, one per character, whatever it holds: never its text, in a node or in a text-changed event. Shown, it is read out, as Android's own password fields are. No password text goes into a label, a description or a log in either state.
- **When a shown password masks again.** When the focus leaves the field (for anything but its box or its eye), when a press (a touch or an accessibility click) lands outside the field, its eye, its selection handles and its menu, when an accessibility scroll or a key pages a scroller outside the field (that counts as a press), when Done gives the focus up, and when the app goes to the background.
- **The price of re-masking.** A re-masked field gets new node ids (so does a shown field whose buffer goes), so the text it held is never sent again as the "before" text of a text-changed event. TalkBack can lose its place when that happens (after Done, say): accesskit_android 0.9.1 keeps the accessibility focus itself, so the app cannot move it to the new id.
- **Copies that are not wiped.** While a password is shown, its text is copied into AccessKit's tree update (the field's node and its runs), into the adapter's own tree and into queued text-changed events, and Android makes Java strings from them. None of these copies can be wiped: AccessKit's types and Java strings offer no way to. The app's own copies are wiped. The adapter's copy lives until accessibility is turned off: then the app drops the whole adapter (`AccessibilityManager`'s state listener).
- **Assist.** The assistant ("what's on my screen") would read the same nodes through `onProvideVirtualStructure`, which the data-sensitive flag does not cover. The view overrides it to provide nothing, and `FLAG_SECURE` keeps release builds' windows from the assistant as well.
- **Content capture and autofill** (Milestone 2d-3). Content capture (Android 11+) sends what apps show to the system's capture service. It never reads the accessibility nodes: a view with virtual children must report them itself, and ours reports none, so the most it could send is the view's class and bounds. Even that is closed: the view is `IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS`, and `HostActivity.onCreate` turns capture off for the app (it was in `MainActivity` until P1 moved the activity's body into the generic host, 2026-11-13) (`ContentCaptureManager.setContentCaptureEnabled(false)`, on every launch, since it is not kept across a reboot). `FLAG_SECURE` already limits capture to activity-level events in release builds; these two cover builds made with screenshots allowed. Autofill reads the nodes only in its compatibility mode, which is for browsers the system lists; the view overrides `onProvideAutofillVirtualStructure` to provide nothing, in case. Check on a phone with `adb shell dumpsys content_capture`.

Not protected: a compromised OS or rooted phone while the app is unlocked.

## 8. Testing

- **`memento-core`:** unit tests, the shared vectors, rejection cases (tampered ciphertext, wrong key, malformed input, expired token, wrong user), integration tests against a local backend. Runs with `cargo test` on the Mac; no phone needed.
- **Framework:** layout and text unit tests; gesture tests with synthetic touch streams; golden screenshots of the real Vulkan backend on Mesa's software renderer (`lavapipe`), added in Milestone 2 (not built yet: part 2d-2 has no plan, see §9).
- **On the phone:** emulator instrumentation tests, frame-time capture, and a `dumpsys meminfo` check against §4.3.
- **No CI workflow for now** (maintainer decision). Checks run locally until a CI change is approved.

## 9. Milestones

| # | Delivers | Proof |
| --- | --- | --- |
| 0 | Kotlin shell + our Vulkan backend drawing rounded rects, a shadow and shaped text | runs on the maintainer's phone; frame time and memory measured |
| 1a | Backend: `expectedVersion` check, vault version, delta query, deletion records (§6.7) | backend tests incl. rejection cases; website unchanged and its tests pass |
| 1b | `memento-core` crypto: every primitive and item format, libsodium vectors checked by Rust and by the website | vectors pass on both sides; tamper and wrong-key tests |
| 1c | `memento-core` API client: sign-in (password, TOTP, refresh), device approval, items CRUD with version check | integration tests against a local backend |
| 2a | Framework core: signals, element tree, our flexbox subset, text measure and wrap, tap and press, theme tokens (light/dark), basic widgets | unit tests; a widget gallery on the phone, frame time and size measured |
| 2b | Scrolling and virtualised lists, gesture arena (tap, long press, pan, swipe, fling), springs and tweens, screen stack with predictive back, clipping, system font fallback | gallery pages for each; a 10 000-row list scrolls smoothly on the phone |
| 2c | Text editing and IME: `TextField`, `SecretField`, caret, selection, copy/paste, composition through the shell's `InputConnection` | typing in Latin, CJK and emoji on the phone; editing-model unit tests |
| 2d | Accessibility (AccessKit → TalkBack) and golden screenshots on lavapipe; open-source preparation of the `ui-*` crates (licence, name, public repo, examples) | goldens; TalkBack walk-through of the gallery |
| 2.5 | First real slice: sign-in, device approval with the verification code, read-only notes list from the server; Android `Transport` over `HttpsURLConnection`; keys in memory only (sign in on each launch) | the maintainer signs in and sees real notes on the phone |
| 1d | `memento-core` sync: encrypted SQLite store, offline queue with conflicts, delta catch-up, socket.io client, keys sealed in Keystore; a CLI | a CLI signs in, gets approved and decrypts the maintainer's real vault; the app keeps working offline |
| 3 | Memento screens: notes, vault, prompts, links with full editing | daily use on the phone |
| 4 | Hardening and a Play Store internal-testing release | security review, §4.3 budgets met, crate audit status recorded |

**Milestone 2d as built (2026-11-15).** 2d was split into parts. Done: 2d-1, accessibility through AccessKit (`docs/plans/2026-11-11-m2d1-accessibility.md`, commit `dbc17ffd`), and 2d-3, framework hardening (`docs/plans/2026-11-12-m2d3-framework-hardening.md`, commit `e46ae81d`). No plan yet: 2d-2, golden screenshots on lavapipe, and 2d-4, open-source preparation; parts of 2d-4 were done elsewhere (licences and `cargo deny` in 2d-3, the generic host in P1, the example crate in P2). The TalkBack walk-through in 2d's proof column was dropped by the maintainer (2026-11-12): he does not use TalkBack, so accessibility is covered by automated tests. Between 2d and 2.5 come P1 and P2 of `2026-11-13-components-plugins-design.md` (§6).

After Android v1: iOS → desktop on macOS (Metal) → Windows and Linux. Each gets its own spec. Android Autofill is app work, scheduled separately; it is not a gate for iOS. (Note, 2026-11-16: the app's Autofill builds on a framework autofill provider package, roadmap R-OFF-23, D-PLUGIN-10; and the framework's first public release now comes right after Android v1, before iOS, D-OSS-09.) Changed 2026-11-15 (maintainer): iOS was last; it now comes first after v1, before desktop, and the Metal backend it brings is then reused for macOS. iOS design: `2026-11-15-ios-host-design.md`; what every host must provide: `docs/host-contract.md`.

**OpenGL (decided 2026-11-11):** an OpenGL backend behind the same `Backend` trait as Vulkan, with shaders from the same WGSL through naga's GLSL output. Recommended timing: right after Android v1 and before desktop, because it does two jobs. It is the Android fallback for phones whose Vulkan driver fails (spec §10 risk), and the Windows and Linux fallback when desktop arrives. The renderer picks Vulkan first and falls back to OpenGL when device creation or the first frame fails. It gets its own spec, including the Android API floor it would allow and the golden-image tests that keep both backends pixel-identical.

Changed 2026-11-19 (maintainer): the OpenGL backend is not scheduled. It has the lowest priority, is not required for Android v1, the 0.1.0 release, iOS or desktop, and is looked at again only when a real device or a user shows that Vulkan is missing or broken; Vulkan 1.1 stays required (D-RENDER-05, D-RENDER-08).

Each milestone gets its own implementation plan in `mobile/docs/plans/`.

**Review backlog (2026-11-11):** every open finding from the overall mobile review and the 2c reviews is assigned to a milestone in `mobile/docs/plans/2026-11-11-mobile-review-backlog.md`. Each milestone's plan starts from its section there. Most of the backlog lands in 2d and 2.5: the wipe path for lock, recovery after a frozen frame or a crash, the host's lifetime, refresh retry and the clipboard clear.

**Order changed on 2026-11-10 (maintainer):** after 1c the framework (2a–2d) and a first real slice (2.5) come before 1d, so the riskiest framework work (IME, lists) is proven early and the app shows real data on the phone sooner. The `ui-*` crates are prepared for open source at the end of 2d (dual MIT/Apache-2.0, own public repo); `memento-core` may follow after the Milestone 4 security review.

## 10. Risks and open questions

- **The new device trusts the server for the signing key.** On approval the device checks the received account key against the `signingPublicKey` the server returns. A malicious server could seal a key of its choosing; the verification code protects the approving device, not the new one. Inherited from the current design on every client; out of scope for v1.
- **Login limit and shared IPs.** 5 logins per 15 minutes per IP with no refund on success; phones behind carrier NAT share IPs. The core never retries login; a per-account limit would be a separate backend change.
- **KDF parameter range.** Clients accept only 64 MiB and t ∈ {3, 4}. Raising the server default needs every client updated first (CLAUDE.md §7).
- **Unicode version skew in NFKC** between JS engines and `unicode-normalization` could change the login hash for rare code points; vectors cover common scripts.
- **Crate audits.** Some RustCrypto crates have had third-party audits, others have not. Milestone 4 records the audit status of each crate shipped; the vectors protect compatibility, not implementation quality.
- **Vulkan driver bugs** on some Android GPUs. Mitigation: API 30+ floor, test on the maintainer's phone and the emulator early, keep the renderer's Vulkan feature use minimal.
- **IME correctness** (composition, autocorrect, non-Latin scripts) is the hardest framework piece; it gets its own task group in Milestone 2.
- **Argon2id at 64 MiB** on low-memory phones: it runs once at sign-in and is freed after; watch for OOM kills on 3–4 GB devices.
- **Backups and files** need `secretstream`; out of scope until a separate crypto spec.
- **App size:** budget in §4.3 (at most 5 MB per phone for v1). The biggest expected additions are SQLite and the crypto crates (TLS stays out of the APK: Android uses the platform HTTPS stack); each one is measured as it lands.
