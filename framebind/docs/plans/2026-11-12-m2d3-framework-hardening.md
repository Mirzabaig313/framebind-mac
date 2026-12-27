# Milestone 2d-3: framework hardening (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close every open item in the 2d section of the review backlog, and the three items 2d-1 surfaced, so the framework is solid before the app screens (2.5, 3).

**Architecture:** No new subsystem. Each task is one cluster of fixes in one area of the framework, with a regression test per fix. The clusters are grouped by the files they edit, so most run in parallel (see Waves).

**Tech stack:** The `mobile/` Rust workspace and the Kotlin shell, as in 2c and 2d-1. No new dependencies, except one licence-check tool in Task J if the maintainer approves it.

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` (§3 dependency rule, §4.3 budgets, §5 framework model, §7 security).

**Backlog:** `mobile/docs/plans/2026-11-11-mobile-review-backlog.md`, "Milestone 2d". Every item's status against `dbc17ffd` was checked on 2026-11-12:
- fixed by 2d-1: O-I11, T5 "Up/Down never leave a field", T5 "spurious HideKeyboard", F-M11;
- partly fixed: T5 tests, T4c, O-M40;
- open: all the rest.

## Global constraints

- **Dependency rule (spec §3):** `ui-*` crates never mention Android, JNI or Memento. Android code lives in `platform-android` and Kotlin.
- **`#![forbid(unsafe_code)]`** stays in every `ui-*` crate.
- **No new dependencies.** The one exception is Task J's licence tool, and only with the maintainer's yes. Pin anything new exactly.
- **Every fix ships with a test that fails before it** (RED, then GREEN). Behaviour that already holds and only gains coverage is called out as such in the report.
- **Checks per task:**
  - `cargo fmt --all --check`;
  - clippy `-D warnings` for the task's crates;
  - `cargo test -p <each crate the task touches>`;
  - the NDK clippy when `platform-android` or `ui-render` is touched.
  - The controller runs `cargo test --workspace` and the NDK clippy between waves.
- **Parallel work:** several implementers share one working tree and one `target/`.
  - Edit only your task's files.
  - If a compile error appears in a file you did not touch, another task is mid-edit. Wait a minute and retry. Never fix someone else's file.
- **Never commit or stage.** The maintainer commits. Each task's last step is "List changed files".
- **No open gaps:** a related bug found in your files is fixed in your task, with a test, and reported.

## Review focus

1. **Disposing many reactive nodes at once** (a 10,000-row list popped, a screen with thousands of bindings) must not freeze a frame. Test in A.
2. **A handler that creates signals or effects on every tap** must not leak memory across thousands of taps. Test in A.
3. **A hostile or broken system font** (huge cmap groups, a COLR graph with shared subtrees, giant glyphs) must not hang or exhaust the UI thread. Tests in E.
4. **Editing a 100,000-character note** must reshape only what changed. Test in E.
5. **A back gesture interrupted by a push or pop, or never ended by the host,** must leave the right screen on top, unshifted. Tests in D.

---

## Waves

At most five implementers build at once, because `cargo` locks the shared `target/`.

- **Wave 1:** A, B, C, D, E, F, G, H, I and J-docs.
  - Start A, D, E, G and H first.
  - Start B, C, F, I and J-docs as slots free up.
  - File rules that keep wave 1 conflict-free:
    - **A** keeps to `reactive/*`, `anim.rs` and the `owned` / children parts of `view.rs`.
    - **B** keeps to `gesture/*`, `input.rs` and `app.rs`.
    - **C** stays out of `app.rs` and `view.rs`.
    - **D** keeps T6a on the scroll side.
    - **G** owns `render_thread.rs`; **H** owns `ime.rs` and the Kotlin; **E** owns `system_fonts.rs`.
    - Only **J** edits `Cargo.toml` files in wave 1.
- **Wave 2,** after wave 1 and a green workspace: K, J-code and L.
- A reviewer checks each task as it finishes. A final review of the whole milestone runs at the end (Fable, medium effort, as for 2c and 2d-1).

