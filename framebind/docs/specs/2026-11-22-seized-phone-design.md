# The seized phone: protection at the framework's own level (design)

**Date:** 2026-11-22
**Status:** design, not approved, nothing built. The maintainer asked for this piece of work on 2026-11-22: every app built on Framebind gets protection against a seized phone and commercial forensic extraction by default, at the framework's level (the maintainer: the scope is the framework, not one app). The three groups and the `strict` profile in §3 were decided with him on 2026-11-22; their details here are proposals. Order of work, decided by the maintainer on 2026-11-22: the 19 tasks of part S are built first; the nine pieces of this spec start after all 19 are finished (§16). The design of all nine is written in full now. Every point that touches cryptography, key handling or a stored format waits for his explicit yes (§17).
**Surfaces:** a new crate for sealed storage (proposed, §4.2), `framebind-core` (a port and the level reader), `framebind-android` and the Kotlin host (`:host`), `android/build-logic` (the settings and the manifest rules), the gallery (opt-in pages for phone checks), `docs/security.md` (part S task 18). iOS and desktop appear as design paragraphs only: nothing on them is scheduled.
**Read first:** [`2026-11-19-security-hardening.md`](2026-11-19-security-hardening.md) (part S, the spec) and its plan [`../plans/2026-11-19-m25-s-security-hardening.md`](../plans/2026-11-19-m25-s-security-hardening.md); [`../../AGENTS.md`](../../AGENTS.md) rules 3, 4, 7 to 9, guidelines 23 to 25, 30, 36 to 38, 63, 65, 69, 73, 76; [`../decisions.md`](../decisions.md) D-SEC-01 to D-SEC-08, D-SCOPE-22, D-SCOPE-23, D-PLUGIN-15, D-ANDROID-01; [`2026-11-09-rust-native-clients-design.md`](2026-11-09-rust-native-clients-design.md) §7; the ledgers `../../../.superpowers/sdd/2026-11-19-framebind-security-audit.md`, `2026-11-19-grapheneos-research.md` and `milestone-2-5-decisions.md` (its last section).

Paths are relative to `framebind/` unless they start with `../`. **(proposed)** marks a name or behaviour that does not exist. Every other code name was checked with `grep` on 2026-11-22, or read in the file named beside it; other agents edit `framebind-core`, `framebind-render`, `framebind-widgets` and `framebind-gallery` while this is written, so a plan reads each file again. Platform facts carry one of three marks:

- **(read)**: a primary source read for this spec: the Android SDK's android-36 sources and the NDK 30.0.16248370 headers on this machine, AOSP at `android16-release`, developer.android.com, source.android.com, learn.microsoft.com, support.apple.com, or a dated article or report fetched in full.
- **(secondhand)**: a report of a document nobody here has read in full: a forum member's transcription of a leaked slide, or a paywalled article known through its free part and other outlets.
- **(not confirmed)**: a search summary only, a source that refused the fetch, or an inference. A claim with this mark is never stated as fact.

No sentence here claims protection against a named tool. A tool's ability is stated only with its source.

## Summary

A phone taken by the police, a border guard or a thief can be copied, unlocked by an exploit, or kept powered until its owner is forced to unlock it. Commercial forensic tools sell exactly that. Part S makes the app's memory hold secrets for as short a time as possible. This spec adds what Part S does not cover: what the app keeps on disk, which keys can open it, when those keys exist, and what the user and the developer can learn about the phone. Nine pieces, all framework features:

1. **Sealed storage.** The app saves through the framework, and everything saved is ciphertext under a key held in the phone's security hardware (StrongBox where present, the TEE otherwise). A copied disk is ciphertext; a copy restored on another phone cannot open it.
2. **Auth-bound keys.** Keys that work only while the phone is unlocked, or only for some seconds after the user proves presence, or only with a fresh fingerprint or PIN for each use.
3. **App lock.** Lock on a timeout, on leaving the app, on screen off. Lock means the data key and the decrypted text are destroyed, not hidden behind a cover. Opt-in; an app can stay signed in while its data key is still bound to the hardware (D-SCOPE-22).
4. **No plaintext files.** Backup and device transfer off, no cache, log or temporary file with content, nothing that runs before first unlock, manifest facts checked by the build.
5. **Device integrity.** Hardware key attestation read on the phone: boot state, bootloader lock, patch level, the key store's security level. A typed answer; the app decides.
6. **Debug and extraction signals.** Debugger attached, tracer, USB debugging, developer options, debuggable build. A typed answer, and a release build that refuses to run under a debugger.
7. **Duress features.** A second PIN that wipes or opens an empty space, a wipe after N wrong tries, a wipe after N days with no unlock. Opt-in, with their risks.
8. **Panic wipe.** One call destroys the hardware keys, so the data cannot be decrypted afterwards, within the limits stated in §12.
9. **Proof for the user.** The public security page states, per phone state, what is protected and what is not.

The default rule (§3) puts each protection in one of three groups: always on, on unless the developer turns it off by a named line, or off unless the app turns it on. A `strict` profile turns the third group on with safe values and locks the second on.

What no app can do, and this spec does not claim: keep data from someone who has the phone unlocked and the app open; keep data from an exploit that runs with the operating system's rights while the data key is in memory; erase flash so that nothing can be recovered by a lab with the chips. §2.5 and each piece's "Honest limit" state these.

## 1. Scope and decisions already made

| Decision | Source |
| --- | --- |
| The scope is Framebind: every app built on it gets the protection, not only the first-party app | The maintainer, 2026-11-22 (`milestone-2-5-decisions.md`, last section) |
| Nine pieces, as listed in the summary | Same |
| Three groups plus a `strict` profile; "a release build refuses to run under a debugger" is group 2, not group 1 | Same |
| Part S tasks 1 to 19 are built first; the nine pieces start after all 19 are finished | The maintainer, 2026-11-22, through the coordinator |
| Each piece gets an iOS paragraph and a desktop part (macOS first, then Windows and Linux), design-level only | Same |
| Sealed storage is the "Keystore storage slice" approved for design earlier (2.5 decision 1 (b)): its design needs his approval before code | D-SCOPE-21; [milestone 2.5 spec](2026-11-17-milestone-2-5-first-real-slice.md) §18 decision 1 |
| The first-party app does not force a sign-in by time or on phone lock | D-SCOPE-22 (confirmed 2026-11-21) |
| Rust first for platform access; a Kotlin half only where Android offers the capability in Java alone, which includes the Keystore and biometrics | D-PLUGIN-15; guideline 25 |
| Kotlin holds no app logic, never logs, keeps no keys | D-ANDROID-01; guideline 38; rule 73 |
| No Play Integrity, no Google service in the framework (a new third-party data flow); an app may add one itself | The brief, 2026-11-22; root `CLAUDE.md` §3 |
| No GrapheneOS test phone before the first public release | The maintainer, 2026-11-19 (`milestone-2-5-decisions.md`) |

Out of scope: the first-party app's own key formats and its account key (`../mobile/docs/specs/`); the network and the server; the app's sign-in flow. Where this spec meets them (the sealed blob of D-SEC-06), §5.9 says how.

## 2. Threat model

### 2.1 Phone states and app states

Three phone states, as forensic vendors and the projects that study them use the words:

| Phone state | What it means on Android 11 to 16 |
| --- | --- |
| **BFU**: before first unlock | Powered on (or restarted) and not unlocked since. Credential-encrypted (CE) storage, where apps keep their files, is locked; only device-encrypted (DE) storage is readable, and only by code marked direct-boot aware (**read**: source.android.com "File-based encryption": CE storage is "only available after the user has unlocked the device"). |
| **AFU**: after first unlock, locked | Unlocked at least once since the restart, now locked. CE storage stays readable: "Android decryption keys remain in memory at all times after 'first unlock'" (**read**: Zinkus, Jois, Green, "Data Security on Mobile Devices", Johns Hopkins, arXiv 2105.12613, May 2021). The app's process may still run. |
| **Unlocked or compelled** | The phone is unlocked, by its owner, by force, by a court order, or with a known PIN. Everything the user can see, the holder can see. |

Inside one phone state, the app's own state changes what an attacker finds:

| App state | Data key in the app's memory | Notes |
| --- | --- | --- |
| Process not running | No | The phone killed it, or it never ran since the restart |
| Running in the background, not locked | Yes, today (D-SCOPE-22 keeps the session while the process lives) | Part S wipes text caches and GPU buffers on background (G1, G5); the app's own state is the app's |
| App-locked (piece 3) | No | Lock destroys the data key and the decrypted text |

The pieces below say what they change in each cell of this phone state by app state grid.

### 2.2 What forensic tools are publicly documented to obtain

The class of tools: Cellebrite UFED and Premium, Magnet GrayKey, MSAB XRY. They need the phone in hand: "anything involving Cellebrite starts with someone else physically holding your device in their hands" (**read**: Signal, "Exploiting vulnerabilities in Cellebrite UFED and Physical Analyzer from an app's perspective", 2021-04-21). The table lists what public sources say, with their dates; a blank means no public source was found.

| Source (date) | What it says | Mark |
| --- | --- | --- |
| Signal (2021-04-21) | UFED is "essentially a frontend to `adb backup` on Android and iTunes backup on iPhone, with some additional parsing"; Signal data was "extracted from an unlocked device in the Cellebrite user's physical possession" | read |
| Amnesty International Security Lab (2025-02-28), on a Samsung Galaxy A32 seized in Serbia on 2024-12-25 | A Cellebrite exploit chain through emulated USB devices (a webcam, sound cards, a touchpad, a mouse, "emulated in software via a Cellebrite hardware dongle") "enabled Cellebrite customers with physical access to a locked Android device to bypass an Android phone's lock screen"; the attack ran before first unlock; the logs show root access and "phone screen unlocked". One of the bugs, CVE-2024-53104, was fixed in the February 2025 Android Security Bulletin | read |
| Amnesty International, "A Digital Prison" (2024-12-16) | Cellebrite products "widely misused to extract data from mobile devices belonging to journalists and activists" in Serbia | read (quoted in the 2025-02-28 report) |
| MSAB, XRY 10.11.1 release (2024-10-30) | "Brute force and extract the latest and most secure Samsung S24 series devices"; "Enhanced support for BFU brute forcing for Samsung Exynos A-Series devices" | read (vendor) |
| MSAB, Q3 2025 release (2025-10-01) | "BruteStorm Surge", brute force that "leverages the power of GPUs to crack long passcodes"; the page names no device or operating system, and does not say whether it works offline | read (vendor) |
| Magnet Forensics (2024-01-11) | "Graykey supports full access for Google Pixel Series 6 and 8", including GrapheneOS "up to the latest release"; "full access" is not defined on the page | read (vendor) |
| 404 Media, leaked GrayKey documents (November 2024), as summarised by Bruce Schneier (2024-11-26) | GrayKey's Android results vary by device; on the Pixel 9 it gets partial data in AFU | secondhand |
| 404 Media, leaked Cellebrite support matrices (2024-07-17, Joseph Cox) | The Android matrix shows what handsets and versions Cellebrite can access; the details are behind a paywall | secondhand |
| Cellebrite's "Android OS Access Support Matrix", screenshotted from a sales call and reported by 404 Media (late October 2025) | As a forum member transcribed the blurry screenshot: stock Pixel 6 to 9, BFU "Yes", AFU "FFS Yes" (full file system extraction), unlocked "FFS Yes", brute force "No" everywhere; GrapheneOS on Pixel 6 to 8 only up to late-2022 patch levels; GrapheneOS on Pixel 9, BFU "No" and AFU "No", unlocked "FFS Yes, up to late 2024 SPL" | secondhand |
| Cellebrite's Premium page and a 2026 Cellebrite blog | Search summaries quote AFU and BFU access to locked Android devices "protected with the latest encryption" and full file system extraction on newer Android models; both pages refused the fetch (HTTP 403) | not confirmed |
| GrapheneOS forum (2024 to 2025) | GrapheneOS staff: no sign any vendor bypasses the Titan M2's limit on PIN guesses (Weaver); a locked GrapheneOS phone returns to BFU after 18 hours by default | secondhand |

No 2026 report of a newer Android support matrix was found (search on 2026-11-22). What the sources support, as a reading for this spec:

- **BFU**: exploits that reach root before first unlock exist and were used (Amnesty). In Amnesty's case the logs then show the screen unlocked; how is not described in the sources read. This spec's reading (an inference): after root in BFU, the app's CE files stay encrypted under keys that need the user's PIN, so access to them goes through the PIN (brute force is offered for some phones, MSAB on Samsung, and not listed for Pixel 6 and later in the 2025 matrix as transcribed) or through means the sources do not describe. An app's data then depends on the phone, not the app.
- **AFU**: the vendors list full file system extraction for many phones in AFU. CE files are readable; anything the app keeps on disk in a form the phone can read without the user is taken.
- **Unlocked**: the tools take what the apps can read.

### 2.3 What these states mean for an app's keys

- An app's Keystore keys never leave the security hardware, but "if the Android OS is compromised or an attacker can read the device's internal storage, the attacker might be able to use any app's Android Keystore keys on the Android device, but it can't extract them from the device" (**read**: developer.android.com, "Android Keystore system", "Extraction prevention"). So a hardware key stops a copied disk on another phone. It does not stop an exploit on the same phone, unless the key's use is also restricted to a phone state the attacker does not have.
- Such a restriction exists: keystore2 encrypts keys marked "unlocked device required" with a super key that "is loaded into memory each time the user unlocks the device" and "cleared from memory each time the user locks the device"; the "after first unlock" super key "remains in memory until the device reboots" (**read**: AOSP `system/security/keystore2/src/super_key.rs` at `android16-release`). A key with `setUnlockedDeviceRequired(true)` (API 28) cannot be used in AFU-locked, even by an attacker with the OS's rights, as long as the attacker cannot read keystore2's memory for the super key or unlock the phone. The platform documents bugs in this flag on Android 12 to 14, fixed in Android 15 (§5.4).
- Keys that need user authentication (`setUserAuthenticationParameters`, API 30) are released only after the lock screen credential or a class 3 biometric, for every use or for a time window (**read**: `KeyGenParameterSpec.Builder`).
- A data key that the app holds in its own memory is outside all of this: whoever reads the process's memory has it. That is why piece 1 drops the data key on phone lock, and piece 3 on app lock.
- Below API 28 none of `setUnlockedDeviceRequired` and StrongBox exist; the framework's minimum is API 30 (`android/gallery/build.gradle.kts`: `minSdk = 30`), so every phone it runs on has the APIs. Whether the hardware honours them is §5.4.

### 2.4 Attacker goals

