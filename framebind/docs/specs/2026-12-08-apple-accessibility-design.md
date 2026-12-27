# Apple accessibility: the app's tree in UIKit's accessibility on iPhone and Mac Catalyst (design)

**Date:** 2026-12-08
**Status:** design, decided (every item of section 13, the last on 2026-12-09), not built. The plan is [`../plans/2026-12-08-apple-accessibility.md`](../plans/2026-12-08-apple-accessibility.md).
- **The ask:** the maintainer asked for it on 2026-12-08 ("implement accessibility tree"). It pulls forward the iOS half of `docs/status.md`'s "After Android v1: iOS and desktop accessibility adapters".
- **Reviews:** revised after review 1 and its re-review (`.superpowers/sdd/2026-12-08-apple-accessibility/review-1.md`), and after the review of the rewrite for c (`review-2.md` in the same folder, 2026-12-09).
- **Rewritten for option c:** on 2026-12-08 the maintainer decided the adapter (option c, our own adapter in Rust), the shown secret (D-SEC-23 a), the three test tools and the upstream drafts. The design was rewritten for c the same day.
- **Decided on 2026-12-09:** porting from `accesskit_ios` 0.3.0 with notices (section 13 item 16; 5.2).
- **Decided on 2026-12-09 too:** items 5 (a), 10 (approved), 11 (b), 12 (confirmed) and 14 (b) of section 13, and no BSD notice file in the gallery's bundle (5.2). Nothing in this design is open. Section 14 records each review item and each decision, and where it landed.

**Surfaces:**
- the root `Cargo.toml` (two workspace pins) and `Cargo.lock`;
- `crates/framebind-host` (the change pacing, section 13 item 5 a);
- `crates/framebind-apple`: a new `accessibility/` module (the mapping, the glue, the element classes), new exports, their checks and tests, `THIRD-PARTY.md`;
- `apple/FramebindHost` (the Swift shell: `HostView`, with one `@objc` getter for the text input view, section 13 item 11 b; `HostSession`, `HostSceneDelegate`, `FrameDriver`);
- a read-only AX dump tool for the Mac; `benchmarks/apple-swiftui` (no page change; its tree is read by the same tool);
- a Firebase Test Lab script; issue drafts for AccessKit;
- `docs/guides/building-an-app.md` (where app authors learn to carry the BSD notice). `scripts/build-apple.sh` does not change for a notice file: the gallery's bundle carries no notice file (the maintainer, 2026-12-09).

Android behaviour is unchanged.

**Decision labels:**
- D-IOS-21: the adapter and the slice, option c, replacing D-IOS-15;
- D-SEC-23: what a shown secret shows in the Apple tree, and who can read it;
- D-A11Y-08: the change pacing in `framebind-host` (item 5 a, decided 2026-12-09).

`docs/decisions.md` holds D-IOS ids up to D-IOS-20, D-SEC up to D-SEC-20 and D-A11Y up to D-A11Y-07 (read 2026-12-09); the text-input slice also holds D-IOS-19, D-SEC-21 and D-SEC-22.

**Read first:** the [iOS host design](2026-11-15-ios-host-design.md) §9 (accessibility; §9.3 and §9.4 are the target this design builds) and §12.6; the [VoiceOver adapter experiment](2026-11-15-voiceover-adapter-experiment.md) (its option B is a first form of option c); D-IOS-04 and D-IOS-15 in [`../decisions.md`](../decisions.md); the [text-input design](2026-12-08-apple-text-input-design.md) §5.11, §5.15, §5.16 and its plan's "Order and parallel work"; [`../host-contract.md`](../host-contract.md) §11.

Paths are relative to `framebind/`. "The reference crate" is `accesskit_ios` 0.3.0 as published on crates.io, read and in parts ported (section 5.2); its file and line numbers are those of the extracted `.crate` (SHA-256 `148b2c5cfd95dda1e5206d1b992125edfbb2a22e01d760ef82ff27a0271e718f`, `.cargo_vcs_info.json`: AccessKit commit `6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8`, path `adapters/ios`). **(to verify)** marks a fact a builder checks before code relies on it; section 10 lists them.

## 1. Why

- **The maintainer's ask (2026-12-08):** "implement accessibility tree". The Firebase Test Lab iOS plan needs it, and so do VoiceOver, Voice Control, Switch Control, Full Keyboard Access and every tool that reads the tree (XCUITest, a Mac's Accessibility API).
- **What exists:** the core builds a full `accesskit::TreeUpdate` from the last paint (`crates/framebind-core/src/accessibility/mod.rs:165`, `build`). Android hands it to TalkBack through the patched `accesskit_android` (`crates/framebind-android/src/accessibility/mod.rs`).
- **What the Apple host has:** nothing.
  - `AppleHost` holds `NoAccessibility` (`crates/framebind-apple/src/host.rs:50`, `:148`; the type is `crates/framebind-host/src/host/mod.rs:126`, read 2026-12-09).
  - `HostView` has only `accessibilityPerformEscape` (`apple/FramebindHost/Sources/FramebindHost/iOS/HostView.swift:141`, text-input task 2).
  - No `accessibilityElements` and no `isAccessibilityElement` exist in `apple/` or `crates/framebind-apple` (checked with `command grep`, 2026-12-08).
- **An earlier decision:** D-IOS-15 (2026-11-15) chose `accesskit_ios` `=0.2.2` with an 11-line glue fix, from a side-by-side experiment against an own `objc2` 0.6 adapter. On 2026-12-08 the maintainer chose our own adapter instead (section 5.1).

## 2. Scope

**In scope (phase 1)**

1. Our own adapter in Rust on `objc2` 0.6.5 and `objc2-ui-kit` 0.3.2, over `accesskit_consumer` 0.39.2 (5.1, 5.2).
2. The mapping, the element classes, the container on `HostView`, actions through a bounded queue, notifications (5.3, 5.4).
3. The four gaps the probe found in the reference crate, built in from the start: a text-only scroll view stays a container, extra actions are custom actions, a modal dialog is a modal group, announcements are spoken and not listed (4.2).
4. Secrets: masked fields are bullets and secure; a shown field is read out (D-SEC-23, decided).
5. Text fields as elements; the focused field's element forwards `UITextInput` to `KeyInputView` (section 13 item 11 b, decided; 5.6).
6. Tests: Rust on the Mac host (the mapping on the gallery's real trees), a `harness = false` test on the Catalyst target, the in-app walk with its at-rest check, the Mac's Accessibility API reader against the SwiftUI twin, and one Firebase Test Lab Robo run on an iPhone (section 7).
7. Rule 17: the gallery's tree against the SwiftUI twin's on Home, List, Fields and Text (section 8).
8. Issue drafts for AccessKit about the four gaps, in the repository for the maintainer to read and post (decided; nothing is filed by an agent).

**Not in scope (phase 2 and later, section 9)**

- A "new screen" signal from the core (`UIAccessibilityScreenChangedNotification` on a navigator push or pop), and `UIAccessibilityPageScrolledNotification` with a page position.
- Automation identifiers (`accessibilityIdentifier`): the core sets no `author_id`.
- Dynamic Type, Bold Text, Reduce Motion and the other I5 host values.
- Native chrome's own accessibility (the look design's phase 4): UIKit bars are their own elements beside `HostView`.
- Any VoiceOver, Switch Control or Voice Control walk-through by a person as the test method (rule 15, D-IOS-04).

## 3. Constraints

1. **Android does not change** (rule 5). The pacing move, if chosen (5.6), is checked by Android's unchanged tests. No pin that Android builds moves: `accesskit_consumer` stays `=0.39.2` (5.1).
2. **Platform access straight from Rust** (guideline 25, D-PLUGIN-15). The adapter, the mapping and the element classes live in Rust. Swift forwards two UIKit questions to Rust (the elements and the hit test; it answers `isAccessibilityElement` itself, with no export) and schedules frames.
3. **One `objc2` family.** The adapter uses the workspace's `objc2` 0.6.5 and the 0.3.2 family; no second family, no `accesskit_ios` (the maintainer, 2026-12-08).
4. **Hostile input** (guideline 38, rule 69). Handles, the view pointer, hit-test points and every queued action are checked in Rust. An action names a node id that the core checks again (`App::accessibility_action`).
5. **Secrets** (rules 7 and 8, guideline 37): section 6.
6. **Rule 11:** nothing built while no assistive technology asked; no frame and no deadline at rest; heap-count tests at exact numbers for every per-event and per-frame path (5.7).
7. **`cfg`:** two gates, by what the code names.
   - The element classes need UIKit, which the macOS host build of `framebind-apple`'s tests cannot link. They and the UIKit crates (`objc2-ui-kit`, `objc2-core-foundation`, `objc2-foundation`, `objc2`) build for `target_os = "ios"` only (the iPhone, the simulator and Catalyst all have it).
   - The mapping, the glue and the queue name no UIKit type. They and the two crates they read, `accesskit` and `accesskit_consumer`, are declared and built under `cfg(target_vendor = "apple")`, so they build on the Mac host and its `cargo test -p framebind-apple` tests them. `framebind-core` does not re-export `accesskit_consumer`, so `framebind-apple` declares both itself. This is a `cfg`, not a new crate: both are workspace pins `framebind-core` already uses.
   - The iOS host design §9.2's `cfg(target_vendor = "apple")` would put UIKit in the macOS test build.
8. **The export queue** owns:
   - `crates/framebind-apple/src/ffi/mod.rs`, `ffi/tests/mod.rs`, `codes.rs`, `host.rs`, `lib.rs`;
   - the header, `tests/header.rs`, the `nm` fixtures;
   - `HostSession.swift`, `HostSceneDelegate.swift`, `HostView.swift`, `FrameDriver.swift`;
   - `crates/framebind-host/src/host/mod.rs`.
   The look plan's task 8 lists the same set (`docs/plans/2026-12-08-apple-look.md:515`).
   Its order is the maintainer's (2026-12-08):
   1. text-input 12 (committed: `8c61a886`);
   2. text-input 5, 6, 7, 8 (8b only if needed) and 9;
   3. text-input 3;
   4. the accessibility tasks that touch queue files: the plan's 6, 8 and 9 (task 9 edits `HostView.swift`);
   5. text-input 10.
   The look plan's task 8 takes the next free slot, never beside another queue task. The adapter's own module is built and tested outside the queue (plan).
9. **Ported code keeps its notices** (5.2; decided by the maintainer, 2026-12-09): AccessKit's copyright under the MIT licence, which is the licence taken from the crate's MIT OR Apache-2.0, and for Flutter-derived parts the Flutter engine's BSD notice, which every app that ships the Apple host carries.
10. **Xcode per command:** `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer`; nothing runs `xcode-select`.

## 4. Facts, with their sources

### 4.1 The reference crate (`accesskit_ios` 0.3.0), read as untrusted data

The adapter is ours, but this crate is the nearest working reading of UIKit's accessibility protocols; section 5.2 says what is ported from it. No build script and no cargo ran inside the extracted crate.