---

### Task A: Reactive core and scopes (`ui-core`)

**Files:** `ui-core/src/reactive/{runtime,scope,signal,memo}.rs` and their tests; `ui-core/src/view.rs` (`owned`, `dyn_children`, `keyed_children` only); `ui-core/src/anim.rs` and `anim/tests.rs`.

**Items:**

- **O-M20.** Unsubscribe, `remove_tree` and scope drop use a linear `retain` per removal, so a mass dispose is quadratic.
  - Fix: store back-indices and use `swap_remove`, or sets.
  - Test: 10,000 subscribers disposed in well under 50 ms in release-mode logic. Count operations; don't time them.
- **O-I9.** `owned` runs every handler call in its registration scope, so what a handler creates piles up.
  - Fix: run each call in a fresh child scope and dispose the previous child before the next call. `after` timers keep their own scope. Do the same for ticker calls in `anim.rs`.
  - Test: a tap handler that creates a signal per call leaves `live_count` flat across 1,000 taps.
- **O-M24.** `dyn_children` and `keyed_children` hang off the caller's scope.
  - Fix: create them `in_scope_of(parent, ..)`.
  - Test: a caller scope shorter-lived than the parent.
- **O-M25.**
  - Fix: add `try_get`, `try_with`, `try_set` and `try_update` (returning `Option`) to `Signal` and `Memo`.
  - Tests: on a live handle and on a disposed one.
- **O-M22.** `Runtime::enter` panics inside another runtime.
  - Fix: make `CURRENT` a stack. Every handle checks it belongs to the current runtime.
  - Test: a second `App` built and driven inside the first's handler. Replace the test `entering_a_second_runtime_panics`.
- **O-M23.** A spring or tween started while the clock is idle wastes its first frame.
  - Fix: seed `last_step_ns` from `dispatch_ns`, as `Ticker::start` does.
  - Test: the first frame moves.

- [ ] **Step 1:** Write the tests above, run them, and see each one fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run `cargo test -p ui-core`, fmt and clippy until clean.
- [ ] **Step 4:** List changed files.

### Task B: Input, gestures and keys (`ui-core`)

**Files:** `ui-core/src/gesture/{arena,recognizers}.rs`, `gesture/tests.rs`, `input.rs`; `app.rs` (pointer dispatch, `call_both`, `local*`, `painted_origin`, `line_key`/`run_key`, `wants_frame`); `text_input/tests.rs`; `ui-core/src/tests.rs`.

**Items:**

- **O-M21.** A pointer `Cancel` ends the gesture whatever its id.
  - Fix: honour the id. The app-level `PointerEvent::cancel` still ends everything.
  - Tests: a cancelled second finger leaves the first's gesture running, and an app cancel ends all.
- **T3a.** `call_both` loses the first panic when the second handler panics too.
  - Fix: run both, then re-raise the first.
- **T3b.** Exactly 100 dp currently counts as a double tap. Use a strict `<` for the double-tap distance, as Android does, and test the boundary.
- **T3c.** `local()` silently uses absolute coordinates when there is no origin.
  - Fix: skip the call and `debug_assert`.
  - Test: an element removed between Down and Up.
- **T3d.** New tests:
  - `on_long_press_at` alone;
  - nested on-top order;
  - toggling `set_on_top` after the first frame.
- **T3e.** `painted_origin` and `down_origin` scan the hits linearly on every Move.
  - Fix: a map built once per paint.
  - Test: a counting test on scans.
- **T5a.** The goal x survives Down, Left, Right.
  - Fix: clear `goal` on every key command other than a line move, and on any selection change that isn't from the keyboard.
- **T5c.** The hardware-key test's `.all(..)` passes on an empty outbox. Assert the exact list.
- **T5d.** New tests: a panicking `on_menu` (the handler is restored and the flush runs), and replacing a focused field's `text_input` (input restarts; the old config is dropped).
- **T7 (frames).** A finger resting after a long press keeps frames coming.
  - Fix: want a frame only when a Move arrived since the last frame, or a press is still delayed.
  - Test: `wants_frame` is false after a resting frame.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `ui-core`.