| Goal | What it means here |
| --- | --- |
| G-A Read data at rest | Copy the app's files (full file system extraction, a chip-off image, a backup) and read them |
| G-B Read memory | Read the app's process memory, or the memory of system processes that held the app's data, from a running phone (root exploit, AFU) |
| G-C Clone to another device | Restore the app's files on a phone the attacker controls and run the app there to open them |
| G-D Use a stolen session | Take a token or a session file and use it from another device or later |
| G-E Brute-force offline | Take a wrapped key or a PIN-protected file and guess the PIN or password on a computer, without the phone's limits |

### 2.5 Out of scope

- Live spyware with root on an unlocked phone while the app is open and its data on screen: it reads what the app shows and what is in memory. Part S shortens how long data stays; nothing here stops a reader already inside.
- A compromised operating system build (a modified ROM, a malicious update, an unlocked bootloader with a patched kernel): it can fake every answer of pieces 5 and 6 to the app and use every key the app can use.
- Breaking the security hardware itself (chip attacks on the TEE or the secure element, a leaked attestation key). Pieces 1, 2 and 5 rest on the hardware; §5.10 and §9.10 say what that leaves.
- The keyboard, accessibility services, the clipboard history and other processes (part S §15).
- The network and the server: the app's transport and its own protocol.
- Coercion of the user beyond what piece 7 offers.

### 2.6 What the framework can and cannot change

The phone state is the operating system's: the framework cannot move a phone from AFU to BFU (GrapheneOS, iOS 18.1 and later, and Android with Advanced Protection restart a locked phone after a time; §13 tells the user so). The framework decides three things: what the app writes to disk and in what form; which keys can open it and in which phone state those keys work; how long the data key and decrypted data stay in memory. Every piece below is one of those three, or a report to the app and the user.

## 3. The default rule: three groups and a profile

### 3.1 The groups (decided 2026-11-22)

| Group | Rule | Members named by the maintainer |
| --- | --- | --- |
| 1 | Always on, no switch | Wiping of memory, glyphs and GPU buffers; the framework writes no plaintext file or log; keys never leave the security hardware |
| 2 | On by default; the developer turns one off with a named line, and the build reports which are off | Sealed storage for what the app saves; the screenshot block (`FLAG_SECURE`); Android backup off; clipboard clearing; the background purge; the device integrity check and the debug signals (on, the app decides what to do with the answer); a release build refuses to run under a debugger |
| 3 | Off by default; the app turns it on | App lock on a timeout; keys that need authentication per use; duress PIN, wipe after wrong tries, inactivity wipe; panic wipe |
| `strict` | Turns group 3 on with safe values (§3.6) and locks group 2 on | |

Levels: `default`, `strict`, `custom` (anything else: a group 2 item turned off, or group 3 items chosen one by one). A switch can lower only a group 2 protection; nothing lowers a group 1 protection; the app raises a group 3 protection.

Two conflicts with what exists, for the maintainer (§18 questions Q-1 and Q-2):

- **Group 1 and `own_allocator`.** Part S task 3 gives `app!` a second form, `own_allocator`, that installs no wiping allocator, and part S §15 says an app "can turn off the wiping allocator". That is a switch on a group 1 protection. Recommended: the second form takes the app's allocator as an argument and wraps it, `app!(config, allocator = MyAlloc)` expanding to `ZeroOnFree::new(MyAlloc)`, so memory wiping has no off form. This is a note for part S task 3 (§16.3).
- **"Keys never leave the security hardware".** Candidate B of §4.3 keeps a data key, unwrapped by a hardware key, in the app's memory while the store is open; D-SEC-06's sealed blob does the same for the first-party app's account key. The group 1 sentence holds for the hardware keys (wrapping keys, attestation keys, auth-bound keys), not for a data key a hardware key releases. §17 C-1 asks the maintainer to choose the wording, because it also decides between candidates A and B.

### 3.2 Where the settings live

Some protections act in the manifest and in Kotlin before the Rust library runs (backup, `FLAG_SECURE`, which `HostActivity.onCreate` sets before `nativeCreate`); others act only in Rust (the purge, sealed storage). The build must also report what is off (§3.3). The options:

| Option | How | For | Against |
| --- | --- | --- | --- |
| (a) The app's manifest file | Keys in `framebind-app.properties`: `security.profile = default \| strict \| custom`, `security.off.<name> = <reason>` for a group 2 item, `security.<name>.<value>` for a group 3 value. The Gradle plugin reads them, checks them, reports what is off, sets `BuildConfig` fields for Kotlin (as `ALLOW_SCREENSHOTS` is set today, `AndroidSettings.java`) and hands one reserved variable, `FRAMEBIND_SECURITY` **(proposed)**, to the Cargo build, which `framebind-android` reads with `option_env!` | One file, read before anything runs; a reviewer sees every lowered protection in it; precedent: `app.allow-screenshots` (`AppManifest.java`), `app.env.*` already hands build values to Cargo and `BuildConfig` | Gradle configuration (rule 4); a value a Rust app cannot change at run time; iOS and desktop need their own manifest reader with the same keys |
| (b) `AppConfig` in Rust | `AppConfig::new(root).security(Security::strict())` | Rust-first; the same on every platform | Gradle cannot read it, so the build cannot report it, and Kotlin cannot apply `FLAG_SECURE` or the backup rules before `nativeCreate` |
| (c) Both, with a build-time check that they agree | The properties file and `AppConfig` each state the level; a check fails the build on a difference | Each side reads its own | Two places to change for one decision; the check needs the Rust value at build time, which means compiling the app first |

**Recommended: (a) for every lowering and for the level; `AppConfig` only to raise.** `AppConfig` carries what a properties file cannot: the app's lock screen view, an `on_lock` hook, the duress space's root view (pieces 3 and 7). It has no method that lowers a protection. A group 3 item the properties file turns on and the app gives no lock screen for is a start-up error with a fixed message, not a silent fallback. The level is read at run time with `framebind_core::security_level() -> SecurityLevel` **(proposed)**, a `#[non_exhaustive]` struct with the profile, the list of group 2 items turned off (names only), the group 3 items on with their values, and what the phone lacks (§3.5).

The `FRAMEBIND_` prefix becomes reserved: `ManifestValidator` refuses `app.env.FRAMEBIND_*` keys (today its reserved prefixes do not include it), so an app cannot set the variable by hand. An unset variable means `default`; a value `framebind-android` cannot parse fails its build (a compile-time check), never a fallback to `default`. Whether rustc and Cargo rebuild `framebind-android` when `FRAMEBIND_SECURITY` changes is **(not confirmed)**; the plan checks it: Cargo tracks variables read by `env!` and `option_env!` through rustc's dep-info, and the plan's first task proves it with a build that flips the value.

The checks the plugin makes on these keys: an unknown `security.*` key fails the build (as unknown keys do today, `ManifestValidator`); `security.off.<name>` naming a group 1 item fails; any `security.off.*` with `security.profile = strict` fails; an empty reason fails. Each failure goes through `FailureMessage.of(file, key, what)` and prints the key, never the value (guideline 76).

### 3.3 How the build reports what is off

The maintainer's rule says the build prints which protections are off. Guideline 76 says the plugin never logs. Options (§18 Q-2):

- (i) A recorded exception to guideline 76: one fixed line per protection turned off, naming the key only (`framebind: security.off.screenshots`), printed at configuration of a release variant. No value, no reason text.
- (ii) A version-name suffix, as `-screenshots` today (`AndroidSettings.apply`), for every lowered protection (`-reduced`). It marks the APK; it prints nothing.
- (iii) A report file, `build/outputs/framebind/security-<variant>.txt`, listing the level and the keys, written by a task every APK task depends on.

**Recommended: (i) and (iii).** The line is what the developer sees; the file is what a reviewer or a store check reads. The suffix stays for screenshots only, where a screenshot build must never be mistaken for a release.

### 3.4 Run-time behaviour where a mechanism is missing

On Android 11 and later every API in this spec exists, but the hardware behind it varies: no StrongBox, a software-only key store on some emulators and old or uncertified phones, no class 3 biometric, no secure lock screen at all. On iOS and desktop whole mechanisms are missing (§15). The rule: **the app always gets a typed answer; nothing is silently weaker.** `SecurityLevel::missing` lists what the phone lacks (`NoStrongBox`, `SoftwareKeyStore`, `NoSecureLockScreen`, `NoStrongBiometric`, `NoAttestation`, and on desktop `NoHardwareKeyStore`, `DiskNotEncrypted`, `SameUserNotIsolated`).

Under `strict`, two choices (§18 Q-4):

- **Refuse to start**, with a fixed message, when a strict item cannot be met.
- **Report a lower level** (`SecurityLevel::reduced()` true, `missing` filled) and let the app decide; strict items that cannot work refuse their own operation with a typed error (sealed storage refuses a software-only key store with `SealError::NoHardwareKeyStore`).

**Recommended: report a lower level.** A refusal at start leaves the user with no way to reach data the app already holds or to read why; only the app knows whether its data has another copy (a server) and what its users accept. The framework makes the gap impossible to miss: the level is reduced, the failing operations say why, and the security page (piece 9) lists each item.

Under `default`, the same answers exist; a missing StrongBox is normal and reported as `NoStrongBox` without reducing the level (the TEE is the expected floor on Android).

### 3.5 The group of every task and piece

"Not a run-time protection" marks tooling and documents.

| Item | Group | Note |
| --- | --- | --- |
| Part S task 1, desk checks | Not a run-time protection | Done 2026-11-19 |
| S2, `ZeroOnFree` (G3) | 1 | |
| S3, `app!` installs `ZeroOnFree` | 1 | Only if `own_allocator` wraps the app's allocator (§3.1, Q-1) |
| S4, split `record` | Not a run-time protection | Refactor |
| S5, `Scene::wipe`, `Backend::purge`, atlases cleared before free | 1 | The wipe operations and the clear before free |
| S6, sensitive layouts wipe themselves (G2) | 1 | |
| S7, `wipe_sensitive()` | 1 | Always available; an app calls it on its own lock |
| S8, the wipe and purge on every move to the background, no frames in the background | 2 | `AppConfig::keep_text_in_background` is today's opt-out; under §3.2 it becomes `security.off.background-purge` |
| S9, small copies (G8) | 1 | |
| S10, a secret kind turns its buffer secret (G6) | 1 | |
| S11, the panic hook prints no message (G9) | 1 | "The framework writes no plaintext log" |
| S12, the clipboard clear without a return (G4) | 2 | `security.off.clipboard-clear` |
| S13, obscured touches dropped | 2 | Not in the maintainer's list; part S already has an opt-out (`accept_obscured_touches`), so group 2: `security.off.obscured-touch-filter` |
| S13, overlays hidden on API 31+ | 3 | Needs a manifest permission; `strict` declares it (§3.6) |
| S14, `memtagMode` chosen explicitly | 2 | The build requires a value; `off` is the named line, reported |
| S15, locked pages for secret buffers (G13) | 1 | Best effort, with a status |
| S16, fuzz targets | Not a run-time protection | |
| S17, Gradle dependency verification | Not a run-time protection | |
| S18, the public security page | Not a run-time protection | Piece 9 extends it |
| S19, the native comparison | Not a run-time protection | |
| Piece 1, sealed storage | 2 | `security.off.sealed-storage`; the app then gets no store, not a plaintext one (§5.3) |
| Piece 1, the data key dropped on background and on phone lock | 2 | Part of sealed storage, every class (§5.5) |
| Piece 2, keys usable only while unlocked (`setUnlockedDeviceRequired`) | 2 | The default class of piece 1 |
| Piece 2, keys that need authentication for a time window or per use | 3 | |
| Piece 3, app lock | 3 | |
| Piece 4, no plaintext file, cache, log or temporary file written by the framework | 1 | |
| Piece 4, nothing runs before first unlock (`directBootAware` refused) | 1 | Enforced today (`MergedManifestRules.checkDirectBoot`) |
| Piece 4, release builds not debuggable; native libraries kept in the APK | 1 | Enforced today (`checkBuildFlags`, `extractNativeLibs`) |
| Piece 4, backup and device transfer off | 2 | Enforced today with no switch; group 2 adds the named line `security.off.backup` (§8.3) |
| Piece 4, release builds not profileable from the shell | 2 | New rule (§8.3) |
| Piece 5, device integrity answer | 2 | |
| Piece 6, debug and extraction signals | 2 | |
| Piece 6, a release build refuses to run under a debugger | 2 | |
| Piece 7, duress PIN, wipe after wrong tries, inactivity wipe | 3 | |
| Piece 8, panic wipe | 3 | |
| Piece 9, proof for the user | Not a run-time protection | |

### 3.6 What `strict` turns on

Proposed safe values (§18 Q-5):

| Item | Value under `strict` | Why this value |
| --- | --- | --- |
| Group 2 | Every item on; any `security.off.*` fails the build | The maintainer's rule |
| App lock (piece 3) | Lock 60 s after leaving the app, at once on screen off; unlock with the lock screen credential or a class 3 biometric | Short enough that a seized, backgrounded app is locked before a lab connects it; long enough to answer a message and come back |
| Content keys (piece 2) | Authentication with a 300 s window after the user's last unlock or prompt, not per use | Per use asks for a fingerprint at every read; a window bounds AFU use without that friction |
| Hidden overlays (S13) | The build adds `HIDE_OVERLAY_WINDOWS` to the merged manifest's allowed permissions and requires it | |
| Duress PIN (piece 7) | Available; inert until the user sets a duress PIN | A duress PIN needs the user; "on" cannot mean "set" |
| Wipe after wrong tries (piece 7) | 20 wrong app PINs, with a warning from the 10th | High enough that a child or a mistyping owner does not reach it by accident in one sitting |
| Inactivity wipe (piece 7) | Off even under `strict` unless the app sets a number of days | Data loss with no action by anyone; an app that holds data with no other copy must choose it knowingly |
| Panic wipe (piece 8) | The call is available; no trigger is added | A trigger is the app's design (a button, a gesture) |
| Device integrity and debug signals | Answers delivered; a release build refuses to run under a debugger | The app still decides what to do with the integrity answer |

## 4. Shared design: the key hierarchy and the Keystore port

Pieces 1, 2, 3, 5, 7 and 8 share one port to the phone's key store and one key hierarchy. This section is written once and the pieces refer to it.

### 4.1 Which side does what (D-PLUGIN-15)

The NDK has no Keystore API: a search of the NDK 30.0.16248370 sysroot headers for "keystore" and "keymint" finds nothing (**read**, on this machine). The Keystore, `BiometricPrompt`, `KeyguardManager` and `Settings.Global` are Java APIs only. So, by D-PLUGIN-15, these calls go through a Kotlin half; everything else is Rust.

