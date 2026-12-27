# App-builder essentials, lane E7: storage and secrets (implementation plan)

**Its task list is replaced (2026-12-26)** by [the plan for all five platforms](2026-12-26-secure-store-everywhere.md) and [its design](../specs/2026-12-26-secure-store-everywhere-design.md), which refer to the Android tasks here.

**Status:** written on 2026-12-15. A plan, nothing built. It plans lane **E7, Storage and secrets** of the 0.1.0 build list of the inventory [`../specs/2026-12-11-app-builder-essentials.md`](../specs/2026-12-11-app-builder-essentials.md), section 3.2 (`:374`): rows D2 (`:168`), D3 (`:169`), D4 (`:170`), X15 (`:201`) and D5 in its docs form (`:171`). It follows [D-SCOPE-28](../decisions.md#d-scope-28) (cheaper first forms; a capability that needs a permission or returns a result is its own small plugin; platform services get a test against a direct native call; the rest ships "built, not measured") and the inventory's section 3.3 (`:398`, `:399`): D4 is "a Keystore-wrapped AES key and one encrypted blob per name, no biometrics", X15 comes after 0.1.0 as advanced, D5 is a recorded exception with a cookbook recipe. It builds on lane E6's plan [`2026-12-15-essentials-platform.md`](2026-12-15-essentials-platform.md), approved by the maintainer on 2026-12-15: D1's app folders (its section "The base for E7 and E13", `:58`). This lane touches key handling and an encrypted format, so every such point is a question for the maintainer under rule 4 of `AGENTS.md`, marked **[rule 4]** below, and nothing of it is built before the answer.

**Goal:** an app built on Framebind 0.1.0 keeps small settings on disk with one call to read and one to write, readable while its first screen builds; keeps a secret (a token, a key) under a key the Android Keystore holds, by name, with put, get, delete and clear; learns how strongly the key is held; gets a clear error, never a weaker fallback, when the key is lost or a blob is damaged; and reads one guide that says where files go, how a database crate fits, and what each of these does not protect.

**Scope by row.**

| Row | What 0.1.0 gets | Form under D-SCOPE-28, and why | Tasks |
| --- | --- | --- | --- |
| D2 Files | A guide section: `std::fs` under `app_folders()` (E6-3), which folder is for what, relative paths only, write to a temporary file and rename, and that every file is plaintext at rest | **Docs only.** `std::fs` already works once a folder is known (inventory `:168`); E6-3 adds the folders and a short "Files and folders" part of `building-an-app.md` (E6 plan `:252`); this lane adds the rest. No framework file helper: D3 and D4 each write their own files (D4's in Kotlin), so no shared helper exists to merge (rule 20 does not apply) | E7-8 |
| D3 Key-value settings | `framebind-settings`: `Settings::open(name)` under `app_folders().no_backup()`, typed reads and writes of `bool`, `i64`, `f64` and short text, a versioned plaintext file written atomically off the UI thread | **A plain Rust crate, no plugin** (Q8): it needs no permission and no platform API; D-PLUGIN-15 puts files in the app's own folders straight in Rust. Works on every host that sets `app_folders()` (Android after E6-5, Apple after AR15b) | E7-1, E7-2 |
| D4 Secure storage | `framebind-plugin-secure-store`: `SecureStore::{put, get, delete, clear, key_security}` by name, from a worker thread; on Android an AES-256-GCM key in the Keystore that never leaves it, and one encrypted blob per name in `noBackupFilesDir`; no biometrics | **Plugin with a Kotlin half** (D-SCOPE-28 (2): it returns a result; D-PLUGIN-15 lists the Keystore as Java-only). Under Q1's recommendation the Kotlin half also writes the blob files, a departure from D-PLUGIN-15's "files in the app's own folders" in Rust, named in Q1. Apple and desktop answer `Unavailable` in 0.1.0 (Apple release spec question 6, answer (a)) | E7-3, E7-4, E7-5 |
| X15 Biometric prompt | Nothing. The blob's key-id byte (Q4) leaves room for a second, authentication-bound key without a format change | **After 0.1.0** (inventory `:398`, section 3.4 `:412`) | none |
| D5 A database | A recipe: a Rust database crate with its file under `no_backup()`, and a one-time check that it builds for Android with `-Wl,--no-undefined` | **A recorded exception** (inventory `:399`; D-SCOPE-28 (1)) | E7-8 |

Rule 17 and the closing tasks (E7-6, E7-7, E7-9, E7-10) cover every row; E7-0 is the desk probe that comes first.

**Out of scope,** recorded for the release notes' "built, not measured" or after-0.1.0 lists: biometrics and any authentication-bound key (X15); StrongBox (Q2); key attestation and passkeys (inventory V6, `:250`); the key only usable while the phone is unlocked (Q3); a secure store on Apple, Windows or Linux (D-PLUGIN-19 names their later halves below); an encrypted settings file, an encrypted database and an encrypted file API (an app encrypts with its own crypto and keeps that key in the secure store); the encrypted disk cache for network pictures (its own spec, D-SCOPE-29 (4), on this lane's store); syncing, migration between format versions beyond refusing an unknown one; listing the names in the secure store.

## Threat model

This section is the design's base. Each claim about Android names its source or is marked unverified. "The app" means code running in the app's process as its Linux user: the app's own code, the framework, and any library the app links (a third-party SDK included).

### What each row stores, and who may read it

| Row | Stored | Where | At rest | Who may read it |
| --- | --- | --- | --- | --- |
| D2 files | Whatever the app writes | The app's folders (`files`, `cache`, `no_backup`) | **Plaintext**, inside Android's file-based encryption of the app's credential-encrypted storage (unverified here: no source read on file-based encryption; the folders are the `Context` ones, `Context.java:1481-1501`) | The app; root; a forensic tool on a phone unlocked since boot; nobody else on a stock phone (the app's folders are private to its Linux user: unverified here) |
| D3 settings | Keys and small values the app chooses: never a secret (the docs say so; nothing can check it) | `no_backup()/framebind-settings/<name>.settings` | **Plaintext**, as D2 | As D2 |
| D4 secret blobs | A name (plaintext, as the file name) and its secret (encrypted) | Android: `noBackupFilesDir/framebind-secure-store/<name>.blob` | **AES-256-GCM** under the Keystore key (Q2, Q4); the name is bound to its blob as associated data | The app, through the Keystore, at any time the key is usable; root, by using the key as the app (not by reading it out); nobody who holds only the files |
| D4 key | The 256-bit AES key | The Android Keystore: inside the trusted environment where the phone has one (`KeyInfo.java:153-161`: such a key "is available in plaintext only inside the secure hardware"); in software on a phone without one (which one the Keystore picks when the spec names no StrongBox: unverified here; `key_security()` reports it, Q14) | Never in the app's memory: the half asks the Keystore to encrypt and decrypt, and gets ciphertext or plaintext back | Only the Keystore. An app can use it; that a hardware-backed key cannot be exported rests on `KeyInfo.java:153-161`; a software key's protection is the system's process isolation (unverified here) |
| D5 database | The app's tables | Under `no_backup()` (the recipe) | **Plaintext** unless the app encrypts fields itself | As D2 |

### Who the attackers are, and what each row does against them

The framework's three attackers are in `security.md` §"Threat model" (`docs/security.md:9-21`). For storage two more matter: a backup or device transfer, and a lost or seized phone.

| Attacker | D2, D3, D5 (plaintext) | D4 (secret blobs) |
| --- | --- | --- |
| **Another app on the same phone** | Cannot read the app's folders on a stock phone (unverified here) | Cannot read the files; cannot use the key: a Keystore key belongs to the app's user (unverified here) |
| **A cloud backup or a device transfer** | Nothing leaves: every Framebind app must set `allowBackup="false"` and name `dataExtractionRules` (`MergedManifestRules.java:386-399`); the gallery's rules exclude every domain from both cloud backup and device transfer (`android/gallery/src/main/res/xml/data_extraction_rules.xml`). The Gradle plugin checks that the rules exist, not what they say, so an app can include a domain | Blobs live in `noBackupFilesDir`, which the platform's own full-backup walk leaves out (`BackupAgent.java:592-598`, `:765-772`), in addition to the rules above. If a blob still reaches another phone (an app that includes `no_backup` by its own rules, a vendor transfer tool: unverified), it arrives without its key, so `get` answers `KeyLost` and nothing is read. Whether the system never backs up Keystore keys: unverified here (no source read) |
| **A person holding the unlocked phone** | Reads what the app's screens show; cannot reach the files without root or `adb` on a debuggable build | As D2: the app shows what it decrypts |
| **A lost or seized phone, locked, never unlocked since boot** | File-based encryption keeps the credential-encrypted storage, with the app's folders, unreadable (unverified here) | As D2, and the Keystore refuses work it cannot do before the first unlock (unverified here; E7-0 item 4) |
| **A lost or seized phone, locked, unlocked once since boot** | Readable by a tool that runs code as the app or as root | **Readable by a tool that runs code as the app or as root**: with no unlocked-device requirement (Q3) and no user authentication (X15 after 0.1.0), the key works while the phone is locked |
| **Root, or code running as the app** (an exploit, a third-party SDK) | Reads everything | **Decrypts everything**: the Keystore stops the key from being read out, not from being used. A hardware-backed key cannot be copied off the phone, so the attacker must work on the phone itself |
| **Someone with a copy of the app's memory** (`security.md:15`) | Whatever the app holds | A returned secret, until the app drops it (`Secret` wipes on drop); copies in Java arrays and in the platform's buffers (below) |

### Where keys and secrets live, and what is wiped

