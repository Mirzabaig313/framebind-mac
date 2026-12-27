# VoiceOver adapter experiment: `accesskit_ios` or an own `objc2` 0.6 adapter

**Date:** 2026-11-15
**Status:** experiment done; informs open decision 3 of [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) (§9).
**Code:** a throwaway Cargo workspace and Swift shell outside the repository; the `target/` folders were deleted afterwards and only the sources were kept. The only change to the repository is this file.

## What was tested

Two adapters behind one Rust interface (`Adapter::new(view, full_tree, action_handler)`, `update(TreeUpdate)`, `elements()`, `hit_test(x, y)`). The test harness, the tree and the Swift app were the same for both.

- **A, `accesskit_ios` 0.2.2**, the low-level `Adapter`, wrapped in 53 lines of glue (75 with comments).
- **B, own adapter**, in Rust on `objc2 =0.6.5`, `objc2-foundation =0.3.2`, `objc2-ui-kit =0.3.2` and `objc2-core-foundation =0.3.2`, with default features off. It keeps the tree in `accesskit_consumer =0.39.2` (the same consumer `accesskit_android` and `accesskit_ios` use) and turns the consumer's change callbacks into `UIAccessibilityElement` subclasses kept by node id. B was written in Rust and not in Swift for three reasons: the tree diffing stays in the consumer instead of being copied over a C boundary; decision 2 already puts `objc2` 0.6 in the build; and the logic can be tested with `cargo test`. Only the Rust form was built.

What B does: it stays inactive until UIKit first asks the host view for its elements, as A does. After that, each update recomputes only the nodes that were added or changed, sets a property on an element only when its value changed, and keeps each element for as long as its node is shown, so the element's identity survives updates. It releases the elements of removed or hidden nodes. A while a modal node is shown, the host view lists only that node. It posts screen-changed, layout-changed, announcement and page-scrolled notifications after its borrows end. It computes `accessibilityFrame` each time it is read, and implements activate, increment, decrement and scroll.

**The test tree** is built with `accesskit` 0.25.2 the way `framebind-core/src/accessibility.rs` builds one: a full tree on every update, a `Window` root scaled by `contentScaleFactor`, bounds in dp, a `Label` whose value is its text, and text inputs with a placeholder, a label, a value, a selection and a `TextRun` child. The nodes are:

- a heading
- a paragraph
- a "Save" button
- a disabled "Delete" button with no actions, as `framebind-core` gives a disabled element
- a "Sync" switch that is toggled on
- a "Name" text input
- a "Password" input whose value and run are bullets, as `framebind-core` masks a secret
- an adversarial "Recovery code" password input whose value and run hold the raw secret `hunter2-SECRET`, to check whether the adapter itself ever exposes a secret
- an image "Password strength" with the value "Weak, 1 of 4"
- an "Upload" progress indicator with the value "40%"
- a "Volume" slider with increment and decrement. `framebind-core` has no slider role yet; it was added only to see whether those actions arrive.
- a clipping scroll view with a list of four plain text rows. As `framebind-core` builds it, the scroll view carries `Focus` because nothing focusable is inside it (a keyboard scroll stop), and it carries `ScrollDown`.
- announcements as `framebind-core` adds them: zero-size, touch-transparent, live `Label` nodes.

**The update sequence:**

1. Change values: the name, the progress, the image value and the switch.
2. Remove list row 2, add row 5, and add a polite announcement.
3. Move the focus to the name field.
4. Open a modal dialog with the page still in the tree. This tests the adapter's own modal handling.
5. The same dialog with the page left out, as `framebind-core` builds it.
6. Close the dialog, move the focus back to "Save" and add an assertive announcement.
7. Replace the whole tree with new ids and a new root.

After the first step, a script activated "Save", "Delete", "Sync" and "Name", incremented and decremented "Volume", scrolled up starting from the "Item 1" row, and hit-tested the centres of "Save" and "Item 2". After step 5 it activated "Discard".