| Work | Side | Why |
| --- | --- | --- |
| Generate, use and delete hardware keys (`KeyGenerator`, `KeyPairGenerator`, `Cipher` on `AndroidKeyStore`, `KeyStore.deleteEntry`, `KeyInfo`) | Kotlin | Java only |
| Read the attestation chain (`KeyStore.getCertificateChain`) | Kotlin | Java only |
| `BiometricPrompt` with a `CryptoObject`; device credential prompt | Kotlin | Java only, and its callback is a Java class; it needs the activity |
| Phone lock state (`KeyguardManager.isDeviceLocked`, the `ACTION_SCREEN_OFF` and `ACTION_USER_PRESENT` broadcasts, a context-registered receiver) | Kotlin | Java only |
| `Settings.Global` (USB debugging, developer options), `Debug.isDebuggerConnected` | Kotlin | Java only |
| `PackageManager.hasSystemFeature(FEATURE_STRONGBOX_KEYSTORE)`, `Context.getNoBackupFilesDir()` | Kotlin, once at start | Java only |
| Random bytes | Rust | `getrandom(2)`, NDK `sys/random.h`, API 28 (**read**) |
| File format, AEAD, atomic writes, the store's state machine, every policy decision, timers | Rust | D-PLUGIN-15; D-ANDROID-01 (Kotlin holds no logic) |
| Tracer check (`/proc/self/status`), system properties (`__system_property_get`), `prctl` | Rust | NDK and libc |