- **The key** is made by the Keystore and never leaves it (Q1, Q2). Kotlin holds a `SecretKey` handle, not key bytes; guideline 38's "Kotlin keeps no keys" holds, since the bytes are never in the process. Rust never sees the key. The rejected alternative, a data key wrapped by the Keystore and unwrapped into Rust for Rust to encrypt with, puts the key in Rust memory and needs an AEAD crate under rule 3 (Q1).
- **A secret on its way in:** the app's bytes, copied once into a `Zeroizing` buffer; the encoded `PUT` on the sensitive channel (Rust wipes it once handed over, guideline 37); the Kotlin payload array, which the bridge zero-fills for a sensitive plugin (`PluginCall.kt:16`); the `Cipher` input, which the Keystore's client code streams into a Keystore operation (`AndroidKeyStoreAuthenticatedAESCipherSpi.java:180-185`) that runs in the `keystore2` service and the trusted environment over binder (the service and the binder path: unverified here, as is how they treat the bytes).
- **A secret on its way out:** the Keystore's decrypt path keeps the whole plaintext in a `ByteArrayOutputStream` until the tag checks out, so no unchecked plaintext is released (`AndroidKeyStoreAuthenticatedAESCipherSpi.java:186-192`), then copies it out with `toByteArray()` and calls `reset()`, which does not zero the old bytes (`:372`, `:404-405`). That buffer is in the app's process and nothing can wipe it: a recorded limit. The array `doFinal` returns becomes the reply, which the bridge zero-fills after the JNI copy (`PluginCall.kt:16`). In Rust the reply is decoded in place and handed to the app as a `Secret` that wipes on drop and prints only its length.
- **What is wiped on delete and clear:** `delete` removes the blob file; flash storage may keep old sectors, which hold ciphertext only. `clear` removes every blob and then deletes the Keystore key, so any copy of a blob anywhere becomes unreadable (Q5). Whether Android deletes the app's Keystore keys on uninstall and on "clear data": unverified here (no source read; E7-0 looks for it, E7-9 checks uninstall on the phone).
- **What is logged:** nothing of a value or a name, on either side (rule 7, guideline 70). `Debug` of `Secret`, of a request and of `Settings` prints lengths and counts. A Kotlin error reaches Rust as a fixed code, never an exception's message (an exception from a provider may quote a key alias or a path).

### Failure modes

| Failure | What the app gets | What never happens |
| --- | --- | --- |
| The key is missing (lost by the phone, a blob restored onto another phone, a clear that removed the key and not a blob) | `get` answers `SecureStoreError::KeyLost`; `put` makes a new key (Q5) | `get` never makes a key; nothing falls back to a weaker key or to plaintext (as D-SEC-06 says for the first-party app's own design, `decisions.md:2419-2427`) |
| The tag check fails (the blob was changed, damaged, written under an older key, or moved to another name) | `Corrupt` | No plaintext is returned (the Keystore releases none before the tag checks, `AndroidKeyStoreAuthenticatedAESCipherSpi.java:186-192`) |
| An unknown version or key-id byte (a blob from a newer framework, after a downgrade) | `Corrupt` with no Keystore call | No guess at a format |
| The Keystore is unavailable or busy (a binder failure, `BackendBusyException`, a provider error) | `Unavailable` (E7-0 lists each exception the half maps) | No retry loop in the framework; no plaintext fallback |
| The disk is full or a write fails | `Io`; the old blob stays (temporary file, then rename) | A half-written blob under the real name |
| A blob file is truncated or has trailing bytes | `Corrupt` | |
| The settings file is damaged or of an unknown version | `SettingsError::Corrupt` or `UnknownVersion` from `open`; the app chooses to reset | A silent reset that drops the user's settings |
| A call is cancelled or times out | `Cancelled` or `TimedOut`; a `put` cancelled while the Keystore runs may or may not have stored (the docs say so) | |
| No half (Apple, Windows, Linux in 0.1.0; a test without `TestNative`) | `Unavailable` | |

### What this does not protect against

1. **Use of the key.** Any code that runs as the app, or as root, can decrypt every secret at any time the key is usable, including while the phone is locked after its first unlock (Q3). No user authentication binds the key in 0.1.0 (X15 after it).
2. **Copies outside Rust.** The plaintext passes through Java arrays (zero-filled where the half holds them, but the collector may have moved one first, `security.md:149`), the Keystore's own decrypt buffer (above, not wiped), binder buffers and the `keystore2` service. The app's own copies (signals, strings it built) are the app's.
3. **Rollback and deletion.** Anyone who can write the app's files (root, a debuggable build through `run-as`) can delete a blob or put back an older valid blob of the same name: nothing proves freshness. The name binding stops a blob from moving to another name, not from going back in time.
4. **Names.** Secret names are plaintext file names. The docs tell an app to choose names that reveal nothing it minds being seen.
5. **Plaintext rows.** D2, D3 and D5 are plaintext at rest, protected only by Android's file-based encryption and the app's private folders (inventory §4, `:424`).
6. **A software Keystore.** On a phone with no trusted environment the key lives in software, and its protection is the system's process isolation. `key_security()` tells the app; nothing refuses by default (Q14).
7. **Swap and crash dumps.** A returned `Secret` is not locked in RAM (the page lock of D-SEC-18 serves secret edit buffers only) and can reach swap or a native crash report (`security.md:154-156`).
8. **Platforms other than Android.** No secure store on Apple, Windows or Linux in 0.1.0: an app there gets `Unavailable` and must not fall back to a plaintext file (the docs say so).

## Architecture

Five facts in the code decide the shape:

1. **A plugin crate uses core only** (guideline 22). The secure store's Rust crate cannot depend on a settings crate or an E6 crate; what it needs from the platform is `framebind_core::plugin` alone.
2. **Apple carries no plugin but the HTTPS plugin in 0.1.0** (Apple release spec §12 question 6, answer (a), `specs/2026-12-14-apple-release.md:278`). A plain Rust part reaches every host whose shell sets `app_folders()`; a plugin is Android only on the iPhone and the Mac in 0.1.0.
3. **The root is built before the plugin queue is set** (E6 plan `:33`; `AGENTS.md`, Common traps, "A blocking plugin call made while the root is built fails at once"). So the secure store cannot be read while the first screen builds: an app shows a waiting state and starts its first `get` from a worker it spawns at the first `ui_channel` delivery. Settings, a plain Rust read, can be read during the build.
4. **The Kotlin half reaches the app's folders without E6.** `PluginHost.activity` (`android/host/src/main/java/dev/framebind/host/plugin/PluginHost.kt:18`) gives `noBackupFilesDir`, and the Keystore needs no `Context` at all. So D4's Android form waits on no E6 task.
5. **The Kotlin unit tests run on the JVM against the platform's stubs**: no Robolectric in any module, and only `:lab-energy` has an `androidTest` source set (`android/host/src` holds `main`, `test`, `testFixtures`). The `AndroidKeyStore` provider does not exist there (expected from the stubs; E7-0 confirms), so the cipher code runs in JVM tests over a software AES key behind a seam, and what only a real Keystore shows (the key's spec, its security level, a lost key, uninstall) is checked on the phone in E7-9 against the Compose twin's direct call.

**The wire, Q1 [rule 4].** The public Rust API is by name on every platform. The question is what crosses between the halves:

| Wire | Android half | Apple half (later) | Windows half (later) | Linux half (later) | Files and format |
| --- | --- | --- | --- | --- | --- |
| **(a) By name: put, get, delete, clear, key facts** (recommended) | Keystore key plus blob files it owns in `noBackupFilesDir` | A Keychain generic-password item per name, the platform's own store (unverified here: `SecItemAdd` and friends, a C API in Security.framework, reachable from Rust) | Credential Manager or DPAPI-sealed files (unverified) | The Secret Service over D-Bus (unverified) | Each half's at-rest format is its own; the wire vectors cover requests and replies only |
| (b) Seal and open bytes; Rust owns the files | Keystore `Cipher` only | No AES-GCM in a public C API to seal with a Keychain key (CryptoKit is Swift only; unverified); the Secure Enclave's ECIES through `SecKeyCreateEncryptedData` could seal (unverified) | DPAPI fits | The Secret Service is a store, not a sealer: the half would keep a key there and seal in Rust, which needs an AEAD crate (rule 3) | One file format in Rust for every platform |
| (c) A data key wrapped by the Keystore, AES in Rust | Kotlin unwraps the data key into Rust | The same in Rust | The same | The same | The key in Rust memory; an AEAD crate (rule 3) |

(a) is recommended: each platform uses its own store, the key never leaves it, the fewest bytes cross (no ciphertext round trip), and D4 waits on no E6 task (fact 4). Its cost: it departs from D-PLUGIN-15, which puts "files in the app's own folders" in Rust and argues for a small Kotlin side (`decisions.md:1881-1888`): the blob files, their atomic write and the encrypted format live in Kotlin, are tested on the JVM, and Rust's tests reach them only through the wire. (b) keeps D-PLUGIN-15 whole and costs the later Apple and Linux halves their own stores. (c) is the inventory's words read literally ("a Keystore-wrapped AES key"), rejected because the key would sit in Rust memory and the lane would bring a crypto crate; it stays the route of D-SCOPE-29 (4)'s picture cache, which stores its own data key as one small secret in this store (below).

**Each row's form and its platforms (D-PLUGIN-15, D-PLUGIN-19):**