**The checks**, all run inside the process with no VoiceOver:

- The Swift app walked the UIKit hierarchy from the host view through `accessibilityElements` or `accessibilityElementCount`/`accessibilityElement(at:)`. For each element it read the label, value, hint, traits, frame (converted back to view points), `accessibilityViewIsModal` and custom actions, and checked that the `accessibilityContainer` chain leads back to the host view. It wrote a stable text dump. A script compared that dump with an expected dump written by hand from the tree and the mapping in §9.4 of the iOS host design.
- Object identity was compared between steps with weak references, which also showed when elements were released.
- Every string property of every element and container (label, value, hint, identifier, the attributed forms, language, description, user input labels, custom action names) and every posted notification was searched for the secret.
- Posted notifications were captured by a C definition of `UIAccessibilityPostNotification` in the app. When the static linker binds the Rust library's references, the app's own definition wins over UIKit's export, so every post from either adapter is recorded. The hook then forwards to the real function through `dlsym(RTLD_NEXT, …)`.

**Machine:** Apple M4, macOS 27.2, Rust 1.99.0 (the project's pinned toolchain). The Catalyst runs (`aarch64-apple-ios-macabi`, deployment target iOS 16.0) used the Command Line Tools, `swiftc` with the `iOSSupport` paths, and ad-hoc signing. The `aarch64-apple-ios` builds used Xcode-beta 27.0 through `DEVELOPER_DIR`. The release profile was copied from the workspace `Cargo.toml` (then `mobile/Cargo.toml`, now `framebind/Cargo.toml`): `lto = true`, `codegen-units = 1`, `strip = true`, `opt-level = 3`. On Catalyst, `contentScaleFactor` read 1.0 for a 390 × 760 pt window, so dp and points were equal.

## Results side by side

| Measurement | A: `accesskit_ios` 0.2.2 | B: own adapter (`objc2` 0.6) |
| --- | --- | --- |
| Builds for `aarch64-apple-ios-macabi` and `aarch64-apple-ios` with `accesskit =0.25.2`, Rust 1.99.0 | yes, both, no warnings | yes, both, no warnings once one deprecation was allowed (see the B pitfalls below) |
| Crates it adds beyond `accesskit` | `accesskit_ios` 0.2.2, `accesskit_consumer` 0.39.2, `hashbrown` 0.17.1, `foldhash` 0.2.0, `objc2` 0.5.3, `objc-sys` 0.3.5, `objc2-encode` 4.1.0, `objc2-foundation` 0.2.2, `objc2-ui-kit` 0.2.2, `bitflags` 2.13.2 | `accesskit_consumer` 0.39.2, `hashbrown` 0.17.1, `foldhash` 0.2.0, `objc2` 0.6.5, `objc2-encode` 4.1.0, `objc2-foundation` 0.3.2, `objc2-ui-kit` 0.3.2, `objc2-core-foundation` 0.3.2, `bitflags` 2.13.2 |
| Second `objc2` family beside the renderer's 0.6 (`cargo tree -d` with `objc2` 0.6.5, `objc2-metal` and `objc2-quartz-core` 0.3.2 linked in) | yes: `objc2` 0.5.3 and 0.6.5, `objc2-foundation` 0.2.2 and 0.3.2, plus `objc-sys` 0.3.5, which only the 0.5 family uses | none |
| Android (`cargo tree --target aarch64-linux-android`) | no Apple crate | no Apple crate |
| Code we own | glue: 75 lines, 53 without comments and blank lines, including an 11-line workaround (see the correctness section) | 837 lines, 733 without comments and blank lines |
| `unsafe` we own | 1 block (3 lines) in `Adapter::new` | 7 blocks (46 lines inside, 37 of them in the notification-posting function), 6 `#[unsafe(...)]` declarations in `define_class!`, 1 `unsafe extern` (`dlsym`), 1 `unsafe fn` (the trait's `new`) |
| Expected-dump steps matched, out of 8 | 0 as shipped; 1 with the glue workaround | 8 |
| Secret exposed | no | no |
| iOS static library (`aarch64-apple-ios`, release; no-adapter baseline 5,890,344 B) | 6,349,392 B | 6,269,080 B |
| Linked into an iPhone C host app (`-dead_strip`, stripped), file size (baseline 332,176 B) | 517,888 B | 515,312 B |
| Same, sum of sections (baseline 285,601 B) | 465,453 B (**+179,852 B**) | 462,553 B (**+176,952 B**) |
| Same, `__text` (baseline 225,140 B) | 369,740 B | 370,768 B |
| With the renderer's 0.6 crates also linked (baseline 290,512 B of sections) | 468,582 B (+178,070 B); file 518,016 B | 463,937 B (+173,425 B); file 515,424 B |
| Peak resident memory, whole Catalyst run (`/usr/bin/time -l`; baseline with no adapter 81,707,008 B) | 84,688,896 B (+2.98 MB) | 86,147,072 B (+4.44 MB) |
| Peak memory footprint (baseline 29,033,384 B) | 31,687,592 B (+2.65 MB) | 33,162,176 B (+4.13 MB) |
| `leaks --atExit` after the full run, including 1,000 churn rounds | 0 leaks, 0 bytes | 0 leaks, 0 bytes |
| Growth over 1,000 churn rounds (resident, round 100 to round 1,000) | 0 B | 65,536 B (16 pages, all between rounds 100 and 500; flat after) |

Notes on the numbers:

- The peak memory includes the 2,000-node tree with every node turned into an element and read. B uses about 1.5 MB more there because it pushes each label and value into UIKit and keeps a Rust copy of what it last set, to compare against. A creates elements lazily and builds the strings when they are read.
- The static libraries are about 6 MB because Rust bundles the standard library into each `.a`. The linker drops most of it, as the C host numbers show.
- About 177 KB of what either adapter adds is shared ground: `accesskit_consumer`, `accesskit`'s node accessors and Rust formatting. The adapters differ by about 3 KB.
- The second `objc2` family costs little in size. Adding the renderer's crates added 3,129 B to A, 1,384 B to B and 4,911 B to the baseline. A with the renderer is 4,645 B larger than B with the renderer.
- Build time was not measured separately. The six iOS static libraries built together in 5.6 s from a warm cache.

### Time

Each update was timed in Rust around `adapter.update` (which includes posting). Each read was timed in Swift: a walk of every element reading its label, value, traits and frame, as a screen reader's first pass would do. With no adapter, the same calls take 0.3 to 2.7 µs on the small tree and 46 to 53 µs on the 2,000-node tree; that time is spent dropping the `TreeUpdate`.

| | A | B |
| --- | --- | --- |
| Activation and first full read, 18-node tree (both adapters build on the first `accessibilityElements` call) | 1,969–2,276 µs | 2,615–2,674 µs |
| Value changes (step 1), update + read | 1,592 µs + 377 µs (includes the first post through the hook, which runs `dlsym` once) | 48 µs + 285 µs (nothing posted) |
| Add and remove rows plus an announcement (step 2), update | 562 µs | 1,794 µs (includes the first post through the hook) |
| Focus move (step 3), update | 24 µs | 25 µs |
| Open the dialog (step 4), update | 54 µs | 46 µs |
| Replace the whole tree (step 7), update | 76 µs | 38 µs |
| 2,000-node tree replacing the screen: update + first full read | 1,169 µs + 1,993 µs | 3,877 µs + 457 µs |
| 200 of 2,000 nodes changed: update, median of 20 | 379 µs | 486 µs |
| The same, full read after it, median of 20 | 876 µs | 367 µs |
| The same, update with no read between, median of 20 | 299 µs | 389 µs |
| Churn round on the small tree (one row replaced, a value changed, the focus moved, one announcement), mean of 1,000 | 84.3 µs | 18.1 µs |

A defers work to the moment UIKit reads; B does the work when the update arrives. With VoiceOver running, UIKit reads only what VoiceOver asks for, not every element, so A's lazy reads cost less in practice than the full-read column suggests. Both stay well under a frame at 2,000 nodes.

## Correctness

The expected dump was written by hand from the tree and the mapping table in §9.4 of the iOS host design. B was written to that same mapping, so B's full match shows that B does what the mapping says; it does not show that the mapping is the best one. "A + glue" is A with the 11-line glue workaround described in row 12. Rows are "pass" unless stated.

| # | Item | A as shipped | A + glue | B | What a screen-reader user would get where it fails |
| --- | --- | --- | --- | --- | --- |
| 1 | Roles to traits: heading `header`, text `staticText`, button `button`, image `image`, progress `updatesFrequently`, slider `adjustable` | pass | pass | pass | |
| 2 | Labels | pass | pass | pass | |
| 3 | Values (text field, progress, slider) | pass | pass | pass | |
| 4 | "Label, value" on a non-text node (image: label "Password strength", value "Weak, 1 of 4") | pass | pass | pass | iOS reads the label, then the value, then the trait, so no "label, value" merge is needed as it was on Android. |
| 5 | Checked state | pass: value "1"/"0", `button` + `toggleButton` | pass | pass, same | Below iOS 17 neither adds `toggleButton` (looked up at run time); what VoiceOver then says for "1" was not shown. |
| 6 | Disabled | pass: `notEnabled`; activation returns `false` and nothing reaches Rust | pass | pass | |
| 7 | Password field | pass: value is 7 bullets; the raw-secret field shows 14 bullets; the secret appears in no property of any element and in no notification | pass | pass | |
| 8 | Text field role | no trait | no trait | no trait | Neither says "text field": UIKit has no public trait for one. Editing is meant to go through the host's `UITextInput` view (design §9.4). |
| 9 | Frames (view points) | pass, all 20 elements | pass | pass | |
| 10 | Element identity across updates | pass (every element still shown kept its object) | pass | pass | |
| 11 | Removed elements released | pass | pass | pass (the removed row's element was deallocated in the same step) | |
| 12 | **List inside a scroll view** | **fail**: the scroll view becomes one unlabelled leaf element (frame 16,472,358,128); the rows and the list container are missing | pass | pass | The user lands on an element with no label and cannot reach the rows. A three-finger scroll on it still works. Cause: `filter_for_is_accessibility_element` makes any node with a non-scroll action a leaf, and `Focus` counts. `framebind-core` gives a scroll view `Focus` when nothing focusable is inside it. The workaround drops `Focus` from scroll views with children before each update (11 lines, one pass over the nodes). The alternative is a one-line patch in `filters.rs`. |
| 13 | Scroll action | pass: `ScrollDown` on node 16, found from the element the action reached | pass: reached from "Item 1" after 3 hops | pass: same | |
| 14 | `PageScrolled` after a scroll | never posted | never posted | posted with "Page n of m" on the scroller's next position change; not exercised, because no position change followed | UIKit's header says the notification must be posted after a successful scroll; without it, VoiceOver does not say where the page now is. |
| 15 | Modal with the page still in the tree (step 4) | **fail**: all page elements stay listed beside the dialog; no `accessibilityViewIsModal`; the dialog container has type `none` | **fail**, same | pass: only the dialog is listed, as a `semanticGroup` with its label and `modal` | The user could swipe from the dialog into the page behind it. `framebind-core` never builds this tree (it leaves the page out), so this matters only if that changes. |
| 16 | Modal as `framebind-core` builds it (step 5) | page hidden; dialog container type `none` | same | pass | With A, the dialog's name "Discard changes?" sits on a plain container; VoiceOver normally does not read such a container's label, so the user hears the dialog's text and buttons but not its title (not shown here). |
| 17 | Focus moved by the app | pass: `layoutChanged` with the "Name" element | pass | pass | |
| 18 | Opening a modal; replacing the screen | `layoutChanged` with the new focus | same | `screenChanged` | With A, VoiceOver moves focus but does not treat the change as a new screen (no new-screen sound). |
| 19 | Value-only update (step 1) | posts `layoutChanged nil` | same | posts nothing | Likely harmless, but every routine update with A posts a layout change. |
| 20 | Polite announcement | pass: queued, with the iOS 17 priority Low | pass | pass: queued attributed string | |
| 21 | Assertive announcement | priority High but still queued | same | plain string (interrupts) | Whether A's High priority overrides its own queue attribute was not shown. |
| 22 | Announcement nodes | **listed as elements**: label "Saved", frame 0,0,0,0, traits `staticText`, `updatesFrequently`, `allowsDirectInteraction` | same | not listed (spoken only) | If VoiceOver navigates to zero-size elements, the user meets stale announcement text while swiping. Not shown. Fixing it in A needs a patch to `filters.rs` and `event.rs`, because A also skips announcing nodes its filter excludes. |
| 23 | Actions arriving with the right node | pass: Click 4, Click 6, Click 7, Increment 15, Decrement 15, Click 43 | pass | pass | |
| 24 | Hit test | "Save" correct; "Item 2" not found (row hidden) | pass | pass | A treats the point as screen coordinates and B as view coordinates. On Catalyst both gave the same answer, so the difference could not be shown. |
| 25 | Container chain back to the host view | pass (2 hops through the window node) | pass | pass (1 hop) | |
| 26 | Extra actions (`framebind-core`'s extra-action child buttons) | not in the test tree | — | — | By reading the code: both adapters make the owner a leaf and hide these child buttons. Neither maps them to `UIAccessibilityCustomAction`s, which §9.4 asks for. |

**The password field, in full:** both adapters expose a masked secret as bullets only: one per character, the same length the `framebind-core` runs show. That holds even when the tree carries the raw secret, because `accesskit_consumer` masks a `PasswordInput`'s value itself; B also masks again on its own. The secret was not found in any label, value, hint, attributed string, identifier, language, description, user input label or custom action name of any of the 3 to 22 objects per step, or in any posted notification. The run nodes under a text input are never elements in either adapter, because the input is a leaf.

## Code we would own, and patches

- **A:** the 53-line glue (activation handler, deactivation handler, `update_if_active` and `raise`, elements, hit test), the scroll-stop workaround, and the Swift overrides the host view needs in both options (`isAccessibilityElement`, `accessibilityElements`, `accessibilityHitTest(_:event:)`).
- Patches A would need for parity with B on this policy, judged from its source (about 30 lines across 3 files, plus tests):
  - a scroll view with `Focus` stays a container: 1 to 3 lines in `filters.rs`, or the glue workaround instead
  - announcement nodes left out of the elements while still announced: about 10 lines in `filters.rs` and `event.rs`
  - `accessibilityViewIsModal` and a `semanticGroup` container type for dialogs: about 10 lines in `node.rs`
  - optionally, `screenChanged` when the root or the modal changes, and `PageScrolled` after a scroll: about 15 lines in `event.rs` and `node.rs`

  Without these, A ships with rows 15, 16, 18 and 22 as they are.
- The published `accesskit_ios` crate has no licence files, although its sources name `LICENSE-APACHE`, `LICENSE-MIT` and `LICENSE.chromium` (it is derived from the Flutter engine). This is the same gap `vendor/accesskit_android/PATCHES.md` notes for the Android crate.
- **B:** 733 lines of code. It needs its own Rust tests of the mapping (not written in the experiment; the in-process walk was its only test).

## Upkeep and risk

- **A's age and releases:** first release 0.1.0 on 2026-05-11; six releases since, the latest 0.2.2 on 2026-10-25 (about monthly). The iOS adapter's commits are almost all by one maintainer (DataTriny, 234 commits to the repository); the project lead (mwcampbell) has 363. The repository has 79 open issues and 1,560 stars, and was last pushed on 2026-11-15. A hit-test fix landed on `main` that day and is not released yet ("Only hit-test iOS accessibility elements", #862). Open items that matter:
  - #565, the iOS adapter tracking issue
  - #829, an iOS example
  - #848, hit testing ignores `clips_children`
  - #616, "update objc2 crates" to 0.6, an outside pull request open since 2025-09-17 and last updated 2026-08-11
- **Version coupling:** AccessKit releases all adapters together. 0.2.2 requires `accesskit ^0.25.2` and `accesskit_consumer ^0.39.2`, the same pair as `accesskit_android` 0.9.1, so the project's `=0.25.2` pin moves in step with both adapters, as it does today for Android alone. Any vendored patch, on either platform, must be redone at each bump.
- **`objc2` 0.5:** A is on `objc2` 0.5 (`util.rs` has "TODO: Remove once we update to objc2 0.6"). `objc2` 0.5 still gets critical fixes: 0.5.3 (2026-10-05) carries the autorelease miscompilation fix. Its UIKit bindings, however, are frozen: `objc2-ui-kit` 0.2.2 and `objc2-foundation` 0.2.2 date from 2024-05-21. `objc-sys` 0.3.5 has a build script (`links = "objc_0_3"`; `cc` only for GNUstep). Licences of everything A adds: MIT OR Apache-2.0 (`accesskit_ios`, `hashbrown`, `bitflags`), MIT (`objc2` 0.5.3, `objc-sys`, `objc2-encode`, `objc2-foundation` 0.2.2, `objc2-ui-kit` 0.2.2), Zlib (`foldhash`). Minimum Rust 1.87 for `accesskit_ios` and 1.60 for the 0.5 family; the project pins 1.99.0. AccessKit takes changes from outside contributors as issues first (see the Android `PATCHES.md`).
- **B's upkeep:** B depends on `accesskit_consumer`'s API, which renamed types in 2026-07 (#734), and on the `objc2` 0.6 family already chosen for the renderer. It owns every UIKit behaviour. UIKit behaviours that are easy to get wrong, and whether this experiment hit them:
  - `accessibilityHitTest:withEvent:` has been public only since the iOS 18 SDK (Swift calls it `accessibilityHitTest(_:event:)`), so the host's override needs `@available` while the minimum is iOS 16. **Hit.**
  - The `UIAccessibilitySpeechAttributeQueueAnnouncement` attribute is deprecated from iOS 17, where priorities replace it; iOS 16 needs the attribute. **Hit** (a compiler warning).
  - `UIAccessibilityTraitToggleButton` exists only from iOS 17, so it must be looked up at run time; a static reference would fail to load on iOS 16. Avoided by design.
  - In `define_class!`, an early `return false` inside a method returning `bool` does not compile; the logic had to move to a helper. **Hit**, caught by the compiler.
  - Posting a notification while holding a `RefCell` borrow: UIKit may call back into the view and panic the program. Avoided by design: notifications are posted after the borrows end.
  - Each child needs `accessibilityContainer` set, or the walk up from an element breaks. Checked on every element.
  - A frame captured at update time goes stale when the view moves. Avoided: the frame is computed when it is read.
  - Releasing an element VoiceOver is focused on. B keeps elements for as long as their node is shown; a removed node's element is released, and VoiceOver's own reference keeps it alive until VoiceOver moves.
  - Scroll direction: UIKit's `UIAccessibilityScrollDirection` and AccessKit's scroll actions use opposite conventions for vertical scrolling. B follows Flutter's iOS embedder (Up asks for ScrollDown), as A does vertically. A maps the horizontal directions straight through (Left to ScrollLeft) and B swaps them (Left to ScrollRight); which is right could not be checked. The check that `UIScrollView.accessibilityScroll(.up)` would answer returned `false` on Catalyst without VoiceOver, so it decided nothing.

## What this experiment could not show

- Anything VoiceOver says: the wording, the order of label, value and trait, whether it reads a plain container's label, whether it lands on zero-size elements, the rotor, gestures, the focus ring, braille. By decision, nothing was listened to.
- Whether `accessibilityViewIsModal` on a non-view element (B's dialog) is honoured by VoiceOver. B also lists only the dialog, so it does not depend on it.
- The point space of `accessibilityHitTest`: view coordinates (B) or screen coordinates (A). On Catalyst both gave the same answer.
- The direction semantics of `accessibilityScroll`, and B's `PageScrolled` path, which no position change followed.
- Activation when VoiceOver starts or stops (A watches the status notifications; B activates on the first query only). Neither was triggered without VoiceOver.
- iPhone behaviour and performance: everything ran on an M4 under Mac Catalyst at `contentScaleFactor` 1.0. Device times, iOS memory accounting and iOS 16 or 17 behaviour (the trait lookup, the announcement attributes) were not measured. The `aarch64-apple-ios` builds were linked but never run.
- `UIAccessibilityCustomAction` for extra actions, and text editing through VoiceOver: neither adapter does them, and they were not tested.
- A Swift form of B: not built.
- Build-time cost of the second `objc2` family: not measured separately.
- The Catalyst window appeared 8 times (3 scenario runs, 3 full runs, 2 `leaks` runs), each under 2 s.

## Recommendation

**Adopt A, `accesskit_ios` =0.2.2,** with the 11-line glue workaround for scroll stops, pinned exactly like the Android adapter, and declared under `cfg(target_vendor = "apple")`. Open upstream issues for rows 12, 14, 15–16, 18 and 22 and for the `objc2` 0.6 move (#616). Vendor and patch it, as `accesskit_android` is, only if a device check shows that VoiceOver lands on the zero-size announcement elements (row 22) or misses the dialog's name (row 16).

Reasons, in the maintainer's order:

- **Size:** equal. Each adapter adds about 177–180 KB of sections to an iPhone app, well under the 0.3 MB limit in §9 of the iOS host design. The second `objc2` family costs about 3 to 5 KB.
- **Memory:** A is lower. Its peak was 1.5 MB below B's in the 2,000-element run, because it builds strings only when they are read. Neither leaks, and A's resident memory did not grow over 1,000 churn rounds.
- **Code and `unsafe` we own:** 53 lines and 1 `unsafe` block for A, against 733 lines with 7 `unsafe` blocks and 6 unsafe declarations for B, plus B's tests still to write.
- **Correctness:** A has one real failure on `framebind-core`'s own trees (row 12, the list in a scroll stop), which the glue fixes. Its other gaps (rows 15, 16, 18, 19, 21, 22) are smaller. Row 15 cannot occur with `framebind-core`, which leaves out the page behind a modal. Rows 16, 18, 19, 21 and 22 change what is announced, not what can be reached.
- **The secret field:** both pass, and A's masking happens in the shared consumer that B would use too.
- **Upkeep:** A moves in step with the `accesskit` pin, as Android does today. Its risks are a young crate with one main author, an outside pull request moving to `objc2` 0.6 that has waited 14 months, and frozen `objc2-ui-kit` 0.2 bindings.

**B would be the better choice if any of these held:**

- Device checks show that rows 16, 18 or 22 matter to VoiceOver users, and upstream does not take the fixes, so the local patch set grows past about 50 lines or has to be rebased at every AccessKit release.
- The project wants custom actions, text editing or rotor support soon. Those need code beside the adapter either way, and B already owns the element objects.
- `accesskit_ios` stops releasing in step with `accesskit` (watch the next AccessKit minor), or the `objc2` 0.5 line stops getting fixes.
- One `objc2` family in the iOS build becomes a hard rule, for example for clean-build time or `cargo deny` duplicate bans, which this experiment did not measure.
