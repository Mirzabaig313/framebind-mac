# Milestone 2b: scrolling, lists, gestures, motion, navigation and fonts (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The framework can build a real app screen:
- clipped, scrolling content with fling and overscroll;
- virtualised lists that scroll 10 000 rows smoothly;
- a gesture arena (tap, long press, pan, swipe);
- springs and tweens;
- a screen stack with Android predictive back;
- system font fallback, so CJK and colour emoji render.

It is proven in a multi-page gallery on the phone.

**Architecture:**
- **Renderer:** gains per-instance clip rectangles and a colour-glyph path.
- **`ui-core`:** gains dynamic children (subtrees built inside effects), layout-result signals, a frame clock with animated values, and a gesture arena on top of the existing hit path.
- **`ui-widgets`:** gains `scroll_view`, `virtual_list`, `Navigator` and swipe rows.
- **`ui-text`:** gains a font fallback chain read from `/system/etc/fonts.xml` (passed in as data, so `ui-*` stays platform-free) and multi-font shaping runs.
- **Kotlin shell:** forwards back events, including predictive-back progress, and historical touch samples.

**Tech Stack:** Rust 1.99 workspace `mobile/`; existing crates (`ui-render`/ash/naga, `ui-text`/rustybuzz/swash with its colour bitmap and COLR support, `ui-layout`, `ui-core`, `ui-widgets`, `ui-gallery`, `platform-android`); AGP 9.5.1 Kotlin shell. New dependency only if a task proves it necessary (an XML parser for `fonts.xml` is the likely one: prefer a minimal hand parser for the subset Android uses, or `roxmltree` if a parser is clearly safer).

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §4.2–4.3 (frame pipeline, budgets, the colour emoji atlas, system fonts), §5 (gestures, scrolling, navigation, springs), §9 row 2b. The previous milestone's parked items are listed under "Parked for 2b–2d" in `mobile/docs/plans/2026-11-10-m2a-framework-core.md`; this plan picks up the 2b ones.

## Global Constraints

### Crates and dependencies

- **Dependency rule (spec §3):** `ui-*` crates never mention Android, JNI or Memento. Platform data (font files, `fonts.xml` contents, back events, touch samples) arrives as plain data.
- **Unsafe code:** `#![forbid(unsafe_code)]` in every `ui-*` crate except `ui-render`'s Vulkan module, which keeps unsafe minimal and commented.
- **New dependencies:**
  - pin exact versions in `mobile/Cargo.toml`, with a comment saying why;
  - use a permissive licence;
  - the release must be at least 2 weeks old;
  - measure the size of each one.
- **APK size:** measure the stripped arm64 `.so` before and after each task that adds code paths to the app, and flag a milestone total over 1 MB (spec §4.3).

### Frame behaviour

- **No frame without a reason (spec §4.2).** Frames are wanted only while one of these is true:
  - something is dirty;
  - an animation is running;
  - a gesture is active;
  - a scroll is flinging or settling.

  When idle, nothing is drawn.
- **Frame-time budget:** UI work per frame stays under 4 ms on the phone while scrolling the 10 000-row list, measured on the gallery footer.
- **Robustness:**
  - no panics from any platform input (NaN, huge values, events out of order, back events with no screen to pop);
  - the reactive rule from M2a holds: memos are pure functions of what they read;
  - handlers may create and dispose subtrees.

### Checks and output