| Row | Part | Names (rule 10) | Permissions | Android side | Apple in 0.1.0 | Desktop |
| --- | --- | --- | --- | --- | --- | --- |
| D2 | Docs | none | none | `std::fs` in Rust | `std::fs`, once AR15b sets folders | `std::fs`, once a desktop host sets folders (after 0.1.0, E6 plan "Edits for the coordinator" item 2) |
| D3 | Crate `framebind-settings` (Q8) | crate `framebind-settings`, Rust `framebind_settings` | none | Rust, `std::fs` (D-PLUGIN-15: files in the app's own folders) | works once AR15b sets `app_folders()`; `Settings::open_in(dir, name)` works with any folder | as Apple |
| D4 | Plugin | crate `framebind-plugin-secure-store`, channel `framebind.secure_store` (sensitive on both halves), Gradle `:plugin-secure-store`, Kotlin `dev.framebind.plugin.securestore.SecureStorePlugin`, Maven `dev.framebind:plugin-secure-store` | none: the Keystore needs none (`USE_BIOMETRIC` belongs to X15) | **Kotlin half**: the Keystore is Java-only (D-PLUGIN-15). A Rust platform half (part A of AR16) has nothing to call | `Unavailable` at once (no half; `PluginError::Missing` after part A's A3, E6 plan `:42`). Later: a Rust platform half in `plugins/secure-store/apple` over the Keychain (after 0.1.0) | `Unavailable`. Later: Rust platform halves (after 0.1.0) |
| X15 | none | | | | | |
| D5 | Docs and a build check | none | none | a Rust database crate (D-PLUGIN-15 names databases for Rust) | the same crate, unchecked on Apple | unchecked |

**D4 in detail (Q1 to Q6 decide the values; the plan builds the recommendations once answered):**

- **Rust (`plugins/secure-store/rust`).** `SecureStore::new()` (no argument; any thread). `put(&self, name: &str, secret: &[u8], cancel: &CancelToken) -> Result<(), SecureStoreError>`; `get(&self, name, cancel) -> Result<Option<Secret>, SecureStoreError>` (`None`: no blob of that name); `delete(&self, name, cancel) -> Result<bool, _>` (whether a blob was there); `clear(&self, cancel) -> Result<(), _>`; `key_security(&self, cancel) -> Result<Option<KeySecurity>, _>` (`None` before the first `put` made a key). Each is a blocking call on `BlockingChannel::call_with` with the deadline `CALL_DEADLINE_MS` (10,000; step 1 of E7-3 checks it against E7-0's probe), asserted off the UI thread (guideline 30), as `Https::send` is. `Secret`: `expose(&self) -> &[u8]`, `into_bytes(self) -> Zeroizing<Vec<u8>>`, wiped on drop, `Debug` prints the length. `KeySecurity` (`#[non_exhaustive]`): `Software`, `TrustedEnvironment`, `StrongBox`, `Unknown`. `SecureStoreError` (`#[non_exhaustive]`, a fixed `Display` each, guideline 43): `BadName`, `Empty`, `TooLarge`, `Full`, `KeyLost`, `Corrupt`, `Unavailable`, `Io`, `Busy`, `Cancelled`, `TimedOut`, `Closed`. Names: 1 to `MAX_NAME_BYTES` (64) bytes of `a` to `z`, `0` to `9`, `.`, `_`, `-`, not starting with `.` (so a name is its own file name and no hash is needed, which would be a new dependency). Secrets: 1 to `MAX_SECRET_BYTES` (16,384) bytes. At most `MAX_SECRETS` (256) names. Rust checks all of these before it sends anything; Kotlin checks them again (as the HTTPS halves both check, D-PLUGIN-20).
- **The wire, version 1** (`plugins/secure-store/wire-vectors.txt`, read by both halves' tests and by the fuzz seed script): methods `PUT` (name, secret), `GET` (name), `DELETE` (name), `CLEAR`, `KEY_SECURITY`; each request starts with the wire version byte; replies carry a status byte and, for `GET`, a found flag and the secret, for `KEY_SECURITY` a level byte. Error codes 1 to 8 with fixed messages, mapped one to one to `SecureStoreError`. `max-message` is `MAX_MESSAGE_BYTES` (16,512: the secret cap, the name cap and the framing, settled in step 1 of E7-3). The Rust reply decoder is strict (an unknown version, status, level or code, a secret past the cap, a truncated or trailing message: `BadMessage`), with a `#[cfg(fuzzing)]` `fuzz_entry` and the target `secure_store_reply`.
- **Kotlin (`plugins/secure-store/android`).** `SecureStorePlugin` (sensitive; `runsOnMain` false; `concurrency` 1, so one Keystore operation and one file write at a time; companion constants `CHANNEL`, `MAX_MESSAGE_BYTES`, `SENSITIVE`). The cipher and file logic is plain Kotlin over a `KeySource` seam: `AndroidKeySource` (the Keystore: `KeyStore.getInstance("AndroidKeyStore")`, `KeyGenerator` with a `KeyGenParameterSpec`) in production, a software AES key in the JVM tests. The key, Q2: alias `framebind.secure_store.key1`, AES 256, `PURPOSE_ENCRYPT or PURPOSE_DECRYPT`, `BLOCK_MODE_GCM`, `ENCRYPTION_PADDING_NONE`, randomized encryption required (the default: the Keystore then refuses a caller's IV when encrypting and makes its own, `KeyGenParameterSpec.java:1370-1393`), no user authentication, no StrongBox, no unlocked-device requirement (Q3); made on the first `PUT` when the alias is absent, never on `GET`. Sealing: `Cipher.getInstance("AES/GCM/NoPadding")`, init for encryption with no IV, the associated data of Q4 first (the Keystore takes it before any data, `AndroidKeyStoreCipherSpiBase.java:526-560`; the GCM cipher streams it into the Keystore, `AndroidKeyStoreAuthenticatedAESCipherSpi.java:197-200`, `:422-429`), `doFinal`, the IV from `cipher.iv` (12 bytes, the only length the Keystore takes, `:58`, `:109-112`), a 128-bit tag (its default, `:57`). The blob, Q4 [rule 4]: byte 0 the format version (1), byte 1 the key id (1: this key; X15 would add 2), bytes 2 to 13 the IV, then the ciphertext and its 16-byte tag. The associated data: the ASCII bytes `framebind.secure_store`, a 0 byte, the version byte, the key-id byte, the name's length as one byte, and the name. The file: `noBackupFilesDir/framebind-secure-store/<name>.blob`, written as `<name>.blob.tmp` with `FileOutputStream`, `fd.sync()`, then `renameTo` (plain `java.io`, so the JVM tests run it; `android.util.AtomicFile` is a stub there); a leftover `.tmp` is removed at the next call. Whether a rename survives a power cut before the folder's metadata reaches the flash: unverified (Java cannot sync a folder). Errors map to the wire codes; an exception's message never crosses. Every array that held a secret is zero-filled once handed on (guideline 73). The module's manifest declares no permission.
- **D-SCOPE-29 (4)'s picture cache** keeps its own random data key as one secret in this store (32 bytes, far under the cap) and encrypts pictures in Rust with a crate its own spec asks for (rule 3). The 16 KiB cap is the reason a whole picture never goes through the store.

**D3 in detail (Q8 to Q10):**

- **Crate `framebind-settings`** (`crates/framebind-settings`, uses core only, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, its own `public_api` test and record). Core has no `std::fs` today (`command grep -rln 'std::fs' crates/framebind-core/src` prints nothing, 2026-12-15), and the precedent for a small package on core is `framebind-motion` (D-SCOPE-29 (8)). Guideline 22's line "app crates use core, widgets, motion, plugins and look packages" gains "settings" (Q8).
- **API** (names settled in E7-1 step 1): `Settings::open(name) -> Result<Settings, SettingsError>` reads `app_folders()` (UI thread, inside the runtime, the root's build included) and opens `no_backup()/framebind-settings/<name>.settings` (no file reads as empty); `Settings::open_in(dir: &Path, name)` for any folder and any thread. Reads: `bool(key)`, `i64(key)`, `f64(key)` and `text(key) -> Option<String>` (an owned copy, since the state sits behind a lock; names settled under rule 80, no `get_` prefix). Writes: `set_bool`, `set_i64`, `set_f64`, `set_text`, `remove`, `clear`, each `Result<(), SettingsError>` (a key or value past its cap, the entry count at its bound), each a change in memory that queues a save. `Settings` is `Clone` and `Send` (one shared state behind a lock), so a worker can hold it.
- **Saving (Q9).** `spawn` runs only on the UI thread inside the runtime (it panics outside `Runtime::enter`), returns false when `SPAWN_QUEUE_CAPACITY` (64) jobs wait, and may run two jobs at once (`crates/framebind-core/src/ui_channel/mod.rs:40-51`, `:290-318`). So: a change made on the UI thread queues a save job only when none is queued or running (a flag in the shared state, so two saves never race); the job takes the newest encoded bytes under the lock, writes `<name>.settings.tmp` outside it, `sync_all`, renames, and syncs the folder where the platform allows it (step 1 settles the Windows case, where a folder cannot be opened for a sync; desktop has no `app_folders()` in 0.1.0); changes made while it runs mark the state dirty and the same job saves again before it clears the flag (guideline 36: one pending save, newer state replaces older). When `spawn` refuses (a full queue), the state stays dirty and the next change or `flush` saves it; the refusal is counted in `last_error()`. A change made on another thread (a worker that holds a clone) queues nothing: it marks the state dirty, and that thread calls `flush`. How a change knows it runs inside the runtime is settled in E7-2 step 1 (a core reader of that state if one exists; else two explicit calls, `save_soon` on the UI thread and `flush` elsewhere, returned to the coordinator, since a new core function is outside this plan's files). `flush(&self) -> Result<(), SettingsError>` saves now on the calling thread, asserted off the UI thread. **Durability:** a change is on disk once its save has renamed the file; a process killed before that (Android may kill a backgrounded app at any time) loses it. The docs say so, and tell an app to `flush` from a worker after a change it cannot lose.
- **The file, version 1 (Q10; a stored plaintext format, not encrypted):** byte 0 the version (1); a 16-bit entry count; per entry a key length byte, the key, a type byte (1 bool, 2 i64, 3 f64, 4 text) and a 16-bit value length with the value, keys sorted and unique. The decoder is strict (an unknown version is `UnknownVersion`; any other fault `Corrupt`), with a `#[cfg(fuzzing)]` `fuzz_entry` and the target `settings_file`. No checksum: the rename makes a save whole or absent, and the strict decoder refuses a damaged file. Limits: `MAX_SETTING_KEY_BYTES` (64, the secure store's name rule), `MAX_SETTING_TEXT_BYTES` (4,096), `MAX_SETTINGS` (512), `MAX_SETTINGS_FILE_BYTES` (65,536; `open` refuses a larger file without reading past it).

### Rule 17 and what leaves the app, by row

| Row | Rule 17 form (D-SCOPE-28 (3)) | What leaves the app | Logged |
| --- | --- | --- | --- |
| D2 | Docs: none | nothing | nothing |
| D3 | Recommended (Q12): measured in the phone session against `SharedPreferences` in the Compose twin: the first read of 512 entries, and one change made durable (`commit()` against `flush`), release builds, 10 runs each. Else "built, not measured" | nothing | nothing; `Debug` prints counts |
| D4 | Service, tested against a direct call (E7-9): the twin makes the same key with the same spec through `KeyGenParameterSpec` and seals and opens with `Cipher` directly; both apps' `KeyInfo` facts agree (size, block mode, padding, user authentication off, security level); 32-byte and 16 KiB round trips agree; a lost key answers `KeyLost` where the twin's direct open fails. Timing recommended measured in the same session (Q12), else "built, not measured" | The plaintext, to the `keystore2` service and the trusted environment (platform); nothing off the phone | nothing; `Debug` prints lengths |
| X15 | none | | |
| D5 | Docs and a build check: none | nothing | nothing |

The inventory's lane row names "a Compose page for the prompt"; with X15 after 0.1.0 there is no prompt, and the Compose page is the Storage page of E7-7.

**Tech stack:** Rust 1.100.1; `zeroize` (workspace, `Cargo.toml:152`), already used by core and the HTTPS plugin; no new crate in `Cargo.lock`; no crypto crate (Q1). Kotlin on the platform API only (`java.security.KeyStore`, `javax.crypto`, `android.security.keystore`, `java.io`), no AndroidX. The Compose twin's existing dependencies, none added. D5's recipe crate is built once outside the workspace (Q11, rule 3). New Cargo members, the Gradle module, its publication, two fuzz targets and the gallery's lines are build edits (rule 4, Q7).

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 3, 4, 7 to 17; guidelines 22 to 42, 70 to 76, 79 to 96; "Common traps"; "Verify a change"); [`../security.md`](../security.md); [`../guides/writing-a-plugin.md`](../guides/writing-a-plugin.md); [`../guides/testing.md`](../guides/testing.md); the HTTPS plugin plan [`2026-12-11-https-plugin.md`](2026-12-11-https-plugin.md) (sections 2 to 5 and 9: a sensitive channel planned, wiped, published and measured) and `plugins/https/`, `plugins/live-update/` as the plugin pattern; E6's plan (D1, X5, Global Constraints, "Edits for the coordinator"); the Apple release spec §9 and §12; `.superpowers/sdd/2026-12-15-https-apple/design-apple-native-side.md`, "Decided by the maintainer" (part A); decisions D-SCOPE-28, D-SCOPE-29, D-PLUGIN-15, D-PLUGIN-19, D-PLUGIN-20, D-SEC-01, D-SEC-02, D-SEC-06, D-SEC-07, D-SEC-09, D-SEC-10, D-SEC-18, D-OSS-20; the Android 36 sources under `~/Library/Android/sdk/sources/android-36/` (read 2026-12-15: `KeyGenParameterSpec.java`, `KeyInfo.java`, `KeyProperties.java`, `keystore2/AndroidKeyStoreCipherSpiBase.java`, `keystore2/AndroidKeyStoreAuthenticatedAESCipherSpi.java`, `content/Context.java`, `app/backup/BackupAgent.java`). Android facts not in those files are marked unverified.

**Where the work stands (keep this line current):** (2026-12-15, at `329da1e4`) nothing of this plan is built. E6 is in progress in the working tree, uncommitted: `plugins/connectivity/rust` exists and is a member of the root `Cargo.toml` (E6-7); `app_folders` and `with_host_values` exist nowhere (`command grep -rn 'fn app_folders\|with_host_values' crates` prints nothing), so E6-3 is not built. Part A's A2 is in the working tree, uncommitted: `crates/framebind-core/src/plugin/half.rs`, `crates/framebind-host/src/plugin_halves/`, and `Channel::is_sensitive` and `Channel::message_limit` public (`crates/framebind-core/src/plugin/channel.rs:74`, `:81`). Other sessions' uncommitted edits sit in `plugins/https/rust/src/`, `crates/framebind-host/src/app_config/`, the root `Cargo.toml`. `android/settings.gradle.kts`, `android/gallery/` and the Compose twin's `StartScreen.kt` are clean. Each task re-reads its files and edits by added or changed lines.

**Docs differ (found while writing):**
- The inventory's lane row (`:374`) plans "a plugin with a Kotlin half (Keystore, `BiometricPrompt`)", "Compose page for the prompt" and 10 tasks. Section 3.3 (`:398`) and D-SCOPE-28 took the cheaper form without biometrics; this plan builds a plugin without `BiometricPrompt`, a plain Rust settings crate, a Compose Storage page, and has 11 tasks.
- `security.md:5` says "The framework has no encryption and no key storage." After E7-4 the secure store holds keys in the Keystore; E7-10 rewrites the sentence and adds a section.
- D-SEC-06 (`decisions.md:2419-2427`) records the first-party app's own design: an AES-256-GCM key, StrongBox when present, unlocked by `BiometricPrompt`, a second key without authentication for the refresh token. The 0.1.0 store gives only the second kind. The first-party app's milestone 1d (`roadmap.md:169`, R-APP-2) needs X15 and StrongBox, which come after 0.1.0 (Q13).
- `roadmap.md:99` says "the app's files directory must come from a small plugin (R-OFF-4). Secure storage: not possible (R-OFF-1)." E6 answered folders as host values (E6 plan Q1), and this lane builds secure storage; E7-10 corrects the row.
- `flutter-parity.md:460` marks key-value storage "Not planned" and `:459` app directories "Not planned"; `:461` secure storage "Planned" with no 0.1.0 form. E7-10 updates the three rows (E6-15 owns `:459`).
- The E6 plan says "a file under any of the three is plaintext to a backup (where allowed)" (`:58`). The Gradle plugin refuses any app with `allowBackup` other than `"false"` (`MergedManifestRules.java:386-392`), so in a Framebind app a backup is never allowed; only device transfer depends on the app's rules, whose content the plugin does not check.

## Global Constraints

E6's Global Constraints hold here, word for word where they apply (E6 plan `:100-114`): never commit, stage, stash or push; read `git diff` of each file before editing it and record foreign changes; no workspace-wide `cargo fmt`, only `rustfmt --edition 2024 <file>` on the task's own files; no file swaps; tests first with one recorded break each (rule 65); docs in the same change; plain words (guideline 63); `command cat` and `command grep`; every cargo command starts with `CARGO_INCREMENTAL=0`; no `adb` or phone except E7-9 with the maintainer's word (rule 16); no Gradle build before Q7's yes for the tasks that add modules; three to four agents at a time across all lanes, one review and one fix round per task; scratch folders `.superpowers/sdd/scratch/essentials-<task>/`, deleted at the task's end. Added:

- **Rule 4 before code.** E7-3 and E7-4 start only after Q1 to Q6 and Q14 are answered. Until then E7-0, E7-1 (Q8 to Q10 permitting) and E7-8's text can run.
- **Crypto tasks and their models.** E7-3, E7-4 and E7-9's Keystore items touch key handling. Their implementer is never the cheapest model (the user rules: never Haiku for keys or crypto); E7-4's implementer is Opus at high effort. Their reviewer is the strongest tier the coordinator has, never Haiku or Sonnet, and reviews against this threat model line by line.
- **Hostile input.** Every reply from Kotlin and every file read from disk is decoded strictly and refused, never unwrapped (guidelines 38, 45); every refusal has a negative test (rule 69). A secret blob and a settings file are both treated as hostile (anyone with the app's files can change them).
- **Security.** No name, value, secret, path or key alias in a log or a `Debug` (rule 7). Kotlin never logs; the new module has `:plugin-https`'s no-logging source test. A Kotlin error crosses as a fixed code. Every array that held a secret is zero-filled once handed on (guideline 73). The channel is sensitive on both halves (guideline 35).
- **Public API.** Each new crate gets its own `public_api` test and record (rule 12), as `framebind-plugin-https` has.
- **`CHANGELOG.md`:** one "Added, not breaking" entry per task that adds a name.
- **New limits** are named constants with their unit and a row in `docs/architecture.md` §14 (guidelines 36, 41, rule 86); the Rust and Kotlin twins of a limit name each other (guideline 90).
- **The scene set stays unchanged:** each task ends with `git diff --quiet -- screenshots/reference/scene-set.txt` exiting 0.
- **No host change.** No task edits `HostActivity.kt`, `RustBridge.kt`, `HostView.kt`, `framebind-android`, `framebind-apple`, `framebind-host` or `framebind-core`. If a task finds it needs one, it stops and returns to the coordinator.

### Shared files, and the lanes that run beside

| Running lane | Its files | This plan |
| --- | --- | --- |
| A, the font move | `crates/framebind-text` | Never edits it |
| S, the SDK (claude2) | `crates/framebind-cli`, `android/build-logic` | Never edits them. The Gradle plugin needs no change: the plugin carries the four `[package.metadata.framebind]` keys and declares no permission. The published-plugin table of `framebind add --plugin` gains a row ("Edits for the coordinator") |
| N, the HTTPS plugin | `plugins/https` | Never edits it; copies its publication and no-logging patterns |
| claude1, the Apple host and part A | `crates/framebind-apple`, `apple/`, `framebind-core/src/plugin/`, `framebind-host/src/plugin_halves/` | Never edits them. E7-3's channel test reads A2's public getters once A2 is committed; before that, a table of the crate's own, as E6-7 does |
| claude2, `framebind-core` widgets, E3, E11, E12 | `framebind-core`, `HostActivity.kt` and the other host files | Never edits them |
| claude4, the desktop hosts | `framebind-render`, `framebind-windows`, `framebind-linux`, `framebind-desktop` | Never edits them |
| E6 (platform basics) | `framebind-core` (`host_values/`), `framebind-test/src/app.rs`, `plugins/connectivity`, `plugins/file-picker`, `android/settings.gradle.kts`, the gallery's Gradle file, properties, `MainActivity.kt` and Plugins page, the twin's `StartScreen.kt` | E7-2 waits for E6-3's `app_folders()` and `TestApp::with_host_values`. The settings, Gradle, properties, `MainActivity.kt`, the gallery's `plugins/mod.rs` and `StartScreen.kt` are edited one agent at a time through the coordinator's ledger |
| E5 (images), E4 (lists) | the same gallery and twin files | As above |

The shared files this plan touches, each by one agent at a time and by added or changed lines: the root `Cargo.toml` (two members), `fuzz/Cargo.toml` and `fuzz/Cargo.lock` (two targets and the two crates), `android/settings.gradle.kts` (two lines), `android/gallery/build.gradle.kts`, `android/gallery/framebind-app.properties` (one plugin entry, no permission key), `android/gallery/src/main/java/.../MainActivity.kt` (one plugin), `crates/framebind-gallery/Cargo.toml` and `src/plugins/mod.rs`, `benchmarks/android-compose/.../StartScreen.kt` and its test, `docs/architecture.md` §14, `CHANGELOG.md`, `docs/public-api/` (two new records), `docs/security.md`, `docs/guides/building-an-app.md`, `writing-a-plugin.md`, `docs/flutter-parity.md`, `docs/parity-completion.md`, `docs/roadmap.md`, `docs/status.md`, `docs/decisions.md`, `docs/README.md`, the inventory. `AGENTS.md` only through the coordinator (map rows, rule 9's and rule 12's lists, guideline 22's line, Commands rows, step 8's module list).

## Review Focus

1. **The key never leaves the Keystore.** No `getEncoded`, no key import, no export path, no key bytes in Kotlin or Rust. `get` never makes a key. No fallback to a software key, an older key or plaintext on any error.
2. **The blob.** The associated data binds the version, the key id and the name; a blob moved to another name, a flipped byte in the IV, ciphertext or tag, a truncated blob and an unknown version or key id each answer `Corrupt`, tested on the JVM with the software key; a blob sealed by another key answers `Corrupt`; a missing key answers `KeyLost`. The IV comes from the Keystore, never from the half.
3. **Wiping and logging.** Every array and buffer that held a secret is zero-filled or wiped on every path (success, error, cancel, a refused call); no name, value or alias in a log, a `Debug` or an error message, on either side.
4. **Hostile files and replies.** The Rust reply decoder and the settings decoder refuse every malformed input with a negative test and a fuzz target; the Kotlin blob reader refuses every malformed blob before the Keystore sees it.
5. **Least privilege.** No permission in the plugin's manifest; `aapt2 dump permissions` on the gallery's debug APK lists what `framebind-app.properties` lists, unchanged by this lane.
6. **Honest docs.** Each limit of the threat model appears in `security.md` and the crate docs; nothing claims protection against root, code running as the app, rollback or a locked phone after its first unlock.

## Decisions this plan rests on

- D-SCOPE-28 (1) to (3) and the inventory's section 3.3: the cheaper forms, plugins for capabilities that return a result, a direct-call test for services.
- D-SCOPE-29 (4): the picture disk cache is its own spec on this lane's store; this plan leaves room for it (one small secret) and does not build it.
- D-PLUGIN-15: Rust for files (D3, D5), Kotlin for the Keystore (D4).
- D-PLUGIN-19: the secure store's Rust API, channel, wire and vectors are platform-neutral, and the plan states each platform's answer.
- D-PLUGIN-20: the HTTPS plugin's sensitive channel, wiping, no-logging tests and publication as the pattern.
- D-SEC-01, D-SEC-02, D-SEC-07 (allowBackup off, data-extraction rules), D-SEC-06 (no weaker fallback, the first-party app's design, which this store does not meet in 0.1.0), D-SEC-09 (freed memory zeroed, which covers Rust buffers this plan does not wipe by name), D-SEC-10 (the wipe does not reach the app's own state, so a `Secret` the app keeps is the app's).
- D-OSS-20 and the Apple spec's question 6 answer (a): the secure store is Android only on Apple in 0.1.0; settings reach Apple once AR15b lands.
- E6's plan, approved 2026-12-15: `app_folders()` and `TestApp::with_host_values` (E6-3), folders read at every start, relative paths only.
- Part A of AR16 (decided 2026-12-15): later Apple and desktop halves are Rust platform halves; nothing in 0.1.0's Android form waits on it.

## Tasks

Sizes and tiers as in E6's plan: S, M, L; **mechanical**, **several files**, **design judgment**. The seven steps every task shares are E6's (E6 plan `:169-177`): re-read and settle with the coordinator; failing tests first, their output recorded; code; run the crate tests, the scene-set check and the public-API regeneration, with each recorded break restored and compared with `cmp`; "Verify a change" steps 1 to 5, 7 and 7a (step 8 when Kotlin or the twin changed, with the new module's unit tests once it exists; step 9 when the gallery's Android files changed); docs; the changed files and the execution note.

### Task E7-0: Desk probes (size: S; tier: design judgment; controller; no phone)

**Can start now.** Reads, no code. Records in its execution note, and corrects this plan's unverified marks:
1. Each exception the Keystore path can throw for key generation, `Cipher.init`, `updateAAD` and `doFinal` (`KeyStoreException` and its codes, `BackendBusyException`, `ProviderException`, `AEADBadTagException`, `KeyPermanentlyInvalidatedException`, `InvalidKeyException`, `UnrecoverableKeyException`), from the android-36 sources, and the wire code each maps to.
2. That `KeyStore.getInstance("AndroidKeyStore")` fails in a `testDebugUnitTest` run (a throwaway test in the scratch folder, deleted after; no build file changed), and that the JDK 17 `AES/GCM/NoPadding` cipher makes its own random 12-byte IV when initialised for encryption with no parameters (the seam relies on it).
3. The API level of `KeyInfo.getSecurityLevel` and the `SECURITY_LEVEL_*` constants (`KeyProperties.java:846-868`) from `platforms/android-36/data/api-versions.xml` if present; below that level the half reads the deprecated `isInsideSecureHardware` (`KeyInfo.java:153-161`) and answers `TrustedEnvironment` or `Software`.
4. Whether any android-36 source shows the Keystore deleting an app's keys on uninstall or on clear data, and whether the Keystore refuses operations before the first unlock; otherwise both stay unverified for E7-9.
5. How long a key generation and a seal of 16 KiB take is not read here; E7-9 times them.

**Done when:** the note answers items 1 to 4 with file and line, and E7-3 and E7-4 take the exception table as their mapping.

### Task E7-1: Settings, the file and its decoder (D3) (size: M; tier: design judgment)

After Q7's yes for the Cargo member and Q8 (the crate's place) and Q10 (the format). Does not wait on E6.

**What it adds:** crate `crates/framebind-settings` (new; metadata, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, `[lints] workspace = true`, dependency `framebind-core`, `framebind-test` as a dev-dependency; no `zeroize`, since settings hold no secret and a wipe would suggest otherwise): the version 1 encoder and the strict decoder (`src/file.rs` or `src/file/`), the value type (`bool`, `i64`, `f64`, text), the key rule, the four limits, `SettingsError` (`#[non_exhaustive]`, a fixed `Display`, `std::error::Error`: `BadKey`, `TooLarge`, `Full`, `Corrupt`, `UnknownVersion`, `NoFolders`, `Io`); `Settings::open_in(dir, name)` reading the file (absent: empty; larger than `MAX_SETTINGS_FILE_BYTES`: `TooLarge` without reading past the cap) and the in-memory reads and writes; `flush` with the temporary file and the rename. The `#[cfg(fuzzing)]` `fuzz_entry` and the target `fuzz/fuzz_targets/settings_file.rs` with a seed script from the tests' fixtures. Its own `public_api` test and `docs/public-api/framebind-settings.txt`.

**Files:** `crates/framebind-settings/` (new), root `Cargo.toml` (member, the coordinator), `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/settings_file.rs`, `fuzz/seed-settings-files.sh` (new); `docs/architecture.md` §14 (four limits); `CHANGELOG.md`.

**Tests first:** `an_empty_file_opens_empty`, `a_missing_file_opens_empty`, `each_type_round_trips`, `keys_are_written_sorted`, `a_duplicate_key_is_corrupt`, `an_unknown_version_is_refused`, `a_truncated_file_is_corrupt`, `trailing_bytes_are_corrupt`, `an_unknown_type_byte_is_corrupt`, `text_that_is_not_utf8_is_corrupt`, `a_file_past_the_cap_is_refused`, `a_key_past_its_limit_is_refused`, `an_uppercase_key_is_refused`, `the_entry_bound_refuses_a_new_key`, `flush_replaces_the_file_whole`, `a_leftover_temp_file_is_ignored`, `settings_debug_prints_counts_only`; all on a temporary folder in the scratch area.

**Fails first:** `error[E0432]: unresolved import 'framebind_settings'`, then the round-trip assertion.

**Recorded breaks:** the duplicate check removed (`a_duplicate_key_is_corrupt` fails); the cap check removed (`a_file_past_the_cap_is_refused` fails).

**Done when:** the crate builds for every target in `rust-toolchain.toml` (`cargo check --target aarch64-apple-ios` and `x86_64-pc-windows-msvc` among its checks), its tests pass, the fuzz build passes (`RUSTFLAGS="--cfg fuzzing"` check in a scratch target folder) and a 600 s run of `settings_file` finds nothing.

### Task E7-2: Settings, opening under the app's folder and saving off the UI thread (D3) (size: M; tier: design judgment)

After E7-1 and E6-3 (`app_folders()`, `TestApp::with_host_values`). Q9.

**What it adds:** `Settings::open(name)` under `app_folders().no_backup()` (`NoFolders` when the host gave none); the shared state behind one lock (guideline 49: no save runs under it; the bytes are encoded under it and written after); the one pending save on core's `spawn` pool with its flag and dirty mark, the refused-`spawn` path and the worker path of the Architecture section's "Saving (Q9)"; `last_error()`; `flush` asserted off the UI thread (guideline 30). The crate docs: never a secret in settings; the file is plaintext; read once at start, cost bounded by the cap; folder paths are read again at every start (E6's rule), so nothing stores an absolute path. `docs/guides/building-an-app.md` gains "Settings" (open in the root's build, write from a handler, a switch kept across restarts).

**Files:** `crates/framebind-settings/src/` (the store and saver), its tests; `docs/reference/` (a new `framebind-settings.md` or a section of the crate docs; step 1 picks by the folder's pattern); `docs/guides/building-an-app.md`; `docs/architecture.md` §2 (the save job on the spawn pool) and §14 (one pending save); `CHANGELOG.md`.

**Tests first:** `open_reads_the_no_backup_folder` (`TestApp::with_host_values` over a temporary folder), `open_without_folders_is_no_folders`, `a_change_saves_once_off_the_ui_thread`, `changes_during_a_save_save_again`, `ten_changes_queue_at_most_one_save`, `a_failed_save_is_kept_as_last_error`, `flush_from_the_ui_thread_panics` (debug build), `a_full_spawn_queue_leaves_the_state_dirty`, `a_worker_change_queues_no_save`, `a_save_job_never_runs_twice_at_once`, `settings_read_in_the_root_build` (the value shows in the first frame), `a_clone_sees_the_same_state`.

**Fails first:** `error[E0599]: no function named 'open' found for struct 'Settings'`.

**Recorded breaks:** the dirty mark removed (`changes_during_a_save_save_again` fails); a save per change (`ten_changes_queue_at_most_one_save` fails).

**Done when:** the tests pass with exact save counts, the guide section is written, and §2 and §14 carry the save job and its bound.

### Task E7-3: The secure store, Rust half (D4) (size: L; tier: design judgment; crypto: strongest reviewer)

After Q1 to Q6, Q14 and Q7's yes for the member. Does not wait on E6. Its channel test switches to A2's getters once A2 is committed.

**What it adds:** crate `framebind-plugin-secure-store` at `plugins/secure-store/rust` (`#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`; metadata `kind = "plugin"`, `channel = "framebind.secure_store"`, `sensitive = true`, `max-message = 16512` or step 1's value; dependencies `framebind-core`, `zeroize`; `framebind-test` dev). `SecureStore`, `Secret`, `KeySecurity`, `SecureStoreError`, the name and size checks, the wire version 1 encoder (the encoded request a sensitive buffer, wiped once handed over) and strict decoder, `CALL_DEADLINE_MS`, the error-code table, `plugins/secure-store/wire-vectors.txt` (new), the `#[cfg(fuzzing)]` `fuzz_entry` and target `secure_store_reply` with `fuzz/seed-secure-store-vectors.sh`. Crate docs: the threat model's limits in full, the start-up pattern (fact 3), and "on Apple, Windows and Linux every call answers `Unavailable` in this version; never fall back to a plaintext file". Its own `public_api` test and record.

**Files:** `plugins/secure-store/rust/` (new), `plugins/secure-store/wire-vectors.txt` (new), `docs/public-api/framebind-plugin-secure-store.txt` (new); root `Cargo.toml` (member, the coordinator); `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/secure_store_reply.rs`, the seed script; `docs/architecture.md` §14 (`MAX_NAME_BYTES`, `MAX_SECRET_BYTES`, `MAX_SECRETS`, `MAX_MESSAGE_BYTES`, `CALL_DEADLINE_MS`); `CHANGELOG.md`.

**Tests first:** `a_put_sends_one_sensitive_call`, `a_get_returns_the_secret`, `a_get_of_no_blob_is_none`, `an_empty_name_is_refused`, `a_name_with_a_slash_is_refused`, `a_name_starting_with_a_dot_is_refused`, `an_uppercase_name_is_refused`, `a_name_past_64_bytes_is_refused`, `an_empty_secret_is_refused`, `a_secret_past_the_cap_sends_nothing`, `each_error_code_maps_to_its_error`, `an_unknown_error_code_is_bad_message`, `an_unknown_reply_version_is_bad_message`, `a_truncated_reply_is_bad_message`, `trailing_reply_bytes_are_bad_message`, `a_returned_secret_past_the_cap_is_refused`, `an_unknown_security_level_is_bad_message`, `no_half_answers_unavailable`, `a_cancelled_call_answers_cancelled`, `a_call_from_the_ui_thread_panics`, `secret_debug_prints_the_length_only`, `a_dropped_secret_is_wiped` and `the_sent_request_is_wiped` (`free_spy`), `vectors_decode_and_encode`, `the_channel_matches_the_metadata`.

**Fails first:** `error[E0432]: unresolved import 'framebind_plugin_secure_store'`, then the vector assertion.

**Recorded breaks:** the name check removed (`a_name_with_a_slash_is_refused` fails); the wipe of a dropped `Secret` removed (`a_dropped_secret_is_wiped` fails); the reply cap removed (`a_returned_secret_past_the_cap_is_refused` fails).

**Done when:** the tests pass, the crate builds for every target, the fuzz build passes and a 600 s run of `secure_store_reply` finds nothing, and the reviewer has checked the crate docs against this plan's threat model.

### Task E7-4: The secure store, Kotlin half: the key and the blobs (D4) (size: L; tier: design judgment; crypto: Opus high implementer, strongest reviewer)

After E7-0, E7-3 (the wire and vectors), Q1 to Q6, Q14 and Q7's yes for the module.

**What it adds:** module `:plugin-secure-store` at `plugins/secure-store/android` (`build.gradle.kts` as `:plugin-https`'s, with `wire-vectors.gradle.kts`; package `dev.framebind.plugin.securestore`; manifest with no permission). `SecureStorePlugin` (the companion constants; `runsOnMain` false; `concurrency` 1; a named one-thread executor `framebind-secure-store` if the bridge's pool is not used, guideline 72). `KeySource` (the seam) with `AndroidKeySource` (the alias, the spec of Q2, made on the first `PUT` when absent; `KEY_SECURITY` from `KeyInfo` through `SecretKeyFactory` with the `AndroidKeyStore` provider, as `KeyInfo.java:45` shows, with E7-0's level rule) and, in the tests, a software key source. `BlobCodec` (the Q4 layout and associated data, plain Kotlin), `BlobFiles` (given its folder as a `java.io.File`: the plugin passes `PluginHost.activity.noBackupFilesDir` in `onAttach`, and the JVM tests a temporary folder, since `Activity` is a stub there; the temporary file, sync and rename, the leftover sweep, the `MAX_SECRETS` count), the request reader with the name and size checks repeated, the reply writer, the error mapping from E7-0's table, the zero-fills. `KeySpecValues`: the key's size, mode, padding, purposes and flags as plain values that `AndroidKeySource` passes to the builder, so the JVM tests check them (the builder itself is a stub on the JVM; the phone checks the result in E7-9). No logging.

**Files:** `plugins/secure-store/android/` (new: `build.gradle.kts`, `src/main/AndroidManifest.xml`, `SecureStorePlugin.kt`, `KeySource.kt`, `AndroidKeySource.kt`, `KeySpecValues.kt`, `BlobCodec.kt`, `BlobFiles.kt`, `RequestReader.kt`, `ReplyWriter.kt`, tests); `android/settings.gradle.kts` (two lines, the coordinator); `docs/guides/writing-a-plugin.md` only if a pattern is new (step 1 decides; the Keystore seam may be one paragraph).

**Tests first** (JVM, software key, temporary folder): `aPutThenGetReturnsTheSecret`, `twoPutsUseDifferentIvs`, `aFlippedCiphertextByteIsCorrupt`, `aFlippedTagByteIsCorrupt`, `aFlippedIvByteIsCorrupt`, `aBlobRenamedToAnotherNameIsCorrupt`, `aBlobSealedByAnotherKeyIsCorrupt`, `aTruncatedBlobIsCorrupt`, `anUnknownVersionByteIsCorrupt`, `anUnknownKeyIdIsCorrupt`, `aMissingKeyIsKeyLost`, `getNeverMakesAKey`, `putMakesTheKeyOnce`, `aMissingBlobIsNotFound`, `deleteReportsWhetherABlobWasThere`, `clearDeletesEveryBlobAndTheKey`, `aKeystoreFailureIsUnavailable`, `aFailedWriteKeepsTheOldBlob`, `aLeftoverTempFileIsRemoved`, `theStoreRefusesANameOverTheBound`, `badNamesAndSizesAreRefusedAgain`, `everySecretArrayIsZeroFilled`, `anExceptionMessageNeverCrosses`, `theKeySpecValuesAreThePlans`, `theVectorsMatch`, `noLoggingInTheModule`.

**Fails first:** `Unresolved reference: SecureStorePlugin`.

**Recorded breaks:** the associated data dropped (`aBlobRenamedToAnotherNameIsCorrupt` fails); `get` allowed to make a key (`getNeverMakesAKey` fails); a zero-fill removed (`everySecretArrayIsZeroFilled` fails).

**Done when:** `:plugin-secure-store:testDebugUnitTest` passes, the reviewer has checked every row of "Failure modes" against a test, and what only a real Keystore shows is listed for E7-9.

### Task E7-5: Publishing and records for the two crates and the module (size: M; tier: several files)

After E7-2 and E7-4, on the HTTPS plugin's pattern (its section 4) and E6-11's.

**What it adds:** for `framebind-settings` and `framebind-plugin-secure-store`: `description`, `repository`, `readme`, `keywords`, `categories`, their own `publish`, `LICENSE-MIT` and `LICENSE-APACHE` copies, a short README (how an app adds it; for the plugin: no permission, what other platforms answer, the limits); `cargo package -p <crate> --list` shows them. For `:plugin-secure-store`: `maven-publish` and `signing`, `singleVariant("release") { withSourcesJar() }`, the publication `release` (`artifactId` `plugin-secure-store`), `apply(from = ...)` of `release-publication.gradle.kts` and `publishing.gradle.kts`, and a `ReleasePublicationTest`. `android/gradle/verification-metadata.xml` regenerated only if the build resolves a new artifact (none is expected); a new entry is a finding.

**Files:** the two `Cargo.toml`s, READMEs and licence files; `plugins/secure-store/android/build.gradle.kts`; its `ReleasePublicationTest`. **Tests first:** the `ReleasePublicationTest`, which fails on the missing publication. **Done when:** step 8 with the module passes and `cargo package --list` shows the licence files; nothing is uploaded.

### Task E7-6: The gallery's Storage cards (D3, D4) (size: M; tier: several files)

After E7-2 and E7-4; Q7's yes for the gallery lines. One agent at a time in `crates/framebind-gallery/src/plugins/mod.rs` with E6-12.

**What it adds:** on the Plugins page, after the existing cards (no earlier label moves): a **Settings** card (a switch and a counter kept across restarts, the file's entry count); a **Secure store** card with fixed test bytes, never a real secret (Put 32 bytes, Put 16 KiB, Get, which shows the length and a 32-bit sum, the same plain loop as the twin's; Delete; Clear; the key's security level; each error shown by its fixed name). A lab start `open=storage` in `framebind-gallery-android`'s lab mapping is not added: the timing runs from buttons on the card ("Run 10"), which show the median of each operation, read by hand in E7-9. The gallery's `framebind-app.properties` gains the plugin entry (no permission key), `android/gallery/build.gradle.kts` the module, `MainActivity.kt` the plugin, `crates/framebind-gallery/Cargo.toml` the two crates.

**Files:** `crates/framebind-gallery/src/plugins/storage/` (new), `plugins/mod.rs`, `Cargo.toml`, `src/tests/`; `android/gallery/framebind-app.properties`, `build.gradle.kts`, `MainActivity.kt`; `AGENTS.md`'s gallery rows through the coordinator.

**Tests first:** `the_switch_is_kept_across_a_reopen`, `the_counter_is_kept_across_a_reopen`, `put_sends_the_fixed_bytes` (`TestNative`), `get_shows_the_length_and_sum`, `each_error_shows_its_name`, `unavailable_shows_without_a_half`, `storage_cards_rest_without_frames`, `a_settings_change_costs_its_pinned_count` (exact heap count of the UI-thread side; the save runs on the pool).

**Fails first:** `error[E0433]: failed to resolve: could not find 'storage' in 'plugins'`.

**Recorded breaks:** the card reads the setting once at build and never again (`the_switch_is_kept_across_a_reopen` fails).

**Done when:** the gallery tests pass, the generated plugin metadata test (`:gallery:testDebugUnitTest`) passes with the new entry, and `aapt2 dump permissions` on the debug APK lists the same permissions as before this task.

### Task E7-7: The Compose twin's Storage page (D3, D4) (size: M; tier: several files)

Can start once E7-4's `KeySpecValues` and E7-2's types are settled; independent of the gallery's files. One agent at a time in `StartScreen.kt` with E6-13 and E4-13.

**What it adds:** `StorageScreen.kt` and `StorageModel.kt` in the twin, opened with `--es open storage`: the same cards made with direct platform calls: `SharedPreferences` (`edit().putBoolean`, `commit()`) for the settings card and its timing; `KeyGenParameterSpec` with the same values, `KeyGenerator`, `Cipher` `AES/GCM/NoPadding` with the same associated data layout, the same fixed bytes, the same sum, and `KeyInfo` read through `SecretKeyFactory` for the card's key facts. The sum, the associated data and the medians are plain Kotlin with unit tests (the sum against a fixed byte string the gallery's test uses too).

**Files:** `benchmarks/android-compose/app/src/main/java/dev/framebind/composetwin/StorageScreen.kt`, `StorageModel.kt` (new), `StartScreen.kt`, tests (`StartScreenTest`, `StorageModelTest`), the twin's README rows.

**Tests first:** `storageOpensTheStorageScreen` (`Screen.STORAGE` unresolved), `StorageModelTest`'s sum, associated data and median cases.

**Done when:** the twin's line of "Verify a change" step 8 passes.

### Task E7-8: Files and the database recipe (D2, D5) (size: S; tier: several files)

Text can start now; the build check after Q11.

**What it adds:** `docs/guides/building-an-app.md`, a "Storage" part beside E6-3's "Files and folders": which folder for what (`no_backup()` for the app's own data, `cache()` for what may be deleted, `files()` with its backup note), relative paths only, write to a temporary file and rename, everything plaintext at rest, settings (E7-2) and secrets (E7-3) and when to use which; and "A database": a Rust database crate (Q11 names it) with its file under `no_backup()`, opened from a worker, never on the UI thread, plaintext at rest, and how an app that encrypts fields keeps its key as one secret in the secure store (and that the key then lives in its Rust memory, its own threat model). The build check: a scratch crate in `.superpowers/sdd/scratch/essentials-e7-8/`, outside the workspace, with the recipe's code, built with `cargo ndk -t arm64-v8a build` and the app's link flags (`-Wl,--no-undefined`, as `crates/framebind-gallery-android/build.rs`), its result and the crate's version recorded in `docs/README.md`'s "Guide examples compiled"; the scratch folder deleted after.

**Files:** `docs/guides/building-an-app.md`, `docs/README.md`. **Tests:** the build check is the test; a failure is written up for the maintainer with the linker's first error line. **Done when:** the guide parts read what the code does and the check's result is recorded.

### Task E7-9: The phone session (every row) (size: M; tier: several files; needs the phone; crypto items: strongest reviewer)

**Only with the maintainer's word that the phone is free** (rule 16), after E7-6 and E7-7. Release builds of the gallery and the twin; item 5 needs a debug build of the gallery for `run-as`. Each item the gallery against the twin's direct call, touch and look only (rule 15):

1. **Key facts:** both cards show size 256, GCM, no padding, user authentication off and the same security level on the Poco; recorded.
2. **Round trips:** 32 bytes and 16 KiB: put, get, same length and sum in both apps; after a force stop and a restart, get still matches.
3. **Errors:** delete then get answers none; clear then get answers none and the key level reads none until the next put.
4. **Timing (Q12):** 10 runs each of put and get at 32 bytes and 16 KiB, and of the settings read of 512 entries and one durable change, medians against the twin's; a reading behind native is an open defect or a recorded exception (rule 17).
5. **A lost key:** in the debug build, copy a blob out with `run-as`, clear, copy it back, get: `KeyLost`. A byte changed in a blob with `run-as`: `Corrupt`.
6. **Uninstall:** reinstall the gallery, then get: none (whether the old key and files went with the uninstall, recorded against E7-0 item 4).
7. **Settings:** the switch and counter kept across a force stop.

Recorded in `benchmarks/results/android/<date>-poco-essentials-storage.md` with a verdict per item. Every setting changed on the phone is restored and checked before the session ends; the debug build is replaced by the release build at the end.

**Done when:** the results file holds a verdict per item and each mismatch has its defect.

### Task E7-10: Closing docs (size: S; tier: several files)

After every other task. `docs/security.md`: line 5 rewritten; a section "Settings and secrets" (what is encrypted where, the defaults, no switch, the limits of this plan's threat model in the page's voice); "What the framework cannot protect" gains the key's use by code running as the app, rollback, plaintext names and the Keystore's own buffers. `docs/decisions.md`: entries for the answers to Q1 to Q14 (a D-PLUGIN entry for the plugin as built and a D-SEC entry for its threat model; ids settled when written). `docs/status.md`, `docs/roadmap.md` (R-OFF-1 split: secure storage built, biometrics after 0.1.0; R-OFF-4's preferences part; the storage row at `:99`), the inventory's rows D2, D3, D4, D5, X15 and the E7 lane row, `docs/flutter-parity.md` (`:460`, `:461`, `:462`, `:489`), `docs/parity-completion.md`, `docs/README.md` (this plan's row). "Verify a change" in full; `git status` shows only this plan's files. **Done when:** every doc named reads what the code does, and every step of "Verify a change" passes.

## Order and parallel work

| Task | What | Size | Tier | Starts after | Waits for | Phone |
| --- | --- | --- | --- | --- | --- | --- |
| E7-0 | Desk probes | S | design | now | nothing | no |
| E7-1 | Settings file and decoder | M | design | now | Q7 (member, fuzz target), Q8, Q10 | no |
| E7-2 | Settings open and save | M | design | E7-1 | E6-3 committed; Q9 | no |
| E7-3 | Secure store, Rust | L | design, crypto | E7-0 | Q1 to Q6, Q14, Q7 (member, fuzz target); A2's commit for the channel test's getters (a table until then) | no |
| E7-4 | Secure store, Kotlin | L | design, crypto | E7-0, E7-3 | Q1 to Q6, Q14, Q7 (module) | no |
| E7-5 | Publishing and records | M | several files | E7-2, E7-4 | none | no |
| E7-6 | Gallery cards | M | several files | E7-2, E7-4 | Q7 (gallery lines); E6-12's turn in `plugins/mod.rs` | no |
| E7-7 | Compose twin page | M | several files | E7-2, E7-4 (names) | `StartScreen.kt`'s turn | no |
| E7-8 | Files and database guide | S | several files | now (text) | Q11 (build check) | no |
| E7-9 | Phone session | M | several files | E7-6, E7-7 | the maintainer's word | **yes** |
| E7-10 | Closing docs | S | several files | all | none | no |

**Can start now:** E7-0 and E7-8's text; E7-1 once Q7, Q8 and Q10 are answered. The crypto pair E7-3 and E7-4 waits on the rule 4 answers.

**Lanes inside the plan:** settings (E7-1, E7-2); the secure store (E7-3, E7-4); both join at E7-5, E7-6 and E7-7. The two lanes share no source file, so they run side by side.

**Against the other lanes:** no host, core, Apple, desktop, build-logic or text file is touched. E7-2 is the only task that waits on another lane's code (E6-3). The shared Gradle, properties, `MainActivity.kt`, gallery and twin files go through the coordinator's ledger, one agent at a time.

**Task count against the inventory:** 11 tasks against the inventory's 10 for the full form with biometrics. Without biometrics the lane drops the prompt and its page; it adds the desk probe (E7-0), the split of the settings crate into its file and its saver, the split of the plugin into its two halves and a publishing task (the HTTPS plan's shape), and the database recipe's build check.

## Open questions, with recommendations

**Answered by the maintainer (2026-12-15):** the secure store's crypto design, questions 1 to 6 and 14, approved under rule 4 ("Yes, approve"); the build edits and the database recipe, questions 7 and 11, approved under rules 4 and 3 ("Yes, approve"). Questions 8 to 10 (the settings store) and 12 and 13 (the measures and later work) are with the maintainer for review: no task that rests on them starts until they are answered.

- **Q1 [rule 4]. The wire and who holds the blobs.** Recommended: (a) by name (put, get, delete, clear, key facts) on the wire, with the Android half owning its blob files and the key never leaving the Keystore; each later platform half uses its own store (the Architecture table). This departs from D-PLUGIN-15 (files in the app's own folders belong in Rust; a small Kotlin side): the blob files and the encrypted format are Kotlin code, so the answer is recorded as an exception to D-PLUGIN-15. Alternatives: (b) seal and open bytes with Rust owning one file format for every platform (Apple and Linux then cannot use their own stores without an extra key and an AEAD crate); (c) a Keystore-wrapped data key unwrapped into Rust, which puts the key in Rust memory and needs an AEAD crate (rule 3), rejected.
- **Q2 [rule 4]. The cipher and the key.** Recommended: AES-256-GCM, a 128-bit tag, the 12-byte IV the Keystore makes (randomized encryption required), one key per app under the alias `framebind.secure_store.key1`, encrypt and decrypt purposes only, no user authentication, made on the first put and never on a get; hardware-backed where the phone has a trusted environment (that the Keystore picks it with no StrongBox flag: unverified here, read on the phone in E7-9 item 1), no StrongBox in 0.1.0 (it is after 0.1.0 in the inventory's section 3.4 with biometrics).
- **Q3 [rule 4]. The unlocked-device requirement.** Recommended: off in 0.1.0, stated as a limit. The platform's own docs list four bugs of `setUnlockedDeviceRequired(true)` in Android 12 to 14, among them keys deleted when the screen lock is removed, and on API 30 symmetric encryption is not restricted by it (`KeyGenParameterSpec.java:1725-1771`); 0.1.0's minimum is API 30 (`android/gallery/build.gradle.kts:52`). After 0.1.0: an opt-in honoured on API 35 and later. The alternative: on wherever available, with its key loss on Android 12 to 14.
- **Q4 [rule 4]. The blob format, version 1.** Recommended: a version byte (1), a key-id byte (1; X15 adds 2 without a format change), the 12-byte IV, the ciphertext with its 16-byte tag; associated data `framebind.secure_store`, a 0 byte, the version, the key id, the name's length and the name; one file per name, `<name>.blob` in `noBackupFilesDir/framebind-secure-store/`; names of 1 to 64 bytes of `a-z0-9._-` not starting with `.`; secrets of 1 to 16,384 bytes; at most 256 names. The alternative: no key-id byte (X15 then needs version 2).
- **Q5 [rule 4]. Key loss and erasure.** Recommended: `get` with the key missing answers `KeyLost` and never makes a key; a failed tag answers `Corrupt`; a Keystore error answers `Unavailable`; nothing ever falls back; `put` after a loss makes a new key; `clear` deletes every blob and then the key. The alternative: `put` refuses after a loss until the app calls `clear` (safer against mixing old and new blobs, one more step for the app).
- **Q6 [rule 4]. What crosses JNI.** Recommended: the plaintext crosses once each way over the sensitive channel, zero-filled in Kotlin and wiped in Rust; the ciphertext never crosses (it stays in Kotlin's files). Recorded limit: the Keystore's own decrypt buffer and binder buffers hold plaintext that nothing wipes.
- **Q7 [rule 4]. The build edits, as one ask.** Two Cargo members (`crates/framebind-settings`, `plugins/secure-store/rust`); one Gradle module `:plugin-secure-store` and its two `settings.gradle.kts` lines; its Maven publication; two fuzz targets (`settings_file`, `secure_store_reply`) with `fuzz/Cargo.toml`, `fuzz/Cargo.lock` and two seed scripts; the gallery's module dependency, plugin entry (no permission key), `MainActivity.kt` line and two crate dependencies. No new third-party dependency, no `build-logic` change, no manifest permission. Recommended: yes, each edit made by the coordinator through the release ledger when no other edit is in flight in that file.
- **Q8. Where settings live.** Recommended: a crate of its own, `framebind-settings`, on core only, like `framebind-motion`, with guideline 22's app-crate line gaining it; it keeps file code out of core, which has none today. The alternative: a module `framebind_core::settings` (no new crate to publish, file code in core).
- **Q9. Settings at start and when they save.** Recommended: `Settings::open` reads the file on the UI thread during the root's build (one read bounded by 64 KiB), because an app needs its theme and first-run flags to build its first screen; every save runs on core's spawn pool, at most one pending; `flush` blocks and is refused on the UI thread. The alternative: an asynchronous open whose value arrives after the first frame.
- **Q10. The settings file format, version 1.** Recommended: the versioned binary layout of the Architecture section, plaintext, strict, no checksum, with an unknown version refused (never rewritten); it freezes with 0.1.0. The alternative: a text format (no parser crate is in the workspace; a hand-written one is more code to fuzz).
- **Q11 [rule 3]. D5's recipe crate and its build check.** Recommended: `rusqlite` with its `bundled` feature (the database the first-party app plans, `flutter-parity.md:489`), built once for `aarch64-linux-android` in a scratch crate outside the workspace and deleted after, its version recorded; nothing enters `Cargo.lock`. The alternative: a pure-Rust database crate (no C build to check), or no build check (the recipe unchecked).
- **Q12. Rule 17 for settings and the store's timing.** Recommended: measure both in E7-9 against the twin's `SharedPreferences` and direct Keystore calls (a few button runs in a session already planned), and record a reading behind native as rule 17 says. The alternative: the direct-call test only, with the timings "built, not measured" in the release notes.
- **Q13. X15, StrongBox and the first-party app.** Recommended: confirm X15 and StrongBox after 0.1.0, designed later on the key-id byte (a second key bound to `BiometricPrompt` with a `CryptoObject`, `USE_BIOMETRIC` in that plugin's manifest); record that the first-party app's milestone 1d (D-SEC-06) needs them, so its order against the release is the maintainer's.
- **Q14 [rule 4]. Reporting the key's strength.** Recommended: `key_security()` reports `Software`, `TrustedEnvironment`, `StrongBox` or `Unknown` (from `KeyInfo`), and the store refuses nothing by default, so an app that requires hardware decides. The alternative: refuse to make a software key (no store at all on such phones).

## Edits for the coordinator

These follow from this plan and are not made by it:

1. **The Apple release plan (claude1).** AR15b (E6's) sets `app_folders()` on Apple; with it, `framebind-settings` works on the iPhone and the Mac in 0.1.0, and without it `Settings::open` answers `NoFolders` there. The secure store answers `Unavailable` on Apple in 0.1.0 (question 6); the release notes say so. Its later Apple half is a Rust platform half in `plugins/secure-store/apple` over Keychain items (after part A's A3; after 0.1.0).
2. **The Windows and Linux hosts plan (claude4).** The secure store answers `Unavailable`; settings work once a desktop host sets folders. Later halves are Rust platform halves (Credential Manager or DPAPI, the Secret Service; unverified here), after 0.1.0.
3. **The SDK plan (lane S, claude2).** The published-plugin table of `framebind add --plugin` gains `secure-store` (`framebind-plugin-secure-store`, `dev.framebind:plugin-secure-store`, `dev.framebind.plugin.securestore.SecureStorePlugin`, no permission); `framebind add` of the settings crate is a plain `cargo add`.
4. **The release plan.** The published set gains `framebind-settings`, `framebind-plugin-secure-store` and `dev.framebind:plugin-secure-store`, each crate after `framebind-core`; exit test X gains an outside app that adds both and builds; E7's tasks and E7-9 join the 0.1.0 lanes; the release notes' "built, not measured" list gains what Q12 leaves unmeasured, and their "not in 0.1.0" list gains biometrics, StrongBox and the secure store on Apple and desktop.
5. **`AGENTS.md`.** Map rows for `crates/framebind-settings`, `plugins/secure-store/*`; rule 9's `forbid` list gains both crates; rule 12 and the public-API Commands row gain both records; guideline 22's app-crate line gains settings (Q8); the Kotlin unit test Commands row and "Verify a change" step 8 gain `:plugin-secure-store:testDebugUnitTest`; the fuzz row gains `settings_file` and `secure_store_reply` and their `cfg(fuzzing)` check.
6. **The images lane and D-SCOPE-29 (4)'s spec.** The picture disk cache keeps its data key as one 32-byte secret in this store; its AEAD crate and the key's life in Rust memory are that spec's (rule 3, rule 4).
7. **The first-party app.** Its milestone 1d's key design (D-SEC-06) is not met by 0.1.0's store (Q13); its adapter, if it uses the store for the refresh token's kind of key, is its own crate in `../mobile/`.
8. **E6's plan.** Its line "a file under any of the three is plaintext to a backup (where allowed)" (`:58`) reads, after this plan: allowBackup is always off in a Framebind app; device transfer follows the app's data-extraction rules, whose content the Gradle plugin does not check.
9. **The inventory.** The E7 row: rows as this plan forms them (a settings crate, a secure-store plugin without biometrics, docs for D2 and D5), "a Compose Storage page", 11 tasks.

## Execution notes

- **Apple, Windows and Linux are part of 0.1.0 (the maintainer, 2026-12-23 and 2026-12-24).** The D4 row, "Out of scope", the error table's "No half" row, limit 8, fact 2, the architecture table's "later" columns and the line on D-OSS-20 say that there is no secure store off Android in 0.1.0. That is replaced: `framebind-plugin-secure-store` brings its Apple and desktop halves in 0.1.0, as Rust platform halves in `plugins/secure-store/apple` and `plugins/secure-store/desktop` ([spec](../specs/2026-12-23-plugin-halves-apple-desktop.md) §12 and §13.4). This plan has no task for them. They are planned here before they are built, with their own threat model, since they hold keys. The desktop direction is [D-DESKTOP-06](../decisions.md#d-desktop-06)'s: a TPM key with DPAPI as the fallback on Windows, the Secret Service on Linux.
- **With no half registered** the answer stays `Unavailable` and never a plaintext file: every host answers such a call `Missing` at once.
