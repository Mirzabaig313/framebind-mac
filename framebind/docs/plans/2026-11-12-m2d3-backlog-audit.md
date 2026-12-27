# Milestone 2d-3 audit: framework-hardening backlog against HEAD dbc17ffd

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

Audited 2026-11-12, read-only, against `mobile/` at `dbc17ffd` (2d-1). Source: `mobile/docs/plans/2026-11-11-mobile-review-backlog.md`, section "Milestone 2d". Paths are relative to `mobile/crates/` unless stated. Sizes: S = under half a day, M = about a day, L = several days.

## Tally (sub-points counted separately)

| Status | Count | Items |
| --- | --- | --- |
| FIXED | 4 | O-I11; T5 "Up/Down always handled"; T5 "spurious HideKeyboard"; O-M36 (Task I, updated during execution, see its row) |
| PARTLY | 3 | T5 tests; T4 "second `editable()`"; O-M40 (`docs/` is no longer empty) |
| OPEN | 64 | everything else (3 of them blocked or best deferred: O-M26, T7 rotated caret handle, localisation; plus the platform-android split, which waits for O-I7 in 2.5) |

This audit is a snapshot of `dbc17ffd`. The tally above is the only part brought forward, for O-M36; the other rows still show their status at `dbc17ffd`. What 2d-3 closed is recorded in the backlog, which is the source of truth.

Outside the 2d list, 2d-1 also closed **F-M11** (re-mask a shown password on focus loss and background; `ui-widgets/src/field.rs`, via `Env::press`, `Env::focus`, `Env::foreground`).

2d-1 touched none of ui-text (beyond a doc link in `fallback.rs` and additions to `edit.rs`), ui-layout or ui-render.

---

## Framework model

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| O-I11 | **FIXED** (dbc17ffd) | `ui-core/src/app.rs` `focused_input`, `keyboard_input`, `sync_input` | `Env::focus` is any element; the keyboard target is derived (focused element with a live text input). Roles, labels, value length, `swipe_row` action buttons (`BuildCx::a11y_action`) and `virtual_list` `set_size` all in place. | — |
| O-I9 | OPEN | `ui-core/src/view.rs` `owned()` (used by every `on_*` handler and `a11y_action`); `anim.rs` `ticker` (runs `f` in the owner scope) | `owned` runs each call in the registration scope, so what a handler makes accumulates there. Run each call in a fresh child scope and dispose the previous one before the next call (keep timers working: `after` already gets its own scope per timer, which predates 2d-1). Same for ticker calls. Test: a handler that creates a signal per call does not grow `live_count`. | M |
| O-I8 | OPEN | `ui-widgets/src/nav.rs` `Stack::push`, `Stack::pop`, `Stack::back` | push/pop set `gesture = None`, then `Progress` re-creates it with `get_or_insert(BackEdge::Left)` and `Invoked` pops the new top. Add an `interrupted` flag; ignore Progress/Cancelled/Invoked until the next Started. Tests for push and pop mid-gesture. | S–M |
| O-I10 | OPEN | `ui-text/src/fallback.rs` `FontCollection::itemise`, `font_for`, `first_covering`, `Slot::fits`; `wrap.rs` `layout`; `ui-core/src/element.rs` (layouts cached by width only, cleared on any content change) | Try the previous cluster's font first; parse slot language hints once at build; cache shaped paragraphs (key: text hash, style, width) so an edit reshapes one paragraph; 100k-character Japanese scale test plus a one-character edit. | L |