- [ ] **Step 4:** List changed files.

### Task C: The editor and the field widget (`ui-core` editor parts, `ui-widgets`)

**Files:** `ui-core/src/{editable.rs, editable/tests.rs}`, plus the editor parts of `element.rs`; `ui-widgets/src/{field.rs, field_menu.rs, tests.rs}`. Do not edit `app.rs` or `view.rs`.

**Items:**

- **T4a.** `selection_rects` is computed twice per paint. Compute it once.
- **T4b.** Assert the underline-after-glyphs batch order.
- **T4c.** A second `editable()` on an element leaves the first's effects alive. Use 2d-1's `rebind` pattern with an `editable_binding` scope on the element. Test: two editables on one element; only the second's marks reach paint.
- **T4d.** A new buffer with the same text leaves the painted revision stale. Update `painted.revision`, or repaint, when only the revision changes.
- **T4e.** `to_masked` runs up to 5 times per selection change.
  - Fix: one sorted pass. Add an `EditBuffer` batch mapper in `ui-text/src/edit.rs` if needed. That function lies in E's file, so add it as a new function and tell E.
- **T4f.** `wipe()` touches `WIPES` in `Drop`. Use `try_with`.
- **T7a.** A press outside the field, its handles and its menu should hide the menu. Use `Env::press` and `within`. Test it.
- **T7b.** The menu is not clamped on the right.
  - Fix: carry the window width in `EditGeometry` (written in `editable::paint`) and clamp.
  - Test: a field at the right edge.
- **T7d.** The handles and menu flash for one frame at the old geometry.
  - Fix: stamp `EditGeometry` with the revision and selection it was painted for, and hide the handles and menu until they match.
- **T6c.** `on_change` runs inside the buffer borrow.
  - Fix: copy the text out and call outside the borrow. Wipe the copy for a secret buffer.
- **T6d.** The multiline heights restate the line height.
  - Fix: take the line height from the measured layout, via `EditGeometry`.
  - Test: at font scale 1.7 the heights match the painted lines.
- **T6e.** The eye has no press feedback.
  - Fix: a `pressed` signal and the surface-pressed background, as `button.rs` has.
- **T6f.** CRLF becomes two spaces.
  - Fix: collapse `\r\n` to one space and remap the selection and composing offsets.
- **F-M5.** Make the selection transparent while the field is unfocused, and test it.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `ui-core` and `ui-widgets`.
- [ ] **Step 4:** List changed files.

### Task D: Scroll, list and navigator (`ui-widgets`)

**Files:** `ui-widgets/src/{nav.rs, scroll.rs, list.rs}` and their `nav/`, `scroll/` and `list/` tests.

**Items:**

- **O-I8.** A push or pop during a predictive back targets the wrong screen.
  - Fix: an `interrupted` flag that ignores Progress, Cancelled and Invoked until the next Started.
  - Tests: a push mid-gesture and a pop mid-gesture.
- **O-M35.** A back gesture the host never ends leaves the top screen shifted.
  - Fix: clear it on the next pointer Down, on background, or after a timeout.
  - Test: the gesture is cleared.
- **O-M33.** A pushed screen takes input while it slides in.
  - Fix: block the new top screen for its first 150 ms.
  - Test: a double tap during the slide doesn't reach the new screen's button.
- **O-M31.** A list goes blank when items are removed while a finger holds it.
  - Fix: while dragging, recompute `from` / `caught` against the new max.
  - Test: shrink the list mid-drag.
- **O-M32.**
  - Fix: a one-time warning, plus a `debug_assert`, when rows are cut at `MAX_PX / row_height`.
- **O-M34.** A scroll view panics if its offset signal dies first.
  - Fix: guard with `is_alive`.
  - Test: dispose the offset signal first.
