# Milestone 2c: text editing and the keyboard (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** People can type into our own fields on the phone.
- `TextField` (one line or several) and `SecretField` take Latin, CJK and emoji from any Android keyboard, with its composition and autocorrect.
- Fields show a caret and selection, with handles, and a Cut / Copy / Paste / Select all menu.
- A secret is masked until revealed, the keyboard is asked not to learn it, and a copied secret leaves the clipboard after 60 s.
- The gallery gets a Fields page that proves all of this on the phone.

**Architecture:**
- **Rust owns the text.** Each field's state is one `EditBuffer` (text, selection and composing range) in `ui-text`, with no platform code, so desktop and iOS can reuse it later.
- **The Kotlin shell is a thin `InputConnection`.** Every keyboard call goes 1:1 over JNI into Rust, which applies it and answers queries. There is no second copy of the text in a Java `Editable` to keep in sync, and a secret never sits in a long-lived Java object.
- **Offsets at the keyboard boundary are UTF-16**, which is what Android, macOS (`NSTextInputClient`) and Windows (TSF) all use. Inside Rust they are UTF-8 byte offsets on grapheme boundaries.
- **`ui-core` gains:**
  - an editable text element: caret, selection and composition painted from the buffer, hit testing from the element's own layout;
  - pointer positions for taps, long presses and pans;
  - focus;
  - a platform-request outbox (show/hide keyboard, selection changed, clipboard);
  - "reveal": a scroll view keeps the caret visible above the keyboard.
- **`ui-widgets` builds the fields:** box, placeholder, horizontal scroll for one line, handles, the menu and the reveal button.
- The design choice (Rust-owned text over a Kotlin `Editable` mirror as Flutter does) was made for this plan on 2026-11-11.
  - Its cost: we must match `BaseInputConnection`'s semantics ourselves.
  - So Task 2 pins those semantics with tests taken from AOSP's behaviour.

**Tech Stack:**
- Rust 1.99 workspace `mobile/` (ui-text, ui-core, ui-widgets, ui-gallery, platform-android), plus the AGP 9.5.1 Kotlin shell.
- `jni =0.22.4` as now.
- `unicode-segmentation =1.13.3` (already used by ui-text) for graphemes and words.
- `zeroize =1.9.1` (already in the workspace) becomes a dependency of `ui-text`, for secret buffers only. Measure its size in Task 9.

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md`:
- §3 (the dependency rule, and the editing model belonging to `ui-text`);
- §5 "Text input" and "Desktop input from day one";
- §6.1 (malformed UTF-16 must never silently change a password);
- §7.2 (clipboard: `EXTRA_IS_SENSITIVE`, cleared after a timeout; every JNI value validated in Rust);
- §7.3 (malicious keyboard);
- §9 row 2c.

The website's `SECRET_CLIPBOARD_CLEAR_MS = 60_000` (`website/src/shared/lib/clipboard/secret-clipboard.ts`) sets the clear time.

## Global Constraints

### Crates and dependencies

- The dependency rule (spec §3): `ui-*` crates never mention Android, JNI or Memento. Android constants (`InputType`, `EditorInfo` flags, key codes) live in `platform-android` and Kotlin only.
- No new crates. `zeroize` is added to `ui-text` from `[workspace.dependencies]`.
- `#![forbid(unsafe_code)]` stays in every `ui-*` crate.

### Text and offsets

- **Inside Rust,** offsets are UTF-8 byte offsets, and a caret or selection end always sits on a grapheme boundary (`unicode-segmentation`, extended graphemes). Composition ranges may sit on any char boundary: keyboards compose inside a word.
- **At the keyboard boundary,** offsets are UTF-16 code units. `EditBuffer` converts them, and every conversion clamps to the text and rounds an offset inside a surrogate pair down to the pair's start. No keyboard input can panic or leave invalid UTF-8.
- **Strings from Java** are read as UTF-16 (`GetStringChars`) and decoded strictly with `char::decode_utf16`. A lone surrogate rejects the whole call, which then changes nothing. This keeps spec §6.1's rule (never silently change a password) at the one place every string passes.
- **Length:** a buffer holds at most `max_len` bytes, by default `DEFAULT_MAX_LEN = 1 << 20` (1 MiB). An edit that would pass it keeps the longest prefix of the inserted text that ends on a grapheme boundary and fits, as Android's `LengthFilter` does. One JNI string is at most 1 MiB of UTF-16 too; anything longer is rejected.

### Keyboard semantics (from AOSP `BaseInputConnection`, API 30–36)

- **`commitText(text, newCursorPosition)` and `setComposingText(...)`** replace the composing range, or the selection when there is none.
  - The caret then goes to `end + newCursorPosition - 1` when that number is positive, otherwise to `start + newCursorPosition`, clamped to the text. Both are measured in UTF-16 against the new text.
  - `setComposingText` marks the new text as composing. An empty composing text ends the composition.
- **`setComposingRegion(a, b)`** swaps `a` and `b` if they are reversed, clamps them, and marks that range composing. `a == b` ends the composition.
- **`finishComposingText`** keeps the text and drops the composing mark.
- **`deleteSurroundingText(before, after)`** deletes `before` UTF-16 units before `min(selection start, composing start)` and `after` units after `max(selection end, composing end)`. The selection and composing text themselves stay. `deleteSurroundingTextInCodePoints` does the same in code points.
- **`setSelection(a, b)`** with either end out of range is ignored. It never changes the composing range.
- **`beginBatchEdit` / `endBatchEdit`** nest. Selection reports to the keyboard wait until the outermost end.

### Security

- **What a secret field never does:**
  - It never hands its text back to the keyboard. `getTextBeforeCursor`, `getTextAfterCursor`, `getSelectedText` and `getSurroundingText` return U+2022 `•` once per UTF-16 unit, so offsets still line up.
  - It sets no `initialSurroundingText`.
  - It is never in a crash or log line.
- **What a secret field asks of the keyboard:** `TYPE_TEXT_VARIATION_PASSWORD` (`VISIBLE_PASSWORD` while revealed), `IME_FLAG_NO_PERSONALIZED_LEARNING`, `TYPE_TEXT_FLAG_NO_SUGGESTIONS` and `IME_FLAG_NO_EXTRACT_UI`.
- **Masking:** a masked secret paints one `•` per grapheme and offers Paste and Select all only. While it is revealed it also offers Copy. Cut is never offered.
- **A secret copy** is sent with `ClipDescription.EXTRA_IS_SENSITIVE` (API 33+). After 60 s the clipboard is cleared, but only if it still holds that same clip (the Kotlin side compares `ClipDescription.getTimestamp()`).
- **A secret buffer's bytes are wiped** with `zeroize` when it drops, when its text is replaced, and before every reallocation. This is best effort: a `String` the app builds from it is the app's.
- **No field logs its text,** in Rust or Kotlin. Debug output of `EditBuffer` prints lengths only.

### Feel (match Android)