- Checks from `mobile/`:
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p platform-android -p ui-render -- -D warnings`
- For any task that touches shaders or the Vulkan backend, also build the APK (`./scripts/build-android.sh release --allow-screenshots`).
- No commits. Each task ends by listing the files it changed.
- Disk space on the Mac is low. Never create extra target directories. If a build fails with "No space left", run `cargo clean` in `mobile/` once and report it.

## Review Focus

1. **Gesture arbitration.**
   - A vertical drag on a tappable list row scrolls the list and never fires the row's tap.
   - A tap without movement fires the tap. The press highlight appears only after a short delay (or on release) when inside a scrollable, so scrolling never flashes highlights.
   - A horizontal swipe on a row inside a vertical list swipes the row.
   - Task 4 tests `vertical_drag_on_row_scrolls_not_taps`, `tap_inside_scroll_fires_after_release`, `horizontal_swipe_wins_over_vertical_scroll`.
2. **Fling and overscroll.**
   - A fast flick keeps scrolling with decaying velocity and stops at the edge with a bounded overscroll that springs back.
   - A touch during a fling stops it immediately and does not tap.
   - Time comes from `PointerEvent.time_ns`, never wall clock.
   - Task 5 tests.
3. **List virtualisation under change.**
   - Scrolling fast through 10 000 rows keeps the live element count bounded (visible rows plus a small buffer).
   - The disposed rows' scopes, elements and layout nodes are freed.
   - Changing the item count while scrolled, including to 0, clamps the offset and never panics.
   - Task 6 tests `ten_thousand_rows_keep_element_count_bounded`, `shrinking_list_clamps_offset`.
4. **Back events in any state.**
   - A back with one screen goes to the platform (the app leaves).
   - A predictive back that is cancelled returns the screen to its place.
   - Back events during a running transition finish or reverse it sensibly, without a crash or a stuck half-screen.
   - Task 7 tests.
5. **Text with mixed scripts.**
   - A string mixing Latin, Japanese, Arabic digits and emoji (including ZWJ sequences and flags) picks a font per run.
   - Line breaking is unchanged across runs.
   - Missing coverage falls back to the next font, then `.notdef`.
   - Colour emoji draw in colour, not as grey boxes.
   - Tasks 8–9 tests.

---

### Task 1: Clipping and cheaper layers in `ui-render`

**Files:**
- Modify:
  - `mobile/crates/ui-render/src/{scene.rs,instances.rs}`;
  - the shaders in `mobile/crates/ui-render/shaders/{common.wgsl,quad.wgsl,shadow.wgsl,glyph.wgsl}`;
  - `mobile/crates/ui-render/src/vulkan/{pipelines.rs,frame.rs}`, as needed for the instance layout;
  - `mobile/crates/ui-core/src/paint.rs`: move layer splitting into the scene (see below).

**Interfaces:**
- Produces:
  - `Scene::push_clip(rect: Rect)` / `Scene::pop_clip()`. The clip stack intersects, and every primitive pushed afterwards carries the current clip rectangle in physical px. No clip means the whole surface.
  - Each instance type gains `clip: [f32; 4]`. Shaders discard fragments outside it. Rounded clips are out of scope; document that.
  - Layer splitting moves into `Scene`: a new layer starts only when a primitive would be drawn under an earlier primitive of a later kind that it overlaps (bounds intersect, clip-adjusted). Otherwise it joins the current layer. A list of cards becomes one or two layers instead of one per card.
  - `Scene::clear` keeps vector capacities, so per-frame allocations stop.
- [ ] **Step 1: Write the failing tests:**
  - `clip_stack_intersects_and_pops`
  - `primitives_carry_the_current_clip`
  - `non_overlapping_cards_share_a_layer`
  - `overlapping_text_then_quad_starts_a_layer`
  - `clear_keeps_capacity`
  - a pipeline test that the instance strides match the WGSL structs
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS. Build the APK and check that the gallery draws exactly as before.
- [ ] **Step 5: List changed files.**

---

### Task 2: Dynamic subtrees and layout-result signals in `ui-core`

**Files:**
- Modify: `mobile/crates/ui-core/src/{view.rs,app.rs,element.rs,paint.rs}`, `mobile/crates/ui-layout/src/tree.rs` (`set_children` in O(k)).

**Interfaces:**
- Produces:
  ```rust
  impl BuildCx<'_> {
      /// Children of `parent` rebuilt whenever `build` re-runs (it is an effect). Elements from
      /// the previous run are disposed before the new ones are created.
      pub fn dyn_children(&mut self, parent: ElementId, build: impl FnMut(&mut BuildCx) -> Vec<ElementId> + 'static);
      /// Keyed children: one child per key; children whose key stays are kept (their scope lives
      /// on), new keys build, gone keys dispose; order follows `keys`.
      pub fn keyed_children<K: Eq + Hash + Clone + 'static>(&mut self, parent: ElementId, keys: impl Fn() -> Vec<K> + 'static, build: impl FnMut(&mut BuildCx, &K) -> ElementId + 'static);
      /// The element's last layout frame in dp, as a signal; updated after each layout.
      pub fn frame_signal(&mut self, e: ElementId) -> Signal<LayoutFrame>;
  }
  impl App { pub fn invalidate(&mut self); }   // repaint everything at the next frame (new surface)
  ```
  - `App::frame` does layout. It then publishes changed frame signals, flushes and re-lays out, at most 3 rounds per frame. After that it stops and sets `DrawnFrame::effects_capped`.
  - `set_children` is O(k): a generation-stamped mark replaces `contains`, and the ancestor walk runs once per call, not once per child.
  - `platform-android`'s 0×0 viewport trick is replaced by `invalidate()`.
- [ ] **Step 1: Write the failing tests:**
  - `dyn_children_rebuild_and_dispose_old`
  - `keyed_children_keep_surviving_scopes` (a signal inside a kept child keeps its value)
  - `keyed_reorder_moves_without_rebuild`
  - `frame_signal_updates_after_layout`
  - `layout_feedback_is_bounded` (a binding that grows with its own width stops after 3 rounds)
  - `set_children_large_is_linear` (10 000 children build in under a fixed operation count, measured with a counter rather than time)
  - `invalidate_repaints_everything`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: Frame clock, springs and tweens

**Files:**
- Create: `mobile/crates/ui-core/src/anim.rs`
- Modify: `mobile/crates/ui-core/src/{app.rs,lib.rs}`

**Interfaces:**
- Produces:
  ```rust
  pub struct SpringSpec { pub stiffness: f32, pub damping_ratio: f32 }   // presets: SpringSpec::SNAPPY (stiffness 700, ratio 1.0), ::GENTLE (300, 0.85), ::BOUNCY (400, 0.6)
  pub fn spring(target: impl Fn() -> f32 + 'static, spec: SpringSpec) -> Memo<f32>;   // follows its target; keeps velocity when the target changes mid-flight
  pub struct Tween { pub duration_ms: f32, pub easing: Easing }   // Easing: Linear, EaseOut (cubic), EaseInOut (cubic), Standard (Material 0.2,0 0,1)
  pub fn tween(target: impl Fn() -> f32 + 'static, t: Tween) -> Memo<f32>;
  pub fn frame_time() -> Signal<i64>;   // ns, set by App::frame(now) before flushing
  impl App { pub fn next_deadline_ns(&self) -> Option<i64>; }   // earliest timer (long press, delayed press); the host schedules a frame for it
  pub fn after(delay_ms: f32, f: impl FnOnce() + 'static);   // a one-shot timer owned by the current scope
  ```
  - While any spring or tween has not settled, `DrawnFrame::wants_next` is true.
  - A spring is settled when |x − target| < 0.01 and |v| < 0.01 per second; it then snaps to the target.
  - Integrate with a fixed 4 ms substep for stability, capped at 64 ms per frame, so a stalled frame does not explode the spring.
  - The time step comes from the `frame(now_ns)` difference only.
- [ ] **Step 1: Write the failing tests:**
  - `spring_settles_to_target_and_stops_wanting_frames`
  - `spring_retarget_keeps_velocity`
  - `critically_damped_never_overshoots`
  - `bouncy_overshoots_then_settles`
  - `tween_follows_easing_curve` (sampled points)
  - `stalled_frame_is_capped`
  - `timer_fires_at_deadline_and_reports_next_deadline`
  - `timer_disposed_with_scope_never_fires`
  - `idle_app_wants_no_frames`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 4: Gesture arena

**Files:**
- Create: `mobile/crates/ui-core/src/gesture/{mod.rs,arena.rs,recognizers.rs,velocity.rs}`
- Modify:
  - `mobile/crates/ui-core/src/{app.rs,input.rs,view.rs}`;
  - `mobile/crates/platform-android/src/{host.rs,lib.rs}` and `MainActivity.kt` / `NativeBridge.kt`: historical samples are sent as `Move` events with their own times, in order, before the current sample.

**Interfaces:**
- Produces:
  ```rust
  pub enum Axis { Horizontal, Vertical, Both }
  pub struct PanEvent { pub phase: PanPhase /* Start, Update, End, Cancel */, pub dx: f32, pub dy: f32 /* dp since start */, pub vx: f32, pub vy: f32 /* dp/s, at End */ }
  impl BuildCx<'_> {
      pub fn on_pan(&mut self, e: ElementId, axis: Axis, f: impl FnMut(PanEvent) + 'static);
      pub fn on_long_press(&mut self, e: ElementId, f: impl FnMut() + 'static);   // 500 ms, within slop
      pub fn scrollable(&mut self, e: ElementId);   // marks a scroll container: presses below it are delayed
  }
  ```
  How the arena works:
  - On Down, every recognizer on the hit path (target to root) joins the arena.
  - A pan claims when movement passes the 8 dp slop along its axis; the innermost matching axis wins. Others are rejected and get `on_press(false)` with no tap.
  - Tap wins on Up within slop if nothing claimed.
  - Long press wins at 500 ms within slop (a timer from Task 3).
  - Inside a `scrollable`, `on_press(true)` is delayed by 100 ms, or until Up for a quick tap, so a drag never flashes a highlight.
  - The velocity tracker uses the last 100 ms of samples (least squares on position over time), with time from `PointerEvent.time_ns`.
  - `on_tap` / `on_press` keep their M2a behaviour when no other recognizer is in the arena.
- [ ] **Step 1: Write the failing tests:**
  - `vertical_drag_on_row_scrolls_not_taps`
  - `tap_inside_scroll_fires_after_release`
  - `press_highlight_delayed_inside_scrollable`
  - `horizontal_swipe_wins_over_vertical_scroll`
  - `long_press_fires_and_cancels_tap`
  - `velocity_from_samples` (exact numbers for a uniform-speed stream)
  - `historical_samples_routed_in_order` (host)
  - `cancel_mid_pan_sends_pan_cancel`
  - `nested_same_axis_inner_wins`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 5: `scroll_view` with fling, overscroll and culling

**Files:**
- Create: `mobile/crates/ui-widgets/src/scroll.rs`
- Modify:
  - `mobile/crates/ui-widgets/src/lib.rs`;
  - `mobile/crates/ui-core/src/paint.rs`: per-element paint translation and clip, and culling of elements fully outside the current clip;
  - `ui-core` `Visual` or a new `BuildCx::bind_transform(e, f: impl Fn() -> (f32, f32))` for a translation in dp.

**Interfaces:**
- Produces:
  ```rust
  pub fn scroll_view<C: Children>(content: C) -> ScrollView;   // vertical; .horizontal() for the other axis
  impl ScrollView { pub fn offset(self, s: Signal<f32>) -> Self; }   // two-way: the caller can read and set it (jump-to)
  ```
  - Content is laid out with an unbounded main axis (`shrink: 0`). The viewport clips its content.
  - The offset is a paint translation, so scrolling never re-lays out.
  - Fling: exponential decay with friction 0.015 per ms, the platform-like default; stop below 20 dp/s.
  - Edges: rubber-band overscroll that resists to at most 25% of the viewport and springs back with `SpringSpec::SNAPPY`.
  - A touch during a fling stops it and does not tap.
  - The offset is clamped when the content or viewport size changes.
  - Hit testing respects clips: a point outside the viewport never hits clipped content.
- [ ] **Step 1: Write the failing tests:**
  - `drag_scrolls_by_finger_distance`
  - `fling_decays_and_stops`
  - `overscroll_resists_and_springs_back`
  - `touch_stops_fling_without_tap`
  - `offset_clamped_on_content_shrink`
  - `clipped_content_not_hit_outside_viewport`
  - `culling_skips_offscreen_elements` (paint counts)
  - `scrolling_does_not_relayout` (count `Measure` calls)
  - `idle_after_settle_wants_no_frames`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 6: `virtual_list` and swipe rows

**Files:**
- Create: `mobile/crates/ui-widgets/src/{list.rs,swipe.rs}`
- Modify: `mobile/crates/ui-widgets/src/lib.rs`

**Interfaces:**
- Produces:
  ```rust
  pub fn virtual_list<V: View + 'static>(len: impl Fn() -> usize + 'static, row_height: f32 /* dp, fixed */, row: impl Fn(usize) -> V + 'static) -> VirtualList;   // uses scroll_view; builds only visible rows plus 4 above and 4 below via keyed_children (key = index)
  impl VirtualList { pub fn offset(self, s: Signal<f32>) -> Self; }
  pub fn swipe_row<V: View>(content: V) -> SwipeRow;   // .on_swipe(Edge::Start | End, f): horizontal pan; past 40% of the width or fast fling → commit (slides out, then f); otherwise springs back
  ```
  - Content height is `len × row_height`. Visible indices come from the offset and the viewport frame signal (Task 2).
  - `len` shrinking clamps the offset; `len == 0` shows an empty list.
  - Variable-height rows are out of scope (fixed height first; document it).
- [ ] **Step 1: Write the failing tests:**
  - `ten_thousand_rows_keep_element_count_bounded` (scroll through all of them in steps; the live count stays ≤ visible + 8 rows' worth)
  - `rows_built_at_correct_positions`
  - `shrinking_list_clamps_offset`
  - `empty_list`
  - `row_scope_state_survives_small_scroll` (keyed reuse)
  - `swipe_past_threshold_commits`
  - `short_swipe_springs_back`
  - `swipe_and_vertical_scroll_arbitrate`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 7: Screen stack with predictive back

**Files:**
- Create: `mobile/crates/ui-widgets/src/nav.rs`
- Modify:
  - `mobile/crates/ui-core/src/{app.rs,input.rs}`: `BackEvent`, and `App::back(BackEvent) -> bool` (false means "not handled; let the platform finish").
  - `mobile/crates/platform-android/src/{host.rs,lib.rs}` and `MainActivity.kt` / `NativeBridge.kt`:
    - API 34+: `OnBackAnimationCallback`, sending Started, Progressed(progress, edge), Cancelled and Invoked;
    - API 33: `OnBackInvokedCallback` (Invoked only);
    - API 30–32: `onBackPressed`.
    - The callback is enabled only while Rust reports that a screen can be popped, so a back on the root screen leaves the app normally.

**Interfaces:**
- Produces:
  ```rust
  pub enum BackEvent { Started { from_left: bool }, Progress { fraction: f32 }, Cancelled, Invoked }   // non_exhaustive
  pub struct Navigator { .. }   // Copy handle
  pub fn navigator(root: impl Fn() -> Box<dyn View> + 'static) -> (Navigator, impl View);
  impl Navigator { pub fn push(&self, screen: impl FnOnce() -> Box<dyn View> + 'static); pub fn pop(&self) -> bool; pub fn depth(&self) -> usize; pub fn can_pop(&self) -> Signal<bool>; }
  ```
  - A push slides the new screen in from the end edge, with a spring and the old screen dimmed.
  - A pop reverses that.
  - A predictive back follows `fraction`:
    - the top screen scales to 90% and shifts toward the swipe edge;
    - Cancelled springs back;
    - Invoked pops.
  - Each screen lives in its own scope; popping disposes it after the exit animation.
  - Input to a screen that is animating out is ignored.
  - The host tells Kotlin whether back is handled through `nativeFrame`'s return flags, or a separate `nativeCanGoBack` read after each frame.
- [ ] **Step 1: Write the failing tests:**
  - `push_then_pop_disposes_screen_after_animation`
  - `back_on_root_not_handled`
  - `predictive_back_progress_then_cancel_restores`
  - `predictive_back_invoked_pops`
  - `back_during_push_animation_is_sane`
  - `input_ignored_on_exiting_screen`
  - host tests that back events map from JNI values with validation
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 8: System font fallback in `ui-text`

**Files:**
- Create: `mobile/crates/ui-text/src/{fallback.rs,fonts_xml.rs}`
- Modify:
  - `mobile/crates/ui-text/src/{lib.rs,shape.rs,wrap.rs,layout.rs,font.rs}`;
  - `mobile/crates/ui-core/src/app.rs`, only if the `TextPainter` constructor changes;
  - `mobile/crates/platform-android/src/lib.rs`: the host reads `/system/etc/fonts.xml` and the font files, then passes them in.

**Interfaces:**
- Produces:
  ```rust
  pub struct FontCollection { .. }   // ordered: the primary family, then fallbacks
  impl FontCollection {
      pub fn from_fonts_xml(xml: &str, load: impl FnMut(&str) -> Option<Vec<u8>>) -> Result<Self, TextError>;   // family "sans-serif" first, then the unnamed fallback families in file order, honouring lang= for CJK ordering (ja first when the locale is ja; otherwise the file's order)
      pub fn single(font: Font) -> Self;
  }
  impl TextPainter { pub fn with_collection(c: FontCollection) -> Self; }
  ```
  Behaviour:
  - Itemise each paragraph into runs. A grapheme cluster stays in the first font that covers all its characters; spaces and punctuation join the run they are in.
  - Shape each run with its font and join the runs before line breaking. Wrapping, ellipsis and grapheme rules are unchanged.
  - Glyph keys carry the font id.
  - Fonts are loaded lazily: a fallback font's bytes are read and parsed the first time a character needs it, so start-up memory stays low.
  - `fonts.xml` parsing handles the Android 12–15 format: `<family name=… lang=… variant=…>` with `<font weight style index>` children and `<alias>`. Comments and unknown attributes are ignored. A malformed file falls back to the primary font only.
- [ ] **Step 1: Write the failing tests:**
  - against a checked-in `fonts.xml` fixture that mimics Android 14, with test fonts from the repo (MPLUS1p covers Japanese):
    - `parses_families_and_fallback_order`
    - `itemises_latin_and_japanese_runs`
    - `cluster_never_split_across_fonts`
    - `missing_coverage_falls_back_then_notdef`
    - `lazy_loading_reads_fallback_only_when_needed`
    - `malformed_xml_uses_primary_only`
  - `wrap_across_runs_keeps_break_rules`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS. Record the `.so` delta.
- [ ] **Step 5: List changed files.**

---

### Task 9: Colour emoji

**Files:**
- Modify:
  - `mobile/crates/ui-text/src/{atlas.rs,layout.rs}`: a second, RGBA atlas, created on the first colour glyph (spec §4.3);
  - `mobile/crates/ui-render/src/{scene.rs,backend.rs,instances.rs}`, `shaders/glyph.wgsl` or a new `color_glyph.wgsl`, and `vulkan/{atlas_texture.rs,pipelines.rs,frame.rs}`.

**Interfaces:**
- Produces:
  - `Scene::push_color_glyph(ColorGlyph { bounds, uv, clip })`, a new batch kind drawn in the glyph slot of a layer.
  - `TextureUpload` gains a target: grey atlas or colour atlas.
  - Rasterise colour glyphs with swash's `Source::ColorBitmap` (CBDT/sbix PNG) and `Source::ColorOutline` (COLR v0), in that order.
  - If the device emoji font is only COLRv1, which swash 0.2 may not draw: check which emoji fonts the phone's `fonts.xml` lists (the maintainer can run `adb shell cat /system/etc/fonts.xml`), prefer a CBDT legacy emoji font when one is listed, and otherwise draw monochrome outlines and report the gap. Never draw grey boxes silently.
- [ ] **Step 1: Write the failing tests:**
  - with a small checked-in CBDT test font if one with a permissive licence is available, otherwise a synthetic bitmap path test:
    - `color_glyph_goes_to_rgba_atlas`
    - `rgba_atlas_created_lazily`
    - `mixed_text_emits_both_glyph_kinds`
  - a pipeline stride test
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS. Build the APK.
- [ ] **Step 5: List changed files.**

---

### Task 10: Gallery pages and the phone build

**Files:**
- Modify: `mobile/crates/ui-gallery/src/{lib.rs,tests.rs}` (pages may split into modules), `mobile/crates/platform-android/src/host.rs`, `mobile/README.md`, spec §4.3 measured column.

**Interfaces:**
- Produces: the gallery becomes a `Navigator` app.
  - The home screen is a scrolling page with the M2a cards (now scrollable, so landscape works) and links to these pages:
    - **List:** 10 000 rows ("Row 1 … Row 10000", with a second line). Rows are tappable, and swipe-to-delete removes a row (the count updates).
    - **Gestures:** a draggable card with springy release, a long-press target, and a tap counter.
    - **Motion:** spring presets side by side and a tween easing demo.
    - **Text:** Latin, Japanese, Arabic numerals, emoji with ZWJ and flags, and long mixed paragraphs.
  - The footer stats line stays.
- [ ] **Step 1: Write the failing tests:**
  - `home_scrolls_in_landscape`
  - `list_page_builds_bounded_rows`
  - `navigate_to_each_page_and_back`
  - `swipe_delete_updates_count`
  - `text_page_uses_fallback_fonts` (with the test collection)
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** **Step 4: Run.** Expected: PASS.
- [ ] **Step 5: Build the APK:**
  1. Run `./scripts/build-android.sh release --allow-screenshots` and copy the result to `~/Downloads/memento-m2b-gallery.apk`.
  2. Record the `.so` size against the 2,482,672-byte M2a baseline.
  3. Write a short "what to check on the phone" list in the report: list fling smoothness and the footer time while flinging, predictive back with the system gesture, rotation, Japanese and emoji text, and swipe-delete.
- [ ] **Step 6: List changed files.**

---

## Execution notes (2026-11-11)

All 10 tasks were built and reviewed task by task. Task 10's review was folded into the whole-milestone review. One final fix wave followed, then a clean re-review. `cargo test --workspace`: 668 passed, 0 failed, 1 ignored (a test that needs a system emoji font). fmt and clippy (`-D warnings`, also for arm64) are clean; the release APK is `~/Downloads/memento-m2b-gallery.apk`. Stripped arm64 `.so`: 2,902,976 B (+0.42 MB over M2a). Release scroll cost on the Mac while flinging the 10 000-row list: about 23 µs per frame. Still to do on the phone: the list fling's frame time, predictive back, colour emoji (COLRv1-only phones show monochrome outlines and log `warning=EmojiWithoutColor`), and rotation.

### Decisions taken during execution

- **Fling.** The plan's "exponential decay, friction 0.015 per ms" was a plan defect: 0.015 is Android's scroll friction inside OverScroller's spline. The fling now follows that spline (DECELERATION_RATE ln 0.78 / ln 0.9, INFLEXION 0.35, physical coefficient from ppi). Density cancels out, so it works in dp. An edge crossing hands the velocity at the crossing time to the SNAPPY overscroll spring.
- **Animation values.** They are runtime-owned `Animated` handles stepped by `App::frame`, not memos (memos must stay pure). Timers set outside a frame anchor at the next frame. Clock and event-time jumps of more than 10 s back or 1 day ahead start a new base.
- **Gestures.**
  - The arena collects recognizers along the hit path. The innermost predominant-axis pan wins. Long press fires at 500 ms; presses inside a scrollable are delayed 100 ms.
  - Release velocity uses Move samples only, with a 40 ms "stopped" rule.
  - Panics in gesture actions are caught per action and the first is re-raised.
  - Handlers run in the scope they were registered in and are skipped once that scope is dead.
- **Layers.** Splitting is overlap-based inside `Scene`, so the gallery needs 6 layers instead of 12. Primitives entirely outside their clip are never stored, and culling uses the shadows' 3σ reach.
- **Scroll viewport.** It is `flex: 1 1 0` by default, with `.fit()` and `.extent(dp)` as options, so it never squeezes its siblings or builds every row.
- **Lists.** `virtual_list` keys rows by index, or by `.key(|i| K)` so rows follow their items. A swipe-committed row that its handler keeps springs back; a fast fling back cancels the commit.
- **Navigator.**
  - A back during a push reverses from the current position.
  - `BackEvent::Started { edge: BackEdge }` covers Left, Right and None (Android 16 three-button nav).
  - The 90% predictive-back scale is deferred; it needs the renderer to scale glyphs.
- **Fonts.**
  - Fallback is read from `/system/etc/fonts.xml` with script hints (CJK, emoji, `und-<Script>`), so a first CJK character or emoji reads one file.
  - Locale tags prefer zh-Hant for TW, HK and MO.
  - Coverage is computed through a bounded bitset.
- **Colour emoji.**
  - A lazy RGBA atlas (1 to 4 MiB) with its own pipeline.
  - swash's bitmap scaler already filters premultiplied, so no fringe fix was needed; a test guards it.
  - COLRv1-only fonts draw monochrome outlines.
- **Android host.**
  - Replaced the 0×0 viewport trick with `App::invalidate()`.
  - Uploads both atlases.
  - Schedules frames at timer deadlines (`nativeNextDeadlineNanos`) and enables the back callback from `nativeCanGoBack`.
  - Sends historical touch samples with nanosecond times on API 34+.

### Parked

- **Rendering and gestures.**
  - Frames run every vsync while a won pan or a press is held still.
  - Scene and per-frame allocations are not reused.
  - A still touch during an overscroll bounce lets the bounce finish (needs an `on_up`).
- **Navigation.** The 90% predictive-back scale, `back_targets` pruning and nested navigators, and the push-during-pop jump.
- **Fonts.**
  - The cmap coverage walk's CPU time is unbounded for a malicious font (before any `/data/fonts` read).
  - A ZWJ in Indic text costs one extra emoji-file read.
  - A generic `FontCollection` constructor for desktop and open source.
  - No bidi: Arabic is laid out left to right.
- **Gallery.** The List page builds 10 000 items when opened.
- **Proof.** The milestone proof ("a 10 000-row list scrolls smoothly on the phone") waits on the maintainer's phone run.

### After the maintainer's phone test (2026-11-11)

- Every page works on the POCO X8 Pro. The footer showed UI 0.12–0.53 ms and GPU 0.15–0.48 ms on idle and interactive pages, and UI 0.45 ms + GPU 0.40 ms while scrolling the list.
- **Alignment fixes** (gallery only), each with a test that fails on the old values:
  - the top bar uses the cards' 16 dp side margin, so Back lines up (`back_button_lines_up_with_the_cards`);
  - list rows use 16 dp side padding, like the header line (`list_rows_line_up_with_the_header_line`);
  - the long-press target uses `surface_pressed`, not the page background.
  - `Flex::padding_xy` was added in ui-widgets (with a test).
- **Not a bug:** the gap above the Home title in one screenshot was the rubber-band pull; the layout puts the title 16 dp below the safe area, like the top bars.
- **Open, Important:** the phone's only emoji fonts are `NotoColorEmoji.ttf` (COLRv1 only, with empty base outlines) and `NotoColorEmojiFlags.ttf` (bitmap, so flags draw). No legacy bitmap emoji font exists, so every emoji except flags draws as nothing. COLRv1 rendering (paint graph: layers, solid and linear/radial/sweep gradients, transforms, composite modes) needs its own task. Candidates: implement it on swash/zeno outlines in ui-text, or use the `skrifa` COLRv1 painter (a new dependency, which needs approval and a size check).