- **T6a.** A reveal refused during a drag is never retried.
  - Fix: on the scroll side only, ask again for the focused reveal when the drag ends.
  - Test: commit text while the finger is down, release, and the caret is revealed.
- **T6b.** `reveal_does_not_fight_user_scroll` never exercises the drag guard.
  - Fix: commit text during the drag and assert the offset holds.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `ui-widgets`.
- [ ] **Step 4:** List changed files.

### Task E: Text (`ui-text`)

**Files:** `ui-text/src/{fallback.rs, wrap.rs, layout.rs, edit.rs, colr/*}` and their tests; `platform-android/src/system_fonts.rs` (for O-M29 only).

**Items:**

- **O-I10.** Long non-Latin text lays out slowly, and every keystroke reshapes all of it.
  - Fix:
    - try the previous cluster's font first;
    - parse slot language hints once, at build time;
    - cache shaped paragraphs, keyed by text, `ShapeKey` (which includes the weight) and `Kind`, so an edit reshapes one paragraph. A cached paragraph serves any width: line breaking runs again for each width.
  - Test: a 100,000-character Japanese note, then a one-character edit. Assert the paragraphs reshaped, not the time.
- **O-M27.**
  - **cmap:** read format 12 and 13 groups ourselves and clamp them to the code space.
  - **COLR:** add a paint-visit budget that falls back to the plain outline. We need our own walker, since ttf-parser's callbacks cannot stop its walk.
  - Tests: a crafted font with a huge group, and one with a shared-subtree bomb.
- **O-M28.**
  - Fix: cap the grey glyph size, and extend the "doesn't fit" negative cache to grey glyphs, keyed by atlas generation.
  - Test: an oversized grey glyph is rasterised once, not every frame.
- **O-M29.** The first uncovered character reads every remaining fallback file on the UI thread.
  - Fix: build coverage off the UI thread. Draw the primary font or `.notdef` meanwhile, then relayout when coverage is ready.
  - Test: a fake slow coverage source, and the relayout once it is ready.
- **T1a.** In `offset_at`, map an x of ±inf to the line's ends.
- **T1b.** Floor a line height of 0, or pick the nearest line by baseline.
- **T1c.** Compute the row index once.
- **T1d.** New tests: caret rounding inside a grapheme at layout level, and `selection_rects` over a soft wrap.
- **T2.** Use `GraphemeCursor` from the byte position. Cache the grapheme count per revision for masking. Profile first, and record the before and after.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `ui-text` and `platform-android`.
- [ ] **Step 4:** List changed files.

### Task F: Layout (`ui-layout`)

**Files:** `ui-layout/src/{flex.rs, tests.rs}`.

**O-M30:**
- Cap the recursion depth: deeper nodes get zero size and one warning.
- Make `resolve_lengths` incremental, without a new `Vec` per pass.
- Tests: a 10,000-deep tree doesn't overflow the stack, and a wide row resolves in bounded passes.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fix.
- [ ] **Step 3:** Run the checks.
- [ ] **Step 4:** List changed files.

### Task G: Renderer (`ui-render`)

**Files:** `ui-render/src/{instances.rs, scene.rs, vulkan/*}`; `platform-android/src/render_thread.rs`.

**Items:**

- **O-M15.** Remember "suboptimal but fine" per swapchain until the next recreate. Test it through the state machine from O-M19.
- **O-M16.** Write instances straight into the mapped ring or reused buffers, and reuse the batch `Vec`s. Return old scenes to the UI thread through `render_thread.rs`. Test that steady frames allocate nothing, with an allocation counter in `FakeBackend` or a counting allocator in the test.
- **O-M17.** `redraw` recreates the swapchain only when the extent differs or a recreate is pending.
- **O-M18.** Rate-limit warnings by count and last frame reported, and report the counts through `take_warnings`.
- **O-M19.** Extract the fence, acquire and present handling into a pure state machine. Test each of these:
  - fence timeout;
  - acquire OUT_OF_DATE, retried once;
  - suboptimal;
  - present OUT_OF_DATE;
  - skipped frames keeping their pending uploads.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `ui-render` and `platform-android`, plus the NDK clippy.
