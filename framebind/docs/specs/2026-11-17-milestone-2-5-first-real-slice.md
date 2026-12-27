# Milestone 2.5: the first real slice (design)

**Date:** 2026-11-17
**Status:** design, not approved as a whole. On 2026-11-19 §18 records each decision's state: 1, 3, 4, 5, 7, 8, 12, 13, 18 to 21, 23 and 25 answered, 16 replaced by part S, 17 waiting for the maintainer, the rest decided when their part is planned. Revised 2026-11-17 after two reviews (an accuracy review and a security review), with the maintainer's answer to decision 13 and one item he added to part E. Where the parts stand on 2026-11-19 ([`../status.md`](../status.md) holds the detail): part A is being built (tasks 1, 2a to 2e and 5 done, task 3 in progress; uncommitted); parts B, C and E are built and reviewed and, by AGENTS.md rule 17, not done, since their native comparisons are open; part K (built-in components, [plan](../plans/2026-11-18-m25-k-builtin-components.md)) has tasks 1 to 4 and 1a done; part S (security hardening, [spec](2026-11-19-security-hardening.md)) is planned, its task 1 in progress. Parts D, F and G have plans of 2026-12-06 ([D](../../../mobile/docs/plans/2026-12-06-m25-d-https-transport.md), [F](../../../mobile/docs/plans/2026-12-06-m25-f-core-changes.md), [G](../../../mobile/docs/plans/2026-12-06-m25-g-app-slice.md)) and are not built; parts H, I and J are not built and have no plan. On 2026-12-06 the maintainer answered decisions 10, 11 (its `Cancelled` half), 14, 15, 22 and 24, the app's half of 16, and the plans' network-trust and file-move questions (D1 to D8, F3), every recommendation accepted; the question of what the phone keeps between launches (plan G's G1, which decision 1 (b) leaves open) stays open, waiting for the seized-phone design's details. Every other build-file, Gradle, permission, dependency, `memento-core` and key-handling point below waits for the maintainer's answer in §18; nothing in this document is approved by being written here.
**Surfaces:** the first-party app (new crates and a new Gradle project in `mobile/`), `memento-core` (small API changes, §9), `framebind-core` and `framebind-widgets` (thread results, form gaps, the wipe path), `framebind-android` and the Kotlin host (executors, wake, lifetime, screen safety), the build (`scripts/build-android.sh`, Gradle). iOS appears only where a host-contract duty is added.
**Read first:** [`../../AGENTS.md`](../../AGENTS.md), [`../../../mobile/AGENTS.md`](../../../mobile/AGENTS.md), the root [`../../../CLAUDE.md`](../../../CLAUDE.md) §4, §7, §9, §10 "Mobile"; [`../roadmap.md`](../roadmap.md) §5 "Phase 1" and §6 (R-APP-1, R-PKG-2, R-CORE-2 to R-CORE-10, R-CORE-24, R-CORE-26); the backlog's "Milestone 2.5" section ([`../plans/2026-11-11-mobile-review-backlog.md`](../plans/2026-11-11-mobile-review-backlog.md)); the client spec [`2026-11-09-rust-native-clients-design.md`](2026-11-09-rust-native-clients-design.md) §6.1, §6.2, §7, §9; [`2026-11-13-components-plugins-design.md`](2026-11-13-components-plugins-design.md) §5.2, §5.3; the API protocol [`../../../mobile/docs/specs/2026-11-09-rust-core-api-protocol.md`](../../../mobile/docs/specs/2026-11-09-rust-core-api-protocol.md).

Paths are relative to the repository root unless they start with `crates/`, `android/`, `scripts/` or `docs/`, which are under `framebind/`. Every existing code name, path and constant below was checked with `grep` on 2026-11-17; the file is named where it matters. **(proposed)** marks a name or a behaviour that does not exist yet. **(inference)** marks a reading no source confirms. **(to verify)** marks a platform fact this design relies on that was not checked in a source or on the phone; the plan's first task checks each one. A claim taken from a document links to it; where the documents disagree with each other or with the code, §19 lists it and the design follows the code.

## Summary

Milestone 2.5 is the first time the framework runs the first-party app: the maintainer signs in on the phone (email, password, a TOTP code when the account has one), approves the device by comparing the verification code on another device, and sees a read-only list of his real notes, with keys in memory only and a sign-in on each launch. Around that slice it carries framework work the roadmap places in phase 1.

The design cuts the milestone into parts (§3). The slice's critical path is: **A** the app wiring (R-PKG-2) and an empty app shell; **B** per-plugin executors, a cancel path and a cancel token for blocking calls (R-CORE-3); **C** results from Rust threads delivered to the UI thread (R-CORE-2); **F** the `memento-core` changes; **D** the HTTPS transport plugin; **E** the sign-in screen's form gaps; **H**, the wipe path and screen safety (R-CORE-8), because the slice's sign-out, lock and read-only note use it; **I1a**, the part of R-CORE-7 that ends the session after a panic; then **G**, the app slice itself. H and I each get a spec of their own first, as the backlog asks. The rest of I (I1b, I2) and **J** (the framework items the slice does not use: R-CORE-4, R-CORE-5, R-CORE-6, R-CORE-10's ranges, R-CORE-24) run beside the slice.

Five findings shape the design:

- **A device identity held only in memory cannot be approved twice under one device id.** The backend answers `409 DEVICE_IDENTITY_CHANGED` to an approved, active device that presents another public key, before it looks at `forceReissue` (`backend/src/modules/identity/devices/deviceAuthorization.routes.ts`, the `existing.publicKey !== publicKey` check). With nothing persisted, each launch is a new device: a new approval, a new device entry and a new-device email and notification, and approving becomes routine, which weakens the code comparison the approval rests on (§10.3; decision 1).
- **Sign-out and lock must not wait for the worker.** The worker that holds the keys may be parked in a network call or inside Argon2id. The UI thread therefore holds a session control (an "ended" flag and a cancel token, neither a key) that ends every call in flight and refuses new ones for that session at once; the worker drops its keys before it sends anything to sign out (§10.5).
- **Keys must not stay in a backgrounded, frozen process without limit.** A check on return is not enough (root `CLAUDE.md` §9, client spec §7.2). The design signs out when the phone locks and runs a timed wipe while the process still runs, each behind a probe on the phone (§10.6; decision 8).
- **The wake from a Rust thread needs no new mechanism on Android.** Kotlin's pump posts a delivery to the main thread after every message it takes, including a message kind it does not know (`PluginBridge.kt`, `pumpLoop`, the `finally` block). A coalesced wake flag in the existing plugin queue gives R-CORE-2 its wake with no `JavaVM` attach, no new `unsafe` and no new dependency (§6).
- **A blocking plugin call could be ended, before part B (built 2026-11-17, §5), only by its reply, its timeout or `close`** (`crates/framebind-core/src/plugin/bridge.rs`, `call_blocking`), and `HttpsURLConnection` has no whole-request timeout (to verify). The transport's deadlines and a sign-out that must not wait for the network need R-CORE-3's cancel path and a cancel token; that is why the two land together (§5, §7.4).

## 1. Why

Spec §9 sets the proof: "the maintainer signs in and sees real notes on the phone". The roadmap's exit for phase 1 adds that "the gallery and the first-party app both build from their own folders with no edit to `scripts/` or `android/host`" and that "the 2.5 backlog items are closed or moved with a recorded reason" ([`../roadmap.md`](../roadmap.md) §5, Phase 1). The order of phase 1 is decided for R-APP-1 with R-CORE-3, for the backlog's 2.5 section (R-CORE-4 to R-CORE-8), for R-CORE-2, R-CORE-24 and R-CORE-26's window size and lifecycle states (D-SCOPE-16), and for R-PKG-2's mechanism (D-PLUGIN-09). Proposed, not decided: R-PKG-2 as the first step, R-CORE-10's ranges, merging and disabled taps, and R-CORE-9's form gaps (same section).

What exists on 2026-11-17 (checked in the code):

| Piece | State | Where |
| --- | --- | --- |
| The client core: crypto formats, sign-in with TOTP, refresh, logout, device approval, items | Built and tested (M1b, M1c), with e2e tests against a local backend | `mobile/crates/memento-core/src/api/`, `mobile/crates/memento-core/src/items/` |
| A blocking `Transport` seam with a fixed contract | Built; the only implementation is `UreqTransport` (feature `http-ureq`, off in Android builds) | `mobile/crates/memento-core/src/api/transport.rs`, `http.rs` |
| A generic Android host and one app (the gallery) | Built; one app crate hard-coded in the build script | `crates/framebind-android/`, `crates/framebind-gallery-android/`, `scripts/build-android.sh` (`app_crate="framebind-gallery-android"`) |
| The plugin channel with a blocking front end and sensitive channels | Built (P1); one shared background thread for every background plugin, until part B (§5, built 2026-11-17) | `crates/framebind-core/src/plugin/`, `android/host/src/main/java/dev/framebind/host/plugin/PluginBridge.kt` |
| A way to hand a Rust thread's result to the UI thread | None in the public API; the guide's workaround polls with a sleeping ticker | [`../guides/extending.md`](../guides/extending.md) §8.3 |
| Text fields, a secret field that re-masks, dialog, snackbar, spinner, virtual list, navigator | Built (2c, P2) | `crates/framebind-widgets/src/` |
| A first-party app crate, Gradle module, transport plugin | None | |

## 2. Goal and non-goals

### 2.1 Goal, in measurable terms

1. **The exit proof.** On the test phone, with a non-debuggable build and the account and backend of decisions 18 and 21: from a cold start of the first-party app, sign-in with email and password (and a TOTP code if the account has 2FA), the verification code shown, approval on another device, then a list of the newest notes whose titles the maintainer matches against the website's by eye, and a note opened read-only whose text matches the website's. Recorded as steps with times in the results file, with no personal data in it (§16.3).
2. **Two apps, no framework edit.** The gallery and the first-party app each build with one command from their own folder; adding the first-party app edits no file under `framebind/scripts/` or `framebind/android/host/`, and no framework file carries a `memento` name (AGENTS.md rule 10). Checked by `git diff --stat` over those paths in the part A proof and by `grep -ri memento` over the framework's code and build folders (`framebind/crates`, `framebind/android`, `framebind/plugins`, `framebind/examples`, `framebind/scripts`) returning nothing; the documents name the app on purpose.
3. **Keys in memory only.** After the app's process ends, nothing of the session is on the device: no file, preference or Keystore entry is written by the app. Checked by review of the app's code (it has no storage code and no Keystore use), and on the phone with `adb shell run-as` listing the app's data folder after a session of a **debug build that has only ever signed in to the test account** of decision 22, never the maintainer's own account (§16.3). `run-as` cannot show Keystore entries; that half stays a review check. The one thing the session may leave outside the app is what the keyboard learned of the email (the email field is not a secret kind; §14.1).
4. **The framework's promises hold with the app running.** No frame at rest on the notes list (a host test and a device frame count over 10 s of rest); zero UI-thread heap operations per steady frame (the existing host heap tests, plus one for a list at rest); the List page budget of `AGENTS.md` unchanged for the gallery.
5. **The transport's contract holds, with two recorded deviations.** Every line of the `Transport` security contract (`transport.rs`) has a test on the Kotlin side or the Rust side (§7.9), including the 10 s connect bound (a watchdog, §7.4) and "nothing logged" (a source check that the transport's files have no logging call, and Kotlin's no-logging rule). Two lines cannot be met by an app and are recorded as deviations for the maintainer (decision 25): the contract's "network inspectors" (Android Studio's inspector can see a debuggable build's traffic, to verify; met by never using a real account on a debuggable build, decision 22), and the contract's wiping of copies the platform's HTTP stack keeps (§7.7).
6. **The backlog's 2.5 section is closed or moved**, each item with its part or its recorded reason (§3.3).
7. **Size.** The first-party app's arm64 APK size is measured and recorded against the 5 MB per-phone budget (spec §4.3); a growth of the framework's own library by more than 1 MB from any part is flagged.

### 2.2 Non-goals

- Sync, the encrypted local store, the offline queue, keys sealed in the Keystore, biometric unlock: milestone 1d (R-APP-2).
- Editing, creating or deleting anything; vault, prompts and links screens: milestone 3 (R-APP-3).
- Rendering a note's HTML or Markdown as rich text, images and attachments (spec §6.1: not in v1).
- Making Android an account's first device, legacy accounts, recovery (spec §6.1; the app tells such accounts to finish setup on the website).
- Approving other devices from Android (spec §6.1).
- Certificate pinning (an open decision for milestone 4; spec §7.3).
- Store signing, App Bundles, the app icon (milestone 4).
- iOS, beyond stating the new host-contract duties.

## 3. The parts and their order

### 3.1 Parts

Each part is planned, built, reviewed and proven on its own. "Spec first" means its design here is an outline and its own spec comes before its plan.