**Rejected: calling the Java classes from Rust through JNI.** Rust never attaches a thread to the Java VM today (components design §5.2; the plugin bridge's pump thread carries every call into Java, architecture §12). JNI from Rust would add attached threads, would still create the same Java objects and `byte[]` copies, and cannot implement `BiometricPrompt.AuthenticationCallback`, which is a Java class. The Kotlin half stays as thin as `Clipboard.kt`: each call is one platform call and a reply.

**The port.** A framework channel, `framebind.keystore` **(proposed)**, `sensitive = true`, served by a Kotlin class in `:host`, `dev.framebind.host.keystore.KeystorePlugin` **(proposed)**, on its own background pool (`runsOnMain = false`, a fixed thread count of 1, guideline 72). Every app gets it, because sealed storage is group 2. Its calls: `generate(alias, class, strongbox)`, `wrap(alias, aad, bytes)`, `unwrap(alias, aad, iv, bytes)`, `delete(alias)`, `info(alias)`, `attest(challenge)`, `prompt(kind, alias?)` (main thread), `deviceState()`. The Rust half is a client in the sealed storage crate (§4.2); a core thread uses it through `BlockingChannel`, the UI thread through `Channel` and `CallHandle`. The channel's limits (`max_message`, the queue bound) are named constants on both sides (guideline 41). Phone lock events reach Rust as a host input, `nativeDeviceLocked(host, locked)` **(proposed)**, checked like every JNI value (guideline 38).

**What crosses a Java `byte[]`** (rule 73 zero-fills each after use; the garbage collector can leave an older copy, part S §15 "Java arrays"):

| Candidate (§4.3) | In Java memory | In keystore2's process (binder) |
| --- | --- | --- |
| A, every record through the Keystore | Every record's plaintext, at each read and write | Every record's plaintext ("plaintext, ciphertext, and messages to be signed or verified are fed to a system process", **read**: developer.android.com, "Android Keystore system") |
| B, a hardware wrapping key and a data key in Rust | The 32-byte data key, at each unwrap and wrap | The 32-byte data key |

### 4.2 Where the code lives

A new crate, `framebind-sealed` **(proposed)**, shaped like a plugin crate: it uses `framebind-core` only (guideline 22's rule for plugin crates), is `#![forbid(unsafe_code)]` (rule 9), and holds the file format, the AEAD, atomic writes, the store state machine, the `framebind.keystore` client, the app PIN of piece 7 and the panic wipe of piece 8. Platform names stay out of `framebind-core` (guideline 23): core gains only the level reader (`security_level()`, §3.2) and the lock event in `Env` (piece 3). File I/O runs on core's `spawn` pool (bounded by `SPAWN_THREADS`), never on the UI thread (guideline 30). The Kotlin half lives in `:host`, not in a plugin module, because every app has it. A new crate and a new channel in the reserved `framebind.` namespace need the maintainer's yes (§18 Q-7).

### 4.3 Two candidates for where the encryption runs

| | A: every record through the Keystore (AES-256-GCM in hardware) | B: a hardware wrapping key, a data key in Rust, a software AEAD |
| --- | --- | --- |
| Data key in the app's memory | Never | While the store is open (dropped on background and on phone lock, §5.5) |
| Plaintext through Java and binder | Every record | 32 bytes per unwrap |
| Speed | Each read and write is a binder call into keystore2 and the TEE; StrongBox "is slower, more resource-constrained, and supports fewer concurrent operations" (**read**: developer.android.com, "Android Keystore system") | One unwrap per open; records at software speed |
| Nonces | Chosen by the Keystore (randomized encryption is required by default, **read**: `setRandomizedEncryptionRequired`) | Chosen by Rust; with XChaCha20-Poly1305, 24 random bytes per record |
| Per-use authentication | Per record (a prompt for each read) | Per open (a prompt per unwrap) |
| New Rust dependency | None | An AEAD crate (§19) |
| Same on iOS and desktop | No: iOS's Secure Enclave has no AES keys for apps; desktops differ again | Yes: only the wrapping step differs per platform |

**Recommended: B** (§17 C-2). Reasons: it keeps record plaintext out of Java memory and out of keystore2 (D-PLUGIN-15's reason for Rust first), it is fast enough to be on by default, and the format and code are the same on every platform. Its cost is the data key in memory while open, which pieces 1 and 3 bound. A third option, A for small secrets and B for the rest, was rejected: two formats and two failure paths for a gain only in the "process running, phone unlocked" cell, where an attacker with memory access also reads what the app shows.

### 4.4 The key hierarchy (candidate B)

```
Security hardware: StrongBox when the phone has it, otherwise the TEE
└─ Wrapping key  W(store, class, gen)        AES-256-GCM, non-exportable, alias
   │                                          "framebind.sealed.<store>.<gen>"
   └─ wraps  Data key  D(store, gen)          256 random bits; in Rust memory only while
      │                                       the store is open; wiped on close (zeroize)
      ├─ encrypts each record                  XChaCha20-Poly1305, 24-byte random nonce
      └─ encrypts the store's index            the same, record names live only here
```

- **Classes** decide the wrapping key's rules, set once at generation (Keystore authorizations cannot change, **read**):

| Class | Keystore parameters | Phone state where it works |
| --- | --- | --- |
| `AfterFirstUnlock` | none beyond the hardware | AFU, locked or not |
| `WhileUnlocked` (the default) | `setUnlockedDeviceRequired(true)` on API 35 and later (§5.4 explains why not below) | Unlocked only (API 35 and later) |
| `UserPresence { window_s }` (piece 2) | `setUnlockedDeviceRequired(true)` (API 35 and later), `setUserAuthenticationParameters(window_s, AUTH_BIOMETRIC_STRONG \| AUTH_DEVICE_CREDENTIAL)` | Within `window_s` of the user's last authentication; unlocking the secure lock screen counts (**read**: android-36 `KeyGenParameterSpec.java`, "resolved by the user unlocking the secure lock screen"); whether an unlock with a class 3 biometric counts on every phone is **(not confirmed)** |
| `PerUse { biometric_only }` (piece 2) | as above with a window of 0, unwrapped through `BiometricPrompt` with a `CryptoObject`; with `biometric_only: true`, `AUTH_BIOMETRIC_STRONG` alone and `setInvalidatedByBiometricEnrollment(true)` | A prompt for each unwrap; with `biometric_only`, a new enrolment makes the key invalid |

- Every wrapping key: purpose `ENCRYPT | DECRYPT`, block mode GCM, no padding, 256 bits, randomized encryption (the default), StrongBox when `FEATURE_STRONGBOX_KEYSTORE` is present, generated again without it on `StrongBoxUnavailableException` (**read**). After generation `KeyInfo.getSecurityLevel()` is read and recorded: `STRONGBOX`, `TRUSTED_ENVIRONMENT` or `SOFTWARE`.
- The wrap carries associated data (`Cipher.updateAAD`) that binds the key file's header (§5.3) to the wrapped key.
- Random bytes come from `getrandom(2)`; a short read or an error is a refused operation, never a fallback to a weaker source.

## 5. Piece 1: sealed storage

### 5.1 What it does

The framework's storage API. Everything an app saves through it is ciphertext on disk under a data key that only a hardware wrapping key on this phone can release (§4.4). A copied disk (G-A) is ciphertext. The same files restored on another phone (G-C) find no wrapping key there and answer `KeyLost`. In the default class the data key exists only while the phone is unlocked and the app is in front or working. This is the "Keystore storage slice" of 2.5 decision 1 (b).

**Group 2** (`security.off.sealed-storage`). Off means the app gets no store at all: `SealedStore::open` answers `SealError::TurnedOff`. The framework never offers an unencrypted store in its place. **Builds on:** S2 and S3 (freed buffers wiped), S7 and S8 (the background sequence that drops the data key, §5.5), S15 (locked pages for the data key and plaintext buffers).

### 5.2 The API an app sees

```rust
// crate framebind-sealed (proposed)
pub struct StoreName(/* [a-z0-9-], 1 to 32 bytes, checked */);
#[non_exhaustive]
pub enum Protection { AfterFirstUnlock, WhileUnlocked, UserPresence { window_s: NonZeroU16 },
                     PerUse { biometric_only: bool } }

/// A sealed store on the UI thread. Opening does no I/O; the first read unwraps the data key.
pub struct SealedStore { /* !Send, UI thread */ }
impl SealedStore {
    pub fn open(name: StoreName, protection: Protection) -> Result<SealedStore, SealError>;
    pub fn get(&self, record: &str) -> SealCall<Option<SecretBytes>>;
    pub fn put(&self, record: &str, value: SecretBytes) -> SealCall<()>;
    pub fn remove(&self, record: &str) -> SealCall<()>;
    pub fn names(&self) -> SealCall<Vec<String>>;
    pub fn rotate(&self) -> SealCall<()>;
    pub fn reset(self) -> SealCall<()>;   // deletes the store's keys and files
    pub fn close(&self);                  // wipes the data key now
    pub fn state(&self) -> StoreState;    // Closed, Open, Locked, KeyLost(KeyLossReason)
}
/// A pending result, delivered on the UI thread; dropping it cancels and wipes the result.
pub struct SealCall<T> { /* over the plugin channel's CallHandle and spawn */ }
/// Bytes wiped on drop and on replace; Debug prints the length only (rule 7, guideline 37).
pub struct SecretBytes(/* Vec<u8> */);
/// The same store for a worker thread; each call asserts it is off the UI thread (guideline 30).
pub struct BlockingSealedStore { /* Send, over BlockingChannel */ }

#[non_exhaustive]
pub enum SealError { Locked, NeedsAuthentication, KeyLost(KeyLossReason), Tampered, TooLarge,
                     Busy(SecretBytes), NoHardwareKeyStore, TurnedOff, Io, Closed }
```

`SealError`'s `Display` is a fixed sentence per case (guideline 43). `Busy` hands the value back (guideline 36). Names cross no log.

### 5.3 The stored format (version 1)

All integers little-endian. Each store is a folder under `Context.getNoBackupFilesDir()` (credential-encrypted storage, never backed up) named after the store.

**Key file** `keys`:

| Bytes | Field |
| --- | --- |
| 4 | Magic `FBSK` |
| 1 | Format version, 1 |
| 1 | Class (1 `AfterFirstUnlock`, 2 `WhileUnlocked`, 3 `UserPresence`, 4 `PerUse`); for 3, two more bytes give `window_s`; for 4, one more byte gives `biometric_only` |
| 1 | Entry count, 1 or 2 (`MAX_KEY_GENERATIONS`) |
| per entry: 4 + 4 + 12 + 48 | Data key generation, wrapping key generation, the 12-byte IV the Keystore chose, the wrapped data key (32 bytes and a 16-byte tag) |

The Keystore wrap's associated data is the magic, version, class, both generations and the store name, so a header changed on disk fails the hardware's tag check.

**Record file** `r/<id>`, where `<id>` is 16 random bytes in hex:

| Bytes | Field |
| --- | --- |
| 4 | Magic `FBSR` |
| 1 | Format version, 1 |
| 1 | Algorithm, 1 = XChaCha20-Poly1305 |
| 4 | Data key generation |
| 24 | Nonce, random per write |
| rest | Ciphertext and 16-byte tag |

Associated data: the 34 header bytes, the store name, the file id and the record name (each length-prefixed). A record moved to another name, another store or another id fails the tag check and answers `Tampered`.

**Index** `index`: a record of the same format, file id all zeros, whose plaintext maps record names to file ids. Record names never reach the file system, since an app may put content in a name (§17 C-6 offers the simpler choice of visible names).

**Nonces are never reused:** 24 random bytes per write; for 2^32 writes under one key, the chance of any repeat is below 2^-128 (the birthday bound over 192 bits). No counter is kept, so a crash or a restored file cannot cause a repeat.

### 5.4 Android APIs and versions

All exist from API 28 (`setUnlockedDeviceRequired`, `setIsStrongBoxBacked`) or API 30 (`setUserAuthenticationParameters`), and the framework's minimum is API 30. What varies is the hardware:

| The phone lacks | Behaviour |
| --- | --- |
| StrongBox | The TEE holds the key; `SecurityLevel::missing` lists `NoStrongBox`; the level is not reduced |
| A hardware key store (`KeyInfo` reports `SOFTWARE`: some emulators, uncertified phones) | Default: the store works and the level lists `SoftwareKeyStore` (reduced). `strict`: `open` answers `NoHardwareKeyStore` |
| A secure lock screen | `UserPresence` and `PerUse` keys "can only be generated if secure lock screen is set up" (**read**: android-36 `KeyGenParameterSpec.java`): `NoSecureLockScreen`, the level is reduced. `WhileUnlocked`: see the next row |
| Android 15 or later (API 35) | The platform's own warning: on Android 12 to 14, unlocked-device-required keys "couldn't be generated, imported, or used" without a secure lock screen, were "automatically deleted" when the lock screen was removed, and were not re-authorized by an unlock with a non-strong biometric such as face; "These issues are fixed in Android 15" (**read**: android-36 `KeyGenParameterSpec.java`, `setUnlockedDeviceRequired`). So `WhileUnlocked` sets the flag only on API 35 and later. On API 30 to 34 its wrapping key is made without the flag; the framework still wipes the data key on background and on lock (§5.5), and `SecurityLevel::missing` lists `UnlockedKeyNotEnforced`: the hardware does not refuse the key in AFU there. Reduced under `strict`, reported under `default` (§17 C-5) |
| A working `unlocked device required` on API 35 and later (an OEM fault) | Generation or use fails with a Keystore error; the store answers `KeyLost(KeystoreError)`, and the app can choose `AfterFirstUnlock`; reported, never silent. Whether such faults exist on current phones is **(not confirmed)** |

### 5.5 When the data key exists

| Event | `AfterFirstUnlock` | `WhileUnlocked`, `UserPresence`, `PerUse` |
| --- | --- | --- |
| First read or write after open | Unwrapped (one Keystore call) | Unwrapped; `PerUse` shows the prompt first |
| The app goes to the background (S8's sequence) | Wiped | Wiped |
| The screen turns off or the phone locks | Wiped | Wiped; once the phone is locked (`KeyguardManager.isDeviceLocked()`), a read answers `Locked` until unlock. A lock delay after screen off, or a trust agent (Smart Lock) that keeps the phone unlocked, means the screen can be off while the phone is not locked; the data key is wiped at screen off either way |
| Background work reads the store | Unwrapped for the call, wiped when the call's last result is delivered | Same while the phone is unlocked; `Locked` while locked |
| App lock (piece 3), panic wipe (piece 8) | Wiped | Wiped |

The data key is wiped on background because the screen-off broadcast reaches a context-registered receiver only while the process runs, and a backgrounded process can be frozen (**(not confirmed)** for each Android version how long such broadcasts wait). Wiping at `onStop` does not depend on it. The cost is one Keystore unwrap at each return (§5.10).

### 5.6 Rotation

- **Data key:** `rotate()` makes generation n+1; new writes use it; a background pass re-encrypts old records in batches of `REWRAP_BATCH` (16) while the store is open and the app is in front; when no record names the old generation, the key file keeps one entry. At most two generations exist (`MAX_KEY_GENERATIONS`); a `rotate()` while two exist answers `Busy`.
- **Wrapping key:** a new alias, the data key unwrapped with the old one and wrapped with the new one, the key file replaced (§5.8), the old alias deleted. Cheap: one unwrap and one wrap.
- **When:** on the app's call; after `reset()`; after a class change. Random 192-bit nonces need no rotation by count.

### 5.7 Key loss

| Cause | What the Keystore reports | The store's answer |
| --- | --- | --- |
| A new fingerprint enrolled, for a `PerUse` key valid for biometrics only (`setInvalidatedByBiometricEnrollment`, default true for such keys, **read**) | `KeyPermanentlyInvalidatedException` | `KeyLost(Invalidated)` |
| The secure lock screen turned off (auth-bound keys "irreversibly invalidated", **read**) | Same | `KeyLost(Invalidated)` |
| App data cleared, factory reset | No alias, no files | A fresh store; nothing to report |
| Files restored on another phone or after a reinstall | No alias | `KeyLost(Missing)` |
| Keystore database lost after an update or by a bug | No alias or a Keystore error | `KeyLost(Missing)` or `KeyLost(KeystoreError)`; such losses are **(not confirmed)** for current phones |

Rules: never fall back to anything weaker; never delete files on the framework's own decision (a transient Keystore error must not cost the user data); `Locked` and `NeedsAuthentication` are not losses. The app calls `reset()` to start again and restores from its server or its recovery path. Sealed storage is not a backup; the docs say so.

### 5.8 Atomic writes

Each write: create `<id>.tmp` with `O_CREAT | O_EXCL` and mode 0600; write the whole record; `fsync`; `rename` over `<id>`; `fsync` the folder. The index is written the same way after the record; a replaced record's old file is deleted after the index points away from it. A crash leaves either the old or the new state, plus at most an orphan file, which `open` deletes (temporary files) or reclaims (record files no index entry names). Temporary files hold ciphertext only: plaintext is never written to disk, in any file, at any step.

### 5.9 Bounds and failure (guideline 36)

| Name | Value | At the bound |
| --- | --- | --- |
| `MAX_RECORD_BYTES` | 4 MiB | `TooLarge`; larger data needs a chunked format (not in version 1) |
| `MAX_RECORDS` | 65,536 per store | `TooLarge` on `put` of a new name |
| `MAX_NAME_BYTES` | 255 | `put` refused |
| `MAX_STORES` | 16 open per process | `open` refused |
| `MAX_QUEUED_OPS` | 64 per store | `Busy`, the value handed back |
| `MAX_KEY_GENERATIONS` | 2 | `rotate` answers `Busy` |
| `REWRAP_BATCH` | 16 records | the pass yields and continues on the next open or call |

Each row goes in architecture §14 when built. Close and drop: pending calls are answered `Closed` with their values wiped; the data key is wiped.

The first-party app (D-SEC-06): its sealed blob (the account key and the local-store key) becomes one record in a `WhileUnlocked` store, or `UserPresence` if the app adds a lock; its refresh token goes in an `AfterFirstUnlock` store so a refresh can run while the phone is locked. That change to D-SEC-06 is the app's decision (§17 C-14).

### 5.10 Cost

- **Start:** none; opening does no I/O.
- **First read after start or return:** one Keystore unwrap through binder: a few to tens of milliseconds in the TEE, more in StrongBox; both **(not confirmed)**, measured in the plan on the Poco against a Compose twin page that does the same with `javax.crypto` and the Keystore (rule 17).
- **Each record:** XChaCha20-Poly1305 in software, on the spawn pool, off the UI thread.
- **Memory:** 32 bytes of data key, the record buffers (`SecretBytes`, wiped), the index while open.
- **App size:** the AEAD crate and its RustCrypto dependencies; measured with `scripts/check-size.sh`'s neighbour, the release APK size, in the plan.
- **Friction:** none in the default class.

### 5.11 Tests

Rust, in `framebind-sealed`, over `TestNative` answering `framebind.keystore` with a fake key store, and a temporary folder:

- A round trip in each class; `names()` returns what was put.
- Each byte of each header field changed, the ciphertext changed, the tag changed, the file cut short, a file swapped between two names, a file copied from another store, a record of an unknown version or algorithm: each answers `Tampered`, and none returns any plaintext (guideline 69).
- A rename that fails (a seam in the write path, guideline 67): the old value is still read; the orphan is removed at the next open.
- Nonces: 10,000 writes give 10,000 different nonces; with a seam that returns a constant random value, that test fails (guideline 65).
- The fake key store answers "locked": `Locked`; "invalidated": `KeyLost(Invalidated)`, and `put` writes nothing afterwards; no alias: `KeyLost(Missing)`.
- The data key is wiped on close, on background, on the lock event and on drop (a test-only wipe counter, as `text_content.rs` has).
- 65 queued operations: the 65th answers `Busy` and carries its value back; a dropped `SealCall` wipes its result.
- Known answers: the XChaCha20-Poly1305 test vector of draft-irtf-cfrg-xchacha (A.3); a frozen version 1 store written by the first build, read by every later build.
- No plaintext on disk: after a session of writes, every file in the folder is scanned for the plaintexts used; none is found.

Kotlin JVM tests (`:host:testDebugUnitTest`): the pure mapping from Keystore exceptions to reply codes; the StrongBox choice and its fallback. The Keystore itself runs only on a phone.

### 5.12 Phone check

On the Poco (debug build, test account data only), from a gallery page "Sealed storage" **(proposed)**:

1. Write records; `adb shell run-as dev.framebind.gallery ls -R no_backup` shows only `keys`, `index` and `r/<hex>`; `run-as ... cat` of each shows no plaintext (the page uses known marker strings).
2. The page shows `KeyInfo`'s level (`STRONGBOX` or `TRUSTED_ENVIRONMENT`) and whether `FEATURE_STRONGBOX_KEYSTORE` is present.
3. Clone on one phone (G-C): copy the folder out with `run-as`, clear the app's data (keys go), copy the folder back: every read answers `KeyLost(Missing)`.
4. Locked phone (API 35 and later only; the Poco runs Android 16): a test build starts a read once `isDeviceLocked()` reports true after screen off: `Locked`, and the wipe counter shows the data key wiped.
5. The first read after return, timed, on the List page, against the Compose twin's page.

### 5.13 iOS

The wrapping key is a Secure Enclave key (P-256 only; the Secure Enclave keeps keys that software "can't extract", **read**: Apple Platform Security, "The Secure Enclave", 2024-12-19), and the data key is wrapped with ECIES (`SecKeyCreateEncryptedData`), or kept as a Keychain item. Classes map to Keychain accessibility: `WhileUnlocked` to `kSecAttrAccessibleWhenUnlockedThisDeviceOnly`, `AfterFirstUnlock` to `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`, `UserPresence` and `PerUse` to an access control with `.userPresence` or `.biometryCurrentSet`. Record files get `NSFileProtectionComplete` for `WhileUnlocked`, whose keys iOS evicts shortly after lock (10 seconds, per Zinkus et al., **read**). `ThisDeviceOnly` items are not restored to another device. Same strength as Android, with file-level protection classes Android lacks.

### 5.14 Desktop

| System | Mechanism | Strength |
| --- | --- | --- |
| macOS | The data protection keychain (`kSecUseDataProtectionKeychain`, needs a signed app with a keychain access group) holding the wrapped data key; a Secure Enclave key for the wrap on Apple silicon and Intel Macs with T2 (**read**: Apple Platform Security); Touch ID through LocalAuthentication for `UserPresence` | Weaker than iOS: no per-file protection class for app files (FileVault protects the whole volume while logged out); other programs of the same user can read the app's files (ciphertext) but not, through the keychain, its keys **(not confirmed** for every access path) |
| Windows | A non-exportable key in the TPM through CNG (`NCryptOpenStorageProvider` with the Microsoft Platform Crypto Provider) wrapping the data key; Windows Hello for `UserPresence` | Weaker: the TPM key stops a disk copied to another machine (G-A, G-C), but any program running as the same user can ask the TPM to use the key **(not confirmed)**. DPAPI is weaker again: "only a user with the same logon credential" can decrypt (**read**: learn.microsoft.com, `CryptProtectData`), which includes every program of that user |
| Linux | The Secret Service (libsecret; GNOME Keyring, KWallet) or a TPM 2.0 key through tpm2-tss | Weaker: a Secret Service collection is open to every program in the user's session once unlocked **(not confirmed** per implementation); the TPM device is often not open to normal users **(not confirmed** per distribution). Where neither exists: `NoHardwareKeyStore` |

### 5.15 Honest limit

- While the store is open, the data key is in the app's memory; an exploit that reads the process then (phone unlocked, app in front or working) has it.
- An attacker with the operating system's rights on this phone in AFU can use an `AfterFirstUnlock` wrapping key (**read**, §2.3); only `WhileUnlocked` and the auth-bound classes resist that, and they rest on keystore2 and the TEE being correct.
- File sizes, file count and write times are visible; names are not.
- Rollback: someone who can write the app's files can put back an older valid copy of a record or of the whole store. Apps get no hardware monotonic counter to detect it.
- The security hardware is trusted. Flaws in TEE key handling have been published (for example on Samsung phones, Shakevsky, Ronen and Wool, USENIX Security 2022, **(not confirmed)**: not read for this spec).

## 6. Piece 2: auth-bound keys

### 6.1 What it does

Lets a store's wrapping key work only after the user proves presence: the lock screen credential or a class 3 (strong) biometric, either within a time window or for each use. Adds `WhileUnlocked`'s rule to each such key. In candidate B a "use" is one unwrap of the data key, that is one open of the store, not one record (§4.3).

**Group:** `WhileUnlocked` (unlocked device required) is the group 2 default of piece 1. `UserPresence` and `PerUse` are group 3. **Builds on:** piece 1; S7 (the wipe when the window ends is a lock, piece 3).

### 6.2 The API

`Protection::UserPresence { window_s }` and `Protection::PerUse { biometric_only }` on `SealedStore::open` (§5.2). A read that needs the user answers `NeedsAuthentication`; the app calls `framebind_sealed::authenticate(&store, Prompt { title, subtitle })` **(proposed)**, which shows the system prompt (Kotlin, main thread) and, for `PerUse`, performs the unwrap inside the prompt's `CryptoObject` so the key is released only by the hardware's own check. The prompt's text is the app's; it crosses JNI as a label, not a secret.

### 6.3 What each setting stops

| Setting | BFU | AFU, locked, app process dead | AFU, locked, app running in background | Unlocked, app in front |
| --- | --- | --- | --- | --- |
| No restriction (`AfterFirstUnlock`) | Key store locked by the OS | An exploit with OS rights can use the key and read the store | Same | The holder reads what the app shows |
| `setUnlockedDeviceRequired` (`WhileUnlocked`, API 35 and later, §5.4) | Same | Key unusable: keystore2 cleared its super key at lock (**read**, `super_key.rs`) | Unusable; the data key was wiped on background (§5.5) | Same as above |
| `UserPresence { 300 }` | Same | Unusable | Unusable | Usable within 300 s of the user's last unlock or prompt; afterwards the app asks |
| `PerUse` | Same | Unusable | Unusable | Each open needs a fresh prompt; a holder who has the phone unlocked but not the owner's finger or PIN cannot open the store |
| Invalidation on new enrolment (`PerUse` with biometrics only) | | | | A holder who adds their own fingerprint to an unlocked phone makes the key invalid (`KeyLost`), not usable |

Under compulsion (the owner forced to unlock) no setting helps: the owner can also be forced to authenticate. Piece 7 is the only answer offered there.

### 6.4 Android APIs and versions

`setUserAuthenticationParameters` (API 30), `BiometricManager.canAuthenticate(BIOMETRIC_STRONG | DEVICE_CREDENTIAL)` (API 30), `BiometricPrompt` with `CryptoObject` (API 28), `setInvalidatedByBiometricEnrollment` (API 24): all present at the minimum API 30. Without a class 3 biometric the prompt offers the lock screen credential only. Without a secure lock screen the keys cannot be made: `NoSecureLockScreen`, the level is reduced. Java only: all of these.

### 6.5 Bounds, failure, cost

One prompt in flight (`MAX_PENDING_PROMPTS` = 1; a second call answers `Busy`). A cancelled prompt answers `NeedsAuthentication` again; three errors from the biometric hardware in a row fall back to the credential, as the system prompt does. Cost: user friction (a prompt per open for `PerUse`; at most one per window for `UserPresence`); no start cost.

### 6.6 Tests and phone check

Tests: the reply mapping (success, cancel, lockout, invalidated) as a pure Kotlin function; in Rust, over the fake key store, `NeedsAuthentication` before a prompt, success after, `KeyLost(Invalidated)` after a simulated enrolment, no data key kept after a failed prompt. Phone: a `UserPresence { 30 }` store opened 10 s after unlocking the phone (no prompt), then 60 s after (prompt); a `PerUse` store with a fingerprint added in Settings (`KeyLost`), on the Poco if it has a class 3 sensor (to read in Settings or `canAuthenticate`).

### 6.7 iOS and desktop

iOS: a Keychain access control (`SecAccessControlCreateWithFlags`) with `.userPresence` (biometrics or passcode) or `.biometryCurrentSet` (invalidated by a new enrolment), and `LAContext.touchIDAuthenticationAllowableReuseDuration` for a window. Same strength. macOS: the same Keychain flags with Touch ID on Macs that have it; same where Touch ID exists, otherwise the login password. Windows: Windows Hello (`KeyCredentialManager`) can protect a key with the user's presence **(not confirmed** that it binds to the TPM key used for the wrap in every setup); weaker. Linux: fprintd and polkit answer yes or no from a system service; they release no key, so presence is a check in software, not a hardware rule: not available as a key binding.

### 6.8 Honest limit

After the prompt, the data key is in memory as in piece 1. The time window counts from the last unlock of the phone, so a phone handed over unlocked carries the window with it. Biometrics can be compelled more easily than a PIN in many places; `PerUse` with the credential only is the choice for users who fear that, and the app offers it.

## 7. Piece 3: app lock

### 7.1 What it does

Locks the app on a timeout after leaving it, at once on screen off, and on the app's own call. Lock means destruction, not a cover: the data keys are wiped, the decrypted text and caches are wiped (part S's wipe and purge), and the app's own decrypted state is dropped through its hook. Unlocking is the hardware's release of a data key after the user proves presence (piece 2), so the lock is a key rule, not a yes or no in app code (D-SEC-06's principle).

**Group 3.** **Builds on:** S7 (`wipe_sensitive()`), S5 and S8 (the purge on lock keeps the lock screen's scene, part S §7.3 row "An app locks"), piece 1 and piece 2. It also needs part H's `Navigator::reset` (milestone 2.5 spec §11), which is not a part S task; the plan checks it is built first.

### 7.2 Staying signed in while the data key is bound to hardware (D-SCOPE-22)

The first-party app does not ask for a sign-in by time or on phone lock. It still gets hardware-bound data at rest:

- Its content store is `WhileUnlocked` (group 2 default). The data key is wiped when the app leaves the screen and when the phone locks (§5.5), and unwrapped again without any prompt when the user returns to an unlocked phone: the phone's own unlock is the authentication.
- Its session (the refresh token) lives in an `AfterFirstUnlock` store, so a token refresh can run while the phone is locked, and the user stays signed in across restarts of the process.
- With no app lock, nothing asks the user anything the phone did not already ask. A seized phone in AFU, locked, holds the content only as ciphertext under a key keystore2 cannot use until the phone is unlocked (§6.3), on Android 15 and later; on Android 11 to 14 the data key is gone from memory but the hardware does not refuse the wrapping key (§5.4).

An app that wants more turns on app lock. With `UserPresence { window_s }`, a user who unlocks the phone and opens the app within the window sees no prompt; one who returns later sees the system prompt, not a sign-in form.

### 7.3 The API

Properties (§3.2): `security.app-lock = on`, `security.app-lock.background-seconds = <0..3600>`, `security.app-lock.on-screen-off = true | false`. In Rust:

```rust
AppConfig::new(root)
    .lock_screen(|| lock_view())     // the app's lock screen (required when app lock is on)
    .on_lock(|| drop_decrypted())    // the app clears its own signals of decrypted data
framebind_core::lock_now();          // the app's own call (a button, a gesture)   (proposed)
framebind_core::is_locked() -> bool; // and an Env value the lock screen reads     (proposed)
```

A start with app lock on and no `lock_screen` is a start-up error with a fixed message (§3.2), never an app without its lock.

### 7.4 What lock does, in order

1. The app's `on_lock` hook runs (it drops its decrypted state; its panic is caught and the sequence continues, guideline 56).
2. The navigator resets to the lock screen (`Navigator::reset`, part H).
3. Every open sealed store closes: data keys wiped; pending results dropped and wiped, never delivered to the screen behind the lock.
4. `wipe_sensitive()` (S7), then the purge with `keep_last: true` after the lock screen's frame (S8's lock row).

Unlock: the lock screen calls `authenticate` (§6.2) on the app's content store; success reopens it and leaves the lock; failure stays locked.

### 7.5 Timers without a frame at rest

No timer runs while the app is in the background (rule 11, D-PERF-04): the data key is already wiped at `onStop` (§5.5). The timeout only decides, at return, whether the lock screen shows: the host compares `CLOCK_BOOTTIME` (which counts sleep and cannot be set by the user) at `onStop` and at `onStart`. On screen off with `on-screen-off = true`, lock runs from the broadcast, or at the next `onStart` if the process was frozen. So a frozen process never holds a data key past `onStop`: the drop happens there.

### 7.6 Android APIs

`ACTION_SCREEN_OFF` and `ACTION_USER_PRESENT` (context-registered receiver, Java only, **read** android-36 `Intent.java`), `KeyguardManager.isDeviceLocked()` (**read** android-36 `KeyguardManager.java`), `BiometricPrompt` (§6.4). `clock_gettime(CLOCK_BOOTTIME)` from Rust. All present at API 30.

### 7.7 Bounds, failure, cost

One lock in progress; a second `lock_now` during it does nothing more. A failed key close (a pending Keystore call) does not stop the lock: the key is wiped in Rust whatever the call's state. Cost: at each unlock one unwrap and, after the window, a prompt; the first frame after unlock lays out again (part S §7.5's cost). Under `strict` (§3.6) the user meets a prompt after 60 s away.

### 7.8 Tests and phone check

Host tests with the fake clock and fake key store (`host/tests/`): lock after the timeout, not before; the four steps in order (recorded by fakes); a sealed read in flight at lock is dropped and wiped; no frame asked for after the lock screen settles (no frame at rest); `nativeDeviceLocked` with a bad value refused (guideline 69); unlock success reopens; cancel stays locked; the app's hook panicking still completes the lock. Phone: lock on screen off with the gallery's lock page; a `run-as` memory check is not possible on a release build, so the data key's wipe is shown by a test build's wipe counter; the first frame after unlock timed against the Compose twin.

### 7.9 iOS and desktop

iOS: `sceneDidEnterBackground` and `UIApplication.protectedDataWillBecomeUnavailableNotification` (sent when the phone locks with Data Protection on) start the lock; `LAContext` unlocks; same. macOS: the session lock is not an app event with a public API (the distributed notification `com.apple.screenIsLocked` is undocumented, **(not confirmed)**); the app locks on deactivation and on a timeout; weaker. Windows: `WTSRegisterSessionNotification` delivers `WTS_SESSION_LOCK` (**(not confirmed)** read for this spec); unlock through Windows Hello; weaker, as other programs of the user run on. Linux: logind's `Lock` signal or the screen saver's `ActiveChanged` over D-Bus, differing by desktop; unlock by the app's own PIN (piece 7) or the Secret Service; weaker.

### 7.10 Honest limit

Lock wipes what the framework and the app's hook hold. It cannot wipe copies outside the process (part S §15). While unlocked and in front, the app holds its data as any app does. On a phone with no secure lock screen, the unlock prompt cannot be hardware-bound (`NoSecureLockScreen`) and app lock offers only the app PIN of piece 7.

## 8. Piece 4: no plaintext files

### 8.1 What it does

The framework itself writes no file, cache, log or temporary file that holds content, and the build checks the manifest facts that decide what leaves the app's folder: backup, device transfer, debuggability, profiling, direct boot, native library extraction.

**Groups:** what the framework writes, direct boot, debuggable and native library rules are group 1; backup off and the profiling rule are group 2 (§3.5). **Builds on:** S11 (no message in logs), S12 to S14 (the same manifest rule code and the gallery's manifest), S17.

### 8.2 What the framework writes today

Checked on 2026-11-22: no Vulkan pipeline cache is written (`vk::PipelineCache::null()`, `framebind-render/src/vulkan/pipelines.rs`); fonts are mapped read-only from system partitions (`mapped_file/mmap.rs`); no WebView; log lines carry numbers and names only (rule 7); the saved instance state holds one boolean (`HostActivity.onSaveInstanceState`: `STATE_GRAPHICS_FAILED`); content capture is turned off (`HostActivity.onCreate`). So the framework writes no content today; sealed storage (piece 1) becomes its only file writer, and it writes ciphertext only. Outside the framework's control: a GPU driver's own shader cache (shader code, not user content, **(not confirmed)** per driver), crash tombstones (part S §15), and any file an app writes itself with `std::fs`.

### 8.3 What the build checks: today and proposed

| Fact | Today (`MergedManifestRules.java`) | Proposed |
| --- | --- | --- |
| `allowBackup="false"` | Required, no switch | Required unless `security.off.backup`; with the switch, the build reports it and sealed storage still keeps its files in `no_backup`, so keys and sealed data never go to a backup (keys cannot be backed up at all) |
| `dataExtractionRules` | Required to be present; its contents are not read | Its file is read: every domain (`root`, `file`, `database`, `sharedpref`, `external` and the `device_` five) excluded under both `cloud-backup` and `device-transfer`, as the gallery's file does; anything else fails, naming the file and the element |
| API 30 (the minimum) | | `allowBackup="false"` governs backup there; the extraction rules apply from API 31, where `allowBackup` alone no longer stops device-to-device transfer (the gallery's `data_extraction_rules.xml` states it; **(not confirmed)** against the platform page for this spec) |
| `directBootAware`, `defaultToDeviceProtectedStorage` | Refused | Unchanged (group 1) |
| `debuggable` in a variant that is not debuggable | Refused | Unchanged (group 1) |
| `extractNativeLibs` | Must be `false` | Unchanged (group 1) |
| `usesCleartextTraffic`, `networkSecurityConfig` | Checked | Unchanged |
| `<profileable android:shell="true">` in a release variant | Not checked | Refused unless `security.off.shell-profiling` (a shell-profileable app lets `adb` attach profilers to it) |
| `hasFragileUserData="true"` | Not checked | Refused (it lets the user keep the app's data after uninstall) |
| `allowNativeHeapPointerTagging="false"` | Not checked | Refused (it turns off a memory-safety check MTE builds on, S14) |

The new rules go through `FailureMessage.of` with tests (guideline 76), in the same files part S tasks 13 and 14 change (§16.3). They are Gradle configuration (rule 4).

### 8.4 Cost, tests, phone check

Cost: none at run time. Tests: `MergedManifestRulesTest` cases for each new rule, accepted and refused, including an extraction rules file that leaves one domain out (refused) and one that adds an `include` (refused). Phone: after a session on every gallery page, `adb shell run-as dev.framebind.gallery find .` lists only the sealed store's files; `adb shell dumpsys package dev.framebind.gallery` shows the flags (no `ALLOW_BACKUP`).

### 8.5 iOS and desktop

iOS: files under `NSFileProtectionComplete`, `isExcludedFromBackup` on the store folder, `ThisDeviceOnly` Keychain items; no `URLCache` content. Same. macOS: Time Machine copies the app's folder unless it is excluded (`NSURLIsExcludedFromBackupKey`); the framework sets it on the store folder; the backup is the user's choice and holds ciphertext only. Windows: File History and folder sync tools copy what the user chooses; the store lives in `%LOCALAPPDATA%` (not roamed). Linux: backup tools are the user's; nothing to set. On all three: weaker, because the framework controls only what it writes (ciphertext), not who copies it.

### 8.6 Honest limit

An app can still write plaintext files itself; the framework offers no plaintext file API and the docs say why, but cannot stop `std::fs`. Crash reports and the GPU driver's files are the system's.

## 9. Piece 5: device integrity

### 9.1 What it does

Reads hardware key attestation on the phone and gives the app a typed answer: the key store's security level, the verified boot state, whether the bootloader is locked, the boot key's hash, the OS and patch levels, and whether the certificate chain ends in a Google root. No Play Integrity and no server: the framework sends nothing anywhere. The app decides what to do.

**Group 2** (`security.off.integrity-check`): on by default, run once per process when the app first asks or after the first frame, off the UI thread. **Builds on:** piece 1's port (§4.1); S16 (a fuzz target for the parser).

### 9.2 The API

```rust
pub fn device_integrity() -> SealCall<DeviceIntegrity>;   // cached for the process
#[non_exhaustive]
pub struct DeviceIntegrity {
    pub key_store: KeyStoreLevel,                // Software, TrustedEnvironment, StrongBox
    pub verified_boot: Option<VerifiedBoot>,     // Verified, SelfSigned, Unverified, Failed
    pub bootloader_locked: Option<bool>,
    pub verified_boot_key_sha256: Option<[u8; 32]>,
    pub os_version: Option<u32>,
    pub os_patch_level: Option<u32>,             // YYYYMM
    pub vendor_patch_level: Option<u32>,         // YYYYMMDD
    pub boot_patch_level: Option<u32>,
    pub chain: ChainStatus,                      // GoogleRoot, OtherRoot, SoftwareRoot, Malformed
}
```

`Option` is `None` when the field is absent or the chain is `Malformed`. A GrapheneOS phone with a locked bootloader reports `SelfSigned` with its own boot key; the framework reports it and does not judge it (the GrapheneOS research's advice: never gate on Google's view of the OS).

### 9.3 How it works

1. Rust makes a 32-byte challenge (`getrandom`).
2. Kotlin generates an EC P-256 key in the Android Keystore with `setAttestationChallenge(challenge)` (API 24; a symmetric key cannot carry attestation, **read**: `KeyGenParameterSpec.Builder`), in StrongBox when present, and returns `getCertificateChain()` as DER bytes; then deletes the key.
3. Rust parses the chain with a bounded DER reader: at most `MAX_CHAIN_CERTS` (8) certificates of at most `MAX_CERT_BYTES` (8 KiB). It takes the key attestation extension (OID 1.3.6.1.4.1.11129.2.1.17) from the certificate nearest the root that carries it, never the leaf by default: "Only the first occurrence of the extension in the chain can be trusted" (**read**: developer.android.com, "Verify hardware-backed key pairs with key attestation"). It checks the challenge, then reads `RootOfTrust`, the patch levels and the security levels.
4. Signature checks along the chain and the root's public key against a pinned set (the Google roots on that page, including the root that signs from 2026-02-01): see §17 C-11 for the three ways to do it.

### 9.4 Android APIs and behaviour without them

`setAttestationChallenge` (API 24), `getCertificateChain`. Devices that launched with Android 16 use Remote Key Provisioning only (**read**, same page). A phone with a software key store returns a chain under a well-known software root: `SoftwareRoot`, `key_store: Software`. A chain under another root: `OtherRoot` ("Google does not make any claims about the security of the hardware", **read**).

### 9.5 Bounds, failure, cost

One attestation in flight; later calls get the cached answer. A Keystore error answers `Malformed`. Cost: one EC key generation in the TEE or StrongBox (tens of milliseconds to seconds, **(not confirmed)**, measured on the Poco), off the UI thread; the parser's size in the app.

### 9.6 Tests and phone check

Tests over synthetic chains built by a test helper (no recorded chain from a real phone is committed: its boot key identifies a device): a valid chain under a pinned test root; the extension twice (only the root-side one counts); the extension only in the leaf with an intermediate that carries none; a wrong challenge; each length field too large, cut short, negative; unknown enum values; a chain of 9 certificates; a root not pinned. Each refused or reported as stated. A fuzz target, `attestation_der`, joins S16's set. Phone: the gallery's Security page **(proposed)** shows the answer on the Poco (expected: `TrustedEnvironment` or `StrongBox`, `Verified`, bootloader locked, the patch level in Settings).

### 9.7 iOS and desktop

iOS: no API gives an app its boot state; App Attest (`DCAppAttestService`) produces a statement only Apple's servers can check. Not available on the device. macOS: no app-readable attestation of the boot chain; Secure Boot settings need administrator tools **(not confirmed)**. Windows: Secure Boot state is readable from the registry key `HKLM\SYSTEM\CurrentControlSet\Control\SecureBoot\State` **(not confirmed)**; TPM health attestation needs a verifier service. Linux: the `SecureBoot` EFI variable under `/sys/firmware/efi/efivars` is readable **(not confirmed)**; a TPM quote needs a verifier. On all three: weaker, a report of settings rather than hardware-signed evidence.

### 9.8 Honest limit

Google's guidance is plain: "Don't complete the following validation process on the same device. If the Android system on that device is compromised, that could cause the validation process to trust something that is untrustworthy" (**read**). An attacker who controls the OS or the app's process can change the answer before the app reads it. The revocation list (`android.googleapis.com/attestation/status`) needs a network request to Google; the framework does not make it, so a leaked attestation key (pre-RKP phones) can produce a chain that looks valid. The answer tells an honest phone's state to an honest app; it is evidence for the user's own information, not proof against an attacker.

## 10. Piece 6: debug and extraction signals

### 10.1 What it does

Tells the app what on the phone would let someone inspect or pull data from it: a tracer or debugger attached to the process, a Java debugger, a debuggable build, USB debugging and developer options turned on, a debuggable OS build. A release build refuses to run under a debugger. Each signal comes with how much it can be trusted.

**Group 2**, both the signals (`security.off.debug-signals`) and the refusal (`security.off.debugger-refusal`), as the maintainer decided. **Builds on:** S11 (the panic hook's install point at the start of `nativeCreate`, which is where the first check runs), S7 and S8 (the wipe before the process ends).

### 10.2 The API

```rust
pub fn debug_signals() -> DebugSignals;          // cheap; read again at each call   (proposed)
#[non_exhaustive]
pub struct DebugSignals {
    pub tracer_attached: bool,           // TracerPid in /proc/self/status (Rust)
    pub java_debugger: bool,             // Debug.isDebuggerConnected() (Java only)
    pub debuggable_build: bool,          // the variant's flag, from FRAMEBIND_SECURITY
    pub usb_debugging: Option<bool>,     // Settings.Global.ADB_ENABLED (Java only)
    pub developer_options: Option<bool>, // Settings.Global.DEVELOPMENT_SETTINGS_ENABLED (Java only)
    pub os_debuggable: Option<bool>,     // ro.debuggable through __system_property_get (Rust)
}
```

### 10.3 The refusal

In a release build, at the start of `nativeCreate` (before the app is built) and at each `nativeForeground(true)`, if `tracer_attached` or `java_debugger` is true: the host runs the lock sequence's wipes (sealed stores closed, `wipe_sensitive()`, the purge), logs one line with a number only (`debugger_refused=1`, rule 7), and ends the process. In a release build the host also calls `prctl(PR_SET_DUMPABLE, 0)` (NDK `linux/prctl.h`, **read**) at the same point, which stops a process of the same user, but not root, from attaching to it **(not confirmed** for Android, where the zygote may already set it for apps that are not debuggable; and whether crash tombstones still work after it is a phone check). The checks are event-driven: no timer polls (rule 11).

### 10.4 How much each signal can be trusted

| Signal | On a phone without root | On a rooted or modified phone |
| --- | --- | --- |
| `tracer_attached` | Reliable: only a debuggable app can be traced by a normal user | Easily faked: a kernel or a hook can hide `TracerPid` |
| `java_debugger` | Reliable: JDWP runs only for debuggable apps or a debuggable OS | Easily faked |
| `debuggable_build` | Fixed at build time | Fixed at build time (a repackaged APK is a different app) |
| `usb_debugging`, `developer_options` | A fact about settings; many developers and careful users turn them on; not an attack | Easily faked |
| `os_debuggable` | Reliable on a stock build (a user build reports 0); reading the property may be refused by SELinux on some phones (`None`) **(not confirmed)** | Easily faked |

No root detection by heuristics (file paths of `su`, known manager apps): such checks give false answers in both directions and lose to the tools they look for; rejected.

### 10.5 Cost, tests, phone check

Cost: a read of `/proc/self/status` and two Java reads at start and at each return. Tests: the `TracerPid` parser over fixture texts (0, a number, the line missing, malformed, too long); the refusal decision as a pure function (release with a tracer: refuse; debug build: never); a host test where a fake signal source reports a tracer at foreground: the wipes run in order, then the exit seam is called, and nothing else runs (guideline 67); bad JNI values refused. Phone: a debug build reports `java_debugger` when Android Studio attaches; a release build reports `usb_debugging: true` on the Poco (USB debugging is on). The refusal under a real debugger on a release build needs root, which the Poco does not have: it is shown by a test build that forces the refusal decision, and stays **designed, not proven** against a real attach.

### 10.6 iOS and desktop

iOS: `sysctl` with `KERN_PROC_PID` reports `P_TRACED`; `ptrace(PT_DENY_ATTACH)` refuses a later attach on a device without a jailbreak; Developer Mode's state has no public API **(not confirmed)**. Same for the tracer, weaker for the settings. macOS: `P_TRACED` the same way; an app signed with the hardened runtime and without the `get-task-allow` entitlement refuses debuggers that do not run as root **(not confirmed)**; same. Windows: `IsDebuggerPresent` and `CheckRemoteDebuggerPresent`; an administrator can debug any process; weaker. Linux: `TracerPid` the same; `/proc/sys/kernel/yama/ptrace_scope` set to 0 means any program of the same user may attach, reported as `SameUserNotIsolated`; weaker.

### 10.7 Honest limit

Every signal comes from the system the attacker may control. On a rooted or modified phone, all of them can report "clean". The refusal stops casual inspection of a release build and nothing more; a forensic lab that roots the phone patches the check.

## 11. Piece 7: duress features

### 11.1 What it does

Three opt-in features for users who may be forced to open the app or whose phone may be held for a long time:

- **A duress PIN:** a second app PIN that runs a duress action instead of opening the app.
- **Wipe after N wrong tries** of the app PIN.
- **An inactivity wipe:** the data keys are destroyed after N days with no unlock of the app.

**Group 3.** **Builds on:** piece 1 (the stores), piece 2 (the hardware binding), piece 8 (the wipe), S7.

### 11.2 Why an app PIN is needed

The phone's lock screen credential is checked by the system: `BiometricPrompt` reports a failed biometric to the app (`onAuthenticationFailed`, **read**: android-36 `BiometricPrompt.java`), but the system's own credential screen counts and limits PIN tries itself and gives the app no count of failed PINs **(not confirmed** that no callback exists for credential failures). A duress PIN and an app-level try counter therefore need a PIN the app checks: `AppPin` **(proposed)**.

`AppPin` design (§17 C-12):

- The PIN goes through Argon2id with the client parameters this repository uses for its login hash (64 MiB, t = 3, p = 1; root `CLAUDE.md` §7) and a 16-byte random salt, giving a 32-byte key `P`.
- The data key of the app's content store is wrapped twice: by the hardware wrapping key (§4.4) and then by `P` (XChaCha20-Poly1305). Opening needs both.
- So a copied disk cannot be brute-forced offline (G-E): without the phone's hardware key, guessing `P` decrypts nothing. On the phone, an attacker with the OS's rights can call the hardware key and guess PINs, each guess costing one Argon2id run (about 0.5 to 1 s on a phone, **(not confirmed)**, measured in the plan); a 6-digit PIN then falls in days, so the docs recommend a longer passphrase for duress users.
- The duress PIN has its own salt and its own record; entering it opens nothing and runs the duress action. Both PIN records look alike on disk.
- The try counter lives in an `AfterFirstUnlock` sealed store (it must count while the phone is locked).

### 11.3 The duress actions

| Action | What happens | Note |
| --- | --- | --- |
| Wipe | The panic wipe (piece 8), then the app's first-run screen | The framework's recommended action |
| Open an empty space | A second set of stores ("space") with its own keys opens and shows an app with no data; the real space's keys stay | Plausibility is weak, below; offered only if the maintainer says so (§17 C-13) |

**Plausibility of a decoy.** Framebind is open source, so an examiner can know the feature exists. The second space's key file, Keystore aliases and record files exist on disk; their count and size can show that a second space holds data. Making the two spaces indistinguishable would need fixed-size padding of every store and alias names that do not reveal a second space; even then, the feature's existence is public. The framework does not describe the empty space as hidden; the docs call it a decoy that a careful examiner can detect.

### 11.4 Wipe after N wrong tries

After `N` wrong app PINs in a row (properties `security.duress.max-wrong-tries`, `strict`: 20), the panic wipe runs. A warning shows from try `N/2`. The counter resets on a correct PIN. The risk: a child, a thief, or the owner mistyping while stressed. The threshold is the app's; the framework refuses values below 5.

### 11.5 The inactivity wipe

Something has to act on a phone that sits seized, possibly never opened again. Nothing of the app runs before first unlock (direct boot is refused, piece 4), so the design uses two mechanisms, each covering what the other misses:

1. **A key validity end, renewed at each unlock.** Each wrapping key is made with `setKeyValidityForConsumptionEnd(now + N days)`; at each successful app unlock the data key is wrapped again under a new key with a new end date, and the old key deleted. After N days with no unlock, keystore2 refuses the key, whether or not any code of the app ran. Secure hardware "doesn't usually enforce temporal validity interval authorizations, because it normally doesn't have an independent, secure real-time clock" (**read**: developer.android.com, "Android Keystore system"), so keystore2 enforces it against the system clock: an attacker who can set the clock back (root, or the Settings app on an unlocked phone) can undo it.
2. **A daily job that deletes the keys.** A `JobScheduler` job (Java only), once a day while the phone is in AFU, compares the time since the last app unlock and deletes the store's Keystore keys when it passes N days, which destroys them for good (within piece 8's limits). Clock: within one boot it uses `SystemClock.elapsedRealtime` (counts sleep, cannot be set); across a restart it uses the wall clock and the boot count (`Settings.Global.BOOT_COUNT`). A job that survives a restart needs `RECEIVE_BOOT_COMPLETED` (a new permission in the app's list, §18 Q-9); it runs only after first unlock.

What stops each: force-stopping the app (root or `adb`) cancels its jobs until it runs again; the cached-app freezer delays them; BFU runs nothing (but in BFU the data is already behind the phone's own encryption). Mechanism 1 still holds then, against everyone who cannot set the clock.

### 11.6 Risks the app must show the user

- **Accidental data loss:** a long trip, a hospital stay, a lost PIN; data with no other copy is gone.
- **A child or a thief** can trigger the wrong-tries wipe.
- **Legal exposure:** destroying data can be a crime in some places, and so can refusing to give a key. In the United States, 18 U.S.C. § 1519 punishes destroying a record "with the intent to impede, obstruct, or influence the investigation" with up to 20 years (**read**: Cornell LII). In the United Kingdom, RIPA 2000 Part III (sections 49 and 53) can require a key and punishes refusal **(not confirmed**: the statute page did not load for this spec). This is not legal advice; laws differ by country, and the app shows its users a warning written for its audience.
- **A false sense of plausibility** (§11.3).

What the framework offers: `AppPin`, the counter, the two inactivity mechanisms, the wipe and the optional empty space, each with the tests of §11.8. What stays the app's choice: whether to offer any of them, the values, the warnings and the words, and whom it is for.

### 11.7 Bounds, failure, cost

`AppPin` length 4 to 128 characters after NFKC (the passphrase rules of root `CLAUDE.md` §7 apply where the app uses a passphrase); one PIN check in flight; Argon2id's 64 MiB is taken only during a check and freed (wiped by S2). Cost: about a second per PIN entry; 64 MiB at that moment; app size of the Argon2 crate.

### 11.8 Tests and phone check

Rust tests: the right PIN opens; the duress PIN runs the action and opens nothing; the wrong-tries counter wipes at N and not at N - 1, resets on success; a restored older counter file (the rollback case) is accepted, recorded as the limit, not hidden; `P` alone (the fake hardware key refusing) opens nothing; a known-answer vector for Argon2id (RFC 9106 test vector); the inactivity decision as a pure function of the two clocks and the boot count, including a clock set back. Phone: the job deletes the keys when the test build sets N to minutes; a key with a validity end in the past answers `KeyLost(Expired)` **(proposed reason)**.

### 11.9 iOS and desktop

iOS: no background job runs reliably at a fixed time; `kSecAttrAccessible...` has no validity date, so the inactivity wipe works only when the app runs (weaker); the app PIN and the duress action work the same. macOS, Windows, Linux: the app PIN and the duress action are the same code; a scheduled task (launchd, Task Scheduler, a systemd user timer) can run the inactivity check while the user is logged in; weaker, since another program of the user can remove it.

### 11.10 Honest limit

The wrong-tries wipe protects against someone typing at the app; an attacker with the OS's rights reads the counter's store and guesses offline against the hardware key at Argon2id speed. The inactivity wipe's clock can be set back by whoever controls the OS. A decoy is detectable. Under compulsion, a user who enters the duress PIN may face the consequences of §11.6.

## 12. Piece 8: panic wipe

### 12.1 What it does

One call destroys the framework's hardware keys, so the sealed data on the phone can no longer be decrypted by anyone who did not copy the phone's storage before the call; then it wipes memory and deletes the files.

**Group 3** (the call exists in every build; nothing triggers it unless the app does). **Builds on:** piece 1; S7 and S8.

### 12.2 The API

```rust
pub fn panic_wipe(scope: WipeScope) -> SealCall<WipeReport>;   // (proposed)
#[non_exhaustive] pub enum WipeScope { AllStores, Store(StoreName) }
#[non_exhaustive] pub struct WipeReport { pub keys_deleted: u16, pub files_deleted: u32, pub failed: u16 }
AppConfig::before_wipe(|| queue_audit_event())   // optional, bounded (below)
```

### 12.3 Order

1. Write a marker file `wipe-pending` (one byte, no content).
2. Run the app's `before_wipe` hook, bounded by `WIPE_HOOK_BUDGET` (2 s): the app may queue an audit event. The wipe does not wait for the network: a duress wipe that waits for a server can be stopped by cutting the network. This differs from the backend's rule to write and confirm the audit event first (root `CLAUDE.md` §8); on a seized phone the confirmation cannot be required.
3. Delete every framework Keystore alias in scope (`KeyStore.deleteEntry`). From here the data is ciphertext without a key on this phone.
4. Wipe every data key and close every store; `wipe_sensitive()`; the purge.
5. Delete the key files, the index and the record files.
6. Delete the marker; answer the report.

A start that finds `wipe-pending` resumes at step 3 before anything else runs. A failure at step 3 or 5 is counted in `failed` and retried at the next start; it never stops the steps after it.

### 12.4 What remains on flash

- Deleted files' blocks stay on flash until the file system and the flash controller reuse them; they hold ciphertext, and Android's file-based encryption adds its own layer on top.
- The Keystore key blob lives in keystore2's database outside the secure hardware, encrypted by it. A search summary of KeyMint's reference (source.android.com, "KeyMint functions", rollback resistance) says that after a key blob is deleted, an attacker who earlier copied the key material can restore it to the device unless the key is rollback resistant **(not confirmed**: the page itself was not read for this spec). Apps cannot ask for rollback resistance: `KeyProtection.isRollbackResistant` and its builder are `@hide` (**read**: android-36 `KeyProtection.java`). So an image of `/data` taken before the wipe, written back to the same phone, can bring the keys back. The wipe protects against everyone who did not image the phone before it ran.

### 12.5 Cost, tests, phone check

Cost: a few Keystore calls and file deletions; under a second for a normal store **(not confirmed)**. Tests: the six steps in order (fakes record them); a crash after step 1, 3 or 4 (seams) resumes at step 3 on the next start; the hook that overruns its budget is abandoned and the wipe continues; a hook that panics does not stop the wipe; after the wipe every store answers `KeyLost(Missing)` and no file remains; a scope of one store leaves the others readable. Phone: a store written, wiped, the folder listed empty with `run-as`, and a store file kept aside before the wipe and copied back after answers `KeyLost(Missing)`.

### 12.6 iOS and desktop

iOS: delete the Keychain items and Secure Enclave keys (`SecItemDelete`), then the files; a restore of an old backup does not bring back `ThisDeviceOnly` items. Same, with the same flash limit **(not confirmed** whether iOS gives Secure Enclave key deletion rollback resistance). macOS: the same Keychain calls; weaker where the keychain is the file-based login keychain. Windows: `NCryptDeleteKey` on the TPM key; the TPM's own handling of deleted keys **(not confirmed)**. Linux: delete the Secret Service item or the TPM object; weaker where the secret store is a file another program could copy first.

### 12.7 Honest limit

Not "for good" against a lab that copied the phone's storage beforehand. Not instant against a running exploit: an attacker already inside can copy the data key from memory before step 4. What leaves the phone before the wipe (a server copy, a backup) is the app's matter.

## 13. Piece 9: proof for the user

### 13.1 What it does

Extends part S task 18's public page, `docs/security.md`, with a section "If your phone is taken", written per phone state, per app setting and per platform, with what is protected and what is not. Each sentence is checked against the code as built (guideline 62); a protection that is not built is not on the page. **Builds on:** S18 (the page itself), and every piece above (only what is built is listed).

### 13.2 The section's structure

| Phone state | App setting | Protected | Not protected |
| --- | --- | --- | --- |
| Off, or restarted and not unlocked (BFU) | Any | The app's files are behind the phone's own encryption, which needs your PIN; the app runs no code | What the phone maker's encryption and the phone's limit on PIN guesses allow; public reports say some tools brute-force some phones' PINs (§2.2) |
| Locked after an unlock (AFU), app not running | Default | Sealed data needs a key the phone's key store refuses to use while the phone is locked (Android 15 and later; on older versions the app holds no key in memory, but the key store does not refuse) | Data the app keeps outside sealed storage; data in `AfterFirstUnlock` stores; anything an exploit with the phone's rights can reach |
| AFU, app in the background | Default | As above; the app wiped its data key and its text caches when you left it | Copies outside the app (the keyboard, the clipboard; part S §15) |
| AFU, app locked | App lock on | As above, and the app's own decrypted state is dropped | Same |
| Unlocked, app open | Any | Screenshots blocked; secrets masked until you reveal them | Everything you can see; an exploit inside the phone at that moment can read the app's memory |
| Unlocked under compulsion | Duress PIN set | The duress action runs instead of opening the app | The consequences of using it (§11.6); a decoy can be detected |

Beside the table: what the device integrity answer means and does not mean (§9.8); that sealed storage is not a backup; the platform summary of §14; the plain statement that the framework cannot move the phone back to BFU and that phones which restart after a time locked (GrapheneOS after 18 hours by default; iOS 18.1 and later; Android with Advanced Protection after 72 hours, the last two **(not confirmed)** for this spec) give the strongest state.

The app can show the same facts: `security_level()` (§3.2) gives an app what it needs for its own "About security" screen.

### 13.3 Tests and check

Docs only: `command grep -nE 'will|yet|soon|should|—|airtight|forensic-proof|defeat' docs/security.md` prints nothing; each row's claim names the test or phone check that shows it, or is marked "designed, not proven" (§20).

### 13.4 iOS and desktop

The same page carries a column per platform from §14 once those hosts exist; until then it states Android only, as the framework ships Android only.

### 13.5 Honest limit

A page states what the code does; it cannot show a user that their copy of an app was built with the defaults. `security_level()` and the build report (§3.3) let an app show its level, and a careful user can read the app's `framebind-app.properties` if the app is open source.

## 14. The nine pieces on every platform

"Same": the design works with equal strength. "Weaker": it works, with less protection. "Not available": the platform offers no mechanism an app can use. Android is the reference.

| Piece | Android | iOS | macOS | Windows | Linux |
| --- | --- | --- | --- | --- | --- |
| 1 Sealed storage | Reference | Same: Secure Enclave, Keychain classes, file protection classes | Weaker: Secure Enclave on Apple silicon and T2, no per-file class, files open to the user's programs | Weaker: TPM key usable by any program of the user; DPAPI weaker still | Weaker: Secret Service open to the session; TPM often not reachable; else `NoHardwareKeyStore` |
| 2 Auth-bound keys | Reference | Same: access control flags | Same with Touch ID; weaker without | Weaker: Windows Hello's binding to the wrap key not confirmed | Not available: fprintd and polkit release no key |
| 3 App lock | Reference | Same: lock notifications and LocalAuthentication | Weaker: no public session-lock event | Weaker: session lock event exists; other programs keep running | Weaker: lock signals differ by desktop |
| 4 No plaintext files | Reference | Same | Weaker: Time Machine and other backups are the user's | Weaker: backups and sync tools are the user's | Weaker: same |
| 5 Device integrity | Reference (on-device, advisory) | Not available: App Attest needs Apple's server | Weaker: settings only, no signed evidence | Weaker: settings only | Weaker: settings only |
| 6 Debug signals | Reference | Same for the tracer, weaker for settings | Same with the hardened runtime | Weaker: an administrator can debug anything | Weaker: same-user attach depends on `ptrace_scope` |
| 7 Duress features | Reference | Weaker: no scheduled job for the inactivity wipe | Weaker: a scheduled task the user's programs can remove | Weaker: same | Weaker: same |
| 8 Panic wipe | Reference | Same | Same with the data protection keychain | Weaker: TPM deletion behaviour not confirmed | Weaker: a file-based secret store can be copied first |
| 9 Proof page | Reference | Same | Same | Same | Same |

## 15. Desktop: the plain limits, and missing mechanisms

Nothing desktop is scheduled (roadmap track G). This section exists so the Android design needs no redesign later.

- **Programs of the same user are not walled off from each other.** On Windows and most Linux desktops, any program the user runs can read the app's files and often its memory; macOS limits some of this for sandboxed apps **(not confirmed** in detail). On a phone, Android's per-app user ids give each app its own files. So on desktop, sealed storage protects against a copied disk and another machine (G-A, G-C), and much less against other software on the same account. `SecurityLevel::missing` carries `SameUserNotIsolated` there.
- **Disk encryption is the user's choice.** FileVault, BitLocker and LUKS are turned on by the user or an administrator; the framework cannot force them. Where the system lets a normal program read the state, the framework reports `DiskNotEncrypted`; where it does not (BitLocker's WMI class needs administrator rights, **(not confirmed)**), it reports the state as unknown.
- **A seized laptop without disk encryption has only the framework's own sealed storage**, and with no hardware key store, sealed storage's wrapping key is itself protected only by the user's login (DPAPI, a login keychain, a Secret Service collection) or by nothing. The level says so (`NoHardwareKeyStore`).
- **Screen capture:** macOS `NSWindow.sharingType = .none` keeps a window out of other apps' captures **(not confirmed** for every capture path on current macOS); Windows `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` (Windows 10 version 2004 and later) keeps the window out of captures made through the system's APIs, and Microsoft says it is not a security feature: "there is no guarantee that using SetWindowDisplayAffinity ... will strictly protect windowed content" (**read**: learn.microsoft.com); X11 lets any client read the whole screen, Wayland compositors give capture only through a portal the user approves **(not confirmed** per compositor). The screenshot block is therefore "weaker" on Windows and Linux under X11.

**How the groups behave where a mechanism is missing** (the rule of §3.4): group 1 items that need no platform mechanism (memory wiping, no plaintext files) are the same everywhere; group 1's "keys never leave the security hardware" becomes "keys never leave the strongest key store the system offers", and the level lists what is missing. Group 2 items stay on with the strongest mechanism present and report what is missing. Group 3 items that cannot work on a platform refuse with a typed error when the app turns them on. `strict` reports a lower level (recommended in §3.4) and makes sealed storage refuse to open without a hardware key store.

## 16. The nine pieces and part S

### 16.1 Overlaps and shared code

| Piece | Part S tasks it uses | Shared code |
| --- | --- | --- |
| 1 Sealed storage | S2, S3 (freed plaintext wiped), S7, S8 (data key dropped in the background sequence), S15 (locked pages for the data key) | `SecretBytes` follows the wipe rules of guideline 37; the store's background hook runs inside S8's sequence |
| 2 Auth-bound keys | Piece 1 | The Keystore port |
| 3 App lock | S5 and S8 (the lock purge keeps the lock screen's scene), S7 (`wipe_sensitive()`); part H's `Navigator::reset` | The lock path is part S §7.3's "An app locks" row, plus the keys |
| 4 No plaintext files | S11, S12 to S14 (manifest rules and the gallery's manifest), S17 | `MergedManifestRules` and its tests |
| 5 Device integrity | S16 (fuzz target) | The Keystore port; the bounded DER reader |
| 6 Debug signals | S11 (the start of `nativeCreate`), S7 and S8 (the wipe before exit) | The ordered start-up steps |
| 7 Duress | Pieces 1, 2, 8; S2 (Argon2id's memory wiped on free) | `AppPin` |
| 8 Panic wipe | Piece 1; S7, S8 | The lock sequence's wipes |
| 9 Proof page | S18 | `docs/security.md` |

### 16.2 One order of work

Part S first, as its plan orders it (its waves 1 to 8; task 1 is done), then the pieces. Sizes as part S's plan defines them: S under about 150 changed lines, M 150 to 400, L over 400. "Phone" marks work with a step on the phone.

| # | Work | Size | Depends on | Phone |
| --- | --- | --- | --- | --- |
| S1 | Desk checks | S | | Done |
| S2 | `ZeroOnFree` | M | | |
| S3 | `app!` installs it | S | S2 | Yes |
| S4 | Split `record` | S | | |
| S5 | `Scene::wipe`, the purge | L | S4 | |
| S6 | Sensitive layouts wipe | M | | |
| S7 | `wipe_sensitive()` | M | S5 | |
| S8 | The background sequence | L | S5, S7 | Yes |
| S9 | Small copies | S | S7, S8 | |
| S10 | Secret kind, secret buffer | S | S9 | |
| S11 | Panic hook | S | | |
| S12 | Clipboard clear | M | part A's manifest round | Yes |
| S13 | Obscured touches, overlays | M | S8, S11 | Yes |
| S14 | `memtagMode` | S | S13 | Yes |
| S15 | Locked pages | L | S10, S13 | Yes |
| S16 | Fuzz targets | M | S15 | |
| S17 | Gradle dependency verification | M | S12 to S14 | |
| S18 | Public page | M | S2 to S17 | |
| S19 | Native comparison | L | S3, S8, S12, S13 | Yes |
| P0 | Settings and level: the `security.*` keys, the plugin's checks and report, `FRAMEBIND_SECURITY`, `security_level()`, part S's opt-outs moved onto `security.off.*` (§3) | M | S8, S13, S14, S17 | |
| P4 | No plaintext files: the new manifest rules (§8.3) | S | P0 | Yes |
| P1a | The Keystore port: `framebind.keystore`, the Kotlin half, the Rust client (§4.1) | M | P0 | Yes |
| P1 | Sealed storage (§5) | L | P1a, S2, S7, S8, S15 | Yes |
| P2 | Auth-bound classes and the prompt (§6) | M | P1 | Yes |
| P6 | Debug signals and the refusal (§10) | M | P0, S11 | Yes |
| P3 | App lock (§7) | M | P2, S7, S8, part H's `Navigator::reset` | Yes |
| P5 | Device integrity (§9) | M | P1a, S16 | Yes |
| P8 | Panic wipe (§12) | M | P1 | Yes |
| P7 | Duress features (§11) | L | P1, P2, P8 | Yes |
| P9 | The page's new section (§13) | S | S18 and every piece built | |
| P10 | Native comparison of the pieces (rule 17): Compose twin pages for sealed storage (the Keystore and `javax.crypto`), app lock (`BiometricPrompt`) and attestation | L | P1, P3, P5 | Yes |

P1 is first among the pieces after the shared groundwork because the others use its port and its stores; P6 sits early because it is small and independent; P7 is last because it uses three other pieces.

### 16.3 Notes for the part S work

Shaping these part S tasks with the pieces in mind makes the pieces cheaper or safer; none moves a piece ahead.

- **S3:** make the second `app!` form wrap the app's allocator in `ZeroOnFree` instead of installing nothing, so memory wiping stays group 1 (§3.1, Q-1).
- **S7 and S8:** give the background sequence an ordered list of steps that other parts join (an app hook, the data keys' drop, the wipe, the purge), rather than a fixed call list; piece 1 adds its step without editing `Host::foreground` again. Give the host's foreground state a third input, the phone's lock state (`nativeDeviceLocked`), designed together with `nativeForeground`.
- **S8:** name the opt-out with the group 2 switch in mind: `AppConfig::keep_text_in_background` becomes `security.off.background-purge` under P0; if S8 builds the `AppConfig` method, P0 replaces it (a changelog line).
- **S5 and S8:** the lock row (purge after the lock screen's frame, `keep_last: true`) is exactly what app lock needs; keep it a callable sequence, not code tied to `wipe_sensitive()`'s flag.
- **S11:** the panic hook's install "first thing in `nativeCreate`" is where piece 6's first check and `prctl` go; structure the start as an ordered list of start-up security steps.
- **S12:** `:host`'s manifest gains a receiver; piece 7's job service joins the same manifest. Design the merged-manifest rule for framework-owned, non-exported components once.
- **S13 and S14:** the new manifest rules there follow the pattern piece 4 extends (§8.3); S14's "the build requires an explicit choice" is the model for group 2's named lines.
- **S15:** size `MAX_LOCKED_PAGES` with sealed storage's data keys (32 bytes each, a few per process) in mind; they fit the AOSP 64 KiB `RLIMIT_MEMLOCK` easily, record buffers do not.
- **S16:** keep the fuzz crate open to a new crate's targets (the sealed formats, the attestation DER).
- **S18:** write `docs/security.md` with a place for the section of §13.

## 17. Questions on cryptography, keys and stored formats

By the project's rule (root `CLAUDE.md` §3; `AGENTS.md` rule 4), each needs the maintainer's explicit yes before any code. Each has a recommendation; "yes" accepts it.

- **C-1. What "keys never leave the security hardware" covers.** Hardware wrapping keys, attestation keys and auth-bound keys never leave it; a data key that a hardware key releases lives in the app's memory while its store is open, bounded by §5.5. **Recommended: yes**, and group 1's sentence worded so.
- **C-2. Candidate B** (§4.3): a hardware AES-256-GCM wrapping key per store, a 256-bit data key, a software AEAD in Rust. **Recommended: yes.**
- **C-3. The AEAD:** XChaCha20-Poly1305 with 24-byte random nonces, through the crate `chacha20poly1305` pinned at `=0.10.1`, the version `../mobile/` already pins for the first-party core's formats. The alternative is AES-256-GCM (`aes-gcm`), faster with the ARMv8 AES instructions, with 12-byte nonces and NIST's limit of 2^32 random-nonce messages per key. **Recommended: XChaCha20-Poly1305.**
- **C-4. Random bytes:** the crate `getrandom` pinned at `=0.2.17` (as `../mobile/` pins it), which calls `getrandom(2)` on Android and the system source elsewhere; or a host port over `getrandom(2)` in `framebind-android` with no new crate. **Recommended: the crate**, one implementation for every platform.
- **C-5. Classes and key parameters** (§4.4): the four classes, StrongBox preferred with a TEE fallback, `KeyInfo`'s level recorded; a software-only key store allowed under `default` with a reduced level and refused under `strict`; `setUnlockedDeviceRequired` only on API 35 and later, because of the platform's documented Android 12 to 14 bugs, with `UnlockedKeyNotEnforced` reported below that (§5.4). **Recommended: yes.**
- **C-6. Format version 1** (§5.3): the key file and record layout, the associated data, record names only inside an encrypted index (the simpler alternative: visible names as file names, documented). **Recommended: the encrypted index.**
- **C-7. Atomic writes** (§5.8) with ciphertext-only temporary files and the orphan clean-up. **Recommended: yes.**
- **C-8. Rotation** (§5.6): on the app's call and after recovery, at most two generations, re-encryption in batches of 16. **Recommended: yes.**
- **C-9. Key loss** (§5.7): `KeyLost` with a reason, no fallback, no deletion by the framework, `reset()` by the app. **Recommended: yes.**
- **C-10. When the data key exists** (§5.5): wiped on background and on phone lock for every class, unwrapped again on demand. **Recommended: yes**, measured against the Compose twin.
- **C-11. Attestation** (§9.3): an EC P-256 key with a 32-byte challenge, deleted after; the extension from the root side; the chain's signatures checked by (a) Kotlin calling `X509Certificate.verify` link by link and Rust comparing the root's key bytes with a pinned set, (b) Rust with new crates (`der`, `p256`, `p384`, `rsa`), or (c) no signature check, structure only. **Recommended: (a)**, a hand-written bounded DER reader in Rust for the extension, fuzzed; no new crate.
- **C-12. `AppPin`** (§11.2): Argon2id at 64 MiB, t = 3, p = 1 with a 16-byte salt, through `argon2` pinned at `=0.5.3` (as `../mobile/` pins it); the data key wrapped by the hardware key and then by the PIN key; the counter in an `AfterFirstUnlock` store. **Recommended: yes.**
- **C-13. The duress empty space** (§11.3): offer it, labelled a detectable decoy, or offer only the wipe. **Recommended: only the wipe** in the first version.
- **C-14. The first-party app's sealed blob** (D-SEC-06): one record in a `WhileUnlocked` store (or `UserPresence` with a lock), the refresh token in an `AfterFirstUnlock` store, replacing D-SEC-06's two Keystore keys. **Recommended: yes**, as the app's own decision recorded in a new D-SEC entry.
- **C-15. The inactivity wipe** (§11.5): a key validity end renewed at each unlock, plus a daily job deleting keys, with `elapsedRealtime` within a boot and the wall clock and boot count across boots. **Recommended: yes.**
- **C-16. The panic wipe's order** (§12.3): marker, a hook bounded to 2 s, keys deleted, memory wiped, files deleted, resume at the next start. **Recommended: yes**, with the honest limit of §12.4 on the page.

## 18. Other questions for the maintainer

- **Q-1. `own_allocator`** (§3.1): wrap, not opt out. **Recommended: yes**, as a change to part S task 3.
- **Q-2. The build's report** (§3.3): an exception to guideline 76 for one line per lowered key, plus a report file. **Recommended: yes.**
- **Q-3. Where settings live** (§3.2): the properties file for the level and every lowering, `AppConfig` only to raise. **Recommended: yes** (Gradle configuration, rule 4).
- **Q-4. `strict` on a phone that lacks something** (§3.4): report a lower level rather than refuse to start. **Recommended: report.**
- **Q-5. `strict`'s values** (§3.6). **Recommended: as listed.**
- **Q-6. Groups not named by the maintainer** (§3.5): obscured touches in group 2, hidden overlays in group 3, `memtagMode` in group 2, the new profiling rule in group 2, backup with a named switch where today it has none. **Recommended: yes.**
- **Q-7. A new crate and a framework channel:** `framebind-sealed` and `framebind.keystore`, with the Kotlin half in `:host`. **Recommended: yes.**
- **Q-8. New manifest rules** (§8.3): the extraction rules' contents, shell profiling, `hasFragileUserData`, `allowNativeHeapPointerTagging`. **Recommended: yes** (Gradle configuration).
- **Q-9. `RECEIVE_BOOT_COMPLETED`** for an app that turns on the inactivity wipe, listed in that app's `framebind-app.properties`; the framework's `:host` declares nothing for apps that do not. **Recommended: yes.**
- **Q-10. `prctl(PR_SET_DUMPABLE, 0)`** in release builds (§10.3), if the phone check shows tombstones still written. **Recommended: yes.**
- **Q-11. Rule 17** for the pieces: Compose twin pages for sealed storage, app lock and attestation (P10); pieces 4, 6, 7 (except the PIN entry), 8 and 9 have no frame path or visible behaviour to compare and are listed as exceptions. **Recommended: accept.**

## 19. New dependencies wanted (none is approved)

| Crate | Purpose | Licence | Maintenance | Without it |
| --- | --- | --- | --- | --- |
| `chacha20poly1305 =0.10.1` (with `aead`, `chacha20`, `poly1305`, `cipher`, `universal-hash` and their small helpers, all RustCrypto) | The record AEAD (C-3) | MIT OR Apache-2.0 | RustCrypto organisation, active; already in this repository's `../mobile/` lock file; an NCC Group review of it in 2020 is reported **(not confirmed)** | Candidate A: every record through the Keystore (§4.3) |
| `getrandom =0.2.17` | Random keys and nonces (C-4) | MIT OR Apache-2.0 | rust-random organisation, active; in `../mobile/` | A port over `getrandom(2)` with `unsafe` in `framebind-android` |
| `argon2 =0.5.3` (with `blake2`, `base64ct`, `password-hash`) | `AppPin` (C-12), piece 7 only | MIT OR Apache-2.0 | RustCrypto, active; in `../mobile/` | No app PIN: no duress PIN and no wrong-tries wipe; app lock uses the system prompt only |

No dependency for the attestation parser (C-11 (a)), for the Kotlin half (platform APIs only) or for the desktop parts (not scheduled). Every crate goes through `cargo deny check`; versions are pinned exactly (root `CLAUDE.md` §5).

## 20. What cannot be verified with the hardware at hand

The phone at hand: a Poco X8 Pro, Android 16, HyperOS 3.0, MediaTek MT6899, no MTE (part S task 1). No Pixel, no GrapheneOS phone, no forensic tool, no second phone.

**Whether the Poco has StrongBox** is unknown. Two ways to read it: the maintainer runs `adb shell pm list features | grep -i strongbox` (the feature `android.hardware.strongbox_keystore`), or the gallery's Security page (P1a) shows `hasSystemFeature(FEATURE_STRONGBOX_KEYSTORE)` and `KeyInfo.getSecurityLevel()` of a key it made.

Nothing in this table has run: the pieces are not built. "Planned" names the check the plan carries.

| Claim | Planned check | State |
| --- | --- | --- |
| A copied disk is ciphertext (G-A) | `run-as` listing and a scan for marker strings (§5.12) | Planned on the Poco, not run |
| A copy restored without the keys opens nothing (G-C) | Copy out, clear data, copy back: `KeyLost` (§5.12) | Planned on one phone, not run; a restore on a second phone cannot be tested (no second phone) |
| `WhileUnlocked` keys refuse use while locked | A test build reads once `isDeviceLocked()` is true: `Locked` | Planned on the Poco (HyperOS's keystore2), not run |
| keystore2 clears the super key at lock, so an exploit in AFU cannot use the key | AOSP source read; the behaviour above | Designed, not proven against an exploit |
| A forensic tool's AFU extraction gets only ciphertext from sealed storage | No tool at hand | Designed, not proven |
| BFU behaviour | The phone's own encryption; not the framework's | Not tested by this work |
| Offline brute force of the app PIN needs the phone (G-E) | Tests that the PIN key alone opens nothing | Planned as code tests, not written; not testable against a lab |
| Auth-bound keys need a fresh prompt per use | §6.6 on the Poco, if its fingerprint sensor is class 3 | Planned if the sensor is class 3, not run |
| Device integrity on a GrapheneOS or Pixel phone | Synthetic chains in tests; the Poco's real chain | GrapheneOS and Pixel: not tested (no device) |
| The refusal under a real debugger on a release build | A test build that forces the decision | Designed, not proven (no root) |
| `PR_SET_DUMPABLE` keeps tombstones working | A forced crash on the Poco after the call | Planned on the Poco, not run |
| The panic wipe cannot be undone | Keys deleted, files deleted, a kept file answers `KeyLost` | Proven only against someone who did not image the phone first (§12.4) |
| The inactivity wipe after N days | A test build with N in minutes; a clock set back by the test | Planned on the Poco for the job, not run; the validity end against a clock change needs only Settings access |
| Desktop parts | None | Design only |

## 21. Sources

Read for this spec (2026-11-22):

- Signal, "Exploiting vulnerabilities in Cellebrite UFED and Physical Analyzer from an app's perspective", 2021-04-21, signal.org/blog/cellebrite-vulnerabilities/.
- Amnesty International Security Lab, "Cellebrite zero-day exploit used to target phone of Serbian student activist", 2025-02-28, securitylab.amnesty.org; it quotes Amnesty's "A Digital Prison", 2024-12-16.
- MSAB, "XRY 10.11.1", 2024-10-30, and "Q3 2025 Major Release is now available", 2025-10-01, msab.com/updates/.
- Magnet Forensics, "Graykey supports full access for Google Pixel Series 6 and 8", 2024-01-11, magnetforensics.com/blog/; "Graykey for Android devices" (no date on the claims).
- M. Zinkus, T. M. Jois, M. Green, "Data Security on Mobile Devices: Current State of the Art, Open Problems, and Proposed Solutions", arXiv 2105.12613 (May 2021), the first part of the text.
- Bruce Schneier, "What Graykey Can and Can't Unlock", 2024-11-26 (a summary of 404 Media's report).
- 404 Media, "Leaked Docs Show What Phones Cellebrite Can and Can't Unlock", Joseph Cox, 2024-07-17 (the free part).
- developer.android.com: "Android Keystore system"; `KeyGenParameterSpec.Builder`; "Verify hardware-backed key pairs with key attestation" (the roots, RKP, the revocation list, the caution on on-device checks).
- source.android.com: "File-based encryption".
- AOSP `system/security/keystore2/src/super_key.rs` at `android16-release`.
- Android SDK android-36 sources on this machine: `BiometricPrompt.java`, `KeyProtection.java`, `PackageManager.java`, `Intent.java`, `KeyguardManager.java`; NDK 30.0.16248370 headers: `sys/random.h`, `linux/prctl.h`, and the search for a Keystore API (none).
- Apple Platform Security, "The Secure Enclave", 2024-12-19.
- learn.microsoft.com: `SetWindowDisplayAffinity`; `CryptProtectData`.
- Cornell Legal Information Institute, 18 U.S.C. § 1519.
- This repository: the files named in each section, read on 2026-11-22.

Secondhand (a report of a document not read in full): the October 2025 Cellebrite "Android OS Access Support Matrix" as transcribed on discuss.privacyguides.net (thread of 2025-10-30) from a screenshot posted on the GrapheneOS forum and reported by 404 Media ("Someone Snuck Into a Cellebrite Microsoft Teams Call and Leaked Phone Unlocking Details", late October 2025, paywalled); the February 2025 matrix as discussed on discuss.privacyguides.net (2025-03-18); GrapheneOS staff statements on the GrapheneOS forum (2024 to 2025) about Titan M2 and auto-reboot.

Not confirmed (search summaries, refused fetches, inferences): source.android.com "KeyMint functions" on rollback resistance (a search summary only); Cellebrite's Premium page and its 2026 blog (HTTP 403); Android's 72-hour restart through Google Play services (April 2025 reports) and Android 16's Advanced Protection; iOS 18.1's inactivity restart (November 2024 reports); RIPA 2000 sections 49 and 53 (the page did not load); the NCC Group review of the RustCrypto AEAD crates; Shakevsky, Ronen and Wool, USENIX Security 2022, on Samsung's TEE; every desktop claim marked so in §5 to §15.