- [ ] **Step 4:** List changed files.

### Task H: Android shell (Kotlin and IME)

**Files:** `android/.../{Clipboard, MainActivity, RustInputConnection, UiSurfaceView}.kt`; `platform-android/src/ime.rs`; spec §7.3.

**Items:**

- **F-M7.** Paste uses `coerceToText(context)` on every item. A refused paste (over 512 Ki units) gives haptic feedback. Test the Rust side of the refusal.
- **F-M9.** Dead keys: handle `COMBINING_ACCENT` with `KeyCharacterMap.getDeadChar` in Kotlin, and pass the composed character on. Add `ime.rs` tests for the mapping.
- **F-M13.** Check `imm.updateSelection` against AOSP and record the decision in the plan's notes. No code is expected.
- **Content capture.**
  - In `UiSurfaceView.init`: `setImportantForContentCapture(IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS)` and an empty `onProvideAutofillVirtualStructure`.
  - Record it in §7.3 next to Assist.
  - Device check: `adb shell dumpsys content_capture`.
- **Build:** `./scripts/build-android.sh debug` once.

- [ ] **Step 1:** Write the Rust tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `platform-android`, the NDK clippy and the debug build.
- [ ] **Step 4:** List changed files.

### Task I: Gallery and gallery-only API

**Files:** `ui-gallery/src/{fields.rs, tests.rs}`; `ui-widgets/src/{text.rs, containers.rs}` (removals only).

**Items:**

- **F-M8.** Email gets `.action(EnterAction::Next, ..)` to focus the password. Test it.
- **T9a.** Pin the window size and font so `fields_page_types_through_the_app` asserts one layout.
- **T9b.** Move the echo line above the note field, in the Note card, so it stays on screen while Note is typed in. The scroll view's reveal keeps only the caret plus 16 dp in view, so a line below the field would sit under the keyboard.
- **O-M36.** Remove `Text::color_rgba` and `Flex::background_rgba` from the public widget API (no swatches existed).

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement the fixes.
- [ ] **Step 3:** Run the checks for `ui-gallery` and `ui-widgets`.
- [ ] **Step 4:** List changed files.

### Task J: Open-source housekeeping

**J-docs, wave 1. Files:** `mobile/README.md`, `scripts/measure.sh`, `mobile/screenhsots/`, every `Cargo.toml`.
- **O-M40:**
  - Update the README to the current milestone.
  - Adapt `measure.sh` to the gallery: long press with `adb shell input swipe x y x y 3000`.
  - Rename `screenhsots/` to `screenshots/`, which 2d-2's goldens can use.
- **O-M42:**
  - Add `license = "MIT OR Apache-2.0"` to the `ui-*` manifests.
  - Review the licence and maintenance status of every locked package, and write the table into the backlog.
  - Decide on `unicode-linebreak` 0.1.5 (keep it, or `icu_segmenter`), with a reason.
  - A `cargo-deny` config and tool needs the maintainer's yes. Ask through the controller. Without it, do the review by hand from `cargo metadata`.

**J-code, wave 2:**
- Replace Memento strings in the `ui-text` and `ui-core` tests with neutral ones.
- Make the accessibility toolkit name something the app sets, defaulting to a framework name rather than `"memento-ui"`.
- Move the Android font-file names in the `fallback.rs` tests behind test data.

- [ ] **Step 1:** J-docs.
- [ ] **Step 2:** J-code, after wave 1.
- [ ] **Step 3:** Run the checks.
- [ ] **Step 4:** List changed files.

### Task K: Bold text (wave 2)