## ui-core

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| O-M20 | OPEN | `ui-core/src/reactive/runtime.rs` `Graph::unsubscribe`, `Graph::remove_tree` (`subscribers.retain`, `sources.retain`), scope drop (`owner.owned.retain`) | Each removal is a linear `retain`, so mass dispose is quadratic. Use index-tracked edges (store back-index, `swap_remove`) or a set; test with ~10k subscribers. | M |
| O-M21 | OPEN | `ui-core/src/gesture/arena.rs` `Arena::handle` (`PointerPhase::Cancel => self.end(..)`); `input.rs` documents "ends the gesture whatever its id" | Decide: honour the id (end only a matching gesture) except for the app-level `PointerEvent::cancel`, which keeps ending everything. Test. | S |
| O-M22 | OPEN | `ui-core/src/reactive/runtime.rs` `Runtime::enter` (panics `OTHER_RUNTIME`), test `entering_a_second_runtime_panics` | Make `CURRENT` a stack: entering another runtime pushes, leaving pops; every handle checks it belongs to the current runtime. Needed for desktop multi-window. | M |
| O-M23 | OPEN | `ui-core/src/anim.rs` `Clock::step` (`last_step_ns` is `None` after idle, so dt = 0), `animate`/`Anim::retarget` | When an animation starts while the clock is idle, set `last_step_ns` from `dispatch_ns` (as `Ticker::start` already does), so the first frame moves. Test. | S |
| O-M24 | OPEN | `ui-core/src/view.rs` `BuildCx::dyn_children` (bare `effect` in the caller's scope), `keyed_children` (`create_scope(None)` under the caller) | Create the effect / rows scope via `in_scope_of(parent, ..)` so they live and die with `parent`. Test: caller scope shorter than parent. | S |
| O-M25 | OPEN | `ui-core/src/reactive/signal.rs`, `memo.rs` (`get`, `with`, `set`, `update` panic when disposed; only `is_alive` exists) | Add `try_get`, `try_with`, `try_set`, `try_update` (return `Option`/`Result`). | S |
| O-M26 | OPEN (desktop; defer) | `ui-core/src/input.rs` (`PointerKind::Mouse/Pen` exist, but no hover phase, buttons or wheel), `gesture/arena.rs`, `app.rs` `pointer` | Hover phase + enter/leave, button mask, wheel/scroll event and routing to scrollers. Android hover now goes only to the accessibility adapter (`platform-android/src/host.rs` `a11y_hover`). | L |
| T3a | OPEN | `ui-core/src/app.rs` `App::call_both` | If the second handler panics, its panic propagates and the first is lost. Wrap the second too; re-raise the first. | S |
| T3b | OPEN | `ui-core/src/gesture/recognizers.rs` `beyond` (`> slop`), used by `arena.rs` `down` with `DOUBLE_TAP_SLOP_DP` | Android uses `distance² < slop²`, so exactly 100 dp is not a double tap. Use `>=` for the double-tap check only (keep touch slop as is) and test the boundary. | S |
| T3c | OPEN | `ui-core/src/app.rs` `local()` (falls back to `(0,0)` origin), `local_at_down`, `local_now` | Make the no-origin case explicit (skip the call, or `debug_assert`/log) instead of silently passing absolute coordinates. | S |
| T3d | OPEN | `ui-core/src/tests.rs` (`long_press_at_reports_local_position` always pairs it with `on_long_press`; `overlapping`/`on_top_*` tests) | Tests: `on_long_press_at` alone; nested on-top (on-top inside on-top) order; toggling `set_on_top` after the first frame (it is a one-shot setter on the tree). | S |
| T3e | OPEN | `ui-core/src/app.rs` `painted_origin` (linear `hits.iter().rev().find`) called by `local_now` on every pan/drag Move; `down_origin` is a linear scan too | Cache the gesture element's origin at Down / after each paint, or a `HashMap<ElementId, origin>` built once per paint (2d-1 did this for `scroll_stops`/`focus_order`). | S |
| T5a | OPEN | `ui-core/src/app.rs` `App::line_key`, `run_key`; `text_input.rs` `ImeState::goal` | Goal is kept while caret byte and revision match, so Down, Left, Right keeps it. Clear `goal` on every non-`Line` key command and on any non-keyboard selection change. Test. | S |
| T5b | **FIXED** (dbc17ffd) | `ui-core/src/app.rs` `leaves_field`, `move_focus` | Up/Down leave a one-line field (a multiline one from its first/last line). | — |
| T5c | OPEN | `ui-core/src/text_input/tests.rs`, the hardware-key test (`.all(\|r\| matches!(r, SelectionChanged(_)))` after Char/Delete/Backspace) | `.all` passes on an empty outbox. Assert non-empty, or the exact list. | S |
| T5d | PARTLY | `ui-core/src/a11y.rs` `focus_action_focuses_a_button_and_a_field` and `ui-widgets/src/tests.rs` (both assert `ShowKeyboard`) | `show_keyboard` is now covered. Still untested: a panicking `on_menu` (handler restored, flush runs) and replacing a field's `text_input` (restart while focused, old config dropped). | S |
| T5e | **FIXED** (dbc17ffd) | `ui-core/src/app.rs` `sync_input` | `HideKeyboard` only when `ime.focused` was `Some`; the 2c version sent it whenever focus was on a non-input element. | — |
| T7 (ui-core) | OPEN | `ui-core/src/gesture/arena.rs` `Arena::active` (`Phase::Dragging(e)` → true), `app.rs` `gesture_active`, `wants_frame` | A resting finger after a long press keeps frames coming. Want frames only while a Move arrived since the last frame (or a press is still delayed). | S |

## ui-text and ui-layout

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| O-M27 | OPEN | `ui-text/src/fallback.rs` `Coverage::of` (`sub.codepoints` iterates whole format 12/13 groups; the `< CODE_SPACE` check is inside the callback); `colr/glyph.rs` `draw`, `painted_bounds` (via ttf-parser `paint_color_glyph`) | cmap: read 12/13 groups ourselves and clamp to `CODE_SPACE` (S). COLR: a paint-visit budget that degrades the glyph; callbacks cannot abort ttf-parser's walk, so it needs our own walker or a vendored patch (M–L). | M |
| O-M28 | OPEN | `ui-text/src/layout.rs` `rasterise`, `TextPainter::entry` | Size guard and "doesn't fit" negative cache exist only for colour glyphs. Cap grey glyph size; extend the negative cache to grey, keyed on atlas generation. | S |
| O-M29 | OPEN | `ui-text/src/fallback.rs` `font_for` → `first_covering` → `read` | First uncovered char reads every remaining fallback file on the UI thread (once per process). Build coverage off-thread or cache it; draw with primary/.notdef meanwhile and relayout when ready. Also touches `platform-android/src/system_fonts.rs` and the host's relayout trigger. | M |
| O-M30 | OPEN | `ui-layout/src/flex.rs` `layout_node`, `layout_children`, `intrinsic`, `intrinsic_uncached` (recursive, no depth cap), `resolve_lengths` (up to n+1 passes, each with full sums and a new Vec) | Depth cap (deeper nodes get zero size plus a warning); cap and make `resolve_lengths` incremental. | S–M |
| T1a | OPEN | `ui-text/src/wrap.rs` `TextLayout::offset_at` | x = +inf: every distance is inf and never beats the start, so it returns the line start. Map ±inf to the line's ends. | S |
| T1b | OPEN | same | Line height 0 is accepted; `offset_at` then always picks line 0. Floor the line height or pick the nearest line by baseline. | S |
| T1c | OPEN | same (soft-wrap check) | Compute the row index once instead of re-indexing and re-slicing lines. | S |
| T1d | OPEN | `wrap.rs` tests | Tests: caret rounding inside a grapheme at layout level; `selection_rects` over a soft wrap (current test uses hard breaks). | S |
| T2 | OPEN | `ui-text/src/edit.rs` `floor_grapheme`, `prev_grapheme`, `next_grapheme`, `to_masked`, `from_masked`, `fit` | All scan from text start. Use `GraphemeCursor` from the byte position; cache grapheme count per revision for masking. Profile first, as the backlog says. | S–M |

## ui-render

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| O-M15 | OPEN | `ui-render/src/vulkan/frame.rs` `note_suboptimal`, called from `acquire` and from present in `vulkan/mod.rs` `draw_scene` | One capability query per frame, or remember "suboptimal but fine" per swapchain until the next recreate. | S |
| O-M16 | OPEN | `instances.rs` `Scene::instances` (4 new Vecs/frame), `scene.rs` `Scene::batches` (2 new Vecs/frame), `vulkan/frame.rs` `write_instances`, `vulkan/mod.rs` `Backend::draw` (`self.last = Some(..)` drops the old Scene on the render thread) | Write instances straight into the mapped ring or reused buffers; reuse the batch Vec; return old Scenes to the UI thread through `platform-android/src/render_thread.rs`. | M |
| O-M17 | OPEN | `vulkan/mod.rs` `VulkanBackend::redraw` (always `recreate = true`) | Recreate only when the surface extent differs from the swapchain's or a recreate is pending. | S |
| O-M18 | OPEN | `vulkan/mod.rs` `VulkanBackend::warn` (seen set never cleared) | Rate-limit (count plus last frame reported) or clear on recreate / every N s; report counts through `take_warnings`. | S |
| O-M19 | OPEN | `vulkan/mod.rs` `draw_scene`, `vulkan/frame.rs` `acquire`, `record` | Extract the fence/acquire/present result handling into a pure state machine and test it: fence timeout, acquire OUT_OF_DATE retried once, suboptimal, present OUT_OF_DATE, skipped frames keeping pending uploads. Pairs with O-I2 (2.5). | M |

## Widgets: text-editing follow-ups from 2c

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| T7a tap outside hides menu | OPEN, now unblocked | `ui-widgets/src/field.rs` `TextField::build` | 2d-1 added `Env::press` + `BuildCx::within`, the hook this waited for (used today only for re-masking). Add an effect: a press outside the field (and its handles/menu) puts `touch.menu` to false. Test. | S |
| T7b clamp menu right edge | OPEN | `ui-widgets/src/field_menu.rs` `selection_menu` (`place` memo clamps only the left) | Window width via `EditGeometry` (written in `ui-core/src/editable.rs` `paint`) or an `Env::window` signal; clamp right. | S–M |
| T7c clip handles/menu by ancestor scroll view | OPEN | on-top children of the field; on-top painting ignores ancestor clips (`ui-core/src/app.rs`/`paint.rs`) | Either ui-core clips on-top children to the nearest scroller's clip, or `EditGeometry` carries the visible clip rect and handles/menu hide outside it. | M |
| T7d one-frame flash at old geometry | OPEN | `field_menu.rs` `handle`, `selection_menu`; `ui-core/src/editable.rs` `EditGeometry` | Stamp `EditGeometry` with the revision and selection it was painted for; hide handles/menu until they match. | S–M |
| T7e caret handle is a circle | OPEN, defer | `field_menu.rs` `Which::radii` | Needs rotated quads or a path primitive in ui-render (scene, instances, shaders, pipelines) and `Visual`. | L |
| T6a refused reveal never retried | OPEN | `ui-widgets/src/scroll.rs` `Scroll::reveal` (false while Dragging); `ui-core/src/view.rs` `on_reveal` (handler returns `()`), `app.rs` `reveal_focus` / `RevealState` | Either the reveal handler returns accepted/refused and ui-core keeps it pending, or the scroll view re-asks when the drag ends (scroll-side only, no ui-core change). | S–M |
| T6b test never exercises drag guard | OPEN | `ui-widgets/src/tests.rs` `reveal_does_not_fight_user_scroll` | Commit text while the finger is down and assert the offset holds. | S |
| T6c `on_change` inside `buffer.with` | OPEN | `field.rs` (`untrack(\|\| read(buffer, \|b\| f(b.text())))`) | Call `f` outside the borrow (copy the text, wiping the copy for a secret buffer). | S |
| T6d multiline heights restate line height | OPEN | `field.rs` `bind_layout(viewport)` (`size * line_height * font_scale`) | Take the line height from ui-text's measured layout (a line height in `EditGeometry`, or a ui-text metrics query). | S |
| T6e eye: fixed text, no press feedback | OPEN | `field.rs` eye button (`"Hide"`/`"Show"`, `bind_visual` radii + ring only) | Add a `pressed` signal and the surface-pressed background, as `button.rs` does. Text waits for localisation. | S |
| T6f CRLF becomes two spaces | OPEN | `field.rs` `strip_newlines` | Collapse `\r\n` to one space and remap selection/composing offsets. | S |
| T6/T7 localisation | OPEN, blocked | `field.rs` ("Show", "Hide", "Show password"), `field_menu.rs` `label` (Cut, Copy, Paste, Select all) | Needs a strings mechanism (locale in `Env` plus a table, or an app-provided callback). Fold into open-source prep or 2.5. | M |
| T4a `selection_rects` twice per paint | OPEN | `ui-core/src/editable.rs` `paint` | Compute once, reuse for fill and bounds. | S |
| T4b underline-after-glyphs order not asserted | OPEN | `ui-core/src/editable/tests.rs` | Assert batch order in `scene.batches()`. | S |
| T4c second `editable()` not guarded | PARTLY | `ui-core/src/editable.rs` `editable` (bare `effect`s), `element.rs` `Tree::make_editable` | Done: `make_editable` keeps the `secret` flag. Left: the first editor's content and marks effects stay alive and race the second. Use 2d-1's `rebind` pattern (an `editable_binding: Option<Scope>` on the element). | S |
| T4d same-text new buffer leaves painted revision stale | OPEN | `ui-core/src/element.rs` `set_edit_content` (early return when content equal) | When only the revision changes, update `painted.revision` or mark for repaint. | S |
| T4e `to_masked` up to 5x per selection change | OPEN | `editable.rs` marks effect (`at()` for start, end, focus, composing start/end) | One sorted pass mapping all offsets (maybe an `EditBuffer` batch mapper in `ui-text/src/edit.rs`). | S |
| T4f `WIPES` thread-local touched in Drop | OPEN | `ui-core/src/element.rs` `wipe()` under `cfg(test)`, called from `Drop for TextContent` | Use `WIPES.try_with`. | S |
| F-M5 selection shown in unfocused field | OPEN | `field.rs` `EditColors` closure (`selection` alpha independent of `focused`) | Transparent selection when unfocused; test. | S |
| F-M7 paste first item only, silent refusal | OPEN | `android/.../Clipboard.kt` `text()` (`getItemAt(0).text`); `MainActivity.kt` `REQUEST_PASTE` ignores `nativePaste` false; `platform-android/src/host.rs` `Host::paste` (512 Ki limit) | `coerceToText(context)`; a Toast or haptic on refusal. Kotlin only. | S |
| F-M8 Email has no Enter action | OPEN | `ui-gallery/src/fields.rs` `account_card` | `.action(EnterAction::Next, ..)` focusing the password; test. | S |
| F-M9 dead keys dropped | OPEN | `platform-android/src/ime.rs` `key()` (returns None for negative `unicode_char`); Kotlin `MainActivity.kt` / `RustInputConnection.kt` | Handle `COMBINING_ACCENT` in Kotlin with `KeyCharacterMap.getDeadChar`, or forward the dead key and compose in Rust; tests in ime.rs. | M |
| F-M13 `imm.updateSelection` drops unchanged selection | OPEN (confirm only) | `ui-core/src/app.rs` `App::report` (sends `SelectionChanged` when `ime.pending`); `MainActivity.kt` | Confirm against AOSP `InputMethodManager.updateSelection` / EditText behaviour, record the decision. No code expected. | S |
| T9a gallery test accepts two layouts | OPEN | `ui-gallery/src/tests.rs` `fields_page_types_through_the_app` (`boxes.len() == 3 \|\| ..`) | Pin window size and font so one layout is asserted. | S |
| T9b echo line scrolls away while typing in Note | OPEN | `ui-gallery/src/fields.rs` `account_card` / `note_card` | Echo next to Note, or move the echo line below Note. | S |

## Widgets: general

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| O-M31 | OPEN | `ui-widgets/src/scroll.rs` `Scroll::set_sizes` (clamps only Idle/Flinging); `list.rs` `visible_range` | While Dragging, recompute `from`/`caught` against the new max so the rubber band still shows rows; test shrinking mid-drag. | S–M |
| O-M32 | OPEN | `ui-widgets/src/list.rs` `VirtualList::build` (`len().min(max_rows)`) | `debug_assert!` or a one-time warning when rows are cut. | S |
| O-M33 | OPEN | `ui-widgets/src/nav.rs` `Stack::looks` (`blocking: top != Some(i)`) | Block the top screen for the first 150 ms (or below a progress threshold); update the `navigator` doc; test. | S |
| O-M34 | OPEN | `ui-widgets/src/scroll.rs` `ScrollView::build` (`s.get_untracked()`, `s.get()`), `Shared::write` (`signal.set`) | Guard with `is_alive` (or O-M25's fallible accessors); test disposing the offset signal first. | S |
| O-M35 | OPEN | `ui-widgets/src/nav.rs` `Stack::step` (holds the shift while `gesture` is Some) | Clear the gesture on timeout, next pointer Down, or background; test. | S |
| O-M36 | **FIXED** (Task I; row updated 2026-11-12, during execution, after the audit against `dbc17ffd`) | `ui-widgets/src/text.rs` `Text::color_rgba`, `containers.rs` `Flex::background_rgba` ("for the gallery's swatches only") | Both methods removed, with the `Fill` type they needed. No swatches existed in the gallery, so nothing was rebuilt. | — |

## Open-source preparation

| ID | Status | Current file:function | What a fix needs | Size |
| --- | --- | --- | --- | --- |
| O-M42 | OPEN | `mobile/Cargo.lock` (184 packages; `unicode-linebreak` still 0.1.5); no crate has a `license` field; no `cargo-deny`/`cargo-about` config or tool installed | Licence and maintenance review of every locked package (a `deny.toml` with an allow-list, run once); add `license = "MIT OR Apache-2.0"` to the ui-* manifests; decide on `unicode-linebreak` (alternative: `icu_segmenter`). Adding a tool to CI needs the maintainer's approval. | M |
| O-M40 | PARTLY | `mobile/README.md` line 1 still "Milestone 2b"; `scripts/measure.sh` still not adapted (README says so); `mobile/screenhsots/` still misspelt and empty; `mobile/docs/` now populated (8e081b83) | Update README; adapt `measure.sh` (long-press with `adb shell input swipe x y x y 3000`); delete or rename the screenshots folder (2d-2 goldens may want it). | S |
| Memento-specific text | OPEN | Test strings: `ui-text/src/fallback.rs` (itemise test), `shape.rs` `shapes_memento_to_seven_advancing_glyphs`, `layout.rs` tests, `wrap.rs` tests, `ui-core/src/tests.rs`; sample: `ui-gallery/src/scripts.rs` `mixed_card`. **New since the backlog:** `ui-core/src/a11y.rs` `const TOOLKIT: &str = "memento-ui"` (and its test). Android font file names (`NotoSansCJK-Regular.ttc`, `Roboto-Regular.ttf`) in `fallback.rs` tests. | Neutral test strings; a framework toolkit name (or one the app sets); move Android font-name fixtures behind test data. | S |
| platform-android split | OPEN, waits for O-I7 | `platform-android/src/host.rs` (`ui_gallery::gallery()` hard-wired, `Gallery` field), `lib.rs` (26 `Java_me_mementosite_app_NativeBridge_*` symbols), `Cargo.toml` (depends on ui-gallery) | Needs O-I7's root-view seam (`Host::new` takes the app builder) first; then a generic host crate plus the Memento app crate, JNI class name configurable. Belongs with 2.5 / 2d-4, not 2d-3. | L |

---

## New items

### 1. Content capture (Android 11+)

- **Our text and virtual nodes do not reach content capture today.** `View.onProvideContentCaptureStructure`'s default fills only the view's own id, bounds, visibility and autofill fields; it never reads the `AccessibilityNodeProvider`. A view with virtual children must report them itself (`ContentCaptureSession.newVirtualViewStructure`, `notifyViewAppeared`, `notifyViewTextChanged`); `UiSurfaceView` never does. So a service sees one `SurfaceView` node: class and bounds, no text.
- **Other paths:** Assist (`onProvideVirtualStructure`) reads the provider by default; 2d-1 (M-1) already overrides it to do nothing. Autofill's `onProvideAutofillVirtualStructure` reads it only in compatibility mode (listed browser packages); ours isn't listed, but nothing blocks it.
- **FLAG_SECURE does turn content capture down:** `ContentCaptureContext.FLAG_DISABLED_BY_FLAG_SECURE` ("the service will just receive activity-level events"). `MainActivity.onCreate` sets it in release builds. `--allow-screenshots` builds rely on the default behaviour only.
- **Fix (S, Kotlin and spec only):** in `UiSurfaceView.init` (API 30+) `setImportantForContentCapture(IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS)`; override `onProvideAutofillVirtualStructure` to do nothing; optionally `ContentCaptureManager.setContentCaptureEnabled(false)` in `MainActivity.onCreate`; record beside Assist in spec §7.3. Verify on device with `adb shell dumpsys content_capture`.
- **Files:** `mobile/android/app/src/main/java/me/mementosite/app/UiSurfaceView.kt`, `MainActivity.kt`, `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §7.3.

### 2. Bold text (`fontWeightAdjustment`)

- **Today:** the manifest lists `fontWeightAdjustment` in `configChanges` (comment says not applied). `MainActivity.applyConfig` → `NativeBridge.nativeConfig(host, density, fontScale, dark)`: no weight. Rust: `platform-android/src/lib.rs` `nativeConfig` → `host.rs` `Host::config` → `ui-core/src/app.rs` `App::set_font_scale` → `element.rs` `Tree::set_font_scale` (`text_size_changed()`, sets `Env::font_scale`). No weight anywhere.
- **ui-text has no weight:** `TextStyle` (`wrap.rs`) and `TypeStyle` (`ui-widgets/src/theme.rs`) carry size and line height only; `shape.rs` `shape_run` passes no variations (rustybuzz 0.20.1 has `Face::set_variations`); `layout.rs` `rasterise` builds the swash scaler without `.variations(..)` (swash 0.2.10 also has `Render::embolden`); `atlas.rs` `GlyphKey` has no weight; `fonts_xml.rs` reads `weight=` but skips `<axis>`; `fallback.rs` `regular()` picks the face nearest 400.
- **Call path a fix needs:**
  1. `MainActivity.kt` `applyConfig`: pass `config.fontWeightAdjustment` on API 31+ (`FONT_WEIGHT_ADJUSTMENT_UNDEFINED` → 0; 0 below 31). `NativeBridge.kt`: new parameter.
  2. `platform-android/src/lib.rs` `nativeConfig`, `host.rs` `Host::config`: validate, clamp, store like `font_scale`; extend `config_change_relayouts`.
  3. `ui-core/src/app.rs` `App::set_font_weight_adjustment` (optional `Env` signal); `element.rs` `Tree` stores it and calls `text_size_changed()`; `paint.rs` hands it to the `TextPainter`.
  4. `ui-text`: `TextPainter::set_weight` (`layout.rs`), weight = `clamp(400 + adj, 1, 1000)` as Android; `shape_run` sets `wght` when the face has the axis (advances change); `rasterise` passes variations, or `embolden` for static fallback fonts; weight in `GlyphKey` and the unpackable map; optionally `fonts_xml.rs` reads `wght` axes and `regular()` takes a target weight.
  5. Tests: a variable test font whose advances widen at 700; atlas does not reuse 400-weight glyphs; host forwards and rejects bad values.
- Not confirmed on device: whether `/system/fonts/Roboto-Regular.ttf` is the variable Roboto on Android 12+ (check its `fvar` with ttf-parser `variation_axes`). Noto fallbacks are mostly static, so they need `embolden` or a heavier face.
- **Size M–L.** Files: `MainActivity.kt`, `NativeBridge.kt`, `AndroidManifest.xml` (comment), `platform-android/src/{lib.rs,host.rs}`, `ui-core/src/{app.rs,element.rs,paint.rs}`, `ui-text/src/{shape.rs,layout.rs,atlas.rs,fonts_xml.rs,fallback.rs}`, maybe `wrap.rs`, `ui-widgets/src/theme.rs`.

### 3. Racing semantics and scroll-position bindings

- **Semantics and scroll position: no race left.** `BuildCx::semantics` and `BuildCx::scroll_position` (`ui-core/src/view.rs`) both go through `rebind`, which keeps the binding's scope on the element (`semantics_binding`, `scroll_position_binding`) and disposes the earlier one. `Tree::set_semantics` / `set_scroll_position` have no other callers. Every widget (`button.rs`, `field.rs`, `field_menu.rs`, `text.rs`, `scroll.rs`, `list.rs`, `nav.rs`, `swipe.rs`, `containers.rs`) and gallery call goes through these two. `on_activate`, `on_context_key`, `on_scroll_page`, `on_reveal` swap their handler; `a11y_action` labels are one effect per action index; `text_input` replaces its config (weak ref). None race.
- **Same class of race, still open elsewhere:**
  - `editable()` (`ui-core/src/editable.rs`): a second call leaves the first editor's content and marks effects alive: this is T4c. Fix with `rebind` and an `editable_binding` slot.
  - `bind_layout`, `bind_visual`, `bind_transform`, `bind_pass_through` (`view.rs`) still keep every binding alive; their docs say "a later binding overwrites the earlier one whenever it runs", so the last to re-run wins. Not semantics, but the same hazard 2d-1 fixed for semantics. Optional: move them to `rebind` for consistency (S, touches `view.rs` and `element.rs`).
- **Lifetime hazard worth one test:** `rebind` runs the binding in a scope under the *element's* scope. A caller that binds semantics from a shorter-lived scope (for example inside a `dyn_children` run) and captures that scope's signals would read a disposed signal after the run is rebuilt (panic). No current caller does this; document it or add a debug assertion.

---

## Candidate task clusters

Clusters are grouped by the files they edit. Within a cluster, tasks run one after another.

| Cluster | Items | Files | Size |
| --- | --- | --- | --- |
| **A. ui-core reactive and scopes** | O-M20, O-M22, O-M25, O-I9, O-M24, O-M23 | `ui-core/src/reactive/{runtime,scope,signal,memo}.rs`, `view.rs` (`owned`, `dyn_children`, `keyed_children`), `anim.rs`, `anim/tests.rs` | L |
| **B. ui-core input and gestures** | O-M21, T3a–e, T5a, T5c, T5d, T7 (Dragging frames) | `ui-core/src/gesture/{arena,recognizers}.rs`, `gesture/tests.rs`, `app.rs` (pointer dispatch, `call_both`, `local*`, `line_key`/`run_key`, `wants_frame`), `input.rs`, `text_input/tests.rs`, `ui-core/src/tests.rs` | M |
| **C. Editor and field widget** | T4a–f, T7a, T7b, T7d, T6c–f, F-M5 | `ui-core/src/{editable.rs,editable/tests.rs,element.rs}` (editor parts), `ui-widgets/src/{field.rs,field_menu.rs,tests.rs}` | M–L |
| **D. Scroll, list and navigation widgets** | O-I8, O-M33, O-M35, O-M31, O-M32, O-M34, T6a (scroll side: re-ask on drag end), T6b | `ui-widgets/src/{nav.rs,nav/tests.rs,scroll.rs,scroll/tests.rs,list.rs,list/tests.rs}` | M |
| **E. ui-text** | O-I10, O-M27, O-M28, O-M29, T1a–d, T2 | `ui-text/src/{fallback.rs,wrap.rs,layout.rs,edit.rs,colr/*}`, `platform-android/src/system_fonts.rs` (O-M29) | L |
| **F. ui-layout** | O-M30 | `ui-layout/src/{flex.rs,tests.rs}` | S–M |
| **G. ui-render** | O-M15–19 | `ui-render/src/{instances.rs,scene.rs,vulkan/*}`, `platform-android/src/render_thread.rs` (O-M16, O-M18) | M–L |
| **H. Android shell (Kotlin and IME)** | F-M7, F-M9, F-M13, content capture (new 1) | `android/.../{Clipboard,MainActivity,RustInputConnection,UiSurfaceView}.kt`, `platform-android/src/ime.rs`, spec §7.3 | M |
| **I. Gallery and gallery-only API** | F-M8, T9a, T9b, O-M36 | `ui-gallery/src/{fields.rs,tests.rs}`, `ui-widgets/src/{text.rs,containers.rs}` | S |
| **J. Open-source housekeeping** | O-M40, O-M42, toolkit name, neutral test strings | `mobile/README.md`, `scripts/measure.sh`, `screenhsots/`, every `Cargo.toml` (licence fields), `ui-core/src/a11y.rs` (`TOOLKIT`), test strings in `ui-text`/`ui-core` tests | S–M |
| **K. Bold text (new 2)** | `fontWeightAdjustment` | Kotlin, `platform-android/src/{lib,host}.rs`, `ui-core/src/{app,element,paint}.rs`, `ui-text/src/{shape,layout,atlas,fonts_xml,fallback}.rs` | M–L |

**Deferred (not 2d-3):** O-M26 (desktop input), T7e (needs rotated shapes in ui-render), T7c (on-top clip; touches `app.rs`/`paint.rs`, so after B if kept), localisation (needs a strings system), platform-android split (needs O-I7, 2.5).

### What can run in parallel

**Wave 1, all in parallel (no shared files):** A, B, C, D, E, F, G, H, I, and the docs/scripts part of J (README, `measure.sh`, screenshots folder, licence review).

To keep wave 1 conflict-free:
- **A and B both live in ui-core.** A keeps to `reactive/*`, `anim.rs` and the `owned`/children parts of `view.rs`. B keeps to `gesture/*`, `input.rs` and `app.rs`. Tests stay in each cluster's own test files: A in `reactive/*` and `anim/tests.rs`; B in `gesture/tests.rs`, `text_input/tests.rs` and `ui-core/src/tests.rs`.
- **C must not touch `app.rs` or `view.rs`.** T7b takes the window width through `EditGeometry` (written in `editable::paint`), not a new `Env` field. C's ui-widgets tests go in `ui-widgets/src/tests.rs`; D's go in the `scroll/`, `list/` and `nav/` test files.
- **D's T6a is scroll-side only:** re-ask on drag end, with no ui-core reveal change. O-M34 uses `is_alive` now, so it doesn't wait for A's O-M25.
- **G and H both reach platform-android, but in different files:** G edits `render_thread.rs`, H edits `ime.rs` and the Kotlin.
- **E edits `platform-android/src/system_fonts.rs` for O-M29.** No other wave-1 cluster touches that file.
- **No dependency changes in wave 1.** J's licence fields edit the `Cargo.toml` files, so no other cluster adds a dependency (which would also change `Cargo.lock`) during wave 1.

**Wave 2, after wave 1:**
- **K (bold text)** after E (it shares `fallback.rs`, `layout.rs` and `wrap.rs`), H (`MainActivity.kt`) and B (`app.rs`).
- **The code part of J** after E and B: neutral test strings in ui-text and ui-core tests, and the `TOOLKIT` name in `a11y.rs`.
- **Optional follow-ups after A and C:**
  - move `bind_layout`, `bind_visual`, `bind_transform` and `bind_pass_through` onto `rebind` (`view.rs`, `element.rs`);
  - switch O-M34 to the fallible accessors.
- **T6a ui-core variant**, only if the scroll-side fix proves insufficient: the reveal handler returns whether it was accepted (`view.rs`, `app.rs`). Runs after A and B.
- **T7c** after B, if it is kept in 2d-3.