- **Caret:** 2 dp wide, the text colour (or the theme's primary colour). It blinks 500 ms on and 500 ms off while focused, using a timer and no continuous frames, and goes solid on every edit or move.
- **Selection:** the primary colour at alpha 0x55, behind the glyphs.
- **Composition:** a 1 dp underline in the text colour.
- **Handles:** a 22 dp teardrop. One caret handle appears after a tap and hides 4 s after the last touch or edit. Two selection handles appear while there is a selection.
- **Gestures:** a tap places the caret. A double tap (a second tap within 300 ms and 100 dp of the first (Android's DOUBLE_TAP_TIMEOUT and DOUBLE_TAP_SLOP)) selects a word. A long press selects a word and shows the menu, and dragging after it extends the selection by word.
- **The menu** floats 8 dp above the selection, or below it when there is no room. It hides while a handle is dragged and comes back on release.

### Checks and output

- Checks from `mobile/`:
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p platform-android -p ui-render -- -D warnings`
- The Kotlin side builds with `./scripts/build-android.sh debug`. The last task also runs `./scripts/build-android.sh release --allow-screenshots`.
- No commits. Each task ends by listing its changed files.

## Review Focus

1. **A keyboard sends offsets that don't match our text.** Gboard and Samsung Keyboard keep a cached copy of the text, and after a `restartInput` or a fast edit they send stale offsets: beyond the end, inside a surrogate pair, `before` larger than the text. Every call clamps, and none panics or corrupts the text.
   - Pinned by `ime_calls_with_stale_offsets_clamp` (Task 2) and `jni_rejects_bad_values` (Task 8).
2. **Emoji and CJK through composition.** A composing range that ends inside a ZWJ family, `deleteSurroundingText(1, 0)` after 👍🏽 (Gboard sends 2 for a surrogate pair; some keyboards send 1), and a Pinyin composition replaced by its committed Hanzi all leave valid text, and the caret ends on a grapheme boundary.
   - Pinned by `backspace_after_emoji_sequences` and `pinyin_composition_commit` (Task 2).
3. **The field leaves the screen while it is focused.** If the page pops, the list row is recycled or the scope is disposed, focus clears, the keyboard hides and later keyboard calls do nothing. No handler of a dead field runs.
   - Pinned by `focused_field_removed_hides_keyboard` (Task 5) and `ime_calls_after_removal_are_ignored` (Task 5).
4. **The keyboard covers the field.** The keyboard inset arrives after focus, so the scroll view scrolls the caret into view when the viewport shrinks, and again as the caret moves to new lines. It does not snap back while the user scrolls away without typing.
   - Pinned by `reveal_follows_viewport_shrink` and `reveal_does_not_fight_user_scroll` (Task 6).
5. **A secret leaks through a side channel:** the keyboard's text queries, a Cut, a menu Copy while masked, a debug print, or the clipboard after 60 s when the user has since copied something else (which must stay).
   - Pinned by `secret_queries_return_bullets`, `secret_debug_prints_lengths_only` (Tasks 2 and 5), `masked_secret_menu_has_no_copy` (Task 7), and `secret_clip_cleared_only_if_still_ours` (Kotlin logic in Task 8, checked on the phone in Task 9).

---

### Task 1: Caret geometry in `ui-text` layout

**Files:**
- Modify: `mobile/crates/ui-text/src/wrap.rs` (`TextLine`, `TextLayout`, `TextStyle`, `Ctx::push_line`).
- Test: `mobile/crates/ui-text/src/wrap.rs` tests module.

**Interfaces:**
- Produces:
  ```rust
  pub struct TextStyle { /* existing */ pub editable: bool }   // default false
  pub struct TextLine  { /* existing */ pub carets: Vec<(usize, f32)> }
  pub struct TextLayout { /* existing */ pub line_px: f32 }
  /// A caret's box in layout px: x, the line's top, its bottom, and the line index.
  pub struct CaretBox { pub x: f32, pub top: f32, pub bottom: f32, pub line: usize }
  impl TextLayout {
      pub fn caret(&self, byte: usize) -> CaretBox;
      pub fn offset_at(&self, x: f32, y: f32) -> usize;
      pub fn selection_rects(&self, range: Range<usize>) -> Vec<[f32; 4]>; // x, y, w, h per line
      pub fn line_range(&self, line: usize) -> Range<usize>;
  }
  ```
  - **`carets`:** each line's caret stops. A stop is a byte offset and an x relative to the line start, with one stop for every grapheme boundary from `range.start` to `range.end` inclusive. A boundary inside a ligature cluster has no stop.
  - **`editable: true`:**
    - a trailing hard break adds an empty last line, so a caret after `"abc\n"` sits on line 2;
    - `max_lines` and the ellipsis are ignored.
  - **`caret(byte)`:**
    - A byte between stops rounds down to the stop before it.
    - A byte at a soft-wrap boundary belongs to the start of the next line (downstream affinity). The end of the text belongs to the last line.
    - A byte past the end acts as the end.
  - **`offset_at`:** picks the line under `y` (clamped to the first and last lines), then the nearest stop to `x` on it. On a soft-wrapped line, the stop at the wrap counts as the line's end, so a tap past the end of a line never lands on the next line.
  - **`selection_rects`:** one rect per line the range touches, as tall as the line box. A line with a trailing hard break inside the range gets an extra `0.25 × px` of width, so an empty selected line still shows.
- [ ] **Step 1: Write the failing tests:**
  - `carets_cover_every_grapheme_boundary`: "a👍🏽b" has 4 stops, with x strictly increasing.
  - `caret_at_soft_wrap_is_on_next_line`.
  - `editable_trailing_newline_adds_a_line`: `"abc\n"` has 2 lines, `caret(4).line == 1`, and the same text without `editable` still has 1 line.
  - `offset_at_clamps_outside_the_text`: above → 0, below → len, far right of line 0 → the end of line 0.
  - `selection_rects_span_lines`.
  - `empty_text_has_one_caret_stop`.
  - `ligature_interior_has_no_stop`: use the fixture font's `fi` if it has one, otherwise a cluster made in a test.
- [ ] **Step 2: Run them.** Run: `cargo test -p ui-text wrap::`. Expected: FAIL (fields missing).
- [ ] **Step 3: Implement.** Fill `carets` in `push_line` from `Para::bounds` and `Para::xs`, which are already computed, minus `x0`. `line_px` is `metrics.line_px`. Allocate nothing per glyph.
- [ ] **Step 4: Run** `cargo test -p ui-text`. Expected: PASS, with no change to the existing wrap tests.
- [ ] **Step 5: List changed files.**

---

### Task 2: The editing model `ui_text::edit`

**Files:**
- Create: `mobile/crates/ui-text/src/edit.rs` (buffer, UTF-16 mapping, commands) and `mobile/crates/ui-text/src/edit/tests.rs` (or a `#[cfg(test)] mod tests` if it stays under ~600 lines).
- Modify: `mobile/crates/ui-text/src/lib.rs` (`pub mod edit; pub use edit::{EditBuffer, Motion, DEFAULT_MAX_LEN};`) and `mobile/crates/ui-text/Cargo.toml` (`zeroize.workspace = true`).

**Interfaces:**
- Produces:
  ```rust
  pub const DEFAULT_MAX_LEN: usize = 1 << 20;
  pub enum Motion { Left, Right, WordLeft, WordRight, Start, End }   // line motions are Task 4's
  #[derive(Clone)] pub struct EditBuffer { /* text, anchor, focus, composing, max_len, secret, revision */ }
  impl EditBuffer {
      pub fn new(text: &str) -> Self;                 // caret at the end
      pub fn new_secret() -> Self;                    // empty, secret: zeroizing, masked queries
      pub fn with_max_len(self, bytes: usize) -> Self;
      pub fn text(&self) -> &str;
      pub fn is_secret(&self) -> bool;
      pub fn selection(&self) -> Range<usize>;        // ordered
      pub fn anchor(&self) -> usize; pub fn focus(&self) -> usize;
      pub fn composing(&self) -> Option<Range<usize>>;
      /// Bumped on every text change (not on selection-only changes).
      pub fn revision(&self) -> u64;
      pub fn set_text(&mut self, text: &str);         // caret to end, composition cleared
      // Keyboard calls, offsets in UTF-16 (Global Constraints: keyboard semantics).
      pub fn commit_text(&mut self, text: &str, new_cursor: i32);
      pub fn set_composing_text(&mut self, text: &str, new_cursor: i32);
      pub fn set_composing_region(&mut self, start16: usize, end16: usize);
      pub fn finish_composing(&mut self);
      pub fn delete_surrounding(&mut self, before16: usize, after16: usize);
      pub fn delete_surrounding_code_points(&mut self, before: usize, after: usize);
      pub fn set_selection16(&mut self, start16: usize, end16: usize);
      pub fn selection16(&self) -> (usize, usize);    // (start, end), ordered
      pub fn composing16(&self) -> Option<(usize, usize)>;
      pub fn len16(&self) -> usize;
      /// Keyboard queries: up to `n` UTF-16 units; for a secret, `•` per unit.
      pub fn text_before16(&self, n: usize) -> String;
      pub fn text_after16(&self, n: usize) -> String;
      pub fn selected_text_for_ime(&self) -> String;
      // Editing commands (graphemes); each ends any composition first.
      pub fn insert(&mut self, text: &str);           // replaces the selection
      pub fn backspace(&mut self); pub fn delete_forward(&mut self);
      pub fn move_caret(&mut self, m: Motion, extend: bool);
      pub fn set_caret(&mut self, byte: usize);       // rounds down to a grapheme boundary
      pub fn select(&mut self, anchor: usize, focus: usize);
      pub fn select_all(&mut self);
      pub fn select_word_at(&mut self, byte: usize);
      pub fn selected_text(&self) -> &str;            // the real text, for Copy
      pub fn cut(&mut self) -> String;                // never offered for secrets (Task 7)
      /// What a masked secret paints (one `•` per grapheme) and the byte maps both ways.
      pub fn masked(&self) -> String;
      pub fn to_masked(&self, byte: usize) -> usize;
      pub fn from_masked(&self, masked_byte: usize) -> usize;
  }
  impl std::fmt::Debug for EditBuffer { /* lengths, selection and composing only */ }
  impl Drop for EditBuffer { /* zeroize when secret */ }
  ```
  - **Words:** `unicode-segmentation`'s `split_word_bound_indices`. `select_word_at` on whitespace or punctuation selects that one grapheme. `WordLeft` and `WordRight` skip whitespace, then one word.
  - **Secret growth:** a secret buffer never lets `String` reallocate. It grows by allocating a new `String` of twice the capacity, copying, and zeroizing the old one.
- [ ] **Step 1: Write the failing tests.** Each test feeds a call sequence and checks `text`, `selection16` and `composing16`:
  - **Plain typing and composition**
    - `gboard_word_typing`: `setComposingText("h",1)`, `("he",1)`, `("hel",1)`, then `commitText("hello ",1)` → "hello ", caret 6, no composing.
    - `autocorrect_replaces_composition`: compose "teh", then `commitText("the",1)`.
    - `set_composing_region_on_existing_word`: "hello world", `setComposingRegion(6,11)`, `setComposingText("earth",1)` → "hello earth".
    - `new_cursor_position_rules`: 0, 1, 2, negative, and a huge value, each against the AOSP formula, with clamping.
    - `empty_composing_text_ends_composition`.
  - **Deleting around the caret**
    - `delete_surrounding_skips_selection_and_composition`.
    - `backspace_after_emoji_sequences`: after "a👍🏽", `delete_surrounding(2,0)` and `delete_surrounding(1,0)` both leave valid UTF-8 with the caret on a boundary; `backspace()` removes 👍🏽 whole; for 👨‍👩‍👧, `backspace()` removes the whole family.
  - **Scripts and length**
    - `pinyin_composition_commit`: compose "ni", then "nihao", then `commitText("你好",1)` → "你好", caret 2.
    - `max_len_truncates_on_a_grapheme`: `max_len` 5, insert "ab👍🏽" → "ab" (👍🏽 is 8 bytes and doesn't fit), and `commit_text` the same.
  - **Offsets and selection**
    - `ime_calls_with_stale_offsets_clamp`: `set_selection16(99, 2)` is ignored; `set_composing_region(1, 999)` clamps; `delete_surrounding(1000, 1000)` empties around the selection; an offset inside a surrogate pair rounds down. None of them panic.
    - `utf16_maps_round_trip`: for every char boundary in a mixed string, byte → UTF-16 → byte is the identity.
    - `word_motions_and_select_word`.
    - `select_all_then_insert_replaces`.
    - `revision_bumps_only_on_text_change`.
  - **Secrets**
    - `secret_queries_return_bullets`: `text_before16(10)` of a secret "p👍" is "•••" (3 UTF-16 units).
    - `secret_debug_prints_lengths_only`: `format!("{b:?}")` doesn't contain the text.
    - `masked_maps_by_grapheme`: "a👍🏽b" masks to "•••", and `to_masked`/`from_masked` round-trip on the grapheme boundaries.
- [ ] **Step 2: Run them.** Run: `cargo test -p ui-text edit::`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement** in `edit.rs`. Keep the UTF-16 conversions (`byte_to16`, `from16`) as private helpers that walk `char_indices` and add `len_utf16`. They are O(n), which is fine at ≤ 1 MiB and one call per key. There are no caches to keep in sync.
- [ ] **Step 4: Run** `cargo test -p ui-text`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: Pointer positions and on-top painting in `ui-core`

**Files:**
- Modify: `mobile/crates/ui-core/src/{view.rs,app.rs,element.rs,paint.rs}`, `mobile/crates/ui-core/src/gesture/{mod.rs,arena.rs,recognizers.rs}`.
- Test: `mobile/crates/ui-core/src/tests.rs`, `mobile/crates/ui-core/src/gesture/tests.rs`.

**Interfaces:**
- Produces:
  ```rust
  pub struct PanEvent { /* existing */ pub x: f32, pub y: f32 }   // pointer now, element-local dp
  impl BuildCx<'_> {
      /// A tap, with where the pointer went down in `e`'s local dp (its border box's top-left).
      pub fn on_tap_at(&mut self, e: ElementId, f: impl FnMut(f32, f32) + 'static);
      /// A second tap within 300 ms and 100 dp of the first (Android's DOUBLE_TAP_TIMEOUT and DOUBLE_TAP_SLOP); the first still fires on_tap(_at).
      pub fn on_double_tap_at(&mut self, e: ElementId, f: impl FnMut(f32, f32) + 'static);
      pub fn on_long_press_at(&mut self, e: ElementId, f: impl FnMut(f32, f32) + 'static);
      /// Paint `e` and its subtree after the whole tree, unclipped, so it sits above every
      /// sibling (handles, menus). It still lays out in place and hit-tests on top.
      pub fn set_on_top(&mut self, e: ElementId, on_top: bool);
  }
  ```
  - Local positions come from each element's unclipped painted origin. Paint records `origin: (f32, f32)` in `Hit`, and translations are included.
  - `on_tap` and `on_tap_at` may both be set; both fire.
  - The double tap lives in the tap recognizer. With no `on_double_tap_at` handler, nothing changes and no timer starts.
  - `PanEvent.x/y` is in the pan element's local dp at the time of the event. Every existing literal gets the new fields.
  - On-top elements paint in the order they were met in the walk, each with its own inherited opacity and no clip.
- [ ] **Step 1: Write the failing tests:**
  - `tap_at_reports_local_position` (inside a translated, padded parent)
  - `long_press_at_reports_local_position`
  - `pan_event_carries_local_position`
  - `double_tap_fires_within_time_and_slop` (and doesn't fire at 301 ms or at 101 dp)
  - `on_top_paints_last_and_hits_first` (an on-top child of the first of two overlapping siblings is painted after the second and wins the hit)
  - `on_top_ignores_ancestor_clip`
- [ ] **Step 2: Run them.** Run: `cargo test -p ui-core`. Expected: FAIL. **Step 3: Implement.** **Step 4: Run** `cargo test --workspace` (widgets construct `PanEvent`). Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 4: The editable text element in `ui-core`

**Files:**
- Create: `mobile/crates/ui-core/src/editable.rs`.
- Modify: `mobile/crates/ui-core/src/{element.rs (TextContent gains an edit decoration), paint.rs, view.rs, app.rs, lib.rs}`.
- Test: `mobile/crates/ui-core/src/tests.rs` (or a new `editable` test module).

**Interfaces:**
- Consumes: `EditBuffer` and `Motion` (Task 2); `TextLayout::{caret, offset_at, selection_rects, line_range}` and `TextStyle::editable` (Task 1); `on_top` (Task 3).
- Produces:
  ```rust
  pub struct EditColors { pub caret: Rgba, pub selection: Rgba, pub composing: Rgba }
  /// Geometry of an editable in its own local dp, published after each paint.
  #[derive(Clone, Copy, Debug, PartialEq, Default)]
  pub struct EditGeometry {
      pub caret: [f32; 4],                  // x, y, w, h
      pub selection_start: (f32, f32),      // bottom of the start end, for its handle
      pub selection_end: (f32, f32),
      pub selection_bounds: Option<[f32; 4]>,
      pub content_width: f32,               // the text's own width, for horizontal scrolling
  }
  /// A Copy handle the widget keeps to ask its element about positions (any time; None
  /// before the first paint or after removal).
  #[derive(Clone, Copy)] pub struct Editable { /* Weak tree + id */ }
  impl Editable {
      pub fn offset_at(&self, x: f32, y: f32) -> Option<usize>;      // local dp → byte (real text)
      pub fn line_motion(&self, byte: usize, lines: i32, goal_x: Option<f32>) -> Option<(usize, f32)>;
      pub fn line_edge(&self, byte: usize, end: bool) -> Option<usize>;  // Home / End
      pub fn geometry(&self) -> Signal<EditGeometry>;
      pub fn id(&self) -> ElementId;
  }
  impl BuildCx<'_> {
      /// Turns a text element into an editor over `buffer`: its content follows the buffer
      /// (masked when `masked()` is true), and it paints selection, composition underline
      /// and, while `caret_visible()` is true, the caret.
      pub fn editable(&mut self, e: ElementId, buffer: Signal<EditBuffer>,
                      masked: impl Fn() -> bool + 'static,
                      caret_visible: impl Fn() -> bool + 'static,
                      colors: impl Fn() -> EditColors + 'static) -> Editable;
  }
  ```
  - **Paint order inside the element:** selection rects, then glyphs, then the composition underline, then the caret.
  - **Masking:** while masked, the painted text is `buffer.masked()`. Every byte offset crosses `to_masked` on the way into the layout and `from_masked` on the way out, so callers always see real-text offsets.
  - **Re-laying out:** the element's text style sets `editable: true`. A buffer revision change re-lays the text out. A selection-only change repaints without re-laying it out.
  - **`geometry`** is a signal updated after paint, like `frame_signal`, and only when it changed.
- [ ] **Step 1: Write the failing tests.** Use `tests/` helpers with the fixture font:
  - `editable_paints_caret_and_selection_quads`: count the quads and check their x against `TextLayout::caret`.
  - `masked_editable_paints_bullets_and_maps_offsets`: `offset_at` over the second bullet returns the real text's second grapheme boundary.
  - `selection_change_does_not_relayout` (`App::measure_calls` stays the same).
  - `geometry_signal_follows_caret`.
  - `line_motion_keeps_goal_x` (down two lines through a short middle line returns to the same x).
  - `offset_at_before_first_paint_is_none`.
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run** `cargo test -p ui-core`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 5: Focus, keyboard calls and the platform outbox in `ui-core`

**Files:**
- Create: `mobile/crates/ui-core/src/text_input.rs`.
- Modify: `mobile/crates/ui-core/src/{app.rs, view.rs (Env gains focus), element.rs, lib.rs}`.
- Test: `mobile/crates/ui-core/src/tests.rs` (or a `text_input` test module).

**Interfaces:**
- Consumes: `Editable` (Task 4) and `EditBuffer` (Task 2).
- Produces:
  ```rust
  pub enum InputKind { Text, Multiline, Email, Url, Number, Secret { revealed: bool } }
  pub enum EnterAction { Default, Done, Next, Go, Search, Send }
  pub enum Capitalize { None, Sentences, Words }
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct InputConfig { pub kind: InputKind, pub action: EnterAction, pub suggestions: bool, pub capitalize: Capitalize }
  pub enum MenuAction { Cut, Copy, Paste, SelectAll }
  pub enum ImeEdit {
      Commit { text: String, cursor: i32 }, Compose { text: String, cursor: i32 },
      ComposeRegion { start: usize, end: usize }, FinishComposing,
      DeleteSurrounding { before: usize, after: usize },
      DeleteSurroundingCodePoints { before: usize, after: usize },
      SetSelection { start: usize, end: usize }, BeginBatch, EndBatch,
      Action(EnterAction), Menu(MenuAction),
  }
  pub enum ImeText { Before(usize), After(usize), Selected }
  pub enum Key { Backspace, Delete, Enter, Tab, Escape, Left, Right, Up, Down, Home, End, Char(char) }
  pub struct Modifiers { pub shift: bool, pub ctrl: bool, pub alt: bool, pub meta: bool }
  pub struct ImeSelection { pub start: usize, pub end: usize, pub composing: Option<(usize, usize)> }  // UTF-16
  pub enum PlatformRequest {
      /// Focus moved to a field, its config changed, or its text changed other than by the
      /// keyboard: (re)start input with this config and selection.
      StartInput { config: InputConfig, selection: ImeSelection, len16: usize },
      /// The focused field was tapped again: show the keyboard if the user had closed it.
      ShowKeyboard,
      HideKeyboard,
      SelectionChanged(ImeSelection),
      Copy { text: String, sensitive: bool },
      /// Clear the clipboard if it still holds the clip from the Copy with this serial.
      ClearClipboard { serial: u64 },
      Paste,
  }
  pub struct TextInputSpec {
      pub editable: Editable, pub buffer: Signal<EditBuffer>,
      pub config: Box<dyn Fn() -> InputConfig>,
      pub on_action: Option<Box<dyn FnMut(EnterAction)>>,
      pub on_menu: Option<Box<dyn FnMut(MenuAction)>>,   // the widget decides what is allowed
  }
  // Env: pub focus: Signal<Option<ElementId>>
  impl BuildCx<'_> { pub fn text_input(&mut self, e: ElementId, spec: TextInputSpec); }
  impl App {
      pub fn ime_edit(&mut self, edit: ImeEdit) -> bool;       // false (and no change) without focus
      pub fn ime_text(&self, which: ImeText) -> Option<String>; // masked for secrets
      pub fn ime_selection(&self) -> Option<(ImeSelection, usize)>;   // + len16
      pub fn input_config(&self) -> Option<InputConfig>;
      pub fn key(&mut self, key: Key, mods: Modifiers) -> bool;  // true when handled
      pub fn paste(&mut self, text: &str) -> bool;
      pub fn take_requests(&mut self) -> Vec<PlatformRequest>;
  }
  ```
  - **Focus**
    - Focus is `env.focus`. A widget sets it in its tap handler.
    - The app checks after every flush. When the focused element has gone, or has no text input, focus becomes `None` and `HideKeyboard` is queued.
    - A new focus queues `StartInput`. Focus moving to `None` queues `HideKeyboard`.
  - **Reports to the keyboard**
    - After every flush, the focused buffer is compared with the last reported state.
    - A text change made outside `ime_edit` queues `StartInput`. Any other selection or composition change queues `SelectionChanged`, except inside a batch, where one report comes at the outermost `EndBatch`.
    - An unbalanced `EndBatch` is ignored. A batch left open is closed when focus changes.
  - **Keys** (focused field only; none of these are editing-model changes):
    - Arrows, with Shift to extend.
    - Up/Down through `Editable::line_motion`, keeping the goal x until a horizontal move or an edit.
    - Home and End.
    - Ctrl+A, Ctrl+C, Ctrl+X and Ctrl+V go to `on_menu`.
    - Enter is `on_action` in a one-line field and inserts `\n` in a multiline one.
    - Tab and Escape are unhandled (false) for now.
  - **Clipboard**
    - `MenuAction::Copy` and `Cut` go through the widget (`on_menu`), which calls a ui-core helper, `text_input::copy(text, sensitive)`. That queues `Copy` and, for `sensitive`, an `after(60_000)` timer that queues `ClearClipboard` with the copy's serial.
    - `Paste` queues `PlatformRequest::Paste`, and the host answers with `App::paste`.
- [ ] **Step 1: Write the failing tests:**
  - **Focus**
    - `tap_focus_starts_input_with_config`
    - `focus_change_and_clear_hide_keyboard`
    - `focused_field_removed_hides_keyboard`
    - `ime_calls_after_removal_are_ignored`
  - **Reports to the keyboard**
    - `ime_commit_reports_selection_not_restart`
    - `programmatic_text_change_restarts_input`
    - `batch_defers_one_selection_report` (and an unbalanced `EndBatch` is harmless)
  - **Secrets**
    - `secret_ime_text_is_bullets`
  - **Keys**
    - `keys_move_and_extend`
    - `up_down_keep_goal_x`
    - `enter_is_action_in_single_line_newline_in_multiline`
    - `ctrl_shortcuts_go_to_on_menu`
  - **Clipboard**
    - `sensitive_copy_queues_clear_after_60s`: fake clock, and the serial matches the copy.
    - `paste_inserts_at_selection_respecting_max_len`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run** `cargo test -p ui-core`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 6: `TextField` and `SecretField` in `ui-widgets`, with reveal

**Files:**
- Create: `mobile/crates/ui-widgets/src/field.rs`.
- Modify: `mobile/crates/ui-widgets/src/{lib.rs, scroll.rs (on_reveal), theme.rs (if a token is needed)}`, and `mobile/crates/ui-core/src/{view.rs, app.rs}` (reveal).
- Test: `mobile/crates/ui-widgets/src/tests.rs`.

**Interfaces:**
- Consumes: Tasks 3–5.
- Produces:
  ```rust
  // ui-core
  impl BuildCx<'_> {
      /// `e` scrolls to show a rect of a focused descendant: `f(top, bottom)` gets the rect
      /// in `e`'s local dp along its scroll axis and scrolls as needed.
      pub fn on_reveal(&mut self, e: ElementId, f: impl FnMut(f32, f32) + 'static);
  }
  // ui-widgets
  pub fn text_field(buffer: Signal<EditBuffer>) -> TextField;
  pub fn secret_field(buffer: Signal<EditBuffer>) -> TextField;    // buffer from EditBuffer::new_secret()
  impl TextField {
      pub fn placeholder(self, s: impl Into<String>) -> Self;
      pub fn multiline(self, min_lines: u32, max_lines: Option<u32>) -> Self; // grows, then scrolls
      pub fn kind(self, k: InputKind) -> Self;        // Email, Url, Number (not Secret: use secret_field)
      pub fn action(self, a: EnterAction, f: impl FnMut() + 'static) -> Self;
      pub fn on_change(self, f: impl FnMut(&str) + 'static) -> Self;
  }
  impl View for TextField {}
  ```
  - **The box:** 1 dp `outline` border, 2 dp `primary` when focused, radius `RADIUS.m` (or the theme's equivalent). Padding is `padding_xy(SPACE.l, SPACE.m)`, with a minimum height of 48 dp. The placeholder is `on_surface_muted` while the field is empty.
  - **Touch:** a tap focuses the field and places the caret through `Editable::offset_at`. A tap on a field that already has focus also queues `ShowKeyboard`, because the user may have closed the keyboard with Back. A double tap selects a word.
  - **Caret blink:** an `after(500)` chain starts on focus and restarts on every buffer change, and the caret is visible only while focused.
  - **One-line fields** clip and scroll horizontally, keeping the caret 8 dp inside the box. This scrolls the transform only, without re-laying out.
  - **Multiline fields** grow from `min_lines` to `max_lines` and then scroll vertically on their own. Their reveal goes to the enclosing `scroll_view` while they are still growing.
  - **Secret fields:** a trailing 48 dp eye button toggles `revealed`. The config's `Secret { revealed }` follows it, which queues `StartInput` so the keyboard switches layout. Masked by default.
  - **Reveal**
    - The App asks the focused field's nearest `on_reveal` ancestor to show the caret box plus 16 dp. This happens after focus, after each buffer change, and when that ancestor's viewport frame shrinks.
    - `scroll_view` handles it by stopping any fling and setting its offset, clamped. It doesn't scroll when the caret is already visible, and never on its own user scroll.
- [ ] **Step 1: Write the failing tests:**
  - **Touch and the caret**
    - `tap_focuses_and_places_caret` (a second tap on the focused field queues `ShowKeyboard`)
    - `double_tap_selects_word`
    - `caret_blinks_on_a_timer_without_continuous_frames`
  - **Layout and scrolling**
    - `placeholder_shows_only_when_empty`
    - `single_line_scrolls_to_keep_caret_inside`
    - `multiline_grows_then_scrolls`
  - **Secrets**
    - `secret_field_masks_and_reveal_switches_config`
  - **Reveal**
    - `reveal_follows_viewport_shrink`
    - `reveal_does_not_fight_user_scroll`
  - **Focus**
    - `focus_border_follows_focus`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 7: Handles, the selection menu and clipboard actions

**Files:**
- Create: `mobile/crates/ui-widgets/src/field_menu.rs` (handles and menu).
- Modify: `mobile/crates/ui-widgets/src/field.rs`.
- Test: `mobile/crates/ui-widgets/src/tests.rs`.

**Interfaces:**
- Consumes: `EditGeometry`, `set_on_top`, `on_long_press_at`, `PanEvent.x/y`, `on_menu`, `text_input::copy`, and `PlatformRequest::Paste` (Tasks 3–5).
- Produces: no new public API beyond the fields' behaviour.
  - **Handles** are on-top children of the field, placed from `EditGeometry`.
    - Dragging one moves the caret or that selection end through `offset_at` at the pointer, 22 dp above the handle tip, so the finger doesn't cover the text.
    - Handles cross over: dragging the start past the end swaps them.
  - **Long press:** selects the word and shows the menu. A pan that follows extends the selection word by word.
  - **The menu** is an on-top row of text buttons: Cut, Copy, Paste and Select all.
    - Only the actions that apply are shown: Cut and Copy need a selection, Paste is always shown (an empty clipboard pastes nothing), and Select all is shown when not everything is selected.
    - A secret applies the masking rules from Global Constraints → Security.
    - Tapping an action runs it and hides the menu. Any edit, or a tap outside, hides it too.
  - **A tap on the caret handle** toggles the menu (Paste and Select all), as on Android.
- [ ] **Step 1: Write the failing tests:**
  - **Selection**
    - `long_press_selects_word_and_shows_menu`
    - `dragging_after_long_press_extends_by_word`
    - `handle_drag_moves_selection_end_and_crosses_over`
  - **The menu**
    - `menu_shows_only_applicable_actions`
    - `masked_secret_menu_has_no_copy`
    - `revealed_secret_copy_is_sensitive` (the request has `sensitive: true`)
    - `cut_copy_paste_round_trip`, through `take_requests` and `App::paste`
    - `menu_hides_on_edit_and_outside_tap`
  - **Handles**
    - `caret_handle_hides_after_4s`
    - `handles_paint_above_a_later_sibling`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 8: The Android keyboard bridge (Rust host + JNI + Kotlin)

**Files:**
- Create: `mobile/crates/platform-android/src/ime.rs` (Android constants, the `InputConfig` → `inputType`/`imeOptions` mapping, key codes → `Key`, request encoding).
- Modify: `mobile/crates/platform-android/src/{host.rs, lib.rs (JNI exports)}`.
- Create: `mobile/android/app/src/main/java/me/mementosite/app/{UiSurfaceView.kt, RustInputConnection.kt, Clipboard.kt}`.
- Modify: `mobile/android/app/src/main/java/me/mementosite/app/{MainActivity.kt, NativeBridge.kt}`.
- Test: the `host.rs` tests and the `ime.rs` tests (Rust only; the Kotlin is checked on the phone in Task 9).

**Interfaces:**
- Consumes: `App::{ime_edit, ime_text, ime_selection, input_config, key, paste, take_requests}` (Task 5).
- Produces (JNI, all on the UI thread, with every value validated in Rust):
  ```kotlin
  // NativeBridge additions
  @JvmStatic external fun nativeImeEdit(host: Long, op: Int, text: String?, a: Int, b: Int): Boolean   // frame wanted
  @JvmStatic external fun nativeImeText(host: Long, which: Int, n: Int): String?    // null: no field
  @JvmStatic external fun nativeEditorInfo(host: Long, out: IntArray): Boolean     // [inputType, imeOptions, selStart, selEnd]
  @JvmStatic external fun nativeKey(host: Long, keyCode: Int, metaState: Int, unicodeChar: Int): Boolean // handled
  @JvmStatic external fun nativePaste(host: Long, text: String): Boolean
  /** Next platform request: [kind, a, b, c, d] in `out`, its text (Copy) as the return; kind -1 when none. */
  @JvmStatic external fun nativeTakeRequest(host: Long, out: LongArray): String?
  ```
  - **`op` codes** (`ime.rs` constants, mirrored in Kotlin): Commit 0, Compose 1, ComposeRegion 2, FinishComposing 3, DeleteSurrounding 4, DeleteSurroundingCodePoints 5, SetSelection 6, BeginBatch 7, EndBatch 8, Action 9 (`a` = the `EditorInfo.IME_ACTION_*`), Menu 10 (`a` = 0 Cut, 1 Copy, 2 Paste, 3 SelectAll).
    - Negative `a` or `b` counts reject the call, except a commit or compose `cursor`, which may be negative.
    - An unknown `op` rejects the call.
    - Strings are decoded strictly from UTF-16 and capped (Global Constraints → Text and offsets).
  - **`which`** for `nativeImeText`: 0 Before(n), 1 After(n), 2 Selected. `n` is capped at 64 KiB.
  - **Request kinds:** StartInput 0 (a, b = selection, c, d = composing or -1); HideKeyboard 1; SelectionChanged 2 (as StartInput); Copy 3 (a = 1 when sensitive, b = serial, text returned); ClearClipboard 4 (b = serial); Paste 5; ShowKeyboard 6.
  - **`UiSurfaceView`** (replaces the plain `SurfaceView`):
    - It is focusable in touch mode, and `onCheckIsTextEditor()` is true.
    - `onCreateInputConnection(outAttrs)` fills `EditorInfo` from `nativeEditorInfo`. It sets `initialSelStart`/`initialSelEnd`, and `setInitialSurroundingText` only for non-secret fields. It returns `null` when there is no field.
  - **`RustInputConnection`** implements `InputConnection` directly (not `BaseInputConnection`, so no hidden `Editable`):
    - each edit method maps to `nativeImeEdit` and each query to `nativeImeText`;
    - `getCursorCapsMode` runs `TextUtils.getCapsMode` on `getTextBeforeCursor(…)`;
    - `getExtractedText` returns `null`;
    - `sendKeyEvent` sends `ACTION_DOWN` events to `nativeKey`;
    - `performContextMenuAction` maps `android.R.id.cut/copy/paste/selectAll`;
    - `requestCursorUpdates` and `commitContent` return false;
    - `closeConnection` finishes composing;
    - after every call it schedules a frame, then drains requests.
  - **Draining requests** (`MainActivity.drainRequests()`, after every native call that may queue them):
    - StartInput → `imm.restartInput(view)`, plus `showSoftInput` when the keyboard is not already showing for this view (the Kotlin side tracks this);
    - ShowKeyboard → `showSoftInput`;
    - HideKeyboard → `hideSoftInputFromWindow`;
    - SelectionChanged → `imm.updateSelection(view, …)`;
    - Copy → `Clipboard.copy`;
    - ClearClipboard → `Clipboard.clearIfOurs(serial)`;
    - Paste → read `primaryClip` text and call `nativePaste`.
  - **`Clipboard`:**
    - a sensitive copy sets `ClipDescription.EXTRA_IS_SENSITIVE` on API 33+, and remembers the serial and the clip's `description.timestamp`;
    - `clearIfOurs` clears (`clearPrimaryClip`) only if the current clip's timestamp is that one.
  - **Hardware keys:** `onKeyDown` in `MainActivity` sends to `nativeKey`, and falls through to `super` when that returns false, so Back still works.
  - **Insets:** the inset listener adds `WindowInsets.Type.ime()`, so the bottom inset is `max(systemBars + cutout, ime).bottom`. The page then shrinks above the keyboard, and Task 6's reveal does the rest.
  - **The `host.rs` API** follows `Host::touch`: validate, then call the app.
- [ ] **Step 1: Write the failing tests** (Rust, in `host.rs` and `ime.rs`):
  - `editor_info_maps_each_input_kind`:
    - Text → `TYPE_CLASS_TEXT`;
    - Multiline adds `TYPE_TEXT_FLAG_MULTI_LINE`;
    - Email → `TYPE_TEXT_VARIATION_EMAIL_ADDRESS`;
    - Secret → `PASSWORD` plus `NO_SUGGESTIONS`, with `IME_FLAG_NO_PERSONALIZED_LEARNING`, and `VISIBLE_PASSWORD` when revealed;
    - every field sets `IME_FLAG_NO_EXTRACT_UI` and `IME_FLAG_NO_FULLSCREEN`;
    - each `EnterAction` maps to its `IME_ACTION_*`.
  - `jni_rejects_bad_values`: an unknown op, negative counts, a lone surrogate in UTF-16 and an oversized string all leave the buffer unchanged.
  - `key_codes_map_to_keys`: `KEYCODE_DEL` → Backspace, `FORWARD_DEL` → Delete, `ENTER`, `DPAD_*`, `MOVE_HOME`/`MOVE_END`, Ctrl+A/C/X/V through `metaState`, and a printable `unicodeChar` → `Char`.
  - `requests_encode_and_drain_in_order`.
  - `host_ime_round_trip`: with the gallery's Fields page focused, commit "hé👍", then read back `Before(10)` = "hé👍".
- [ ] **Step 2: Run them.** Run: `cargo test -p platform-android`. Expected: FAIL.
- [ ] **Step 3: Implement** the Rust side, then the Kotlin side. Strict UTF-16 decoding is a small helper in `lib.rs` over the `jni` crate's `GetStringRegion`/`get_string_utf16`, or whatever 0.22.4 offers for UTF-16. It must not go through modified UTF-8.
- [ ] **Step 4: Run** `cargo test -p platform-android`, the NDK clippy, and `./scripts/build-android.sh debug`. Expected: PASS and a built APK.
- [ ] **Step 5: List changed files.**

---

### Task 9: Gallery Fields page, phone build and records

**Files:**
- Create: `mobile/crates/ui-gallery/src/fields.rs`.
- Modify: `mobile/crates/ui-gallery/src/{lib.rs (Page::Fields), home.rs, tests.rs}`.
- Modify: spec §4.3 (the measured `.so` size) and §6.1 (the line about Kotlin rejecting malformed UTF-16 becomes: "Rust decodes every string from Java as UTF-16, strictly, and rejects a lone surrogate").
- Modify: this plan (execution notes).

**Interfaces:**
- Consumes: everything above.
- Produces: a Fields page inside a `scroll_view`, with:
  - **The fields**
    - a Name `text_field` (Words capitalisation, action Next);
    - an Email field (`InputKind::Email`);
    - a Password `secret_field` (action Done);
    - a Note `text_field().multiline(3, Some(8))`.
  - **A live echo line** under the fields: each field's length in graphemes, and the email's text. It never echoes the password.
  - **Spacers** that put the Note field low on the page, so the reveal shows on the phone.
  - **Next** on Name moves focus to Email, and Done on the password hides the keyboard.
- [ ] **Step 1: Write the failing tests:**
  - `fields_page_types_through_the_app`: drive `App::ime_edit` as Gboard would, and check the echo line.
  - `next_moves_focus_done_hides_keyboard`
  - `password_never_reaches_the_echo_line`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run** every check in Global Constraints. Expected: PASS.
- [ ] **Step 5: Build the APK.** Run `./scripts/build-android.sh release --allow-screenshots`. Record the stripped arm64 `.so` size and the difference from 3,082,832 B in spec §4.3 (the `zeroize` share included), and copy the APK to `~/Downloads/memento-m2c-gallery.apk`.
- [ ] **Step 6: Write the phone checklist** for the maintainer into the execution notes:
  - **Typing and composition**
    - Gboard English: typing, autocorrect, swipe typing and backspace.
    - Gboard Pinyin (中文) or Japanese: composition and candidates.
    - Emoji from the keyboard's emoji panel: backspace removes 👍🏽 and families whole.
  - **Selection and the menu**
    - Long press, then handles, then the menu: cut, copy and paste between fields and with another app.
  - **Secrets**
    - The password is masked and the keyboard shows no suggestions; reveal switches the keyboard layout.
    - Copy while revealed: the clipboard is empty after 60 s. A copy from elsewhere within those 60 s is kept.
  - **The keyboard and focus**
    - The Note field stays visible above the keyboard.
    - Rotation with the keyboard open.
    - Back with the keyboard open closes the keyboard first.
  - **A hardware keyboard**, if one is at hand: arrows, Shift and Ctrl+A/C/V.
- [ ] **Step 7: List changed files.**

---

## Not in this milestone

- **Undo and redo.**
- **Bidirectional text.** Layout is still left to right only, from 2a.
- **Drawing the keyboard's suggestion spans and correction underlines.** `setComposingText` spans are ignored.
- **`requestCursorUpdates` / `CursorAnchorInfo`**, used by floating and handwriting keyboards.
- **Drag-and-drop of text.**
- **A magnifier while dragging a handle.**
- **Autofill:** its own milestone after Android v1 (spec §2).
- **Accessibility of fields** (AccessKit) comes in 2d. Fields should keep enough state, such as their role, value length and the secret flag, for 2d to read.

---

## Execution notes (2026-11-11)

Tasks 1–8 were built and reviewed task by task; Task 9 (the Fields page and these notes) waits for its review. `cargo test --workspace`: 800 passed, 0 failed, 1 ignored (a test that needs a system emoji font). fmt and clippy (`-D warnings`, also for arm64) are clean. The release APK (`./scripts/build-android.sh release --allow-screenshots`) is `~/Downloads/memento-m2c-gallery.apk`, 7,343,761 B with both ABIs. Stripped arm64 `.so`: 3,413,960 B, up 331,128 B (+0.33 MB) from 3,082,832 B, under the 1 MB flag. The difference includes `zeroize`; LTO inlines its wipe loops into their callers, so its share was not measured on its own (that would need a second release build without it).

### Decisions taken during execution

- **Gestures.** A double tap is a second tap within 300 ms and 100 dp (Android's `DOUBLE_TAP_TIMEOUT` and `DOUBLE_TAP_SLOP`). When an element has `on_double_tap_at`, the second tap fires it instead of `on_tap`/`on_tap_at`, so the caret does not jump before the word is selected. ui-core also gained `on_long_press_drag` and `EditGeometry.window_origin` for the handles and the menu.
- **Clipboard.** ui-core exports `clipboard_copy(text, sensitive)` and `request_paste()` at the crate root. `PlatformRequest::Copy` carries a serial, which `ClearClipboard` names. On Android the 60 s clear is also driven from Kotlin (a `Handler` delay keyed by the serial, and a check on `onResume`), because `after` timers only fire in frames, which stop in the background.
- **Words.** One word predicate (a segment that holds an alphanumeric) serves word motions and `select_word_at`, and a word edge prefers the word before it, as Android's `WordIterator` does. A tap past a soft-wrapped line's end stays on that line.
- **Secrets.** The framework's own copy of a revealed secret (the painted text) is wiped too: before it is replaced, before any reallocation, on re-masking and on removal. A double tap or long press on a masked secret selects all of it, so word edges never show where its spaces are.
- **One-line fields.** A newline that arrives (a paste, a keyboard commit) becomes a space, one per `\r` and `\n`, so offsets do not move.
- **Android.**
  - Strings from Java are read with `GetStringRegion` and decoded strictly. One JNI string is capped at 512 Ki UTF-16 units (1 MiB).
  - The manifest asks for `stateHidden|adjustResize`. The keyboard reaches Rust as the IME inset: the bottom inset is `max(bars + cutout, ime)`.
  - `onCheckIsTextEditor` follows the focus; keys the app does not handle go to the view root through `BaseInputConnection`.
- **`host_ime_round_trip`** runs on a test-only field placed under the gallery (`focused_field` in `host.rs`), not on the Fields page, which did not exist yet in Task 8.
- **The Fields page (Task 9).**
  - `TextField::capitalize` was added in ui-widgets, so Name can ask for Words. The default stays sentences for plain text and none for other kinds; a secret never asks for capitals.
  - Next on Name sets `Env::focus` to the Email field's box (the id its `build` returns), so ui-core needed nothing new. Done on the password clears the focus, which hides the keyboard and leaves no caret in the password.
  - The echo line is written by the fields' `on_change`. The password has none, so neither its text nor its length can reach the line.
  - The home screen's Pages card now has List, Gestures and Motion in its first row and Text and Fields in the second, so the Theme card still shows in portrait.
- **Fixes from the final review.**
  - A composition ends (its text stays) when the focus leaves a field, and on every new keyboard connection: Kotlin sends `ImeEdit::Reset` (op 11) at the top of `onCreateInputConnection`, which also closes a batch the old connection left open. The underline paints only in the focused field.
  - A Cut deletes its text only after Kotlin confirms the clip was set (`nativeCopied` → `App::copied`), as `TextView` does. A copy or paste the system refuses (a clip too large for a binder transaction) is caught and changes nothing.
  - A connected or removed hardware keyboard no longer recreates the Activity (`keyboard|keyboardHidden|navigation` in `configChanges`).
  - Pushing a screen clears the focus, so typing never reaches a covered field.
  - A field whose config is `Secret` answers the keyboard's text queries with bullets whatever its buffer, so `secret_field` over a plain buffer leaks nothing to the keyboard in release builds. Wiping the buffer's own bytes still needs `EditBuffer::new_secret`.
  - A long press or double tap off the text (past a line's end, on an empty line, above or below the lines) places the caret with its handle and shows Paste and Select all, as `Editor.performLongClick` does; a drag after it moves the caret.

### Deferred

- **The selection menu.** A tap outside the field (on empty space or a plain button) does not hide it; that needs an outside-tap hook in ui-core. The menu is not clamped to the window's right edge, because widgets do not know the window's width.
- **Handles.** The caret handle is a circle until the renderer can rotate a teardrop. Handles and the menu can paint outside an ancestor scroll view's clip, and they flash for one frame at the old place after a long press.
- **A copied secret is not cleared while the app is in the background.** Android lets only the focused app read the clipboard, so the 60 s check cannot see whether the clip is still ours, and the `Handler` stops once the cached process is frozen. The clip goes when Memento returns to the front (or when Android 13+ clears it after about an hour). A reliable clear needs an alarm or a short foreground service: 2.5 or later.
- **Smaller items** are in the run's ledger, such as: `Up`/`Down` are always handled, so the D-pad never leaves a field; the eye button shows the text Show/Hide with no press feedback; a reveal refused during a drag is not retried; CRLF becomes two spaces.

### Phone checklist (for the maintainer)

Install `~/Downloads/memento-m2c-gallery.apk` and open Pages → Fields.

- **Typing and composition**
  - Gboard English: typing, autocorrect, swipe typing and backspace.
  - Gboard Pinyin (中文) or Japanese: composition and candidates.
  - Emoji from the keyboard's emoji panel: backspace removes 👍🏽 and families whole.
  - The echo line follows each field: lengths in graphemes, and the email's text. Typing in the password never changes it.
  - Type a word without a space (still underlined), then tap another field: the underline goes and the word stays.
  - Type half a word in Note, pull the notification shade down and close it, and type on: nothing is replaced. Repeat with an app switch, and with the screen off and on.
  - Slide on Gboard's space bar to move the caret; backspace a swiped word; voice typing.
  - Switch to a second keyboard (Samsung's, or any other) with a field focused, and type.
- **Selection and the menu**
  - Long press, then handles, then the menu: cut, copy and paste between fields and with another app.
  - In Note, long press below the last line, past the end of a line, and on an empty line: the caret goes there with its handle and the menu shows Paste and Select all, with nothing selected. A long press on a word still selects it.
  - Paste several lines into Name: they become one line with spaces, and typing goes on normally.
  - Select all in a long Note (several screens of text) and Copy, then Cut: no crash. If the system refuses a clip that large, the text stays in the note.
- **Secrets**
  - The password is masked and the keyboard shows no suggestions; reveal switches the keyboard layout.
  - Copy while revealed and wait 60 s inside the app: the clipboard is cleared (a paste into Note gives nothing). A copy from elsewhere within those 60 s is kept.
  - Copy while revealed, switch to another app and paste there: the password is still on the clipboard until Memento comes back to the front. A known limit (see Deferred); record what happens.
- **The keyboard and focus**
  - Close the keyboard with Back, then tap Show on the password: today the keyboard opens again (a known minor issue from the final review).
  - The keyboard does not open when the app launches, nor when the Fields page opens.
  - Next on Name moves to Email with the keyboard still open; Done on the password closes it.
  - The Note field stays visible above the keyboard.
  - Rotation with the keyboard open.
  - Back with the keyboard open closes the keyboard first; a second Back leaves the page.
  - Back and Tab from the soft keyboard (if it has a Tab key) behave: Back closes the keyboard first (a second Back leaves the page); Tab inserts no tab character, the text and caret stay put, and the app does not crash.
  - Keyboard visibility tracking (the IME inset) on Android 11 to 14 if such a phone is at hand, as well as the maintainer's phone: open and close the keyboard several times and check the Note field each time.
- **A hardware keyboard**, if one is at hand: arrows, Shift and Ctrl+A/C/V. Connect it while a field holds text: the text is still there, and the app stays on the Fields page.