| # | Fact | Source |
| --- | --- | --- |
| C1 | Release 0.3.0 on 2026-12-06; MIT OR Apache-2.0; `adapter.rs`, `node.rs`, `text.rs` and `text_input.rs` say "Derived from the Flutter engine", under Flutter's BSD-style licence (`LICENSE.chromium`, named but not shipped in the crate). | `CHANGELOG.md:3`; `Cargo.toml:33`; `adapter.rs:6-9`; `ls` of the crate |
| C2 | It is on the `objc2` 0.5 generation (`objc2 0.5.1`, `objc2-foundation 0.2.0`, `objc2-ui-kit 0.2.0`) and needs `accesskit_consumer 0.39.3`. | `Cargo.toml:48-93` |
| C3 | It panics off the main thread (`MainThreadMarker::new().unwrap()`) and owns `'static` handlers. | `adapter.rs:350-358` |
| C4 | The host view forwards `isAccessibilityElement`, `accessibilityElements` and `accessibilityHitTest:withEvent:`; the elements array is autoreleased (+0); the first question builds the tree (lazy activation). | `adapter.rs:306-323`, `:566-619` |
| C5 | It activates itself when VoiceOver, Switch Control or Speak Screen turns on, and deactivates when none runs; Voice Control, Full Keyboard Access and XCUITest reach it only through lazy activation. | `adapter.rs:102-124`, `:263-278` |
| C6 | An element resolves its node through a weak context on each read; actions run inside a borrow of the tree. | `node.rs:529-549`, `:341-429` |
| C7 | Traits from roles, container types, label and value rules, and the frame conversion (px divided by `contentScaleFactor`, then `UIAccessibilityConvertFrameToScreenCoordinates`). | `node.rs:81-213`; `util.rs:37-63` |
| C8 | The leaf and container rule: a node with a value, a toggle or a non-focus action is a leaf whose descendants are hidden; a node with `Focus` is a container only when a child has an action or is a container. | `filters.rs:19-47`, `node.rs:431-447` |
| C9 | Scroll: `Up` asks `ScrollDown`, `Down` asks `ScrollUp`; `Left`/`Next` ask `ScrollLeft`, `Right`/`Previous` `ScrollRight`. | `node.rs:397-429` |
| C10 | Events: `layoutChanged` on structure changes and focus moves; live nodes announced with priority High or Low, queued; `screenChanged` only when a placeholder becomes a tree; a private notification number 1017 for a selection change. | `event.rs:133-305` |
| C11 | Text inputs: an editable input's element conforms to `UITextInput`, forwarding to the app's editing view (with the crate's own `TextPosition` and `TextRange` classes) or to a stand-in; a private trait bit `0x800000000000` is cleared from its traits. | `text_input.rs:11-14`, `:47`, `:176-187`, `:485-531`; `adapter.rs:458-485` |
| C12 | Absent: `accessibilityCustomActions`, `accessibilityViewIsModal`, `UIAccessibilityPageScrolledNotification`, `accessibilityPerformEscape`. | `command grep -n -i` over `src/`, 2026-12-08 |
| C13 | `accesskit_consumer` masks a `PasswordInput`'s value itself (one bullet per character). The 0.39.3 change against 0.39.2 is one statement for grafted subtrees (`tree.rs:263`). | `accesskit_consumer-0.39.3/src/node.rs:857-891`; `diff -r` of the two crates |

### 4.2 What the reference crate does with the core's trees (a scratch probe on this Mac)

A scratch Rust binary for `aarch64-apple-ios-macabi` (no app bundle, deleted after) built trees the way the core builds them and walked the elements through `objc2` 0.6 messages. It printed numbers and its own fixed strings only.

| # | Finding |
| --- | --- |
| P1 | A plain Catalyst binary runs `UIView`, an adapter, `accessibilityElements`, labels, values, traits, frames, `isSecureTextEntry` and `accessibilityActivate` on its main thread. A `UIWindow` cannot be made there (an `NSInternalInconsistencyException`: the Mac application object does not exist), so frames are view-local and hit testing answers nothing. |
| P2 | `cargo test --target aarch64-apple-ios-macabi --test <name>` with `harness = false` runs on the process's main thread; the test must link UIKit. (A scratch crate's test; `framebind-apple`'s own test binary for that target is not tried.) |
| P3 | `contentScaleFactor` follows the layer's `contentsScale`: set to 2, it read 2. `HostView` sets `contentsScale` to `nativeScale`, the scale the shell sends as the density, so dp equals points. |
| P4 | A masked field (`PasswordInput`, bullets): value bullets, `isSecureTextEntry` true. A shown field (`TextInput`): the clear value, `isSecureTextEntry` false. |
| P5 | **A scroll stop with text only** (a `ScrollView` with `Focus`, two `Label`s under a `GenericContainer`): one unlabelled leaf; the paragraphs are unreachable. |
| P6 | **Extra actions** (a `ListItem` with `Click` and a `Delete` button child, as `swipe_row` builds them): one leaf; no custom actions; Delete is unreachable. |
| P7 | **Announcements** (a zero-size, touch-transparent, live `Label`): listed as an element with a zero frame. |
| P8 | **A modal dialog** as the core builds it: a container of type `none`, `accessibilityViewIsModal` false. |

P5 to P8 are the gaps our adapter closes from the start (5.3), and the subjects of the AccessKit issue drafts (decided: drafts only).

### 4.3 Size, measured (scratch crates, deleted after)

All figures are from toy crates and toy apps, not the gallery. Built with the workspace's release profile (`lto = true`, `codegen-units = 1`, `strip = true`, `opt-level = 3`), Rust 1.100.0, `aarch64-apple-ios`, deployment target 16.0; each static library linked into a toy C host app with `-dead_strip` and stripped with `strip -x`.

| Build (a toy app) | App file (B) | All segments (B) | Over "base + consumer" |
| --- | --- | --- | --- |
| Base + consumer: `accesskit`, `accesskit_consumer` 0.39.2 (a `Tree` built), `objc2` 0.6.5, `objc2-foundation` 0.3.2 | 348,888 | 295,815 | |
| **Option c skeleton:** the same, plus `objc2-ui-kit` 0.3.2 and `objc2-core-foundation` 0.3.2 with the features of 5.1, one `define_class!` element class (label, value, traits, frame through `UIAccessibilityConvertFrameToScreenCoordinates`, activate), a container array and one posted notification | 399,808 | 342,418 | +46,603 |
| For comparison, the reference crate 0.3.0 in the same harness (an earlier run of the same day) | 567,264 | 515,837 | +219,198 over that run's base + consumer (296,639 B) |

- The skeleton is a lower bound for option c: the full adapter (about 2,450 lines of Rust, the plan) adds code, and its share is to verify 1 on the gallery's own archive.
- `objc2-ui-kit`'s features are bindings; what links is what the adapter calls.
- Clean release builds of the two toy crates took 15.6 s and 17.2 s of wall time (other sessions shared the machine, so the figures are noisy); the gallery's clean build is to verify 1.
- Option c adds no second `objc2` family: the reference crate's 0.5 family cost about 1.7 KB in a toy app (an earlier measure of the same day), and c has none of it.

### 4.4 The repository

| Fact | Source |
| --- | --- |
| The Apple host's UI thread is the main thread: the shell calls every export there, a debug build asserts it, and the handle table is per thread. | `crates/framebind-apple/src/ffi/mod.rs:6-9`, `:55-60` |
| An export holds the host through a guard, and the table refuses a second guard for the same host. | `ffi/mod.rs:125-131` |
| The accessibility seam: `AccessibilitySync` (`sync`, `update`, `trees_built`, `deadline_ns`, `forget_tree`); `HostCore::frame` syncs after each frame; `foreground(false)` hands the masked tree over and calls `forget_tree` unless `keep_text_in_background`. | `crates/framebind-host/src/host/mod.rs:101-121`, `:630-653`; `host/background.rs:22-25` |
| Android's pacing: routine changes once per `DEFAULT_INTERVAL_MS` (100), urgent at once, a held change as a deadline, at most `MAX_PENDING` (64) event batches; `forget_tree` keeps pending events. | `crates/framebind-android/src/accessibility/mod.rs:44`, `:52`, `:208-330`, `:274-278` |
| The core: a masked secret is a `PasswordInput` of bullets; a shown one is a `TextInput` with its text. | `crates/framebind-core/src/accessibility/mod.rs:978-1037` |
| The core: extra actions are `Button` children over the owner's box; announcements are zero-size, touch-transparent, live `Label`s; a scroll stop gets `Focus`; a shown modal node gets `modal` and the page behind it is left out. | `accessibility/mod.rs:383-400`, `:440-460`, `:326-344`, `:320-321` |
| The List page's rows are `swipe_row`s whose swipe actions the core exposes as extra actions; the SwiftUI twin's rows have `swipeActions`, which the system lists as custom actions. | `crates/framebind-gallery/src/list.rs:147-148`; `benchmarks/apple-swiftui/Sources/ListPage.swift:76`, `:106-107` |
| The navigator gives a page no node of its own; only the top page is shown; a push clears the focus. | `crates/framebind-widgets/src/navigator/mod.rs:565-570`, `:631` |
| The workspace pins `objc2 =0.6.5`, `objc2-foundation =0.3.2` and `accesskit_consumer =0.39.2`. The lock holds no `objc2-ui-kit`. It holds `objc2-core-foundation` 0.3.2 and `dispatch2` 0.3.1 since look task 6d (commit `4ede2577`), which reaches them through `objc2-metal`'s `objc2-core-foundation` feature and adds no root pin; `bitflags` 2.13.2 is in it. So this slice always adds the root pin `objc2-core-foundation = "=0.3.2"`, and its one new lock entry is `objc2-ui-kit` 0.3.2. | `Cargo.toml:54`, `:66-76`; `crates/framebind-render/Cargo.toml:24-47`; `Cargo.lock` (read 2026-12-09) |
| `objc2-ui-kit` 0.3.2 and `objc2-core-foundation` 0.3.2: licence Zlib OR Apache-2.0 OR MIT (all three in `deny.toml`'s allow list); `UIAccessibilityElement`'s superclass in the bindings is `UIResponder`; `objc2-core-foundation` is an optional dependency of `objc2-ui-kit` behind its feature of that name (needed for `CGRect` and `CGPoint`). | `objc2-ui-kit-0.3.2/Cargo.toml:16`, `:37`, `:2267-2275`; `src/generated/UIAccessibilityElement.rs:14`; `objc2-core-foundation-0.3.2/Cargo.toml:38`; `deny.toml:23` |

### 4.5 Firebase Test Lab

| Fact | Source |
| --- | --- |
| Test Lab is deprecated and shuts down on 2027-09-30. | https://firebase.google.com/docs/test-lab/migrate |
| The no-cost plan allows 5 test runs a day on physical devices and 10 on virtual ones. | https://firebase.google.com/docs/test-lab/usage-quotas-pricing |
| Robo for iOS is beta: it "analyzes the structure of your app's user interface (UI) and then explores it methodically", and saves annotated screenshots, a video and a crawl graph ("screens as its nodes and actions as edges"). | https://firebase.google.com/docs/test-lab/ios/robo-ux-test |
| That Robo reads the accessibility tree: **to verify** (the pages read do not say so). The models `iphonese3` (iOS 18.4 and 26.3) and `iphone16pro` (iOS 18.3): **to verify** with `gcloud firebase test ios models list`. | https://firebase.google.com/docs/test-lab/ios/available-testing-devices |

## 5. Decisions

Each has options, a recommendation or the maintainer's answer, and its cost. Section 13 lists the rows.

### 5.1 The adapter (D-IOS-21): decided, option c

| Option | Code we own | Dependencies | Distance from Android |
| --- | --- | --- | --- |
| a. `accesskit_ios` 0.3.0 as is | Glue only | `accesskit_ios` and a second `objc2` family (0.5); the consumer pin to 0.39.3 | P5 to P8 stay; swipe actions unreachable |
| b. A vendored, patched `accesskit_ios` | Glue and about 200 patched lines to rebase at each release | As a | P5 to P8 patched |
| **c. Our own adapter in Rust on `objc2-ui-kit` 0.3** | About 2,450 lines of Rust (the plan), with ported parts (5.2) | `objc2-ui-kit` 0.3.2 and `objc2-core-foundation` 0.3.2; one `objc2` family; the consumer stays 0.39.2 | As close as we build it; P5 to P8 closed from the start |
| d. Swift elements over a node snapshot | A snapshot across the C boundary and the elements in Swift | None in Rust | Against D-PLUGIN-15 |

**Decided (the maintainer, 2026-12-08): c.** In the maintainer's words: our own Rust adapter on the `objc2` version we already use, with no second `objc2` copy. D-IOS-21 replaces D-IOS-15.

**What c brings in** (approved with c, rule 3):
- **`objc2-ui-kit = "=0.3.2"`**, a workspace pin with `default-features = false`, and in `framebind-apple` for `target_os = "ios"` only. Its features: `std`, `objc2-core-foundation`, `UIAccessibility`, `UIAccessibilityConstants`, `UIAccessibilityContainer`, `UIAccessibilityElement`, `UIAccessibilityCustomAction`, `UIAccessibilityIdentification`, `UIResponder`, `UIView`, `UIGeometry`, `UITextInput`, `UITextInputTraits`, `UIScreen`, `UIWindow`. The scratch skeleton built with exactly these (4.3).
- **`objc2-core-foundation = "=0.3.2"`**, a new root pin with `default-features = false`, used by `framebind-apple` for `target_os = "ios"` with `std`, `CFCGTypes` and `objc2`: `objc2-ui-kit` needs it for `CGRect` and `CGPoint`. The lock holds it already, at 0.3.2, through look task 6d's `objc2-metal` feature (4.4).
- **`objc2-foundation`** (the workspace's `=0.3.2`) gains features in `framebind-apple`: `NSArray`, `NSString`, `NSObject`, `NSAttributedString`, `NSNotification`, `NSRange`, `NSValue`, `NSDictionary`.
- **`accesskit` and `accesskit_consumer`** (the workspace's `=0.25.2` and `=0.39.2`) become normal dependencies of `framebind-apple` under `cfg(target_vendor = "apple")`, not `target_os = "ios"`: the mapping and the glue use them and are tested on the Mac host (constraint 7). Both are in the lock already.
- No `block2`: custom actions use the target and selector form.
- New lock entries: `objc2-ui-kit` 0.3.2 only. `objc2-core-foundation` 0.3.2 and `dispatch2` 0.3.1 are present since `4ede2577` and do not move.

**What leaves:** no vendored copy, no `objc2` 0.5 family, no `accesskit_ios`.

**The consumer pin stays `=0.39.2`.** Its one difference from 0.39.3 concerns grafted subtrees (C13), which the core never builds (one tree, `TreeId::ROOT`). So 0.39.2 serves, and the bump of the earlier revision, its Android re-checks and the `../mobile` lock item are gone.

### 5.2 What is ported from the reference crate, and its notices

Reading `accesskit_ios` 0.3.0 (MIT OR Apache-2.0) is allowed (the maintainer, 2026-12-08). Porting from it is allowed with notices (decided, the maintainer, 2026-12-09; section 13 item 16). Ported, adapted to `objc2` 0.6's `define_class!` and to our module layout:
- the leaf and container rule (C8), with P5's fix built in;
- the role-to-trait and container-type tables, and the label, value and hint rules (C7);
- the scroll-direction mapping (C9);
- the frame and hit-test conversions (C7);
- the announcement attributes and priorities (C10);
- the run-time lookup, through `dlsym(RTLD_DEFAULT, ...)`, of `UIAccessibilityTraitToggleButton` (iOS 17 and later) and of `UIAccessibilitySpeechAttributeAnnouncementPriority` (iOS 17 and later) (`util.rs:65-110`). The bindings' statics for these two symbols are never named: a strong link to a symbol missing on iOS 16 fails at launch. The plan's task 6 checks it with `nm`, once `AppleHost` links the classes;
- for section 13 item 11's option b, the forwarding half of C11 (`text_input.rs:189-478`) without its stand-in, and the element swap of `context.rs:91-116` (5.6); for option c, all of C11.

Not ported:
- the activation and status-observer machinery, which our glue replaces (5.3);
- the subclassing adapter;
- the private notification 1017 and the private trait bit, unless item 11's option c is chosen (then section 10, to verify 11). Under b the bit cannot enter (5.6).

**Notices** (decided, the maintainer, 2026-12-09):
- Each ported file starts with a comment naming its origin and AccessKit's copyright: "Portions derived from accesskit_ios 0.3.0. Copyright 2026 The AccessKit Authors. Used under the MIT licence; see THIRD-PARTY.md." (the line the reference's own files carry, `context.rs:1`).
- Where the source file says "Derived from the Flutter engine" (`adapter.rs`, `node.rs`, `text.rs`, `text_input.rs`; C1), the comment adds "Derived from the Flutter engine. Copyright 2013 The Flutter Authors. All rights reserved. BSD-style licence; see THIRD-PARTY.md." The rule for every ported file: it repeats every derivation and copyright line its source file carries, copied in step 1 of the plan's tasks 3, 5 and 9 from the scratch download. Only the Flutter string was searched across the crate on 2026-12-09.
- `crates/framebind-apple/THIRD-PARTY.md` holds:
  - the full MIT licence text, under "Copyright 2026 The AccessKit Authors", with a sentence that the MIT licence is the one taken from the crate's MIT OR Apache-2.0;
  - the full BSD licence text, under both lines "Copyright 2013 The Flutter Authors. All rights reserved." and "Copyright 2015 The Chromium Authors. All rights reserved." (the second is the only line `LICENSE.chromium` holds);
  - which files of `accessibility/` hold ported code, and from which reference file.
- The two texts are copied from `vendor/accesskit_android/LICENSE-MIT` and `LICENSE.chromium` (`vendor/accesskit_android/PATCHES.md:16-18`). Checked on 2026-12-09: both are byte for byte equal to the AccessKit repository's files at commit `6d0a5fef` (fetched from GitHub's raw files into a scratch folder, compared with `cmp`, deleted after). `LICENSE-MIT` holds no copyright line, so `THIRD-PARTY.md` adds AccessKit's from the source headers.
- **Every app that ships the Apple host carries the BSD notice.** The guides tell app authors so in `docs/guides/building-an-app.md`, a new section "1.7 Third-party notices" (the plan's task 12), and `docs/host-contract.md` §11's iOS line names it. The gallery's own bundle carries no notice file: the maintainer declined a copy line in `build-apple.sh` (decided, 2026-12-09; docs only). The notice is in the repository's `crates/framebind-apple/THIRD-PARTY.md`, and the guide tells app authors to carry it.

### 5.3 Threads, lifetime and the action path

**The thread.** UIKit calls elements and the host view on the main thread, which is the Apple host's UI thread (4.4). `App`, the consumer `Tree`, the elements and every `TreeUpdate` live there.

**Where the adapter lives.** In `AppleHost`, in place of `NoAccessibility`: an `AppleAccessibility<P>` that implements `AccessibilitySync` over an element port `P`. Three cases:
- `target_os = "ios"`: `P` is the UIKit port (the element classes);
- `cfg(all(test, not(target_os = "ios")))`: `P` is `FakePort`, which records calls, so the export tests run on the host;
- any other build: `NoAccessibility`, as today.

**What UIKit forces.** UIKit calls an element's methods outside any export, and the methods need the tree and the other elements. With our own elements there are no `'static` handlers to work around (C3), but the borrow rules stay:
- an element method reads the consumer `Tree` and the element map through `Shared` and never takes the host's guard;
- an action from an element never runs the app inside the method;
- an element method checks `MainThreadMarker::new()` and answers "nothing" (nil, 0, false, an empty array) when it is `None`; it never unwraps it (C3's panic is the case avoided);
- an element method takes every `Shared` borrow with `try_borrow` and answers "nothing" when it fails. No panic may reach UIKit: Objective-C frames cannot catch a Rust unwind, so a panic out of a `define_class!` method takes the app down (how, abort or undefined behaviour, is not checked here; the rule avoids the case);
- no Objective-C message is sent while a `Shared` borrow is held. An element is made with `initWithAccessibilityContainer:` before the map is borrowed for its insert; elements leaving the map are moved out under the borrow and released after it ends, since an element's dealloc can ask `accessibilityContainer`, which reads the map (`context.rs:112-114`).

**The action path** (kept from the revision; the busy retry changed after review 2):

1. **`Shared`.** The glue and the elements share one `Rc<Shared>`, holding:
   - the consumer `Tree` (borrowed for reading by element methods);
   - **the element map**, node id to element, so a container's `accessibilityElements` and an element's dynamic `accessibilityContainer` reach the other elements (they hold only `Weak<Shared>`). Its type comes from the port (`ElementPort::Elements`): the UIKit port's map holds `Retained<Element>`, `FakePort`'s holds fake ids, so the glue names no UIKit type;
   - the view's address, cleared at destroy (under item 11 b the text input view is asked from the view on each use and never kept, 5.6);
   - a bounded action queue, `MAX_QUEUED_ACTIONS` (32), whose room is taken at attach, so queueing allocates nothing; past it the newest is refused and counted (guideline 36); an action holds a node id and an action kind, no text;
   - an `activated` flag and a `deactivated` flag, a `flush_scheduled` flag, a `retry_wanted` flag, and a `busy` depth (raised while a question export or an element method runs);
   - the shell's hook.
2. **The hook.** An element method only writes to `Shared`. It calls the hook only when `flush_scheduled` goes from clear to set, so a flood of actions schedules one main-queue block. A refused action calls none.
3. **Swift's hook** does nothing but `DispatchQueue.main.async { afterCall(false) }`.
4. **`framebind_host_accessibility_flush(host)`** runs under the export guard:
   - while `busy` is raised it answers "busy" (false), runs nothing, keeps `flush_scheduled` set and sets `retry_wanted`;
   - when `busy` falls back to 0 with `retry_wanted` set, the glue clears `retry_wanted` and calls the hook once, so a busy answer is retried on the next run-loop turn with no frame needed. Only a flush that answered busy sets the flag: every element method raises and lowers `busy`, and a retry keyed on `flush_scheduled` alone would post a second block after each `accessibilityActivate`;
   - otherwise it clears `flush_scheduled`, takes the queue and hands each action to `App::accessibility_action`, which checks the node id again;
   - it follows the flags: an activation hands the whole tree and calls `App::set_accessibility_active(true)`; a deactivation drops the elements and turns accessibility off;
   - it syncs, takes the pending notifications and returns "frame wanted". The export posts the notifications after the guard is gone.
5. **When the flush runs.** After every call into the host and after every frame (the shell's after-call step). The exception is the two question exports (`_elements`, `_hit_test`), which are not followed by `afterCall`; `isAccessibilityElement` has no export (Swift answers false). With nothing queued the flush touches no heap and returns false.
6. **The order inside `afterCall`:** the flush first, then `KeyInputView`'s request drain (text-input task 6), then `scheduleFrame(wanted || flushed)`, then the Back sync. A field that an accessibility action focuses queues its `START_INPUT` inside the flush: `App::accessibility_action` runs `flush_then_wipe`, whose runtime flush calls `sync_input`, which queues it at once, with no frame (core `app/mod.rs:1379-1384`, `app/wipe.rs:105-107`, `app/mod.rs:486-494`, `:2707`; read 2026-12-09). The drain that follows in the same turn makes `KeyInputView` first responder; with the drain first, the request waits for the next call's or frame's `afterCall`. The plan's task 9 test `a_field_element_activates_the_keyboard` depends on this order.
7. **A question while another export holds the guard.** The two question exports need the guard. UIKit asks only from its own calls, which run outside an export, unless an export's own Objective-C call makes UIKit ask at once. Then the second guard is refused and the export answers NULL. `HostView.accessibilityElements` returns nil, which UIKit reads as "no elements in the view now", and `accessibilityHitTest` returns nil, "nothing at this point", for that one question. What VoiceOver does then (keeps its element and asks again on its next move, by assumption) is to verify 17. No state changes, and the next question after the export returns answers in full.

**Activation.**
- UIKit's first question comes through `framebind_host_accessibility_elements` or `_hit_test`: the export builds the whole tree into `Shared` before it answers (the app is in reach there), and calls `set_accessibility_active(true)`.
- When an assistive technology turns on while nothing asks: the shell watches `UIAccessibility.voiceOverStatusDidChangeNotification`, `switchControlStatusDidChangeNotification` and `speakScreenStatusDidChangeNotification` and calls `framebind_host_accessibility_appear(host, running)`, with `running` true when one of them runs; it activates only then.
- When all three turn off, the same export deactivates; Voice Control, Full Keyboard Access and XCUITest stay with lazy activation (C5's limit, to verify 8).
- `framebind_host_accessibility_appear` also runs from the first layout with a layer, so VoiceOver running at start gets the tree.

**Lifetime.**
- **The view.** Its pointer is passed once (`framebind_host_accessibility_attach`) and kept as an address, as `LayerWindow` keeps the layer (`host.rs:36`). The shell keeps the view alive until `framebind_host_destroy` returns. A null pointer is refused.
- **The hook's context.** `HostSceneDelegate` keeps the small `AccessibilityHook` object whose unretained pointer is the hook's context, and releases it only after `framebind_host_destroy` returns, so a hook call never reaches a freed object.
- **The elements** are kept in `Shared`'s map by node id while their node is in the tree, so an element keeps its object across updates. The one exception is item 11 b's swap of a text field's element when its field gains or loses the focus (5.6). They are released when the node leaves; VoiceOver's own reference keeps a focused one alive until it moves. Each element holds a weak reference to `Shared`, so one kept past its node, or past destroy, answers nothing.
- **`forget_tree`** (the move to the background, a lock) and a deactivation drop the tree and every element, and keep the pending notifications, as Android does (4.4).
- **`destroy`** drops everything. Queued actions are dropped, not run, and a flush the hook scheduled before the destroy finds a dead handle and is refused.

**Re-entrancy.** An export posts notifications after it drops its guard; a UIKit question during a post reaches a free host; an action during a post is queued, as every action is. Posting while a `Shared` borrow is held is never done (the experiment's pitfall list).

### 5.4 The mapping (built in from the start)

| Framework | UIKit, through our elements | Source of the rule |
| --- | --- | --- |
| `Role::Button`, `Switch` | `button`; a switch adds the toggle trait (iOS 17+, looked up with `dlsym` at run time, never the bindings' static) and the value "1"/"0" | ported, C7 |
| `Heading`, `Label`, `Image` | `header`, `staticText` (label from value), `image` | ported, C7 |
| `ProgressIndicator` | `updatesFrequently`, value | ported, C7 |
| `List`, `ListItem` | the list as a container of type `list`; items as elements; a list item that answers a click also has `button` (task 3, follow-up 2; the reference gives a list item no trait) | ported, C7, and new |
| `Group` | flattened (`GenericContainer` in the tree) | the core |
| A scroll stop with children (P5) | a container whose children are reachable: a node with `Focus` and filtered children is a container | ported C8, with P5's fix |
| `Dialog` with `modal` (P8) | `accessibilityViewIsModal` true and container type `semanticGroup` with its label | new |
| Extra actions (P6; swipe rows) | `accessibilityCustomActions` on the owner, one per action child, named by its label. Each is a `CustomAction`, a `define_class!` subclass of `UIAccessibilityCustomAction` whose ivar holds the child's `NodeId` (never looked up by its name, which two actions may share). UIKit keeps an action's target weakly, so the target is the owning `Element`, which the map keeps alive; the selector is the `Element`'s `performCustomAction:`, which reads the ivar and queues `Click` for that node. A node the tree no longer holds answers false. A target already released leaves UIKit nothing to call; that UIKit then reports the action as failed is to verify 17. **Not the gallery's swipe row as built (task 3 found it):** the core hangs the row's own button and the Delete button as two children of a list item with no click, so the item is a container and Delete is an element of its own; a custom action appears only on a leaf owner (the password field's eye is one). Section 13 item 17, decided b, is built (2026-12-17): the core's class name `EXTRA_ACTION_CLASS` marks the Delete, the mapping folds it into the row, which is a leaf, and a hit test leaves it out | new |
| Announcements (P7) | spoken (`UIAccessibilityAnnouncementNotification`, polite queued, assertive with High priority; the priority key looked up with `dlsym`, iOS 17+) and not listed as elements | ported C10, with P7's fix |
| Labels, values, hints | label, value; hint from the description, which carries a field's error (`Semantics::error`) | ported, C7 |
| Disabled, selected, toggled | `notEnabled` (activation refused by the core), `selected`, toggle | ported, C7 |
| Frames | dp bounds, scaled by the root's transform to px, divided by `contentScaleFactor` (equal to the density, P3), then `UIAccessibilityConvertFrameToScreenCoordinates`. The Catalyst title bar and the iPhone's bars need nothing: the view covers the window and the page is inset by the safe area (text-input task 1). Scrolled content: painted boxes hold the scroll offset (core `:4-6`). Computed when read, never stored | ported, C7 |
| Hit test | the deepest element at the point, elements only; the point is converted from the screen's space (to verify 13) | ported, C7 |
| Activate | `accessibilityActivate` → `Click` (queued) | ported |
| Increment, decrement | `accessibilityIncrement`/`Decrement` → the actions (no core role uses them today) | ported |
| Scroll | `accessibilityScroll:` → the core's page actions, C9's directions; the horizontal direction is to verify 9. The direction is an integer from UIKit (hostile input): a value outside `UIAccessibilityScrollDirection`'s six is refused, and the method answers false | ported, C9 |
| Escape | `HostView.accessibilityPerformEscape` → Back `Invoked`; elements do not answer it, so UIKit passes it up the container chain (to verify 10) | text-input task 2 |
| Focus | Accessibility focus and the app's focus are separate, as on Android; the app moving its focus posts `layoutChanged` with the new element | ported, C10 |
| Notifications | `layoutChanged` on structure changes and focus moves; live regions announced when their label changes | ported, C10 |
| A new screen | phase 1: `layoutChanged` with the new focus (or the root, since a push clears the focus); phase 2: `screenChanged` from a core signal | |
| Hidden nodes, reading order | the core leaves out hidden, faded and clipped nodes and keeps paint order | the core |
| Text fields | section 13 item 11 b (decided; 5.6 writes the mechanism) | ported C11's forwarding half and `context.rs`'s swap, under b |

### 5.5 Secrets (D-SEC-23): decided, a

- **Masked secret:** a `PasswordInput` of bullets; the element's value is bullets (the consumer masks it again, C13) and its `isSecureTextEntry` is true.
- **Shown secret: decided (the maintainer, 2026-12-08): a, "read it out".** A shown field's value is its text and its element's `isSecureTextEntry` is false, as Android reads a shown password and as the SwiftUI twin's shown field is a plain `TextField` (`benchmarks/apple-swiftui/Sources/FieldsPage.swift:195`, `:215`). Recorded as D-SEC-23 with its limits:
  - the `NSString`s made for UIKit are outside `zeroize` and `ZeroOnFree`;
  - elements VoiceOver keeps outlive `forget_tree`, though they answer nothing new;
  - on the Mac, any process with the Accessibility grant reads what the tree shows and can act: it can press the reveal eye and then read the field (assumed, to verify 6);
  - on Catalyst the masked tree goes over only when the scene enters the background, so a visible but inactive window keeps a shown field readable;
  - with `keep_text_in_background`, the masked tree is handed over but `forget_tree` is not called;
  - an announcement's text waits in the notification plan as a plain `String` (not wiped on drop) until the glue posts it. It is a live label the app chose, not a field's text; a shown field's text is read through the elements, not through announcements.
- D-SEC-22 (secure entry kept on for the editing view) is unchanged: it concerns `KeyInputView`, not the element. Under item 11 b the two answer differently for a shown secret (5.6 point 9).

### 5.6 Text fields under c (section 13 item 11): decided, b

**`KeyInputView`, as the text-input plan's task 6 builds it** (`docs/plans/2026-12-08-apple-text-input.md:258-300`; not in the tree on 2026-12-09):
- a zero-size subview of `HostView`, alpha 0, `accessibilityElementsHidden = true`, so it is no accessibility element and VoiceOver never focuses it (the reference's focus redirect, `adapter.rs:527-560`, has nothing to do here);
- it adopts `UITextInput` with its own Swift position classes (`FramebindTextPosition`, `FramebindTextRange` in `Common/TextPositions.swift`);
- it is first responder while a field is focused: the drain in `afterCall` makes it so on `START_INPUT`;
- it answers for the focused field only: text through `framebind_host_ime_text` (bullets for a secret, D-SEC-20, task 7), rects through `_ime_rect`, edits through `_ime_edit` and `framebind_host_key`, each followed by `afterCall`.

Under c the field's element is ours, so the choice is how much `UITextInput` it carries.

| Option | Cost |
| --- | --- |
| a. A plain element: label, value (bullets when masked), traits; activation focuses the field, so `KeyInputView` becomes first responder | About 0 lines more. VoiceOver reads the field but has no text-input element: no caret reading or character navigation through the element (to verify 5) |
| b. **The focused field's element is a `TextElement` that conforms to `UITextInput` and forwards to `KeyInputView`**; every other field's element is option a's. The element is swapped when the focus moves (below) | About 450 lines (C11's forwarding half and `context.rs`'s swap, ported). No seventh export: one `@objc` getter on `HostView` (a queue file, so plan task 9 stays in the queue). No shared position classes. No change to `KeyInputView`'s methods; its size only if to verify 5 asks |
| c. A full port of C11: a stand-in with its own positions while unfocused, and `KeyInputView` moved to the adapter's position classes through two exports | About 1,600 lines; it changes text-input task 6's position classes, which are being built; eight exports; the crate's private values (to verify 11) |

**Option b's mechanism,** read against `context.rs`, `adapter.rs` and `text_input.rs` of the reference crate and against text-input task 6's `KeyInputView`:

1. **Conformance is per class.** The reference states that "UIKit only treats an element as a text input if it conforms to `UITextInput`" (`text_input.rs:11-12`); that this is what UIKit reads is to verify 17. Conformance belongs to a class, so b uses two classes, as the reference does (`text_input.rs:53-62`, `context.rs:91-116`):
   - `Element`, the plain element;
   - `TextElement`, a `define_class!` subclass of `Element` that declares `UITextInput`, `UIKeyInput` and `UITextInputTraits` and forwards (point 6).
   Rejected: one class that overrides `conformsToProtocol:` and `respondsToSelector:` by the focus. Which of the two UIKit asks, and whether it keeps the answer, is not documented, and no planned test can show it: the Catalyst test sees only what our own methods answer.
2. **Which element a field gets.** At each sync the port reads the tree's focus. The editing node is the focus node when its role is an editable text input (`TextInput`, `PasswordInput`, `MultilineTextInput`, not read-only). Its element is a `TextElement`; every other node's is an `Element`. The tree's `focus` is the focused element's node (core `accessibility/mod.rs:150-151`, `:415-417`); plan task 9 step 1 checks that a focused field's own node is its text-input node.
3. **The swap.** When the editing node changes, the port replaces the old editing node's `TextElement` by a new `Element`, and the new editing node's `Element` by a new `TextElement`, as `get_or_create_platform_node` replaces an element whose class no longer fits (`context.rs:99-115`). The new object is made before the map is borrowed; the old one is moved out under the borrow and released after it (5.3). The swap adds no notification of its own: the focus move that causes it already plans `layoutChanged` with the focused node (5.4, Focus), and the port resolves that node to its element after the swap, so the one notification names the new element and VoiceOver moves to it. Its costs:
   - 5.3's "keeps its object across updates" has this exception (5.8 too);
   - the swap usually replaces the element VoiceOver is on, since a user activates the field VoiceOver is on (section 11: "releasing an element VoiceOver is on"). The old element stays alive while VoiceOver holds it and still answers as its node; the notification moves VoiceOver to the new one. What VoiceOver says then is part of to verify 5;
   - an unfocused field is a plain element: VoiceOver reads its label and value but does not call it a text field, as under a.
4. **Reaching `KeyInputView`: a pull, no seventh export.** The port knows the editing node from the tree, so Swift never tells Rust when editing starts. `HostView` gains one read-only getter, `@objc(framebindTextInputView) var framebindTextInputView: UIView? { keyInputView }`. A `TextElement` asks for it on each forwarded call, through the view address in `Shared`, and checks it (guideline 38; the reference trusts its caller's promise instead, `text_input.rs:527-530`):
   - `respondsToSelector:` on the host view before the send: a shell without the getter answers as point 8;
   - the answer is not nil and `conformsToProtocol:` `UITextInput`;
   - the answer is first responder (`isFirstResponder`). Between the sync that made the `TextElement` and the drain that makes `KeyInputView` first responder, and after a resign, the element answers as point 8;
   - nothing keeps `KeyInputView` beyond the call. The view address is read through `Weak<Shared>` and cleared at destroy, so an element VoiceOver keeps past destroy answers as point 8.
   Item 10's six exports stay six; the getter's selector is part of item 10's names.
5. **Forwarding with nothing held.** `KeyInputView`'s methods call exports (`framebind_host_ime_text`, `_ime_rect`, `_ime_edit`, `_key`), and its edits then run `afterCall`, which flushes. So a `TextElement` method resolves its node and the view under `try_borrow`, ends every borrow and lowers `busy`, and only then sends the message to `KeyInputView` (the shape of `text_input.rs:501-531`). It holds a strong reference to itself (`retain`) for the method's length, so a flush that swaps or drops it during the call releases it only after the method returns. Otherwise each forwarded edit's flush would answer busy (5.3 point 4), or a borrow taken in the flush would panic. Plan task 9 holds it with a test and a recorded break.
6. **What is forwarded** (`text_input.rs:189-478`), unchanged, positions and ranges included: every `UITextInput` and `UIKeyInput` method (`textInRange:`, `replaceRange:withText:`, `selectedTextRange` and its setter, `markedTextRange`, `markedTextStyle` and its setter, `setMarkedText:selectedRange:`, `unmarkText`, `beginningOfDocument`, `endOfDocument`, `textRangeFromPosition:toPosition:`, both `positionFromPosition:` forms, `comparePosition:toPosition:`, `offsetFromPosition:toPosition:`, `inputDelegate` and its setter, `tokenizer`, `positionWithinRange:farthestInDirection:`, `characterRangeByExtendingPosition:inDirection:`, `baseWritingDirectionForPosition:inDirection:`, `setBaseWritingDirection:forRange:`, `firstRectForRange:`, `caretRectForPosition:`, `selectionRectsForRange:`, both `closestPositionToPoint:` forms, `characterRangeAtPoint:`, `hasText`, `insertText:`, `deleteBackward`), and `cut:`, `copy:`, `paste:` and `selectAll:` when `KeyInputView` responds to them. `textInputView` answers `KeyInputView` itself. The positions are `KeyInputView`'s `FramebindTextPosition`s, and the element never makes one, so no shared position classes are needed. Not ported: `shouldChangeTextInRange:replacementText:`, `select:` and the selection requests through the app (`text_input.rs:142-160`, `:533-552`).
7. **What is not forwarded.** The reference merges each of these with the editing view's answer (`text_input.rs:71-125`, `:178-187`); ours keeps the element's own:
   - `accessibilityLabel`, `accessibilityValue`, `accessibilityHint`: from the tree, as for every element;
   - `accessibilityTraits`: the element's own only. It never combines `KeyInputView`'s traits with its own (the reference ORs them and then clears a bit, `text_input.rs:94-98`), so the private bit `0x800000000000`, which enters through the forwarded view's traits, cannot enter, and no private value is named;
   - `accessibilityActivate`: queues `Click`, as every element;
   - `accessibilityElementDidBecomeFocused` and `DidLoseFocus`: recorded by the element, not forwarded, since `KeyInputView` is no accessibility element;
   - `isSecureTextEntry`: from the node's role: true for a `PasswordInput`, false for a shown secret's `TextInput` (D-SEC-23 a). `KeyInputView`'s stays true for both (D-SEC-22). The element's answer is what an assistive technology reads from the element; `KeyInputView`'s is what the keyboard and the system's text services read. Neither changes the other.
8. **When the target is gone** (before the drain, after a resign, after destroy, or when a check of point 4 fails), a `TextElement` answers as an empty field: `textInRange:`, `selectedTextRange` and `markedTextRange` nil; `hasText` false; edits and setters do nothing; rects `CGRectZero`; `selectionRectsForRange:` an empty array; comparisons `NSOrderedSame`; offsets 0; `textInputView` the host view. The protocol's three non-optional answers:
   - `beginningOfDocument` and `endOfDocument` both answer `KeyInputView`'s `beginningOfDocument` (offset 0, which it answers with or without a focused field) when the getter gives a conforming view; with no such view (a shell without the getter, or after destroy), a `UITextPosition` made once with `new` and kept in the element's ivars;
   - `tokenizer` answers a `UITextInputStringTokenizer` made once over the element itself (`initWithTextInput:`), kept in its ivars, so it reads the empty field and never another field's text.
9. **Secrets under b.**
   - A masked secret: the element's value is bullets and its `isSecureTextEntry` true; `KeyInputView` answers bullets. They agree.
   - A shown secret: the element's value is the clear text and its `isSecureTextEntry` false (D-SEC-23 a), while `KeyInputView` answers bullets to every text query (D-SEC-20) and keeps secure entry (D-SEC-22). So VoiceOver reads the field's value in clear, and reads characters and words through the text input as bullets. The mismatch is accepted: each answer follows a decided rule, and no path gives a secret's characters where its rule forbids them. What VoiceOver says in each case is part of to verify 5.
10. **`KeyInputView`'s size.** The reference asks for an editing view "with a non-zero size" (`adapter.rs:463-464`) and gives no reason. Text-input task 6 builds it at zero size. Whether VoiceOver needs a size is part of to verify 5; if it does, plan task 9 sets a 1 × 1 point frame at the origin: alpha 0 keeps it out of hit testing (UIKit's `hitTest` skips views below alpha 0.01), and the origin keeps task 7's rects as they are.
11. **What b asks of the text-input slice:** that `KeyInputView` stays a direct subview of `HostView` at origin (0, 0), held in a stored property of `HostView` that the getter can return. That is the one line for text-input task 6's plan (the plan's open points). No change to `KeyInputView`'s methods, its positions or the exports.

**Decided (the maintainer, 2026-12-09): b,** forwarded to `KeyInputView` through the `@objc(framebindTextInputView)` getter on `HostView`, with no seventh export. It is its own task after the text-input tasks (plan task 9): the caret and the text are readable while editing, through the text-input slice's own view and positions. The coordinator sent point 11's line to the text-input task 6 agent on 2026-12-09. Whether VoiceOver needs more is to verify 5, which waits for a person (section 13 item 14 b: no session is planned).

### 5.7 The change pacing (D-A11Y-08; section 13 item 5): decided, a

Android's wrapper holds the policy: an interval for routine changes, urgent changes at once, a deadline for a held change, a bounded event queue (4.4). The Apple glue needs the same policy.

| Option | Cost |
| --- | --- |
| a. **Move it into `framebind-host`**: a pure move (guideline 61) of the constants (`DEFAULT_INTERVAL_MS`, `MAX_INTERVAL_MS`, `MAX_PENDING`), then a refactor into a shared `Pacing` and a generic `PendingEvents<E>`, checked by Android's unchanged tests | It touches `framebind-android`; one policy for both hosts. No Kotlin test reads the constants by source path (checked over `android/`, 2026-12-08) |
| b. Copy it into `framebind-apple` with a recorded follow-up | Two copies of one rule (rule 20) |

**Decided (the maintainer, 2026-12-09): a.** The pacing moves into `framebind-host`. It runs outside the export queue (plan task 2).

### 5.8 Rule 11

- **At rest:** no tree built, no notification, no frame, no deadline; the per-frame flush with nothing queued touches no heap.
- **Inactive:** with no assistive technology, `sync` builds nothing; tests count the trees (`trees_built`).
- **Unchanged:** the consumer allocates on an identical update (118 heap operations on the gallery's Home tree, measured in task 3), so an unchanged sync is 0 only because the glue never hands the consumer an update while the pacing reports no change. The glue builds the tree with `Tree::new(update, true)`. Reading a node through the mapping is 0 for a leaf's rule, traits, container type, frame and modal check; a container's rule allocates 4 (the consumer's filtered-children walk), a label read allocates its `String` (1), `custom_actions` 16 for one extra action and `node_at` 7 for a hit on a two-level tree; these pinned counts are in `mapping/tests/shapes.rs` and `gallery.rs`.
- **An update:**
  - the core builds a whole tree per change (Android's cost);
  - the consumer `Tree` diffs it;
  - the glue's change handler records which nodes changed, as a small plan of notifications;
  - elements are kept by node id and read the tree when UIKit asks, so an update touches no element (the experiment's option A did the same and used less memory than option B, which pushed values into UIKit).
- **Element reuse:** the core never reuses a node id (core `A11yIds`), so an element keeps its object across updates; a masking change gives new ids. Under item 11 b a focus move into or out of a field swaps that field's element (5.6 point 3).
- **Heap counts:**
  - the mapping and the glue are counted at exact numbers on the host with `FakePort`, each a pinned test: an unchanged sync, an inactive sync, an empty flush and queueing an action (each 0); a sync with one changed label (`a_changed_sync_counts_its_heap`) and a flush of one action (`a_flushed_action_counts_its_heap`), each at the exact number its first run records, then asserted;
  - the UIKit path allocates in `objc2`'s debug message checks (verify step 3a), so its counts come from a release build of the Catalyst test: the same two paths through the real elements, asserted at exact numbers (the first run records them, the test then pins them);
  - `NSString`s and elements are Objective-C allocations the Rust counter does not see; the comparison's `footprint` readings cover them (section 8).

## 6. Threat model

**What is secret:** a field's text where `InputKind::holds_secret` holds, masked or shown (D-SEC-23 decides the shown case); and every note's or field's text, which is sensitive though not secret.

| Data | Path | Protection | What never crosses |
| --- | --- | --- | --- |
| A masked secret | the core's tree (bullets) → the consumer `Tree` → an `NSString` made on each read → the assistive technology | Bullets from the core (core `:998`); the consumer masks a `PasswordInput` again (C13); `isSecureTextEntry` true | The secret's characters |
| A shown secret | as above, with its text | D-SEC-23 a: the user chose to show it; masked again on every move to the background before the tree goes over (limits in 5.5) | |
| Every other text | as above | Built only while an assistive technology asked; dropped on deactivation and on the move to the background, except with `keep_text_in_background`, where the masked tree is handed over and the tree and its elements are kept (`forget_tree` is not called) | Nothing is logged: the glue logs fixed words and counts only |
| Text-input forwarding (item 11 b) | UIKit → our `TextElement` → `KeyInputView` | `KeyInputView` answers bullets and text-free geometry for a secret, masked or shown (D-SEC-20); the element copies nothing and keeps nothing; a shown secret's element value is clear while `KeyInputView` answers bullets (5.6 point 9) | A secret's characters and glyph geometry through the text input |
| Actions | UIKit → our element → the bounded queue → `App::accessibility_action` | The node id is checked by the core; the queue is bounded; an action holds no text | |
| The view pointer, hit-test points | Swift → Rust | Null refused; points finite or refused | |
| Logs | Rust's fixed lines (`trees=`, `assistive=`) | Numbers only; a test types a marker and searches every log line | Text |

**Who can read the tree.**
- **iPhone:** the system's assistive technologies and development tools (iOS design §12.6).
- **Mac (Catalyst):** also, by assumption, any app the user granted the Accessibility permission, through the `AXUIElement` API (to verify 6). It can also act: an `AXPress` on the reveal eye shows a password, which it then reads, as with a native app's reveal button.
- **Siri and Apple Intelligence:** whether they read app content through the accessibility tree is to verify 12.

**When the masked tree goes over:**
- on every move to the background;
- on Catalyst only when the scene enters the background, not when another app's window comes to the front;
- with `keep_text_in_background`, the masked tree is handed over and `forget_tree` is not called.

**Copies outside our control:** `NSString`s made on each read, freed without zeroing; strings already sent to the assistive technology's process.

**Code we own:** every UIKit property is ours to get right (the experiment's own adapter passed its secret search). Section 7's marker search covers every string property of every element and every posted notification.

**`Debug`:** the glue's types print counts only; a queued action is never printed with a label.

**Not protected:** a compromised OS; an Accessibility-trusted process on the Mac; the user's screenshots.

## 7. Testing (rule 6; device-free first)

1. **The mapping on the Mac host** (`cargo test -p framebind-apple`), with no UIKit. The mapping is pure Rust over the consumer `Tree`, so it is tested on the gallery's real trees (`framebind-gallery` is a dev-dependency) and on hand-built trees of the probe's shapes (P5 to P8):
   - roles to a trait set of our own (`TraitSet`, mapped to UIKit constants only in the UIKit port);
   - container types; the leaf and container rule; the custom-action nodes; the announcement filter;
   - labels, values and hints; the frame arithmetic; the hit-test search; the scroll mapping, with an unknown direction refused;
   - the notification plan of an update;
   - a masked field's bullets, a shown field per D-SEC-23.
2. **The glue on the host** with `FakePort`:
   - activation and the whole-tree build;
   - the bounded queue, the hook, `flush_scheduled`, `busy`, and the retry through `retry_wanted` (a question with no busy flush calls no hook);
   - the element map in `Shared`, read under `try_borrow`;
   - the pacing, `forget_tree`, deactivation, destroy;
   - every refusal (rule 69);
   - the heap counts of 5.8 and the at-rest tests.
3. **A `harness = false` test on the Catalyst target** (`crates/framebind-apple/tests/elements/main.rs`, P2). It drives the exports (an integration test sees no `pub(crate)` item), with the test binary's own `app!` and a plain `UIView`, each check inside an `autoreleasepool`; no window, so no frames or hit tests (P1):
   - every page's elements, labels, values, traits;
   - activation reaching the app; the List page's custom actions, and one on a gone row failing;
   - a dialog's modal group; announcements posted and not listed (the test binary defines `UIAccessibilityPostNotification` with the C ABI, records it and forwards it through `dlsym(RTLD_NEXT, ...)`, as the experiment did);
   - a masked field's bullets and secure flag; a shown field read out;
   - every string property searched for a marker secret;
   - under item 11 b, the `TextElement` swap and its forwarding, against a test double: the test binary defines `TestTextInput`, a `define_class!` `UIView` subclass that conforms to `UITextInput`, records each forwarded call and answers fixed values, and `TestHostView`, a `UIView` subclass whose `framebindTextInputView` returns it (the binary has no Swift and no `KeyInputView`).
   A recorded break for each of P5 to P8's built-in fixes.
4. **The in-app walk and the at-rest check** (decided: approved), `scripts/build-apple.sh catalyst --check-accessibility`, in the real app with a window.
   - **The rest first.** The plain `--check` run exits at its first presented frame, so the route first waits 20 s on Home with no accessibility question (20 s more per run). Swift then reads `UIAccessibility` (VoiceOver or Switch Control running; Speak Screen is a setting, not counted since 2026-12-17) and calls `framebind_host_accessibility_report(host, assistive)`, on which Rust logs `trees=<n> assistive=<0|1>`. `build-apple.sh` requires `trees=0` when `assistive=0`. Its limit: another app with the Accessibility grant can ask the window for its elements; the check then fails and names that cause.
   - **Then the walk:**
     - it walks `HostView`'s elements and writes a stable dump of fixed fields;
     - it checks the container chain and hit tests each element's centre;
     - it opens List, Fields and Text by `accessibilityActivate`.
5. **The Mac's Accessibility API** (decided: approved, with the maintainer's one-time grant): `benchmarks/apple-swiftui/tools/ax-dump.swift` reads the Catalyst gallery and the SwiftUI twin the same way (`AXRole`, title, value length, frame, actions, `AXPress`). Whether Catalyst bridges our elements into `AXUIElement`s is to verify 6.
6. **Real iPhones** (decided: approved): one Firebase Test Lab Robo run of the `ipa` route's app through `scripts/lab-ios.sh`. It reads the crawl graph and the screenshots, and spends one of the 5 daily physical runs (to verify 3, 4, 15).
7. **Person-only checks:** none is planned (section 13 item 14 b, decided 2026-12-09; D-IOS-04 stands). To verify 5, 7, 8 (Voice Control), 9 and 10 need a person with an assistive technology on, and stay "waits for a person".

**Limits:** nothing checks what VoiceOver says, braille, the rotor, or Switch Control's scanning.

## 8. Rule 17: the native comparison

The SwiftUI twin has Home, List, Fields and Text.
- **Parity:**
  - `ax-dump` reads both apps on each page, and `scripts/ax-compare.ts` reports per page: element counts, elements and actions only one app has, the List rows' custom actions, a dialog's modality, a masked field's secure flag;
  - a missing element or action is an open defect; wording differences are recorded, not judged (rule 15).
- **Cost,** release against release, in turns, three runs each: the time of a full walk, the app's CPU during ten walks (`ps -o time=`), `footprint` before and after, and 20 s at rest after.
- **Output:** `benchmarks/results/apple/<date>-catalyst-accessibility.md`, with the Mac's limits at its head. A measure behind the twin is an open defect (rule 17).

## 9. Phases

**Phase 1 (the plan):**
- the dependencies and the notices;
- the pacing (item 5);
- the mapping; the glue; the element classes and notifications;
- the exports and the shell;
- the Catalyst element test; the walk and the at-rest check;
- text fields (item 11);
- the AX reader and the comparison;
- one Robo run;
- the AccessKit issue drafts.

The tests check Home, List, Fields and Text by name; the in-app walk covers every page.

**Phase 2 (not planned in detail):**
- `screenChanged` on a navigator push or pop from a neutral core signal (a new public core item and a recorded decision);
- `PageScrolled` after a scroll action, with the position from the next tree;
- `accessibilityIdentifier` from a core id; `accessibilityUserInputLabels` for Voice Control;
- Dynamic Type and the other I5 values.

## 10. To verify

| # | Fact | Where | Owner task (plan) |
| --- | --- | --- | --- |
| 1 | What the adapter adds to the gallery's own release archive and app, and to its clean build (4.3 measured toy apps only) | on this Mac | closing |
| 2 | (Retired with c: it asked whether a vendored crate's tests run.) | | |
| 3 | Robo accepts the `ipa` route's ad-hoc-signed app, or needs a development signature; the `gcloud` command for an iOS Robo run | Test Lab | Robo |
| 4 | Robo explores through the accessibility tree | Test Lab | Robo |
| 5 | With item 11's option, VoiceOver on an iPhone enters editing on a field, echoes typing and reads the caret; under b, what it says after the element swap moves it (5.6 point 3) and for a shown secret (point 9), and whether `KeyInputView` needs a non-zero size (point 10) | needs a device and a person; waits for a person (item 14 b: no session planned) | text fields |
| 6 | Catalyst bridges our elements into `AXUIElement`s that `ax-dump` reads, with frames and `AXPress` | on Catalyst (with the grant) | AX reader |
| 7 | Full Keyboard Access moves over the elements and activates with Space; whether it takes Tab before the app's key route | needs a device; waits for a person | shell |
| 8 | Voice Control and XCUITest activate the adapter through lazy activation | needs a device; Voice Control waits for a person; XCUITest needs an XCTest run, not planned | shell |
| 9 | The horizontal direction of `accessibilityScroll:` (C9) | needs a device; waits for a person | elements |
| 10 | VoiceOver's escape on an element reaches `HostView.accessibilityPerformEscape` through the container chain | waits for a person with VoiceOver | shell |
| 11 | App Review and the reference crate's private values (notification 1017, trait bit `0x800000000000`), only if item 11's option c is chosen | at submission | text fields |
| 12 | Whether Siri or Apple Intelligence reads app content through the accessibility tree | Apple's documentation | threat model |
| 13 | `accessibilityHitTest(_:with:)` can be overridden in Swift with a deployment target of iOS 16, and its point is in screen coordinates | on Catalyst | the walk |
| 14 | On Catalyst with no assistive technology, nothing asks for the elements at rest (the `--check-accessibility` route's `trees=0`) | on Catalyst | the walk |
| 15 | The test device models and their iOS versions (`gcloud firebase test ios models list`) | Test Lab | Robo |
| 16 | `define_class!` elements as subclasses of `UIAccessibilityElement` (its binding's superclass is `UIResponder`) take `initWithAccessibilityContainer:` with `HostView` and answer a dynamic `accessibilityContainer` (the experiment's option B did; the reference crate does the same) | on Catalyst | elements |
| 17 | Three UIKit behaviours this design relies on, read from the reference crate and UIKit's headers, not seen: (a) UIKit and VoiceOver treat an element as a text input by its class's `UITextInput` conformance (`text_input.rs:11-12`); (b) VoiceOver, given a nil `accessibilityElements` or a nil hit test once, keeps its element and asks again; (c) a custom action whose weak target is released is reported as failed | (a) and (c) on Catalyst through the element test, as far as our own calls show them; VoiceOver's side needs a device and a person | text fields; shell; elements |

## 11. Risks

- **We own every UIKit behaviour.** The experiment's pitfall list applies:
  - `accessibilityHitTest:withEvent:` is public only from the iOS 18 SDK;
  - the queue attribute for announcements is deprecated from iOS 17 (priorities replace it), and iOS 16 needs it;
  - `UIAccessibilityTraitToggleButton` and the announcement priority key exist from iOS 17 only: a strong link to either fails at launch on iOS 16, so both are looked up with `dlsym`, and an `nm` check holds it (plan task 6 step 4a, again in task 12);
  - posting while a borrow is held panics;
  - every element needs its container;
  - a stored frame goes stale (computed when read);
  - releasing an element VoiceOver is on, which item 11 b's swap does on purpose (5.6 point 3);
  - the scroll direction.
  The ported parts carry the reference crate's answers; the tests of section 7 hold them.
- **About 2,450 lines of Rust to keep:** upkeep falls to us when UIKit or the consumer's API changes (the consumer renamed types in 2026-07, per the experiment).
- **One `objc2` family:** a later `objc2` 0.7 moves the renderer and the adapter together, which is a single upgrade, not two.
- **The text field option** (item 11) may need more than b for VoiceOver typing (to verify 5, which waits for a person). Under b a shown secret reads clear as a value and bullets through the text input (5.6 point 9).
- **The Mac's tree is readable and actionable** by Accessibility-trusted apps (section 6). Those apps may also keep the tree active, so trees are built on every change while they run; the at-rest check names that cause.
- **Robo is beta and Test Lab ends on 2027-09-30** (4.5): the device check moves to another farm (D-IOS-16).
- **The export queue:** the accessibility tasks that touch queue files wait for their slot after text-input 3.

## 12. Drift from earlier decisions

| Earlier | This design | Why |
| --- | --- | --- |
| D-IOS-15: `accesskit_ios` `=0.2.2` with a glue fix | Our own adapter on `objc2` 0.6 and `objc2-ui-kit` 0.3.2 (D-IOS-21, c) | The maintainer, 2026-12-08: one `objc2` family; the probe's P5 to P8 |
| iOS design §9.2: `cfg(target_vendor = "apple")` | Kept for the mapping, the glue, `accesskit` and `accesskit_consumer`; `cfg(target_os = "ios")` for UIKit code and crates | UIKit does not link in the macOS host build of the tests, which must build the mapping and the glue (constraint 7) |
| D-IOS-04: "The adapter chosen is `accesskit_ios` with our glue (D-IOS-15)" | Our own adapter (D-IOS-21); the policy of automated tests only stays | Plan task 1 rewrites D-IOS-04's decision line, and the lines of D-SCOPE-11, D-IOS-08 and D-IOS-16 that name `accesskit_ios` or D-IOS-15 |
| iOS design §9.3: a Swift form of an own adapter | The Rust form (the experiment's option B grown) | D-PLUGIN-15; the mapping is tested in Rust |
| iOS design §9.4: `accessibilityScroll` posts `PageScrolled`; a new screen posts `screenChanged` | Phase 2 | No core signal for a new screen; the position comes in the next tree |
| iOS design §9.4: custom actions, `accessibilityViewIsModal` | Built in, phase 1 | P6, P8 |
| `host-contract.md` §11 iOS line: `=0.2.2` and an 11-line glue fix | Rewritten by the plan's docs task | This design |

## 13. Decisions for the maintainer

| # | Item | State | Answer, or options and recommendation |
| --- | --- | --- | --- |
| 1 | The adapter (D-IOS-21) | **Decided (the maintainer, 2026-12-08)** | **c:** our own Rust adapter on the `objc2` version already used, with no second `objc2` copy (5.1) |
| 2 | The crates | **Decided (the maintainer, 2026-12-08)**, with c | `objc2-ui-kit` `=0.3.2` with the features of 5.1; `objc2-core-foundation` `=0.3.2` (`std`, `CFCGTypes`, `objc2`), in the lock since look task 6d, with a new root pin; `objc2-foundation` features added; all four for `target_os = "ios"`. `accesskit` `=0.25.2` and `accesskit_consumer` `=0.39.2` as normal dependencies under `cfg(target_vendor = "apple")` (a `cfg`, not a new crate: review 2 moved them from `target_os = "ios"` so the host tests build, constraint 7). No `accesskit_ios`, no `objc2` 0.5 family |
| 3 | `accesskit_consumer` to 0.39.3 | Dropped with c | 0.39.2 serves: the 0.39.3 change concerns grafted subtrees, which the core never builds (5.1) |
| 4 | The vendored copy's place | Dropped with c | No vendored copy |
| 5 | The change pacing (D-A11Y-08) | **Decided (the maintainer, 2026-12-09): a** | a. Move Android's pacing into `framebind-host` and both hosts use it. Cost: one S task (plan task 2) that touches `framebind-android`: a pure move of three constants, then a refactor into `Pacing` and `PendingEvents<E>`, checked by Android's unchanged tests and the Android checks. b. Copy it into `framebind-apple`. Cost: no Android change now; two copies of one rule (rule 20) and a follow-up in `docs/status.md` to merge them. Recommended then: a (5.7). **Answer: a,** the pacing moves into `framebind-host` |
| 6 | The in-app walk and the at-rest check (`--check-accessibility` in `scripts/build-apple.sh`) | **Decided (the maintainer, 2026-12-08)** | Approved |
| 7 | The Mac tree reader (`ax-dump`, `scripts/ax-compare.ts`) with the one-time Accessibility grant | **Decided (the maintainer, 2026-12-08)** | Approved |
| 8 | `scripts/lab-ios.sh` and one Robo run | **Decided (the maintainer, 2026-12-08)** | Approved |
| 9 | What a shown secret shows (D-SEC-23) | **Decided (the maintainer, 2026-12-08)** | **a**, "read it out", with the limits of 5.5 |
| 10 | The export names | **Decided (the maintainer, 2026-12-09): approved** | Six exports (5.3, plan task 6): `framebind_host_accessibility_attach(host, view, hook, context)`, `_appear(host, running)`, `_elements(host)`, `_hit_test(host, x_pt, y_pt)`, `_flush(host)`, `_report(host, assistive)`; the hook's C type `void (*)(void *context)`; and the Objective-C selector `framebindTextInputView` of `HostView`'s getter (5.6 point 4). Item 11 b needs no seventh export: Rust pulls `KeyInputView` through that getter. Cost: the names become the C ABI's and the header's; changing one later touches the header, `tests/header.rs`, the `nm` fixtures and Swift. **Answer: approved:** the six names, the hook type and the getter's selector |
| 11 | Text fields under c | **Decided (the maintainer, 2026-12-09): b** | a. A plain element. Cost: about 0 lines; VoiceOver reads the field but cannot follow its caret or read it by character. b. The focused field's element is a `TextElement` that conforms to `UITextInput` and forwards to `KeyInputView`; the element is swapped when the focus moves (5.6 writes the mechanism). Cost: about 450 lines; one `@objc` getter on `HostView`; one line for text-input task 6 (5.6 point 11); a shown secret reads clear as a value and bullets through the text input (point 9). c. A full port with a stand-in and shared position classes. Cost: about 1,600 lines; changes text-input task 6's positions, which are being built; two more exports; the reference's private values. **Answer: b,** through the `@objc(framebindTextInputView)` getter on `HostView`; no seventh export |
| 12 | The queue order | **Decided (the maintainer, 2026-12-09): confirmed** | Text-input 5 (done), 6, 7, 8 (8b only if needed) and 9, then text-input 3, then accessibility 6, 8 and 9 (task 9 edits `HostView.swift`, so it is a queue task), then text-input 10; look task 8 takes a free slot, never beside another queue task |
| 13 | `../mobile/Cargo.lock` | Dropped with c | The consumer stays 0.39.2; nothing changes there |
| 14 | A person's check with an assistive technology | **Decided (the maintainer, 2026-12-09): b** | To verify 5 (typing through VoiceOver, which may change item 11), 7 (Full Keyboard Access), 8 (Voice Control), 9 (the horizontal scroll) and 10 (VoiceOver's escape) need a person with an assistive technology on a device. a. One session when a device is at hand. Cost: about an hour of a person's time on a device; it amends D-IOS-04, which rejects "VoiceOver walk-throughs", so D-IOS-04 gains an exception. b. None: the automated tests stand alone. Cost: the five readings stay "waits for a person" in `docs/status.md`, and a VoiceOver typing gap shows only when a user reports it. **Answer: b:** no session; D-IOS-04 stands, and the readings that need a person stay "waits for a person" |
| 15 | Upstream | **Decided (the maintainer, 2026-12-08)** | Drafts only: the plan writes issue texts about P5 to P8 in the repository for the maintainer to read and post; nothing is filed by an agent |
| 16 | Porting from the reference crate | **Decided (the maintainer, 2026-12-09)** | Porting from `accesskit_ios` 0.3.0 is allowed with notices. Ported files name their origin with "Copyright 2026 The AccessKit Authors" (MIT). `crates/framebind-apple/THIRD-PARTY.md` holds the full MIT text and says MIT is the licence taken, and the BSD text for the Flutter-derived parts with "Copyright 2013 The Flutter Authors" and Chromium's line, copied from `vendor/accesskit_android/` and checked against AccessKit commit `6d0a5fef`. Every app that ships the Apple host carries the BSD notice; `docs/guides/building-an-app.md` §1.7 tells app authors so (5.2) |
| 17 | The swipe row's Delete as a custom action (contradicts 5.4's P6 row) | **Decided b** (the maintainer, 2026-12-14: "One stop, like Apple") | The List page's rows are a container of the row's button and a Delete button (task 3's `list_rows_list_their_delete_button`), so Delete is its own VoiceOver stop and the twin's `swipeActions` are custom actions. a. Leave it: two stops per row, no core change. b. Mark an extra-action node in the core (for example a class name) so the mapping folds it into the row as a custom action, one stop per row like the twin. Cost of b: a change in `framebind-core`'s tree build and its tests, and a rule in the mapping that reads the marker. Recommended: b, for the rule 17 comparison with the twin. Decided b: the core marks an extra-action node and the mapping folds it into its row as a custom action, one stop per row |
| 18 | The password field's reveal eye as a custom action | **Decided a** (the maintainer, 2026-12-14: "Action on the field") | The eye is a child of a field that is a leaf, so with the mapping's rule it is the field's one custom action ("Show password"), not a button of its own as in the SwiftUI twin's secure field. a. Keep the custom action. Cost: a different VoiceOver path from the twin (the rotor's actions, not a stop). b. Make the field a container so the eye is a stop. Cost: the field stops being one element with a text value, which item 11 b's `TextElement` swap assumes. Recommended: a. Decided a: the eye stays the field's custom action "Show password" |

## 14. Review and decision record

The reviews are in `.superpowers/sdd/2026-12-08-apple-accessibility/`: `review-1.md` (review 1 and its re-review) and `review-2.md` (review 2, of the rewrite for c, 2026-12-09). "P" is the plan. The ids "R1-n" and "R2-n" below name review 1's items and its re-review's; review 2's items are numbered 1 to 20 in their own table.

**Review 1 (27 items) and its re-review (11 items):** each was fixed in the revision for option b. What carries over to c:
- the queue (`flush_scheduled`, `busy` and a retry; the retry's trigger changed in review 2, item 2) and the bounded actions (R1-10, R1-11, R2-4);
- rule 11's tests (R1-19);
- destroy (R1-20);
- the at-rest check moved to `--check-accessibility` (R1-12);
- the sixth export `_report` (R2-2);
- the two question exports (R2-3);
- the threat-model limits (R1-9);
- no VoiceOver session as a method (R1-13);
- the ruling on `lib.rs` (R2-1);
- the `Cargo.lock` writers (R1-3);
- the queue's files and look task 8 (R1-2);
- the recorded breaks for every refusal (R1-15, R2-8);
- the `autoreleasepool` (R1-21);
- the toy labels on figures (R2-5);
- the file lists (R2-10).

What c retired:
- the consumer bump (R1-4, R1-23);
- the vendored copy's place, its tests and patches (R1-5, R1-6, R1-17 as filed issues);
- the second family's cost (R1-7);
- the reference crate's private values, unless item 11's c (R1-8);
- the pacing as a pure move holds as rewritten (R1-14).

**The maintainer's decisions of 2026-12-08, and where they landed:**

| Decision | Landed in |
| --- | --- |
| 1, option c | Status; constraint 3; 4.3's skeleton measure; 5.1; 5.2; 5.3; 5.4; sections 6, 9, 11, 12, 13; P rewritten (tasks 1 to 13) |
| 2, the crates with c | 5.1 (versions and features); 4.4 (licences, the lock); P task 1 |
| 6, 7, 8, the test tools | Section 7 items 4, 5 and 6; P tasks 8, 10, 11 and 12b, no "ask" steps left |
| 9, D-SEC-23 a | 5.5; section 6; P tasks 7 and 9 |
| 15, drafts only | Section 2 item 8; 4.2; P task 13 |
| The consumer stays 0.39.2 (checked for c) | 5.1; section 13 items 3 and 13 dropped |
| Then open: 5, 10, 11, 12, 14 | Decided on 2026-12-09 (below) |

**The maintainer's decision of 2026-12-09, and where it landed:**

| Decision | Landed in |
| --- | --- |
| 16, porting from `accesskit_ios` 0.3.0 with notices: AccessKit's copyright (MIT) in each ported file; `THIRD-PARTY.md` with the full MIT text (MIT the licence taken) and the BSD text with Flutter's and Chromium's lines, copied from `vendor/accesskit_android/` and checked against `6d0a5fef`; every app that ships the Apple host carries the BSD notice | Status; constraint 9; 5.2 (notices, the check done on 2026-12-09, where the guides tell app authors); section 13 item 16; P Global Constraints ("Ported code"), task 1 (`THIRD-PARTY.md`, step 3), task 12 (`building-an-app.md` §1.7; no notice file in the gallery's bundle, decided 2026-12-09), Review Focus 5 |

**Review 2 (`review-2.md`, 2026-12-09; 1 Critical, 9 Important, 10 Minor), and where each fix landed:**

| # | Item | What changed | Where |
| --- | --- | --- | --- |
| 1 | Critical: the mapping and glue could not build on the Mac host | `accesskit` and `accesskit_consumer` declared under `cfg(target_vendor = "apple")`; the UIKit crates stay `target_os = "ios"`; a `cfg`, not a new crate | Constraint 7; 5.1; section 12 (§9.2 row); section 13 item 2; P Architecture, Global Constraints (`cfg`), task 1 (`Cargo.toml`, step 4's `cargo tree`) |
| 2 | The busy retry flooded the main queue | A `retry_wanted` flag, set only when a flush answered busy; the hook is called when `busy` falls to 0 with it set, which clears it | 5.3 points 1 and 4; section 7 item 2; P Review Focus 2, task 4 (interfaces, `a_question_alone_calls_no_hook`, its break) |
| 3 | The element map was out of the elements' reach | The map in `Shared` through `ElementPort::Elements`; `try_borrow` with a "nothing" answer; no Objective-C call under a borrow; removed elements dropped after it; `MainThreadMarker::new()` checked, never unwrapped | 5.3 ("What UIKit forces", point 1, Lifetime); section 7 item 2; P Global Constraints ("Element methods"), task 4 (`the_map_answers_nothing_while_borrowed`, its break), task 5 |
| 4 | A custom action's target is weak | The owning `Element` is the target, kept by the map; a `CustomAction` subclass carries the child's `NodeId` in an ivar; a gone node answers false | 5.4 (extra actions row); P task 5 (files, interfaces) |
| 5 | Item 11 b's mechanism was not written | Two classes and a swap keyed on the tree's focus (`context.rs:91-116`); `KeyInputView` pulled through one `@objc` getter on `HostView`, so no seventh export; the pulled object checked; forwarding with no borrow and no `busy`; what is and is not forwarded; the gone-target answers; the private trait bit cannot enter; the shown-secret mismatch; `KeyInputView`'s size left to to verify 5; one line for text-input task 6 | 5.6 (rewritten); 5.2; 5.5; 5.8; section 6; section 7 item 3; section 10 item 5; section 11; section 13 items 10 and 11; P Architecture, task 9 (rewritten), open point 3 |
| 6 | Rule 11 counts on the update path were recorded, not asserted | Pinned `a_changed_sync_counts_its_heap` and `a_flushed_action_counts_its_heap`; task 7's release counts are assertions | 5.8; P task 4 (tests, a break, step 5), task 7 step 3 |
| 7 | Attribution | AccessKit's copyright line in each ported file; `THIRD-PARTY.md` with the full MIT text and the BSD text with Flutter's line beside Chromium's; copied from `vendor/accesskit_android/` and checked against `6d0a5fef` (equal, 2026-12-09); the decision recorded | Constraint 9; 5.2; section 13 item 16; P Global Constraints, task 1, task 12 |
| 8 | Task 9's queue slot | Task 9 reaches `KeyInputView` through `HostView.swift`, so it stays in the queue with that file listed; it runs after tasks 7 and 8 and once item 11 is answered; text-input 10 takes its slot while item 11 is open | Constraint 8; section 13 item 12; P Global Constraints (queue), File Structure, task 9 ("Its slot"), Order table and list |
| 9 | Row 14 had no cost and no recommendation | Each option's cost; recommended b, which keeps D-IOS-04; task 1 rewrites D-IOS-04's decision line | Section 13 item 14; section 12 (D-IOS-04 row); P task 1 (`decisions.md`) |
| 10 | `afterCall`'s order | The flush before `KeyInputView`'s drain, so a field an action focuses gets its keyboard in the same turn | 5.3 point 6; P task 6 (Swift interfaces, step 1, a break), task 9 (`a_field_element_activates_the_keyboard` in the walk) |
| 11 | Stale lock facts | The lock holds `objc2-core-foundation` 0.3.2 and `dispatch2` 0.3.1 since `4ede2577`, with no root pin; task 1 always adds the pin; `objc2-ui-kit` the one new entry; task 1 starts after 6d's commit | 4.4; 5.1; section 13 item 2; P Tech stack, Global Constraints (lock writers), task 1 (files, steps 1 and 2), Order table row 1 |
| 12 | The plan's status and "Kept" line read as decided | Task 4 waits for item 5; the export names and the queue order marked open | P Status, Plan revisions |
| 13 | Stale references | `decisions.md` holds D-IOS-20; `host.rs:50`, `:148`; `HostView.swift:141` | Preamble; section 1 |
| 14 | The threat model missed `keep_text_in_background` | The exception added to "Every other text" | Section 6 |
| 15 | No test for an unknown scroll direction | `scroll_action` takes UIKit's raw value; `an_unknown_scroll_direction_is_refused` and its break | 5.4 (scroll row); section 7 item 1; P task 3 |
| 16 | Weak linking | The two iOS 17 symbols only through `dlsym`, never the bindings' statics; an `nm -u` check on both archives | 5.2; 5.4; section 11; P Global Constraints ("Weak links"), task 5 (`symbols.rs`, step 5a), task 6 step 4a, task 12 step 1b, Review Focus 6 |
| 17 | The hook object's life | `AccessibilityHook` lives until `framebind_host_destroy` returns | 5.3 (Lifetime); P task 6 (Swift interfaces) |
| 18 | The Swift size was low | About 610 lines of Swift, given per file | P Size |
| 19 | Missing breaks and script checks | Task 5's host test has its break; task 12b runs `bash -n` and `shellcheck` with a break | P task 5 step 2, task 12b step 2 |
| 20 | What UIKit shows when a question meets a held guard | The export answers NULL; UIKit reads nil as no elements, or nothing at the point, for that one question | 5.3 point 7; P task 6 (exports, `HostView`) |

**Decisions 2026-12-09** (the maintainer, answering the open rows after review 2):

| Decision | Landed in |
| --- | --- |
| Row 5: a, the pacing moves into `framebind-host` (D-A11Y-08) | Surfaces; decision labels; 5.7; section 13 item 5; P status, task 2, Order table |
| Row 10: approved, the six export names, the hook type and the getter's selector `framebindTextInputView` | Section 13 item 10; P task 6 (exports), task 9 |
| Row 11: b, forwarded to `KeyInputView` through the `@objc(framebindTextInputView)` getter on `HostView`, no seventh export; the line for text-input task 6 sent by the coordinator to that task's agent | Section 2 item 5; 5.4; 5.6; section 13 item 11; P task 9, open point 2 |
| Row 12: confirmed, text-input 5 (done), 6, 7, 8 (8b only if needed) and 9, then 3, then accessibility 6, 8 and 9, then text-input 10; look task 8 in a free slot | Constraint 8; section 13 item 12; P Global Constraints, Order and parallel work |
| Row 14: b, no person's session; D-IOS-04 stands; the readings that need a person stay "waits for a person" | Section 7 item 7; section 10 item 5; section 13 item 14; P Global Constraints, task 9 |
| No BSD notice file in the gallery's bundle; docs only (`THIRD-PARTY.md` and the guide's §1.7 stay) | Surfaces; 5.2; P task 12 (step 1a removed), File Structure, open points |
