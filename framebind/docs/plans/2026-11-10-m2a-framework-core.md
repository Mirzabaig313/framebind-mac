# Milestone 2a: framework core (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The first real layer of our UI framework, ending in a widget gallery you can tap through on the phone. It provides:
- fine-grained signals;
- an element tree built once;
- our own flexbox subset;
- wrapped text;
- tap and press handling;
- light and dark theme tokens;
- basic widgets.

**Architecture:** Five new crates:
- `ui-core` (reactive runtime, element tree, paint, hit testing, pointer input);
- `ui-layout` (flexbox subset);
- `ui-widgets` (theme tokens and widgets);
- `ui-gallery` (the demo app);
- an extension of `ui-text` (measured and wrapped text layout).

The dependency rule is spec §3, extended:
- `ui-gallery → ui-widgets → ui-core → {ui-layout, ui-text} → ui-render`;
- `platform-android → ui-gallery, ui-core, ui-render`.

The `ui-*` crates know nothing about Memento or Android. The gallery replaces the M0 demo inside `platform-android`.

**Tech Stack:** Rust 1.99 workspace `mobile/`; existing `ui-render` (Scene of quads, shadows, glyphs; Vulkan backend); `ui-text` (rustybuzz + swash, glyph atlas); new dependency `unicode-linebreak` (UAX #14) and, if grapheme fallback breaking needs it, `unicode-segmentation`. Kotlin shell (AGP 9.5.1).

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §3 (crates and dependency rule), §4.1–4.3 (threads, frame pipeline, budgets), §5 (framework model), §9 row 2a.

## Global Constraints

### Crates and dependencies

- **Dependency direction:** one way only, as in the Architecture line. `ui-*` crates never mention Memento, Android, JNI or `memento-core`. Platform input arrives as plain structs.
- **Unsafe code:** every new crate is `#![forbid(unsafe_code)]`.
- **New dependencies:**
  - pin exact versions (`=x.y.z`) in `mobile/Cargo.toml` `[workspace.dependencies]`, with a comment saying why;
  - use a permissive licence;
  - the release must be at least 2 weeks old;
  - no async runtime, no `Rc<RefCell<…>>` in public APIs.
- **APK size:** measure the stripped arm64 `.so` (`libmemento_android.so`) before and after the milestone, and flag growth over 1 MB (spec §4.3).
- **Release logging:** none, except the existing frame-stats line.

### Units and threading

- **Units:** layout and style are in logical pixels (dp). Paint multiplies by the viewport `scale` (Android `DisplayMetrics.density`) into physical pixels for the `Scene`. Text is shaped and rasterised at physical size, so it stays sharp.
- **Threading (spec §4.1):** the reactive runtime, element tree, layout and paint run on the UI thread only. Handles are `Copy` and `!Send`, enforced with a `PhantomData<*const ()>` marker.

### Framework behaviour

- **No frame without a reason (spec §4.2):** `App::frame` reports whether another frame is wanted. It wants one only while something is dirty or a press is in progress (animation arrives in 2b).
- **Robustness:**
  - no panics on any input from the platform (sizes of 0, NaN, huge values, events in any order);
  - clamp and ignore instead;
  - `NaN` never reaches a `Scene`.

### Checks and output

- Checks from `mobile/`: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Android: `./scripts/build-android.sh release --allow-screenshots`. The phone check is done by the maintainer.
- No commits. Each task ends by listing the files it changed.
- Disk space on the Mac is low (about 2 GB). Never create extra target directories. If a build fails with "No space left", run `cargo clean` in `mobile/` once and say so.

## Review Focus

1. **Re-entrant signal writes.** An effect or handler that sets a signal it (or a sibling) reads must not panic on a borrow and must not loop forever. Updates during a flush are queued and processed afterwards, with an iteration cap that logs a fixed warning kind and stops. Task 1 tests `set_inside_effect_runs_once_more` and `effect_cycle_is_capped`.
2. **Disposal.** When a scope is disposed (an element removed), its signals, effects and event handlers are gone. A press that started on a removed element ends without calling its handler. Tasks 1 and 4 tests `disposed_scope_frees_signals_and_effects` and `tap_on_element_removed_during_press_is_dropped`.
3. **Degenerate layout input.** Zero or negative available size, percentages of an unknown size, `min > max`, and children larger than the parent give finite, non-negative frames with no `NaN`. Task 2 tests.
4. **Hard text.** These lay out without panics:
   - an empty string, or whitespace only;
   - a single word wider than the box (it breaks between graphemes);
   - combining marks and emoji (never split inside a grapheme);
   - CJK (UAX #14 breaks between ideographs);
   - `max_lines` with an ellipsis.

   Task 3 tests.
5. **Pointer streams in any order.** The following never panic and never fire a tap:
   - `Up` without `Down`;
   - `Move` after `Cancel`;
   - a second pointer while one is down (ignored in 2a);
   - movement beyond the 8 dp slop.

   Task 4 tests.

---

### Task 1: `ui-core` reactive runtime

**Files:**
- Create: `mobile/crates/ui-core/Cargo.toml`, `src/lib.rs`, `src/reactive/{mod.rs,runtime.rs,signal.rs,memo.rs,effect.rs,scope.rs}`
- Modify: `mobile/Cargo.toml` (workspace member)

**Interfaces:**
- Produces:
  ```rust
  pub struct Runtime { .. }                 // owns the arena; one per App; UI thread only
  impl Runtime { pub fn new() -> Self; pub fn enter<R>(&self, f: impl FnOnce() -> R) -> R; pub fn flush(&self) -> FlushReport }
  pub struct FlushReport { pub effects_run: u32, pub capped: bool }
  pub struct Scope(..);                      // Copy; owns signals/effects/child scopes created inside it
  pub fn create_scope(parent: Option<Scope>) -> Scope; impl Scope { pub fn run<R>(self, f: impl FnOnce() -> R) -> R; pub fn dispose(self) }
  pub struct Signal<T: 'static>(..);         // Copy, !Send; generational id
  pub fn signal<T: 'static>(value: T) -> Signal<T>;
  impl<T> Signal<T> { pub fn get(&self) -> T where T: Clone; pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R; pub fn get_untracked(&self) -> T where T: Clone; pub fn set(&self, v: T); pub fn update(&self, f: impl FnOnce(&mut T)); pub fn is_alive(&self) -> bool }
  pub struct Memo<T: 'static>(..);           // Copy; recomputes lazily when a dependency changed; notifies only if the value changed (T: PartialEq)
  pub fn memo<T: PartialEq + 'static>(f: impl Fn() -> T + 'static) -> Memo<T>;
  pub fn effect(f: impl FnMut() + 'static);  // runs once now, then after each flush in which a dependency changed
  pub fn untrack<R>(f: impl FnOnce() -> R) -> R;
  ```
  Rules:
  - Reading inside an effect or memo subscribes it.
  - `set` marks dependents dirty; effects run at `flush()`, in creation order, each at most once per round.
  - Writes made during a flush schedule another round; the cap is 32 rounds, after which `capped = true` and the rest is dropped.
  - Accessing a disposed signal panics with the fixed message `"signal used after its scope was disposed"`. Use `is_alive` to check first.
  - Calling any of these outside `Runtime::enter` panics with a fixed message.

- [ ] **Step 1: Write the failing tests:**
  - `effect_runs_on_change_only`
  - `memo_skips_unchanged_values`
  - `set_inside_effect_runs_once_more`
  - `effect_cycle_is_capped`
  - `untrack_does_not_subscribe`
  - `disposed_scope_frees_signals_and_effects` (an arena slot is reused, and the old handle's `is_alive` is false)
  - `child_scope_disposed_with_parent`
  - `effects_run_in_creation_order`
  - `signal_is_not_send` (a `compile_fail` doctest)
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement.** The arena behind a thread-local pointer is set by `enter` and holds generational slots, with `RefCell` only inside the runtime and borrows never held across user callbacks. **Step 4: Run.** Expected: PASS, plus clippy.
- [ ] **Step 5: List changed files.**

---

### Task 2: `ui-layout` flexbox subset

**Files:**
- Create: `mobile/crates/ui-layout/Cargo.toml`, `src/{lib.rs,style.rs,tree.rs,flex.rs}`
- Modify: `mobile/Cargo.toml`

**Interfaces:**
- Produces:
  ```rust
  pub enum Dimension { Auto, Px(f32), Percent(f32) }   // Percent of the parent's content box; Auto if that is unknown
  pub enum Direction { Row, Column }
  pub enum Align { Start, Center, End, Stretch }       // cross axis (align_items / align_self)
  pub enum Justify { Start, Center, End, SpaceBetween, SpaceAround, SpaceEvenly }
  pub enum Position { Relative, Absolute }              // Absolute: placed by inset within the parent's padding box; ignored by flex flow
  pub struct Edges { pub top: f32, pub right: f32, pub bottom: f32, pub left: f32 }
  pub struct LayoutStyle { direction, gap: f32, padding: Edges, margin: Edges, width/height/min_width/min_height/max_width/max_height: Dimension, grow: f32, shrink: f32, basis: Dimension, align_items: Align, align_self: Option<Align>, justify: Justify, position: Position, inset: Edges /* Absolute only */ }  // Default = Column, Stretch, Start, shrink 1
  pub struct NodeId(..);
  pub trait Measure { fn measure(&mut self, node: NodeId, max_width: Option<f32>, max_height: Option<f32>) -> (f32, f32); }  // leaves (text)
  pub struct LayoutTree { .. }
  impl LayoutTree {
      pub fn new() -> Self;
      pub fn new_node(&mut self, style: LayoutStyle, measured_leaf: bool) -> NodeId;
      pub fn set_style(&mut self, n: NodeId, s: LayoutStyle);   // marks n and its ancestors dirty
      pub fn mark_dirty(&mut self, n: NodeId);                  // e.g. its text changed
      pub fn set_children(&mut self, n: NodeId, children: &[NodeId]);
      pub fn remove(&mut self, n: NodeId);                      // and its subtree
      pub fn compute(&mut self, root: NodeId, available: (f32, f32), m: &mut dyn Measure);
      pub fn frame(&self, n: NodeId) -> Frame;                  // position relative to the parent's border box
  }
  pub struct Frame { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
  ```
  - Single-line flex (no wrap), following the CSS flexbox resolution order for grow, shrink, basis and min/max clamping, simplified.
  - A clean subtree with unchanged available size reuses its cached frames, and the measure function is not called.

- [ ] **Step 1: Write the failing tests:**
  - `row_with_fixed_children_and_gap`
  - `column_stretch_cross_axis`
  - `grow_distributes_free_space_by_weight`
  - `shrink_respects_min_width`
  - `justify_variants`
  - `align_self_overrides`
  - `padding_and_margin`
  - `percent_of_definite_parent`
  - `percent_of_auto_parent_is_auto`
  - `absolute_child_placed_by_inset_and_not_in_flow`
  - `measured_leaf_wraps_to_available_width` (a fake `Measure`)
  - `degenerate_inputs_give_finite_frames` (zero, negative and NaN available size; `min > max`; children larger than the parent)
  - `clean_subtree_skips_measure` (a counting `Measure`)
  - `remove_frees_subtree`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: `ui-text` measured, wrapped text

**Files:**
- Create: `mobile/crates/ui-text/src/wrap.rs`
- Modify: `mobile/crates/ui-text/src/{lib.rs,layout.rs}`, `mobile/crates/ui-text/Cargo.toml`, `mobile/Cargo.toml` (`unicode-linebreak`, plus `unicode-segmentation` only if needed)

**Interfaces:**
- Consumes: the existing `shape(font, text, px)`, `TextPainter`, `GlyphAtlas`.
- Produces:
  ```rust
  pub struct TextStyle { pub px: f32, pub line_height: f32 /* multiple of px, e.g. 1.3 */, pub max_lines: Option<u32> }
  pub struct TextLayout { pub lines: Vec<TextLine>, pub width: f32, pub height: f32, pub truncated: bool }
  pub struct TextLine { pub range: std::ops::Range<usize> /* byte range in the source */, pub width: f32, pub baseline: f32 /* y from the top */, pub glyphs: Vec<ShapedGlyph> /* x relative to the line start */ }
  impl TextPainter {
      pub fn layout(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> TextLayout;   // physical px
      pub fn draw_layout(&mut self, scene: &mut Scene, layout: &TextLayout, origin: (f32, f32) /* top-left */, color: Rgba);
  }
  ```
  - Breaks at UAX #14 opportunities. Hard breaks (`\n`) are honoured.
  - A segment wider than `max_width` breaks between grapheme clusters, never inside one.
  - Trailing spaces do not count toward the line width.
  - When `max_lines` is hit, the last line is cut at a grapheme boundary so that `…` fits, and `truncated` is set.
  - Left-to-right only in 2a; right-to-left text is shaped but laid out left to right. This is documented, and bidi comes later.
  - One font: the system fallback chain arrives in 2b. Missing glyphs draw as the font's `.notdef`.

- [ ] **Step 1: Write the failing tests** (against the test font from `ui_text`'s existing test helper):
  - `single_line_when_it_fits`
  - `wraps_at_spaces`
  - `hard_break`
  - `long_word_breaks_between_graphemes`
  - `combining_marks_and_emoji_stay_whole`
  - `cjk_breaks_between_ideographs` (break positions only; the glyphs may be `.notdef`)
  - `max_lines_adds_ellipsis_and_truncated`
  - `empty_and_whitespace_only`
  - `trailing_spaces_not_counted`
  - `draw_layout_pushes_glyphs_at_baselines`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5:** Record the stripped arm64 `.so` delta from the new crates (build `platform-android` for `aarch64-linux-android` in release before and after). **List changed files.**

---

### Task 4: `ui-core` element tree, paint, hit testing and pointer input

**Files:**
- Create: `mobile/crates/ui-core/src/{element.rs,view.rs,style.rs,paint.rs,input.rs,app.rs}`
- Modify: `mobile/crates/ui-core/src/lib.rs`, `mobile/crates/ui-core/Cargo.toml` (adds `ui-layout`, `ui-text`, `ui-render`)

**Interfaces:**
- Consumes: Task 1 (`Runtime`, `Scope`, `Signal`, `effect`), Task 2 (`LayoutTree`, `LayoutStyle`, `Measure`), Task 3 (`TextPainter::layout` / `draw_layout`, `TextStyle`).
- Produces:
  ```rust
  pub struct ElementId(..);   // Copy
  pub struct Visual { pub background: Option<Rgba>, pub radii: [f32; 4], pub border: Option<(f32, Rgba)>, pub shadow: Option<ShadowStyle>, pub opacity: f32 }
  pub struct ShadowStyle { pub dy: f32, pub blur: f32, pub color: Rgba }
  pub trait View { fn build(self, cx: &mut BuildCx) -> ElementId; }
  pub struct BuildCx<'a> { .. }   // creates elements in the current scope
  impl BuildCx<'_> {
      pub fn element(&mut self) -> ElementId;
      pub fn text(&mut self, content: impl Fn() -> String + 'static, style: impl Fn() -> (TextStyle, Rgba) + 'static) -> ElementId;
      pub fn set_children(&mut self, parent: ElementId, children: &[ElementId]);
      pub fn bind_layout(&mut self, e: ElementId, f: impl Fn() -> LayoutStyle + 'static);   // reactive: an effect that marks layout dirty
      pub fn bind_visual(&mut self, e: ElementId, f: impl Fn() -> Visual + 'static);        // reactive: marks paint dirty only
      pub fn on_tap(&mut self, e: ElementId, f: impl FnMut() + 'static);
      pub fn on_press(&mut self, e: ElementId, f: impl FnMut(bool) + 'static);
      pub fn env(&self) -> Env;
  }
  pub struct Env { pub dark: Signal<bool>, pub scale: Signal<f32> }   // set by the platform through App
  pub enum PointerEvent { Down { id: u32, x: f32, y: f32 }, Move { id: u32, x: f32, y: f32 }, Up { id: u32, x: f32, y: f32 }, Cancel }  // physical px
  pub struct App { .. }
  impl App {
      pub fn new<V: View>(text: TextPainter, root: impl FnOnce() -> V) -> App;
      pub fn set_viewport(&mut self, width_px: u32, height_px: u32, scale: f32);  // 0 or NaN scale → 1
      pub fn set_dark(&mut self, dark: bool);
      pub fn pointer(&mut self, e: PointerEvent) -> bool;                        // true: a frame is wanted
      pub fn frame(&mut self) -> Option<Frame>;                                  // None when nothing changed since the last frame
      pub fn text_mut(&mut self) -> &mut TextPainter;                            // the host takes atlas uploads
  }
  pub struct Frame { pub scene: Scene, pub clear: Rgba, pub wants_next: bool }
  ```
  Behaviour:
  - **Paint** walks the tree in order. Each element draws its shadow, then its background and border quad, then its text, then its children. All coordinates are logical × scale.
  - **Atlas repack:** if the glyph atlas repacks during a paint (its generation changes), paint once more, as the M0 host does.
  - **Hit testing:** the last painted element under the point that has a tap or press handler wins.
  - **Pointer input:**
    - `Down` captures that element and calls `on_press(true)`.
    - A `Move` beyond 8 dp slop, or a `Cancel`, releases with `on_press(false)` and no tap.
    - `Up` within slop calls `on_press(false)` and then `on_tap`.
    - Pointers other than the first are ignored.
  - **Removal:** an element removed during a press ends the press silently.
  - **Clear colour:** `Frame::clear` is the root element's background, or a default.

- [ ] **Step 1: Write the failing tests** (Scene-level assertions, no GPU):
  - `paints_background_border_shadow_and_text_in_order`
  - `scale_multiplies_coordinates`
  - `visual_change_repaints_without_relayout` (count `Measure` calls)
  - `layout_change_relayouts`
  - `no_frame_when_nothing_changed`
  - `tap_fires_on_up_within_slop`
  - `move_beyond_slop_cancels`
  - `cancel_and_out_of_order_events_never_tap`
  - `second_pointer_ignored`
  - `tap_on_element_removed_during_press_is_dropped`
  - `topmost_handler_wins`
  - `dark_toggle_repaints`
  - `nan_and_zero_viewport_safe`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 5: `ui-widgets` theme and basic widgets

**Files:**
- Create: `mobile/crates/ui-widgets/Cargo.toml`, `src/{lib.rs,theme.rs,containers.rs,text.rs,button.rs}`
- Modify: `mobile/Cargo.toml`

**Interfaces:**
- Consumes: Task 4 (`View`, `BuildCx`, `Visual`, `Env`, `on_tap`, `on_press`), Task 2 styles, Task 3 `TextStyle`.
- Produces:
  ```rust
  pub struct Theme { pub colors: Colors, pub type_scale: TypeScale, pub space: Space, pub radius: Radius }
  pub fn theme(dark: bool) -> Theme;   // fixed light and dark token sets
  // Colors: background, surface, surface_pressed, on_surface, on_surface_muted, primary, on_primary, primary_pressed, outline, danger
  // TypeScale: title (22), headline (18), body (16), label (14), caption (12) in dp, with line heights
  // Space: xs 4, s 8, m 12, l 16, xl 24 dp; Radius: s 8, m 12, l 16, full 999
  pub fn text(content: impl Fn() -> String + 'static) -> Text;   // .style(TypeRole) .color(ColorRole) .max_lines(n)
  pub fn row<C: Children>(c: C) -> Flex; pub fn column<C: Children>(c: C) -> Flex;   // .gap .padding .align .justify .grow .background(ColorRole) .radius .shadow
  pub fn spacer() -> impl View; pub fn divider() -> impl View;
  pub fn card<C: Children>(c: C) -> Flex;           // surface, radius l, a small shadow, padding l
  pub fn button(label: impl Fn() -> String + 'static) -> Button;  // .variant(Filled | Tonal | Text) .on_tap(..); pressed colour while pressed; min height 48 dp (touch target)
  pub trait Children { .. }   // implemented for tuples up to 12 and Vec<impl View>
  ```
  - Colours resolve through `Env.dark`, so switching the theme repaints without rebuilding the tree.
  - Styling methods take theme roles (`ColorRole`, `TypeRole`), not raw values.
  - `.background_rgba` / `.color_rgba` exist for the gallery's swatches only.

- [ ] **Step 1: Write the failing tests:**
  - `button_press_colour_and_tap`
  - `dark_theme_switch_changes_colours_without_rebuild` (the count of build calls is unchanged)
  - `button_min_height_48dp`
  - `card_has_shadow_and_radius`
  - `text_max_lines_ellipsis`
  - `row_and_column_children_tuple_and_vec`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 6: Gallery app on the phone

**Files:**
- Create: `mobile/crates/ui-gallery/Cargo.toml`, `src/lib.rs`
- Modify:
  - `mobile/crates/platform-android/src/{host.rs,lib.rs,Cargo.toml}`: the gallery `App` replaces `demo.rs`; keep `demo.rs` only if tests still need it, otherwise delete it.
  - `mobile/android/app/src/main/java/me/mementosite/app/{MainActivity.kt,NativeBridge.kt}`:
    - `nativeConfig(host, density, dark)` is called at create and on `onConfigurationChanged`;
    - add `uiMode` to the activity's `configChanges` in `AndroidManifest.xml`;
    - pass every pointer with its pointer id, not only the first.
  - `mobile/Cargo.toml`, `mobile/README.md`.

**Interfaces:**
- Consumes: Task 4 `App`, Task 5 widgets.
- Produces: `ui_gallery::root() -> impl View`, a single scrolling-free page that fits a phone screen. It contains:
  - a title;
  - a counter card (a `Signal<u32>`, with "+1" and "Reset" buttons; the number updates without a rebuild);
  - a buttons card (Filled, Tonal, Text);
  - a type-scale card (title, headline, body with a long wrapped sentence, label, caption with `max_lines(1)` and an ellipsis);
  - a theme card ("Follow system", "Light" and "Dark" buttons that override `Env.dark`);
  - a footer showing the frame stats string, refreshed once per second only while frames are drawn.

  The host:
  - feeds `set_viewport` with the physical size and density;
  - feeds `set_dark` from the system `uiMode` unless overridden;
  - feeds `pointer` events;
  - submits `Frame` with the atlas uploads;
  - returns `wants_next`.

- [ ] **Step 1: Write the failing tests:**
  - `gallery_builds_and_paints_at_phone_size` (a Scene is not empty, and nothing is drawn outside the viewport at 1080×2400 px, scale 2.75)
  - `counter_increments_on_tap`
  - `theme_override_wins_over_system`
  - in `platform-android`, host tests updated: `config_change_relayouts`, `touch_routes_pointer_ids`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5: Build the APK:**
  1. Run `./scripts/build-android.sh release --allow-screenshots`.
  2. Record the stripped arm64 `.so` size against the M0 2.2 MB baseline, and flag growth over 1 MB.
  3. Copy the APK to `~/Downloads/memento-m2a-gallery.apk`.
- [ ] **Step 6:** Update spec §4.3's measured column with the `.so` size (frame time comes from the maintainer's phone run). **List changed files.**

---

## Execution notes (2026-11-10)

All 6 tasks were built and reviewed task by task; the whole milestone was then reviewed, one fix wave followed, and a clean re-review closed it. `cargo test --workspace`: 453 passed. fmt and clippy (`-D warnings`, also for the Android target) are clean, and the release APK builds (`~/Downloads/memento-m2a-gallery.apk`). The arm64 `.so` went from 2,234,408 to 2,480,512 bytes (+0.24 MB for the whole milestone). Not yet run on the phone: frame time, the launch theme, font-scale changes and multi-touch are for the maintainer to check.

### Decisions taken during execution

- Layout: `inset` is per-side `Option<f32>` (`Insets`), so pinning both sides stretches, as in CSS. Sizes are capped at `MAX_PX` = 2^23 dp, the last value where f32 resolves whole dp. Overflowing `Justify` falls back to Start, like CSS `safe`.
- Text: a line never breaks inside a shaping cluster (ligature); an ellipsis that does not fit is kept alone and may overflow; `TextStyle` has a `Default` and documents its units.
- Reactive runtime:
  - `create_scope(None)` is a child of the current owner; `create_root_scope`, `Scope::current` and `on_cleanup` exist.
  - A panicking effect neither strands nor starves its siblings: each effect's panic is caught and the first one is re-raised at the end of `flush`.
  - Writes walk every memo below them; a recompute marks only its direct subscribers.
  - Memos must be pure functions of what they read.
- Element tree:
  - The env signals sit in a private scope.
  - `App::update` lets the host write signals.
  - `DrawnFrame` carries `effects_capped`.
  - `App::frame(now_ns)` takes the frame time.
  - `Env` carries `font_scale`.
  - Hit testing takes the topmost element and bubbles up to the nearest handler, so an overlay without handlers blocks the input under it.
  - `PointerEvent` is an extensible struct with kind, phase and time.
- Gallery and host:
  - The system theme goes through `Gallery::set_system_dark` so the in-app override wins.
  - The host sends Cancel on pause, focus loss, surface destroy and before every `ACTION_DOWN`.
  - JNI input is validated in tested Rust.
  - The window theme is `Theme.Memento` (DayNight, no action bar), because the platform has no DayNight NoActionBar theme. An earlier controller edit named one and broke the build; the fix wave corrected it.

### Parked for 2b–2d

- 2b prerequisites:
  - building subtrees after `App::new` (dynamic children inside effects);
  - reactive code that depends on layout results (a list's viewport);
  - clipping in `Scene`;
  - culling in paint;
  - an animating-frame registry and deadlines;
  - historical touch samples;
  - `App::invalidate`;
  - merging layers by overlap (today about one layer per boxed widget after text);
  - reusing per-frame allocations;
  - `set_children` is O(k²).
- 2c: keep each grapheme's x position in `TextLine` (caret, selection, IME rect); a query API for element text layouts.
- 2d: accessibility properties per element; a theme context instead of the global palette.
- Open-source cleanups: the `*_rgba` escape hatches, test fonts loaded from `../website`, ui-render's application name, the slot-reuse inconsistency between layout and elements.
- Smaller items:
  - Status bar icons follow the system theme, not the in-app override.
  - `scripts/measure.sh` and its README flow still describe the M0 demo.
  - Auto min size is 0, not min-content.
  - Reactive minors: recovery from an impure memo waits for the next write; `FlushReport` is lost when a flush re-raises.

### After the maintainer's phone test (2026-11-10)

- Buttons, counter and theme switching worked. Frame time was UI 0.45 ms + GPU submit 0.35 ms; spec §4.3 records it.
- **Rotation drew stretched.**
  - Cause: the first frame after a resize can go to a swapchain of the old size, because Android reports the new extent a moment late. The backend marks the swapchain for recreation "on the next frame", but the idle gallery sends none. M0 hid this because it animated all the time.
  - Fix: `VulkanBackend::stale`/`redraw` and the render thread redraw the last scene, up to 6 times, 16 ms apart, stopping early on a new packet, resize or stop.
  - Tests: `stale_frame_is_redrawn_until_it_matches`, `stale_redraws_are_bounded`, `stale_when_recreating_or_sized_differently`.
- **"+1" button label showed "…".**
  - Cause: flex layout re-measured the text at its final width. That width had gone through dp and back, so it came out a hair below the text's own width, which forced an ellipsis that paint then reused.
  - Fix: `TextContent::measure` gets the same 0.01 px slack as `for_paint`.
  - Test: `snug_button_label_is_not_ellipsised`, across 7 densities × 6 font scales; it failed at 11 combinations before the fix.