**Files:** `MainActivity.kt`, `NativeBridge.kt`, `AndroidManifest.xml` (comment); `platform-android/src/{lib.rs, host.rs}`; `ui-core/src/{app.rs, element.rs, paint.rs}`; `ui-text/src/{shape.rs, layout.rs, atlas.rs, fonts_xml.rs, fallback.rs}`.

**What changes:**
- On API 31+, `fontWeightAdjustment` flows through `nativeConfig` → `Host::config` → `App::set_font_weight_adjustment` → `Tree` (relayout).
- The weight is `clamp(400 + adj, 1, 1000)`.
- Shaping sets `wght` when the face has that axis. Rasterising passes the variation, or `embolden` for static fallback fonts.
- The weight becomes part of `GlyphKey`.

**Tests:**
- a variable test font whose advances widen at 700;
- the atlas doesn't reuse 400-weight glyphs;
- the host forwards good values and rejects bad ones.

**Device check:** is `/system/fonts/Roboto-Regular.ttf` variable on Android 12+? Read its `fvar`.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement.
- [ ] **Step 3:** Run all checks and the debug build.
- [ ] **Step 4:** List changed files.

### Task L: Follow-ups (wave 2)

**Items:**
- **Bindings.** Move `bind_layout`, `bind_visual`, `bind_transform` and `bind_pass_through` onto `rebind`, so a later binding replaces the earlier one, as for semantics. Test: two bindings on one element; only the second runs.
- **Signals.** O-M34 and other `is_alive` guards switch to A's fallible accessors where that is cleaner.
- **T7c.** A field's handles and menu are clipped by the nearest clipping scroller: ui-core clips on-top children to that clip. Test: a field half-scrolled under a clip doesn't draw its handles over the neighbour.
- **Binding lifetime.** Document it and add a `debug_assert`: a semantics binding that captures signals from a shorter-lived scope than the element's.

- [ ] **Step 1:** Write the tests and see them fail.
- [ ] **Step 2:** Implement.
- [ ] **Step 3:** Run all checks.
- [ ] **Step 4:** List changed files.

---

## Not in this plan, and why

- **O-M26 (hover, mouse buttons, wheel):** desktop input, with its own spec when desktop starts.
- **T7e (teardrop caret handle):** needs a rotated-shape or path primitive in the renderer. That is a renderer feature for 2d-2's goldens or later, recorded in the backlog.
- **Localisation of "Show password", "Cut", "Copy" and similar:** needs a strings system. Planned in 2d-4, open-source preparation, which defines the framework's public API.
- **Splitting `platform-android` into a generic host and the Memento app:** needs O-I7's root-view seam (2.5) first.

---

## Execution notes

### F-M13: `imm.updateSelection` and an unchanged selection (Task H, 2026-11-12)

**Decision: keep as is. No code change.**

- **What happens.** After a keyboard edit, `App::report` queues `SelectionChanged` even when the selection and the composing range did not move (`ime.pending`). `MainActivity` passes it to `InputMethodManager.updateSelection`. That call sends nothing when all four values equal the last ones it sent: `if (mCursorSelStart != selStart || mCursorSelEnd != selEnd || mCursorCandStart != candidatesStart || mCursorCandEnd != candidatesEnd)` (AOSP `main`, `core/java/android/view/inputmethod/InputMethodManager.java`).
- **`EditText` gets the same.** `Editor.sendUpdateSelection` calls the same method after every batch, with the comment "InputMethodManager#updateSelection skips sending the message if none of the parameters have changed since the last time we called it". Keyboards are written against that, so they never wait for an update after an edit that moved nothing.
- **The baseline stays in step with ours.** `startInputInner` resets it to the new `EditorInfo`'s `initialSelStart`/`initialSelEnd` with no composing range (-1, -1). That is what `onCreateInputConnection` reports, after `OP_RESET` has ended any composition. `invalidateInput` (API 34) would take the baseline from `InputConnection.takeSnapshot`; we never call it, and our connection's `takeSnapshot` is the default `null`, which falls back to a restart.
- **What the extra request costs.** One `nativeTakeRequest` and one `updateSelection` that goes no further. Not worth a second copy of the dedupe in Rust.