| Part | What | Roadmap items | Depends on | Done when |
| --- | --- | --- | --- | --- |
| **A** | One manifest per app; the gallery wired through it; the first-party app's empty shell (one screen, no plugins) building from `mobile/` | R-PKG-2, the metadata half of R-PKG-9 | build-file approval (decisions 3, 4) | §4.7 |
| **B** | Per-plugin executors, a cancel path off the call thread, a cancel token for blocking calls, test support for `PluginCall` | R-CORE-3, R-PKG-5, R-CORE-9's `PluginError::Cancelled` line | decision 23 for the test support | §5.7 |
| **C** | A value from any thread delivered to the UI thread, with a wake | R-CORE-2 | none | §6.7 |
| **D** | The HTTPS transport plugin (Kotlin half and the Rust `Transport`), the network security config and `INTERNET` | R-APP-1 (transport), O-M10 | A, B, C (its proof screen), F (`NetworkError::Cancelled`) | §7.10 |
| **E** | The sign-in screen's form gaps: an opt-in enabled value on an element's activation (the maintainer, 2026-11-17), `Button::enabled`, `TextField::enabled`, an error text slot, a focus handle, an eye label, copy refused on a field | R-CORE-9 (form lines) | none | §8.4 |
| **F** | `memento-core`: refresh retry, a public `Clock` and the boot-time clock in `framebind-android`, email redaction, a cancelled network error | O-I5, O-M5, O-M7 | `memento-core` approval (decisions 9 to 11) | §9.5 |
| **H** | The wipe path, `Navigator::reset`, re-masking on lock, overlay protection, the keyboard items | R-CORE-8 (O-I1, F-M11, O-M11, F-M2, F-M3, F-M10, F-M6) | spec and threat model first (§11) | §11.4 |
| **I1a** | A panic ends the session: a fatal hook the host calls after a caught UI-thread panic, the wipe, a failure screen, a panic hook that logs the location only | R-CORE-7 (O-I3's panic half, O-M9) | H (`App::wipe_sensitive`) | §12.4 |
| **G** | The app slice: sign-in, TOTP, device approval, the notes list, the read-only note, sign-out, background and lock | R-APP-1 | A, C, D, E, F, H (`App::wipe_sensitive`, the sensitive text element, `Navigator::reset`), I1a | §10.8 |
| **I1b** | The rest of failure handling and the small items; window size and lifecycle states | R-CORE-7 (O-I3's render half, O-I7, O-M8, O-M13), R-CORE-26 | I's spec | §12.4 |
| **I2** | The process-scoped host | R-CORE-7 (O-I4, P1-D1) | I's spec; decision 6 | §12.4 |
| **J** | Framework items the slice does not use: accessibility roles and ranges, allocation-free signal writes, motion and power, the overlay layer | R-CORE-24, R-CORE-10 (ranges, meter, merging), R-CORE-5, R-CORE-6, R-CORE-4 | none; R-CORE-4 is P3's first need (decision 2) | §13 |

### 3.2 Order

```
A ───────────────────────────────┐
B ──┐                            │
C ──┼──► D ──────────────────────┤
F ──┘                            ├──► G (slice) ──► exit proof
E ───────────────────────────────┤
H spec ──► H ──┬─────────────────┤
               └──► I1a ─────────┘
I spec ──► I1b, then I2 (decision 6)
J: J1 roles and ranges, J2 signal writes, J3 motion, J4 overlay layer (beside the line above, in any order)
```

A first, as the roadmap proposes: every later part that touches the first-party app needs it to build. D needs B (its deadline and cancel, §7.4), C (its proof shows a result from a worker thread on screen) and F (`NetworkError::Cancelled`, the target of its cancel mapping, §7.2). C, E and F have no dependency on each other. H is on the exit's path: G's sign-out and lock use `App::wipe_sensitive` and `Navigator::reset`, and the read-only note shows decrypted text through the sensitive text element (all proposed in H), so H's spec must be approved before G's plan is final. I1a is on the exit's path because the exit build must not run on a host that goes on with its keys after a panic (decision 19; §14.5); it uses H's wipe. I1b, I2 and J are not on the slice's path: the exit (§2.1 item 1) does not need them, but the roadmap places them in 2.5 (decisions 2 and 6 ask where).

The roadmap's R-CORE-8 entry says "Depends on: R-CORE-7 (the lock path runs through the host)". In this design the lock runs through the app (`App::set_foreground`, the app's own lock check, and H's `App::wipe_sensitive`), which exist without the process-scoped host, so H does not wait for I2; the part that must come first is I1a's panic handling, which is on the path (§19).

Four of the maintainer's answers reshape this graph:

- Decision 1 (b), a sealed device identity, adds secure storage (a part of R-OFF-1 and a key-storage design) before G.
- Decision 6 (b), the process-scoped host before the slice, puts I2 (and its spec) before G.
- Decision 8 (c), the return check only, would remove the lock probes and the timed wipe from G (it does not meet root `CLAUDE.md` §9; §10.6).
- Decision 14 (a), titles only, removes the note screen and with it G's dependency on H's sensitive text element; G still needs H's wipe call and `Navigator::reset` for sign-out.

### 3.3 Where every item goes

Every item named in the task, in R-APP-1, and in the backlog's "Milestone 2.5" section with its two later subsections.

| Item | Part, or where it moves | Reason |
| --- | --- | --- |
| R-PKG-2 (one manifest per app, D-PLUGIN-09) | A | The first-party app is a second app (§4) |
| R-PKG-9 (package metadata) | A, the metadata keys only (named in §4.3); the naming rule and its checks stay in phase 0 | A's consistency check reads the metadata ([`../roadmap.md`](../roadmap.md) R-PKG-9 "R-PKG-2's consistency check reads the metadata"); it is not built ([`../status.md`](../status.md), "Next, in order", item 0); R-PKG-9 is Proposed, so taking its keys into A fixes their shape (decision 3) |
| R-PKG-5 (Kotlin plugin tests) | B, with the form of decision 23 | The transport's Kotlin half lives outside `:host` and cannot build a `PluginCall` while its constructor is `internal` (`PluginCall.kt`) |
| R-CORE-3 with P1-I3 | B | §5 |
| R-CORE-2 with O-I7's "designed channel from core threads" | C | §6 |
| R-CORE-7: O-I3's panic half (poison, wipe, failure screen; decision 19), O-M9 | I1a | §12; on the exit's path |
| R-CORE-7: O-I3's render half (a fatal state to Kotlin, one backend re-creation), O-I7 (handle table, thread assert), O-M8, O-M13's statistics line | I1b | §12 |
| R-CORE-7: O-M13's second half ("and ships the gallery") | Closed by A | The first-party app is its own APK with its own library; the gallery's code is not in it |
| R-CORE-7: O-I4, P1-D1 | I2 | §12; decision 6 |
| R-CORE-8: O-I1 | H | §11 |
| R-CORE-8: F-M11 | H, the lock trigger only | The focus, press and background triggers are built (`crates/framebind-widgets/src/field.rs`, `secret_field`'s docs and its three effects that set `revealed` false); only "on lock" is left, and a lock exists only from G on (§19) |
| R-CORE-8: O-M11, F-M2, F-M3, F-M10, F-M6 | H | §11 |
| R-CORE-8: O-I6 / F-I2 (clipboard clear in the background) | Proposed to move to milestone 3 (decision 12) | E lets a field refuse copy and cut, and the first-party app refuses them on its password and code fields, so 2.5 puts no secret on the clipboard; the mechanism needs device probes on API 30 to 36 and a security-page entry, and milestone 3 brings the copy that matters (a vault value) |
| T8 (an empty clipboard leaves a pending clear) | Closed with no work, recorded | The backlog calls it harmless; it goes with whatever O-I6 becomes |
| R-CORE-4 (overlay layer), with P2 M7 and M8 | J4; proposed to move to the start of P3 (decision 2) | R-CORE-11 depends on it; the slice uses at most one dialog built in a screen's root box, which works today (AGENTS.md "Common traps") |
| R-CORE-5 (allocation-free `Signal::set`, `Navigator::publish`, `Clock::step`) | J2 | No dependency on the slice |
| R-CORE-6: `Ticker::sleep_until`, thermal status, shorter motion while saving power, `Env::reduce_motion` | J3 | |
| R-CORE-6: the display's refresh rate as an input | Moves to phase 3 with R-CORE-1 (decision 2) | R-CORE-6 depends on R-CORE-1 for it ([`../roadmap.md`](../roadmap.md) R-CORE-6), and R-CORE-1 moved to phase 3 on 2026-11-16 (D-ANIM-05) |
| R-CORE-9: `Button::enabled` with a dimmed look, the error text slot, the focus handle; and, for the slice, `TextField::enabled`, an eye label for a secret field, copy refused on a field | E | The sign-in screen needs them ([`../roadmap.md`](../roadmap.md) R-CORE-9 "For"; §8.2) |
| An opt-in enabled value on an element's activation handler, as Jetpack Compose's `clickable(enabled = …)` (added by the maintainer, 2026-11-17) | E | §8.2; `Button::enabled` uses it |
| R-CORE-9: `PluginError::Cancelled` produced or removed | B | B's cancel token produces it (§5.4) |
| R-CORE-9: the other lines (show-while widget (part K task 7), root push handle and fixed text (both built in part K on 2026-11-19), `Flex` sizes, ticker handle, `Channel::listen` handle, effects at flush, animated scroll, edit filter, inherited values, the `bind_children` call lifetime) | P3, as the R-CORE-9 entry has it ("the rest beside P3") | Not needed by the slice; the roadmap's phase 1 text also proposes "its other quick wins" for 2.5 (§19) |
| R-CORE-10: `Semantics::disabled` refusing taps in the core | **Not built: decided by the maintainer on 2026-11-17** (decision 13: no). D-A11Y-07 stays in force | Each widget handles its own disabled state, for flexibility; the opt-in enabled value above gives widgets a way to do it in one place |
| R-CORE-10: numeric range, meter role, merged semantics | J1 | Same adapter mapping as R-CORE-24 |
| R-CORE-10: claiming keys, the adjustable role | Phase 2, as the roadmap has it | |
| R-CORE-24 | J1 | Decided for phase 1 (D-SCOPE-16) |
| R-CORE-26: window size and lifecycle states | I1b | Host values, the same JNI paths |
| R-CORE-26: the locale, 12/24-hour, high contrast | Not in 2.5 (tier 2 and 3, as the roadmap has it); the `configChanges` question is I2's | |
| The HTTPS transport plugin | D | §7 |
| O-M10 (network security config with `INTERNET`) | D | §7.6 |
| O-I5, O-M5, O-M7 | F | §9 |
| F-M2, F-M3, F-M6 | H | §11 |
| The app slice | G | §10 |
| P2 M19 (builder setters for `EditColors`, `InputConfig`) | R-PKG-6, phase 4, as the roadmap has it | An "API before publishing" item |
| "From P2": remove animations; disabled taps refused in the core; range and meter | J3; not built (decision 13, answered no); J1 | As above |
| "From P2": percentage children, arc or path, theme constructors, the `TestNative` answering helper, column wrap; the two decided items | R-CORE-14, R-CORE-13, R-CORE-15, R-DX-1, R-CORE-14; no work | The roadmap's assignment (backlog note of 2026-11-15) |
| "From the documentation pass": API before publishing; the `framebind-android` API list | R-PKG-6, phase 4 | As the roadmap has it |
| "From the documentation pass": the build script hard-coding the gallery; the second app's wiring; the limit and sensitive flag check | A | R-PKG-2 |
| "From the documentation pass": app-author gaps; Kotlin half tests; the outside test font; bidi; row heights; scale and rotation; the spring's allocations | R-CORE-9 (E and P3); B; R-OSS-5 (phase 0); R-CORE-18; R-CORE-14; R-CORE-13; J2 | As the roadmap has it |
| M1c's parked "halve `limit` on `TooLarge`" | G (the list's first page, §10.4) | M1c parked it for 1d, but 2.5 is the first client to list real notes (§19) |

## 4. Part A: one manifest per app (R-PKG-2), and the app shell

### 4.1 What exists

- `scripts/build-android.sh` builds one crate (`app_crate="framebind-gallery-android"`, `app_lib="framebind_gallery_android"`) into `android/gallery/src/main/jniLibs`, checks that the library exports `Java_dev_framebind_host_RustBridge_nativeCreate` with `llvm-nm`, then runs Gradle on all of `android/`.
- `android/settings.gradle.kts` includes `:gallery`, `:host` and `:plugin-demo` (its `projectDir` set to `../plugins/demo/android`).
- `android/gallery/build.gradle.kts` holds the gallery's id (`dev.framebind.gallery`), the `framebind.allowScreenshots` and `framebind.abis` properties, the `CheckPermissions` task against `permissions.allowlist`, and its `jniLibs` folder.
- `benchmarks/android-views/` is a standalone Gradle project built with the framework's wrapper (`android/gradlew -p ../benchmarks/android-views …`), with no second wrapper ([`2026-11-16-native-twin-benchmarks.md`](2026-11-16-native-twin-benchmarks.md) §2.1). That is the precedent for a second Gradle root.
- `mobile/Cargo.toml` carries, commented out, the lines an app crate needs: the path dependencies on the framework's crates, the `[patch.crates-io]` entry for the vendored `accesskit_android`, the `[profile.android-dev]` copy, and the `deny.toml` entries (D-OSS-12).

### 4.2 Where the first-party app's code lives

`mobile/` is the app's workspace (D-OSS-12), and no framework file may carry its name, so it cannot be an `include` in `framebind/android/settings.gradle.kts`. The layout **(proposed)**:

```
mobile/
  Cargo.toml                       + members, the patch entry, the android-dev profile (decision 4)
  deny.toml                        + the framework's licence and advisory entries (decision 4)
  scripts/e2e-local.sh             + runs memento-app's e2e tests too (decision 4; §16.2)
  crates/
    memento-core/                  unchanged except part F
    memento-app-transport/         (proposed) the transport's Rust half (§7.1): a plugin crate with
                                   R-PKG-9 metadata; depends on framebind-core, memento-core
    memento-app/                   (proposed) views and the session worker; depends on framebind-core,
                                   framebind-widgets, memento-core, memento-app-transport;
                                   #![forbid(unsafe_code)]
    memento-app-android/           (proposed) cdylib: one app! line and build.rs; depends on
                                   framebind-android, memento-app, memento-core (the clock, §9.2)
  app/
    framebind-app.properties       (proposed) the manifest (§4.3)
    android/                       (proposed) a standalone Gradle project, built with
                                   ../../../framebind/android/gradlew -p .
      settings.gradle.kts          includes :host (projectDir ../../../framebind/android/host) and :app
      build.gradle.kts, gradle.properties
      app/build.gradle.kts         applies the framework's app convention (§4.4)
      app/src/main/AndroidManifest.xml, res/, java/me/mementosite/app/
        MainActivity.kt            extends HostActivity unchanged; lists HttpsTransportPlugin (part D)
        transport/                 the transport's Kotlin half (D-PLUGIN-08: it lives with the app)
```

The transport's Rust half is a crate of its own, not a module of the views crate, so the consistency check (§4.4 item 6) sees a plugin crate with its own metadata, as it does for `framebind-plugin-demo`.

**`:host` in two Gradle roots.** The twin precedent covers only the wrapper: the twin never includes `:host`. `android/host/build.gradle.kts` uses project-relative paths only (its `codecVectors` task reads `layout.projectDirectory.file("../../plugins/codec-vectors.txt")`, checked), so it builds from another root; but two roots that include it both write `framebind/android/host/build/`, and two builds at once, or one after the other with different settings, would share that folder. **Recommended:** the app's root sets `:host`'s build directory inside its own folder (in its own build files, no framework edit; to verify that AGP 9.5.1 accepts a build directory set from the including root). The alternative is `includeBuild("../../../framebind/android")` with a dependency on `:host` by coordinates, which needs a `group` on `:host` (a framework build edit). Decision 4.

Names: the application id and namespace are `me.mementosite.app` (reserved for the first-party app, D-OSS-08); the crates carry the app's name because they are the app's, not the framework's (AGENTS.md rule 10 governs framework names). The rule's last sentence ("Only `memento-core` and the first-party app's future application id carry that name") can be read as covering the app's crates too; decision 4 asks.

### 4.3 The manifest

D-PLUGIN-09 decides one manifest per app, read by the build, listing the app's library, plugins and permissions, checked against the Rust dependencies. Its name and format are open.

| Format | Reader on the Gradle side | Comments for review notes | Lists | Cost |
| --- | --- | --- | --- | --- |
| TOML (`framebind-app.toml`, the roadmap's sketch) | A TOML library in the build script's classpath: a new build dependency | Yes | Native | A dependency to approve (AGENTS.md rule 3); the closest match to Cargo |
| JSON (`framebind-app.json`) | The JSON reader Gradle ships with its Groovy runtime (to verify that a Kotlin script plugin sees it) | No | Native | No comments, so the permission notes `permissions.allowlist` carries today have no home |
| Java properties (`framebind-app.properties`) | `java.util.Properties`, in the JDK | Yes, on lines of their own (`#` starts a comment only at the start of a line) | Flat keys | Lists are spelled as keys; no dependency anywhere, and a Swift or shell reader is a few lines |

**Recommended: Java properties.** It needs no dependency on any side (Gradle now, the iOS build and the CLI later), keeps comments for the review notes the allowlist has today, and the manifest's content is flat. The format is a build-configuration choice: decision 3.

```properties
# mobile/app/framebind-app.properties (proposed format)
app.android.id = me.mementosite.app
# The Cargo workspace that builds the library, relative to this file.
app.rust.workspace = ../..
app.rust.crate = memento-app-android
# Build values handed to both halves: an environment variable for the Rust build and a
# BuildConfig string for Kotlin (§7.8). Nothing overrides them at run time.
app.env.API_HOST = api.mementosite.me
# Plugins: one entry per plugin crate, its Gradle module and its Kotlin class.
plugin.memento-app-transport.module = :app
plugin.memento-app-transport.class = me.mementosite.app.transport.HttpsTransportPlugin
# Every permission the merged manifest may request, with its reason.
# INTERNET: the HTTPS transport (part D).
permission.android.permission.INTERNET = true
```

The gallery's manifest is `android/gallery/framebind-app.properties` (proposed), with the demo plugin and no permission. The gallery's Android module stayed in place when this spec was written: `scripts/measure.sh` and `scripts/compare.sh` named its `build/outputs/…` (checked). Task N22 of the grade A plan moved it to `android/gallery` on 2026-11-24, with those two paths.

**The plugin metadata (R-PKG-9's keys, proposed here).** A plugin's Rust crate carries, in its `Cargo.toml`:

```toml
[package.metadata.framebind]
kind = "plugin"
channel = "me.mementosite.app.https"     # one channel per plugin crate, as every plugin today
sensitive = true
max-message = 33619968                   # bytes; the Rust Channel's max_message
```

Nothing else: the Kotlin module and class are the app's to name (in its manifest), because the same Rust half could be served by different native halves. An app-local plugin carries the same keys; that is why the transport's Rust half is a crate (§4.2).

### 4.4 The convention

| Option | How | Trade-offs |
| --- | --- | --- |
| (a) A precompiled convention plugin in an included `build-logic` build | `id("framebind.android.app")`; needs the `kotlin-dsl` Gradle plugin | Gradle-native and publishable later; `kotlin-dsl` is a build dependency to approve |
| (b) A shared script plugin | `apply(from = "…/framebind/android/framebind-app.gradle.kts")` **(proposed file)** in each app module | No new dependency; weaker IDE support; publishing it later (R-PKG-1) means turning it into (a) |

**Recommended: (b) now, (a) when the framework is published.** It meets D-PLUGIN-09 ("Gradle convention plugins read it") in the plain sense of a shared Gradle convention, with no new dependency; decision 3 confirms the reading. The script, given the app's manifest path:

1. Sets the application id from `app.android.id`. It does **not** write activity attributes (no manifest placeholder or overlay is needed): it **checks** the merged manifest and fails the build unless the launcher activity has `android:hardwareAccelerated="false"` and the `configChanges` set `ManifestCheck.verify` requires, the application has `android:allowBackup="false"` and `android:dataExtractionRules`, the network security config is referenced with `android:usesCleartextTraffic="false"`, and no component other than the launcher activity is `exported="true"`. A check needs no AGP mechanism to verify, and an app keeps its manifest in its own words.
2. Registers a task that runs `cargo ndk -t <abi> -o <module>/build/jniLibs/<variant> build -p <app.rust.crate>` in `app.rust.workspace`, with `--profile android-dev` for debug and `--release` for release, and the `app.env.*` values as environment variables. Each app and each build type writes its own `jniLibs` folder, which ends the stale-library trap ([`../guides/building-an-app.md`](../guides/building-an-app.md) §1.4) and the backlog's O-M38 (inference: O-M38 is milestone 4's; recorded as done early if the plan keeps this).
3. Runs today's symbol check (the `llvm-nm` step of `build-android.sh`) on that library.
4. **Checks, does not generate, the plugin list.** The app builds its list in `HostActivity.plugins` itself (the transport takes its allowed host as a constructor argument, §7.8). The convention generates `FramebindPluginMetadata.kt` **(proposed)** in the app's unit-test sources: for each manifest entry, the class name and the Rust half's `channel`, `sensitive` and `max-message`; and a generated JVM test that each class exists and implements `Plugin`. Each plugin's own unit test (§7.9) asserts its `channel`, `maxMessage` and `sensitive` against those constants, so the two halves cannot drift without a failing test.
5. Runs today's `CheckPermissions` task against the `permission.*` keys instead of `permissions.allowlist`.
6. The **consistency check:** `cargo metadata --format-version 1` in the app's workspace (parsed with the JSON reader Gradle ships, to verify; if the script cannot see it, a small Rust check binary in `framebind/` reads the metadata instead, decision 3); every crate in the app crate's dependency tree whose `[package.metadata.framebind]` says `kind = "plugin"` must have a `plugin.<crate>.*` entry, and every entry must name such a crate.
7. Refuses a release build of an app whose manifest sets `app.allow-screenshots = false` (proposed key) when `framebind.allowScreenshots` is passed, so the first-party app's release can never ship without `FLAG_SECURE` (O-M12's intent, applied early to this app only).

`scripts/build-android.sh` gains `--app <folder>` **(proposed)**, default `android/gallery`, and becomes: resolve the folder's Gradle root, run `android/gradlew -p <root> <task>` with the same `framebind.abis` and `framebind.allowScreenshots` properties. That is the one edit to `scripts/` in part A itself; adding an app afterwards edits no framework file.

### 4.5 Every build file part A touches

All need the maintainer's approval (AGENTS.md rule 4; decisions 3 and 4).

| File | Change |
| --- | --- |
| `framebind/android/framebind-app.gradle.kts` | New: the convention (§4.4) |
| `framebind/android/gallery/build.gradle.kts` | Applies the convention; its cargo, jniLibs and permission logic moves into it |
| `framebind/android/gallery/framebind-app.properties` | New: the gallery's manifest; `permissions.allowlist` is folded into it and removed |
| `framebind/scripts/build-android.sh` | `--app <folder>`; the cargo and symbol steps move to Gradle |
| `framebind/plugins/demo/rust/Cargo.toml` | `[package.metadata.framebind]` (§4.3) |
| `mobile/Cargo.toml` | Three members; the `[patch.crates-io]` entry and `[profile.android-dev]` uncommented |
| `mobile/deny.toml` | The framework's Zlib licence and the two font-crate advisory ignores (its own comment says so) |
| `mobile/scripts/e2e-local.sh` | Also runs `memento-app`'s e2e tests (feature `e2e`, §16.2) |
| `mobile/app/framebind-app.properties`, `mobile/app/android/**` | New: the app's manifest and Gradle project, with `:host`'s build directory set inside it (§4.2); the app manifest with `allowBackup="false"`, data-extraction rules excluding everything (as the gallery's), the network security config (§7.6); `BuildConfig.API_HOST` from `app.env.API_HOST`; JUnit 4 (`junit:junit:4.13.2`, the version `:host` already tests with) for the Kotlin tests |
| `.gitignore` (root) | The new Gradle project's build folders, as for the twin |

### 4.6 What stays unchanged

`:host`'s sources and build file (to verify: depends on the build-directory point of §4.2, and on decision 23's test support), the JNI symbols, the `app!` macro, `AppConfig`, the gallery's application id and its APK path, `measure.sh`, `compare.sh`. The gallery's build output is byte-for-byte the same in content (inference; the plan checks the APK's file list and the library's exported symbols before and after).

### 4.7 Done when

- `scripts/build-android.sh debug` builds the gallery as today, and `--app ../mobile/app` builds the first-party app's shell (one screen with the app's name, no plugin); both install side by side.
- The shell's files are all under `mobile/` and the root `.gitignore`, and no file under `framebind/scripts/` or `framebind/android/host/` differs from before the shell was added (the plan's departure 3: checksums of those folders before and after, because no commit is made during the work and `git diff --stat` does not list untracked files).
- The consistency check has a failing test for each mismatch (a plugin crate without an entry, an entry without a crate), on a fixture workspace made for the test; the generated metadata test fails for a plugin whose limit or flag differs.
- The merged-manifest check fails a build without `allowBackup="false"`, without data-extraction rules, with `usesCleartextTraffic` not false, with a second exported component, or without the host's activity attributes (a fixture per case).
- The permission check still fails a build whose merged manifest asks for an unlisted permission (a test as today's).
- `building-an-app.md` §1, `writing-a-plugin.md` §5.4, `extending.md` §12 and §13.2 and `reference/framebind-android.md` describe the new way (R-PKG-2 "Done when").

**As built (2026-11-18 to 2026-12-06; [part A plan](../plans/2026-11-17-m25-a-app-manifest.md), "Where this plan departs from the spec's text" and "Execution notes").** Where §4.2 to §4.7 say otherwise, the code is:

- **The convention is a Gradle plugin in an included build** (§4.4 describes a shared script): `dev.framebind.app`, written in Java, in `android/build-logic`, by the maintainer's answer of 2026-11-17 after the first probe showed that a script applied with `apply(from = ...)` cannot see AGP's types. AGP 9.5.1 is named once, in that build. The plugin applies `com.android.application` itself and sets the application id and the NDK version.
- **The manifest has more keys** than §4.3's sample: `app.android.project` (the Gradle root), `app.android.module`, `app.allow-screenshots`, `app.env.<NAME>`, `permission.<name>` and `security.off.<name>`. `app.rust.workspace` is relative to the manifest's folder, so the first-party app's is `..`. The library's name is read from `cargo metadata`.
- **The checks** are more than §4.4 lists: the merged-manifest rules (also on the final manifest and on the test APK's), the plugin list in both directions with the plugin crates' metadata checked, the native library's entry point and 16 KB alignment, and the refusals the plan's notes list. The network rule differs from §4.4 item 1: with `INTERNET` the merged manifest needs `networkSecurityConfig` and `usesCleartextTraffic="false"`; without it `usesCleartextTraffic` must not be `true`.
- **The generated metadata test** (§4.4 item 4) compares each plugin class's companion constants `CHANNEL`, `MAX_MESSAGE_BYTES` and `SENSITIVE` with the plugin crate's `[package.metadata.framebind]` (the decision of 2026-12-06: the class carries them, and the check reads them without building the plugin), and the app module declares JUnit. A module with no plugin entry gets no generated file.
- **`:host` in two roots:** the app's root sets `:host`'s build folder inside its own root, as §4.2 recommends; AGP accepted it. The app's Gradle root is not covered by `framebind/android/gradle/verification-metadata.xml`.
- **Part A's `mobile/` files:** two crates (the transport crate is part D's), `mobile/app/framebind-app.properties`, `mobile/app/android/`, and a refreshed `mobile/Cargo.lock`; no `e2e-local.sh` change, no network security config and no `API_HOST` (parts D and G).
- **Builds:** `scripts/build-android.sh --app <folder>` builds one app at a time (a lock folder) and runs `cargo fetch --locked` first; cargo runs with `--locked --offline` inside the plugin.

## 5. Part B: per-plugin executors and a cancel path (R-CORE-3)

### 5.1 What exists

As it stood before part B was built (2026-11-17); the code as built is in "As built" at the end of §5.

`PluginBridge.start` makes one single-thread executor for every plugin with `runsOnMain = false` (`Executors.newSingleThreadExecutor`, thread `plugin-background`), and `Entry.executor` picks the main executor or that one. The pump hands `KIND_CANCEL`, `KIND_LISTEN` and `KIND_UNLISTEN` to the same `entry.executor`, so a background plugin blocked in `onCall` gets its `onCancel` only after `onCall` returns (`PluginBridge.kt`, `handle`). `shutdown` shares one 2 s budget (`JOIN_TIMEOUT_MS`) across closing the queue, joining the pump and `awaitTermination` of the one executor. D-PLUGIN-07 accepted this for P1 only.

On the Rust side, `BlockingChannel::call` parks until the reply, its timeout or `close`; on timeout it sends `Outgoing::Cancel`. No other thread can end it, and `PluginError::Cancelled` is never produced (backlog "From the documentation pass").

### 5.2 Options

| | (a) One thread per background plugin | (b) A bounded pool per plugin, its size declared by the plugin | (c) One shared pool with a queue per plugin |
| --- | --- | --- | --- |
| Isolation | Full | Full | Partial: a plugin that fills the pool starves the others |
| Concurrent calls of one plugin | No | Up to its declared size | Up to the pool's size |
| Threads at rest | One per background plugin, made at first call | The same, growing to the size under load | Fixed |

**Recommended and decided here: (b).** `Plugin.concurrency: Int` **(proposed)**, default 1, read once at start like `maxMessage` (a value below 1 fails start-up, as a negative `maxMessage` does). A background plugin gets a `ThreadPoolExecutor` whose core and maximum size both equal `concurrency`, with `allowCoreThreadTimeOut(true)` (as built, only above `concurrency` 1: a pool of 1 keeps its thread, so its calls keep arrival order; the cost is one parked thread per background plugin that has taken a call, until the bridge closes; §5, "As built") and a keep-alive **(proposed: 30 s, a placeholder the plan may change: long enough that a burst of calls reuses its threads, short enough that a plugin at rest holds none)**, and an unbounded `LinkedBlockingQueue`: a call beyond `concurrency` waits its turn and is never refused. (A core size of 0 with an unbounded queue would run one thread at most, and a hand-off queue would refuse the extra calls; the accuracy review, I1.) Its threads start at the first call, so a plugin never called costs none. Main-thread plugins are unchanged.

| | (i) Control hooks on the pump thread | (ii) One shared control thread | (iii) A control thread per plugin |
| --- | --- | --- | --- |
| `onCancel` while `onCall` blocks | Yes | Yes | Yes |
| A slow `onCancel` holds back | Every message of every plugin | Other plugins' cancels and listens | Only itself |
| Threads | None new | One | One per plugin |

**Recommended and decided here: (ii)**, `plugin-control` **(proposed)**, with the documented rule that `onCancel`, `onListen` and `onUnlisten` of a background plugin run there, may run while that plugin's `onCall` runs, and must return promptly (hand slow work to the plugin's own threads). Per plugin, listen and unlisten stay in order because one thread runs them. Main-thread plugins keep every hook on the main thread. The control executor is a single-thread `ScheduledThreadPoolExecutor`, so a plugin may also schedule a short deadline on it through `PluginHost` (**proposed: `PluginHost.schedule(delayMs, block)`**, used by the transport's connect watchdog, §7.4).

### 5.3 Life cycle

| Case | What happens |
| --- | --- |
| A cancel reaches the control thread before the call started on its executor | The call is marked abandoned (`PluginCall.abandon`, existing); `runCall` **checks it** before `onCall` (new check) and skips the call, wiping a sensitive payload |
| A cancel while `onCall` runs | `onCancel(callId)` runs on the control thread; the plugin stops its work (the transport disconnects, §7.4); the call's later reply is ignored (existing `done` flag) |
| Shutdown | Close the queue, shut the gate, join the pump, `shutdown` every plugin executor and the control executor, then await them all against the one shared 2 s budget (`JOIN_TIMEOUT_MS`); then detach in reverse order and release the handle, as today |
| A plugin's executor rejects work (only after shutdown, with an unbounded queue) | As today: answered `REPLY_HOST_GONE`, payload wiped |

### 5.4 Cancelling blocking calls from another thread: a cancel token

The app must be able to end a blocking call that another thread is parked in, and to refuse every later call of the same session, without a race between "check, then call" on the worker and "cancel" on the UI thread (the security review, H1). A cancel that only ends the calls in flight leaves that race open: a worker that checked a flag just before the cancel would still send its next call.

| | (a) `cancel_all` on the channel | (b) A cancel token per session, checked inside the bridge's lock |
| --- | --- | --- |
| Ends the calls in flight | All on the channel, whoever made them | Those made with the token |
| Refuses later calls | No (the channel is shared by every session) | Yes, every call made with a cancelled token fails at once |
| Race between a check and the cancel | Open | Closed: the token's state and the call's registration change under the bridge's one lock |

**Decided here: (b).** `CancelToken` **(proposed)**, `Send + Sync + Clone`, made with `CancelToken::new()`; `cancel(&self)` and `is_cancelled(&self)`. `BlockingChannel::call_with(method, payload, timeout, &CancelToken)` **(proposed)** registers the call with the token under the bridge's lock; if the token is cancelled already, the call fails `PluginError::Cancelled` before anything is sent, its payload wiped. `cancel` (any thread, the UI thread included, never blocks) marks the token, ends every call registered with it with `PluginError::Cancelled` (its parked caller wakes), and sends `Outgoing::Cancel` for each. `BlockingChannel::call` is unchanged (no token). This gives `PluginError::Cancelled` its producer (R-CORE-9's line).

`bridge.rs` is at its baseline length (832 lines, `scripts/size-baseline.txt`), so the blocking-call code (`call_blocking` and its waiting loop) moves to a new file `crates/framebind-core/src/plugin/blocking.rs` **(proposed)** before the token is added, and the bridge shrinks.

### 5.5 Test support for a plugin's Kotlin half (R-PKG-5)

A way to build a `PluginCall` whose answers go to a test callback, and a fake `PluginHost`, so the transport's Kotlin half (part D) is tested in its own module. Nothing is added to `:host`'s main source: a public factory there would let any plugin in a release build fabricate calls, which is the reason R-PKG-5 gives for its two options ([`../roadmap.md`](../roadmap.md) R-PKG-5: "a public factory in a separate test artifact (so production code cannot fabricate calls), or a `testFixtures` source set of `:host`. Open: which of the two"). Which of the two is decision 23.

### 5.6 Rules

`PluginBridge.kt` is at its baseline length (600 lines): the executor and control code goes into a new `PluginExecutors.kt` **(proposed)** first, and the bridge shrinks. `plugin/tests.rs` is at its baseline (1,168 lines): the Rust tests go in a new test file. Nothing is logged. No new dependency (`java.util.concurrent`).

### 5.7 Done when

The backlog's tests (P1-I3): a blocked `onCall` of one plugin does not delay another plugin's call; a cancel reaches a plugin while its `onCall` blocks; a cancel that arrives before its call starts skips `onCall`; two slow calls of one plugin with `concurrency = 2` run side by side, and a third waits; shutdown with two busy executors stays within the 2 s budget; a token cancelled from another thread wakes two parked callers with `Cancelled` and sends two cancels, a later reply is wiped (a sensitive channel), and a call made with the cancelled token fails at once with nothing sent; a cancel racing a new call (many iterations on two threads) never lets the call out after the cancel returned; the zero-filling of a sensitive payload on the cancel, exception and refused-executor paths. [`../guides/writing-a-plugin.md`](../guides/writing-a-plugin.md) §6 and §9 and [`../host-contract.md`](../host-contract.md) §12 updated. Native comparison: §15.2.

**As built (2026-11-17; [part B plan](../plans/2026-11-17-m25-b-plugin-executors.md), "Where this plan departs from the spec's text"; tasks 1a to 5 built and reviewed).** Where §5.2 to §5.6 say otherwise, the code is:

- **The pools' timeout (§5.2).** A pool of `concurrency` 1 never lets its thread time out: with core and maximum size 1 and a timeout, the one worker could retire as a call was queued and a later call overtake it (found in review and reproduced). Cost: one parked thread per background plugin that has taken a call, until the bridge closes. Pools above 1 time out after 30 s and promise no order.
- **`PluginHost.schedule` (§5.2; departure 9).** `fun schedule(delayMs: Long, block: () -> Unit): Future<*>`: the block runs once on `plugin-control` after the delay, for every plugin (a main-thread plugin posts to the main thread itself); `cancel(false)` drops it; shutdown drops blocks that have not started, and a `schedule` after it returns a cancelled `Future`. So the control executor exists whenever the bridge has a plugin; it makes no thread until first used.
- **Where the blocking code lives (§5.4 and §15.1's rule 18; departure 1).** The public front end (`BlockingChannel`, `CancelToken`) is in `plugin/blocking.rs`; `call_blocking` and the token's walk of the pending table are in the child module `plugin/bridge/blocking.rs`, which sees the bridge's private state.
- **Who sends the `Cancel` (§5.4; departure 2).** `cancel` marks each of the token's pending calls and wakes it; each woken caller sends its own `Outgoing::Cancel`, on its own thread, after its `Call`. The cancelling thread builds no message and calls no native side.
- **"`cancel` never blocks" (§5.4; departure 3).** A call with a token holds the token's lock from its check through its registration and the hand-off of its `Call` to the native side, and `cancel` takes the same lock: it may wait for one native send already in progress (a queue push on Android), never for the network or a parked caller. The token's state is checked under the token's lock, then the bridge's, not under the bridge's lock alone.
- **Several bridges (§5.4 says nothing; departure 4).** A token serves one bridge: the first it is used on, until that bridge is closed or gone. A call on another live bridge fails `Cancelled` in release builds, with nothing sent and its payload wiped; debug builds panic ("a `CancelToken` serves calls on one bridge").
- **The first move (§5.6; departure 11).** There was no executor code to move as a pure move; the first move took `RustPluginQueue`, `PluginPlatform` and `JniRustPluginQueue` out of `PluginBridge.kt` into `RustPluginQueue.kt`, and `PluginExecutors.kt` was written new.

## 6. Part C: a value from any thread, delivered to the UI thread (R-CORE-2)

### 6.1 What exists

Signals are `!Send`. The only cross-thread paths into the UI thread are the plugin channel's replies and events: `PluginBridge::reply` and `event` queue them, Kotlin posts `nativePluginDeliver` to the main looper, and `App::deliver_plugin` runs the callbacks (`crates/framebind-core/src/app.rs`). `Host::next_deadline_ns` asks for "now" while `App::plugin_work_pending` is true ([`../architecture.md`](../architecture.md) §8). The font reader cannot wake the UI thread and is polled instead (`lib.rs`, the comment in `nativeCreate`; architecture §2).

### 6.2 The wake on Android

| | (a) A wake message through the plugin queue | (b) A file descriptor on the main looper | (c) Attach the worker thread to the `JavaVM` and post to a `Handler` |
| --- | --- | --- | --- |
| How | The sender sets a private wake flag in `AndroidNative`'s queue (coalesced: at most one pending; not an `Outgoing` message, so the public enum is unchanged, and never refused when 1,024 messages wait, since only a `Call` is refused then); the pump's `wait` returns a one-byte wake message for it, and `pumpLoop`'s `finally` posts a delivery to the main thread, which today runs for any message, a kind it drops too | A pipe (`std::io::pipe`, to verify on the pinned toolchain) registered with `ALooper_addFd` on the main thread's looper through `ndk::looper`; the sender writes a byte | `AttachCurrentThread`, then a JNI call to `Handler.post` |
| New `unsafe` | None | A lifetime rule the caller must keep (the fd outlives its registration), which `ndk` 0.9.0 documents under `# Safety` on `add_fd_with_callback` | Yes |
| Kotlin change | None (a new Kotlin test pins it) | None | A post method |
| Against decisions | None | None | D-PLUGIN-04: "Rust never attaches a thread to the Java VM" |
| Works with no surface | Yes (the pump posts regardless) | Yes | Yes |
| Latency | Two thread hops (sender → pump → main) | One | One |

**Recommended and decided here: (a).** It reuses the path every plugin reply already takes, so the host contract and its tests (deliveries with no surface, the gate, shutdown) cover it; it needs no attach, no new fd lifetime to keep and no dependency; and it is the roadmap's own sketch ("the same main-thread post the plugin bridge uses for replies", R-CORE-2). The backlog's O-I7 wording ("`JavaVM` attach and a wake") is older than D-PLUGIN-04 and is not followed (§19). The pump's posting a delivery for a kind it does not know is pinned by a new Kotlin test, so a later change cannot drop the wake by accident; the Kotlin bridge itself is not changed (it is at its baseline length, and naming the kind would grow it). In Rust the wake's byte is a kind constant `KIND_WAKE = 4` **(proposed, private to `plugin_native`)**; `wait` today skips a message that encodes as nothing, so the wake is returned before the queue is read and the flag cleared then.

### 6.3 The API (proposed)

```rust
// crates/framebind-core/src/ui_channel.rs (proposed module, re-exported at the crate root)

/// Hands values from any thread to the UI thread. `Send + Sync + Clone`.
pub struct UiSender<T: Send + 'static> { /* a Weak to the app's inbox, the receiver's id */ }

impl<T: Send + 'static> UiSender<T> {
    /// Queues `value` and wakes the UI thread. `Err(Closed(value))` once the receiving scope
    /// ended or the app was dropped; `Err(Full(value))` when the receiver's queue is full.
    pub fn send(&self, value: T) -> Result<(), UiSendError<T>>;
    /// Whether the receiver is gone: a worker stops its work early.
    pub fn is_closed(&self) -> bool;
}

/// Why a value was not queued; it comes back to the sender.
pub enum UiSendError<T> { Closed(T), Full(T) }

/// UI thread, inside the runtime. `on_value` runs on the UI thread for each value, in order,
/// inside the current scope (as a plugin reply's callback does); when the scope ends, senders
/// are closed and queued values are dropped. At most `UI_CHANNEL_CAPACITY` values wait.
pub fn ui_channel<T: Send + 'static>(on_value: impl FnMut(T) + 'static) -> UiSender<T>;

/// UI thread. Runs `work` on the app's small worker pool; `done` runs on the UI thread with
/// its result, unless the scope ended first. False, and nothing runs, when
/// `SPAWN_QUEUE_CAPACITY` jobs already wait.
pub fn spawn<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) + 'static,
) -> bool;

pub const UI_CHANNEL_CAPACITY: usize = 256;
pub const SPAWN_THREADS: usize = 2;
pub const SPAWN_QUEUE_CAPACITY: usize = 64;
```

- Values are type-erased in the inbox (`Box<dyn Any + Send>`, keyed by the receiver's id) and taken back by the receiver; the inbox is bounded per receiver and as a whole.
- A dropped value is dropped on the UI thread at the next delivery or with the app, so a `Zeroizing` value wipes itself there.
- The three numbers are placeholders the plan may change, with these reasons: 256 values waiting per receiver is far above what a screen consumes between two deliveries and bounds a runaway sender; two pool threads let one slow job not hold back another without a thread per call; 64 queued jobs bound memory. D-REUSE-03 asks for bounded channels, so `spawn` has a bounded pool and queue rather than a thread per call.
- The wake is a host hook: `App::set_wake(Arc<dyn Fn() + Send + Sync>)` **(proposed)**. The Android host sets it, in `Host::new`, to `AndroidNative::wake` **(proposed)**, which sets the coalesced wake flag. With no hook (tests, a host that sets none) values wait for the next `deliver_plugin` or frame; the fake host in tests sets a hook that counts calls.
- Delivery runs inside `App::deliver_plugin`, after the plugin replies and events, before the flush. `App::plugin_work_pending` covers queued values too. The JNI name `nativePluginDeliver` stays; the doc comments that say it delivers values too are Kotlin's `RustBridge.nativePluginDeliver` (350 lines, not on the baseline) and `App::deliver_plugin` in its new file (§6.6), not `lib.rs`. Renaming it to `deliver` is left to R-PKG-6's API review.
- `spawn`'s pool threads are made on demand and end when idle; a long-lived worker (the app's session, §10.1) makes its own thread and uses `ui_channel`.

### 6.4 Threads and life cycle

| Case | What happens |
| --- | --- |
| A worker sends while the app is in the foreground | Queued; the first send since the last delivery wakes; one delivery runs `on_value`; a frame follows only if `on_value` changed what is drawn |
| Several sends before the delivery | One wake (coalesced); all are delivered in order |
| The app is in the background (no surface) | Delivered all the same (the pump posts; `HostActivity.delivered` schedules no frame without a surface) |
| The receiving scope ends | Senders report `Closed`; queued values drop at the next delivery |
| The app (activity) is destroyed | `App`'s drop closes the inbox; senders report `Closed`; values drop with the app. With today's per-activity host this is what ends the session's worker (§10.6) |
| `on_value` panics | As a plugin callback: the others still run, the first panic is re-raised after the flush |

### 6.5 What crosses threads

Only the app's own values, moved, never copied by the framework. Nothing is logged; `UiSender`'s `Debug` shows its id only.

### 6.6 Rules

`app.rs` is at its baseline length (3,103 lines): first, in the same change, `App`'s plugin delivery methods (`plugin_bridge`, `deliver_plugin`, `plugin_work_pending`) move to a new `app/plugins.rs` **(proposed)**, as `app/host_settings.rs` already holds the host's setters; the inbox lives in the new `ui_channel` module, and `App`'s new field and calls go into `app/plugins.rs`. H and I1a add to `App` the same way (§15.1). `plugin_native.rs` (537) and `host.rs` (4,204) are on the baseline too: the wake flag comes with moving `encode` out of `plugin_native.rs` into a submodule first, and `Host::new`'s one new line comes with moving `init_guarded` out of `host.rs` into `host/` first. No frame at rest: a delivery that ran nothing asks for nothing (as `deliver_plugin` today). The heap: a send and a delivery allocate (a box per value); they are not steady frames.

### 6.7 Done when

A value sent from another thread reaches its callback with exactly one wake and at most one frame, tested with a fake host; `Closed` after the scope ends and after the app drops; `Full` at the capacity; values dropped unseen are dropped once, and a `Zeroizing` one is wiped (a counting test); the Android host's wake reaches the queue once for several sends and is returned even with 1,024 messages waiting (host tests on `AndroidNative`); `spawn` returns false with a full queue; the Kotlin test that an unknown kind still posts a delivery; [`../guides/extending.md`](../guides/extending.md) §8.3's polling pattern is replaced; [`../host-contract.md`](../host-contract.md) §3 and §12 state the wake duty, with the iOS form (a main-queue dispatch). Native comparison: §15.2.

**As built (2026-11-17 and 2026-11-18, committed in `965552d3`; [part C plan](../plans/2026-11-17-m25-c-ui-channel.md), "Decided in this plan" and "Execution notes"; [D-PLUGIN-13](../decisions.md#d-plugin-13); tasks 1a to 6 built and reviewed, the native comparison open).** Where §6.2 to §6.6 say otherwise, the code is:

- **When the wake is returned (§6.2; plan decision 2).** `wait` returns the queued messages first, oldest first, and the one-byte wake `[4]` when nothing else is queued; only returning the wake clears its flag, never taking another message. Reason: `nativePluginWait`'s retry loop in `crates/framebind-android/src/lib.rs` takes a message and calls `wait` again without returning to Kotlin when Java cannot make an array, and a message taken there posts no delivery. A wake lost when Java cannot make the one-byte array leaves its values for the next frame or delivery.
- **Kotlin (§6.2 and §15.1; plan decision 4).** No Kotlin code changed. One comment line in `PluginBridge.kt`'s `handle` names kind 4 in place, and `RustBridge.kt`'s KDoc names the wake; `PluginBridgeWakeTest` pins that the pump posts one delivery for a wake and for an unknown kind.
- **`on_value`'s scope (§6.3; plan decision 5).** The receiver belongs to a new scope below `lasting_owner()` (as `Channel::call` does), not the current scope, so a channel made in a tap handler is not closed by the next tap; each run of `on_value` gets a fresh call scope below it.
- **When `spawn` returns false (§6.3; plan decisions 7 and 12).** Whenever nothing was queued: a full queue, no pool thread living and the OS refusing to start one, a call in a disposed scope, and an app being dropped. `work` and `done` then drop on the UI thread before `spawn` returns. The pool is one per `App`, made at the first job; its threads are named `framebind-spawn`, made on demand, and end after 30 s idle (`SPAWN_KEEP_ALIVE`, crate-private) or with the app. Jobs start in the order they were queued; no order is promised between results.
- **A panic in `work` (§6.3; plan decision 12, with its exception).** It is caught on the pool thread and re-raised on the UI thread by the delivery that would have run `done`, after that delivery's other callbacks and its effects. It is dropped with its result, not re-raised, when the scope that owns `done` ended before its value ran, when the app is being dropped, or when the app's inbox is full (4,096 values) at the moment `work` ends; of several panics in one delivery only the first is re-raised.
- **The inbox bound (§6.3; plan decision 6).** 4,096 values for all receivers of an app (`MAX_INBOX_VALUES`, crate-private), beside `UI_CHANNEL_CAPACITY` per receiver. The results of `spawn` count toward it, with no exemption: a result that finds the inbox full is dropped on the pool thread and `done` never runs.
- **`lib.rs`'s doc comments (§6.3; plan decision 16).** The doc comments of `nativePluginWait` and `nativePluginDeliver` in `lib.rs` are reworded in place too, with the same number of lines.
- **Where `App`'s field lives (§6.3 and §6.6; plan decisions 11 and 15).** The field and its creation stay in `app.rs` (a struct's fields cannot be declared in another file), and `impl Drop for App` gains one line there; the delivery and `App::set_wake` are in `app/plugins.rs`.
- **No move out of `plugin_native.rs` (§6.6 and §15.1's rule 18 row; plan decision 3).** Part B's task 1b moved the file's tests out and took it off the size baseline, so the wake went into it directly.
- **`Host::new` (§6.6; plan decision 17).** It gains two lines and changes one (`let mut app`, a clone of the queue, the `set_wake` call), after `init_guarded` moved to `host/init.rs`.
- **A frame after a value (§6.4).** A delivery that ran a callback asks for a frame, and `App::frame` draws only a change (`a_value_that_changes_nothing_draws_nothing`).
- **`Host::next_deadline_ns` (§6.1).** It asks for "now" while plugin work waits only while a surface draws.

## 7. Part D: the HTTPS transport plugin, and the network security config

### 7.1 The two halves

The transport is the first-party app's plugin, not the framework's: it carries tokens (CD §5.3; D-PLUGIN-08; D-REUSE-04). Both halves live in `mobile/`.

| Half | Where (proposed) | What |
| --- | --- | --- |
| Rust | `mobile/crates/memento-app-transport/` (a plugin crate with the metadata of §4.3) | `PluginTransport` **(proposed)**: implements `memento_core::api::Transport` by encoding the request, calling `BlockingChannel::call_with` with the session's cancel token (§5.4), decoding the reply strictly |
| Kotlin | `mobile/app/android/app/src/main/java/me/mementosite/app/transport/HttpsTransportPlugin.kt` | `HttpsTransportPlugin` **(proposed)**: `Plugin` with `runsOnMain = false`, `concurrency = 1`, `sensitive = true`, `maxMessage = TRANSPORT_MAX_MESSAGE`; runs each call over `HttpsURLConnection` |

`concurrency = 1`: in 2.5 one session worker sends one request at a time, and `ApiClient` refreshes single-flight inside the calling thread (`client.rs`, `refresh`), so two requests of one session never overlap; a sign-out's teardown request (§10.5) queues behind a cancelled call that ends within milliseconds (probe T1). A higher value has no user in 2.5.

The channel **(proposed)**: `Channel::new("me.mementosite.app.https").sensitive().max_message(TRANSPORT_MAX_MESSAGE)`. The name follows R-PKG-9's proposed rule (an app's own channels use the app's reverse-DNS name; `framebind.` is the framework's). `TRANSPORT_MAX_MESSAGE` **(proposed)** is 32 MiB + 64 KiB (33,619,968 bytes): the contract's 32 MiB body cap plus room for the status and headers of a reply, and above the backend's 5 MB request bodies. CD §5.3, D-REUSE-04 and R-APP-1 record "a 32 MiB limit"; a channel limit of exactly 32 MiB would refuse a reply whose body is exactly at the cap. Changing a recorded number is the maintainer's: decision 24.

### 7.2 The messages (proposed, version 1)

One method, `SEND = 0`. Request, written with `Writer::sensitive()`:

| Field | Codec | Notes |
| --- | --- | --- |
| version | `u8` | 1 |
| base URL | `str` | `ApiConfig::base_url`, sent with every call (§7.8) |
| method | `u8` | 0 GET, 1 POST, 2 PUT, 3 PATCH, 4 DELETE (`memento_core::api::Method`) |
| path and query | `str` | `HttpRequest::path_and_query` |
| headers | `list_len`, then `str` name and `bytes` value each | values as bytes so the Rust side never makes a `String` of a token |
| body | `option`, then `bytes` | |

Reply on success:

| Field | Codec | Notes |
| --- | --- | --- |
| version | `u8` | 1 |
| status | `u32` | any status, 3xx included |
| retry after | `option`, then `u32` seconds | only a `Retry-After` of digits; an HTTP date gives none (the contract's "when the server sent it in that form") |
| replayed | `bool` | `Idempotent-Replayed: true` |
| body | `bytes` | at most 32 MiB |

**The Rust half decodes strictly** (the Kotlin side is untrusted input, client spec §7.2): the version must be exactly 1; the status must be in 100 to 599, refused (not cast to `u16`) otherwise; no byte may follow the body (`Reader::finish`); the body is checked against the 32 MiB cap again in Rust; a retry-after above one day is refused as malformed (a placeholder bound: a longer wait shown to the user is a server bug); an unknown error code maps to `Io`. Any failure is `Network(Io)` ("the answer was not valid HTTP"), the payload wiped. Each case has a shared vector (§7.9).

Failures are plugin errors (`PluginCall.error(code, message)`), with a fixed message and these codes **(proposed)**: 1 connect, 2 timeout, 3 TLS, 4 I/O, 5 too large, 6 refused request, 7 refused because the platform is set up to store responses or cookies (§7.5). The Rust half maps them:

| From Kotlin or the channel | To `ApiError` |
| --- | --- |
| reply, decoded | `Ok(HttpResponse)` |
| reply that does not decode | `Network(Io)` |
| code 1 (`UnknownHostException`, `ConnectException`, `NoRouteToHostException`) | `Network(Connect)` |
| code 2 (`SocketTimeoutException`, or the connect watchdog of §7.4) | `Network(Timeout)` |
| code 3 (`SSLException` and subclasses, an untrusted certificate included) | `Network(Tls)` |
| code 4 (any other `IOException`) | `Network(Io)` |
| code 5, or `PluginError::TooLarge` | `Network(TooLarge)` |
| code 6 (a bad base, host, port, path, header or method, refused before any I/O) | `InvalidInput("request")` |
| code 7 | `Network(Tls)` (the platform cannot be trusted with the session; the user sees "the server's certificate was not accepted", and the case is a probe failure, §16.3) |
| `PluginError::TimedOut` (the 30 s whole-request deadline, §7.4) | `Network(Timeout)` |
| `PluginError::Cancelled` (the session's token, §5.4), `PluginError::HostGone` (the app is gone) | `Network(Cancelled)` **(proposed, part F)** |
| `Missing`, `UnknownMethod`, `BadMessage`, another code | `Network(Io)` |

The worker does not need to tell a sign-out from the app's end: both end the session, and the worker learns of either through its session control and its command channel (§10.1), not through this error.

### 7.3 Threads

| Step | Thread |
| --- | --- |
| `memento-core` calls `Transport::send` | the app's session worker (§10.1), never the UI thread (`BlockingChannel` debug-asserts it) |
| The call waits | the worker, parked in `BlockingChannel::call_with` |
| The message reaches Kotlin | `plugin-pump`, then the transport's one executor thread (part B) |
| `HttpsURLConnection` connects, writes, reads | that executor thread |
| A cancel (the session's token, or Rust's timeout) | `plugin-control` (part B): `onCancel(callId)` disconnects that call's connection |
| The reply | `nativePluginReply` on the executor thread wakes the parked worker directly (a blocking call's reply never goes through the UI inbox) |

The `BlockingChannel` is made on the UI thread (`Channel::blocking`, which needs the runtime) in the app's root view, and a clone is moved to each session's worker. It is tied to that `App` (P1-D1): when the activity is destroyed, every call ends `HostGone` and every later call too (§10.6).

### 7.4 Timeouts and cancellation

The contract asks for 10 s to connect (DNS, TCP and TLS) and 30 s for the whole request. `HttpsURLConnection` offers `connectTimeout` (the TCP connect) and `readTimeout` (each read), and no whole-request limit; whether `connectTimeout` covers DNS and the TLS handshake on Android is not documented (to verify, probe T2; inference: DNS is not covered).

**Designed here:**

- **The connect bound.** Kotlin calls `connect()` explicitly before writing the body. Before it, the plugin schedules a watchdog on the control executor (`PluginHost.schedule`, §5.2) for 10 s; if `connect()` has not returned by then, the watchdog answers the call with code 2 at once (the caller is unblocked whatever the platform does) and calls `disconnect()`. If DNS resolution does not stop on `disconnect()` (probe T2), the executor thread stays in it until the lookup returns, and the next call waits behind it; the caller of the timed-out call is not held. `connectTimeout = 10_000` is set as well.
- **The whole-request deadline** is the Rust side's: `PluginTransport` calls `BlockingChannel::call_with` with a 30 s timeout. When it runs out, Rust answers the worker `TimedOut` (mapped to `Network(Timeout)`) and sends `Cancel`, which reaches `onCancel` on the control thread while `onCall` blocks (part B); Kotlin calls `disconnect()` on that connection, which ends the blocked read with an `IOException` (probe T1). `readTimeout = 30_000`.
- **A body is written with `setFixedLengthStreamingMode(body.size)`**, so the platform streams it rather than buffering a copy it could re-send by itself after a connection failure (to verify that the platform does not retry a fixed-length POST, probe T2; a login sent twice would count twice against the login limiter).

Without part B, the cancel would wait behind the blocked `onCall` and the connection would stay open; that is why B and D land together (roadmap item 10).

A sign-out or a lock cancels the session's token (§5.4, §10.5): every request of that session in flight ends `Network(Cancelled)` at once and its connection is closed, and every later request of that session fails before anything is sent. `memento-core`'s client never retries a `Cancelled` (part F).

### 7.5 Redirects, caches, cookies, headers

- `instanceFollowRedirects = false`: a 3xx is returned as a response (the client maps it to an error), never followed (contract).
- `useCaches = false`; the app never installs an `HttpResponseCache`. **Fail closed:** before every call, if `java.net.CookieHandler.getDefault()` or `java.net.ResponseCache.getDefault()` is not null, the call is refused with code 7 and nothing is sent. (Android sets neither by default, to verify; something in the process setting one would store tokens or responses.)
- The backend sets no refresh cookie without `X-Refresh-Transport: cookie`, which the core never sends (protocol §0.1).
- Header names are checked as HTTP tokens and values for CR and LF; `Host`, `Content-Length`, `Transfer-Encoding` and `Connection` are refused (the platform sets them), all with code 6 before any I/O. `User-Agent: Memento/android/<version>` is added by `PluginTransport`, with the version of the `memento-app` crate (the app's version); `UreqTransport` sends `memento-core`'s version instead (`http.rs`, `user_agent`).
- `PATCH`: `memento-core` names `Method::Patch` only in `UreqTransport`'s mapping (`http.rs`); no route the client calls uses it today. Whether Android's `HttpURLConnection` accepts `"PATCH"` is to verify (T2); if it refuses it, the transport answers code 6 and the gap is recorded.
- The platform asks for and undoes gzip by itself (to verify, T2); the 32 MiB cap counts the bytes read, after decompression, so a compressed answer cannot get past it (a test with a fake compressed stream).

### 7.6 Certificates, cleartext and the permission (O-M10)

- The platform's default `SSLSocketFactory` and `HostnameVerifier`; no custom `TrustManager`, no pinning (milestone 4's open decision). A failed check is code 3, never a prompt (contract).
- A network security config **(proposed, the app module's `res/xml/network_security_config.xml`)**: `<base-config cleartextTrafficPermitted="false">` with `<trust-anchors><certificates src="system"/></trust-anchors>`, no `<domain-config>` and no `debug-overrides` (so a debug build does not trust user-installed CAs either), referenced from the manifest's `android:networkSecurityConfig`, with `android:usesCleartextTraffic="false"` set too (O-M10 asks for both). The convention's merged-manifest check (§4.4 item 1) and a unit test of the resource keep it that way.
- `<uses-permission android:name="android.permission.INTERNET"/>` in the app module's manifest, listed in the app's manifest file (§4.3). `INTERNET` is in the client spec's v1 set ("Permissions: `INTERNET`, `USE_BIOMETRIC`. Nothing else in v1", §7.2). Decision 16's recommended overlay protection adds `HIDE_OVERLAY_WINDOWS`, which is outside that set and amends it (§19).

The permission, the network configuration and the new data flow to the API need the maintainer's approval (decision 5).

### 7.7 What is never logged, and what cannot be wiped

- Nothing is logged on either side: Kotlin never logs; the Rust half logs nothing; `PluginTransport`'s `Debug` prints the channel name only. A plugin error carries a fixed message, never the exception's text (an exception message may hold a URL with a query). A source check in each half's tests fails if a transport file contains a logging call (`android.util.Log`, `println`, `printStackTrace` in Kotlin; `println!`, `eprintln!`, `dbg!`, `log::` in Rust).
- Wiped (the sensitive channel, existing): the encoded request on both sides, the reply on both sides, every array the Kotlin half grows while reading a body (zero-filled before it is dropped), the request body after it is written, on every path (success, error, cancel, refused executor).
- Not wipeable, recorded: header values become Java `String`s for `setRequestProperty` (the bearer token, on every authorized call); the platform's HTTP stack keeps its own buffers (request and response bytes, the login hash and tokens included, in its I/O buffers and TLS buffers until reused; to verify for the Android implementation, T7); the runtime's moving collector may copy a small `byte[]` before it is zero-filled (to verify, T8), so Kotlin's zero-fill is best effort; `URL` strings. These are contract deviations recorded for the maintainer (decision 25) and in the threat model (§14.3).

### 7.8 The base URL

| | (a) Sent with every call; Kotlin checks it against the host it was built with | (b) Fixed in Kotlin only; Rust sends the path | (c) Sent once, at start |
| --- | --- | --- | --- |
| Source of truth | `ApiConfig::base_url` (validated HTTPS by the core) | The app module's build | Rust |
| A bug sending tokens to another host | Refused in Kotlin | Cannot happen | Refused after the first call |
| State across recreation | None | None | Ordering and re-sending to handle |

**Decided here: (a), from one build value.** The host comes from one line of the app's manifest, `app.env.API_HOST` (§4.3), which the convention hands to the Rust build as an environment variable (read at compile time into the base URL `https://<host>`) and to Kotlin as `BuildConfig.API_HOST`. `HttpsTransportPlugin(allowedHost)` takes that value; every call's base must be `https://<allowedHost>` with no user info, query, fragment or port other than 443, compared case-insensitively, and the built URL's host and port must still equal it. Nothing overrides the value at run time (no intent extra, system property or setting). The app's Gradle build refuses a release build whose value is not the production host. Debug builds use the same host (decision 22).

### 7.9 Tests

Kotlin (JVM unit tests in the app module, through the test support of decision 23, with a fake behind a small `Connector` interface **(proposed)** so no network is used):
- refused before any I/O, code 6: an `http` base, another host, another port, a base with user info, each bad path of the contract (no leading `/`, `//`, whitespace, a control character, `#`, `\`), a header name that is not a token, a value with CR or LF, each refused header name, an unknown method;
- refused with code 7 when a `CookieHandler` or a `ResponseCache` is set (the test sets one, then restores it);
- the connection is set up with no redirects, no caches, 10 s connect and 30 s read timeouts, and fixed-length streaming for a body; a `302` comes back as status 302 with its body;
- the connect watchdog: a fake whose `connect()` blocks answers code 2 after 10 s of a fake clock and is disconnected;
- the body cap: exactly 32 MiB is a reply, one byte more is code 5, whatever `Content-Length` says, also for a gzip stream;
- an error status reads the error stream; a missing error stream is an empty body;
- `Retry-After: 5` is 5 s, an HTTP date is none; `Idempotent-Replayed: true` is true;
- each exception class maps to its code;
- a cancel while the fake blocks in a read disconnects it, and the later answer is ignored;
- every array that held a payload, a body or a reply is zero-filled, on the success, error, cancel and refused-executor paths;
- the plugin's `channel`, `maxMessage` and `sensitive` equal the generated metadata constants (§4.4 item 4);
- the source check for logging calls.

Rust (in `memento-app-transport`, with `TestNative`):
- the request encodes as §7.2 (a shared vector, read by the Kotlin test too: the `plugins/codec-vectors.txt` pattern);
- the strict decoder refuses a wrong version, a status of 0, 99, 600 and 2^32-1, trailing bytes, a body over the cap inside the channel limit, a retry-after over a day, an unknown error code (a shared vector for each);
- each error row of §7.2 maps as shown;
- `TimedOut` after the deadline, and a cancelled token while a call waits, both end the call and send a cancel; a call with a cancelled token sends nothing;
- `Debug` of the transport and of a request shows no header value or body; the logging source check.

### 7.10 Done when

The tests above pass; the app's shell (part A) with the plugin registered calls `GET /health` over it from a worker thread and shows the status through part C's `ui_channel` (a throwaway screen, removed in G); probes T1, T2 and T7 (§16.3) are recorded and agree with the design.

**As built (2026-12-11 and 2026-12-12; [D-PLUGIN-18](../decisions.md#d-plugin-18) and [D-PLUGIN-20](../decisions.md#d-plugin-20); [the HTTPS plugin's plan](../plans/2026-12-11-https-plugin.md), which replaced the part D plan, sections 1 and 8 and "Execution notes"; built and reviewed, the phone tasks open).** Where §7.1 to §7.10 say otherwise, the code is:

- **The two halves (§7.1).** The transport is the framework plugin `framebind-plugin-https`, not the app's: the crate in `framebind/plugins/https/rust`, the Kotlin half `dev.framebind.plugin.https.HttpsPlugin` in `framebind/plugins/https/android` (`:plugin-https`), on the channel `framebind.https` (sensitive, `MAX_MESSAGE_BYTES` 33,619,968 bytes, decision 24 (a)). `mobile/crates/memento-app-transport` is a plain crate with no plugin metadata: `PluginTransport::new(https, &ApiConfig, token)` implements `memento_core::api::Transport` over `Https::send`, keeps only the base URL, adds the `User-Agent`, and `TransportControl` switches the token and the deadline. The app's manifest entry is `plugin.framebind-plugin-https.*`.
- **The messages (§7.2).** A request carries host, port, method, path and query, headers, the names of the response headers to keep, the connect bound, the deadline, the body cap and the body; Rust parses the full `https://` URL the adapter joins from `ApiConfig::base_url` and the path. A reply carries the status, the values of the kept headers and the body; the adapter parses `Retry-After` (1 to 10 digits, refused above 86,400 s) and `Idempotent-Replayed` itself, in Rust. The plugin's errors are its own `HttpsError`, which the adapter maps to `ApiError` (`HttpsError::Busy` as `Network(Connect)`, `PlatformStores`, code 7, as `Network(Tls)`, as §7.2's row says).
- **Timeouts and cancellation (§7.4).** As designed, with the platform's sources read (probe T2's desk half): the watchdog bounds `connect()`, which covers DNS, TCP, TLS and the request headers; `readTimeout` is the deadline and bounds each read; the whole-request deadline is Rust's. Every method but `GET` is sent with fixed-length streaming, 0 bytes with no body, so the platform never sends a body twice; a body on a `GET` is refused.
- **Headers (§7.5).** The plugin adds no header; a request with a body must carry `Content-Type`. The platform still adds its `User-Agent` and `Accept-Encoding: gzip` to a request that names none, and a form `Content-Type` to a body-permitting method sent with no body. The cookie-handler and response-cache check runs before `openConnection()` and again before `connect()`.
- **Certificates and the config (§7.6).** The app's config is as designed, with its unit test; beside it, the Gradle plugin's `checkNetworkConfig<Variant>` checks the config of every app that requests `INTERNET` (the old D8's rule for every app, in 0.1.0).
- **The base URL (§7.8).** The allowed hosts are a set, each `host` or `host:port`, held by both halves; the app passes its one host from `app.env.API_HOST` to `HttpsConfig` and to `HttpsPlugin(setOf(BuildConfig.API_HOST))`.
- **What cannot be wiped (§7.7).** The deviations are recorded in D-PLUGIN-20 from the platform's sources (T7, T8): okio's segment pool, the zlib window, Conscrypt's plaintext buffers kept with a pooled connection, BoringSSL's read buffer, and arrays under 12 KiB that ART can move before their zero-fill.
- **Done when (§7.10).** The tests pass and the proof screen exists (`mobile/crates/memento-app/src/health.rs`, its worker started at the first `ui_channel` delivery); the run on the phone (task M4) and the probes on the phone (N13) have not run.

## 8. Part E: the form gaps of the sign-in screen

### 8.1 What exists

As it stood before part E was built (2026-11-17); §8.2's table gives the names and signatures as built.

`IconButton::enabled(Signal<bool>)` dims the button, ignores taps and marks it disabled for accessibility (`icon_button.rs`); `Button` has no `enabled` (`button.rs`: `variant`, `on_tap`, `selected`). `TextField` has `placeholder`, `multiline`, `kind`, `capitalize`, `action` and `on_change`, and no way to be disabled, no error text, no focus handle (`field.rs`, at its baseline length of 816 lines). `secret_field`'s eye is named "Show password" in code (`field.rs`, the eye's `Semantics` label), and `TextField::kind` replaces the field's kind, so a secret field given another kind is a plain-kind field over a secret buffer. A revealed secret copies as sensitive (`field.rs`, `secret_field`'s docs). Focus moves by writing `Env::focus` with the id `View::build` returns ([`../guides/building-an-app.md`](../guides/building-an-app.md) §10). An element's tap handler is set with `BuildCx::on_tap` (`view.rs`). `Semantics::disabled` does not stop touch handlers (D-A11Y-07).

### 8.2 Design

**Decided by the maintainer (2026-11-17): the core does not refuse taps on a disabled element** (decision 13, answered no). D-A11Y-07 stays in force: each widget handles its own disabled state, for flexibility.

**Added by the maintainer (2026-11-17): an opt-in enabled value on an element's activation handler**, as Jetpack Compose's `clickable(enabled = …)`. A widget may supply an enabled value along with its tap or activation handler; while that value is false, the handler does not run, whether the activation comes by touch, by keyboard (Enter, Space, the D-pad centre) or by an accessibility action. A widget that supplies none behaves exactly as today. Supplying it does not set `Semantics::disabled`: the widget sets its semantics itself, as `IconButton` does. The name and the signature are the part E plan's (`docs/plans/2026-11-17-m25-e-form-gaps.md`): `BuildCx::bind_enabled` with `EnabledValue`, in the table below as built (2026-11-17).

| Addition (proposed) | Shape | Notes |
| --- | --- | --- |
| The activation enabled value | `pub fn bind_enabled(&mut self, e: ElementId, enabled: impl Into<EnabledValue>)` on `BuildCx`; `pub enum EnabledValue { Signal(Signal<bool>), Memo(Memo<bool>) }` (`#[non_exhaustive]`, `Copy`, with `From` for both and a tracked `get`) | One place where a widget drops its handlers while disabled. While false the core runs none of the element's tap, press (`true`), long press and activation handlers, and no long-press drag `Update`; a press's release and a drag's `End` or `Cancel` always come. Pans, Back, scroll paging, other accessibility actions and keys are not gated, and the element still takes the press. It does not set `Semantics::disabled` |
| `Semantics::error` | `pub error: Option<String>` on `Semantics`, default `None` | The node's description with `Invalid::True`; a text input keeps its name and value. The patched adapter gives an invalid node `setContentInvalid(true)` and `setError(description)` (task 5 of the part E plan) |
| `BuildCx::bind_focus_handle` | `pub fn bind_focus_handle(&mut self, e: ElementId, handle: &FocusHandle)` | Binds a handle to an element; a request is applied at the next flush, from the tree as it stands, only when a user could focus the element |
| `Button::enabled` | `pub fn enabled(self, enabled: impl Into<EnabledValue>) -> Self` (a `Signal<bool>` or a `Memo<bool>`) | Uses the activation enabled value; dimmed as `IconButton` is, no new colour role; sets `Semantics::disabled` while false |
| `TextField::enabled` | `pub fn enabled(self, enabled: impl Into<EnabledValue>) -> Self` | While false: dimmed, out of the focus order, gives up the focus if it has it (the keyboard hides), refuses edits from the keyboard and paste, `Semantics::disabled`; its buffer is untouched. The sign-in screen disables its fields while a request runs (§10.2) |
| `TextField::error` | `pub fn error(self, message: impl Fn() -> Option<String> + 'static) -> Self` | Shown under the field in `ColorRole::Danger`, set as the field's accessibility description while present, and announced once when it appears (`announce`, existing) |
| `FocusHandle` | `pub struct FocusHandle` with `new()`, `focus()`, `is_focused()`; `TextField::focus_handle(self, &FocusHandle) -> Self` | So the sign-in screen moves the focus from email to password to code on Enter without keeping element ids; focus scopes stay in P3 |
| `TextField::reveal_label` | `pub fn reveal_label(self, label: impl Into<String>) -> Self` | The secret field's eye is named by the app ("Show code" for the one-time code field) instead of "Show password" (decision 20) |
| `TextField::allow_copy` | `pub fn allow_copy(self, allowed: bool) -> Self`, default true | When false, copy and cut are refused (and left out of the field's menu), even for a revealed secret; paste stays allowed. The first-party app sets it false on its password and code fields, so 2.5 puts no secret on the clipboard (decision 12; root `CLAUDE.md` §9) |

No digits-only secret keyboard is added: a backup code (`XXXX-XXXX`) has letters, so the code field keeps the secret field's text keyboard (decision 20).

The new field code goes into modules under `crates/framebind-widgets/src/field/`. As built (2026-11-17, part E plan task 1), `field.rs` (816 lines, on the baseline) was first split by named build steps into `field/caret.rs`, `eye.rs`, `geometry.rs`, `input.rs`, `layout.rs` and `touch.rs` (364 lines left, off the baseline; 422 after the later tasks), and the new options went into `field/error.rs`, `focus.rs` and `enabled.rs`, with `reveal_label` in `eye.rs` and `allow_copy` in `input.rs`.

### 8.3 The component contract

Each changed widget keeps the contract ([`../component-contract.md`](../component-contract.md)): theme roles only, role and label, keyboard use (a disabled button or field is skipped by the focus order, as `IconButton`'s), 48 dp targets, dark mode, font scale and bold text without a rebuild, nothing allocated at rest, the one-secret rule, unit tests and a gallery page (the Fields page gains a disabled field, a field with an error, a disabled button and a secret field with its own eye label).

### 8.4 Done when

A test per addition, including: a disabled button's handler runs neither by tap, by Enter nor by an accessibility click; a widget with no enabled value behaves as before (the existing tests unchanged); a disabled field refuses typing and paste and gives up the focus; a field with copy refused offers no Copy or Cut and refuses Ctrl+C; the accessibility tree checked through `accesskit_consumer` for the disabled state, the description and the eye's label; `docs/public-api/framebind-core.txt` and `framebind-widgets.txt` regenerated. Native comparison: §15.2.

## 9. Part F: the `memento-core` changes

Most of `memento-core` is crypto, key handling or encrypted formats, so every change here is asked first (`mobile/AGENTS.md` rule 4). None changes a format or a key derivation.

### 9.1 A lost refresh answer (O-I5)

Today (`client.rs`, `refresh` and `send_refresh`): a refresh that fails with a network error keeps the refresh token and records the failure; the next caller refreshes again with the same token. The server rotates the token on every use and, for a consumed token reused within 30 s, answers a fresh pair; after 30 s it revokes the whole device family (protocol §1.4). So when the answer of a refresh the server did process is lost, a refresh more than 30 s later signs the user out.

| | (a) Retry at once, once, while inside a window | (b) A longer server grace | (c) No change |
| --- | --- | --- | --- |
| What the user sees | A dropped answer on a flaky network keeps the session | The same, more often | Signed out after a dropped refresh answer |
| Change | `client.rs` only | The backend (needs approval; out of 2.5) | None |

**Recommended: (a).** In `send_refresh`, a `Network(Connect | Io | Timeout)` is retried once at once, with the same token, if less than `REFRESH_RETRY_WINDOW` **(proposed: 20 s)** passed since the first send, measured on the client's clock. A connect failure never reached the server, so the retry is an ordinary refresh; an I/O failure after sending lands inside the grace and gets the benign fresh pair. `Network(Cancelled)` and `Tls` are not retried. A first attempt that ran into the 30 s deadline is outside the window and is not retried (its answer, if the server sent one, may already be past the grace). Decision 9.

### 9.2 A boot-time clock (O-M5)

The client's `Clock` is `pub(crate)` and returns `Instant` (`session.rs`), and `ApiClient::with_clock` is `pub(crate)`. On Android, `Instant` follows `CLOCK_MONOTONIC`, which stops in deep sleep (inference from Rust's standard library on Linux; to verify on the pinned toolchain). Effects today: after the phone slept, the client thinks the access token has longer to live than it has, sends it, gets `401 Token expired`, refreshes and retries once (`send_authorized`): one wasted request, no sign-out. The 5-minute second-factor window (`SECOND_FACTOR_TTL`) can run long by the time slept, so a code entered after a long sleep is sent where the extension would ask for a new sign-in; the server does not check that window (protocol §1.3), so the effect is a wasted login attempt at most.

**Recommended:** `Clock` becomes public with `fn now(&self) -> Duration` **(proposed: time since an arbitrary origin)**, `ApiClient::with_clock` becomes public, and the app passes a boot-time clock. The clock reads `CLOCK_BOOTTIME`: `framebind-android` already depends on `ndk-sys`, which binds `clock_gettime` and `CLOCK_BOOTTIME` (checked in `ndk-sys` 0.6.0's generated files), so `framebind_android::boot_time()` **(proposed)** is a small safe function there, and no app crate needs `unsafe` or a new dependency. The lock timeout (§10.6) uses the same clock.

**Who owns it, and how it reaches the app.** Part F owns both halves: the `memento-core` change and `framebind_android::boot_time()`. The views crate `memento-app` does not depend on `framebind-android` (its tests run off Android), so the clock is handed in from the `cdylib`:

| | (a) Passed from `memento-app-android` into the root view | (b) A clock in `Env`, set by every host |
| --- | --- | --- |
| How | The `app!` line's `AppConfig::new` builds the root as `memento_app::root(Arc::new(BootClock))`, where `BootClock` **(proposed, in `memento-app-android`)** implements `memento_core::api::Clock` over `boot_time()`; `AppConfig::new` already takes any closure returning a view, so the macro is unchanged | `Env::boot_time` **(proposed)**, a framework value every app can read |
| Framework API | `boot_time()` only | A new `Env` value and a host duty on every platform |
| Tests | `memento-app` tests pass a `TestClock`-like fake | The same, through `Env` |

**Recommended: (a)**: one small framework function, no new `Env` value, no macro change; the app's root takes the clock and gives it to the worker (`ApiClient::with_clock`) and to the lock check. Decision 10.

### 9.3 The email in `Debug` (O-M7)

`SignedInUser` derives `Debug` and prints `email` (`auth.rs`); `LoginOutcome` derives `Debug` and contains it. **Recommended:** a manual `Debug` for `SignedInUser` that prints the id, the two flags and the email's length; `LoginOutcome`'s derived `Debug` then shows no email. `PendingLogin`'s manual `Debug` already prints nothing. Part of decision 11.

### 9.4 A cancelled request

`NetworkError` has no variant for a request the app stopped (`error.rs`: `Connect`, `Timeout`, `Tls`, `Io`, `TooLarge`; the enum is `#[non_exhaustive]`). **Recommended:** `NetworkError::Cancelled` **(proposed)**, which the client never retries and which a proactive refresh does not fall back from (`fresh_access` treats it as an error, not as "use the old token"). Part of decision 11.

### 9.5 Done when

Tests in `memento-core` with its `ScriptedTransport` and `TestClock` (in `api/mock.rs`): a refresh whose first answer is lost is retried once inside the window and the session survives; outside the window it is not retried; a cancelled refresh is not retried and keeps the token; a proactive refresh that ends `Cancelled` does not fall back to the old token and sends nothing more; a reused refresh token outside the grace (`401 Invalid refresh token`) ends the session (`SessionEnded`, the sink cleared); the clock's sleep is simulated by advancing the test clock; `Debug` of a signed-in user has no `@`. In `framebind-android`: `boot_time()` never goes back and agrees with `CLOCK_BOOTTIME` read directly (a host test); that it keeps counting through deep sleep is probe T3 on the phone, required before the lock relies on it. The workspace's checks pass (`mobile/AGENTS.md`, "Verify a change"), and `scripts/e2e-local.sh` passes.

**As built (2026-12-11; [part F plan](../../../mobile/docs/plans/2026-12-06-m25-f-core-changes.md), "Decided in this plan" and "Execution notes"; tasks 1 to 5 built and reviewed, not committed; probe T3 (task 7) not run).** Where §9.1 to §9.5 say otherwise, the code is:

- **Where the code lives (§9.1's "`client.rs` only").** `client.rs`, `auth.rs` and `error.rs` became folders with `mod.rs` (pure moves first, F3): `refresh` and `send_refresh` are in `api/client/refresh.rs`, the error-body reader in `api/error/body.rs`, and the tests in files of their own (`client/tests/mod.rs`, `retry.rs` and `clock.rs`; `auth/tests.rs`; `error/tests.rs`). `framebind_android::boot_time()` is in `framebind-android/src/boot_time/mod.rs`.
- **The retry (§9.1; decision 9 (a)).** As recommended, with `REFRESH_RETRY_WINDOW` = 20 s and the retry inside the refresh lock, so callers that waited share the retried answer or its failure. A first send's `Timeout` counts as the 30 s whole-request deadline, so it is outside the window: one older test (`failed_proactive_refresh_uses_unexpired_token`) now advances its test clock 30 s during that step, its only change. `TooLarge` is not retried either.
- **The clock (§9.2; decision 10 (a)).** `pub trait Clock: Send + Sync { fn now(&self) -> Duration; }`, re-exported from `memento_core::api`; `ApiClient::with_clock` and `ApiClient::resume_with_clock` are public, since the app resumes a stored session with its clock too. Comparing with `saturating_sub` alone lets a clock that goes back reopen the second-factor window or extend a token, so each client reads its clock through a private `NeverBack` that returns the latest reading so far. `new` and `resume` use `SystemClock` (`Instant` since one origin per process). With decision 8 (c) no lock uses the clock (§9.2's last sentence); it serves the access token's expiry, the 5-minute second-factor window and the 20 s window of the refresh retry. `BootClock` and passing it from `memento-app-android` are part G's.
- **The second factor's issuer (not in §9).** Each `ApiClient` has a private id; `login_second_factor` refuses a `PendingLogin` from another client with `InvalidInput("second factor expired")` and sends nothing, since one client's clock readings mean nothing on another's.
- **`Cancelled` (§9.4).** As recommended. `ApiError`'s `Display` gives "the request was cancelled"; its match was split into `forbidden_text` and `conflict_text` to stay under 60 lines.
- **`boot_time()` (§9.5).** It exists on Android only and builds for the 64-bit ABIs (arm64-v8a, x86_64). `ndk-sys` is an Android-only dependency, so no host test reads `CLOCK_BOOTTIME`: the host tests cover the conversion and the never-back keeper, and the NDK clippy line compiles the call. Whether it counts deep sleep is probe T3, not run.
- **`scripts/e2e-local.sh`** passes (2026-12-11: 22 tests against the local backend); the e2e tests use `ApiClient::new` and are unchanged.

## 10. Part G: the app slice

### 10.1 Crates, threads and where things live

| Thing | Where | Thread |
| --- | --- | --- |
| Screens (sign-in, code, approval, list, note), form state, rows | `memento-app` views | UI |
| The session control **(proposed)**: `ended: AtomicBool` and the session's `CancelToken` (§5.4), shared as an `Arc` by the UI and the worker; neither holds a key or a token | `memento-app`, `session` module | Set from the UI thread (or the host's fatal hook, §12.2); read by the worker |
| The session worker **(proposed)**: owns `ApiClient` (with `PluginTransport` and a memory-only token sink), the `DeviceIdentity`, the `AccountKey` and the page of note records | `memento-app`, `session` module | its own thread, made at sign-in, one per session |
| Commands UI → worker (sign in, code, open note, refresh, pause, resume) | a bounded `std::sync::mpsc::sync_channel` **(proposed capacity 8: the screens disable their buttons while a command runs, so at most a pause or resume waits beside one action)**, sent with `try_send` | |
| Results worker → UI | `ui_channel` (part C), made in the session's own scope | |
| `cdylib` | `memento-app-android`: the `app!` line, the `build.rs` and `BootClock` (§9.2) | |

Keys never reach the UI thread: the account key, the device secret key, the tokens and the login hash live only on the worker (decision 7). The UI holds the email and password fields' buffers (the password in a secret buffer), the plaintext rows, the session control, and a note's decrypted text while it is shown.

**What a full command channel does.** `try_send` returning `Full` means the worker is behind: the UI drops the command and leaves its button disabled until the worker answers; nothing waits on the UI thread. Sign-out and lock are never commands (§10.5), so they cannot be lost to a full channel.

**The worker's checks.** Before every step that sends a request or touches a key (each `ApiClient` call, opening the grant's result, `open_note`), and after `login` returns, the worker reads `ended`. Set: it drops what it holds (§10.5 order) and ends. Between steps it waits on the command channel with `recv_timeout` (3 s during approval polling, otherwise blocking), so a disconnected channel (the UI dropped its sender) wakes it at once.

**One session at a time.** A new sign-in makes a new control, a new token and a new worker. An older worker still tearing down (§10.5) runs beside it for at most its teardown request's 10 s timeout; it holds no key by then (keys are dropped first) and its results go to a closed scope.

The memory-only token sink **(proposed: `NoStoreSink`; `memento-core`'s test-only `MemorySink` in `api/mock.rs` is a different thing)** answers `store_refresh_token` with `Ok(())` and keeps nothing (the client already holds the session), and does nothing on `clear`: with keys in memory only, there is nothing to persist. `ApiClient::resume` is not used.

**A worker panic.** The worker's body runs inside `catch_unwind`: a panic drops its keys as it unwinds (each wipes on drop), and the catch sends `Failed` through `ui_channel`; the UI goes to **Start** with "Something went wrong". **A UI-thread panic** is I1a's (§12.2): the host's fatal hook sets `ended` and cancels the token, and the host shows a failure screen.

Every type the session module sends or receives (commands, results, the control) has a manual `Debug` that prints the variant and lengths only, with a test (rule 7); decrypted text in a result is a `Zeroizing<String>`.

### 10.2 The flow

| Stage | Screen | Worker | Next |
| --- | --- | --- | --- |
| Start | Sign-in: email (`InputKind::Email`), password (`secret_field` over `EditBuffer::new_secret()`, copy refused), Sign in (`Button::enabled` while both are non-empty and no request runs) | Not running | Sign in → **Signing in** |
| Signing in | A spinner and "Signing in" under the form; fields disabled (`TextField::enabled`, part E); Sign out is not offered, Back cancels | Spawned; makes the device id and identity (§10.3), `ApiConfig`, `ApiClient`; runs `login(email, password)`: prelogin, Argon2id at the server's parameters within the clients' limits (64 MiB, `t` 3 or 4, `p` 1; `AUTH_KDF_M_KIB`, `AUTH_KDF_T`), then `POST /api/auth/login` | `SignedIn` → **Account check**; `SecondFactorRequired` → **Code**; an error → **Start** with its message (§10.7), the email kept, the password cleared; Back → the session ends (§10.5) |
| Code | One `secret_field` over `EditBuffer::new_secret()`, its eye named "Show code" (`TextField::reveal_label`), copy refused, text keyboard (backup codes have letters); Continue | `login_second_factor(pending, code)` | `SignedIn` → **Account check**; `SecondFactorRejected` → **Code** with "That code did not work"; past 5 minutes → **Start** |
| Account check | Spinner | `account_key_state()` | `Active` → **Approval**; `Uninitialized` or `LegacyUnknown` → a message "Finish setting up your account on the website" and Sign out (spec §6.1) |
| Approval | See §10.2.1 | | |
| List | Newest notes (§10.4); a Refresh button (pull-to-refresh is not built); Sign out | `list_notes` | Tap a row → **Note** |
| Note | The note's text, read-only, in a scroll view; Back | Opens the one record with `open_note` and sends its text with the request's generation (§10.4) | Back → **List** (the text is dropped) |

The email field's buffer is kept after a failed sign-in (it is not a secret; retyping it would be the only effect of clearing), and cleared at sign-out; the password's secret buffer is cleared at **Signing in** (it wipes on replace, D-SEC-02); the password goes to the worker as a `Zeroizing<String>` copy, dropped after `login`. The password reaches Rust unchanged: typed text is decoded from Java's UTF-16 strictly, a lone surrogate rejecting the whole edit (`crates/framebind-android/src/ime.rs`, `decode_utf16`; D-INPUT-03), and a paste is decoded strictly too (`lib.rs`, `nativePaste`: "`Host::paste` decodes the text strictly"), as `derive_auth_hash`'s doc requires of a caller that receives UTF-16. The only lossy conversion in `lib.rs` is of a plugin error's message (`String::from_utf16_lossy` in the plugin reply export), which never carries user text. Login is never retried automatically (spec §6.2: 5 per 15 minutes per IP, each 2FA step counts); a `RateLimited` answer shows its wait.

#### 10.2.1 The approval stage

| State | Screen | Worker |
| --- | --- | --- |
| Requested | The verification code exactly as `memento-core`'s `fingerprint` writes it and the website shows it (uppercase hex in four groups of four, `"FF0F 2249 2F44 BAC4"`, every character), plain text to accessibility (it is not a secret), never truncated (it wraps at large font scales); "On a device where you are signed in, approve **this** request only if it shows exactly this code. If you did not just sign in here, reject it"; the device's name (§10.3); Sign out | `request_approval(identity, false)` once |
| Waiting | The same | `approval_status` every 3 s while the app is in the foreground (the extension popup's interval, `POLL_MS = 3_000`); paused in the background (a `Pause` command at `Env::foreground` false, `Resume` on return) |
| `Approved(key)` | → **List** | The key is kept on the worker |
| `Rejected` | → **Start**: "This device was rejected" | Ends the session |
| `Unknown` (the request lapsed after its 15 minutes, or the server lost it) or `GrantExpired` | The first time: a new request, and the screen says "The code changed. Compare this new code" above the new code. The second time in one approval stage: → **Start**, "The approval request expired" | `request_approval(identity, false)` for `Unknown`, `request_approval(identity, true)` for `GrantExpired`, **at most once** per approval stage; never in a loop |
| `RateLimited` at the request (the backend's 10 live pending requests per account, `MAX_PENDING_PER_USER`, `429 Too many pending device requests`) | → **Start**: "Too many devices are waiting for approval. Approve or reject them on another device, or wait 15 minutes" | Ends the session |
| `Forbidden(DeviceRevoked)`, `Conflict(DeviceRequestPending)` | → **Start**: "This device can't be approved now", with the reason | Ends the session |

The request's 15-minute expiry has one path: `approval_status` answers `Unknown` once it lapsed (`ApprovalStatus::Unknown`'s doc: "the server has no request for this device (or it lapsed)"), which takes the row above. A request left pending when the session ends (sign-out during approval) stays on the server until it lapses: no route lets an unapproved device withdraw it (the reject route needs an approved actor). It counts against the 10 for its 15 minutes (§17).

### 10.3 The device identity

Checked in the code:

- The backend refuses an approved, active device that presents another public key (`409 DEVICE_IDENTITY_CHANGED`, before `forceReissue` is read; `deviceAuthorization.routes.ts`).
- A sign-in from a new device id adds an entry to `User.devices` (`signInDevice.ts` pushes a device that is missing; no cap was found) and sends a new-device alert: an in-app notification and an email (`alertNewDeviceSignIn`, `devices/newDeviceAlert.ts`).
- Each approval request is a `DeviceKey` row; at most 10 live pending requests per account, each lapsing after 15 minutes (`MAX_PENDING_PER_USER`, `AUTHORIZATION_TTL_MS`).
- `/logout` calls `revokeAllTokens(userId, deviceId)`, which marks that device's `User.devices` entry revoked and inactive and bumps its `tokenVersion` (`revokeDeviceSessionsAtomically`); the approved `DeviceKey` row stays (the accuracy review checked this in the code).
- `DELETE /api/devices/:deviceId` (`devices.routes.ts`) needs the acting device to be an active approved device (`activeApprovedDeviceFilter`), then revokes the named device's tokens (`revokeAllTokens`), marks its `DeviceKey` inactive and revoked, removes its access from every data key (`keySyncManager.revokeDevice`) and logs `device_revoked`. Nothing in it refuses a device naming itself, so an approved device can revoke itself (inference from the code; the plan checks it against a local backend). It does not remove the `User.devices` entry.
- The browser extension normally keeps its identity, sealed in `storage.local`; only when it loses it (`DEVICE_IDENTITY_CHANGED`) does it wipe its state "so the next sign-in registers as a new device" (`browser-extension/lib/device.ts`). Option (a) below makes that failure path the normal one.

With keys in memory only, the identity cannot survive a launch. What each option costs, for the person using the app and for security:

| | (a) A new device each launch, under conditions | (b) Seal the device id and identity with the Keystore now | (c) Keep only the device id | (d) (a), and the device revokes itself when the session ends |
| --- | --- | --- | --- | --- |
| Each launch | Sign in, then approve on another device with a new code; a new-device email and in-app notification each time | Sign in; approval once per install | Fails at the approval step from the second launch (`DEVICE_IDENTITY_CHANGED`) | As (a) |
| Left on the server per launch | An approved `DeviceKey` row and a `User.devices` entry; a pending request for 15 minutes if the launch ended before approval; if the process died without signing out, a refresh token valid for 30 days of which no copy exists | One device | One device, unusable | A revoked `DeviceKey` row and an inactive `User.devices` entry (the list still grows); a process death leaves (a)'s traces |
| Security | **Approval becomes routine.** Every launch trains the user to approve a "Memento for Android" request with one click; an attacker who has the password (and a code) opens a request with the same name, its alert lost among the daily ones, and a habitual approval hands over the account key. The device list and the alert email stop being useful records. This widens the client spec's §7.3, which does not list an attacker who holds the password (§14.4, §19) | Approval stays a rare, deliberate act; but a sealed X25519 secret at rest is key storage, needing client spec §7.1's design (StrongBox, authentication rules, invalidation) | None | As (a), but old launches stop being approved, active devices with data-key access |
| Needs | Nothing new | A key-storage design and its approval; part of R-OFF-1 before G | Nothing; rejected | One more request at sign-out (§10.5) |

The conditions of (a), from the security review: the build is the maintainer's only, for the 2.5 proof, and given to no one else; the device revokes itself when the session ends (d); its name carries its start time, so it can be told apart ("Memento for Android, started 14:05 UTC", **proposed**, from the wall clock in UTC: no time-zone data is needed); a re-request happens at most once per approval stage (§10.2.1); the approval screen asks to compare every character; the risk is recorded in §14.4 and §17. **The recommendation (decision 1): (a) with (d), under those conditions, for the 2.5 proof only; (b), with its own key-storage design and approval, before any build is given to anyone else.**

`new_device_id()` makes the id at each sign-in; `DeviceInfo::new(id, name, DeviceType::Mobile, Some("android".to_owned()))` with the name above.

### 10.4 The notes list

What is plaintext by design and shown without decryption: the note's top-level `title` (the website sends the real title, or `Untitled` for an empty one: `website/src/features/notes/hooks/useNotes.ts`), its `updatedAt`, tags and folder (protocol §4.6). What is ciphertext: `encryptedContent`, the envelope with the encrypted title, content and OCR text.

- **How many.** `ListQuery` has `limit`, `ids` and `delta`, and no `skip` (`items.rs`), so a plain list reads only its first page, newest first (the route's default sort, protocol §4.1). The app asks for the newest 100 **(proposed: enough for "sees real notes" and bounded in memory and time on a phone network; decision 15)**. On `Network(TooLarge)` it halves the limit, down to 1, as `ListQuery`'s docs require and M1c parked for later. If even one note does not fit, the list ends before it, with a line "The list stops here: the next note is too large to load"; with no `skip` there is no way to name or step past it. Reading every note (a delta walk from the start) is the alternative of decision 15.
- **What the list holds.** The worker keeps the page's `NoteRecord`s (ciphertext and plaintext labels); the UI gets rows of id, plaintext title and date. Nothing is decrypted for the list.
- **What is decrypted, and how much at once.** One note, when it is opened: `open_note(record.encrypted_content, &key)` on the worker. `open_note` decrypts the title, the content and the OCR text together (`items/note.rs`); only the content is shown, the rest drops (wiped) at once. `NoContent` and `Undecryptable` show the website's placeholders ("[No content]", a "cannot decrypt" line).
- **Generations.** Each open request carries a generation number; closing the note, going to the background, signing out and locking advance it. The UI drops (wipes) a `NoteText` result whose generation is stale or that arrives while the app is in the background, so a note decrypted just before the app left is never shown or kept.
- **How it is shown.** The content is HTML or Markdown; 2.5 shows it as plain text with tags removed by an app function **(proposed: `plain_text`, written with `Zeroizing` buffers and returning a `Zeroizing<String>`)**, in a `virtual_list` of paragraphs or one text in a scroll view (the plan measures which keeps the frame budget for a long note). The text element holding it is H's sensitive text element (O-I1), so its string is wiped when replaced or dropped.

What the list shows (titles only, or titles and the read-only note) is decision 14.

### 10.5 Sign-out, and the order of a session's end

Sign-out, the lock (§10.6), Back during **Signing in**, the host's fatal hook (§12.2) and the app's drop all end the session the same way. On the UI thread, without waiting for anything:

1. Set the control's `ended` flag, then cancel the session's token (§5.4): every request of the session in flight ends `Network(Cancelled)` at once, and every later request of the session fails before anything is sent. Both calls are non-blocking and safe from any thread.
2. Drop the UI's command sender (the worker's `recv` returns `Disconnected` at once) and dispose of the session's scope (its `ui_channel` senders report `Closed`; queued results drop, wiped).
3. Advance the note generation, drop the rows and a shown note, run `App::wipe_sensitive` (H), and go to **Start** with `Navigator::reset` (H, no animation).

On the worker, at its next check (at the latest when a parked call returns `Cancelled`, or when Argon2id finishes: it cannot be interrupted, and the login request after it fails at once because the token is cancelled):

4. Drop the `AccountKey`, the `DeviceIdentity`, the `PendingLogin` if any, and the note records (each wipes on drop). Keys never outlive the sign-out the user saw by more than the worker's current step.
5. Only then, if the client holds a session, the teardown requests, with a fresh token of their own and a 10 s timeout each **(proposed: long enough for one round trip on a slow network, short enough that a stale worker ends soon)**: if the device was approved, `DELETE /api/devices/<its own id>` (decision 1 (d)), which also revokes its tokens; otherwise, or if that fails, `logout()` (best effort; `logout` drops the session whatever the answer, and treats an already revoked session as done). A login that completed after `ended` was set is torn down the same way, so a session created after the sign-out is revoked at once and its tokens wiped.
6. Drop the client (its tokens wipe) and end.

The UI never waits for the network or for the worker to sign out.

Tests cancel without a `BlockingChannel`: the worker runs over any `Transport` wrapped in a session-aware wrapper **(proposed: `SessionTransport`)** that checks `ended` before each send. With `PluginTransport`, the token does the cancelling; with `UreqTransport` (harness L, §16.2) a request already sent cannot be interrupted and the check catches the next one; with the fake transport of harness M, the fake blocks until the token is cancelled.

### 10.6 Background, lock and process death

Root `CLAUDE.md` §9 asks that "sessions lock and keys are cleared on sign-out, lock and timeout", and §10 "Mobile" that the app "lock and clear decrypted data when backgrounded past the timeout"; the client spec §7.2 adds "Auto-lock after a timeout and when backgrounded past it: zero keys". A check on return alone does not meet that: a backgrounded, frozen process keeps the keys in memory as long as it lives (hours or days), including when the phone locks with the app in front.

| Mechanism | What it does | What must be true first (probe, §16.3) |
| --- | --- | --- |
| (i) Decrypted text dropped at once on background | At `Env::foreground` false: the note closed, its generation advanced, `App::wipe_sensitive`; the list's rows (plaintext titles) stay | Nothing: `App::set_foreground` runs synchronously and flushes (`host_settings.rs`). The GPU atlas texture needs the render thread, which has no surface then (H's question 3) |
| (ii) Sign out when the phone locks | In `onStop`, if `KeyguardManager.isDeviceLocked()` is true, the session ends at once (§10.5), before the process can be frozen; also on `ACTION_SCREEN_OFF`, from a receiver registered (not exported) while the app runs, if the probe shows the keyguard engages after `onStop` | **T5**: whether `isDeviceLocked()` is already true at `onStop` when the screen locks, on API 30 to 36; else the screen-off receiver |
| (iii) A timed sign-out while the process runs | At background, the app sets an inexact `AlarmManager` alarm (no permission needed for an inexact alarm) to a receiver that is not exported, for the lock timeout on the boot-time clock; its delivery ends the session (§10.5) through an app-local plugin event the UI thread listens to | **T6**: that the alarm's delivery thaws a frozen app process and runs the sign-out, on API 30 to 36; and T3 (the boot-time clock) |
| (iv) The check on return | Before the first frame after return: if the time away (boot-time clock) is past the timeout, the session ends (§10.5) and **Start** shows "Signed out after N minutes away" | T3 |
| Activity destroyed (Back on the root screen, or an unlisted configuration change) | `App` drops: the session's scope ends, its senders and the `BlockingChannel` close, the UI's command sender drops; the worker ends as in §10.5 | Today's host lives as long as the activity (`HostActivity.onDestroy` → `nativeDestroy`); part I2 changes that (§12.3) |
| The process dies | Everything is gone; nothing was written | Keys in memory only |

(ii) and (iii) need app-module Kotlin (a receiver, an alarm, the keyguard check) and a small app-local plugin to reach the UI thread; none needs a permission. If T5 or T6 fails, its mechanism is dropped and decision 8 is asked again with the residual risk stated (§14.4).

Decision 8, in what the person using the app sees: (a) signed out whenever the app leaves the screen; (b) signed out when the phone locks, or after 5 minutes away **(proposed: one short task switch, such as reading a code on another app, keeps the session; 5 minutes is the order of the phone's own screen timeouts)**, with decrypted text gone as soon as the app leaves the screen; (c) checked only on return, keys kept in a frozen process (does not meet root `CLAUDE.md` §9). **Recommended: (b)**, with (i) to (iv); if T5 and T6 both fail, (a).

### 10.7 What the user sees on errors

The worker reports each error with the stage it happened in, so one `ApiError` can mean different things at different steps.

| Stage, `ApiError` | Message (English only in 2.5) |
| --- | --- |
| Sign-in, `Unauthorized(InvalidCredentials)` | "Email or password is wrong" (also an account locked for an unfamiliar network: `AuthFailure::InvalidCredentials` covers both, and the server chose not to say which) |
| Sign-in, `RateLimited { retry_after }` | "Too many sign-in attempts. Try again in N minutes" (N rounded up; at most a day, §7.2) |
| Approval request, `RateLimited` | "Too many devices are waiting for approval. Approve or reject them on another device, or wait 15 minutes" |
| `ServiceBusy` | "The server is busy. Try again in a moment" |
| `Network(Connect)`, `Network(Timeout)`, `Network(Io)` | "No connection to the server" |
| `Network(Tls)` | "The server's certificate was not accepted" |
| `Network(Cancelled)` | Nothing: the session was ended on purpose |
| `Crypto(ParamsOutOfRange)` or another `Crypto(_)` at prelogin | "This account's sign-in settings are not supported by this app" (reveals nothing while the server answers an unknown email with a fake salt of the same shape, `AuthenticationManager.ts`; a condition to keep) |
| `Crypto(OutOfMemory)`, `Crypto(Unavailable)` | "Not enough memory to sign in. Close other apps and try again" |
| `Crypto(PasswordTooLong)` | "That password is too long" |
| `Forbidden(DeviceRevoked)`, `Conflict(DeviceRequestPending)` | "This device can't be approved now" with the reason |
| `SessionEnded` | Back to **Start**: "You were signed out" |
| `Unsupported` | "Update the app" |
| Anything else | "Something went wrong" and the status, never a payload |

Messages are fixed texts; none contains server text or user text.

### 10.8 Done when

Unit tests of the screens with a fake worker (each stage's transitions, the disabled states, the error rows above, each approval state of §10.2.1 including the single re-request); the session worker's tests over the harnesses of §16.2, with every row there; the device proof (§16.3).

## 11. Part H: the wipe path and screen safety (R-CORE-8): outline

The backlog says secret handling goes through a spec and threat model first (O-I1), and the roadmap sizes R-CORE-8 "medium (secret handling: spec and threat model first)". The threat model for what 2.5 shows and holds is §14 of this spec; H's own spec adds only what its mechanisms change (§11.3). This section gives the outline and the questions that spec must answer; its plan waits for that spec's approval. The slice needs three of its results (`App::wipe_sensitive`, the sensitive text element and `Navigator::reset`), so H's spec comes before G's plan is final, and I1a uses its wipe.

### 11.1 What exists

- Secret text: one rule (`InputKind::holds_secret`); a secret buffer wipes on replace and drop; a revealed field re-masks on a press outside, on focus loss and on background (`field.rs`, `secret_field`); its layout is sensitive (`TextStyle::sensitive`: no paragraph cache entry, nothing sent to the font thread).
- Caches: `App::clear_text_caches` and `TextPainter::clear_text_caches` wipe the kept paragraphs; `TextPainter::clear_glyphs` wipes both atlases and queues a clear of each GPU texture (`crates/framebind-text/src/layout.rs`). `TextStyle::sensitive`'s doc (`crates/framebind-text/src/wrap.rs`) says decrypted note bodies stay cacheable and are wiped by `TextPainter::clear_text_caches` "on lock and sign-out".
- Not built (checked): `Navigator::reset` (the navigator has `push`, `pop`, `depth`, `can_pop`), `App::wipe_sensitive`, `Backend::purge`, a text element that takes a zeroizing string (`text` takes `impl Fn() -> String`).
- F-M10 is open: `PlatformRequest::Copy { text: String, .. }` has no `Drop`, and `App`'s `Drop` closes the plugin bridge and nothing else (`app.rs`).
- F-M3 is open: `KeyCommand` derives `Debug` and has `Insert(char)` (`text_input/key_command.rs`).

### 11.2 What the spec designs (proposed shape)

| Backlog item | Design to settle |
| --- | --- |
| O-I1 | A sensitive text element: an API that takes a `Zeroizing<String>` source (for example `sensitive_text(Signal<Zeroizing<String>>)`), wiping its copy on replace, on an equal-content early return and on drop; laid out cacheable or sensitive (the text crate's doc prefers cacheable for note bodies, wiped on lock); `TextPainter::wipe` (paragraphs and glyphs, one call); `Backend::purge` (recreate the atlases on the render thread, zero the staging memory, drop the last scene), and how the UI thread asks for it; `Navigator::reset(root)` with no animation; one `App::wipe_sensitive()` that does all of it, re-masks every revealed secret (the F-M11 lock trigger) and asks for one frame |
| F-M11 | The lock trigger only (above) |
| O-M11 | Overlay protection (decision 16): with the recommended answer, `Window.setHideOverlayWindows(true)` on API 31+ (the `HIDE_OVERLAY_WINDOWS` permission, a normal permission, to verify: T10) and `filterTouchesWhenObscured` on API 30, on **every screen** of an app that opts in through `HostActivity`; the framework's default stays off. On API 30 nothing defends against an overlay that repaints the verification code, since no tap is involved (§14.4). `HostActivity.kt` is at its baseline length (981 lines): its `ActivityPlatform` inner class moves to its own file first |
| F-M2 | `PlatformRequest::StartInput` says whether the focus moved; the host shows the keyboard only then |
| F-M3 | A manual `Debug` for `KeyCommand` that prints no character |
| F-M10 | Queued requests are wiped when the app drops (a `Drop` step in `App` that takes the outbox and wipes each `Copy`'s text) |
| F-M6 | A check on the emulator at API 30 to 34 that `adjustResize` no longer shrinks anything since the host draws into the window's own surface (2026-11-14); close it with the reading |
| O-I6 | Proposed to move (decision 12); the spec records the reason |

### 11.3 Questions the spec must answer

1. What exactly is left in memory after `App::wipe_sensitive`, layer by layer (the app's signals, elements, paragraphs, atlases, GPU textures, the render thread's last scene, AccessKit's tree and the adapter's Java strings), and which of those can be wiped at all.
2. Whether decrypted note text is laid out sensitive (never cached, reshaped every frame it is laid out) or cacheable and wiped on lock; the frame cost of each for a long note, measured.
3. What `Backend::purge` costs (a frame or more of re-uploads) and whether it may run while the app is in the background with no surface.
4. Whether the framework later offers a per-screen flag for overlay protection (2.5 applies it to every screen of the first-party app).
5. Beyond §14 of this spec: the rows of the client spec's §7.3 that H's mechanisms change (the wipe on lock, overlay protection), for the root `CLAUDE.md` §4 design phase.
6. Whether `App::wipe_sensitive` reaches a decrypted body still queued in the `ui_channel` inbox or not yet sent by the worker (the note generation of §10.4 covers the app's side; the inbox's queued values must be dropped and wiped by the same call).
7. How the lock asks the worker to drop its keys (it owns them, decision 7), and in what order relative to `wipe_sensitive`: this spec's answer is §10.5 (the session control first, then the UI's wipe, the worker's keys at its next check).
8. If `Backend::purge` cannot run without a surface (question 3), recording that the GPU atlas texture survives the background until return and is purged before the first frame.

### 11.4 Done when

H's spec approved; `App`'s additions (`wipe_sensitive`, F-M10's drop step) go into new files under `app/`, as `app/plugins.rs` does (§6.6), not into `app.rs`; a test per wipe (the counting pattern `atlas.rs` and the plugin bridge use); the lock trigger re-masks a revealed field; `Navigator::reset` pops with no transition frame; F-M2, F-M3, F-M10 each with a regression test; F-M6's reading recorded; spec §7.3 updated.

## 12. Part I: host lifetime and failure (R-CORE-7, R-CORE-26): outline

The roadmap sizes R-CORE-7 "large (a lifecycle model change: spec first, BL 2.5)". Outline only.

### 12.1 What exists

- The host lives as long as the activity: `HostActivity.onCreate` calls `nativeCreate`, `onDestroy` calls `shutdownPlugins` then `nativeDestroy`; `Host`'s `Drop` closes the plugin queue (`host.rs`), `App`'s `Drop` closes the plugin bridge (`app.rs`).
- `configChanges` in the gallery's manifest already lists `density` with `orientation|screenSize|screenLayout|smallestScreenSize|uiMode|fontScale|fontWeightAdjustment|keyboard|keyboardHidden|navigation` (`android/gallery/src/main/AndroidManifest.xml`); `locale` and `layoutDirection` are not listed, so a language change recreates the activity and loses the app's state.
- A UI-thread panic inside a JNI entry is caught by `guarded`, which logs `panic=<entry>` and returns the entry's fallback; the app goes on with whatever state the panic left (`lib.rs`). No panic hook is set (`set_hook` appears nowhere in `framebind-android` or `framebind-core`).
- `nativeSurfaceCreated` passes the `Surface` object to `NativeWindow::from_surface` without a null check of the object (`lib.rs`, `native_window`), which O-M8 names.
- The `frames=` statistics line is logged once a second in every build type (`host.rs`, the `format!` with `frames={} ui_avg_us={}`), and `scripts/measure.sh` reads it, in release builds too.

### 12.2 The split

- **I1a, a panic ends the session (on the exit's path; decision 19):** after `guarded` catches a UI-thread panic in any JNI entry, the host marks itself poisoned, never calls into the app again, calls the app's fatal hook **(proposed: `App::set_fatal_hook(Arc<dyn Fn() + Send + Sync>)`, run without entering the runtime, so a broken runtime state cannot stop it)**, runs the text-cache and glyph wipe, and asks Kotlin for the failure screen (one new JNI query or a return code, designed in I's spec); the first-party app's hook sets its session's `ended` and cancels its token (§10.5), so the worker drops the keys. A panic hook that logs only the location, never the message (O-M9): built by part S task 11 (`framebind-android/src/panic_hook.rs`, D-SEC-16), so this part builds the fatal hook on it and adds no second hook. A worker panic is the app's (§10.1).
- **I1b, the rest of failure and the small items:** a fatal state reported to Kotlin after a render failure (a failure screen instead of a frozen one); one backend re-creation after a render failure; a generation-checked handle instead of a raw pointer and a thread assert in `app()` (O-I7); the null-`Surface` check (O-M8); the statistics line gated (O-M13's first half; its second half, the gallery shipped in the app, is closed by part A); R-CORE-26's window size and lifecycle states (`Env::window_size`, `Env::lifecycle`, **proposed**) from the values the host already receives.
- **I2, the process-scoped host:** the `Host` and `App` outlive the activity; the activity attaches and detaches the surface, the view, the accessibility adapter and the plugin platform; where a `BlockingChannel` lives (P1-D1); `locale|layoutDirection` in `configChanges` or not (O-I4).

### 12.3 Questions the spec must answer

1. Where the process-scoped host lives (a Rust-owned slot with generation-checked handles, or a handle held by a Kotlin object that outlives activities), and what owns the plugin pump across activities: plugins get `onAttach` and `onDetach` per activity today, and `PluginHost.activity` changes.
2. What happens to calls in flight, the IME connection, the accessibility adapter and the platform flings when the activity goes and another comes.
3. Whether the process-scoped host changes the 2.5 slice's rule "the activity destroyed means signed out" (§10.6): with I2, Back on the root screen would keep the session in a process the user believes closed. Recommended for the spec: the first-party app ends its session when its task is finished (`isFinishing`), and keeps it across a recreation.
4. O-M13 against measuring: gating the statistics line out of release builds stops `measure.sh release` and R-DX-7's release baselines reading it; the spec decides between a separate measuring build flag and an app opt-in (§19).
5. Whether a poisoned host may keep keys (O-I3): recommended no (decision 19).
6. The threat model rows that change.

### 12.4 Done when

I1a: a forced UI-thread panic runs the fatal hook once, makes no further call into the app, wipes the caches and asks for the failure screen; with the first-party app, no key is left (the worker ends on `ended`); the panic hook's output has the location and not the message. I1b: each point with a host test. I2: the spec approved, each point with a host test, and an unlisted configuration change keeps the app's state (R-CORE-7 "Done when").

## 13. Part J: framework items beside the slice

None of these is on the slice's path; each is planned on its own.

| Sub-part | Items | Design source | Note |
| --- | --- | --- | --- |
| J1 | R-CORE-24 (roles for checkbox, radio, tab, menu, list box, combo box, table, tooltip; an expanded state); R-CORE-10's numeric range on `Semantics`, the meter role, merged semantics | [`../roadmap.md`](../roadmap.md) R-CORE-24, R-CORE-10 | One part, because both change the patched adapter's mapping (`vendor/accesskit_android`, `PATCHES.md`) |
| J2 | R-CORE-5: `Signal::set` without heap operations (reuse the runtime's mark stack and visited set), then `Navigator::publish`, then `Clock::step` without a `Vec` | R-CORE-5 | Proven by a host heap test over a push transition and a running spring |
| J3 | R-CORE-6: `Ticker::sleep_until(frame_ns)` (then `STEP_SLACK_NS` goes), thermal status in the power-saving decision, shorter motion while saving power, `Env::reduce_motion` from the animator duration scale | R-CORE-6 | The refresh-rate input moves to phase 3 with R-CORE-1 (decision 2) |
| J4 | R-CORE-4: the window-level overlay layer, with P2 M7 and M8 | R-CORE-4 | Proposed to move to the start of P3 (decision 2) |

## 14. Threat model for the slice

The root `CLAUDE.md` §4 asks a spec for "what data is touched, what stays encrypted, who may access it, how it fails". This section is consistent with the client spec's §7.3 and adds what 2.5 introduces: the first real keys and plaintext on the device.

### 14.1 What exists on the device in 2.5, where, and for how long

| Data | Where it lives | Form | How long | Wiped by |
| --- | --- | --- | --- | --- |
| Email (personal data, not a secret) | The email field's buffer (UI); the IME's Java strings, and possibly the keyboard's own dictionary, which persists outside the app (the email field is not a secret kind, so the keyboard may learn it); the worker's request bodies; `PendingLogin` (worker, a plain `String`); `SignedInUser` (worker, a plain `String`) | Plaintext | From typing to sign-out | The field's buffer is cleared at sign-out, not wiped (`EditBuffer`'s `Drop` and its splice wipe only a secret buffer, `edit.rs`, checked); the request bodies are `Zeroizing`; the two `String`s are not |
| Password | The secret field's buffer (UI); the IME's Java strings; a `Zeroizing` copy to the worker; the NFKC buffer | Plaintext | From typing to the end of Argon2id | The secret buffer wipes on replace and drop (D-SEC-02); the worker's copy and the NFKC buffer are `Zeroizing`; the IME's strings cannot be wiped (host contract §14.4) |
| Argon2id working memory | Worker | 64 MiB, caller-owned | During the derivation | Wiped by `memento-core` (its "Known residue" lists the stack blocks it cannot reach) |
| Stretched key, login hash (`AuthHash`) | Worker; `PendingLogin` for up to 5 minutes for the second factor | `SecretBytes` | Until `SignedIn` or 5 minutes | On drop |
| The login hash on the wire | The login request body: Rust `Zeroizing`, the plugin payload, Kotlin's `ByteArray`, the platform's HTTP buffers | Base64url text | One request | Rust and Kotlin copies wiped (sensitive channel); the HTTP stack's buffers not |
| TOTP or backup code | The code field's secret buffer (UI); the IME's Java strings; a `Zeroizing` trimmed copy (worker); the login body | Plaintext | One request | The secret buffer on replace; the worker's copy on drop; the IME's strings not |
| Access and refresh tokens | Worker (`AccessToken`, `RefreshToken`, `Zeroizing`); request headers (Rust `Zeroizing`); Kotlin `String`s for `setRequestProperty`; response bodies | Plaintext | The session (the access token 15 minutes, the refresh token until rotated) | Rust copies on drop; the Kotlin `String`s and HTTP buffers not |
| Device secret key (X25519) | Worker (`DeviceIdentity`) | `SecretBytes` | The session | On drop; never crosses the plugin channel or JNI (only the public key and its fingerprint do) |
| Account key | Worker (`AccountKey`), from `ApprovalStatus::Approved` | `SecretBytes` | Until sign-out, the device locking, the lock timeout (by alarm while the process runs, or on return), the activity's destruction or the process's death (§10.6) | On drop, before any teardown request (§10.5); never crosses JNI or the plugin channel |
| Note DEKs | Worker, inside `open_note` | `SecretBytes` | One call | On drop |
| Note ciphertext and plaintext labels | Worker (the page of `NoteRecord`s); the UI's rows (titles, dates) | Ciphertext; plaintext by design (protocol §4.6) | The session | Not secret; dropped with the worker and the rows |
| One decrypted note's text | Worker (`NoteBody`, `Zeroizing`) → `ui_channel`'s inbox (until delivered; a stale generation dropped and wiped there) → the UI's signal → the sensitive text element (H) → the paragraph cache → the glyph atlas → the GPU atlas and staging memory → AccessKit's tree when an accessibility service is on → the screen | Plaintext | While the note is shown | The app's and the element's copies on drop (H); caches and atlases by `App::wipe_sensitive` on close, background, lock and sign-out (H); the GPU atlas texture with no surface: H's question 3; AccessKit's and Java's copies cannot be wiped (spec §7.3); if note text is laid out cacheable, its characters also reach the font fallback worker and shaping scratch buffers (`fallback.rs`; only `sensitive` text is kept from it; H's question 2) |
| Device id, device public key, verification code | Worker; the request bodies; the approval screen (the code) | Random id; public key; its fingerprint | The session | Not secret: shown and sent on purpose |
| The session control | UI and worker (`ended` flag, cancel token) | No key or token | The session | Nothing to wipe |

### 14.2 What crosses JNI and the plugin channel, and in which form

| Crossing | What | Form |
| --- | --- | --- |
| IME → Rust (`nativeImeEdit`, existing) | Typed email, password, code | Java `String`, copied to Rust as UTF-16 and wiped there (host contract §14.4) |
| Rust → Kotlin (plugin call on the sensitive channel) | Every request: base URL, path, headers (the bearer token), body (the login hash, the TOTP code, the email, the refresh token) | Encoded bytes, wiped on both sides after use; header values become Java `String`s |
| Kotlin → Rust (plugin reply) | Every response: status and body (tokens, the sealed account key grant, note ciphertext) | Bytes, wiped on both sides after use |
| Never crosses | The password (stays in Rust after the IME), the account key, the device secret key, decrypted note text (it reaches Kotlin only through the accessibility adapter, as any screen text does) | |

### 14.3 What can be logged or left in memory

- **Logs:** nothing new is logged on either side (AGENTS.md rule 7). The fixed log kinds of the host (`render_error=…`, `warning=…`, `frames=…`) carry no user data.
- **The glyph atlas:** the set of glyphs drawn is a fingerprint of the text shown (the text crate's own doc); wiped by `clear_glyphs` on close, background, lock and sign-out.
- **The clipboard:** the first-party app's password and code fields refuse copy and cut (part E's `allow_copy`), so 2.5 puts no secret on the clipboard (decision 12).
- **The Java heap:** the runtime's moving collector may copy a small `byte[]` (a login body, a refresh request or answer) before Kotlin zero-fills it (to verify, T8): Kotlin's zero-fill is best effort. Header values and IME text are `String`s, never wiped.
- **The `ui_channel` inbox:** a value queued to a closed scope waits there until the next delivery or the app's drop, then drops (a `Zeroizing` one wiped).
- **Panics:** a panic message can quote a string (`str` slicing panics quote the text, O-M9); the default panic hook's output goes nowhere on Android (inference) and I1a's hook logs the location only; a panic payload is dropped with the unwinding.
- **Inherited defences:** autofill and content capture are off and the assist structure is empty because the app's activity extends `HostActivity` unchanged (`HostActivity.onCreate`, `HostView`); an app that overrode those would lose them.
- **The app switcher snapshot and screenshots:** `FLAG_SECURE` (existing, D-ANDROID-05) blanks them, unless a local test build is made with `--allow-screenshots`.
- **A heap dump of a debuggable build:** a debug APK is debuggable, so a computer with USB debugging can dump its Java heap (IME strings, header strings, AccessKit strings) and read its native memory (keys, plaintext). The real sign-in on the phone is therefore made with a non-debuggable build (decision 18), and every debuggable build on the phone signs in only to a test account (decision 22).
- **The platform's HTTP stack:** its I/O and TLS buffers keep request and response bytes, the login hash and tokens included, until reused (to verify, T7); in a debuggable build, Android Studio's network inspector can show request and response bodies (to verify; moot with decision 22). Both are recorded deviations from the `Transport` contract (decision 25).
- **Swap and crash dumps:** Android has no swap file to disk on the test phone (zram, inference); a native crash's tombstone may hold stack and register contents, for example after an allocation failure inside Argon2id (inference); release builds keep no debug symbols in the APK.

### 14.4 Attackers, and what 2.5 does and does not defend against

| Attacker | 2.5 defends | 2.5 does not defend |
| --- | --- | --- |
| A network attacker | HTTPS only through the platform trust store, no user CAs, no cleartext (network security config), no redirects followed, the host allowed by the plugin | A CA the platform trusts that misissues for the API's host (pinning is milestone 4's open decision) |
| A compromised server | Zero-knowledge as on every client: it sees ciphertext and the plaintext metadata the security page discloses; the grant is checked against the signing key from two answers | It can seal an account key of its choosing to a new device (spec §10, the same on every client) |
| A thief with the locked phone | Nothing of the session is stored; the session ends when the phone locks (T5) and, while the process runs, at the lock timeout (T6) (decision 8) | If T5 and T6 both fail and decision 8 stays (b): keys in a frozen process until it returns or dies, readable by whoever can image the RAM of a phone unlocked since boot (forensic tools); the client spec's §7.3 assumes sealed keys here, so 2.5 is weaker on this row |
| A person with the unlocked phone, the app in the background | Decrypted text is dropped on background; the session ends after the lock timeout | The list's plaintext titles within the timeout (they are plaintext by design) |
| Another app: overlays, tapjacking | Overlay protection on every screen (H, decision 16): hidden overlays on API 31+, filtered touches on API 30 | On API 30, an overlay that repaints the verification code (no tap is involved, so filtering touches does nothing); before H lands, Android's own blocking of untrusted touches only (API 31+, to verify: T10) |
| A person with the account's password (and a code) but no approved device (not in the client spec's §7.3; added here) | The verification code's comparison; with decision 1 (d), old launches revoked; the device named with its start time | With decision 1 (a), approving becomes routine and the alert email arrives every launch: a request named like the user's own, approved by habit, hands over the account key. Bounded by decision 1's conditions (one person who knows to compare the code); not acceptable for any wider build |
| Another app: an accessibility service | Masked secrets read as bullets; data-sensitive views on API 34+ (D-SEC-03) | On API 30 to 33, any enabled service reads what is shown, a revealed password and a decrypted note included (an Android limit, spec §7.3) |
| A malicious keyboard | No-learning flags on the secret field | A keylogging IME reads the password as it is typed (spec §7.3) |
| A developer tool on a debuggable build | Not used for the real sign-in (decision 18); debuggable builds on the phone sign in only to a test account (decision 22) | Everything of the test account, on a debuggable build |
| A rooted phone or a compromised OS while the app runs | Nothing | Everything (spec §7.3, "Not protected") |
| A memory-safety bug | Rust, no C crypto, zeroizing key types, keys only on the worker | Copies in dependencies listed in `memento-core`'s "Known residue" |

### 14.5 How it fails

A failure never falls back to something weaker: a TLS failure is an error, never a prompt; a grant that does not match the signing key is wiped and refused; a note that does not decrypt is shown as a placeholder, never as its stored text; a lost session is a sign-in, never a cached screen; a panic on the UI thread ends the session (I1a, decision 19, on the exit's path), and so does a panic on the worker (§10.1); the transport refuses to run when the platform would store cookies or responses (§7.5).

## 15. The framework's rules, applied

### 15.1 AGENTS.md rules 7 to 21

| Rule | How 2.5 keeps it |
| --- | --- |
| 7 No logging of user text, payloads, keys, tokens | No new log line on either side of JNI; Kotlin never logs; `Debug` of every new type that holds a payload, a header or text shows lengths or ids only (`UiSender`, `CancelToken`, `PluginTransport`, `SignedInUser`, and every command, result and control type of the session module, each with a test); the transport's plugin errors carry fixed messages; a source check finds no logging call in the transport's files (§7.7) |
| 8 One secret rule, `zeroize` | The password field is a `secret_field`; the transport channel is sensitive; decrypted note text is held in `Zeroizing` buffers and shown through H's sensitive text element; the session's keys are `memento-core`'s zeroizing types |
| 9 `unsafe` only where it lives | None in `memento-app` or `memento-app-transport` (`#![forbid(unsafe_code)]`) or `memento-app-android` beyond the `app!` expansion; `framebind_android::boot_time` is in `framebind-android`, with a `// SAFETY:` comment; part C adds none |
| 10 Names | Framework additions carry `framebind` names or none (`UiSender`, `ui_channel`, `FocusHandle`, `framebind-app.gradle.kts`, `framebind-app.properties`); the app's names live in `mobile/` |
| 11 No heap per steady frame, no frame at rest | A host test: the notes list at rest asks for no frame and a steady frame does no UI-thread heap operation; deliveries and plugin replies are events, not steady frames; the approval screen's polling runs on the worker and asks for a frame only when the status changes |
| 12 Public API lists | `framebind-core.txt` (`UiSender`, `UiSendError`, `ui_channel`, `spawn`, `UI_CHANNEL_CAPACITY`, `SPAWN_THREADS`, `SPAWN_QUEUE_CAPACITY`, `App::set_wake`, `CancelToken`, `BlockingChannel::call_with`, `FocusHandle`, `BuildCx::bind_focus_handle`, `EnabledValue`, `BuildCx::bind_enabled`, `Semantics.error`, and H's and I's additions such as `App::wipe_sensitive` and `App::set_fatal_hook`) and `framebind-widgets.txt` (`Button::enabled`, `TextField::enabled`, `TextField::error`, `TextField::focus_handle`, `TextField::reveal_label`, `TextField::allow_copy`, `Navigator::reset`). The Kotlin API gains `Plugin.concurrency` and `PluginHost.schedule` (no list exists for Kotlin; the guides record them) regenerated in their parts. `framebind-android` has no list yet (an R-PKG-6 item): `boot_time` is recorded in `reference/framebind-android.md` |
| 13 The component contract | §8.3 |
| 14 Struct-update syntax | For `LayoutStyle` and `Semantics` in the new screens |
| 15, 16 No TalkBack work; the phone only with the go-ahead | The device proof waits for the maintainer; accessibility is covered by `accesskit_consumer` tests |
| 17 The native comparison | §15.2 |
| 18 File length | A baseline file may not grow, so each part first moves a named piece out of each baseline file it adds to: `bridge.rs` (832): the blocking call to `plugin/bridge/blocking.rs`, with the front end in `plugin/blocking.rs` (B, as built: §5's "As built" note); `PluginBridge.kt` (600): `RustPluginQueue`, `PluginPlatform` and `JniRustPluginQueue` to `RustPluginQueue.kt`, then `PluginExecutors.kt` written new (B, as built; C changes no Kotlin source); `app.rs` (3,103): the plugin delivery methods to `app/plugins.rs`, before C's field and calls, and H's and I1a's additions go to new files under `app/` (C, H, I1a); `plugin_native.rs` (537): `encode` to a submodule (C); `host.rs` (4,204): `init_guarded` to `host/` (C); `lib.rs` (1,407): new JNI exports in `jni_exports/` modules, as the fling did (I1a, I1b); `field.rs` (816): split into `field/` modules first, by named build steps (E, plan task 1, done 2026-11-17); `HostActivity.kt` (981): `ActivityPlatform` to its own file (H, before overlay protection; I1a's failure screen and I2 the same way); `plugin/tests.rs` (1,168): new test files (B, C). `mobile/` has no size script; the root `CLAUDE.md` limits apply there and are checked by review |
| 19 Functions at most 60 lines | Checked with the clippy line in AGENTS.md for every new and changed function |
| 20 One fix in one place | The path and header checks of the transport exist twice (Kotlin and Rust) on purpose, as both halves validate (CD §5.2); shared vectors keep them equal |
| 21 Names say what things are | Reviewed per part |

### 15.2 The native comparison (rule 17, D-TEST-09)

| Item | Kind | Native counterpart and measures (proposed) |
| --- | --- | --- |
| R-CORE-2 (values from threads) | Framework feature | A twin page where a worker thread hands a value to a `TextView` through `Handler.post`, against `ui_channel` updating a text: time from send to the frame that shows it, frames and CPU at rest |
| R-CORE-3 (executors, cancel) | Framework feature (the plugin channel is in R-DX-7's catch-up) | A twin page whose plugin call is a direct Kotlin call: round trip of a small and a 1 MiB payload, two slow calls side by side, time from cancel to the call ending |
| E (the activation enabled value, button and field enabled, error text, focus handle, eye label, copy refused) | Framework features (widgets) | A twin Fields page (not built yet) with a disabled `Button`, a disabled `EditText`, an `EditText` with `setError` (platform views only: the twin uses no third-party UI library, roadmap R-DX-7); the look, the accessibility node and frame time on typing |
| J1 (roles, ranges) | Framework feature | The twin's native widgets' node dumps (`uiautomator dump`) against ours: role, state, range; no performance numbers |
| J3 (reduce motion) | Framework feature | With "remove animations" on, both apps jump to the end state; frames per transition |
| J4 (overlay layer) | Framework feature | The twin's dialog and snackbar pages: frame time while showing, focus order |
| H (wipe path), I (lifetime) | Framework features | Lock to sign-in screen time; recreation keeps state (native: a `ViewModel`); time to the first frame after recreation |
| J2 (signal writes) | Internal, no behaviour change | Proven by heap tests; the existing transition and spring comparisons of R-DX-7 cover what users see |
| D (the transport) | App work | Not a framework feature; its overhead against a direct `HttpsURLConnection` call in Kotlin (latency, peak memory for a 32 MiB reply) is measured once in the device proof (probe T4) |
| G (the screens) | App work | R-DX-7 item 2 asks for native versions of the app's sign-in and notes list "once those screens exist (milestone 2.5 onwards)"; decision 17 |

Release against release, on the test phone, as R-DX-7 decides; each framework part is done when its results file exists, or its comparison waits with the maintainer's agreement (decision 17). The twin has Home and List pages only today (`benchmarks/android-views/app/src/main/java/dev/framebind/nativetwin/pages/`: `HomePage.kt`, `ListPage.kt`, and `PendingPage.kt` for the pages not built), and no release baseline exists yet, so every twin page named above is new work of R-DX-7's. Rule 17 also asks for iOS: the iOS halves of these comparisons come with the iOS host (phase 5); nothing in 2.5 runs on iOS.

## 16. Proof

### 16.1 Unit and integration tests, per part

| Part | Tests (development machine) |
| --- | --- |
| A | §4.7: the convention's checks on fixture workspaces and manifests; both apps build (`scripts/build-android.sh` with and without `--app`) |
| B | §5.7 (Kotlin JVM tests in `:host`, Rust tests in `framebind-core`) |
| C | §6.7 (`framebind-core` with a fake wake; `framebind-android` host test of the coalesced wake; one Kotlin test) |
| D | §7.9 |
| E | §8.4 |
| F | §9.5 |
| G | §10.8 and §16.2 |
| H, I | Their specs' lists; §11.4, §12.4 |
| J | Each item's "Done when" in the roadmap |

### 16.2 The rejection cases (root `CLAUDE.md` §6)

Three harnesses, none in the app build:

- **L**, the session worker over `UreqTransport` against a local backend, run by `mobile/scripts/e2e-local.sh` (which today runs only `-p memento-core`, so it gains a second line, decision 4). `memento-app` gets a feature `e2e` **(proposed)** that turns on `memento-core`'s `loopback-http` and `http-ureq`, and its e2e test file has `required-features = ["e2e"]`, as `memento-core`'s own e2e tests do; so `cargo test --workspace` never turns those features on for the workspace's test build, and `memento-core`'s own `InsecureUrl` tests keep their meaning.
- **S**, `memento-core`'s own unit tests with its `ScriptedTransport` and `TestClock` (`api/mock.rs`, private to the core, so only for part F's changes).
- **M**, `memento-app`'s unit tests with a fake `Transport` of its own **(proposed)** and fixture notes from the core's vectors (`mobile/crates/memento-core/tests/vectors/`), since the core's mock is not public.

| Case | Harness | Expected |
| --- | --- | --- |
| Wrong password | L | `Unauthorized(InvalidCredentials)`, the "Email or password is wrong" stage, no retry, nothing kept |
| A password with a lone surrogate from the IME or a paste | Host test in `framebind-android` | The edit or paste is rejected whole; the buffer keeps its earlier text; no login hash is derived from a changed password |
| Wrong TOTP code, then the right one | L | `SecondFactorRejected`, then signed in, with no second prelogin |
| A second factor after 5 minutes | S (part F's clock), and M for the screen | `InvalidInput("second factor expired")`, back to sign-in |
| `RateLimited` at sign-in | M | The wait shown, no retry |
| Expired access token | L (the backend's short-TTL test setting, if `e2e-local.sh` has one; else S) | One refresh, the request retried once, the list shown |
| Revoked session (`logout-all` from another client) | L | `SessionEnded`, back to sign-in, the keys dropped |
| A reused refresh token outside the 30 s grace | L, and S | The family revoked: `SessionEnded`, keys dropped, no retry |
| A lost refresh answer | S (a scripted transport that drops the first answer) | Retried at once inside the window, the session kept (F) |
| A 3xx answer to an authorized request | M | An error; no second request carries the token |
| Approval rejected on the other device | L | `Rejected`, back to sign-in |
| `Forbidden(DeviceRevoked)` at the request | L (a device revoked on the server), and M | "This device can't be approved now"; the session ends |
| `Conflict(DeviceRequestPending)` | M | The same, with its reason |
| The 10 pending requests cap | L (ten pending requests made first), and M | The approval-specific message, not the sign-in one; the session ends |
| `Unknown` and `GrantExpired` | M | One re-request with the "code changed" notice; the second one goes to **Start**; never a loop |
| The request's 15-minute expiry | M (the fake answers `Unknown` after the deadline) | The same path as `Unknown` |
| A grant sealed with another key, or a signing key that does not match | M (the core's device vectors), and the core's existing tests | `Crypto(SigningKeyMismatch)` or `Crypto(Decrypt)`, the key wiped, the approval refused |
| A tampered note (one byte of the ciphertext changed in a fixture) | M | `NoteOpen::Undecryptable`, the placeholder shown |
| A note sealed for another account | M, and L (a second test account) | `NoteOpen::Undecryptable` |
| Sign-out during Argon2id | M (a fake that records requests; the derivation runs) | No login request is sent after the sign-out; no key is held after the derivation returns |
| Sign-out while `approval_status` is in flight, the answer being `Approved` | M (a fake that blocks until the token is cancelled, then would answer `Approved`) | `Network(Cancelled)` at once; the grant is never opened; no key held |
| Sign-out during `account_key_state` and during `list_notes` | M | The call ends `Cancelled` at once; the keys are dropped before the self-revoke or `logout` is sent; nothing else is sent |
| A login that completes after sign-out (L harness: the request was already sent) | L | The new session is revoked by the teardown and its tokens dropped |
| The command channel full | M | The command is dropped; the button stays disabled; nothing blocks |
| A note decrypted after the app went to the background, or after the note was closed | M | The stale generation is dropped and wiped, never shown |
| The lock: device locked at `onStop`, the timed alarm, the return check past the timeout | M (a fake clock and fake lock signals) | The session ends by §10.5 in each case; **Start** with its message |
| A worker panic | M (a fake that panics) | `Failed` delivered; no key held; **Start** |
| A UI-thread panic | Host test in `framebind-android` (I1a) | The fatal hook runs; `ended` set; the token cancelled; the failure screen requested |
| A page over 32 MiB | M (a fake transport answering `TooLarge` above a limit) | Halved until it fits; the list ends before a note that does not fit at 1 |
| `http://` base in an app build | S (the core's existing test) | Refused before any I/O (`InsecureUrl`) |
| `Debug` of every session type | M | Variant and lengths only |
| The merged manifest | A's convention tests | `allowBackup="false"`, data-extraction rules, the network config with no `debug-overrides` and no user CAs, `usesCleartextTraffic="false"`, `INTERNET` only (and `HIDE_OVERLAY_WINDOWS` if decision 16 (a)), one exported component |

The Kotlin half's own rejection cases (bad base, host, port, path, headers, method; cookie handler or cache set; the body cap; redirects; zero-filling on every path) are in §7.9. A user-installed CA is refused by the network security config, proven on the phone (step T9 below).

### 16.3 The device proof

Only when the maintainer says the phone is free; every input after the focus check (AGENTS.md rule 16).

**Probes first (plan task 1), on the test phone, with a throwaway build that signs in to nothing:** each item must hold before code relies on it; a probe that disagrees stops the plan there, and the design changes first.

| # | What must be true | What relies on it |
| --- | --- | --- |
| T1 | `disconnect()` from another thread ends a read blocked in `HttpsURLConnection` at once, and stops a POST body mid-write | Cancel, sign-out, lock (§7.4) |
| T2 | Whether `connectTimeout` bounds DNS and the TLS handshake, and whether `disconnect()` ends a DNS lookup (the watchdog's design holds either way); `"PATCH"` accepted; gzip undone transparently; a fixed-length POST is never re-sent by the platform after a connection failure | §7.4, §7.5 |
| T3 | `CLOCK_BOOTTIME` advances through deep sleep and `CLOCK_MONOTONIC` does not (`adb shell dumpsys deviceidle force-idle` with the screen off, then read both). **Required** | The lock (§10.6), §9.2 |
| T4 | A 1 MiB and a 32 MiB reply through the transport against a direct Kotlin call: latency and peak PSS | §7.1, §15.2, §17 |
| T5 | `KeyguardManager.isDeviceLocked()` is true at `onStop` when the screen locks with the app in front, on API 30 to 36 (the emulator for the versions the phone is not); else a screen-off receiver fires | Sign-out on lock (§10.6 ii) |
| T6 | The cached-app freezer stops a delayed handler in the background; an inexact alarm to an unexported receiver thaws the frozen app and runs the sign-out, on API 30 to 36 | The timed sign-out (§10.6 iii) |
| T7 | Source reading of the Android platform's `HttpURLConnection` implementation and its TLS layer: which buffers keep request and response bytes, and for how long | §7.7, §14.3 (recorded either way) |
| T8 | Whether the runtime's collector moves small `byte[]`s before they are zero-filled (source or documentation) | §7.7 (recorded either way) |
| T9 | A user-installed CA and an intercepting proxy: the app refuses the connection (`Network(Tls)`) | §7.6, §14.4 |
| T10 | `HIDE_OVERLAY_WINDOWS` is a normal permission and hides another app's overlay on API 31+; whether API 31+ blocks untrusted touches by itself | Decision 16, §14.4 |
| T11 | `CookieHandler.getDefault()` and `ResponseCache.getDefault()` are null in the app's process | §7.5 (the transport refuses to run otherwise) |
| T12 | An approved device may `DELETE /api/devices/<its own id>`, and what that leaves (against a local backend, not the phone) | Decision 1 (d), §10.5 |
| T13 | `profileable` and heap dumps: a release build without `<profileable android:shell="true">` allows no heap dump | Decision 18 |

**The exit, with the conditions of decisions 18 and 21:**

1. Both apps built from their own folders (§4.7); `git diff --stat` shows no edit to `framebind/scripts/` or `framebind/android/host/` for adding the first-party app.
2. The proof build: `release` type (not debuggable, not the `android-dev` profile, no `profileable`), built without `--allow-screenshots` so `FLAG_SECURE` is on, the API host the production one from the app's manifest (§7.8); signed with the debug key as the gallery's release is today (a signing choice, not a security one).
3. Cold start; the maintainer types his email, password and code by hand on the phone (never through `adb shell input text`, which keeps them in shell history and scrollback); compares the verification code character by character and approves on his other device; the notes list; one note opened. No `uiautomator dump`, `adb bugreport` or `screenrecord` during the session (`uiautomator` reads the accessibility tree, which `FLAG_SECURE` does not block). Times recorded per step (Argon2id included).
4. Background for 10 s and back: the list shows, the note was closed. The phone locked with the app in front, then unlocked: the sign-in screen. Background past the lock timeout (a shortened timeout in a test build signed in to the test account of decision 22) and back: the sign-in screen. Sign out: the sign-in screen at once.
5. At rest on the list for 10 s: no frame presented (`dumpsys SurfaceFlinger --latency` polls, the way `compare.sh` reads frames); PSS and GPU memory read after returning to the list (recorded, no budget yet for the app); the APK's size per phone recorded against 5 MB.
6. Sign out, then check on the website that the launch's device is revoked (decision 1 (d)) or remove it there.
7. The results file holds times and pass or fail only: no email, title, note text, verification code, device id or token; "titles matched" is the maintainer's yes or no.
8. With a **debug** build that has only ever signed in to the test account of decision 22: a session, then `adb shell run-as me.mementosite.app ls -R` of the app's data folder shows no file written by the app (goal 3; Keystore entries by review).
9. The gallery's budget check (AGENTS.md "Verify", item 11) unchanged.

No real credential, token or note goes into a fixture, a log, the results file, a script or the repository; the e2e tests use only local-backend test accounts.

## 17. Risks and open questions

| Risk or question | Effect | Handling |
| --- | --- | --- |
| The approval at every launch (decision 1, option a) | Each test run of the slice needs the maintainer's other device; each sign-in sends a new-device email and notification; approving becomes routine, which an attacker with the password can exploit (§14.4) | Only under decision 1's conditions (maintainer-only, self-revoke, start time in the name, one re-request); (b) before any wider build |
| The account's device list grows by one entry per launch (`User.devices` has no cap; a self-revoke marks the entry inactive but does not remove it) | The website's device list fills with old launches | Tidied on the website; 1d's sealed identity ends it |
| Pending requests left by launches that ended before approval | Ten in 15 minutes lock out approval for the account (`MAX_PENDING_PER_USER`); no route lets an unapproved device withdraw its request | The approval-specific message (§10.2.1); one re-request at most; wait 15 minutes |
| The login limiter (5 per 15 minutes per IP, the 2FA step counts) | The maintainer locked out for minutes while testing on the phone | Development of the worker runs against the local backend on the Mac; on the phone, debug builds use the test account (decision 22) and the device proof budgets its sign-ins |
| T5 or T6 fails (the keyguard check comes late; an alarm does not thaw a frozen app) | Keys stay in a frozen process until return | Decision 8 asked again with the residual risk stated in §14.4, or (a) |
| Argon2id's 64 MiB on the worker | A low-memory phone kills the app at sign-in (spec §10) | Measured in the device proof; `Crypto(OutOfMemory)` shown, not a crash |
| A 32 MiB reply crosses as several copies (the Kotlin buffer, the reply array, the Rust copy) | Peak memory near 100 MiB for one maximal page (inference) | The list asks for 100 notes and halves on `TooLarge`; T4 measures it |
| APK size: the framework alone is close to the 5 MB per-phone budget (D-TEST-09 records 4.84 MB for the framework's part of the gallery) and `memento-core` adds its crypto crates | Over budget | Measured in part A with the shell (memento-core linked) and recorded; any 1 MB growth flagged (spec §4.3) |
| `HttpsURLConnection` behaviour differs by maker | A cancel that does not end a read; a timeout that does not cover DNS | Probes T1, T2; Rust's 30 s deadline still unblocks the worker |
| The Java `String` copies of tokens and the HTTP stack's buffers | Token residue in the Java heap | Recorded (§14.3); not fixable over `HttpsURLConnection`; the alternative (rustls in the APK) was rejected for size (D-REUSE-04) |
| The process-scoped host (I2) changes "destroyed means signed out" | A session that outlives what the user sees | §12.3 question 3 |
| A widget that forgets its disabled state | Its handler runs while it looks disabled | D-A11Y-07 stays (decision 13, answered no); the opt-in activation enabled value (§8.2) gives widgets one place to do it, and the component contract's tests check each widget |
| Gating `frames=` out of release (O-M13) | `measure.sh release` and release baselines lose their source | §12.3 question 4 |
| Whether `disconnect()` ends a DNS lookup (T2) | A timed-out call's thread stays in DNS and the next call of the transport (concurrency 1) waits behind it | The watchdog answers the caller at 10 s regardless (§7.4); if T2 shows long stalls, the transport's concurrency is raised to 2 by the plan, with the reason |

## 18. Decisions for the maintainer

**Decided in this spec**, each with its reason in the section named: the parts and their order (§3); the gallery's Android module stays in place (§4.3; task N22 of the grade A plan moved it to `android/gallery` on 2026-11-24); the convention checks the merged manifest rather than writing activity attributes, and checks rather than generates the plugin list (§4.4); the transport's Rust half as a crate of its own (§4.2); the transport's message format, its strict decoding and its error mapping (§7.2); the transport's `concurrency = 1` (§7.1); per-plugin pools sized by `Plugin.concurrency`, core and maximum equal, an unbounded queue (§5.2, b); one shared control thread for cancels and listens (§5.2, ii); a cancel token per session rather than `cancel_all` (§5.4); the wake as a private flag of the plugin queue (§6.2); the `ui_channel` and `spawn` shapes (§6.3); the connect watchdog, the whole-request deadline on the Rust side and fixed-length streaming (§7.4); refusing to run when a cookie handler or response cache is set (§7.5); the base URL sent with each call and checked against one allowed host from one build value (§7.8); the session control, the order of a session's end and the worker's checks (§10.1, §10.5); the approval stage's single re-request and its messages (§10.2.1); note generations (§10.4); the classification of framework features and app work for the native comparison (§15.2), subject to decision 17; H and I as specs of their own before their plans (§11, §12).

**Decided by the maintainer:**

- **Decision 3 (answered 2026-11-17): yes.** The manifest is a Java properties file read by shared Gradle build logic; the build checks the manifest and the plugin list and generates no plugin list; the four metadata keys; the build-file edits of §4.5. **Row R7 (the end of 2026-11-17): the shared build logic is a real Gradle plugin in an included build inside the framework**, not a script applied by path with a `buildscript` classpath line.
- **Decision 4 (answered 2026-11-17): yes.** The first-party app has its own Gradle project and crates in `mobile/`, application id `me.mementosite.app`; the app's crates may carry the app's name, no framework file may.
- **Decision 5 (answered 2026-11-17): yes** (`INTERNET` and the network security config; part D's). Part A's shell requests no permission.
- **Decision 23 (answered 2026-11-17): yes** (`testFixtures` for plugin test support; part B's).
- **Decision 13 (answered 2026-11-17): no.** The core does not refuse taps on a disabled element; each widget handles it itself, for flexibility. D-A11Y-07 stays in force (§8.2).
- **Added to part E (2026-11-17):** an opt-in enabled value on an element's activation handler, as Jetpack Compose's `clickable(enabled = …)`; `Button::enabled` uses it; it does not set `Semantics::disabled` (§8.2; the name is proposed in the part E plan).

**The maintainer's.** On 2026-11-19 each point below carries its state: answered (1, 3, 4, 5, 7, 8, 12, 13, 18 to 21, 23, 25), replaced (16), decided when its part is planned (2, 6, 9 to 11, 14, 15, 22, 24), or waiting for the maintainer (17; listed in [`../status.md`](../status.md), "Waits for the maintainer"). Every point below changes cryptography or key handling, build or Gradle configuration, a permission, a dependency, `memento-core`, a recorded decision or order, or what the user sees. Numbers are kept from the first version; answered ones are marked in place. On 2026-12-06 decisions 10, 11, 14, 15, 22 and 24 were answered and decision 16's app half; each is marked in place.

1. **The device identity with keys in memory only** (key handling; §10.3). (a) A new device each launch, under conditions: sign in and approve on another device every launch, a new-device email and in-app notification each time, a device entry and an approved key row left on the server per launch, a pending request holding one of the account's 10 slots for 15 minutes when a launch ends before approval; and approving becomes a routine tap, which weakens the code comparison against someone who has the password (this widens the client spec's §7.3). (b) Seal the device id and identity with the Keystore now: approve once per install; pulls a part of milestone 1d's key storage forward, with its own design and approval. (c) Keep only the device id: fails at approval from the second launch. (d) (a), and the device revokes itself when the session ends (`DELETE /api/devices/<its own id>`, accepted for an approved device by the code as read; T12): old launches stop being approved devices with data-key access, though the device list still grows. **Recommended: (a) with (d)**, only for the maintainer's own 2.5 proof, with no build given to anyone else, the device named with its start time, one re-request at most, and the risk recorded; **(b) before any wider build.** Reason: it needs no key storage now and the conditions bound the routine-approval risk to one person who knows to compare the code; for anyone else the risk is not acceptable. With (b), the graph of §3.2 gains secure storage before G. **Answered 2026-11-19 by the maintainer: (b)**, the Keystore storage slice; its design is approved by him before any code ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)). With (b), the graph of §3.2 gains secure storage before G. **What stays open (2026-12-06):** the server serves a device's grant only while `grantExpiresAt > now`, that is for 15 minutes after an approval (`deviceAuthorization.routes.ts`, `grantIsCurrent`; `ApprovalStatus::Approved` in `memento-core`), so sealing the device id and identity alone does not give one approval per install: a launch more than 15 minutes after the approval, with the account key in memory only, gets `GrantExpired` and asks for a new approval. [Plan G](../../../mobile/docs/plans/2026-12-06-m25-g-app-slice.md)'s question G1 asks what the phone keeps between launches: (a) seal the identity and the account key with the seized-phone design's piece 1 and keep them at sign-out, as the website does; (b) seal the identity only; (c) keep nothing. The maintainer answered the other six questions of plan G on 2026-12-06 and left G1 open: it comes back to him with the seized-phone design's details ([seized-phone design](2026-11-22-seized-phone-design.md) §5). G7, answered 2026-12-06 (a): the device name sent to the server is a fixed "Memento for Android", without the phone model.
2. **Scope moves of decided items** (the roadmap's decided order). (a) R-CORE-4, the overlay layer, moves to the start of P3: the slice shows no menus or sheets, and P3's widgets are its users. (b) R-CORE-6's refresh-rate input moves to phase 3 with R-CORE-1, on which it depends. (c) Keep both in 2.5 as written. **Recommended: (a) and (b)**: neither is needed by the exit, (b) follows from the move of R-CORE-1 already decided, and (a) puts the overlay layer next to the widgets that need it. **Not answered (2026-11-19). Decided when part J is planned:** R-CORE-4 and R-CORE-6 are part J's items (§13), and part J has no plan.
3. **The manifest, the plugin metadata and the Gradle convention** (build configuration; §4.3 to §4.5). Format: (a) Java properties, no dependency; (b) TOML, a new build dependency; (c) JSON, no comments. The R-PKG-9 metadata keys `kind`, `channel`, `sensitive`, `max-message` (R-PKG-9 is only proposed; taking its keys fixes their shape). Convention: (a) a shared script plugin, no dependency; (b) an included `build-logic` with `kotlin-dsl`. The convention checks the merged manifest and the plugin list (it does not write them), generates the metadata constants for each plugin's Kotlin test, and reads `cargo metadata` with Gradle's own JSON reader or, if a script plugin cannot see it, a small check binary in `framebind/`. The edits to `scripts/build-android.sh`, `android/gallery/build.gradle.kts` and the gallery's allowlist (folded into its manifest). **Recommended: properties, the four keys, a script plugin, checks not generation**, because none needs a dependency and each can become the published form later; the edits are those of §4.5. **Answered 2026-11-17 by the maintainer ("yes to all", `.superpowers/sdd/milestone-2-5-decisions.md`):** properties, the four keys, checks not generation. The convention's form was settled separately on 2026-11-17 (the part A plan's row R7): the maintainer chose a real Gradle plugin in an included build in place of the shared script, built as the Java plugin `dev.framebind.app` in `android/build-logic`.
4. **The first-party app's project in `mobile/`** (build configuration, names; §4.2, §4.5). A new standalone Gradle project built with the framework's wrapper, application id `me.mementosite.app`, crates `memento-app`, `memento-app-transport` and `memento-app-android`, the `mobile/Cargo.toml` patch and profile, the `mobile/deny.toml` entries, a second line in `mobile/scripts/e2e-local.sh` and a `memento-app` feature `e2e`, the root `.gitignore`, JUnit 4 for the app module's tests, the app manifest's `allowBackup="false"` and data-extraction rules, `BuildConfig.API_HOST`, and `:host` included from the app's root with its build directory kept inside the app's folder (or, instead, an `includeBuild` of `framebind/android`, which needs a `group` on `:host`). A person building the app runs one command from `mobile/app`. **Recommended: as in §4.2 and §4.5**, because it follows the twin's precedent for the wrapper, keeps every app name out of `framebind/` and edits no framework build file; confirm that the app's crates may carry the app's name (AGENTS.md rule 10's last sentence). **Answered 2026-11-17 by the maintainer ("yes use me.mementosite.app", then "yes to all", `.superpowers/sdd/milestone-2-5-decisions.md`):** the application id `me.mementosite.app`, and the app in `mobile/` with its own Gradle project. Part A task 5 built the crates `memento-app` and `memento-app-android`.
5. **`INTERNET`, the network security config, and the new data flow** (a permission, network configuration; §7.6). The app may reach the network, only over HTTPS, only to the API's host, trusting only system CAs, in debug builds too. **Recommended: yes, as in §7.6**, because the slice cannot work without it and `INTERNET` is in the client spec's v1 set. **Answered 2026-11-17 by the maintainer ("yes to all", `.superpowers/sdd/milestone-2-5-decisions.md`):** `INTERNET`, HTTPS only, system CAs only. **Network-trust points answered 2026-12-06 (plan D, D1 to D8; every recommendation accepted):** D2, the network security config refuses cleartext, trusts system CAs only and has no `domain-config` and no `debug-overrides`, so debug builds trust no user CA; D3, one allowed host from `app.env.API_HOST`, sent with every call and checked in Kotlin (§7.8 (a)); D4, a release build fails if its host is not `api.mementosite.me`, checked in the app's build file; D5, no certificate pinning in 2.5; D6, a test-fixtures dependency and a task that copies the shared test vectors; D7, probe T9 with an intercepting proxy and a user CA on the phone, the maintainer naming the tool when the probe runs; D8, the config file is checked in an app unit test now, and a framework build rule for every app that requests `INTERNET` belongs to the seized-phone design's piece 4.
6. **When the process-scoped host (I2) is built** (a decided order; §12). (a) In 2.5, after the exit proof, so 2.5 ends with it. (b) In 2.5, before the slice, so the slice is built on it. (c) Moved to before milestone 1d. What a user sees: with I2, changing the phone's language no longer signs the user out. **Recommended: (a)**: the exit does not need it, and its spec settles question 3 of §12.3 (`isFinishing` ends the session) with the slice in hand. **Not answered (2026-11-19). Decided when part I is planned:** part I's own spec comes first (§12), and it sets when I2 is built; part I has no spec or plan.
7. **Where keys live in 2.5** (key handling; §10.1). (a) Only on the session worker thread; the UI holds a session control (an "ended" flag and a cancel token, neither a key). (b) In the UI thread's app state. For the person using the app: no difference. For someone building it: with (a), a view handler can never read a token or a key, and every request goes through the worker. **Recommended: (a)**, because the UI thread runs view code, handlers and accessibility, and the worker runs nothing but the client. **Answered 2026-11-19 by the maintainer: (a)**, as recommended ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)).
8. **The lock in 2.5** (key handling; §10.6), in what the person using the app sees. (a) Signed out whenever the app leaves the screen: a full sign-in and approval after every app switch. (b) Signed out when the phone locks, or after 5 minutes away, whichever is first; decrypted text gone as soon as the app leaves the screen; the list still there after a short switch. (c) Checked only on return: never asked again while the process lives, keys kept in a frozen process for hours (does not meet root `CLAUDE.md` §9). **Recommended: (b)**, with the sign-out on device lock (probe T5) and the timed sign-out by alarm (probe T6); if both probes fail, (a). Reason: it meets the rule that keys are cleared on lock and timeout, and a short switch does not cost a sign-in plus an approval. **Answered 2026-11-19 by the maintainer: (c)**, against the recommendation of (b) ("8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-22](../decisions.md#d-scope-22)): the session is checked only on return and is not ended by time or by the phone locking while the process lives. It is the choice for the 2.5 slice. It differs from the root `CLAUDE.md` §9 and §10 (Mobile); the framework wipes decrypted text from its caches on background regardless (part S, G1). **Confirmed 2026-11-21 by the maintainer:** (c) stays for the app; the app does not make the user sign in again by time or when the phone locks, the root `CLAUDE.md` §9 timeout rule is the website's, in his words, and the mobile app follows this decision. **Refined 2026-12-06 (plan G, G2: (a)):** nothing is time-based. The session lives while the process lives and nothing is checked on return; an open note closes when the app goes to the background.
9. **Retry a refresh whose answer was lost** (`memento-core`; §9.1). (a) Once, at once, within 20 s of the first send. (b) Ask for a longer grace on the server (a backend change, not in 2.5). (c) No change. What a user sees: with (c), a dropped answer on a weak network signs them out. **Recommended: (a)**, because it needs no backend change and stays inside the server's 30 s grace. **Answered 2026-11-21: (a).** The maintainer: a refresh that fails once does not have to fail the second time. The backend confirms it (`AuthenticationManager.ts`, `REFRESH_REUSE_GRACE_MS` = 30 s): the same refresh token sent again within 30 s of its first use gets a fresh pair; after 30 s it is treated as theft and the device's tokens are revoked; a server error (503) never signs a client out. So: no answer or a dropped connection, try again within the grace; a 503, keep the session and try later; a 401, sign out. Built with part F.
10. **A boot-time clock** (`memento-core` and a `framebind-android` addition; §9.2). (a) `Clock` public with `with_clock`, `framebind_android::boot_time()` from `ndk-sys`, and the clock passed from `memento-app-android` into the root view. (b) The same, with the clock in `Env` for every app. (c) No change (one wasted request after a sleep; a second-factor window that can run long; and no clock for the lock). **Recommended: (a)**, because the lock needs the clock, and it adds one small framework function and no dependency. **Answered 2026-12-06: (a)**, as recommended (plan F, F1): `Clock` public and `Duration`-based, `ApiClient::with_clock` public, `framebind_android::boot_time()` over `CLOCK_BOOTTIME`, and the clock passed from `memento-app-android`. With decision 8 (c) the lock does not need the clock; what it serves is the access token's expiry, the 5-minute second-factor window and the 20 s window of the refresh retry. **Built 2026-12-11 (part F, not committed; §9, "As built"):** `Clock`, `ApiClient::with_clock` and `ApiClient::resume_with_clock` public, each client reading its clock through a private `NeverBack`, and `framebind_android::boot_time()`; `BootClock` and passing the clock from `memento-app-android` are part G's, and probe T3 is not run.
11. **Two small `memento-core` API changes** (§9.3, §9.4): a manual `Debug` for `SignedInUser` without the email, and `NetworkError::Cancelled`. No visible difference. **Recommended: both.** **Answered 2026-12-06: both**, as recommended (plan F, F2). The `Debug` half is built on 2026-11-19 by the open-items sweep (O-160): `SignedInUser`'s `Debug` prints the lengths of the id and the email; `NetworkError::Cancelled` is built on 2026-12-11 (part F task 2, not committed; §9, "As built"): it marks a request the app stopped, is never retried, and `fresh_access` never falls back to the old token on it. Plan F's task 1 first moves the inline tests of `client.rs`, `auth.rs` and `error.rs`, `refresh` and `send_refresh`, and the error-body reader to files of their own, as pure moves (F3, answered 2026-12-06: (a)).
12. **The clipboard clear in the background (O-I6)** (a decided item). (a) Move it to milestone 3, where copying a vault value is the case that matters; in 2.5 the password and code fields refuse copy (part E's `allow_copy`), so no secret reaches the clipboard. (b) Design it in H now. What a user sees: with (a), the password and code fields offer no Copy. **Recommended: (a)**, because with copy refused nothing is left exposed, and the mechanism needs device probes and a security-page entry. **Answered 2026-11-19 through part S:** the maintainer approved gaps G1 to G13 ("implemet and fix G1 to 13", `.superpowers/sdd/milestone-2-5-decisions.md`), and G4 is the clipboard clear in the background, so the answer is (b), designed now, in part S rather than H ([security spec](2026-11-19-security-hardening.md) §4 and §8; its question 2 was accepted by the controller under that approval). **Answered by the part S plan (task 12, built 2026-12-05; [D-SEC-13](../decisions.md#d-sec-13)):** a blind clear when the clipboard cannot be read, an inexact alarm to a non-exported receiver in `:host`'s manifest, and no copy of a revealed secret below API 33.
13. **The core refuses taps on a disabled element.** **Answered by the maintainer on 2026-11-17: no** (each widget handles it; D-A11Y-07 stays). Part E adds an opt-in enabled value on an element's activation handler instead (§8.2).
14. **What the notes list shows** (what the user sees; §10.4). (a) Plaintext titles and dates only; nothing decrypted on screen. (b) The same, and a tapped note opens read-only with its text decrypted, as plain text without formatting. (c) Titles decrypted from each note's envelope. **Recommended: (b)**, because it proves the whole key chain on the phone (the account key from the approval opens a real note) and gives part H's wipe path the plaintext it exists for; (c) decrypts every visible note for titles the server already has in plaintext. **Answered 2026-12-06: (b)** (plan G, G3): plaintext titles and dates, and one tapped note opened read-only as plain text.
15. **How many notes** (what the user sees; §10.4). (a) The newest 100, with the list's own refresh. (b) Every note, read with the delta query from the start, then sorted. **Recommended: (a)**: bounded memory and time on a phone network, no `memento-core` change; the full list arrives with 1d's store. **Answered 2026-12-06: (a)** (plan G, G4): the newest 100, halved when the server's answer is too large (`Network(TooLarge)`), with the list's own refresh.
16. **Overlay protection (O-M11)** (a permission outside the approved v1 set; §11.2). (a) `Window.setHideOverlayWindows(true)` on API 31+ with the `HIDE_OVERLAY_WINDOWS` permission, and `filterTouchesWhenObscured` on API 30, on every screen of the first-party app, as an opt-in of `HostActivity`; this **amends the client spec's §7.2**, which says "Permissions: `INTERNET`, `USE_BIOMETRIC`. Nothing else in v1", and the permission goes into the app's manifest file. (b) `filterTouchesWhenObscured` everywhere, no permission: a screen-dimmer or chat bubble makes the app ignore touches. (c) None in 2.5. What a user sees: with (a), other apps' floating windows disappear while the app is in front. On API 30, no option defends against an overlay that repaints the verification code (no tap is involved). **Recommended: (a)**, because hiding overlays removes the code-repainting attack where the platform allows it, without refusing the user's touches; the framework's default stays off so the gallery needs no permission. **Replaced 2026-11-19 through part S:** with G1 to G13 approved, G7 drops fully obscured touches in the Rust host by default (`AppConfig::accept_obscured_touches` turns it off) and hides overlays on API 31+ when the app declares `HIDE_OVERLAY_WINDOWS` ([security spec](2026-11-19-security-hardening.md) §10, its question 5 accepted by the controller under that approval). Option (a)'s view filter does not reach the activity's touches (security spec §18). Whether the first-party app declares the permission, which amends the client spec's §7.2, is decided when part G is planned. **Answered by the part S plan (task 13, built 2026-12-05; [D-SEC-15](../decisions.md#d-sec-15)):** the Rust host drops fully obscured touches, `AppConfig::accept_obscured_touches` is the opt-out, `HostActivity` hides overlays on API 31+ when the app holds the permission, and the gallery declares it. **Answered 2026-12-06 (plan G, G6): the first-party app declares `HIDE_OVERLAY_WINDOWS`.** This amends the client spec's §7.2 permission list, which now names the permission with the date and the reason ([`2026-11-09-rust-native-clients-design.md`](2026-11-09-rust-native-clients-design.md) §7.2).
17. **The native comparison in 2.5** (rule 17, R-DX-7 item 2; §15.2). (a) The framework parts' comparisons in 2.5, and native versions of the sign-in and notes list with fixed data before milestone 3. (b) All of it in 2.5. (c) The framework parts' comparisons wait for R-DX-7 part one's release baselines and for the twin pages they need (the twin has Home and List only today). **Recommended: (c) for the framework parts, then (a) for the app's screens**, because the twin pages B, C and E would be compared on do not exist yet, and the app's screens must settle before their native twin is worth building. **Not answered (2026-11-19). Waits for the maintainer:** listed in [`../status.md`](../status.md), "Waits for the maintainer". It belongs to no single part: the native comparisons of parts B, C and E (each plan's last task) wait for it and for R-DX-7's release baselines. Related and answered: part K's Q5, one native twin screen for the composed pieces (2026-11-18).
18. **The build type of the real sign-in** (key handling; §14.3). (a) A non-debuggable build: `release` type, no `profileable`, not the `android-dev` profile, `FLAG_SECURE` on (debug-signed as the gallery's release is today: a signing choice, not a security one). (b) A debug build. What changes: with (b), a computer with USB debugging can read the session's keys from the phone. **Recommended: (a).** **Answered 2026-11-19 by the maintainer: (a)**, as recommended ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)). The debug signing key stays for his own builds; the real key is made before any build goes to another person.
19. **A host poisoned by a panic keeps no keys (O-I3)** (key handling; §12.2). (a) A UI-thread panic ends the session (the fatal hook sets `ended` and cancels the token), wipes and shows a failure screen; a worker panic ends the session through `Failed`. Built in I1a, on the exit's path. (b) The host goes on with its keys. **Recommended: (a)**: state after a panic is not trusted, and in 2.5 a sign-in is the only cost. **Answered 2026-11-19 by the maintainer: (a)**: a panic with the process alive ends the session and wipes; and nothing depends on cleanup code running, since the OS can end the process at any time ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)).
20. **The one-time code field** (secret handling; §10.2). (a) A `secret_field` over a secret buffer: the code shows as dots unless the eye is tapped; the eye reads "Show code" (part E's `reveal_label`; without it, it would read "Show password"); the keyboard is the secret field's text keyboard, since backup codes have letters; the keyboard learns nothing; copy refused; the buffer is wiped. (b) A plain text field with suggestions off: the code shows as typed, the buffer is cleared but not wiped, and accessibility reads it. **Recommended: (a)**, because the framework's own definition counts an OTP or recovery code as a secret (`TextStyle::sensitive`'s doc), and the one-secret rule then covers it everywhere. **Answered 2026-11-19 by the maintainer: (a)**, as recommended ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)).
21. **The account and backend of the real sign-in** (a data flow; §16.3). (a) The maintainer's own account on the production backend, as "real notes" requires, under conditions: the release build of decision 18; credentials typed by hand on the phone; no `uiautomator`, bug report or screen recording during the session; a results file with times and pass or fail only; the device revoked afterwards. (b) A test account on production with copies of a few notes. **Recommended: (a)**, because the milestone's proof is the maintainer's own notes, and the conditions keep them off every tool and file. **Answered 2026-11-19 by the maintainer: (a)**, as recommended ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)).
22. **Sessions on the phone with debuggable builds** (development and the `run-as` check; §2.1, §16.3). The local backend is plain `http://` on the development machine, which the app's network rules refuse, so a debug build on the phone can reach only production. (a) A dedicated test account on production with throwaway notes, used by every debuggable build on the phone; never the maintainer's own account. (b) Another reachable backend (a staging host with a public certificate): a new service to run and approve. **Recommended: (a)**, because it needs no new service and keeps the real account out of every debuggable process. **Answered 2026-12-06: (a)** (plan G, G5): a test account on production with throwaway notes, used by every debuggable build on the phone, never the maintainer's own account.
23. **Test support for a plugin's Kotlin half (R-PKG-5)** (build configuration; §5.5). (a) A `testFixtures` source set of `:host` (an Android library's test fixtures; to verify for AGP 9.5.1). (b) A separate test artifact (a Gradle module next to `:host`). A factory in `:host`'s main source is excluded, because any plugin in a release build could then fabricate calls. **Recommended: (a)**: no new module, and it reaches only test source sets. **Answered 2026-11-17 by the maintainer ("yes to all", `.superpowers/sdd/milestone-2-5-decisions.md`):** (a), a `testFixtures` source set of `:host`, built in part B task 7.
24. **The transport channel's limit** (changes a recorded number; §7.1). (a) 32 MiB + 64 KiB, the body cap plus framing, recorded in CD §5.3, D-REUSE-04 and R-APP-1 as amended. (b) Exactly 32 MiB, with the body cap lowered by the framing. **Recommended: (a)**: it keeps the `Transport` contract's 32 MiB body cap unchanged, which every client shares. **Answered 2026-12-06: (a)** (plan D, D1): the limit is 33,619,968 bytes. Part D task 10 amends the recorded "32 MiB" in CD §5.3, D-REUSE-04 and R-APP-1.
25. **Two deviations from the `Transport` contract** (§2.1 item 5, §7.7). The contract asks that no network inspector see bodies and that nothing be kept unwiped; over `HttpsURLConnection`, a debuggable build's traffic may be visible to Android Studio's inspector, and the platform's HTTP buffers and Java strings cannot be wiped. (a) Accept both as recorded deviations, the first met by never using the real account on a debuggable build (decision 22). (b) rustls in the APK, which D-REUSE-04 rejected for size (+1.5 MiB). **Recommended: (a).** **Answered 2026-11-19 by the maintainer: (a)**, as recommended ("yes to all, go with recommended, 8 is c", `.superpowers/sdd/milestone-2-5-decisions.md`; [D-SCOPE-21](../decisions.md#d-scope-21)).

## 19. Where the documents disagree, with each other or with the code

| What | Says | Code, or the other document | This design follows |
| --- | --- | --- | --- |
| §4.4's convention (part A) | "A shared script plugin": `framebind/android/framebind-app.gradle.kts`, applied with `apply(from = ...)` | A script applied by path cannot see AGP's types (probe 1); the maintainer chose a real plugin in an included build (2026-11-17) | The Java plugin `dev.framebind.app` in `android/build-logic` (plan departure 14; the other settled points are 4, 5, 13, 15 to 18) |
| §4.4 item 1's network rule | The merged manifest references the network security config with `usesCleartextTraffic="false"` for every app | The gallery has neither, and the config is part D's | With `INTERNET` both are required; without it `usesCleartextTraffic` must not be `true` (departure 1) |
| §4.4 item 4's comparison | Each plugin's own unit test compares its values with generated constants | The constants are generated into the app's unit-test sources, which a plugin's own module cannot see | A generated test reads the constants every plugin class declares in its companion, so no class is skipped (departure 2, then the decision of 2026-12-06) |
| §4.7's `git diff --stat` | Shows nothing under `framebind/` for the shell's commit | No commit is made during the work, and `git diff --stat` does not list untracked files | Checksums of `framebind/scripts/` and `framebind/android/host/` before and after (departure 3) |
| §17's size "with `memento-core` linked" | The shell is measured with `memento-core` linked | A shell that calls nothing in it has it removed by the linker | The size is the framework and an empty app; `memento-core`'s share is measured once code calls it (departure 6) |
| §4.3's sample `app.rust.workspace = ../..` | Relative to the manifest, for `mobile/app/framebind-app.properties` | From `mobile/app/` that is the repository root, which has no `Cargo.toml` | `..` (departure 13) |
| The wake for core threads | Backlog O-I7: "a designed channel from core threads to the UI thread (`JavaVM` attach and a wake)" | D-PLUGIN-04 (in force): "Rust never attaches a thread to the Java VM" | D-PLUGIN-04 (§6.2) |
| F-M11 | Backlog: "A revealed secret stays revealed after focus leaves and across background/foreground" | `field.rs` re-masks on a press outside, on focus loss and on background (`secret_field`'s docs and its three effects) | The code: only the lock trigger is left (§3.3) |
| O-I4's `density` | Backlog O-I4 asks to decide on `density`, `locale` and `layoutDirection` in `configChanges` | The gallery's manifest lists `density` already; D-ANDROID-04 records display size as covered | The code: only `locale` and `layoutDirection` are open |
| R-CORE-6 and R-CORE-1 | Roadmap: R-CORE-6 in phase 1, "Depends on: R-CORE-1 for the refresh-rate input" | R-CORE-1 moved to phase 3 (D-ANIM-05) | Decision 2 |
| The transport's limit | CD §5.3, D-REUSE-04, R-APP-1: "a 32 MiB limit" | The `Transport` contract caps the body at 32 MiB; a reply carries more than the body | The cap plus framing (§7.1), for the maintainer (decision 24) |
| Halving the page limit | M1c's "Parked": "M1d must shrink the page `limit`" | 2.5 lists real notes first | G does it (§10.4) |
| The login hash cost | Root `CLAUDE.md` §7: "Argon2id at 64 MiB, t = 3, p = 1" | `memento-core` accepts `t` from 3 to 4 (`AUTH_KDF_T`), as the client spec §6.1 does | The code (the server's parameters within the clients' limits); not a conflict in effect, since the server sends `t = 3` (protocol §1.2) |
| The notes list title | Protocol §4.1: "clients send the real title (≤200 code points) or `\"Untitled\"`" | The website sends `serverTitle`, else the title, else `Untitled` (`useNotes.ts`) | Both agree that the plaintext label is the real title |
| O-M13 against measuring | Backlog: "Release still logs frame statistics … Gate both" | `measure.sh` reads the `frames=` line, in release builds too, and R-DX-7 needs release baselines | I's spec decides (§12.3 question 4) |
| The client spec's device id | Spec §6.1 and protocol §10 item 12: "Device id `android-<uuid v4>`, kept for the life of the install" | With keys in memory only, an identity cannot be kept, and the backend refuses a new identity for an approved id | Decision 1 |
| The convention plugin | D-PLUGIN-09: "Gradle convention plugins read it" | A precompiled convention plugin needs `kotlin-dsl`, a build dependency | A script plugin now (decision 3) |
| Native versions of the app's screens | The twin spec §1.4 lists "a native twin of the first-party app's screens" as a non-goal ("they do not exist yet") | R-DX-7 item 2 and D-TEST-09 ask for native versions of the sign-in and notes list "once those screens exist (milestone 2.5 onwards)" | Decision 17 |
| R-CORE-8's dependency | Roadmap R-CORE-8: "Depends on: R-CORE-7 (the lock path runs through the host)" | The 2.5 lock runs through the app (`App::set_foreground`, the app's lock check, H's `App::wipe_sensitive`), with no host change; what the exit needs from R-CORE-7 is the panic handling | H does not wait for I2; I1a (O-I3's panic half) comes before G (§3.2) |
| The approved v1 permission set | Client spec §7.2: "Permissions: `INTERNET`, `USE_BIOMETRIC`. Nothing else in v1" | Decision 16 (a) adds `HIDE_OVERLAY_WINDOWS` | The client spec is amended if the maintainer chooses (a) (decision 16) |
| Who the device approval defends against | Client spec §7.3 lists no attacker who holds the account's password | Decision 1 (a) makes approval routine, which matters only against that attacker | §14.4 adds the row (decision 1) |
| R-CORE-9's quick wins | Roadmap §5 phase 1: the form gaps "and its other quick wins" proposed for 2.5 | Roadmap R-CORE-9: "the form gaps are proposed for milestone 2.5, the rest beside P3" | The entry: the rest in P3 (§3.3) |
| The extension precedent | This spec's first version called a new device per launch "what the extension already does" | The extension normally keeps a sealed identity; only after losing it does it register as a new device (`browser-extension/lib/device.ts`) | Stated as the extension's failure path (§10.3) |
| Part B: the pools' timeout | §5.2: every pool's core threads time out (`allowCoreThreadTimeOut(true)`) | `PluginExecutors.newPool`: a pool of `concurrency` 1 keeps its thread, so no later call overtakes a queued one (one parked thread per background plugin that has taken a call) | The code (§5, "As built") |
| Part B: `PluginHost.schedule` | §5.2: proposed, its return and thread not given | `fun schedule(delayMs: Long, block: () -> Unit): Future<*>`, on `plugin-control` for every plugin (departure 9 of the part B plan) | The code (§5, "As built") |
| Part B: where the blocking code lives | §5.4 and §15.1 rule 18: `call_blocking` moves to `plugin/blocking.rs` | The front end in `plugin/blocking.rs`, `call_blocking` and the token's walk in `plugin/bridge/blocking.rs` (departure 1) | The code (§5, "As built") |
| Part B: who sends the `Cancel` | §5.4: `cancel` sends `Outgoing::Cancel` for each call | Each woken caller sends its own, after its `Call` (departure 2) | The code (§5, "As built") |
| Part B: whether `cancel` blocks | §5.4: `cancel` never blocks | It may wait for one native send of a `Call` of its token in progress (departure 3) | The code (§5, "As built") |
| Part B: several bridges | §5.4: not covered | A token serves one bridge until it is closed or gone; a call on another live bridge fails `Cancelled` in release builds and panics in debug builds (departure 4) | The code (§5, "As built") |
| Part B: the first Kotlin move | §5.6: the executor and control code moves into `PluginExecutors.kt` first | Nothing to move as a pure move; `RustPluginQueue.kt` was moved out, `PluginExecutors.kt` written new (departure 11) | The code (§5, "As built") |
| Part C: when the wake is returned | §6.2: "returned before the queue is read and the flag cleared then" | Returned after the queued messages; only returning it clears the flag (plan decision 2) | The code (§6, "As built") |
| Part C: Kotlin | §6.2 and §15.1: "the Kotlin bridge itself is not changed", "C changes no Kotlin source" | No Kotlin code changed; one comment line in `PluginBridge.kt` and `RustBridge.kt`'s KDoc name kind 4 (plan decision 4) | The code (§6, "As built") |
| Part C: `on_value`'s scope | §6.3: "inside the current scope (as a plugin reply's callback does)" | A scope below `lasting_owner()`, and a call scope per run (plan decision 5) | The code (§6, "As built") |
| Part C: when `spawn` returns false, and a panic in `work` | §6.3: false "when `SPAWN_QUEUE_CAPACITY` jobs already wait"; §6.4 says nothing of a panic in `work` | False whenever nothing was queued; a panic in `work` is re-raised by the delivery, except in three cases where it is dropped with its result (plan decision 12) | The code (§6, "As built"; D-PLUGIN-13) |
| Part C: `lib.rs`'s doc comments | §6.3: the doc comments to update are "not `lib.rs`" | `lib.rs`'s two are reworded in place too (plan decision 16) | The code (§6, "As built") |
| Part C: where `App`'s field lives | §6.3 and §6.6: "`App`'s new field and calls go into `app/plugins.rs`" | The field, its creation and one `Drop` line stay in `app.rs` (plan decisions 11, 15) | The code (§6, "As built") |
| Part C: `plugin_native.rs` | §6.6 and §15.1: "`plugin_native.rs` (537): `encode` to a submodule (C)" | No move in C; part B's task 1b took the file off the baseline (plan decision 3) | The code (§6, "As built") |
| Part C: `Host::new` | §6.6: "`Host::new`'s one new line" | Two lines and one changed (`let mut app`) (plan decision 17) | The code (§6, "As built") |
| Part C: a frame after a value | §6.4: "a frame follows only if `on_value` changed what is drawn" | A delivery that ran a callback asks for a frame; `App::frame` draws only a change | The code (§6, "As built") |
| Part C: `Host::next_deadline_ns` | §6.1: asks for "now" while `App::plugin_work_pending` is true | Only while a surface draws | The code (§6, "As built") |
| R-PKG-2's prerequisites | Roadmap: R-PKG-2 depends only on the build-file approval | Its consistency check reads R-PKG-9's metadata, which is not built; the transport's Kotlin tests need R-PKG-5, not built | A takes R-PKG-9's metadata; B takes R-PKG-5 |

## 20. Sources

Checked on 2026-11-17, in the working tree (which holds other sessions' uncommitted work; read as the current state).

- Framework code: `crates/framebind-core/src/plugin/` (`bridge.rs`, `channel.rs`, `codec.rs`, `payload.rs`), `crates/framebind-core/src/app.rs`, `app/host_settings.rs`, `view.rs`, `reactive/signal.rs`, `text_input.rs`, `text_input/key_command.rs`; `crates/framebind-text/src/layout.rs`, `wrap.rs`, `edit.rs`; `crates/framebind-widgets/src/button.rs`, `icon_button.rs`, `field.rs`, `navigator.rs`, `text.rs`, `theme.rs`; `crates/framebind-android/src/lib.rs`, `host.rs`, `app_config.rs`, `plugin_native.rs`, `Cargo.toml`; `android/host/src/main/java/dev/framebind/host/HostActivity.kt`, `RustBridge.kt`, `Clipboard.kt`, `plugin/Plugin.kt`, `PluginBridge.kt`, `PluginCall.kt`, `PluginHost.kt`; `android/settings.gradle.kts`, `android/build.gradle.kts`, `android/gallery/build.gradle.kts`, `android/gallery/src/main/AndroidManifest.xml`, `android/gallery/permissions.allowlist`, `android/host/build.gradle.kts`; `scripts/build-android.sh`, `scripts/size-baseline.txt`, `scripts/check-size.sh`.
- App code: `mobile/Cargo.toml`, `mobile/crates/memento-core/Cargo.toml`, `src/lib.rs`, `src/api/mod.rs`, `transport.rs`, `client.rs`, `session.rs`, `auth.rs`, `devices.rs`, `items.rs`, `records.rs`, `config.rs`, `error.rs`, `src/items/note.rs`, `src/crypto/login.rs`, `src/crypto/error.rs`.
- Backend and other clients: `backend/src/modules/identity/devices/deviceAuthorization.routes.ts` (the request route), `backend/src/modules/identity/auth/auth.routes.ts` (`/logout`), `browser-extension/lib/device.ts`, `website/src/features/notes/hooks/useNotes.ts`.
- Crates in the registry: `ndk` 0.9.0 (`looper.rs`), `ndk-sys` 0.6.0 (`clock_gettime`, `CLOCK_BOOTTIME`).
- Documents: [`../roadmap.md`](../roadmap.md), [`../decisions.md`](../decisions.md), [`../status.md`](../status.md), [`../architecture.md`](../architecture.md), [`../host-contract.md`](../host-contract.md), [`../component-contract.md`](../component-contract.md), [`../guides/writing-a-plugin.md`](../guides/writing-a-plugin.md), [`../guides/building-an-app.md`](../guides/building-an-app.md), [`../guides/extending.md`](../guides/extending.md), [`../plans/2026-11-11-mobile-review-backlog.md`](../plans/2026-11-11-mobile-review-backlog.md), [`2026-11-09-rust-native-clients-design.md`](2026-11-09-rust-native-clients-design.md), [`2026-11-13-components-plugins-design.md`](2026-11-13-components-plugins-design.md), [`2026-11-13-components-plugins-future.md`](2026-11-13-components-plugins-future.md), [`2026-11-16-native-twin-benchmarks.md`](2026-11-16-native-twin-benchmarks.md), [`2026-11-16-platform-fling.md`](2026-11-16-platform-fling.md) (the form), [`../../../mobile/docs/specs/2026-11-09-rust-core-api-protocol.md`](../../../mobile/docs/specs/2026-11-09-rust-core-api-protocol.md), [`../../../mobile/docs/plans/2026-11-10-m1c-core-api-client.md`](../../../mobile/docs/plans/2026-11-10-m1c-core-api-client.md).
