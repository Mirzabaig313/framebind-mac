# Apple accessibility: the app's tree in UIKit's accessibility (implementation plan)

**Status:** written on 2026-12-08 from the design, revised after review 1 and its re-review, then rewritten the same day for option c (our own adapter) after the maintainer's decisions, then revised on 2026-12-09 after review 2 (`.superpowers/sdd/2026-12-08-apple-accessibility/review-2.md`). Then decided by the maintainer on 2026-12-09: items 5 (a), 10 (approved), 11 (b), 12 (confirmed) and 14 (b), and no BSD notice file in the gallery's bundle (docs only). Items 1, 2, 5 to 12, 14, 15 and 16 of the design's section 13 are decided (3, 4 and 13 dropped with c). Items 17 (the swipe row's Delete as a custom action, which needs a core marker) and 18 (the password eye as a custom action against the twin's separate button), found by task 3 on 2026-12-09, wait for the maintainer before task 5. Committed: tasks 2, 10 and 13 (`c01e2e4b`), 1 (`9d9fcb0d`) and 3 (`920da033`, with its follow-up after review). Task 4 follows tasks 2 and 3, task 5 follows task 4; tasks 6, 8 and 9 take their queue slots.

**Goal:** on Mac Catalyst and in the iPhone build, every gallery page is read and acted on through UIKit's accessibility:
- VoiceOver, Voice Control, Switch Control, Full Keyboard Access, XCUITest and the Mac's Accessibility API see the elements, labels, values, traits and frames;
- they activate the elements, scroll, perform the List page's swipe actions as custom actions, stay inside a modal dialog, and hear announcements;
- a masked secret is bullets and secure; a shown one is read out (D-SEC-23 a);
- the tree is compared with the SwiftUI twin's, and one Firebase Test Lab Robo run crawls the gallery on an iPhone.

**Architecture:** design [`../specs/2026-12-08-apple-accessibility-design.md`](../specs/2026-12-08-apple-accessibility-design.md).
- Our own adapter in `crates/framebind-apple/src/accessibility/`, on `objc2` 0.6.5, `objc2-ui-kit` 0.3.2 and `accesskit_consumer` 0.39.2 (5.1):
  - a pure mapping, tested on the host on the gallery's real trees;
  - a glue with the bounded action queue (`flush_scheduled`, `busy`, and the retry through `retry_wanted`) and the element map in `Shared`;
  - `define_class!` element classes for `target_os = "ios"`.
- The mapping and the glue, with `accesskit` and `accesskit_consumer`, build under `cfg(target_vendor = "apple")`, so the Mac host tests them; the UIKit crates and classes are `target_os = "ios"` only (design constraint 7).
- Six exports. `HostView` forwards UIKit's two container questions; under item 11 b it also returns `KeyInputView` through one `@objc` getter (design 5.6).
- Parts are ported from `accesskit_ios` 0.3.0 with their notices (design 5.2; decided 2026-12-09).

**Size:** about 2,450 lines of Rust and 610 of Swift, without tests, in the tasks below (the estimate per task is in its heading). The Swift, per file: `AccessibilityWalk.swift` about 220 (task 8); `ax-dump.swift` about 260 (task 10); the shell's existing files about 130 together (`HostView`, `HostSceneDelegate`, `HostSession`, `FrameDriver`; tasks 6, 8 and 9). `scripts/ax-compare.ts` is about 200 lines of TypeScript (task 11).

**Decision ids (labels):** D-IOS-21 (c), D-SEC-23 (a), D-A11Y-08 (item 5 a, decided 2026-12-09).

**Tech stack:** Rust 1.100.0; Swift 6.4 and the SDKs of `/Applications/Xcode-beta.app`; targets `aarch64-apple-ios-macabi` (runs on this Mac) and `aarch64-apple-ios` (link check). New crates, approved with c (design section 13 item 2): `objc2-ui-kit` `=0.3.2`, and a root pin for `objc2-core-foundation` `=0.3.2`, which the lock holds since look task 6d.

**Spec:** the design above. Read beside it:
- the [iOS host design](../specs/2026-11-15-ios-host-design.md) §9;
- the [VoiceOver experiment](../specs/2026-11-15-voiceover-adapter-experiment.md): its option B and its pitfall list;
- the reference crate `accesskit_ios` 0.3.0 (read as data from a scratch download; the design's preamble gives its hash);
- the [text-input plan](2026-12-08-apple-text-input.md) and the [look plan](2026-12-08-apple-look.md) (its task 8, about line 515; its tasks 6d and 7 write `Cargo.lock`);
- [`../host-contract.md`](../host-contract.md) §11.

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 1 to 21, guidelines 22 to 96, "Verify a change" with 3a, 7a and 9a); the root `CLAUDE.md`.

**Where the work stands (keep this line current):** (2026-12-09) design and plan rewritten for option c and revised after review 2; nothing built. Text-input task 12 is committed (`8c61a886`), text-input task 5 is committed (`4aa49c30`), and text-input task 6 is being built. Look task 6d is committed (`4ede2577`). The export queue runs text-input 5, 6, 7, 8 (8b only if needed) and 9, then text-input 3, then accessibility 6, 8 and 9, then text-input 10; the look plan's task 8 takes a free slot. The maintainer confirmed this order on 2026-12-09 (item 12), and answered items 5 (a), 10 (approved), 11 (b) and 14 (b) the same day. The coordinator sent open point 3's line to the text-input task 6 agent on 2026-12-09.

## Global Constraints

- **Never commit, stage, stash or push** (rule 1). Each task ends with "List the changed and new files for the coordinator". No `git add`, `git commit`, `git stash`, `git checkout`, `git reset` or `git push`.
- **The shared folder.** The text-input slice and the look slice edit `framebind/` at the same time.
  - Before editing an existing file, run `git diff -- <file>`. Where it shows changes this slice did not make, edit only by adding lines, or words to lines that hold none of the other changes, and name the file and its foreign changes in the task's file list.
  - Never reformat, rename or move code in a shared file, except task 2's two changes.
  - Never run `cargo fmt`. Run `CARGO_INCREMENTAL=0 cargo fmt --check` and fix only this slice's files with `rustfmt --edition 2024 <file>`.
  - No file swaps. A recorded break (rule 65) edits only this slice's new code in place and is undone at once; a break in a shared file is made in a scratch copy under the session's scratchpad and deleted after.
- **The export queue** runs one task at a time and owns:
  - `crates/framebind-apple/src/ffi/mod.rs`, `ffi/tests/mod.rs`, `codes.rs`, `host.rs`, `lib.rs`;
  - `apple/FramebindHost/Sources/FramebindHostFFI/include/framebind_host.h`, `crates/framebind-apple/tests/header.rs`, `scripts/fixtures/build-apple/nm-pass.txt` and `nm-missing-resize.txt`;
  - `Common/HostSession.swift`, `iOS/HostSceneDelegate.swift`, `iOS/HostView.swift`, `iOS/FrameDriver.swift`;
  - `crates/framebind-host/src/host/mod.rs`.
  Tasks 6, 8 and 9 join the queue (task 9 for `HostView.swift`'s getter, design 5.6 point 4). Task 3 needs one line in `lib.rs`: it adds it only between two queue tasks, and the coordinator times it (open point 1). No other task here edits a queue file.
- **`Cargo.lock` and `fuzz/Cargo.lock`** are written by one task at a time: this plan's task 1, the text-input plan's task 8, and the look plan's task 7 (look task 6d is committed, `4ede2577`). Task 1 starts only after `git diff --quiet -- Cargo.lock fuzz/Cargo.lock` shows no uncommitted change; when it shows one, stop and tell the coordinator.
- **Approved changes only.** The decided items of the design's section 13 (1, 2, 5 to 12, 14, 15, 16; every item is decided). `scripts/build-apple.sh` does not change for a notice file: the maintainer declined a notice file in the gallery's bundle (2026-12-09). Any other crate, feature, tool, build step, script change, public name or entitlement stops the task for the maintainer (rules 3 and 4).
- **`cfg`** (design constraint 7):
  - `objc2`, `objc2-foundation`, `objc2-ui-kit`, `objc2-core-foundation` and every file that names one of their types build for `target_os = "ios"` only;
  - the mapping and the glue name no UIKit type; they, `accesskit` and `accesskit_consumer` are declared and built under `cfg(target_vendor = "apple")`, so `cargo test -p framebind-apple` on the Mac host builds and tests them. `framebind-core` does not re-export `accesskit_consumer`.
- **Weak links** (design section 11): no code names the bindings' statics `UIAccessibilityTraitToggleButton` or `UIAccessibilitySpeechAttributeAnnouncementPriority`; both are looked up with `dlsym(RTLD_DEFAULT, ...)` at run time, declared in an `unsafe extern "C"` block. A strong link to a symbol iOS 16 lacks fails at launch there. Task 6 step 4a's `nm` check holds it, and task 12 runs it again.
- **Ported code** (design 5.2; decided by the maintainer, 2026-12-09):
  - each file with code ported from `accesskit_ios` 0.3.0 starts with "Portions derived from accesskit_ios 0.3.0. Copyright 2026 The AccessKit Authors. Used under the MIT licence; see THIRD-PARTY.md.";
  - where the source file says "Derived from the Flutter engine" (`adapter.rs`, `node.rs`, `text.rs`, `text_input.rs`), it adds "Derived from the Flutter engine. Copyright 2013 The Flutter Authors. All rights reserved. BSD-style licence; see THIRD-PARTY.md.";
  - every ported file repeats every derivation and copyright line its source file carries; step 1 of tasks 3, 5 and 9 reads each source file's head and records the lines it copies;
  - `crates/framebind-apple/THIRD-PARTY.md` (task 1) holds both licence texts and the list of ported files; a source line naming a licence it does not hold stops the task for the coordinator;
  - the reference source is read from a scratch download (its hash checked against the design's preamble), never added to the workspace, and deleted after.
- **Hostile input** (guideline 38, rule 69). Each task's tests refuse:
  - handle 0 and a destroyed handle;
  - a null view, a null hook and a second attach;
  - non-finite hit-test points;
  - a full action queue;
  - an action on a node the last tree does not hold.
  A refused call changes nothing and wants no frame. Each refusal test has its recorded break.
- **Rules 7 and 8.** Rust logs fixed words and numbers only. Swift logs nothing. No test message, panic or log prints a label, a value or any text of the app; tests print the gallery's own fixed strings at most. Every new Rust type that holds an action or text has a hand-written `Debug` that prints counts.
- **`unsafe`** (rule 9, guidelines 58 and 95): in `framebind-apple` only:
  - `accessibility/uikit/` (the `define_class!` declarations, the UIKit constants and C functions, the view address);
  - `ffi/mod.rs` (the hook's call and the exports' pointers);
  - the `dlsym` lookups of the two iOS 17 symbols (`accessibility/uikit/`);
  - in tests, the recorded `UIAccessibilityPostNotification`, and task 9's two `define_class!` test doubles (`TestTextInput`, `TestHostView`) in `tests/elements/`.
  Each block has a `// SAFETY:` comment naming the duty and the code that keeps it. Rule 9's list in `AGENTS.md` names them (task 12).
- **Rule 11.** Every per-event and per-frame path gets a heap-count test at its exact number on the host (`FakePort`) and a no-frame-at-rest test. The UIKit path's counts come from a release run (`objc2`'s debug checks allocate; verify step 3a). The empty flush and the queueing of an action make 0 heap operations.
- **Size and names.**
  - A file holds at most 3,500 lines, a source file aiming at 1,500; tests are in their own files (rule 18).
  - A non-test function holds at most 100 lines, 4 levels of nesting, complexity 25 and 7 arguments (rules 19, 96).
  - Names are short full words (rule 81): `accessibility/mapping/`, `accessibility/uikit/`. A test name holds at most 8 words (rule 88).
- **Tests first** (rule 6). Each new test is seen failing before its code exists; copy its failing line into the task's Execution note before writing the code. Each guard records one break (rule 65).
- **Docs in the same change** (guidelines 36, 42, 62):
  - the header;
  - `docs/host-contract.md` §11's iOS line;
  - `docs/architecture.md` §2 (threads unchanged; say so), §14 (`MAX_QUEUED_ACTIONS`) and §15;
  - `docs/status.md`, `docs/decisions.md`, `CHANGELOG.md` ("Added, not breaking"), the `AGENTS.md` map and command rows.
- **Words.** Plain, short English; present tense for facts; no "will", "yet", "soon" or "should" for facts; no em dashes; no plan-task id in a code comment (guidelines 62, 63).
- **Shell.** `cat` is aliased to `bat`: use `command cat` and `command grep`.
- **Xcode per command:** `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer`; nothing runs `xcode-select`.
- **Element methods** (design 5.3): each checks `MainThreadMarker::new()` and never unwraps it; takes every `Shared` borrow with `try_borrow` and answers "nothing" (nil, 0, false, an empty array) on failure, so no panic reaches UIKit; sends no Objective-C message while a `Shared` borrow is held; drops removed elements after the borrow ends.
- **Person-only checks:** none is planned as a method (rule 15, D-IOS-04); the maintainer decided item 14 b (2026-12-09): no person's session, D-IOS-04 stands, and the readings that need a person stay "waits for a person".
- **Command lines**, run from `framebind/`, each passing with `Finished` and no warning:
  - the host clippy line: `CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings`;
  - the Apple clippy lines: `for t in aarch64-apple-ios-macabi aarch64-apple-ios; do CARGO_INCREMENTAL=0 cargo clippy --target $t -p framebind-render -p framebind-host -p framebind-apple -p framebind-gallery-apple --all-targets -- -D warnings; done`;
  - the NDK clippy line and both function-limit lines of "Verify a change" (steps 4 and 4a), each prefixed `CARGO_INCREMENTAL=0`;
  - the Apple tests: `CARGO_INCREMENTAL=0 cargo test -p framebind-apple -p framebind-gallery-apple`;
  - the Catalyst test: `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer CARGO_INCREMENTAL=0 cargo test --target aarch64-apple-ios-macabi -p framebind-apple --test elements` (task 7);
  - the check runs: `scripts/build-apple.sh catalyst --check` (exit 0, `fonts=` and `metal=apple`) and, from task 8, `scripts/build-apple.sh catalyst --check-accessibility` (20 s at rest, `trees=0` with `assistive=0`, then the walk); `scripts/build-apple-test.sh`;
  - the Android checks, in task 2 only (it touches `framebind-android`): the NDK clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-android -p framebind-host`, the Gradle unit tests line, `scripts/build-android.sh debug`;
  - `scripts/check-target-deps-test.sh`, `scripts/check-target-deps.sh` and `cargo deny check` in task 1.

## Review Focus

1. **Nothing from the app's tree leaves as clear text beyond what D-SEC-23 allows.**
   - A masked secret answers bullets in every string property and is secure;
   - a shown one is read out, with D-SEC-23's limits (design 5.5);
   - no log line or `Debug` holds a label or value;
   - the tree and the elements are dropped on deactivation and on the move to the background.
   Tests: task 3's `a_masked_field_maps_to_bullets`, task 4's `background_forgets_the_tree`, task 7's `no_string_property_holds_the_marker`.
2. **The action path never re-enters and never floods.**
   - An element method only queues, and calls the hook once per waiting flush;
   - a flush that answered busy sets `retry_wanted`, and only then does `busy` falling to 0 call the hook;
   - notifications are posted after the guard is gone and never under a `Shared` borrow; no Objective-C message is sent under a `Shared` borrow;
   - a forwarded text-input call holds no borrow and no `busy` (item 11 b).
   Tests: task 4's `forty_actions_call_the_hook_once`, `a_flush_during_a_question_answers_busy`, `a_busy_flush_is_retried_after_the_question`, `a_question_alone_calls_no_hook`; task 6's `events_are_raised_after_the_guard`; task 9's `a_forwarded_edit_flushes_at_once`.
3. **P5 to P8 are closed from the start:** a text-only scroll view stays a container, extra actions are custom actions, a modal dialog is a modal group, announcements are spoken and not listed. Pure tests in task 3; UIKit checks with recorded breaks in task 7.
4. **Rule 11.** No tree while nothing asked; 0 heap operations for the empty flush, an unchanged sync and queueing an action; at rest no frame and no deadline; `trees=0` after 20 s at rest on Catalyst (tasks 4, 6, 8).
5. **The ported parts carry their notices:** AccessKit's copyright line in each ported file, Flutter's where the source says so, and `THIRD-PARTY.md` with the full MIT and BSD texts, equal to AccessKit's files at `6d0a5fef` (tasks 1, 3, 5, 9); the guide tells app authors to carry the BSD notice, while the gallery's bundle carries no notice file, by the maintainer's decision (2026-12-09; task 12).
6. **No strong link to an iOS 17 symbol** (task 6 step 4a's `nm` check, again in task 12).

## File Structure

| File | Change |
| --- | --- |
| `Cargo.toml` (root: two workspace pins), `Cargo.lock`, `fuzz/Cargo.lock` (only if a shared entry moves), `crates/framebind-apple/Cargo.toml` | the dependencies (task 1); the `elements` test target (task 7) |
| `crates/framebind-apple/THIRD-PARTY.md` (new) | the full MIT text under AccessKit's copyright and the full BSD text under Flutter's and Chromium's lines (task 1); the ported files (tasks 3, 5, 9) |
| `crates/framebind-host/src/accessibility_pacing/{mod,tests}.rs`, `src/lib.rs`; `crates/framebind-android/src/accessibility/{mod,tests}.rs` | the pacing, item 5 a (task 2) |
| `crates/framebind-apple/src/accessibility/mapping/{mod,traits,filter,frames,events}.rs`, `mapping/tests/{mod,gallery,shapes}.rs` | the pure mapping (task 3) |
| `crates/framebind-apple/src/accessibility/{mod,shared}.rs`, `accessibility/tests.rs`, `src/test_support.rs` (`FakePort`), `src/lib.rs` (one `mod` line, timed by the coordinator) | the glue (task 4; the `lib.rs` line with task 3) |
| `crates/framebind-apple/src/accessibility/uikit/{mod,element,actions,container,notify,symbols}.rs` | the element classes, custom actions, notifications and the `dlsym` lookups (task 5) |
| `crates/framebind-apple/src/ffi/mod.rs`, `ffi/tests/{mod,accessibility}.rs`, `src/host.rs`, the header, `tests/header.rs`, the two `nm` fixtures; `apple/FramebindHost/Sources/FramebindHost/iOS/{HostView,HostSceneDelegate,FrameDriver}.swift`, `Common/HostSession.swift` | the exports and the shell (task 6) |
| `crates/framebind-apple/tests/elements/{main,gallery,secrets}.rs` | the Catalyst `harness = false` test (task 7) |
| `apple/FramebindHost/Sources/FramebindHost/iOS/AccessibilityWalk.swift` (new), `scripts/build-apple.sh`, `scripts/build-apple-test.sh`, `scripts/fixtures/build-apple/` | the walk and the at-rest check (task 8) |
| `crates/framebind-apple/src/accessibility/uikit/text.rs` (new), `tests/elements/text.rs` (new), `apple/FramebindHost/Sources/FramebindHost/iOS/HostView.swift` (the getter), `KeyInputView.swift` (only if to verify 5 asks for a size) | text fields under item 11 b (task 9) |
| `benchmarks/apple-swiftui/tools/ax-dump.swift` (new) | the Mac's reader (task 10) |
| `scripts/ax-compare.ts`, `scripts/ax-compare.test.ts`, `scripts/fixtures/ax-compare/`, `benchmarks/results/apple/<date>-catalyst-accessibility.md` | the comparison (task 11) |
| `scripts/lab-ios.sh`, `scripts/lab-ios-test.sh` (new), `benchmarks/results/apple/<date>-robo.md` | the Robo run (task 12b) |
| `docs/guides/building-an-app.md` (§1.7, new) | the BSD notice for app authors (task 12); no script change, and no notice file in the gallery's bundle (the maintainer, 2026-12-09) |
| `docs/specs/2026-12-08-accesskit-ios-issue-drafts.md` (new) | the AccessKit issue drafts (task 13) |
| `docs/` (`host-contract.md`, `architecture.md`, `status.md`, `decisions.md`, `README.md`, `guides/testing.md`), `CHANGELOG.md`, `AGENTS.md`, this plan | each task's docs; task 12 closes |

## Tasks

The order and what runs beside what is at the end ("Order and parallel work").

### Task 1: The dependencies and the notices (size: S; outside the export queue)

**Files:**
- Modify:
  - the root `Cargo.toml`: `objc2-ui-kit = { version = "=0.3.2", default-features = false }` and `objc2-core-foundation = { version = "=0.3.2", default-features = false }`, each with the comment the pins beside them carry (what, why, licence). Look task 6d added no root pin for `objc2-core-foundation` (it comes in through `objc2-metal`'s feature), so this task always adds it;
  - `Cargo.lock`, and `fuzz/Cargo.lock` only if a shared entry moves;
  - `crates/framebind-apple/Cargo.toml`:
    - under `[target.'cfg(target_vendor = "apple")'.dependencies]` (the mapping and the glue, tested on the Mac host): `accesskit.workspace = true`, `accesskit_consumer.workspace = true`;
    - under `[target.'cfg(target_os = "ios")'.dependencies]` (the element classes): `objc2.workspace = true`; `objc2-foundation` with `NSArray`, `NSString`, `NSObject`, `NSAttributedString`, `NSNotification`, `NSRange`, `NSValue`, `NSDictionary`; `objc2-core-foundation` with `std`, `CFCGTypes`, `objc2`; `objc2-ui-kit` with `std`, `objc2-core-foundation`, `UIAccessibility`, `UIAccessibilityConstants`, `UIAccessibilityContainer`, `UIAccessibilityElement`, `UIAccessibilityCustomAction`, `UIAccessibilityIdentification`, `UIResponder`, `UIView`, `UIGeometry`, `UITextInput`, `UITextInputTraits`, `UIScreen`, `UIWindow`;
  - `AGENTS.md`: the `crates/framebind-apple` row's "Uses";
  - `docs/decisions.md`:
    - D-IOS-21 (c, decided 2026-12-08, D-IOS-15 superseded; the porting with notices, decided 2026-12-09) and D-SEC-23 (a, decided);
    - D-IOS-04's decision line, which names `accesskit_ios` and D-IOS-15: "The adapter is our own, on `objc2` 0.6 (D-IOS-21)"; its "Rejected: VoiceOver walk-throughs" stays (item 14 b, decided 2026-12-09);
    - the lines that name `accesskit_ios` or D-IOS-15 as in force: D-SCOPE-11's decision (`decisions.md:199`, its second family), D-IOS-08's cost (`:1937`, two `objc2` families) and D-IOS-16's "to verify" (`:2040`, "the VoiceOver adapter, D-IOS-15"), each changed to D-IOS-21 with a dated note; D-IOS-15's status to "Superseded by D-IOS-21 (2026-12-08)".
- Create: `crates/framebind-apple/THIRD-PARTY.md`:
  - the reference crate's name and version, and the sentence "The MIT licence is the licence taken from accesskit_ios's MIT OR Apache-2.0.";
  - "Copyright 2026 The AccessKit Authors", then the full MIT text of `vendor/accesskit_android/LICENSE-MIT` (it holds no copyright line of its own);
  - "Copyright 2013 The Flutter Authors. All rights reserved." beside Chromium's line, then the full BSD text of `vendor/accesskit_android/LICENSE.chromium` (its one copyright line is "Copyright 2015 The Chromium Authors. All rights reserved.");
  - which files of `accessibility/` hold ported code, and from which reference file (filled by tasks 3, 5 and 9).

- [ ] **Step 1: Gate.** `git diff --quiet -- Cargo.lock fuzz/Cargo.lock`; no other lock writer running (text-input 8, look 7). On a change, stop and tell the coordinator.
- [ ] **Step 2: Wire** the pins and the target dependencies. `CARGO_INCREMENTAL=0 cargo metadata --format-version 1 > /dev/null` updates the lock. Read `git diff Cargo.lock`: the one expected new entry is `objc2-ui-kit` 0.3.2. `objc2-core-foundation` 0.3.2 and `dispatch2` 0.3.1 are in the lock since `4ede2577` and keep their versions; `framebind-apple`'s own entry gains its new dependency names. Any other entry or version change is a finding (no `block2`, no `objc2` 0.5).
- [ ] **Step 3: The notice file.** Copy the texts from `vendor/accesskit_android/LICENSE-MIT` and `LICENSE.chromium` (`vendor/accesskit_android/PATCHES.md:16-18`). Check them against AccessKit commit `6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8`: fetch `LICENSE-MIT` and `LICENSE.chromium` at that commit into a scratch folder, compare with `cmp`, record the result, delete the download. (Done once on 2026-12-09 while writing this revision: both equal.)
- [ ] **Step 4: Verify.**
  - `cargo deny check`: no new licence or ban failure (`objc2-ui-kit` and `objc2-core-foundation` are Zlib OR Apache-2.0 OR MIT);
  - `scripts/check-target-deps-test.sh` and `scripts/check-target-deps.sh`: no `objc2` line for an Android target;
  - the host and Apple clippy lines; `CARGO_INCREMENTAL=0 cargo test -p framebind-apple`;
  - `CARGO_INCREMENTAL=0 cargo tree -p framebind-apple -e normal` on the Mac host lists `accesskit_consumer` and no `objc2-ui-kit`.
- [ ] **Step 5: List the changed and new files for the coordinator.**

**Person-only checks:** none.

### Task 2: The change pacing in `framebind-host` (size: S; outside the export queue; item 5 a, decided 2026-12-09)

The maintainer decided item 5 a on 2026-12-09: the pacing moves into `framebind-host`, and task 4 uses it.

**Files:**
- Create: `crates/framebind-host/src/accessibility_pacing/mod.rs`, `accessibility_pacing/tests.rs`.
- Modify: `crates/framebind-host/src/lib.rs` (one `pub mod` line; not a queue file), `crates/framebind-android/src/accessibility/mod.rs`, `accessibility/tests.rs`; docs (step 5): `docs/architecture.md` §14, `docs/host-contract.md` §11 and §20, `docs/decisions.md` (D-A11Y-08).

**Interfaces:**
- **Change A, a pure move** (guideline 61): the constants `DEFAULT_INTERVAL_MS`, `MAX_INTERVAL_MS` and `MAX_PENDING` move unchanged into `framebind_host::accessibility_pacing`; Android's module uses them from there.
- **Change B, a refactor (not a pure move):** a shared `Pacing` type built from `A11y`'s fields and methods (the interval's clamp, `due`, `deadline_ns`'s rule, the built count), and `PendingEvents<E>`, the pending queue (drop the oldest) generic over the adapter's event type. It is checked by Android's unchanged tests. `forget_tree` keeps the pending events, as today (`crates/framebind-android/src/accessibility/mod.rs:274-278`).

- [ ] **Step 1: Re-read** Android's `A11y` and its tests; record which tests cover the pacing. Check again that no Kotlin test reads the constants by source path. Check `docs/plans/2026-12-08-first-frame-latency.md` (F4: a port in `framebind-host` and `framebind-android`); if it runs, name its files and keep to added lines.
- [ ] **Step 2: Change A.** `CARGO_INCREMENTAL=0 cargo test -p framebind-android -p framebind-host`: the same test count and names.
- [ ] **Step 3a: Tests first for the new types.** Write `Pacing` and `PendingEvents<E>` tests in `accessibility_pacing/tests.rs` (the interval's clamp, `due`, the deadline rule, the bound and its drop-oldest behaviour), run them and copy the failing line before the types exist; record one break (drop-oldest removed, or the interval clamp removed).
- [ ] **Step 3: Change B.** The same line, the same counts and names; the background test still shows the pending events kept.
- [ ] **Step 4: Verify.** The Android checks; the host clippy line; both function-limit lines.
- [ ] **Step 5: Docs** as listed; `scripts/check-doc-facts.sh` exit 0.
- [ ] **Step 6: List the changed and new files for the coordinator,** change A apart from change B.

**Person-only checks:** none.

### Task 3: The mapping, pure Rust (size: M, about 650 lines; outside the export queue; after task 1)

**Files:**
- Create:
  - `crates/framebind-apple/src/accessibility/mod.rs` (only the module lines in this task);
  - `accessibility/mapping/mod.rs`, `mapping/traits.rs`, `mapping/filter.rs`, `mapping/frames.rs`, `mapping/events.rs`;
  - `mapping/tests/mod.rs`, `mapping/tests/gallery.rs` (the gallery's real trees through `framebind-gallery`, a dev-dependency), `mapping/tests/shapes.rs` (the probe's P5 to P8 shapes).
- Modify: `crates/framebind-apple/src/lib.rs` (one `mod accessibility;` line, added only between two queue tasks; the coordinator times it, open point 1); `THIRD-PARTY.md` (the ported files).

**Interfaces** (all `pub(crate)`, no UIKit type; ported parts named per design 5.2):
- `TraitSet` (bits of our own: button, link, image, static text, header, adjustable, search field, not enabled, selected, toggle, updates frequently, allows direct interaction) and `ContainerKind` (`None`, `List`, `DataTable`, `Landmark`, `SemanticGroup`), from a `NodeRef` (ported, C7).
- `ElementRule::of(node) -> {Leaf, Container, Hidden}`: the leaf and container rule (ported C8), with P5's fix (a node with `Focus` and filtered children is a container) and P7's (a live, touch-transparent, zero-size node is no element).
- `label`, `value`, `hint` (ported C7); a `PasswordInput`'s value is the consumer's masked value (C13).
- `custom_actions(node) -> impl Iterator<Item = (NodeId, label)>`: a leaf's filtered descendant buttons with `Click`, in tree order (P6).
- `is_modal_group(node)` (P8).
- `screen_rect(bounds_px, content_scale) -> [f64; 4]` (px to points; the view-to-screen step is UIKit's, task 5) and `node_at(point_px)`: the deepest element, elements only (ported C7).
- `scroll_action(direction: isize) -> Option<Action>` (ported C9): `direction` is UIKit's raw `UIAccessibilityScrollDirection` (hostile input, guideline 38); a value outside its six (1 to 6) gives `None`, and the element answers false.
- `NotificationPlan`, from a consumer `TreeChangeHandler`: `layout_changed(Option<NodeId>)`, announcements (text, priority), live-region labels (ported C10, with P7: an announcement node is announced though not listed).

- [ ] **Step 1: Read** the reference crate (a scratch download, its hash checked, read as data, deleted after) for the parts named above, and the core's `accessibility/mod.rs`; record what is ported, file by file, in the Execution note.
- [ ] **Step 2: Write the failing tests:**
  - `shapes.rs`:
    - `a_focus_stop_with_label_children_is_a_container` (P5);
    - `extra_action_buttons_become_custom_actions` (P6);
    - `custom_actions_keep_tree_order`;
    - `a_modal_dialog_is_a_modal_group` (P8);
    - `a_zero_size_live_label_is_no_element` (P7);
    - `an_announcement_is_planned_though_hidden`;
    - `a_disabled_button_is_not_enabled`;
    - `a_switch_is_a_toggle_with_its_value`;
  - `gallery.rs`, the gallery's pages built in a `framebind-gallery` app at scale 2:
    - `home_cards_are_buttons_with_labels`;
    - `list_rows_carry_their_swipe_actions`;
    - `text_page_paragraphs_are_elements`;
    - `a_masked_field_maps_to_bullets`;
    - `a_shown_field_maps_to_its_text` (D-SEC-23 a);
    - `frames_are_points_at_scale_two`;
    - `the_hit_finds_the_deepest_element`;
  - `mod.rs`:
    - `scroll_up_asks_scroll_down` (and the three others);
    - `an_unknown_scroll_direction_is_refused` (0, 7 and -1 give `None`);
    - `a_label_change_in_a_live_region_is_announced`;
    - `a_value_only_change_plans_no_layout_change`;
    - `the_mapping_debug_prints_counts_only`.
  Run `CARGO_INCREMENTAL=0 cargo test -p framebind-apple mapping`: fails to build.
- [ ] **Step 3: Build** the mapping. Run: pass. Recorded breaks:
  - P5's container rule removed (`a_focus_stop_with_label_children_is_a_container` and `text_page_paragraphs_are_elements` fail);
  - the custom actions' filter on `Click` removed (`extra_action_buttons_become_custom_actions` fails on a non-button child);
  - the modal check removed (`a_modal_dialog_is_a_modal_group` fails);
  - the zero-size check removed (`a_zero_size_live_label_is_no_element` fails);
  - the consumer's masked value replaced by the raw value (`a_masked_field_maps_to_bullets` fails on a raw-secret tree, as the experiment's adversarial node);
  - the scale not applied (`frames_are_points_at_scale_two` fails);
  - the direction match given a catch-all arm that maps to a page action (`an_unknown_scroll_direction_is_refused` fails).
- [ ] **Step 4: Heap.** `a_mapping_read_counts_its_heap`: the label of one element read through the mapping, at its exact count (recorded); `an_unchanged_tree_plans_nothing` at 0.
- [ ] **Step 5: Verify.** The host and Apple clippy lines; `CARGO_INCREMENTAL=0 cargo test -p framebind-apple`; both function-limit lines.
- [ ] **Step 6: List the changed and new files for the coordinator.**

**Person-only checks:** none.

### Task 4: The glue (size: M, about 450 lines; outside the export queue; after task 3 and item 5)

**Files:**
- Create: `crates/framebind-apple/src/accessibility/shared.rs` (`Shared`: the consumer `Tree`, the element map, the view address, the action queue, the flags with `retry_wanted`, `busy`, the hook), `accessibility/tests.rs`.
- Modify: `accessibility/mod.rs` (`AppleAccessibility<P: ElementPort>`, which implements `AccessibilitySync`), `src/test_support.rs` (`FakePort`, defined once, rule 94); docs (step 6): `docs/architecture.md` §14.

**Interfaces:**
- `pub(crate) const MAX_QUEUED_ACTIONS: usize = 32;` its room is taken at attach; past it the newest is refused and counted, and no hook is called.
- `pub(crate) trait ElementPort`: an associated type `Elements` (the element map's type: node id to the port's element; `FakePort`'s holds fake ids, the UIKit port's `Retained<Element>`), `install(&mut self, shared: Weak<Shared<Self::Elements>>)`, `elements(&mut self) -> *mut c_void`, `hit_test(&mut self, x_pt: f64, y_pt: f64) -> *mut c_void`, `forget(&mut self)` (drop every element), `post(&mut self, plan: NotificationPlan)`. `FakePort` records the calls; the UIKit port is task 5's.
- **The element map lives in `Shared`** (design 5.3), so a container's `accessibilityElements` and an element's dynamic `accessibilityContainer` reach the other elements through the `Weak<Shared>` every element holds. Elements read it with `try_borrow` and answer "nothing" when it fails. The glue moves removed elements out of the map under the borrow and drops them after it ends (an element's drop can read the map).
- `AppleAccessibility`:
  - `attach(view: NonNull<c_void>, hook: Hook) -> bool`;
  - `elements` and `hit_test`, which raise `busy` for their length and build the whole tree first while inactive;
  - `appear(running: bool)`, which activates or deactivates by the shell's reading;
  - `flush(&mut self, app, density) -> Flushed` (design 5.3 point 4), whose plan is posted by the export after the guard;
  - `AccessibilitySync` through task 2's `Pacing` and `PendingEvents`.
- `Hook`: `extern "C" fn(*mut c_void)` and its context, called on the main thread only, never under a `Shared` borrow: when `flush_scheduled` goes from clear to set; and once when `busy` falls to 0 with `retry_wanted` set, which clears it. Only a flush that answered busy sets `retry_wanted`; an element method alone, which raises and lowers `busy`, calls no hook.

**What task 3's mapping gives the glue** (committed `920da033`, fixed in its follow-up; the glue follows these lines):
- The glue builds the consumer tree with `Tree::new(update, true)`: with `false` the consumer reports no focus and no focus move.
- The glue never calls `update_and_process_changes` while task 2's pacing reports no change. The consumer allocates (118 heap operations on an identical update of the gallery's Home tree), so design 5.8's "an unchanged sync allocates 0" holds only if the sync skips it.
- `ElementPort::post` takes the mapping's `NotificationPlan`: `layout_change()` is `LayoutChange::{None, Layout, Focus(NodeId)}`, `announcements()` is a slice of text and `Priority::{Low, High}`, and `removed()` is the ids that left the tree.
- `removed()` lists more than elements: a node that is a container, or one that never had an element, is in it. The glue drops the elements it holds and ignores an id it holds none for.
- `LayoutChange::Focus(id)` can name a node that is not an element (a container, or the child of a leaf). The glue resolves it to the outermost leaf above it, as `node_at` does (the filtered ancestors, the last one whose `ElementRule` is `Leaf`), and posts the layout change with no element when there is none.
- `node_at` can answer the root when the root is itself a leaf. The port maps the root to the view (the view is the element that stands for the window), not to nothing.
- `ElementPort::hit_test` takes points. The glue converts to pixels before `node_at`: pixels are points times the view's `content_scale`.
- The module's `#[cfg_attr(not(test), expect(dead_code, unused_imports, ...))]` is on `mod mapping;` in `accessibility/mod.rs`. Task 4 replaces it with `expect`s on the items it leaves unread, and the last of them goes at task 5.

- [ ] **Step 1: Re-read** `AccessibilitySync`, `HostCore::foreground` (`host/mod.rs:630-653`), `background.rs`, Android's `A11y`; record drift from design 5.3.
- [ ] **Step 2: Write the failing tests** in `accessibility/tests.rs` (host, `FakePort`):
  - `nothing_is_built_before_a_question`;
  - `the_first_question_builds_the_whole_tree`;
  - `an_assistive_start_asks_a_flush` (`appear(true)` outside a question: the flag set and one hook call);
  - `an_element_action_only_queues_and_hooks`;
  - `forty_actions_call_the_hook_once` (32 queued, 8 refused with no hook call);
  - `the_flush_runs_queued_actions_in_order`;
  - `a_full_queue_refuses_the_newest`;
  - `a_flush_during_a_question_answers_busy`;
  - `a_busy_flush_is_retried_after_the_question` (one hook call when `busy` falls to 0, and `retry_wanted` cleared);
  - `a_question_alone_calls_no_hook` (a question export and an element read with nothing queued: no hook call; then one element action: exactly one hook call, and none when its `busy` falls to 0);
  - `the_map_answers_nothing_while_borrowed` (an element read while the test holds the map's borrow answers nothing and does not panic);
  - `an_action_on_a_gone_node_is_refused`;
  - `routine_changes_wait_for_the_interval` and `urgent_changes_go_at_once`;
  - `background_forgets_the_tree` (`forget`, the queue emptied, the pending plan kept, accessibility kept on);
  - `deactivation_drops_the_tree_and_turns_off`;
  - `an_empty_flush_allocates_nothing`, `an_unchanged_sync_allocates_nothing`, `queueing_an_action_allocates_nothing` (each 0);
  - `a_changed_sync_counts_its_heap` (one label changed on Home, then a sync: the exact count) and `a_flushed_action_counts_its_heap` (one queued `Click`, then a flush: the exact count). Each count is recorded on its first run and pinned in the test; a later change to it fails the test (rule 11, guideline 48);
  - `a_flushed_action_settles_to_rest`;
  - `the_debug_output_holds_counts_only`.
  Run: fails to build.
- [ ] **Step 3: Build** `shared.rs`, `mod.rs` and `FakePort`. Run: pass. Recorded breaks:
  - the hook called inside a `Shared` borrow (a re-entrant fake hook panics);
  - the hook called on every action (`forty_actions_call_the_hook_once` fails);
  - the `busy` check removed (`a_flush_during_a_question_answers_busy` fails);
  - the retry's hook call removed (`a_busy_flush_is_retried_after_the_question` fails);
  - the retry keyed on `flush_scheduled` instead of `retry_wanted` (`a_question_alone_calls_no_hook` fails: a second hook call);
  - `try_borrow` replaced by `borrow` in the map read (`the_map_answers_nothing_while_borrowed` panics);
  - a clone of the tree added to the sync (`a_changed_sync_counts_its_heap` fails at its pinned count);
  - the queue bound off by one (`a_full_queue_refuses_the_newest` fails);
  - the room not taken at attach (`queueing_an_action_allocates_nothing` fails);
  - `sync` builds while inactive (`nothing_is_built_before_a_question` fails);
  - deactivation without `set_accessibility_active(false)` (`deactivation_drops_the_tree_and_turns_off` fails);
  - the empty flush takes the queue into a new `Vec` (`an_empty_flush_allocates_nothing` fails);
  - an unchanged sync builds a tree (`an_unchanged_sync_allocates_nothing` fails);
  - `forget_tree` without `forget` (`background_forgets_the_tree` fails).
- [ ] **Step 4: Verify.** The host and Apple clippy lines; `CARGO_INCREMENTAL=0 cargo test -p framebind-apple`; both function-limit lines.
- [ ] **Step 5: Heap counts:** the two pinned counts and the four zeros recorded in the Execution note, with the line that shows each.
- [ ] **Step 6: Docs** as listed; **Step 7:** list the changed and new files for the coordinator.

**Person-only checks:** none.

### Task 5: The element classes and notifications (size: L, about 700 lines; outside the export queue; after task 4)

**Files:**
- Create, all under `#[cfg(target_os = "ios")]`:
  - `accessibility/uikit/mod.rs` (`UikitPort`, which implements `ElementPort`);
  - `uikit/element.rs` (`Element`, a `define_class!` subclass of `UIAccessibilityElement`);
  - `uikit/actions.rs` (`CustomAction`, a `define_class!` subclass of `UIAccessibilityCustomAction` with a `NodeId` ivar; the target and selector);
  - `uikit/container.rs` (the elements array, the hit test);
  - `uikit/notify.rs` (posting a `NotificationPlan`);
  - `uikit/symbols.rs` (the `dlsym` lookups of `UIAccessibilityTraitToggleButton` and `UIAccessibilitySpeechAttributeAnnouncementPriority`, ported from `util.rs:65-110`; absent symbols answer `None`, so iOS 16 gets no toggle trait and no priority key).
- Modify: `accessibility/mod.rs` (module lines), `THIRD-PARTY.md` (the ported files); docs: none in this task (task 6 writes the contract).

**Interfaces:**
- `Element`: ivars a `Weak<Shared>` and a `NodeId`; made with `initWithAccessibilityContainer:` on the view address. It answers, each read through the mapping when UIKit asks:
  - `isAccessibilityElement`, `accessibilityLabel`, `accessibilityValue`, `accessibilityHint`, `accessibilityTraits` (the `TraitSet` mapped to UIKit's constants; the toggle trait from `symbols.rs`);
  - `accessibilityFrame` (`screen_rect`, then `UIAccessibilityConvertFrameToScreenCoordinates`), `accessibilityContainer` (dynamic: the parent's element from `Shared`'s map, or the host view for a top-level node), `accessibilityElements` for a container (from the map, made on first ask);
  - `accessibilityContainerType`, `accessibilityViewIsModal`, `accessibilityCustomActions`;
  - `isSecureTextEntry` for a `PasswordInput`.
  Its actions only queue: `accessibilityActivate`, `accessibilityIncrement`, `accessibilityDecrement`, `accessibilityScroll:` (an unknown direction answers false), `performCustomAction:`. `accessibilityElementDidBecomeFocused` and `DidLoseFocus` record VoiceOver's focus.
- Every method follows the element rules of Global Constraints: `MainThreadMarker::new()` checked, never unwrapped; `try_borrow` with a "nothing" answer on failure; no Objective-C message under a borrow (an element is made with `initWithAccessibilityContainer:` before the map is borrowed for its insert); removed elements dropped after the borrow.
- **Custom actions** (design 5.4): one `CustomAction` per action child, made with `initWithName:target:selector:`, the name from the child's label, the target the owning `Element` (UIKit keeps it weakly; the map keeps the element alive), the selector `performCustomAction:`. The child's `NodeId` is in the `CustomAction`'s ivar, never found by name. `performCustomAction:` reads the ivar and queues `Click`; a node the tree no longer holds answers false.
- Elements are kept in `Shared`'s map by node id and dropped when their node leaves; a masking change gives a new node id, so a new element.
- `notify.rs`: `layoutChanged` with an element; announcements as an `NSAttributedString` with `UIAccessibilitySpeechAttributeQueueAnnouncement` (iOS 16) and the announcement priority key from `symbols.rs` (iOS 17), polite queued and assertive High; never under a `Shared` borrow.

- [ ] **Step 1: Read** the reference crate's `node.rs`, `adapter.rs` and `event.rs` (scratch, as data) and the experiment's pitfall list; record what is ported. To-verify 16 is settled in step 4.
- [ ] **Step 1a: Merge the test helpers** (rule 94; from task 4's review): `labelled` (in `accessibility/tests.rs` and `mapping/tests/gallery.rs`) and the gallery app (`gallery_app` in `test_support.rs` and `Shown::sized` in `mapping/tests/gallery.rs`) become one copy each in `test_support.rs`, once `gallery.rs` holds no other session's open change.
- [ ] **Step 2: Tests:**
  - the pure halves are task 3's;
  - the UIKit behaviour is tested in task 7, since an integration test needs the exports; task 7's recorded reverts of each built-in fix are this task's failing-first proof;
  - the one UIKit-free test of this task is `a_retained_element_answers_nothing_after_forget`, on the `Weak<Shared>` lookup factored so it runs on the host; it fails first (record it). Its recorded break: the lookup given a strong `Rc<Shared>` in place of the `Weak` (the test fails: the element still answers after `forget`).
- [ ] **Step 3: Build** the classes. Each `unsafe` block gets its `// SAFETY:` comment.
- [ ] **Step 4: To-verify 16** with a scratch Catalyst binary (not committed, deleted after), as the design's probe did: an `Element` made on a plain `UIView` answers its label and a dynamic container.
- [ ] **Step 5: Verify.** The Apple clippy lines (they compile `uikit/`); the host clippy line; `CARGO_INCREMENTAL=0 cargo test -p framebind-apple`; both function-limit lines.
- [ ] **Step 5a:** `command grep -rn 'UIAccessibilityTraitToggleButton\|UIAccessibilitySpeechAttributeAnnouncementPriority' crates/framebind-apple/src` lists only `symbols.rs`'s two C-string names. The `nm` check (Global Constraints, "Weak links") runs from task 6, when `AppleHost` links the classes: before that, the release build's LTO drops the unreferenced classes and the check proves nothing.
- [ ] **Step 6: List the changed and new files for the coordinator.**

**Person-only checks:** none.

### Task 6: The exports and the shell (size: L; in the export queue: after text-input tasks 5 to 9 and 3, before text-input task 10; the names approved, item 10)

**Files:**
- Create: `crates/framebind-apple/src/ffi/tests/accessibility.rs`.
- Modify:
  - `ffi/mod.rs`, `ffi/tests/mod.rs` (`mod accessibility;`);
  - `host.rs`, the `accessibility` field: `AppleAccessibility<UikitPort>` on `target_os = "ios"`; `AppleAccessibility<FakePort>` under `cfg(all(test, not(target_os = "ios")))`; `NoAccessibility` in any other build;
  - the header, `tests/header.rs` (the hook's type), the two `nm` fixtures;
  - `Common/HostSession.swift`, `iOS/HostView.swift`, `iOS/HostSceneDelegate.swift`, `iOS/FrameDriver.swift`;
  - docs (step 5): `docs/host-contract.md` §3 and §11, `docs/status.md`, and one line in the text-input plan's Execution notes (`docs/plans/2026-12-08-apple-text-input.md`).

**Interfaces:**
- Exports (section 13 item 10, approved by the maintainer on 2026-12-09, with the hook type and the getter's selector), each in `guarded`, on the main thread, declared with its thread, fallback and refusals:
  - `bool framebind_host_accessibility_attach(framebind_host_t host, void *view, void (*hook)(void *context), void *context);` false for a dead handle, a null view or hook, a second attach, and in the `NoAccessibility` build;
  - `void framebind_host_accessibility_appear(framebind_host_t host, bool running);` from the first layout with a layer and from the status notifications (design 5.3);
  - `void *framebind_host_accessibility_elements(framebind_host_t host);` an `NSArray` at +0, or NULL (a dead handle, and a second guard refused while another export runs: design 5.3 point 7);
  - `void *framebind_host_accessibility_hit_test(framebind_host_t host, double x_pt, double y_pt);` an element at +0, or NULL; NULL for a non-finite point and for a refused second guard;
  - `bool framebind_host_accessibility_flush(framebind_host_t host);` the queued actions and the flags, a sync, the notifications posted after the guard; false while `busy`;
  - `void framebind_host_accessibility_report(framebind_host_t host, bool assistive);` for the check run: `AppleHost::accessibility_report` in `host.rs` writes `trees=<n> assistive=<0|1>` to the info log at the call (`n` is `trees_built`); nothing for a dead handle.
- From task 5 (its note, "For task 6", and fix round 1):
  - the view address `attach` keeps is retained as a `UIView` by the elements (`container::view_of`'s `unsafe`), and `AppleAccessibility::attach` is a safe function. So the attach export checks `isKindOfClass:` `UIView` on `view` before it calls `attach`, or the UIKit glue's attach becomes an `unsafe fn` with a `# Safety` section that names the duty (rule 95); the export's test refuses an object that is not a view;
  - `Flushed::post` sends UIKit messages, so the flush export calls it after its guard is gone and inside `catch_unwind` (the export's `guarded`, or one of its own for the post);
  - `elements` and `hit_test` hand an autoreleased pointer (+0), or the view itself (not retained) for the root;
  - the `nm` check asserts that `UIAccessibilityTraitToggleButton`, `UIAccessibilitySpeechAttributeAnnouncementPriority` and `UIAccessibilityPriorityHigh` are absent as undefined symbols: they are found by name at run time;
  - neither `Element` nor `CustomAction` gets `#[derive(Debug)]`: `objc2`'s derive prints the superclass's description and the ivars.
- Swift:
  - `HostView`: `isAccessibilityElement` false; `accessibilityElements` from `onAccessibilityElements` (an `Unmanaged<NSArray>` taken unretained; NULL gives nil, which UIKit reads as no elements for that question); `accessibilityHitTest(_:with:)` from `onAccessibilityHitTest` (to verify 13; NULL gives nil); `accessibilityPerformEscape` unchanged.
  - `HostSceneDelegate`:
    - attaches after making the view, with a hook whose context is an unretained pointer to a small `AccessibilityHook` object it keeps in a stored property; the object is released only after `framebind_host_destroy` returns, so no hook call reaches a freed object;
    - the hook only calls `DispatchQueue.main.async { afterCall(false) }`;
    - observes the VoiceOver and Switch Control status notifications (not Speak Screen's: it is a setting, and UIKit's first question builds the tree; changed 2026-12-17) and calls `appear(running)`;
    - **`afterCall`, in this order** (design 5.3 point 6): the flush first, then `KeyInputView`'s request drain (text-input task 6), then `scheduleFrame(wanted || flushed)`, then `syncBack` and the other steps text-input tasks 5 to 9 and 3 put after the drain. The flush goes before the drain so that a field an accessibility action focuses gets its `START_INPUT` drained in the same turn; task 9's `a_field_element_activates_the_keyboard` depends on it;
    - the question closures call no `afterCall`;
    - `FrameDriver.onFrame` runs the same `afterCall` steps, so it flushes too.

- [ ] **Step 1: Re-read** the queue's files as text-input tasks 5, 6, 7, 8 (8b if it ran), 9 and 3 left them (`git diff` each); record drift. Put the flush at the front of `afterCall`, before `KeyInputView`'s request drain; keep the drain and the trackpad Back's steps in their order after it.
- [ ] **Step 2: Write the failing tests** (host, through the exports, on the gallery, with `FakePort`):
  - `attach_refuses_null_and_dead_handles`, `a_second_attach_is_refused`, `hit_test_refuses_non_finite_points`, `a_dead_handle_flush_is_refused`;
  - `elements_build_the_tree_once`, `appear_activates_only_when_running`;
  - `events_are_raised_after_the_guard` (the fake port's `post` calls the elements export on the same handle and gets an answer);
  - `the_flush_runs_a_queued_click` (Home's List card: the List page shows);
  - `an_empty_flush_wants_no_frame` (false, 0 heap operations), `a_flushed_click_settles_to_rest`;
  - `destroy_drops_queued_actions_unrun`;
  - `background_replaces_the_tree` (the masked tree handed over, then `forget`; with `keep_text_in_background`, no `forget`);
  - `report_logs_trees_and_assistive`.
  The zero and destroyed handle tests gain the six exports. Run: fails to build.
- [ ] **Step 3: Build** the exports, `AppleHost`'s wiring and the Swift side. Run: pass. Recorded breaks:
  - each refusal check removed in turn (its test fails);
  - the staged build repeated (`elements_build_the_tree_once` fails);
  - `appear` activating while not running (`appear_activates_only_when_running` fails);
  - the post moved inside the guard (`events_are_raised_after_the_guard` fails);
  - the empty flush answering true (`an_empty_flush_wants_no_frame` fails);
  - `flush_scheduled` left set after a flush (`a_flushed_click_settles_to_rest` fails);
  - the queue run on destroy (`destroy_drops_queued_actions_unrun` fails);
  - `forget_tree` called with `keep_text_in_background` (`background_replaces_the_tree` fails);
  - the report's line dropped (`report_logs_trees_and_assistive` fails);
  - the flush left out of `afterCall` (Swift; task 8's walk fails, recorded there);
  - the flush moved after the drain (Swift; task 9's `a_field_element_activates_the_keyboard` fails, recorded there).
- [ ] **Step 4: Verify.** The host and Apple clippy lines, the Apple tests, the header test, `scripts/build-apple.sh catalyst --check`, `scripts/build-apple-test.sh`, both function-limit lines.
- [ ] **Step 4a: The weak-link check** (design section 11). Build the gallery's archive for both iOS device targets in release (`CARGO_INCREMENTAL=0 cargo build --release --target aarch64-apple-ios -p framebind-gallery-apple`, and the same for `aarch64-apple-ios-macabi`). `nm -u` on each `libframebind_gallery_apple.a`, piped to `command grep -c 'UIAccessibilityTraitToggleButton\|UIAccessibilitySpeechAttributeAnnouncementPriority'`, prints 0; record both lines. Recorded break: the toggle trait read from the bindings' static in place of `symbols.rs`, in place and undone at once (the count is 1). Task 12 runs the check again.
- [ ] **Step 5: Docs** as listed.
- [ ] **Step 6: List the changed and new files for the coordinator.**

**Person-only checks:** none.

### Task 7: The element tree on the Catalyst target (size: M; outside the export queue; after task 6)

**Files:**
- Create: `crates/framebind-apple/tests/elements/main.rs`, `tests/elements/gallery.rs`, `tests/elements/secrets.rs`. `main.rs` is `harness = false`: it runs each check in turn on the main thread, each inside an `autoreleasepool`, and exits non-zero on the first failure with the check's name. It defines its own `app!` with the gallery, declares the exports in an `extern "C"` block, and makes a plain `UIView` with `objc2` 0.6 messages.
- Modify: `crates/framebind-apple/Cargo.toml` (`[[test]] name = "elements"`, `harness = false`; off `target_os = "ios"` its `main` returns at once with a fixed line); docs (step 5): `docs/host-contract.md` §17, `docs/guides/testing.md`.

From task 5 (its note and fix round 1):
- `main` wraps each question and each check in `objc2::rc::autoreleasepool`, so the autoreleased answers (+0) and the elements they hold go when the check ends, and a check of an element's release sees it;
- the classes' registration checks each overridden method's signature only with debug assertions on: run the check binary in a debug build at least once;
- an element released off the main thread leaves its `Weak` unreleased (a leak, by design: the count is not atomic); a check releases an element on another thread and sees the main thread's glue unharmed;
- the element methods' own guards have no host test (no element is made off the main thread): the main-thread check, the dynamic container, `performCustomAction:`'s downcast and ownership, a nil init, and a panic inside a method answering nothing. Each needs a check here with a recorded revert.

- [ ] **Step 1: Write the failing checks:**
  - `home_lists_every_card_as_an_element`;
  - `list_rows_offer_their_swipe_actions`, `a_swipe_action_runs_through_the_app`, `a_custom_action_on_a_gone_row_fails`;
  - `text_page_paragraphs_are_reachable`, `a_dialog_is_a_modal_group`;
  - `announcements_are_spoken_not_listed` (the test binary defines `UIAccessibilityPostNotification` with the C ABI, records it, forwards it through `dlsym(RTLD_NEXT, ...)`);
  - `activation_reaches_the_app`;
  - `a_masked_field_is_secure_bullets`, `a_shown_field_is_read_out`;
  - `no_string_property_holds_the_marker` (a 29-unit marker typed into the password; every string property of every element and every posted notification, masked).
  Run the Catalyst line: each fails before its path exists (record).
- [ ] **Step 2: Build** what the checks need (test code). Run: pass. Recorded breaks, each a revert in a scratch copy of the adapter's file:
  - P5's rule (`text_page_paragraphs_are_reachable` fails);
  - P8's modal answer (`a_dialog_is_a_modal_group` fails);
  - P6's custom actions (`list_rows_offer_their_swipe_actions` fails);
  - P7's filter (`announcements_are_spoken_not_listed` fails);
  - the gone-node answer (`a_custom_action_on_a_gone_row_fails` fails).
- [ ] **Step 3: Release counts, as assertions:** two checks, `a_changed_sync_counts_its_heap_in_release` and `a_flushed_action_counts_its_heap_in_release`, run on the same target with `--release` and `framebind_host::testing`'s counting allocator: one sync with a changed label, and one flush of one action, through the real elements. Each asserts its exact count: the first run records the number, the check then pins it, and a later change fails the run (rule 11, guideline 48). In a debug run the two checks print a fixed line and pass, since `objc2`'s debug checks allocate (verify step 3a). Recorded break: one `NSString` made per element per sync in a scratch copy of `uikit/element.rs` (the sync check fails at its pinned count).
- [ ] **Step 4: Verify.** The Catalyst line, the same line with `--release`, the Apple tests, the Apple clippy lines.
- [ ] **Step 5: Docs** as listed; **Step 6:** list the changed and new files for the coordinator.

**Person-only checks:** none.

### Task 8: The in-app walk and the at-rest check (size: M; in the export queue, right after task 6; approved, design section 13 item 6)

**Files:**
- Create: `apple/FramebindHost/Sources/FramebindHost/iOS/AccessibilityWalk.swift` (`#if os(iOS)`).
- Modify: `HostSceneDelegate.swift` (the walk mode; after 20 s it reads the three `UIAccessibility` flags and calls `session.accessibilityReport(assistive:)`), `Common/HostSession.swift` (that wrapper), `scripts/build-apple.sh`, `scripts/build-apple-test.sh`, `scripts/fixtures/build-apple/`; docs (step 6): `AGENTS.md`, `docs/host-contract.md` §17. No Rust file: the export is task 6's.

**Interfaces:**
- `scripts/build-apple.sh catalyst --check-accessibility`:
  - **First the rest.** 20 s on Home with no accessibility question (20 s more per run), then the report: Rust logs `trees=<n> assistive=<0|1>`, and `build-apple.sh` requires `trees=0` when `assistive=0`. When it fails, a fixed line names the known cause (another app with the Accessibility grant asked).
  - **Then the walk:**
    - it walks `HostView.accessibilityElements` and writes a stable dump of fixed fields (depth, trait bits, frame in whole points, label length or the gallery's own fixed strings, custom actions' count, modal flag);
    - it checks the container chain and hit tests each element's centre;
    - it opens List, Fields and Text by `accessibilityActivate`.
    The dump is compared with `scripts/fixtures/build-apple/accessibility-walk.txt`.

- [ ] **Step 1: Write the failing cases** in `build-apple-test.sh`: a walk output that differs from the fixture (exit 1); `trees=3 assistive=0` before the walk (exit 1); `assistive=1` (exit 0). Run: they fail.
- [ ] **Step 2: Build** the walk, the report call and the route. Run it: exit 0; record the fixture and the reading. Recorded breaks:
  - the flush removed from `afterCall` in a scratch copy of the shell (the walk's List step finds Home still shown);
  - the elements export called at start in a scratch copy (`trees=1`, the check fails).
- [ ] **Step 3: To-verify 13 and 14** from the walk's hit-test lines and the at-rest line.
- [ ] **Step 4: Verify.** `scripts/build-apple-test.sh`, `bash -n` and `shellcheck` on the scripts, both check routes.
- [ ] **Step 5: List the changed and new files for the coordinator,** with the docs of step 6 (the `apple/` row, the Catalyst command row, contract §17).

**Person-only checks:** none.

### Task 9: Text fields (size: M, about 450 lines; item 11 b, decided 2026-12-09; in the export queue after task 8)

**Its slot.** This task edits `HostView.swift`, a queue file, so it is a queue task, right after task 8 and before text-input 10 (item 12, confirmed). It also edits task 7's `tests/elements/` (outside the queue), so it runs after task 7.

**Files** (option b, decided):
- Create:
  - `crates/framebind-apple/src/accessibility/uikit/text.rs`: `TextElement`, a `define_class!` subclass of `Element` that declares `UITextInput`, `UIKeyInput` and `UITextInputTraits` (design 5.6);
  - `crates/framebind-apple/tests/elements/text.rs`: the checks of step 2, with the test doubles `TestTextInput` and `TestHostView`.
- Modify:
  - `uikit/mod.rs` (the swap in the port's sync), `uikit/element.rs` (the class choice by the editing node);
  - `apple/FramebindHost/Sources/FramebindHost/iOS/HostView.swift`: one getter, `@objc(framebindTextInputView) var framebindTextInputView: UIView? { keyInputView }` (queue file);
  - `apple/FramebindHost/Sources/FramebindHost/iOS/AccessibilityWalk.swift` and `scripts/fixtures/build-apple/accessibility-walk.txt` (the walk's field step);
  - `tests/elements/main.rs` (`mod text;`), `tests/elements/secrets.rs`, `ffi/tests/accessibility.rs`, `THIRD-PARTY.md`;
  - `KeyInputView.swift` only if to verify 5 asks for a non-zero size (a 1 × 1 point frame at the origin, design 5.6 point 10);
  - docs (step 5): `docs/host-contract.md` §7 and §11, `docs/status.md`.

**Interfaces** (design 5.6, points 1 to 11):
- **The editing node:** at each sync the port reads the tree's focus; the focus node is the editing node when its role is an editable text input (`TextInput`, `PasswordInput`, `MultilineTextInput`, not read-only). Its element is a `TextElement`; every other node's is an `Element`.
- **The swap:** when the editing node changes, the new object is made before the map is borrowed, the old one moved out under the borrow and released after it. No notification of its own: the focus move's planned `layoutChanged` is resolved to its element after the swap, so the one post (after the export's guard is gone) names the new element.
- **The pull:** a `TextElement` method sends `respondsToSelector:` for `framebindTextInputView` to the host view (its address from `Weak<Shared>`), then the getter, then checks the answer: not nil, `conformsToProtocol:` `UITextInput`, `isFirstResponder`. Any check failing answers as an empty field (design 5.6 point 8). No seventh export: item 10's six stay, and the getter's selector joins item 10's names. `KeyInputView` itself changes only if to verify 5 asks for a size; the constraint it keeps is the line for text-input task 6 (open point 3).
- **Nothing held while forwarding:** the method takes its reads under `try_borrow`, ends every borrow, lowers `busy`, keeps a strong reference to itself (`retain`) for its length, and only then sends the message to `KeyInputView`.
- **Forwarded:** the list of design 5.6 point 6, positions and ranges unchanged; `textInputView` answers `KeyInputView`. **Not forwarded:** label, value, hint, traits (never combined with `KeyInputView`'s), activate, the focus callbacks, `isSecureTextEntry` (the element's own, from the role).
- **Gone target:** design 5.6 point 8; `beginningOfDocument` and `endOfDocument` from `KeyInputView`'s `beginningOfDocument`, or one kept `UITextPosition` with no view; `tokenizer` one kept `UITextInputStringTokenizer` over the element.
- **Ported** from `text_input.rs:189-478` and `context.rs:91-116` (Flutter-derived and AccessKit lines on `text.rs`; `THIRD-PARTY.md` lists it).
- **The test doubles** (`tests/elements/text.rs`): `TestTextInput`, a `define_class!` `UIView` subclass that conforms to `UITextInput`, answers fixed values (a fixed sample text and its own position objects), records each call by name, and can be made first responder or not by a flag; `TestHostView`, a `UIView` subclass with `framebindTextInputView` returning it. The test binary has no Swift and no `KeyInputView`, so the doubles stand in for both.

- [ ] **Step 1: Re-read** `KeyInputView.swift` and the secret traits as text-input tasks 6 to 8 built them, and `HostView.swift` as text-input 3 left it; record drift. Check that a focused field's tree focus is its own text-input node (core `accessibility/mod.rs:150-151`, `:415-417`) on the Fields page's name and password fields; record it. Check that `KeyInputView` is a direct subview of `HostView` at origin (0, 0), held in a stored property (the line for text-input task 6); if not, stop and tell the coordinator.
- [ ] **Step 2: Write the failing checks** in `tests/elements/text.rs` (Catalyst, `harness = false`, through the exports, on `TestHostView`):
  - `a_focused_field_gets_a_text_element` (the name field clicked: its element conforms to `UITextInput`; the email field's does not);
  - `a_focus_move_swaps_both_elements` (Next to the email: the name's element is a plain one, a new object; the email's is a `TextElement`; exactly one `layoutChanged` posted, naming the new `TextElement`);
  - `a_focused_field_element_forwards_text_input` (`textInRange:` on the element reaches `TestTextInput` and answers its sample);
  - `the_element_keeps_its_own_traits` (`TestTextInput` answers traits with the bit `0x800000000000` set: the element's traits lack it, and equal a plain field's);
  - `a_shown_secret_element_is_not_secure` (the shown password: the element's `isSecureTextEntry` false while `TestTextInput` answers true; the masked one: true);
  - `a_gone_target_answers_an_empty_field` (`TestTextInput` not first responder; then a `TestHostView` without the getter: `textInRange:` nil, `hasText` false, `beginningOfDocument` and `endOfDocument` equal, no call reaches `TestTextInput` beyond the getter and `isFirstResponder`);
  - `a_forwarded_edit_flushes_at_once` (an element action is queued first; then `insertText:` on the `TextElement` reaches `TestTextInput`, which calls `framebind_host_accessibility_flush` on the same handle, as `KeyInputView`'s `afterCall` does: the queued action runs inside that call, and no retry hook call follows the element method);
  - `an_unfocused_field_element_has_no_text_input`;
  - `background_drops_the_text_element` (the shown password focused, then `framebind_host_foreground(false)`: the map is empty, and the `TextElement` the test kept answers an empty field).
  D-SEC-20's bullets through the text input are `KeyInputView`'s and stay held by text-input task 8's tests; the doubles here check that the element forwards and adds nothing.
  And in the in-app walk (task 8's `--check-accessibility`, the real `KeyInputView`): `a_field_element_activates_the_keyboard` (the walk activates the name field's element on Fields; when that `afterCall` returns, before any frame, `KeyInputView` is first responder; the walk writes one fixed line, and the fixture holds it).
  Run: each fails first (record). Task 7's two secret checks run again here and cannot fail first.
- [ ] **Step 3: Build.** Recorded breaks, each in place in this task's new code or in a scratch copy of a shared file, undone at once:
  - the swap left out (`a_focus_move_swaps_both_elements` fails);
  - the forward kept when `TestTextInput` is not first responder (`a_gone_target_answers_an_empty_field` fails);
  - the element's traits ORed with the forwarded view's (`the_element_keeps_its_own_traits` fails);
  - `isSecureTextEntry` forwarded (`a_shown_secret_element_is_not_secure` fails);
  - `busy` held across the forward (`a_forwarded_edit_flushes_at_once` fails: the flush answers busy and the action waits for the retry);
  - the map's elements kept at `forget` (`background_drops_the_text_element` fails);
  - in a scratch copy of the shell, the flush moved after the drain (`a_field_element_activates_the_keyboard` fails in the walk: `KeyInputView` is not first responder until the next turn).
- [ ] **Step 4: Verify** (as task 6, with the Catalyst line and `scripts/build-apple.sh catalyst --check-accessibility`).
- [ ] **Step 5: Docs** as listed; **Step 6:** list the changed and new files for the coordinator, with `HostView.swift`'s foreign changes named.

**Person-only checks:** none. To-verify 5 (what VoiceOver says when editing, after the swap and for a shown secret, and whether `KeyInputView` needs a size) waits for a person; item 14 b plans no session.

### Task 10: The Mac's Accessibility API reader (size: M; outside the export queue; can start now; approved, item 7)

**Files:**
- Create: `benchmarks/apple-swiftui/tools/ax-dump.swift`.
- Modify: `benchmarks/README.md`, `AGENTS.md` (the `benchmarks/apple-swiftui` row).

**Interfaces:**
- `ax-dump --pid <pid> [--press <label>] [--repeat <n>]`:
  - built with `swiftc -O` against the macOS SDK into `target/apple/tools/ax-dump`;
  - writes one line per element: depth, `AXRole`, `AXSubrole`, actions, frame rounded to points, title or description, and a value's length (never a value's text);
  - `--press` performs `AXPress`; `--repeat` times n walks;
  - exits 2 with a fixed line unless `AXIsProcessTrusted()`.

- [ ] **Step 1: The grant.** The maintainer gives the terminal the Accessibility permission once (approved, item 7) and removes it after task 11.
- [ ] **Step 2: Write the failing check:** on the SwiftUI twin's Home (`scripts/build-apple.sh twin --release`), the dump must hold the Home card titles of `HomePage.swift` and no value text; without the grant, exit 2. Record that it cannot run before the tool exists, then a recorded break (a wrong role name drops the titles' lines).
- [ ] **Step 3: Build** the tool; dump Home, List, Fields and Text of the twin.
- [ ] **Step 4: Verify.** `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer xcrun swiftc -O -warnings-as-errors benchmarks/apple-swiftui/tools/ax-dump.swift -o target/apple/tools/ax-dump` exits 0 with no warning; the step 2 check passes; the no-grant run exits 2.
- [ ] **Step 5: To-verify 6** after task 6: read the gallery the same way.
- [ ] **Step 6: Docs; list the changed and new files for the coordinator.**

**Person-only checks:** the grant and its removal.

### Task 11: Rule 17: the tree and its cost against the SwiftUI twin (size: M; after tasks 6, 8 and 10; approved, item 7)

**Files:**
- Create: `scripts/ax-compare.ts`, `scripts/ax-compare.test.ts`, `scripts/fixtures/ax-compare/` (two hand-written dumps), `benchmarks/results/apple/<date>-catalyst-accessibility.md`.
- Modify: `benchmarks/README.md`; `scripts/compare-apple.sh` only once slice B's task 16 has built it.

- [ ] **Step 1: Write the failing tests** (`ax-compare.test.ts`: the fixtures' known differences); `bun test scripts/`: fails.
- [ ] **Step 2: Build** the reader. Run: pass.
- [ ] **Step 3: Measure,** release against release, in turns, three runs each: the parity report per page; a full walk's time (`--repeat 10`); the app's CPU over the ten walks; `footprint` before and after; 20 s at rest after.
- [ ] **Step 4: Results file** with the Mac's limits; a measure behind the twin is an open defect (rule 17).
- [ ] **Step 5: List the changed and new files for the coordinator.**

**Person-only checks:** the grant (task 10).

### Task 12: The closing docs (size: S; after tasks 1 to 9) and Task 12b: one Robo run (size: S; after tasks 6 and 8; approved, item 8)

**Task 12 files:**
- `docs/status.md`, `docs/decisions.md` (statuses);
- `docs/host-contract.md` (§11, §17, §18);
- `docs/architecture.md` (§2: no new thread; §14; §15), `docs/README.md`;
- the iOS design's head (a dated note naming the design's section 12);
- `AGENTS.md` (rule 9's `unsafe` list; the map and command rows);
- `CHANGELOG.md`, this plan;
- the BSD notice (design 5.2, section 13 item 16):
  - `docs/guides/building-an-app.md`, a new §1.7 "Third-party notices": an app that ships the Apple host carries the Flutter engine's BSD notice and AccessKit's MIT notice, as `crates/framebind-apple/THIRD-PARTY.md` holds them, in its own notices (an about screen or a notices file in its bundle); `docs/host-contract.md` §11's iOS line points to it;
  - the gallery's bundle carries no notice file: the maintainer declined a copy line in `scripts/build-apple.sh` (2026-12-09; docs only). `docs/status.md` records it, and `THIRD-PARTY.md` and §1.7 stay.

- [ ] **Step 1:** the docs, each changed sentence checked against the code; `scripts/check-doc-facts.sh` exit 0.
- [ ] **Step 1b:** the weak-link check of task 6 step 4a again, on the final tree.
- [ ] **Step 2: To-verify 1:** the gallery's release archive and app with the adapter against the commit before task 3, and its clean build time, in a scratch copy of the workspace (stop at 6 GiB free; else "not measured").
- [ ] **Step 3:** the whole "Verify a change", with 3a, 7a and 9a; failures reported as printed.
- [ ] **Step 4:** the to-verify table: each result, "needs a device" or "waits for a person", into `docs/status.md`.
- [ ] **Step 5:** list the changed and new files for the coordinator.

**Task 12b files:** `scripts/lab-ios.sh`, `scripts/lab-ios-test.sh` (stub `gcloud`), `benchmarks/results/apple/<date>-robo.md`.

- [ ] **Step 1:** to-verify 15 (`gcloud firebase test ios models list`, read-only) and 3 (the iOS Robo command; whether an ad-hoc-signed `.ipa` is taken) from Google's documentation.
- [ ] **Step 2:** `lab-ios-test.sh` first (fails), then `lab-ios.sh`, which takes `target/apple/ios/Framebind Gallery.ipa` from `scripts/build-apple.sh ipa --release` and prints the command (`--run` runs it), as `scripts/lab-energy.sh` does. Both start with `set -euo pipefail` (guideline 77); `bash -n scripts/lab-ios.sh scripts/lab-ios-test.sh` and `shellcheck scripts/lab-ios.sh scripts/lab-ios-test.sh` pass with no finding. Recorded break: the Robo test type dropped from the printed command (`lab-ios-test.sh` fails; the type's flag is the one step 1 reads in Google's documentation).
- [ ] **Step 3: One run** (one of the 5 daily physical runs, approved): the crawl graph's screens and actions, the pages reached, to-verify 4.
- [ ] **Step 4:** list the changed and new files for the coordinator.

### Task 13: The AccessKit issue drafts (size: S; outside the export queue; can start now; decided, item 15)

**Files:** `docs/specs/2026-12-08-accesskit-ios-issue-drafts.md` (new).

- [ ] **Step 1:** one draft per gap of `accesskit_ios` 0.3.0 the probe found (design 4.2): P5 (a text-only scroll view becomes an unlabelled leaf), P6 (extra actions are not custom actions), P7 (announcements are listed as zero-size elements), P8 (a modal dialog is neither modal nor a group). Each holds the tree shape (an `accesskit` snippet), what UIKit shows, and the proposed change; plain words, no project-private names beyond "a UI toolkit".
- [ ] **Step 2:** list the file for the coordinator. The maintainer reads and posts them; nothing is filed by an agent.

## Order and parallel work

**The export queue** (the maintainer's order, 2026-12-08, confirmed on 2026-12-09, section 13 item 12), one task at a time:
1. text-input 5 (done, `4aa49c30`), 6, 7, 8 (8b only if its to-verify 8 fails) and 9;
2. text-input 3 (the Mac's two-finger swipe Back);
3. **accessibility 6, 8 and 9** (task 9 edits `HostView.swift`, so it is a queue task);
4. text-input 10.

The look plan's task 8 takes the next free slot once look tasks 1, 2, 4 and 7 are done, never beside another queue task. Task 6 reads `afterCall` and `onFrame` as text-input 5 to 9 and 3 left them, and puts the flush in front of the drain; text-input 3 keeps nothing for accessibility.

| Order | Task | Size | Starts after | Slot | Shares files with |
| --- | --- | --- | --- | --- | --- |
| 1 | Dependencies and notices | S | look 6d's commit (`4ede2577`, done) and a clean lock (one lock writer at a time) | outside | `Cargo.toml`, `Cargo.lock` with text-input 8 and look 7; `crates/framebind-apple/Cargo.toml` with text-input 8 (lines added); `docs/decisions.md` (lines changed in D-IOS-04, D-IOS-15, D-SCOPE-11, D-IOS-08, D-IOS-16) |
| 2 | Pacing in `framebind-host` | S | now (item 5 a) | outside | `framebind-android/src/accessibility/`; the first-frame-latency plan's F4 if it runs |
| 3 | The mapping | M (650) | 1; its `lib.rs` line timed by the coordinator | outside | `lib.rs` (one line) |
| 4 | The glue | M (450) | 2 and 3 | outside | `accessibility/mod.rs` with 3 and 5 (this slice only) |
| 5 | Element classes and notifications | L (700) | 4 | outside | none outside this slice |
| 6 | Exports and the shell | L | 5; the queue slot after text-input 3 | queue | every queue file |
| 7 | The Catalyst element test | M | 6 | outside | `crates/framebind-apple/Cargo.toml` (lines added) |
| 8 | Walk and at-rest check | M | 6 (next in the queue) | queue | `scripts/build-apple.sh`, queue files |
| 9 | Text fields | M (450) | 7 and 8 (next in the queue, before text-input 10) | queue | `HostView.swift` (the getter; text-input 10 edits it after); `tests/elements/` with 7; `AccessibilityWalk.swift` and its fixture with 8; `KeyInputView.swift` only if to verify 5 asks |
| 10 | The AX reader | M | now | outside | `benchmarks/README.md`, `AGENTS.md` (lines added) |
| 11 | The comparison | M | 6, 8, 10 | outside | `scripts/`, results |
| 12 | Closing docs and verify | S | 1 to 9 | outside | the shared docs; `docs/guides/building-an-app.md` |
| 12b | One Robo run | S | 6, 8 | outside | `scripts/` (new files) |
| 13 | Issue drafts | S | now | outside | none |

**Outside the queue, now:** tasks 1, 2, 10 and 13 (task 1 once its clean-lock gate passes); then 3, then 4 (after 2 and 3) and 5 (they build `framebind-apple`, so a test run may compile a queue task's half-written change: run when the queue task's files compile, and report a failure there). Tasks 2 to 5 are done before task 6's slot comes, so the slot holds only the exports and the shell.

## Open points for the coordinator

1. **Ruling on `lib.rs`:** task 3 adds one `mod accessibility;` line to `lib.rs`, started only between two queue tasks; the coordinator times it.
2. **The maintainer's answers of 2026-12-09** (design section 13; nothing is open): 5 a, the pacing moves into `framebind-host`; 10 approved, the six export names, the hook's type and the getter's selector `framebindTextInputView`; 11 b, forwarded to `KeyInputView` through that getter, no seventh export; 12 confirmed; 14 b, no person's session, D-IOS-04 stands; and no BSD notice file in the gallery's bundle, docs only.
3. **The line for the text-input plan's task 6** (sent by the coordinator to the text-input task 6 agent on 2026-12-09, while that task is being built; this plan does not edit that file), under task 6's `KeyInputView` interface: "`KeyInputView` stays a direct subview of `HostView` at origin (0, 0), held in a stored property of `HostView` (`keyInputView`), so the accessibility slice's task 9 can return it from an `@objc` getter on `HostView`; its size may change in that task if a VoiceOver reading asks for it (accessibility design 5.6 points 4 and 10)."
4. **Not verified:** what the full adapter adds to the gallery (only a toy skeleton measured: +46,603 B; task 12 step 2); Robo's use of the tree and the device models; everything a person with an assistive technology must read (to verify 5, 7, 8, 9, 10); which conformance check UIKit makes for a text input, and what VoiceOver says after the element swap (to verify 5).
5. **The gallery's bundle carries no notice file** (the maintainer, 2026-12-09: docs only). `THIRD-PARTY.md` and the guide's §1.7 tell app authors to carry the notice.

## Plan revisions

- **2026-12-08, after review 1 and its re-review:** each item fixed (the design's section 14).
- **2026-12-08, the maintainer's decisions:** option c replaces the vendored `accesskit_ios`; tasks rewritten (1 dependencies, 3 mapping, 4 glue, 5 elements, 6 exports, 7 Catalyst test, 8 walk, 9 text fields, 10 reader, 11 comparison, 12 and 12b closing and Robo, 13 issue drafts). Kept: the queue (`flush_scheduled`, `busy` and its retry), rule 11's tests, the at-rest check. Still open, as proposals: the six export names (item 10) and the queue order (item 12).
- **2026-12-09, after review 2 and the maintainer's decision on porting:** each of review 2's 20 items fixed (the design's section 14, "Review 2" table); item 16 recorded as decided; the five open items rewritten to be answered in one line each, with cost and recommendation.
- **2026-12-09, the maintainer's answers:** 5 a, 10 approved, 11 b, 12 confirmed, 14 b; the bundle copy declined (task 12's step 1a and its open point removed). Tasks 2, 4, 6 and 9 no longer wait for an item; task 9 is a queue task after task 8.

## Execution notes

### Task 10 (2026-12-09)

Files: `benchmarks/apple-swiftui/tools/ax-dump.swift` (new); `scripts/ax-compare.ts`, `scripts/ax-compare.test.ts`, `scripts/fixtures/ax-compare/` (new: four hand-written dumps `gallery-fields.ax`, `twin-fields.ax`, `gallery-list.ax`, `twin-list.ax`, and five recorded: `real-twin-home.ax`, `real-twin-list.ax`, `real-twin-fields.ax`, `real-twin-text.ax`, `real-gallery-before-adapter.ax`); lines added to `AGENTS.md` (a "Mac tree reader" Commands row and words at the end of the `scripts/` row) and `benchmarks/README.md` (one bullet). The `benchmarks/apple-swiftui` map row of `AGENTS.md` and the SwiftUI twin bullet of `benchmarks/README.md` hold other changes and were left alone.

Departures from the plan:
- The reader and comparison of task 11's step 1 (`ax-compare.ts` and its test) were written with this task, at the maintainer's request; task 11's measuring steps are not done.
- `ax-dump` has a fourth option, `--self-test`, which checks the line format and the walk on a fake tree with no grant and no app (it is the test of the "no secure value is read" rule). The line has an eighth column, `flags` (`modal`, `disabled`), for a dialog's modality (design section 8).
- The Accessibility grant was already present for this session's terminal (`AXIsProcessTrusted()` returned true), so the dumps of the installed twin are real recordings, not hand-written. The no-grant exit was checked by running the binary under `launchctl submit` (launchd, outside the terminal's grant): `LastExitStatus = 512` (exit 2) and the fixed line on stderr. The job was removed.

Tests first:
- Before the tool existed: `<unknown>:0: error: error opening input file 'benchmarks/apple-swiftui/tools/ax-dump.swift' (No such file or directory)` from `swiftc`.
- Before `ax-compare.ts` existed: `error: Cannot find module './ax-compare.ts' from '/Users/mirza/Documents/Memento-/framebind/scripts/ax-compare.test.ts'`.
- The secure-field count test, before its code: `error: expect(received).toEqual(expected)` at `expect(report.secureCounts).toEqual({ gallery: 2, twin: 1 })` (`(fail) secure fields with no title > are compared by count`).
- The Swift self-test was written together with the tool (it is a mode of the tool), so it could not fail first; each of its checks has a recorded break below.

Recorded breaks (each made in the new file, seen failing, undone; the file then equal to the saved copy):
- `ax-compare.ts`: the value-text refusal removed (`refuses a value column that holds text` fails); `windowElements` keeping every line (9 fail, among them `keeps only the window's elements`); the custom action regex changed (`reads a custom action's name` and 2 more fail); the secure title comparison off (`reports a field secure in one app`, `prints the page, the counts and each difference`); the modal count ignored (`reports a dialog modal in one app`, `reports each page triple and counts the differences`); the two sides swapped (`names the elements only one app has` and 2 more); the secure count ignored (`are compared by count`); the depth check off (`refuses a depth that jumps down two levels`); the action comparison off (6 fail, among them `names the actions only one app has`).
- `ax-dump.swift`: a secure field's value read (`a secure field's value is not read`, `a secure field's line holds no text and no length`, `a secure field's line`); the menu bar's role name wrong (`the menu bar's items are not walked`); a character added to a text value's count (`a text value prints its length`); the comma replacement removed (`actions are sorted, commas replaced`); the depth limit raised (`a tree deeper than the limit is cut and marked`).

Findings:
- A SwiftUI static text carries its text as `AXTitle`, so the title column holds the page's visible labels, which is not a value. A text field's title is empty on the twin's Fields page; the fields are compared by count (the report's `secure fields:` line).
- A custom action reads `Name:Delete Target:0x0 Selector:(null)` on the twin's List rows (the form `customActionName` takes apart), and the list holds `Delete` twice per row; the reader treats actions as a set.
- The twin needs about 10 s after launch before its tree is complete (a dump 5 s after launch of `--open fields` held 74 elements, one 10 s after 67; `--open list` showed another page at 5 s). A second launch less than about 3 s after the first one's `pkill` opened the Home page instead of the named one.
- `--press` on a sidebar row of the twin did not select the named page: `--press List` showed the Lab page, and the second press in one session ended the app. The recorded dumps were made by launching the twin with `--open <page>` instead. The cause is not investigated.
- The installed gallery (built before the adapter) shows a window with no elements: 10 elements in all (the window's buttons and title text). Its dump is `real-gallery-before-adapter.ax`; compared with the twin's Home, only the twin has every control (`AXButton "Reset"` among them).
- Walk times of the twin (release build, one walk of 84 to 86 elements): 170 ms for the first walk, 48.5 ms per walk over `--repeat 10`.

Not verified: reading the Catalyst gallery with the adapter (to verify 6, after task 6); a text field holding typed text (the self-test covers the rule; no real field with text was dumped); `AXModal` on a real dialog (no dialog was open).

Fix round 1 (2026-12-09, after the review):
- Rule 7 scope: the title column holds on-screen text in full (a SwiftUI or Catalyst static text carries its text there), so `ax-dump` now reads only a process whose `NSRunningApplication` bundle identifier is `dev.framebind.gallery`, `dev.framebind.swiftuitwin` or `dev.framebind.swiftuitwin.mac`; any other process (a pid with no bundle identifier too) exits 1 with a fixed line. The gate comes after the grant check, so a run with no grant still exits 2. The header, the "Mac tree reader" row of `AGENTS.md` and the `benchmarks/README.md` bullet say it. Self-test checks: the three apps are read; Finder, `dev.framebind.gallery.other` and no identifier are refused.
- A hostile app could crash the tool: `Int(_:)` traps on NaN, infinity and an out-of-range number. `roundedFrame` now returns nil for such a part and the frame prints as `-`. Self-test checks for NaN, positive and negative infinity and 1e300.
- The test names over 8 words in `ax-compare.test.ts` are shortened (the break list above uses the new names).
- New tests: the CLI's exit codes through `Bun.spawnSync` (0 for the same page, 1 for the Fields fixtures, 2 for a missing file, 2 for a malformed dump); the reader refuses a flag other than `modal` or `disabled` and a carriage return. A self-test check for the `AXSecureTextField` role branch (value unread, prints `*`). `walk` reads `children()` once at the depth limit; `tools/ax-dump.swift` is named in the `benchmarks/apple-swiftui` row of `AGENTS.md` (Edit tool, my words only).
- Tests first: `refuses an unknown flag` and `refuses a carriage return` failed (`error: expect(received).toThrow(expected)`) before the code; the CLI tests passed on the existing code and have recorded breaks. The new Swift checks were written with their code (a mode of the tool).
- Recorded breaks: flag check off (`refuses an unknown flag` fails); carriage return check off (`refuses a carriage return`); the exit for differences set to 0 (`exits 1 for the Fields fixtures`); the error exit set to 1 (`exits 2 for a missing file`, `exits 2 for a malformed dump`); the gate allowing every identifier, and allowing a `dev.framebind.` prefix (`another app is refused`, `a name that only starts like the gallery is refused`); the NaN guard and the range guard removed (the self-test traps, exit 133); the secure-role branch removed (`a field with the secure role has its value unread`, `a field with the secure role prints *`). The single read of `children()` has no check: it removes a repeated read, not a behaviour.
- Results: `bun test scripts/` 224 pass, 0 fail; `swiftc -O -warnings-as-errors` exit 0; `ax-dump --self-test` prints `ax-dump: self-test passed (26 checks)`; a real dump of the installed twin (`--open fields`, 10 s after launch) passes the gate (`# walks=1 elements=67`, exit 0); Finder's pid exits 1 with `ax-dump: refused: this tool reads only the gallery and the SwiftUI twin, because its title column holds on-screen text in full.`; the no-grant run under launchd still ends with `LastExitStatus = 512`.

### Task 2 (2026-12-09)

Files, change A (a pure move, rule 61; the diff is the constants' lines out of `framebind-android/src/accessibility/mod.rs` and into the new file, plus the imports):
- new: `crates/framebind-host/src/accessibility_pacing/mod.rs` (at this change only the module doc and the three constants, their doc comments word for word; `pub` is the one forced difference, since a constant used from another crate is public);
- `crates/framebind-host/src/lib.rs`: one `pub mod accessibility_pacing;` line;
- `crates/framebind-android/src/accessibility/mod.rs`: the three constants removed, two `use framebind_host::accessibility_pacing::...` lines added (then `pub use` for `DEFAULT_INTERVAL_MS`, which `host/mod.rs` links to);
- `docs/architecture.md` §14: the file in row `DEFAULT_INTERVAL_MS`, `MAX_INTERVAL_MS` changed from `framebind-android/src/accessibility/mod.rs` to `framebind-host/src/accessibility_pacing/mod.rs` (one path in one row, a word edit; no foreign change is on that line). `scripts/check-doc-facts.sh` failed on 3 problems after the move (`is not defined in crates/framebind-android/src/accessibility/mod.rs` for `DEFAULT_INTERVAL_MS`, `MAX_INTERVAL_MS` and `MAX_PENDING`; row `A11y MAX_PENDING` says "same") and passes with this path.

Files, change B (the refactor):
- `crates/framebind-host/src/accessibility_pacing/mod.rs` (`Pacing`, `PendingEvents<E>`), `accessibility_pacing/tests.rs` (new);
- `crates/framebind-android/src/accessibility/mod.rs`: `A11y` holds `pacing: Pacing` and `pending: PendingEvents<QueuedEvents>`; `Built` is gone; `Activation` takes `pacing` and, under `cfg(test)`, `last`; `due` is gone; `sync`, `deadline_ns`, `send`, `forget_tree`, `take_events` and `queue` call the new types; `deactivate` keeps its body;
- `crates/framebind-android/src/accessibility/tests.rs`: two import lines (`MAX_PENDING`, `AccessibilityChange`, which `use super::*` no longer brings) and the three lines of `initial_tree_comes_from_the_app` that built a `Built` (now a `Pacing` and a `last`; its assertions are the same); no test name, count or other body changed;
- `crates/framebind-android/src/host/mod.rs`: one doc link, `crate::accessibility::DEFAULT_INTERVAL_MS` to `framebind_host::accessibility_pacing::DEFAULT_INTERVAL_MS` (outside the plan's file list; the old path is private now);
- docs: `docs/decisions.md` (D-A11Y-08, after D-A11Y-07), `docs/host-contract.md` §11 (one sentence on the Android line) and §20 (the new file in the platform-neutral list), `docs/architecture.md` §14 row path (change A) and the Android adapter bullet (one sentence), `AGENTS.md` (the `framebind-host` row: words added), `crates/framebind-host/src/lib.rs` (the crate doc names the module).

Departures from the plan:
- `Pacing::reset` (everything but the interval, for `deactivate`) was built and tested first, then removed: Android's `deactivate` keeps `*self = A11y::default()` and the interval, so `reset` had only a test caller (rule 93). Its test `a_reset_keeps_only_the_interval` went with it (it was red first and had a break).
- `Built` could not stay: Android's `initial_tree_comes_from_the_app` built it, so that one test construction changed (above). "Unchanged tests" holds for every name, count and assertion.
- `PendingEvents::{len, is_empty, clear}` are public and Android's tests are their only callers (`a11y.pending.len()`, `.is_empty()`, `.clear()` at tests.rs lines 173, 231 and 521). They are the queue's ordinary surface (clippy wants `is_empty` beside `len`), not marked test-only; a review that reads rule 93 strictly can make them `#[cfg(test)]` only if the test bodies change, which this task did not do.
- Two guards are equivalent mutants (the table below): `!self.active ||` in `should_send` and `self.active &&` in `deadline_ns` are redundant given the invariant that `last_sent_ns` is `Some` only while active (`sent` guards it, `forget_tree` clears it). Kept, since the plan says the exact rules stay.
- The scratch folder `.../scratchpad/t2` was deleted by another session while this task ran, so the saved copy of change A's diff and the baseline name list were lost; the check of A by diff is the 47-line `git diff` described above (the constants out, the imports in, one line in `lib.rs`), and the names after A were compared against the baseline before the folder went (`SAME_NAMES`).

Tests first: the file `accessibility_pacing/tests.rs` (23 tests) was written with `mod.rs` holding only the constants and `#[cfg(test)] mod tests;`. `CARGO_INCREMENTAL=0 cargo test -p framebind-host --lib accessibility_pacing`:
- `error[E0425]: cannot find type `Pacing` in this scope` (`crates/framebind-host/src/accessibility_pacing/tests.rs:10:16`);
- `error[E0433]: cannot find type `PendingEvents` in this scope` (`tests.rs:206:23`);
- `error: could not compile `framebind-host` (lib test) due to 12 previous errors`.
One test was added after the types, because a break survived: `a_send_while_inactive_is_not_noted` (its line is in the table).

Recorded breaks, each made in `accessibility_pacing/mod.rs` and undone by restoring the saved copy (checked equal), `cargo test -p framebind-host --lib accessibility_pacing`:

| Break | Failing lines |
| --- | --- |
| drop-oldest removed (`pop_front` line deleted) | `pending_events_are_bounded ... FAILED`, `a_full_queue_allocates_nothing ... FAILED` |
| interval clamp removed (`contains` replaced by `true`) | `an_interval_outside_the_bound_is_ignored ... FAILED` |
| `>=` made `>` in the due test | `a_routine_change_waits_one_interval ... FAILED`, `a_zero_interval_sends_every_change ... FAILED` |
| an urgent change made to wait | `an_urgent_change_never_waits ... FAILED` |
| `forget_tree` keeps the last send | `forgetting_the_tree_keeps_count_and_interval ... FAILED` |
| `sent` notes a send while inactive | `a_send_while_inactive_is_not_noted ... FAILED` (survived until that test was added: 23 passed before) |
| the clock-went-back case removed | `a_clock_that_went_back_starts_afresh ... FAILED` |
| `saturating_add` made `+` | `a_late_deadline_saturates ... FAILED` |
| `reset` drops the interval (the removed method) | `a_reset_keeps_only_the_interval ... FAILED` |
| `Debug` prints a wrong count | `debug_prints_the_count_alone ... FAILED` |
| an empty `take` allocates | `a_full_queue_allocates_nothing ... FAILED` |
| `clear` does nothing | `clearing_drops_what_waits ... FAILED` |
| `tree_built` does not activate | `a_built_tree_counts_and_activates`, `a_routine_change_waits_one_interval`, `the_deadline_is_an_interval_after_the_send`, `a_late_deadline_saturates` `... FAILED` |
| `!self.active \|\|` removed from `should_send` | all 23 passed (equivalent mutant) |
| `self.active &&` removed from `deadline_ns` | all 23 passed (equivalent mutant) |

Verify (all from `framebind/`, `CARGO_INCREMENTAL=0`):
- before: `cargo test -p framebind-android -p framebind-host`: android 218 passed, host 321, doc-tests 1 and 7 and 6 and 1 (554 tests ok in all);
- after change A: the same counts, and the sorted names equal to the baseline's (`SAME_NAMES`); `scripts/check-doc-facts.sh`: 3 problems before the row's path moved, then `156 rows, 197 constants agree`;
- after change B: android 218 passed, host 344 passed (321 plus the 23 new `accessibility_pacing::tests`), doc-tests the same, 577 ok in all;
- host clippy line: `Finished` (exit 0, no warning); NDK clippy line: `Finished` (exit 0); both function-limit lines: `Finished` (exit 0); `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`: exit 0; `cargo fmt --check`: exit 0; `scripts/check-size.sh`: exit 0; `scripts/check-doc-facts.sh`: `check-doc-facts: 156 rows, 197 constants agree`; the Gradle unit-test line: `BUILD SUCCESSFUL`; `scripts/build-android.sh debug`: `BUILD SUCCESSFUL` and the APK path printed.
- Not run: `cargo test --workspace`, `cargo deny check`, the Apple clippy lines (nothing in task 2 reaches them; `framebind-apple` does not use the new module).

Fix round 1 (2026-12-09):
- The doc of `A11y::set_interval_ms` said an interval outside 0..=1 s "is ignored"; the code takes it as 100 ms (`DEFAULT_INTERVAL_MS`). The doc now says "taken as 100 ms". The test `an_interval_outside_the_bound_is_ignored` is renamed `an_out_of_bound_interval_becomes_the_default`, with the message `"{bad} ms becomes the default"`.
- `Pacing::is_active` was called only by the host's own tests: it is `#[cfg(test)] pub(crate)` now, and the type doc no longer links it ("While no service has asked for a tree, nothing waits either.").
- `PendingEvents::clear` is removed (len and is_empty stay). Its one caller, `framebind-android/src/accessibility/tests.rs` line 525 in `node_queries_send_no_held_change`, is now `drop(m.a11y.pending.take());`: one test-body line changed, the assertions after it are the same. `clearing_drops_what_waits`, the host test of `clear`, is removed with it, so the host count is 343 (344 minus that test) and the rename is the only other change in the names. This replaces the departure above about `len`, `is_empty` and `clear`: `len` and `is_empty` stay public as the queue's ordinary surface.
- The message of `a_paced_frame_allocates_nothing` reads "each frame owes a deadline and sends nothing".
- D-A11Y-08's Decision and host-contract §11 now say "Android's `A11y` uses them; the Apple wrapper (plan task 4) is not built." in place of the Apple host using them.
- The intermediate `pub use ...::DEFAULT_INTERVAL_MS` that change A left in `framebind-android/src/accessibility/mod.rs` was removed in change B (the constant is reached by its `framebind_host` path; `host/mod.rs`'s link was changed for it).
- Verify (`CARGO_INCREMENTAL=0`): `cargo test -p framebind-host -p framebind-android`: 218 passed (android), 343 passed (host), doc-tests 1, 7, 6 and 1 passed; host clippy line `Finished` (the first run of the NDK line failed once with `rustup target install aarch64-linux-android` and `could not compile proc-macro2`, while the target is installed; the same line run again alone: `Finished`); host function-limit line `Finished`; `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`: `Generated .../accesskit_android/index.html and 16 other files`, exit 0; `cargo fmt --check`: exit 0; `scripts/check-doc-facts.sh`: `155 rows, 196 constants agree`. No APK build: the only non-test code changes are two doc lines and `#[cfg(test)]` on one method, and the removal of `clear`, which no non-test code called.

### Task 13 (2026-12-09)

File: `docs/specs/2026-12-08-accesskit-ios-issue-drafts.md` (new): four drafts, each a title and a body of plain text for the maintainer to paste: P5 (a text-only scroll view), P6 (extra actions and `Node::custom_actions`), P7 (announcements listed as elements), P8 (a modal dialog). Nothing is filed; `gh` and the network were not used.

How the drafts were checked:
- every snippet was compiled against `accesskit` 0.25.2 in a scratch crate (`cargo check --offline`, `Finished`); the crate was deleted;
- each cause was read in `accesskit_ios` 0.3.0's source (`filters.rs`, `node.rs`, `event.rs`; the extracted crate in the cargo registry) and `accesskit_consumer` 0.39.3's `common_filter`, and is named in the draft;
- each "what UIKit shows" line is a probe row (design 4.2, P5 to P8); a line that comes from the source says "from the source";
- the bodies hold no project name, plan or decision id, and none of "will", "should", "yet", "soon" or an em dash (a `grep` of the bodies printed nothing).

Departures: draft 2 also names `Node::custom_actions` and `Action::CustomAction`, which the probe did not use: the 0.3.0 source reads neither (its only mention is the `NON_SCROLL_ACTIONS` list), and the draft says so. Draft 4 states as an open question that `accessibilityViewIsModal` on an element object is not verified. The offer of a patch at the end of each draft is the maintainer's to keep or delete.

Not verified: that none of the four gaps has an open issue already (not searched); what VoiceOver says for any of them.

Fix round 1 (2026-12-09):
- Draft 4 (the modal dialog): the intro said the elements behind the dialog "stay reachable" and that entering it does not announce its title, which are VoiceOver readings. It now says "UIKit reports it as neither modal nor a group, so nothing hides the elements behind it."
- Draft 1 (the text-only scroll view): the intro said the text inside it "is not reachable"; it now says "The text inside it is not listed as an element." The review's line named draft 1 and "about line 167", which is draft 3's place; I read the two instructions as these two wordings, which are the two that stated a reachability claim in the intro. Drafts 2 and 3 are unchanged.
- The bodies were searched again for project names, decision ids, "will", "should", "yet", "soon" and em dashes: nothing found.

### Task 1 (2026-12-09)

Files: the root `Cargo.toml` (two workspace pins, each with its comment: `objc2-core-foundation` `=0.3.2` and `objc2-ui-kit` `=0.3.2`, both `default-features = false`), `Cargo.lock`, `crates/framebind-apple/Cargo.toml` (the `cfg(target_vendor = "apple")` and `cfg(target_os = "ios")` dependency tables of the task), `crates/framebind-apple/THIRD-PARTY.md` (new), `AGENTS.md` (the `crates/framebind-apple` row's "Uses" cell only), `docs/decisions.md`, this plan. `fuzz/Cargo.lock` did not change.

- Gate: `git diff --quiet -- Cargo.lock fuzz/Cargo.lock` exited 0 before the first edit.
- `Cargo.lock` diff: one new package, `objc2-ui-kit` 0.3.2 (dependencies `bitflags`, `objc2`, `objc2-core-foundation`, `objc2-foundation`), and the `framebind-apple` entry gains `accesskit`, `accesskit_consumer`, `objc2-core-foundation`, `objc2-foundation` and `objc2-ui-kit`. No version moved; `objc2-core-foundation` 0.3.2 and `dispatch2` 0.3.1 are unchanged; no `block2`, no `objc2` 0.5.
- Notice texts: `LICENSE-MIT` and `LICENSE.chromium` were fetched at AccessKit commit `6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8` and compared with `cmp` against `vendor/accesskit_android/`: both equal (no output, exit 0). The download was deleted. `THIRD-PARTY.md` is built from the vendored files, so its two fenced texts are byte-equal to them.
- `docs/decisions.md`: D-IOS-21 and D-SEC-23 did not exist in the file and are written (the plan said "D-IOS-21 and D-SEC-23" without saying they were missing); D-IOS-04's decision line, D-SCOPE-11's decision, D-IOS-08's cost and D-IOS-16's "to verify" now name D-IOS-21 with a dated note; D-IOS-15's status is "Superseded by D-IOS-21 (2026-12-08)". D-SEC-23's "Rejected" line says the design lists the chosen option only: the other options of item 9 are not in the design.
- Other docs that still name `accesskit_ios` or D-IOS-15 as in force (`docs/README.md:72`, `flutter-parity.md`, `framework.md:125`, `host-contract.md:315`, `parity-completion.md`, `roadmap.md`, `status.md`) are not in task 1's file list; task 12's docs round covers them.
- `cargo` reports `warning: unused dependency` for `accesskit_consumer` on the host and for `accesskit_consumer` and `objc2-ui-kit` on the iOS targets, a manifest lint, not a compiler warning and not an error under `-D warnings`. It goes away when tasks 3 and 5 use the crates.
- Verify: `cargo deny check` printed "advisories ok, bans ok, licenses ok, sources ok"; `scripts/check-target-deps-test.sh` 63 checks passed; `scripts/check-target-deps.sh` ok for all six targets; the host clippy line, both Apple clippy lines and `CARGO_INCREMENTAL=0 cargo test -p framebind-apple` (278, 11, 3 and 3 passed) pass; `cargo tree -p framebind-apple -e normal` on the Mac host lists `accesskit_consumer` and no `objc2-ui-kit`, and for `aarch64-apple-ios-macabi` lists `objc2-ui-kit` 0.3.2 and `objc2-core-foundation` 0.3.2; `scripts/check-doc-facts.sh` printed "155 rows, 196 constants agree".
- Other slices' edits broke some runs (look 7b's widgets, look 7c's core, look 8's `framebind-apple`); each run was repeated until the tree built, and the results above are the passing runs. `cargo fmt --check` reports a diff in `crates/framebind-apple/tests/header.rs`, a file of look task 8; none in this task's files.
- Tests first: this task adds no code, so there is no test to see failing; the checks above are its tests.

### Task 3 (2026-12-09)

Files (all new, in `crates/framebind-apple/src/accessibility/` unless a path says otherwise): `mod.rs` (the module doc, one `#![cfg_attr(not(test), expect(dead_code, unused_imports, ...))]` and `mod mapping;`), `mapping/{mod,traits,filter,frames,events}.rs`, `mapping/tests/{mod,gallery,shapes}.rs` (59 tests). Edited: `src/lib.rs` (the one line `#[cfg(target_vendor = "apple")] mod accessibility;`, added with the Edit tool after a re-read, above `mod back;`; nothing else of that file), `THIRD-PARTY.md` (the ported-files table), this plan. No other queue file was touched. `framebind-core` and `framebind-gallery` are unchanged. No new dependency: the tests build the gallery in an `App` with the crate's fixture font, as Android's tests build theirs.

Reference read: `accesskit_ios` 0.3.0 `.crate` from `static.crates.io` into the scratch folder, SHA-256 `148b2c5cfd95dda1e5206d1b992125edfbb2a22e01d760ef82ff27a0271e718f` (equal to the design's preamble). Heads read: `adapter.rs`, `node.rs`, `text.rs` and `text_input.rs` carry AccessKit's lines and the Flutter lines; `filters.rs`, `event.rs`, `util.rs`, `context.rs`, `lib.rs` and `subclass.rs` carry AccessKit's lines only (their licence lines name the Apache licence or the MIT licence, which the notice already covers). Ported, and the header each file carries:
- `mapping/mod.rs` (`label`, `hint`, `value`, `scroll_action`), `traits.rs`, `filter.rs`, `frames.rs`: from `node.rs` (and `filters.rs`, `util.rs`), so both lines (AccessKit, Flutter);
- `events.rs`: from `event.rs`, AccessKit's line only;
- `tests/shapes.rs`: tree shapes rewritten from `filters.rs`'s tests, AccessKit's line only.
The table in `THIRD-PARTY.md` has a row for each. Not ported: the text-input parts (`TextInputNode::is_needed_for` in the layout-change rule, the private selection notification 1017, the stand-in), which tasks 5 and 9 own. The download and the scratch folder are deleted.

Tests first. Before any mapping code (`mapping/mod.rs` held only `#[cfg(test)] mod tests;`), `CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib mapping`:
- `error[E0432]: unresolved imports `super::LayoutChange`, `super::NotificationPlan`, `super::PlanBuilder`, `super::Priority`, `super::scroll_action``;
- `error[E0432]: unresolved imports `super::super::ContainerKind`, `super::super::ElementRule`, `super::super::Frame`, ...` (in `shapes.rs` and in `gallery.rs`);
- `error: could not compile `framebind-apple` (lib test) due to 3 previous errors`.
The gallery tests for secrets, frames, hits and heap, and `a_resting_page_plans_nothing`, were written after a dump of the gallery's real List and Fields trees (their shape was not known); they have recorded breaks instead of a failing line. Tests added after the first run, because a break survived: `a_text_value_makes_a_leaf`, `a_toggle_makes_a_leaf`, `a_group_with_a_grandchild_is_a_container`, `an_element_added_in_a_generic_container_plans_layout`, and a group (not a generic container) around two buttons in `custom_actions_keep_tree_order`.

Findings (each changes what later tasks can assume):
1. **The List page's swipe row is not the shape the probe used.** The core builds a list item with no click of its own, holding the row's button ("Row 1") and the "Delete" button as two children. The item is a container and both buttons are elements, so Delete is reachable as its own element, not as a custom action of the row (`list_rows_list_their_delete_button` pins this). `custom_actions` follows the plan's rule (a leaf's descendant buttons with a click) and gives none for the gallery's rows. Nothing in the tree marks a node as an extra action, so no rule in the mapping can fold Delete into the row. Making the row one element with Delete as its custom action needs a marker from the core (for example a class name on extra-action nodes), which is a change in `framebind-core`. Decision for the coordinator and the maintainer.
2. **The password field's reveal eye is a child of the field, and the field is a leaf**, so the eye is hidden as an element. With the plan's rule it is the field's one custom action ("Show password"), which is how `a_shown_field_maps_to_its_text` presses it: the eye is reachable through custom actions.
3. **The consumer leaves a password value of one repeated character as it is** (`write_password_value`: with no distinct characters it assumes the value is already bullets). The core always hands bullets, but a tree that held `aaaaaaaa` would read out raw. `value` therefore turns every character of a password input's value into a bullet (idempotent on bullets). Both layers hold the plan's "consumer's masked value" guard; each alone is covered by the other, so the break table has the pair.
4. **`Tree::new(update, true)`**: the tests give the consumer a focused host, because with `false` it reports no focus and no focus move. The glue (task 4) must do the same.
5. **The consumer itself allocates on an identical update** (118 heap operations for the gallery's Home tree, measured once). The 0 holds only for the plan's own part (`an_empty_plan_allocates_nothing`); task 4's `an_unchanged_sync_allocates_nothing` cannot count 0 if its sync runs `update_and_process_changes` on an identical update, and must skip the consumer when nothing changed.
6. **An announcement node adds the root's children list**, so the reference's children comparison would plan a layout change for every announcement. The comparison skips announcement nodes, and a node that is no element (an announcement) adds, removes or updates nothing in the plan except its text (`an_announcement_is_planned_though_hidden`, `a_removed_announcement_plans_nothing`).
7. **Root listing.** `element_children` of the root lists its elements whatever the root's own rule says (the root is the view).

Departures from the plan's interfaces and names:
- `NotificationPlan` is `PlanBuilder` (the `TreeChangeHandler`, built with UIKit's own focus as `Option<NodeId>`) and its result, with `layout_change() -> LayoutChange` (`None`, `Layout`, `Focus(NodeId)`) in place of `layout_changed(Option<NodeId>)`, `announcements()` (text and `Priority::{Low, High}`) and `removed()` (the node ids that left, for the glue to drop their elements; not in the plan). `Announcement` holds a plain `String`: the text is a live label the app chose, not a secret by `InputKind::holds_secret`, and nothing tests a wipe.
- Added: `element_children(node)` (the elements inside a container, a leaf lists none), `frame(node, scale) -> Frame` (`Rect([x, y, w, h])`, `ViewBounds`, `Zero`) over `screen_rect`, which gives `[0.0; 4]` for a scale that is not a positive number or bounds that are not numbers. `node_at(root, point_px)` takes the root and a point in pixels and refuses a point that is not a number.
- `custom_actions` yields `(NodeId, String)` in tree order and skips a button with no label. `is_modal_group` reads the modal flag alone (the core puts the flag on whichever element it shows modal). `ElementRule::Hidden` also covers every node the common filter drops.
- Test names: `a_focus_stop_with_label_children_is_a_container` is `a_focus_stop_with_labels_is_a_container` and `a_label_change_in_a_live_region_is_announced` is `a_live_label_change_is_announced` (rule 88's 8 words); `list_rows_carry_their_swipe_actions` is `list_rows_list_their_delete_button` (finding 1). `a_switch_is_a_toggle_with_its_value` and `a_masked_field_maps_to_bullets` keep their names; `a_masked_field_maps_to_bullets` types into the gallery's password field through `App::paste`, and `a_raw_secret_value_is_masked` is the hand-built raw tree (the core's bullets cannot fail the raw-read break).
- The module carries one `expect(dead_code, unused_imports)` for non-test builds, because nothing outside the tests reads the mapping until the glue exists; the first task that reads it makes the expectation unfulfilled, which tells it to delete the attribute.
- Heap counts pinned: `a_rule_read_allocates_nothing` (rule, traits, container kind, frame, modal check) 0; `an_empty_plan_allocates_nothing` 0; `a_mapping_read_counts_its_heap` (the label of one element) 1.

Recorded breaks. Each was made in the new file in place by a script in the scratch folder (the pre-break copies were kept there and the file was restored and compared with `cmp` after each), and run with `CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib mapping`; the failing tests are named (`shapes::` and `gallery::` are the test files):
- the container rule in the reference's form (a focus stop is a container only with an actionable or container child): `shapes::a_focus_stop_with_labels_is_a_container`, `gallery::text_page_paragraphs_are_elements`;
- the custom actions' filter on a click removed: `shapes::extra_action_buttons_become_custom_actions`; their filter on the button role removed: the same test; tree order lost at the top level and inside a group: `shapes::custom_actions_keep_tree_order` (both);
- the modal check removed: `shapes::a_modal_dialog_is_a_modal_group`; the modal container kind removed: the same test;
- the zero-size check removed: `shapes::a_zero_size_live_label_is_no_element`; the whole announcement rule removed: that test, `shapes::an_announcement_is_planned_though_hidden`, `shapes::a_removed_announcement_plans_nothing`;
- the consumer's masked value replaced by the raw value: all 59 passed (the bullet mapping covers it); the bullet mapping removed: `shapes::a_raw_secret_value_is_masked`; both removed: `shapes::a_raw_secret_value_is_masked`;
- the scale not applied: `shapes::screen_rect_divides_by_the_scale`, `shapes::a_frame_comes_from_the_bounds_the_root_or_nothing`, `gallery::frames_are_points_at_scale_two`; the scale check removed and the finite-rect check removed: `shapes::a_bad_scale_or_rect_gives_a_zero_rect` (each); the root's frame made `Zero`: `shapes::a_frame_comes_from_the_bounds_the_root_or_nothing`;
- the direction match given a catch-all arm: `an_unknown_scroll_direction_is_refused`; up not inverted: `scroll_up_asks_scroll_down`;
- a leaf listing its children: `shapes::a_leaf_hides_its_descendants_and_a_container_lists_its_elements`, `shapes::extra_action_buttons_become_custom_actions`; the hit taking the first leaf instead of the outermost: `shapes::a_hit_on_a_leaf_child_finds_the_leaf`, `gallery::the_hit_finds_the_deepest_element`; the non-finite check removed: `shapes::a_non_finite_point_finds_nothing`;
- the value, toggle and grandchild clauses of the leaf rule removed (each): `shapes::a_text_value_makes_a_leaf`, `shapes::a_toggle_makes_a_leaf`, `shapes::a_group_with_a_grandchild_is_a_container` (and 3 more); the common filter ignored: `shapes::a_hidden_node_and_a_generic_container_are_no_element`;
- the label of a label node read from its label: 7 tests, among them `shapes::a_label_node_reads_its_value_as_label`; its text also read as a value: the same test; the hint dropped: `shapes::label_value_and_hint_read_their_fields`; the toggle's 1 and 0 swapped: `shapes::a_switch_is_a_toggle_with_its_value`;
- the not-enabled, toggle and direct-interaction traits dropped: `shapes::a_disabled_button_is_not_enabled`, `shapes::a_switch_is_a_toggle_with_its_value`, `shapes::state_flags_map_to_traits`;
- events: layout change for a hidden node: `shapes::an_announcement_is_planned_though_hidden`; announcement nodes counted among the children: `shapes::a_removed_announcement_plans_nothing` and the one above; bounds compare removed: `a_bounds_change_plans_a_layout_change`; label compare removed: `an_unchanged_live_label_is_not_repeated`; priority always low: `an_assertive_label_has_high_priority`, `a_new_priority_announces_the_label_again`; the platform-focus check removed: `a_move_to_the_platform_focus_plans_none`; the focus move not planned: `a_focus_move_plans_a_layout_change_with_it`; the removed list not kept and a hidden subtree's children skipped: `a_removed_element_is_listed`, `a_hidden_subtree_lists_every_node`; the added element planning nothing: `an_element_added_in_a_generic_container_plans_layout` (it survived until that test was added); every update a layout change and a new plan that starts with one: 4 and 7 tests (`a_value_only_change_plans_no_layout_change`, `an_unchanged_tree_plans_nothing`, ...); `Debug` printing the text: `the_mapping_debug_prints_counts_only`;
- heap: the rule read allocating: `shapes::a_rule_read_allocates_nothing`; the plan allocating at creation: `an_empty_plan_allocates_nothing`; the label read copying twice: `gallery::a_mapping_read_counts_its_heap`.
Survivors: the raw-value read alone (an equivalent mutant while the bullet mapping stays, finding 3). `gallery::a_resting_page_plans_nothing` fails under the new-plan break above (7 tests in all).

Verify (all from `framebind/`, `CARGO_INCREMENTAL=0`):
- `cargo test -p framebind-apple`: 339 passed (lib; 59 are `mapping`), 11 passed (`header`), 3 passed (`page_colors`), 3 passed (doc-tests), 0 failed;
- host clippy line (`cargo clippy --workspace --all-targets -- -D warnings`): `Finished`, no warning;
- both Apple clippy lines: `Finished` for `aarch64-apple-ios-macabi` and for `aarch64-apple-ios`, each with one `warning: unused dependency `objc2-ui-kit`` from the manifest (task 5 uses it); no compiler warning;
- host function-limit line: `Finished`, no output;
- `cargo fmt --check`: no diff (a run earlier in the task showed a diff in look task 8's `src/ffi/tests/mod.rs`, which that task then fixed; none in this task's files);
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`: `Generated .../accesskit_android/index.html and 16 other files`;
- `scripts/check-size.sh`: exit 0; `scripts/check-doc-facts.sh`: `155 rows, 196 constants agree`.
The warning for `accesskit_consumer` ("unused dependency") is gone on the host and on both iOS targets; `objc2-ui-kit` is the one left, on the iOS targets only. Several runs hit other slices' edits or a cleared `target/` (a missing crate, a closure arity error in look task 8's `ffi/tests/mod.rs`); each was repeated until the tree built.

Not verified: nothing here runs on `aarch64-apple-ios-macabi` (the mapping is host-tested; the element classes that read it are task 5's); the mapping on a real dialog or sheet from the gallery (the modal shape is hand-built); the consumer's behaviour with `Tree::new(_, false)` for the glue's first update.

#### Task 3, follow-up after review (2026-12-09)

Files: `accessibility/mod.rs`, `mapping/{mod,events,frames}.rs`, `mapping/tests/{mod,gallery,shapes}.rs`, `src/test_support.rs` (one constant), `THIRD-PARTY.md` (one row), this plan (Task 4's lines) and the design (5.4's P6 row, 5.5, 5.8, section 13 items 17 and 18). No queue file, no core file.

Important:
1. **A node that stays filtered out spoke on every update.** Failing line before the fix (`CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib accessibility`): `test accessibility::mapping::tests::a_clipped_live_label_stays_silent ... FAILED` (the test puts a live label outside a clipping scroll view and changes its bounds). Fixed with `new_included &&` in `node_updated`. Break (the gate removed): `a_clipped_live_label_stays_silent` fails.
2. **The `expect(dead_code, unused_imports)` is on `mod mapping;` only**, not the module; Task 4's new lines say task 4 replaces it with `expect`s on what it leaves unread and the last goes at task 5. The first note's claim that the attribute was "module-wide" at the top of `accessibility/mod.rs` was true then and is replaced.
3. **Task 4's lines and the design:** the plan's Task 4 has the glue's rules (the focused `Tree::new(update, true)`, no `update_and_process_changes` while the pacing reports no change, the plan's accessors, `removed()` listing more than elements, `Focus(id)` resolved to the outermost leaf, the root mapped to the view, `hit_test` points against `node_at` pixels). Design 5.8 has the allocation rule and the pinned counts. Design section 13 has two open items for the maintainer: 17, the swipe row's Delete as a custom action (needs a core marker; contradicts 5.4's P6 row, which now says so) and 18, the password eye as a custom action against the twin's separate button.

Minor, each done:
- The ExcludeNode branch removes an id only when the old node was an element. Failing line before: `a_dropped_announcement_node_plans_nothing ... FAILED`. Break (guard removed): that test fails.
- `screen_rect` checks its four results with `is_finite`. Failing line before: `assertion left == right failed: the width overflows  left: [-1.5e308, 0.0, inf, 10.0]` (`shapes::a_bad_scale_or_rect_is_zero`); the test has an overflowing width and a scale of 1e-320. Break (check removed): that test fails.
- Docs: the `uikit` clause is out of `mapping/mod.rs`; `shapes.rs` names the swipe row as the probe's shape (P6) that the gallery's rows do not have; `events.rs` says announcement children are skipped.
- Heap pins, exact first-run counts: a leaf read (rule, traits, kind, frame, modal) 0 (`a_leaf_read_allocates_nothing`); a container's rule 4 and its other reads 0 (`a_container_read_counts_its_heap`; the 4 are the consumer's filtered-children walk, so the earlier "rule read 0" held for a leaf only); `custom_actions` 16 for one extra action and `node_at` 7 for a hit (`extra_actions_and_a_hit_count_their_heap`). Breaks, each an extra allocation: the container rule, `custom_actions`, `node_at`, `frame`: the matching tests fail.
- Password cover: `a_password_with_runs_and_no_value_is_masked` and `a_password_whose_runs_need_no_masking_is_masked`. Breaks: the raw read with the bullet mapping kept fails the first (`node.data().value()` is `None` for a field with runs only); the bullet mapping removed with the consumer's value kept fails the second and `a_raw_secret_value_is_masked`.
- Notices: I did not read `node.rs`'s test module while writing `shapes.rs`, but its cases (traits per role, container types, labels, values, frames) are the ones the file checks, so it now carries the Flutter line and its `THIRD-PARTY.md` row names `node.rs` tests (written afresh) with both licences.
- Rule 88: eight names shortened: `an_element_in_a_generic_container_plans_layout`, `a_focus_move_plans_layout_with_the_focus`, `leaves_hide_and_containers_list_elements`, `a_group_is_a_container_for_content`, `hidden_and_generic_nodes_are_no_element`, `a_bad_scale_or_rect_is_zero`, `a_frame_is_bounds_root_or_nothing`, `a_child_of_a_leaf_finds_the_leaf`.
- Rule 94: one `hit` and one `click` helper in `tests/mod.rs`, `FRAME_NS` in `test_support.rs` (the `ffi/tests/mod.rs` copy is a queue file and stays), `BULLET` is `pub(super)` and used by the tests.
- `Announcement.text` stays a plain `String`: named in design 5.5's limits for D-SEC-23. `docs/decisions.md` was not edited (outside this round's files); its D-SEC-23 limits line needs the same clause in task 12's docs round.

Verify (`CARGO_INCREMENTAL=0`): `cargo test -p framebind-apple --lib accessibility`: 65 passed, 0 failed; `cargo clippy -p framebind-apple --all-targets -- -D warnings`: `Finished`, no warning; both Apple clippy lines: `Finished` for `aarch64-apple-ios-macabi` and `aarch64-apple-ios`, each with the one manifest warning `unused dependency objc2-ui-kit`; `rustfmt --edition 2024 --check` on `accessibility/mod.rs` (it follows its children) and `test_support.rs`: exit 0; `cargo doc -p framebind-apple --no-deps`: `Generated .../framebind_apple/index.html`; `scripts/check-doc-facts.sh`: `155 rows, 196 constants agree`. The scratch download and folder are deleted.

#### Task 3, follow-up 2 (2026-12-14)

Found by the gallery redesign session (2026-12-10): a Home row, which opens a page, reached VoiceOver without the button trait. Files: `mapping/traits.rs`, `mapping/tests/{gallery,shapes}.rs`, design 5.4's `List`, `ListItem` row. No core file, no `lib.rs`.

- **The gap.** `traits` gave a `ListItem` no trait whatever it answers. The core marks no row as "activating": the signal on the node is its `Click` action (the Home rows, the List page's rows; the swipe row's Delete is a `Button` already).
- **The rule.** A node of role `ListItem` that `is_clickable` (its own `Click`, or one its parent grants children; the same test `accessibilityActivate` uses) gets the button trait, beside the state traits (selected, not enabled). A plain list item, one with only `Focus`, a scroll or `Increment`, has none. Another role with a click keeps its role's traits (a `Group` none, a `Label` static text): the rule is for list items, the one role with no trait of its own.
- **`accesskit_ios` 0.3.0.** It maps traits from the role alone (`node.rs` `traits`): a `ListItem` with a `Click` gets `UIAccessibilityTraitNone` there as well. So the gap was in the reference too, and ours now differs on purpose: UIKit's own selectable rows read "button" and the activation exists, so VoiceOver should say so.
- **Failing lines before the fix** (`CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib accessibility`): `accessibility::mapping::tests::gallery::rows_that_open_or_select_are_buttons ... FAILED` (`List: TraitSet(0b000000000000)`, on Home's nine rows) and `accessibility::mapping::tests::shapes::a_clickable_list_item_is_a_button ... FAILED` (`left: TraitSet(0b000000000000)  right: TraitSet(0b000000000001)`).
- **New tests:** `rows_that_open_or_select_are_buttons` (Home's nine rows and the List page's rows, on the real trees), `a_clickable_list_item_is_a_button` (with selected and with disabled), `a_plain_list_item_has_no_button_trait`, `a_click_adds_the_button_to_a_list_item_only`.
- **Breaks, each seen failing:** the clause removed: `rows_that_open_or_select_are_buttons` and `a_clickable_list_item_is_a_button` fail; the click check dropped (every list item a button): `a_plain_list_item_has_no_button_trait` fails; the role check dropped (every clickable node a button): `a_click_adds_the_button_to_a_list_item_only` and `a_chosen_segment_is_a_selected_button` fail. The file was restored from a copy after each.
- **Heap.** `a_leaf_read_allocates_nothing` and the container pins pass unchanged: `is_clickable` allocates nothing.
- **Not seen on a device:** that VoiceOver speaks "button" for these rows (no iPhone in this session).

### Task 4 (2026-12-14)

Files (in `crates/framebind-apple/src/`): `accessibility/shared.rs` and `accessibility/tests.rs` (new, 34 tests); `accessibility/mod.rs` (the glue; it was clean at HEAD); `test_support.rs` (the gallery in an app, `FakePort`, `FakeElement`, the counting hooks; clean at HEAD); `docs/architecture.md` §14 (one row added, `MAX_QUEUED_ACTIONS`, after the `MAX_PENDING` row; the file holds other sessions' changes, untouched); this plan. No mapping file, no queue file, no `lib.rs`.

What was built:
- `shared.rs`: `MAX_QUEUED_ACTIONS` (32); `Hook` (a C function and its context, `new` and `run`); `Shared<E>`, holding the consumer `Tree`, the element map (`HashMap<NodeId, E>`), the view's address, the hook, the action queue (a `VecDeque` whose room is reserved at attach), the refused count, the scale, VoiceOver's focus, and the flags `activated`, `deactivated`, `flush_scheduled`, `retry_wanted` and the `busy` depth (all `Cell`s, so no borrow is held for a flag). Every borrow is a `try_borrow`. The hook is called only after every borrow ends.
- What an element uses (task 5): `question()` (a guard that raises `busy`; its drop lowers it and, at 0 with `retry_wanted` set, clears the flag and calls the hook once); `read_tree`, `read_elements` (`None` while borrowed); `insert_element` (false while borrowed; a replaced element is dropped after the borrow); `queue(node, action)` (refused before attach, for a node the tree lacks, while borrowed, and past the bound, where it counts and calls no hook; the first action after a flush calls the hook); `set_platform_focus`; `view()`; `scale()`.
- `mod.rs`: `Target::{View, Element(NodeId)}`; `Layout::{None, Changed, Focus(Target)}`; `Posting` (the mapping's `NotificationPlan` with its focus resolved, `plan()` and `layout()`); the trait `ElementPort` (`type Element`, `install`, `elements`, `hit_test`, `forget`, and `post` as an associated function); `Flushed<P>` (`frame_wanted`, `busy`, `postings`, `post(self)`); `AppleAccessibility<P>` (`new`, `attach`, `elements`, `hit_test`, `appear`, `flush`, `shared`) implementing `AccessibilitySync` through task 2's `Pacing` and `PendingEvents<Posting>`; hand-written `Debug`s that print counts and flags.
- The rules of the task list: the tree is built with `Tree::new(update, true)`; `update_and_process_changes` runs only when the pacing lets a change go and `App::take_accessibility_change` reports one; `removed()` ids drop the elements the map holds and others are ignored; `Focus(id)` resolves to the outermost leaf among the node and its filtered ancestors, the root to the view, a container or a missing node to `Layout::Changed` (a layout change with no element); `hit_test` refuses a point that is not finite, turns points into pixels with the density and asks `node_at` from the root; a hit or focus on the root is `Target::View`.
- The flush: busy, it sets `flush_scheduled` and `retry_wanted` and runs nothing; otherwise it clears `flush_scheduled`, takes the activation asked for (build or turn off), pops the actions queued when it began one at a time (no borrow while the app runs one), syncs with the time of the last frame's sync, and returns the plans waiting with an `Rc` of `Shared`, so the export posts them after its guard.
- `forget_tree`: the port's `forget`, the tree and every element dropped (moved out under the borrow, dropped after), the queue emptied, `Pacing::forget_tree`; the plans waiting and the app's accessibility stay, and the next question builds again. Deactivation (`appear(false)`, then a flush): the same, plus a fresh pacing with the same interval, the plans waiting dropped and `App::set_accessibility_active(false)`.

Departures from the plan, and why:
- `ElementPort::Elements` is `type Element`, and `Shared` holds `HashMap<NodeId, P::Element>`: the glue must take removed elements out of the map, which an opaque map type gives it no way to do.
- `ElementPort::hit_test(&mut self, target: Target)`, not `(x_pt, y_pt)`: the glue does the point checks, the conversion to pixels and `node_at`, so the port's code (task 5, not host-tested) only turns a target into an element.
- `ElementPort::post` is an associated function, `post(shared: &Shared<_>, posting: &Posting)`, called by `Flushed::post`: the plan says the export posts after its guard, and the port lives in the host behind that guard. A `Posting` carries the plan and the resolved focus, since `NotificationPlan` has no setter and `events.rs` is not this task's file.
- The flush syncs (design 5.3 point 4) with the time of the last frame's sync, not `None`: a flush runs after every call and frame, and `None` would send every routine change at once and undo the pacing.
- Building the whole tree takes the app's change first (`take_accessibility_change`), so the next sync does not hand the consumer the same tree (found by `an_assistive_start_asks_a_flush`: 2 trees built, then 1).
- The `expect(dead_code, unused_imports)` is now one inner attribute at the top of `accessibility/mod.rs`, for non-test builds: no export calls the glue until task 6, so every glue item is unread outside tests, and the mapping's re-exports the glue does not use stay unread. Item-level `expect`s (the plan's wording) would be on every item; the one attribute goes when task 6 calls the glue.
- Test names: the plan's list, plus `a_second_attach_is_refused`, `an_action_before_attach_is_refused`, `a_non_finite_hit_is_refused`, `a_hit_in_points_finds_the_element`, `removed_elements_drop_after_the_borrow`, `a_plan_is_posted_by_its_caller`, `a_focus_resolves_to_its_outermost_leaf`, `a_leaf_root_is_the_view`, `elements_read_the_view_and_the_scale`, `the_platform_focus_moves_need_no_notice`, `a_hook_runs_its_function_with_its_context`.
- `gallery_app` in `test_support.rs` repeats the body of `Shown::sized` in `mapping/tests/gallery.rs` (rule 94): that file is another session's open file. `Shown::sized` can call `gallery_app` when its file is next changed.
- The hook's re-entry check is a count, not a panic: a panic inside an `extern "C"` function aborts the test binary, so the hook notes a call made under a borrow and `hook_calls()` asserts there was none.

Tests first. `tests.rs` was written with `mod.rs` holding only `#[cfg(test)] mod tests;` beside `mod mapping;`. `CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib accessibility`:
- `error[E0432]: unresolved import `super::shared``;
- `error[E0432]: unresolved imports `super::AppleAccessibility`, `super::Layout`, `super::Target`, `super::layout_of``;
- `error[E0432]: unresolved imports `crate::test_support::FakePort`, `crate::test_support::fake_log`, `crate::test_support::gallery_app`, `crate::test_support::hook_calls`, `crate::test_support::other_hook`, `crate::test_support::test_hook``;
- `error[E0425]: cannot find function `target_at` in module `super``; `error[E0425]: cannot find function `request` in module `super``;
- `error: could not compile `framebind-apple` (lib test) due to 5 previous errors`.
The first run with the code: 101 passed, 4 failed: the two heap pins at 0 (`left: 390`, `left: 34`), `an_assistive_start_asks_a_flush` (`left: 2 right: 1`, the departure above) and `a_flushed_action_settles_to_rest` (`left: 1 right: 0`: the test read the plans a settle had queued; it now posts them first). `elements_read_the_view_and_the_scale` and `the_platform_focus_moves_need_no_notice` were added after that run, for the element-side reads no other test used.

Recorded breaks. Each was made by a script in the scratch folder in `mod.rs` or `shared.rs` in place, run with `CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib accessibility`, and the file restored from its copy and compared with `filecmp` (equal) after each. Failing tests (`accessibility::tests::` left out):
- the hook called inside the queue's borrow: `a_busy_flush_is_retried_after_the_question`, `a_full_queue_refuses_the_newest`, `a_question_alone_calls_no_hook`, `a_second_attach_is_refused`, `an_element_action_only_queues_and_hooks`, `forty_actions_call_the_hook_once`, `deactivation_drops_the_tree_and_turns_off` (7);
- the hook called on every action: `a_full_queue_refuses_the_newest`, `forty_actions_call_the_hook_once`;
- the `busy` check removed: `a_busy_flush_is_retried_after_the_question`, `a_flush_during_a_question_answers_busy`;
- the retry's hook call removed: `a_busy_flush_is_retried_after_the_question`;
- the retry keyed on `flush_scheduled` instead of `retry_wanted`: the same 7 as the first break, `a_question_alone_calls_no_hook` among them;
- `borrow` in place of `try_borrow` in the map read: `the_map_answers_nothing_while_borrowed` (it panics);
- a clone of the update added to the sync: `a_changed_sync_counts_its_heap`;
- the queue bound off by one: `a_full_queue_refuses_the_newest`, `forty_actions_call_the_hook_once`;
- the room not taken at attach: `queueing_an_action_allocates_nothing`;
- `update` building while inactive: `nothing_is_built_before_a_question`;
- deactivation without `set_accessibility_active(false)`: `deactivation_drops_the_tree_and_turns_off`;
- the flush making a `Vec` with room for the queue: `an_empty_flush_allocates_nothing`, `a_flushed_action_counts_its_heap`;
- an unchanged sync building a tree (the change check bypassed): 8 tests, among them `an_unchanged_sync_allocates_nothing`, `an_empty_flush_allocates_nothing`, `routine_changes_wait_for_the_interval`, `urgent_changes_go_at_once`, `a_flushed_action_settles_to_rest`;
- `forget_tree` without the port's `forget`: `background_forgets_the_tree`;
- removed elements dropped under the map's borrow: `removed_elements_drop_after_the_borrow`;
- a second attach accepted: `a_second_attach_is_refused`;
- the hit test's finite check removed: `a_non_finite_hit_is_refused`; the scale not applied: `a_hit_in_points_finds_the_element`;
- the focus resolved to the innermost leaf: `a_focus_resolves_to_its_outermost_leaf`; the root not mapped to the view: `a_leaf_root_is_the_view`;
- the activation not taking the change: `an_assistive_start_asks_a_flush`;
- posting under a tree borrow: `a_plan_is_posted_by_its_caller`;
- the queue not checking the node: `an_action_on_a_gone_node_is_refused`, `the_map_answers_nothing_while_borrowed`;
- VoiceOver's focus not handed to the plan: `the_platform_focus_moves_need_no_notice`;
- the glue's drop keeping the view: `elements_read_the_view_and_the_scale`.
Survivor: the queue's check for an attached hook removed (all 105 passed). The claim made here first, that it was an equivalent mutant, was wrong: `appear(true)` and a flush built the tree before attach, so an action then passed the tree check and went into a queue with no room taken. Fix round 1 below corrects it.

Heap pins (`framebind_host::testing::heap::ops_here`, the calling thread; each count the same on the two runs before it was pinned and on the three runs since):
- `an_empty_flush_allocates_nothing`: 0 (`assert_eq!(ops, 0)`);
- `an_unchanged_sync_allocates_nothing`: 0;
- `queueing_an_action_allocates_nothing`: 0;
- the inactive sync in `nothing_is_built_before_a_question`: 0 (`assert_eq!(sync, 0, "an inactive sync builds nothing")`);
- `a_changed_sync_counts_its_heap`: 390 (`CHANGED_SYNC_OPS`; Home after one click on "Add one" and a frame: the core's tree build, the consumer's diff and the plan);
- `a_flushed_action_counts_its_heap`: 34 (`FLUSHED_ACTION_OPS`; one queued click on "Add one": the app's action; the sync finds the paint not current and builds nothing).

Verify (from `framebind/`, each through `.superpowers/sdd/one-at-a-time.sh`, `CARGO_INCREMENTAL=0`):
- `cargo test -p framebind-apple`: 419 passed (lib; 105 in `accessibility`, 34 of them the glue's), 11, 3 and 3 passed, 0 failed;
- both Apple clippy lines on `framebind-apple` with `--all-targets`: not passed. Each stops in `framebind-gallery`, a dev-dependency another session has open: `error: unused import: `Signal`` (`crates/framebind-gallery/src/list_glass.rs:22:22`) and `error: method `remaining_len` is never used`, then `error: could not compile `framebind-gallery` (lib) due to 2 previous errors`. The same on the host line. Without `--all-targets` (the library, so the `expect` on the glue is checked in a build with no tests): `cargo clippy --target <t> -p framebind-apple -- -D warnings` `Finished` for `aarch64-apple-ios-macabi`, `aarch64-apple-ios` and the Mac host, with only the manifest's `warning: unused dependency `objc2-ui-kit`` (task 5 uses it) on the two iOS targets. The test build's lints are not checked by clippy until the gallery builds again; `cargo test` compiled it with no warning in `framebind-apple`;
- step 4a's function limits, `CLIPPY_CONF_DIR=lints cargo clippy --target aarch64-apple-ios-macabi -p framebind-apple --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`: `Finished` (the manifest warning only); the same on the host: `Finished`;
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-apple --no-deps --target aarch64-apple-ios-macabi`: `Generated .../aarch64-apple-ios-macabi/doc/framebind_apple/index.html` (a `warning: unused variable: `event_loop`` in `framebind-host`, another session's code, is printed and is not this crate's);
- `rustfmt --edition 2024 --check` on `accessibility/mod.rs`, `shared.rs`, `tests.rs` and `test_support.rs`: no diff (`mod.rs` fixed by hand, since a write run descends into `mapping/`);
- `scripts/check-size.sh`: `file sizes: ok`; `scripts/check-doc-facts.sh`: `check-doc-facts: 197 rows, 250 constants agree` (196 rows and 249 before the row).

For task 5:
- The element methods use `Shared::question()` for their whole body, read with `read_tree` and `read_elements`, keep a new element with `insert_element` (made before, with no borrow held), queue with `queue(node, action)` (for a custom action: `Click` on the action child's id), report VoiceOver's focus with `set_platform_focus`, and convert frames with `scale()`; the view is `view()`.
- `UikitPort::hit_test` gets a `Target`; `Target::View` is the host view. `UikitPort::elements` lists the root's `element_children`, making each element on first ask.
- `UikitPort::post(shared, posting)` runs after the export's guard: `posting.layout()` gives `Layout::Focus(Target)` for `layoutChanged` with an element (made if the map lacks it), `Layout::Changed` for one with nil; `posting.plan().announcements()` for the announcements. The removed elements are already dropped by the glue.
- Items 17 and 18 are decided (the maintainer, 2026-12-14): 17 b, the swipe row's Delete folds into its row as a custom action (one VoiceOver stop per row, as the twin), which needs a core marker on extra-action nodes before or within task 5; 18 a, the password eye stays the field's custom action "Show password".

#### Fix round 1 (2026-12-14)

Files: `accessibility/mod.rs`, `shared.rs`, `tests.rs` (six tests added, one renamed), `docs/architecture.md` (the `MAX_QUEUED_ACTIONS` row's words), this plan (this note, the corrected survivor line above, and Task 5's step 1a). `test_support.rs` did not change.

Failing first. The new tests were written before the fixes; `CARGO_INCREMENTAL=0 cargo test -p framebind-apple --lib accessibility::tests`: `35 passed; 4 failed`:
- `an_action_before_attach_is_refused ... FAILED` (`left: 1 right: 0`: a tree built before attach);
- `off_then_on_keeps_the_tree ... FAILED` (the tree dropped while VoiceOver runs);
- `a_borrowed_tree_keeps_the_change ... FAILED` (`left: 1 right: 2`: the change was taken while the tree was borrowed, and lost);
- `deactivation_keeps_the_tree_count ... FAILED` (`left: 0 right: 1`: the count reset).
`a_hit_before_attach_answers_nothing` passed at once (the hit test already refused before attach; it closes a gap in the tests). `an_appear_before_attach_is_ignored` was written after the fix, so it has a recorded break instead of a failing line.

The fixes:
1. **No tree before attach.** `appear` is ignored and `flush` returns at once (no activation, no action, no sync) while the glue is not attached. Tests: `an_action_before_attach_is_refused` (`appear(true)` and a flush: `trees_built() == 0`, the app's accessibility stays off, and `queue` is refused, checked first on the root of any tree built, so each guard shows alone), `an_appear_before_attach_is_ignored`, `a_hit_before_attach_answers_nothing`; the old `an_action_before_attach_is_refused`, which tested `elements()`, is `elements_before_attach_answer_nothing` (rule 21).
2. **Off then on keeps the tree.** `appear(true)` with the tree held drops a turn-off asked for and not flushed. Test: `off_then_on_keeps_the_tree` (the tree stays, the announcement waiting is posted, the app stays on).
3. **A borrowed tree keeps the change.** The sync and `update` return before they touch the app (`take_accessibility_change`, `accessibility_tree`, `Pacing::sent`) while the tree is borrowed (`Shared::is_tree_borrowed`). Test: `a_borrowed_tree_keeps_the_change`, through the test's held borrow.
4. **`drop_tree`** takes both borrows first and has a `debug_assert!` that both succeed, with a comment on why they do (the glue drops the tree only from its own calls, inside an export; an element method never calls an export while it holds a borrow).
5. **Deactivation keeps the count**: `Pacing::forget_tree()` in place of a fresh `Pacing` and the interval copy. Test: `deactivation_keeps_the_tree_count` (the same count after a deactivation, one more after the next question).
6. Rule 21: the rename and the two new before-attach tests above.
7. Rule 94: `labelled` and `gallery_app` stay as they are, since `mapping/tests/gallery.rs` holds another session's open change; Task 5's new step 1a merges `labelled` and `gallery_app`/`Shown::sized` into `test_support.rs`.
8. Rules 62 and 63: `ElementPort`'s, `ElementPort::post`'s and `Hook`'s docs say what the port and the shell must do; the section 14 row says "`Shared::queue` answers false"; "yet" is gone from `ask_activation`'s doc and the new `appear` comment.
9. Departure 4: a comment at the flush's sync names the two costs (`Pacing::sent` notes a stale time, so the next interval starts early; it differs from Android's action path, which syncs with `None`).

Breaks, each made in place by a script in the scratch folder, restored and compared equal after:
- `appear`'s attach check removed: `an_appear_before_attach_is_ignored ... FAILED`;
- a running `appear` keeping a pending turn-off: `off_then_on_keeps_the_tree ... FAILED`;
- the borrowed-tree check removed from the sync: `a_borrowed_tree_keeps_the_change ... FAILED`;
- deactivation making a fresh `Pacing` again: `deactivation_keeps_the_tree_count ... FAILED`;
- the flush's attach check and the queue's hook check: these two runs did not reach either guard, because the one test used `appear(true)`, which this round makes a no-op before attach. Fix round 2 adds a direct test for each guard, with its break.

Corrected survivor claim: before this round the hook check was not an equivalent mutant (`appear(true)` and a flush built a tree before attach). Fix round 2 tests it directly.

Verify (each through `.superpowers/sdd/one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, from `framebind/`):
- `cargo test -p framebind-apple`: `test result: ok. 425 passed` (lib; 111 in `accessibility`), then 11, 3 and 3 passed, 0 failed; the heap pins (0, 0, 0, 0, 390, 34) pass unchanged;
- `cargo clippy --target aarch64-apple-ios-macabi -p framebind-apple -- -D warnings` and the same for `aarch64-apple-ios`: `Finished`, with only `warning: unused dependency objc2-ui-kit` from the manifest (`--all-targets` waits on `framebind-gallery`, which another session has open);
- the function limits, macabi, `--no-deps`: `Finished`;
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-apple --no-deps --target aarch64-apple-ios-macabi`: `Generated .../framebind_apple/index.html`;
- `rustfmt --edition 2024 --check` on `accessibility/mod.rs`, `shared.rs`, `tests.rs`, `test_support.rs`: exit 0;
- `scripts/check-size.sh`: `file sizes: ok`; `scripts/check-doc-facts.sh`: `check-doc-facts: 197 rows, 250 constants agree`.

#### Fix round 2 (2026-12-14)

Files: `accessibility/mod.rs`, `shared.rs`, `tests.rs` (three tests added, one comment corrected), this plan (round 1's lines on the two guards and the survivor claim are corrected).

1. **A direct test for each guard (rule 65).** Round 1's claims about the flush's attach check and the queue's hook check rested on `an_action_before_attach_is_refused`, whose `appear(true)` is a no-op before attach, so neither guard was reached; its comment now says that.
   - `a_flush_before_attach_runs_nothing`: unattached, `ask_activation(true)`, then a flush: no tree, `trees_built() == 0`, the app stays off, and `take_activation()` still gives `Some(true)`.
   - `a_queue_before_attach_is_refused`: unattached, a tree put in through `tree_mut()`, then `queue(root, Click)`: refused, `queued() == 0`, no hook call.
   Both passed when written (the guards exist), so each has a recorded break: the flush's attach guard removed: `a_flush_before_attach_runs_nothing ... FAILED`; the queue's attach guard removed: `a_queue_before_attach_is_refused ... FAILED`.
2. **One attach state.** `queue` checks `is_attached()` (the view), as the glue does, in place of the hook.
3. **`build_if_absent` on a borrowed tree** returns at the top, before it touches the app. Test, written first: `a_question_on_a_borrowed_tree_builds_nothing` (`elements()` while the test holds the tree's borrow: no tree built, the app not turned on; the next question builds). Failing line before the fix: `a_question_on_a_borrowed_tree_builds_nothing ... FAILED` (`the app was not turned on`), `113 passed; 1 failed`. Break (the check removed): the same test fails.
4. **Docs:** `appear` and `flush` say they do nothing before attach.

Verify (through `.superpowers/sdd/one-at-a-time.sh`, `CARGO_INCREMENTAL=0`):
- `cargo test -p framebind-apple`: `test result: ok. 428 passed` (114 in `accessibility`), then 11, 3 and 3 passed, 0 failed;
- `cargo clippy --target aarch64-apple-ios-macabi -p framebind-apple -- -D warnings` and the same for `aarch64-apple-ios`: `Finished`, with only `warning: unused dependency objc2-ui-kit` from the manifest;
- `rustfmt --edition 2024 --check` on `accessibility/mod.rs`, `shared.rs`, `tests.rs`, `test_support.rs`: exit 0.

### Task 5 (2026-12-15)

Files (in `crates/framebind-apple/`):
- new, all under `#[cfg(target_os = "ios")]` through their module line: `src/accessibility/uikit/mod.rs` (`UikitPort`), `uikit/element.rs` (`Element`), `uikit/actions.rs` (`CustomAction`), `uikit/container.rs` (made on first ask, kept by node id; the view's answers), `uikit/notify.rs`, `uikit/symbols.rs`, `uikit/lookup.rs` (`Lookup<E>`, the `Weak<Shared>` way to a node), `uikit/tests.rs` (10 tests);
- `src/accessibility/mod.rs`: the `mod uikit;` line with its `cfg` and test-build `expect(dead_code)`; `pub(crate) use mapping::ElementRule` and, for tests, `element_children` and `label`; `ElementPort::post` takes `&Rc<Shared<_>>` (departure 1);
- step 1a: `src/test_support.rs` (`reachable`, `find_labelled`, `labelled`; `FakePort::post`'s signature), `src/accessibility/tests.rs` and `src/accessibility/mapping/tests/gallery.rs` (their copies removed; `Shown::sized` calls `gallery_app`);
- `THIRD-PARTY.md`: six rows (`uikit/mod.rs`, `element.rs`, `lookup.rs`, `container.rs`, `notify.rs`, `symbols.rs`; `actions.rs` is new code: the reference has no custom actions, C12);
- this plan.
No queue file, no shell file, no core file, no `lib.rs`.

Reference read: `accesskit_ios` 0.3.0 `.crate` from `static.crates.io` into the scratch folder, SHA-256 `148b2c5cfd95dda1e5206d1b992125edfbb2a22e01d760ef82ff27a0271e718f` (equal to the design's preamble). Heads: `node.rs` and `adapter.rs` carry AccessKit's and Flutter's lines; `context.rs`, `event.rs` and `util.rs` AccessKit's only. Ported, and the header each file carries:
- `element.rs` from `node.rs` (`PlatformNode`: the container answered when asked and the no-op `setAccessibilityContainer:`, label, value, hint, traits and their constants, frame, elements, container type, activate, increment, decrement, scroll, the two focus methods): both lines;
- `lookup.rs` from `node.rs` (`resolve`: the node read through a weak reference each time): both lines;
- `container.rs` from `context.rs` (`get_or_create_platform_node`: made on first ask, kept by id, the replaced one released after the borrow), `node.rs` (`init_args`: the view as the container at init) and `adapter.rs` (the view's elements array, autoreleased): both lines;
- `uikit/mod.rs` from `adapter.rs` (the view's two answers): both lines;
- `notify.rs` from `event.rs` (`raise`, `raise_announcement`): AccessKit's line;
- `symbols.rs` from `util.rs` (`dlsym(RTLD_DEFAULT, ...)`): AccessKit's line.
Not ported: the boxed ivars and the custom init selector (an `objc2` 0.5 workaround; 0.6's `set_ivars` and `msg_send![super(this), initWithAccessibilityContainer:]` replace them), `accessibilityLanguage`, `accessibilityExpandedStatus` and `accessibilityIdentifier` (not in this plan), the text-input parts (task 9), the screen-changed event, and every read of the reference that sends a message inside the tree's borrow.

What was built:
- `Element` (`define_class!`, superclass chain `UIAccessibilityElement`, `UIResponder`, `NSObject`, main thread only, name `FramebindAccessibilityElement`, ivars a `Lookup` of its node). Every method runs `answer`: `MainThreadMarker::new()` or nothing; the `Weak<Shared>` upgraded or nothing; `Shared::question()` for its length. It reads plain Rust values under the tree's borrow (`Lookup::read`, a `try_borrow`) and sends every message after it ends: `NSString`s, arrays, new elements, the frame conversion. The methods: `accessibilityContainer` (the nearest filtered parent's element, the view for a top-level node; the reference uses the raw parent), the no-op setter, `isAccessibilityElement` (rule `Leaf`), label, value, hint, traits, frame (`mapping::frame`, then `UIAccessibilityConvertFrameToScreenCoordinates`; the root's `ViewBounds` from the view's bounds), `accessibilityElements` (a container's `element_children`, made on first ask), `accessibilityContainerType`, `accessibilityViewIsModal`, `accessibilityCustomActions`, `isSecureTextEntry` (`is_password_input`), and the actions: activate (`Click` when `is_clickable`), increment, decrement (when supported), `accessibilityScroll:` (UIKit's raw `NSInteger` through `scroll_action`; an unknown direction answers false), `performCustomAction:`, and the two focus methods (`set_platform_focus`; losing it clears only its own id).
- `CustomAction` (`UIAccessibilityCustomAction` subclass, name `FramebindAccessibilityCustomAction`, the node id in its ivar), made with `initWithName:target:selector:`, the target the owning element, the selector `performCustomAction:`. `performCustomAction:` takes any object: it must `downcast_ref` to a `CustomAction`, its node must be among this element's `custom_actions` now, and `Shared::queue` refuses a node the tree no longer holds. Item 17 b: the element offers every action child the mapping lists (`mapping::custom_actions`), so when the core marks the swipe row's Delete as an extra action and the mapping folds it into the row, it becomes a `CustomAction` with no change here. The core marker and the gallery's fold are not part of this task: `framebind-core`'s accessibility files hold another session's open merge work, and the mapping's fold reads a marker the core does not have. They are a later step, after that merge, and the step needs more than the marker: the swipe row is a list item that holds two buttons (the row's own and Delete) and has no click of its own, so the fold must (a) make the row a `Leaf` (today `ElementRule::of` gives a container), (b) leave the row's own button out of its custom actions, which then hold Delete alone, and (c) give `accessibilityActivate` a target: the row's own button's `Click`, since the list item has none. (Corrected in task 6's fix round 1: none of the three is needed. The gallery's row is a leaf list item with its own click since the redesign, and the core hangs Delete beside it.)
- `container.rs`: `element_for` (the kept element, or a new one made with no borrow held and kept with `insert_element`; none for the root, a hidden node, a node the tree lacks, before attach, or while the map is borrowed), `array_of`, `view_elements` and `hit` (the port's answers), `view_of` (the attached address retained as a `UIView`).
- `notify.rs`: `layoutChanged` with the focused element (made if absent), the view, or nil; each announcement as an `NSAttributedString`: polite with `UIAccessibilitySpeechAttributeQueueAnnouncement` YES; assertive with it NO and, where iOS 17's symbols exist, the priority key set to `UIAccessibilityPriorityHigh` (design 5.4; the reference queues both and gives polite `Low`).
- `symbols.rs`: `dlsym(RTLD_DEFAULT, ...)` lookups, cached in `OnceLock`s of addresses: the toggle trait (0 when absent), the announcement priority key, and the high priority (`None` when absent).

Departures from the plan, and why:
1. **`mod.rs` beyond its module lines**, in two places: `ElementPort::post(shared: &Rc<Shared<_>>, ...)` (the trait and `FakePort::post`'s signature; `Flushed::post` already holds the `Rc`), because `post` makes the focused element when the map lacks it and a new element needs a `Weak<Shared>`, which a `&Shared` cannot give; and the re-exports `pub(crate) use mapping::ElementRule` and, under `cfg(test)`, `element_children` and `label`, which `test_support.rs` needs for step 1a's `reachable`.
2. **A third iOS 17 lookup**, `UIAccessibilityPriorityHigh`: the SDK header marks `UIAccessibilityPriority` and its values `API_AVAILABLE(ios(17.0))`, so naming the binding's static would link it strongly and stop the app at launch on iOS 16. The reference looks it up the same way. Step 5a's grep is widened to it (below). `UIAccessibilitySpeechAttributeQueueAnnouncement` (iOS 11) is named; its binding is `#[deprecated]` (Apple's replacement is the iOS 17 key), so its one use has an `expect(deprecated)` with the reason.
3. **`Lookup<E>`, a seventh file** (`uikit/lookup.rs`): the factored `Weak<Shared>` lookup the plan's one test needs, generic so the test runs it over `FakeElement`.
4. **Tests on the Catalyst target, not the Mac host.** Every new file is `target_os = "ios"`, so the plan's host test runs under `cargo test --target aarch64-apple-ios-macabi` on this Mac. libtest runs each test on a thread it spawns (its `run_test`), never the main thread, so no element is made in these tests (`MainThreadMarker::new()` is `None` there and the elements answer nothing). The tests (eight at first, ten after departure 6, fourteen after fix round 1) cover what runs off the main thread: the lookup, the classes' registration against UIKit's signatures, the trait and container-type constants, the symbol lookups, and two heap pins. What a made element answers is task 7's (the `harness = false` Catalyst test on the main thread), with the recorded reverts the plan names.
5. **Step 1a's `labelled`.** The two copies differed: `tests.rs`'s walked every node and answered `Option`; `gallery.rs`'s walked the reachable elements in reading order and panicked, which `home_controls_reach_voiceover_with_labels` relies on. The merged helpers keep the reachable walk (`reachable`, `find_labelled` for `Option`, `labelled` that panics); `tests.rs` now finds elements the same way. The same 474 test names passed before and after (`diff` of the sorted `--list`: no difference).
6. **The element's `Drop` and ivars with no drop glue.** `objc2` 0.6.5's generated `dealloc` (`__macro_helpers/defined_ivars.rs`) drops the class, then its ivars, then sends `dealloc` to the superclass; its comment says a superclass's `dealloc` that calls an overridden method reads dropped ivars. `UIAccessibilityElement`'s `dealloc` can ask `accessibilityContainer` (the reference's `context.rs`, Flutter issue 87247). So `Lookup` keeps its `Weak` in a `ManuallyDrop` with a `released` flag and has no `Drop`; `impl Drop for Element` calls `Lookup::release`, which drops the `Weak` once; every later method answers nothing from ivars that stay valid. Two tests hold it: `the_element_ivars_have_no_drop_glue` (`!needs_drop::<ElementIvars>()`) and `a_released_lookup_answers_nothing` (and the weak count falls by one, once). Both were written with the code (found by the review of the first build), so each has a recorded break below. Whether UIKit's `dealloc` asks the container on this OS was not observed.

Tests first. `uikit/tests.rs` was written with `uikit/mod.rs` holding only `#[cfg(test)] mod tests;` (the code files moved to the scratch folder). `DEVELOPER_DIR=... CARGO_INCREMENTAL=0 cargo test --target aarch64-apple-ios-macabi -p framebind-apple accessibility`:
- `error[E0432]: unresolved import `super::actions``;
- `error[E0432]: unresolved import `super::element``;
- `error[E0432]: unresolved import `super::lookup``;
- `error[E0432]: unresolved import `super::symbols``;
- `error: could not compile `framebind-apple` (lib test) due to 4 previous errors`.
With the code back, the first build failed on `return false` inside two `define_class!` methods (`expected `Bool`, found `bool``); the two bodies moved into plain methods (`scroll` through `is_some_and`, `perform`). Then `test result: ok. 122 passed` (114 before, 8 new); with departure 6's two tests, 124.

The tests (`uikit/tests.rs`): `a_retained_element_answers_nothing_after_forget` (the plan's: a lookup answers on a live tree, nothing after `forget_tree`, again after the next question, and nothing after the glue's drop, with the shared state freed); `a_gone_node_answers_nothing`; `a_borrowed_tree_answers_nothing`; `a_lookup_read_allocates_nothing`; `the_classes_register_with_uikits_signatures` (both classes register, their superclasses, the 20 selectors the element answers); `each_trait_maps_to_its_uikit_constant`; `each_container_kind_maps_to_its_type`; `the_ios_17_symbols_are_found_by_name` (found on this Mac; a name no image defines answers `None`, which stands for iOS 16); `the_element_ivars_have_no_drop_glue`; `a_released_lookup_answers_nothing`.

Recorded breaks, each made by a script in the scratch folder in one new file in place, the Catalyst tests run (`--lib accessibility::uikit`), the file restored from its copy and compared equal (`filecmp`, `True` each time):
- the lookup keeps a strong reference to the shared state (the plan's break, made as a leaked `upgrade()` in `Lookup::new`): `a_retained_element_answers_nothing_after_forget ... FAILED`;
- the lookup reads the root whatever its id: `a_gone_node_answers_nothing`, `a_retained_element_answers_nothing_after_forget`, `a_lookup_read_allocates_nothing` `... FAILED`;
- the lookup allocates once: `a_lookup_read_allocates_nothing ... FAILED`;
- the not-enabled row dropped from the trait table: `each_trait_maps_to_its_uikit_constant ... FAILED`;
- the toggle trait not taken from the lookup: `each_trait_maps_to_its_uikit_constant ... FAILED`;
- the list and data-table types swapped: `each_container_kind_maps_to_its_type ... FAILED`;
- `accessibilityScroll:` taking an `i32` in place of UIKit's `NSInteger` (the debug build's registration check): `the_classes_register_with_uikits_signatures ... FAILED`;
- the high priority's name misspelt: `the_ios_17_symbols_are_found_by_name ... FAILED`;
- `Lookup` given a `Drop` (drop glue in the element's ivars): `the_element_ivars_have_no_drop_glue ... FAILED`;
- `release` doing nothing: `a_released_lookup_answers_nothing ... FAILED`.
All ten were run again after departure 6 on the final code, with the same results.
Not breakable here: the element methods' own guards (the main-thread check, the borrow-free messages, `performCustomAction:`'s checks, the dynamic container), since no element is made off the main thread; task 7's recorded reverts cover them.

Heap pins (the Catalyst debug build; `framebind_host::testing::heap::ops_here`): a lookup and a leaf's rule 0 (`a_lookup_read_allocates_nothing`); `uikit_traits` of every bit with the toggle 0 (`each_trait_maps_to_its_uikit_constant`). The UIKit path's counts (an element's answer, a posted plan) come from task 7's release run: `objc2`'s debug message checks allocate (verify step 3a).

To-verify 16 (step 4), settled: a scratch crate (its own `[workspace]`, the workspace's toolchain file and pins, `--offline`, its own target folder; deleted after) defines `ProbeAccessibilityElement` with `Element`'s header (`#[unsafe(super(UIAccessibilityElement, UIResponder, NSObject))]`, `MainThreadOnly`, ivars with a `Weak`), made with `set_ivars` and `msg_send![super(this), initWithAccessibilityContainer:]` on a plain `UIView`, and a `UIAccessibilityCustomAction` subclass with an id ivar. Run on the main thread of a plain Catalyst binary, it printed: `made=true`, `label_answers=true`, `is_element=true`, `container_nil_before=true` (the override answers, not the container stored at init), `container_is_view=true`, `container_moves=true` (after a `setAccessibilityContainer:` call too), `scroll_up=true scroll_9=false` (an `isize` argument), `action_node=7 target_is_element=true`, `downcast=true`, `not_an_element=true`, `label_after_state_dropped_nil=true`, `target_weak_nil_after_release=true` (UIKit keeps the action's target weakly). It is a mirror of the class's header and init path, not `Element` itself, which is crate-private and needs the glue; the real class on the main thread is task 7's.

Step 5a: `command grep -rn 'UIAccessibilityTraitToggleButton\|UIAccessibilitySpeechAttributeAnnouncementPriority\|UIAccessibilityPriorityHigh\|UIAccessibilityPriorityLow' crates/framebind-apple/src` lists only `symbols.rs`: the three C-string names (lines 36, 49, 57) and their three doc lines.

Verify (from `framebind/`, each through `.superpowers/sdd/one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, `DEVELOPER_DIR` set for the Apple targets; `df -h` before each):
- `cargo test -p framebind-apple`: `test result: ok. 483 passed` (lib; 474 at the start of this task, the other 9 are other sessions' meanwhile; `uikit/` is not built on the host), `11 passed`, `6 passed`, `the control freed 3 blocks holding the marker` / `test no_freed_block_holds_the_password ... ok`, `3 passed` (doc-tests);
- `cargo test --target aarch64-apple-ios-macabi -p framebind-apple accessibility`: `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 369 filtered out`, the header and page-colour binaries filtered to 0, and the freed-block binary as above;
- the three Apple clippy lines, `cargo clippy --target <t> -p framebind-apple --all-targets -- -D warnings`: `Finished` with no warning for `aarch64-apple-ios-macabi`, `aarch64-apple-ios` and `aarch64-apple-darwin`. The plan's package set (`-p framebind-render -p framebind-host -p framebind-apple -p framebind-gallery-apple`) stops in `framebind-render`: `error: the loop variable `s` is used to index `self.surfaces`` (`crates/framebind-render/src/draw_plan/glass/mod.rs:619:18` and `:641:22`, another session's untracked `draw_plan/glass/`), so the lines ran on `framebind-apple` alone. The first run found `error: redundant closure` (`uikit/element.rs:93:55`), fixed;
- function limits, `CLIPPY_CONF_DIR=lints cargo clippy --target aarch64-apple-ios-macabi -p framebind-apple --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`: `Finished`; the same on the host: `Finished`;
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-apple --no-deps --target aarch64-apple-ios-macabi`: `Generated .../aarch64-apple-ios-macabi/doc/framebind_apple/index.html`;
- `rustfmt --edition 2024 --check` on `uikit/mod.rs` (its children are all this task's), `accessibility/mod.rs`, `test_support.rs`, `accessibility/tests.rs` and `mapping/tests/gallery.rs`: exit 0 (a write run on `uikit/mod.rs`, `gallery.rs`, `tests.rs` and `test_support.rs` first; `define_class!` bodies are wrapped by hand);
- `scripts/check-size.sh`: `file sizes: ok`; `scripts/check-doc-facts.sh`: `check-doc-facts: 231 rows, 292 constants agree`.
The disk fell below 5 GB several times during the task (to 248 MB once, other sessions' builds). Two of this task's commands started below the 5 GB line: the probe's first build at 3.9 GB (it failed at once, before compiling: the scratch crate had no toolchain file, so it took a toolchain without the Catalyst target; its target folder, 592 KB, was deleted) and the host test line at 4.9 GB. The others started at 5.0 GB or more, and the Apple clippy loop running when the disk fell to 3.9 GB was stopped and run again later.

For task 6:
- `AppleAccessibility<UikitPort>` is the iOS type; `UikitPort::default()`.
- The address given to `attach` must be the `UIView` (`HostView`): the elements retain it as a `UIView` for their container and frames (`container::view_of`'s `unsafe`). `AppleAccessibility::attach` is a safe function, so under rule 95 the duty needs a home: either the export checks the object's class (`isKindOfClass:` `UIView`) before it calls `attach`, or the UIKit glue's attach becomes an `unsafe fn` with a `# Safety` section that names it. Task 6 picks one.
- `elements` returns an autoreleased `NSArray` (+0) or null; `hit_test` an autoreleased element (+0), the host view itself (not retained) for the root, or null. Swift takes both unretained (`takeUnretainedValue`).
- `Flushed::post` posts with UIKit calls, so the export calls it after its guard is gone, on the main thread.
- The `nm` check of step 4a includes `UIAccessibilityPriorityHigh` beside the two names of Global Constraints.
- The `#[cfg_attr(test, expect(dead_code))]` on `mod uikit;` and the module-wide `expect(dead_code, unused_imports)` go when the export makes the port.
- Item 17 b's core marker and the mapping's fold are still open (above); the element side needs no change for them.

#### Fix round 1 (2026-12-15)

Files: `uikit/lookup.rs`, `element.rs`, `actions.rs`, `container.rs`, `symbols.rs`, `uikit/tests.rs` (14 tests: 4 added), `accessibility/tests.rs` (`shows_tab`), `AGENTS.md` (rule 9), `docs/architecture.md` (§14), this plan (this note, the Task 5 note's test count and 17 b step, and new lines in Task 6's interfaces and Task 7's head).

What changed:
- **H1, rule 53.** `Lookup::ask` runs a question's body in `catch_unwind(AssertUnwindSafe(..))`: a panic's payload goes to `framebind_text::unwind::drop_panic_payload`, `log::process_error("panic=element")` logs the fixed line, and the answer is `None`. `Element::answer` is the main-thread check and `Lookup::ask`. Every message a method sends runs inside the body: the `NSString` of `text`, `screen_frame`, the custom actions, `perform_custom_action`'s downcast, the trait and container-type mappings, the scroll direction. `Element::new` and `CustomAction::new` answer `Option<Retained<_>>` (`None` on a nil init); `element_for` answers `None` and `accessibilityCustomActions` leaves the action out.
- **M1.** The decisions moved into `Lookup`, which has no main-thread marker: `container` (`Target::View` or `Target::Element(parent)`), `act` (the supported check, then the queue) and `perform` (the ownership check, then the queue). `Element`'s methods call them. `the_classes_register_with_uikits_signatures` reads `Element::class().instance_methods()`, the class's own methods, in place of `instance_method` (which finds the superclass's too), and asserts `needs_drop::<Element>()`.
- **M3.** `impl Drop for Element` calls `Lookup::release` only when `MainThreadMarker::new()` is `Some`; off the main thread the `Weak` stays and its count leaks, with a comment that says so.
- **M4.** Task 6's interfaces hold the attach duty: the export checks `isKindOfClass:` `UIView`, or the UIKit attach becomes an `unsafe fn` with a `# Safety` section.
- **L1.** The trait constants' SAFETY comments say "iOS 6 or earlier" (`UIAccessibilityTraitHeader` is iOS 6).
- **L2.** `docs/architecture.md` §14: the element map has no constant of its own, and `scripts/check-doc-facts.sh` refuses a row of the limits table with none (`row The element map (Apple accessibility): no constant name in the Name or File cell`, tried on a copy). So it is a bullet under a new paragraph after the table, "Bounds with no constant of their own".
- **L3.** `element_for` checks the root and the hidden rule first, for a kept element too.
- **L4.** `the_ios_17_symbols_are_found_by_name` asserts `string_at(0)` is `None` and that `priority_high()` reads `"UIAccessibilityPriorityHigh"` (it does on this SDK); `string_at` is `pub(super)`.
- **L5.** `view_elements` and `hit` use `Retained::autorelease_ptr`; the doc says what +0 means (the caller does not own it; valid until the pool drains).
- **L6.** The Task 5 note's test counts are corrected.
- **The step 1a assertion.** `the_first_question_builds_the_whole_tree` now checks the Lab tab (`shows_tab`: a reachable element labelled "Lab" whose role is `Tab`), not the first reachable "Lab".
- **Item 17 b's step** (the Task 5 note) names the three changes the fold needs beyond the marker: the row a `Leaf`, the row's own button out of its custom actions, and activation's target. (Corrected in task 6's fix round 1: the row is that already; the fold is the marker and three rules of the mapping.)

Tests written with their code (the decisions and the guard were factored in this round), each with a recorded break, made by a script in the scratch folder, run with `cargo test --target aarch64-apple-ios-macabi -p framebind-apple --lib accessibility::uikit`, the file restored and compared equal (`True` each time):
- `Lookup::container` always the view: `the_container_is_the_view_or_the_parent ... FAILED`;
- `act` without the supported check: `an_action_queues_only_where_supported ... FAILED`;
- `perform` without the ownership check: `a_custom_action_queues_only_its_own ... FAILED`;
- `ask` with no `catch_unwind`: `a_panic_in_a_question_answers_nothing ... FAILED`;
- `impl Drop for Element` removed: `the_classes_register_with_uikits_signatures ... FAILED`;
- `isAccessibilityElement` no longer overridden (the selector renamed): `the_classes_register_with_uikits_signatures ... FAILED` (the reviewer's removal passed the old test);
- `accessibilityScroll:` taking an `i32`: `the_classes_register_with_uikits_signatures ... FAILED`;
- the lookup keeping a strong reference: `a_retained_element_answers_nothing_after_forget ... FAILED`.
Each run: `test result: FAILED. 13 passed; 1 failed`. The new tests use a hand-built tree in `Shared<FakeElement>` (a group of two buttons, a top-level button, a field with a "Show" button, a label); `a_panic_in_a_question_answers_nothing` checks the logged line through `with_process_sink` and that `busy` falls back. The `shows_tab` change is a test fix and has no break.

Verify (`one-at-a-time.sh`, `CARGO_INCREMENTAL=0`; free disk 5.3 to 5.9 GB before each):
- `cargo test -p framebind-apple`: `483 passed`, `11 passed`, `6 passed`, `test no_freed_block_holds_the_password ... ok`, `3 passed`;
- `cargo test --target aarch64-apple-ios-macabi -p framebind-apple accessibility`: `test result: ok. 128 passed; 0 failed; 0 ignored; 0 measured; 369 filtered out`;
- `cargo clippy --target <t> -p framebind-apple --all-targets -- -D warnings`: `Finished` for `aarch64-apple-ios-macabi`, `aarch64-apple-ios` and `aarch64-apple-darwin`;
- function limits, macabi and host: `Finished`;
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-apple --no-deps --target aarch64-apple-ios-macabi`: `Generated .../framebind_apple/index.html`;
- `rustfmt --edition 2024 --check` on `uikit/mod.rs`, `accessibility/mod.rs`, `accessibility/tests.rs`, `test_support.rs`, `mapping/tests/gallery.rs`: exit 0;
- `scripts/check-size.sh`: `file sizes: ok`; `scripts/check-doc-facts.sh`: `check-doc-facts: 233 rows, 294 constants agree`.
`CARGO_PROFILE_DEV_DEBUG=0` was not used: it changes every crate's build hash, so the first run would rebuild the whole tree beside the existing one.

Changed lines in `AGENTS.md` and `docs/architecture.md`:
- `AGENTS.md` line 128 (rule 9): one clause inserted inside `framebind-apple`'s parentheses, after "in `tests/secrets.rs`": "; in `src/accessibility/uikit/` (iOS targets only): the two `define_class!` classes ... in its tests, the reads of the trait constants (`uikit/tests.rs`)" (the reviewer's words). Nothing else on the line changed.
- `docs/architecture.md` lines 825 to 827 (new, after the limits table, before "### Public enums"): the paragraph "Bounds with no constant of their own, which `scripts/check-doc-facts.sh` does not read:" and the element map's bullet.

For task 6 and task 7 (also written into their sections above): `Flushed::post` inside `catch_unwind` in the export; the attach duty (M4); no `#[derive(Debug)]` on `Element` or `CustomAction`; the `nm` check asserts the three iOS 17 names are absent as symbols; task 7's `main` wraps each question in `autoreleasepool`; the registration signature checks run only with debug assertions; task 7 covers a release off the main thread (M3) and the element methods' own guards.

### Task 6 (2026-12-16, finished 2026-12-17)

Files:
- `crates/framebind-apple/src/`: `ffi/mod.rs` (the six exports, `AccessibilityHookFn`), `host.rs` (the adapter of each build, the methods, the report), `accessibility/mod.rs` (the module-wide `expect` is for the native Mac's library only, the one on `mod uikit` is gone, test-only reads under `cfg(test)`), `accessibility/mapping/mod.rs` (`screen_rect`'s re-export is test-only), `accessibility/uikit/container.rs` and `uikit/mod.rs` (`unsafe fn is_view`), `lib.rs` (docs), `test_support.rs` (`on_post`), `ffi/tests/mod.rs`, `ffi/tests/accessibility/{mod,fake_port,uikit}.rs` (new); `tests/header.rs`.
- `apple/FramebindHost/Sources/`: `FramebindHostFFI/include/framebind_host.h`, `FramebindHost/Common/HostSession.swift`, `iOS/HostView.swift`, `iOS/HostSceneDelegate.swift`. `FrameDriver.swift` did not change: `onFrame` already runs the after-call step.
- `scripts/fixtures/build-apple/nm-pass.txt` and `nm-missing-resize.txt`.
- `crates/framebind-host/src/host/mod.rs`: `NoAccessibility`'s doc.
- Docs: `host-contract.md` sections 3 and 11, `architecture.md` section 10, `decisions.md` (D-IOS-21's status), `status.md` (a row; the open item on increment and decrement is the native Mac's now), `CHANGELOG.md`, `AGENTS.md` (rule 9), the text-input plan (one note), this plan.

Decided: the hook's C type is the typedef `framebind_accessibility_hook_fn` (the coordinator, 2026-12-17; item 10 approved the type with no typedef name).

Departures, and why:
1. **The export tests are a folder**, not `ffi/tests/accessibility.rs`: `mod.rs` has what every build refuses, `fake_port.rs` runs on the Mac host, `uikit.rs` on iOS targets.
2. **Both halves of the attach duty**: the export is an `unsafe extern "C" fn` (null or a live Objective-C object) and the class is asked (`is_view`). A class check alone cannot tell a live object from another address.
3. **The post has a guard of its own** (`guarded`) inside the flush's: a panic in a post loses the rest of that flush's notifications and is logged, and the answer that a frame is wanted stays. (Fix round 1 moved the answer out of the guard instead.)
4. **The SDK's Swift name is `accessibilityHitTest(_:event:)`**, declared from iOS 18, so the override has `@available(iOS 18.0, *)`.
5. **Tests beyond the plan's list:** `a_hit_is_asked_in_points`, `a_question_inside_an_export_answers_null`, `a_panicking_post_keeps_the_answer`, `a_panicking_question_answers_null`, `a_held_change_is_a_deadline`, `an_increment_and_a_decrement_reach_the_app`, `a_kept_text_background_masks_the_tree`, and in `uikit.rs` `attach_refuses_what_is_not_a_view`, `a_second_attach_is_refused`, `off_the_main_thread_a_question_answers_null`.
6. **`accessibilityReport` has no Swift wrapper**: task 8 owns it and nothing calls it before.

Failing first: `cargo test -p framebind-apple`: `error: could not compile `framebind-apple` (lib test) due to 46 previous errors` (`error[E0425]: cannot find function `framebind_host_accessibility_attach` in this scope` and the other five, `cannot find type `AccessibilityHookFn``, `no method named `accessibility_shared``); `--test header`: `declared, not exported: ["framebind_host_accessibility_appear", ...]`, `test result: FAILED. 9 passed; 2 failed`. `an_increment_and_a_decrement_reach_the_app` was written with the code in place and has a break.

Recorded breaks, each made by a script in a scratch copy of HEAD `f86a83de` with this task's files (`cargo test -p framebind-apple --lib ffi::tests::accessibility`), the file restored and compared equal each time (the first four also in place, with the same results):
- a null view taken, a null hook taken: `attach_refuses_null_and_dead_handles`;
- a second attach taken: `a_second_attach_is_refused` (host and macabi);
- the finite check removed: `hit_test_refuses_non_finite_points`;
- a dead handle's flush answering true: `a_dead_handle_flush_is_refused`, `destroy_drops_queued_actions_unrun`;
- the tree built at each question: `elements_build_the_tree_once`;
- `appear` activating while not running; stopping ignored: `appear_activates_only_when_running`;
- the post inside the host's guard: `events_are_raised_after_the_guard`;
- the post with no guard of its own: `a_panicking_post_keeps_the_answer`;
- the empty flush answering true: `an_empty_flush_wants_no_frame` and others;
- `want_frame` dropped: `the_flush_runs_a_queued_click`;
- `flush_scheduled` left set: `a_flushed_click_settles_to_rest`, `appear_activates_only_when_running`;
- the queue run on destroy: `destroy_drops_queued_actions_unrun`;
- `forget_tree` with the text kept: `a_kept_text_background_masks_the_tree`; the background with no adapter: the same and `background_replaces_the_tree`;
- the report's line dropped: `report_logs_trees_and_assistive` and others;
- the hit test at scale 1: `a_hit_is_asked_in_points`; the deadline with no adapter: `a_held_change_is_a_deadline`; every action a click: `an_increment_and_a_decrement_reach_the_app`;
- `appear` run with the host's guard dropped: `a_question_inside_an_export_answers_null`; a panic answering a pointer: `a_panicking_question_answers_null`;
- the class not asked (macabi): `attach_refuses_what_is_not_a_view`.
The two Swift breaks (the flush left out, the flush after the drain) are tasks 8's and 9's, as planned.

Verify (each build through `one-at-a-time.sh`, with 5 GB or more free). In the shared tree:
- `scripts/build-apple.sh catalyst --check`: `ok nm`, `ok swiftc`, `ok otool`, `fonts=1`, `metal=apple9`, `ok check`, `ok cargo-ios`; `scripts/build-apple.sh mac --check`: `ok nm`, `ok swiftc`, `ok otool`, `fonts=1`, `metal=apple9`, `ok check`;
- `scripts/build-apple-test.sh`: `build-apple-test.sh: all cases pass`; `scripts/check-size.sh`: `file sizes: ok`; `scripts/check-doc-facts.sh`: `check-doc-facts: 264 rows, 330 constants agree`; `rustfmt --edition 2024 --check` on `lib.rs` (the whole crate) and `tests/header.rs`: exit 0.
In the scratch copy of HEAD `f86a83de` with this task's files, since `framebind-render` did not compile in the shared tree for part of the day (another session's open edit: `error[E0015]: cannot call non-const function `kind_index` in constants`); the copy's `framebind-apple` was equal to the shared one:
- `cargo test -p framebind-apple`: `518 passed`, `11 passed`, `6 passed`, `test no_freed_block_holds_the_password ... ok`, `8 passed`, `3 passed`, 0 failed; the same counts with `--target aarch64-apple-ios-macabi`;
- `cargo clippy --target <t> -p framebind-apple --all-targets -- -D warnings`: `Finished` for `aarch64-apple-ios-macabi`, `aarch64-apple-ios` and `aarch64-apple-darwin`;
- the function limits and `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-apple --no-deps`, macabi and darwin: `Finished`, `Generated`;
- step 4a: `nm -u` on the release `libframebind_gallery_apple.a`, counting `UIAccessibilityTraitToggleButton`, `UIAccessibilitySpeechAttributeAnnouncementPriority` and `UIAccessibilityPriorityHigh`: 0 for `aarch64-apple-ios` and 0 for `aarch64-apple-ios-macabi`, with 16 `UIAccessibility` lines in each, so the classes are linked. With the toggle trait read from the bindings' static (in the copy, restored): 1 and 1.

Read in the running Catalyst app with `ax-dump` (the terminal has the Accessibility grant), the window at (730, 58) on the screen: Home's 35 elements with labels and roles; `--press List` opened the List page and `--press Back` returned, so an action goes through the hook, the flush and the frame; frames are the screen's. A scratch client's `AXUIElementCopyElementAtPosition` found "Back" and "Lab" at their own boxes, so the hit test's point is right for a window away from the screen's corner on Catalyst, where UIKit's screen is the window's space; an iPad window elsewhere on the screen is not tested (to verify 13). To verify 6 is settled: Catalyst bridges the elements, their frames and `AXPress`.

Found, not fixed here:
- **A hit on a List row answers its Delete**, not the row: the core gives the hidden swipe button the row's whole box and it comes last. Touch exploration with VoiceOver on an iPhone lands there too. Item 17 b's fold takes it away (fix round 1, below).
- In the background a question builds the tree again from the wiped app (masked secrets, the other text), as `forget_tree`'s doc says. On a Mac an accessibility client can ask a hidden app.

For task 7:
- With no assistive technology running, `UIAccessibilityConvertFrameToScreenCoordinates` returned a subview's bounds unconverted in a plain Catalyst app: compare frames with that in mind, or with a view at the window's origin.
- `attach` needs a real `UIView`; the exports answer null off the main thread.
- The second `attach` on a host is refused, so each check that needs a fresh view makes a host.

For AR7 (the native Mac app):
- As it is: the header, the exports' guards and refusals, the hook, `_appear`, `_flush`, `_report`, `HostSession`'s wrappers (`Common/`), and in Rust the mapping, the glue, the queue and the pacing behind `ElementPort`.
- UIKit only: `is_view`, `uikit/` (the element classes, `notify.rs`, `symbols.rs`), the `cfg(any(test, target_os = "ios"))` split in `host.rs`, whose macOS arm refuses the attach, and in `iOS/HostSceneDelegate.swift` `AccessibilityHook` (plain Swift, private there; it moves to `Common/` when the second shell uses it) and `AssistiveTechnology` (UIKit's notifications; AppKit has `NSWorkspace.isVoiceOverEnabled`).
- To decide there: the Mac host's tests use `FakePort` under `cfg(test)` on the same target the real adapter builds for; AppKit's hit test takes a point of the screen with its origin at the bottom left, and the export takes the view's points from the top left; `macOS/HostApp.swift`'s after-call step begins with the flush.

#### Fix round 1 (2026-12-17)

Files: `crates/framebind-core/src/accessibility/mod.rs` and its `tests/mod.rs`, one line each in core's `src/lib.rs` and `tests/public_api.rs`, two in `docs/public-api/framebind-core.txt`; in `crates/framebind-apple/src/`: `accessibility/mod.rs`, `shared.rs`, `mapping/filter.rs`, `mapping/tests/gallery.rs`, `mapping/tests/shapes.rs`, `ffi/mod.rs`, `ffi/tests/accessibility/fake_port.rs`, `host.rs`; the header; `Common/HostSession.swift`, `iOS/HostSceneDelegate.swift`; docs: `host-contract.md`, `status.md`, `CHANGELOG.md`, `reference/framebind-core.md`, the design (5.4's row), this plan.

1. **M1, the density.** `the_elements_follow_the_density`: the scale after a question is the host's, and after `config` at 3.0 and a flush that builds the tree it is 3.0.
2. **M2, the `nm -u` check** of the three iOS 17 names in `build-apple.sh` is AR13's, which has the script open. Nothing here runs it in a build.
3. **M3, a panicking action keeps the frame.** `Shared` holds `frame_wanted`: true while an action runs, so one that panics counts as having run, and else by the action's own answer. The export reads it after the guard that catches the panic (`AppleHost::take_accessibility_frame`, which sets the host's `want_frame` by the same value), so the post's own guard is gone. Actions behind a panic stay queued, and a guard that also runs on unwind (`Running`) calls the hook for them. An action the app refuses wants no frame. Tests: `a_panicking_action_keeps_the_frame`, `an_action_the_app_refuses_wants_no_frame`.
4. **M4, a refused attach** ends a check run and is an `assertionFailure` in a debug build; the result is no longer discardable.
5. **L1.** A return to the foreground calls `accessibilityAppear(running: true)` when VoiceOver or Switch Control runs and a layer is attached. With none running nothing is called: `false` would turn off a tree UIKit asked for on its own.
6. **L2.** `isSpeakScreenEnabled` and its notification are out of `AssistiveTechnology`; the header, the contract and the class's doc say so.
7. **L3.** `HostSession.accessibilityHitTest` answers nil when Rust answers the attached view.
8. **L4.** The contract names iOS 18 for the hit-test override, the CHANGELOG says "can read", and the contract, `ffi/mod.rs` and this plan say a panicking post loses the rest of that flush's notifications.
9. **Item 17 b, the fold.** Core: an extra action's button carries the class name `EXTRA_ACTION_CLASS` (`"framebind.extra_action"`), the one node that has one. Mapping (`filter.rs`): such a node is `Hidden` when its owner holds exactly one other child and that child is a leaf (`offered_by`); that leaf lists it in `custom_actions` (`owner_spoken_for`, which looks through generic containers); `node_at` skips it always. Tests: `a_lone_leaf_takes_its_owners_extra_actions`, `an_extra_action_with_no_lone_leaf_stays`, `list_rows_offer_delete_as_an_action` (it was `list_rows_list_their_delete_button`), `a_hit_on_a_row_is_the_row` through the export. The element side needed no change. The heap pins did not move. Android has the same cause by reading: an open item in `status.md`.

Failing first: `extra_actions_are_buttons_after_the_children ... FAILED` (`left: None right: Some("framebind.extra_action")`), and in `framebind-apple`, `135 passed; 5 failed`: `a_lone_leaf_takes_its_owners_extra_actions` (`left: Leaf right: Hidden`), `an_extra_action_with_no_lone_leaf_stays` (`the element, not the action`), `list_rows_offer_delete_as_an_action` (`no Delete is a stop of its own`), `a_hit_on_a_row_is_the_row`, `a_panicking_action_keeps_the_frame` (`the first action ran: its frame is owed`). `the_elements_follow_the_density` and `an_action_the_app_refuses_wants_no_frame` passed when written and have breaks.

Recorded breaks, each in place under the build lock, the file restored and compared equal (`cargo test -p framebind-apple --lib accessibility`):
- `accessibility_elements` at density 1.0, `accessibility_flush` at density 1.0: `the_elements_follow_the_density`, each;
- the answer read inside the guard: `a_panicking_action_keeps_the_frame`, `a_panicking_post_keeps_the_answer`;
- no flush asked for the actions behind a panic; a lone panic that wants no frame: `a_panicking_action_keeps_the_frame`, each;
- every action wanting a frame: `an_action_the_app_refuses_wants_no_frame`;
- no marker in the core: `list_rows_offer_delete_as_an_action`, `a_hit_on_a_row_is_the_row`;
- a folded action kept as an element; the leaf not offering it: `list_rows_offer_delete_as_an_action`, `a_lone_leaf_takes_its_owners_extra_actions`, each;
- a hit that finds extra actions: those two, `an_extra_action_with_no_lone_leaf_stays` and `a_hit_on_a_row_is_the_row`;
- folded beside several elements; folded into a container: `an_extra_action_with_no_lone_leaf_stays`, each.
The Swift changes have no test of their own: `catalyst --check` runs the attach, and the rest waits for task 8's walk.

Verify (in the shared tree, through `one-at-a-time.sh`, 5 GB or more free):
- `cargo test -p framebind-apple`: `524 passed`, `11 passed`, `6 passed`, `test no_freed_block_holds_the_password ... ok`, `8 passed`, `3 passed`; with `--target aarch64-apple-ios-macabi`: `520 passed` and the same others; 0 failed;
- `cargo test -p framebind-core`: `1306 passed`, `15 passed` (the public-API list among them), `8 passed`, `5 passed`, 0 failed;
- `cargo clippy --target <t> -p framebind-apple --all-targets -- -D warnings` for macabi, ios and darwin, and `cargo clippy -p framebind-core --all-targets -- -D warnings`: `Finished`; the function limits on both crates, macabi and darwin: `Finished`; doc on both: `Generated`. The first run of darwin, core and the macabi limits stopped on files another session's clean-up took out of `target/` (`No such file or directory`), and the first macabi test run on `framebind-widgets` (`cannot find type `ThemeSource``, another session's open edit); all passed on the second;
- `scripts/build-apple.sh catalyst --check` and `mac --check`: `ok nm`, `ok swiftc`, `ok otool`, `fonts=1`, `metal=apple9`, `ok check`, each; `build-apple-test.sh: all cases pass`; `file sizes: ok`; `check-doc-facts: 266 rows, 332 constants agree`; `rustfmt --check`: no diff;
- the Catalyst gallery, open for about 5 s: after `--press List`, `ax-dump` lists no element "Delete", and each row has it among its actions (`Name:Delete`).