### Dead keys: where a held accent goes (Task H, 2026-11-12)

The held accent shows as composing text. It ends in one of four ways:

- **It becomes a character:** the letter it combines with, the accent itself (Space, or the same dead key again), or the accent followed by the key when nothing combines.
- **It is taken out of the field:** Backspace, a touch Down, a back gesture, an accessibility action.
- **It stays as typed text and is no longer held:**
  - a touch Cancel, which also comes when the window loses the focus (the notification shade pulled down, another app on top);
  - a keyboard edit other than a commit or compose (a Backspace sent as `deleteSurroundingText`, a caret move), which then applies to the text as the keyboard saw it, accent included.
- **It is replaced:** a keyboard commit or compose replaces it, because it is the composition the keyboard was told of.

A keyboard that finishes the composition, or marks a composing region of its own (Gboard marks the word before the caret), leaves the accent held: the next letter still combines with it, and the keyboard's region comes back around the result. The accent counts as held only while the caret is just after it, the field keeps its length, and (outside a secret) the unit before the caret is the accent; app code that rewrites the field ends it.

### Dead keys are composed in Rust, not Kotlin (Task H, 2026-11-12)

Item F-M9 above says to handle `COMBINING_ACCENT` with `KeyCharacterMap.getDeadChar` in Kotlin. That is not how it was built. The dead-key state machine is in Rust (`ime.rs` `DeadKeys`, called from `Host::key`), because Kotlin has no unit-test setup and the rules (held accent, combine, replace, release) needed tests. Kotlin forwards the raw key, and `nativeKey` returns the bits Kotlin needs to know whether the key was handled.

### Dependencies: `unicode-normalization` and cargo-deny (2026-11-12)

The constraint "no new dependencies" held for external crates. `platform-android` now depends on `unicode-normalization`, which the workspace already used (it is in `Cargo.lock`), to compose a dead key's accent and letter to NFC. It is a workspace dependency, not a new external one. The one tool the plan allowed, cargo-deny 0.20.2, was approved by the maintainer and installed; its config is `mobile/deny.toml`.

### Design changes found during execution (2026-11-12)

- **The font worker's `notify` is unused.** The worker does not wake the UI thread when a font file has been read. `Host::frame` polls for finished reads while one is in flight, for at most 5 s of frame time since the last answer, so a read that hangs cannot keep frames coming forever.
- **CFF2 variable faces are refused for now.** A face with both `CFF2` and `fvar` is not loaded, and its text falls to the next font, because ttf-parser evaluates a CFF2 variation store for every such face and the load-time pre-pass in `font.rs` cannot check it. Android's system fonts are glyf or CFF1. The font-crate migration in the backlog allows these faces again.
- **Layout depth cap of 256.** `ui-layout` gives nodes deeper than 256 zero size (Task F). `App` reads `LayoutTree::take_depth_cuts` and raises a `LayoutTooDeep` warning (Task L).
- **Scenes are recycled through the render thread.** The backend keeps the last scene for redraws and clears the one before it as a spare. The render thread puts the spare into its inbox (`take_spare_scene`), and the UI thread builds the next frame in it, so scenes are no longer freed on the render thread and steady frames allocate nothing (Tasks G and L). The lock and trim path drops the spares, and a spare far larger than the last frame is dropped (final review M20, M21).
- **What a timer callback creates now has the same lifetime as what a handler call creates** (final review M5). `after(..)` runs its callback in a child scope of the registering scope. That child scope is disposed when the next timer of the same scope fires, or with the owner. So a tap handler that schedules work which creates signals or effects no longer piles up nodes for as long as the screen lives.
- **One rule for "secret"** (final review I2). `InputKind::holds_secret`: a field is secret if its kind or its buffer says so. The keyboard, the accessibility tree and the editor's text layout all use it. A revealed password over a plain buffer is never cached and never reaches the font worker.
