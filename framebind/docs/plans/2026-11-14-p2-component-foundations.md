# P2: Component Foundations Implementation Plan

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** An outside crate can build any widget `ui-widgets` can, including custom-drawn ones, and `ui-widgets` gains the first widgets Memento's sign-in slice needs.

**Architecture:** The renderer gains one primitive (a line segment); `ui-core` gains a canvas element whose paint callback draws through a small `Painter`, an icon element that rasterises a vector outline once into the glyph atlas as a tinted mask, and `announce` for screen readers. `ui-widgets` builds the new widgets only from public API, and an example crate outside it proves an outsider can do the same.

**Tech Stack:** Rust 2024 workspace crates (`ui-render` with WGSL shaders compiled by naga at build time, `ui-text` with `zeno`, `ui-core`, `ui-widgets`, `ui-gallery`), AccessKit. No new Rust dependency. One new third-party asset: Lucide icons (ISC), approved in the spec.

**Spec:** `mobile/docs/specs/2026-11-13-components-plugins-design.md` §5.4 (and §3 anti-goals, §5.5, §6 P2, §7). Read it with this plan.

## Global Constraints

- All paths are under `/Users/mirza/Documents/Memento-/mobile/`.
- **Never commit, stage or stash.** Each task ends by listing the changed files.
- No new Rust or Gradle dependency. `zeno`, `zeroize`, `accesskit` are already dependencies.
- `ui-core`, `ui-text`, `ui-widgets`, `ui-gallery` stay `#![forbid(unsafe_code)]`. New `unsafe` only in `ui-render`'s Vulkan module, each block with a `// SAFETY:` comment stating only what is true.
- No `memento` / `mementosite` in any new framework name (crate, module, type, asset path, doc).
- Every widget in `ui-widgets` takes theme roles (`ColorRole`, `TypeRole`, `Space`, `Radius`), never raw colours or sizes; sets an accessibility role and label by default and works with the keyboard; has a touch target of at least 48 dp; follows dark mode, font scale and the bold-text setting with no rebuild; allocates nothing per frame at rest; has unit tests and a gallery page (spec §5.4, the component contract).
- Glyph and icon pixels are wiped when evicted or freed, as the atlas does today. Nothing is logged that shows text.
- The frame budget holds: on the maintainer's phone the List page fling stays at `frames=120` with `ui_avg_us` under 1,000 (baseline 2026-11-14: 690–840 with the oscillating swipe pattern, 840–950 with the one-way pattern) and settled memory stays within 3 MB of 102 MB PSS and 82 MB GPU memory.
- Checks after every task (from `mobile/`), all must pass:
  ```sh
  cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
  ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" \
    cargo ndk -t arm64-v8a clippy -p platform-android -p ui-render -p gallery-android --all-targets -- -D warnings
  RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps
  cargo deny check
  bash -n scripts/*.sh
  (cd android && ./gradlew :host:testDebugUnitTest)
  scripts/build-android.sh debug
  ```
- No `adb` in any task but Task 8: the maintainer's phone may be in use.
- This shell aliases `cat` to `bat`: write files with the editor tools or `command cat`.

## Review Focus

1. **A canvas that paints nothing, or paints outside its box.** Nothing is drawn outside the element's border box unless the canvas asked not to clip; an empty paint leaves no instance and costs no frame. Tests: Task 2.
2. **Degenerate geometry from an app:** NaN, infinite or negative sizes, widths and radii; a zero-length line; a 10,000-point polyline. Never a panic, a NaN in an instance, or an unbounded allocation. Tests: Tasks 1 and 2.
3. **An icon larger than the atlas, or thousands of distinct icon sizes** (an animation scaling an icon). Oversized icons are refused cleanly; sizes are snapped so the atlas cannot be flooded. Tests: Task 3.
4. **An announcement while no screen reader runs, many at once, or with a secret in it.** Nothing is built or kept while accessibility is off; a burst keeps the latest few and drops the rest; the text is never logged and is wiped when its node leaves the tree handed to the adapter (about 1 s plus one interval after it went out) or when it is dropped. Tests: Task 4.
5. **A dialog or snackbar when the screen it belongs to goes away, or two at once.** Its overlay, focus trap, timers and back handler end with its scope; a second snackbar replaces or queues by a stated rule. Tests: Task 6.

---

## File Structure

| Path | Responsibility |
| --- | --- |
| `crates/ui-render/shaders/line.wgsl`, `src/scene.rs`, `src/instances.rs`, `src/vulkan/{pipelines,frame,ring}.rs` | the line primitive (Task 1) |
| `crates/ui-core/src/canvas.rs` | the canvas element and `Painter` (Task 2) |
| `crates/ui-text/src/icon.rs` | outline → mask in the atlas (Task 3) |
| `crates/ui-core/src/icon.rs` | the icon element and `IconData` (Task 3) |
| `crates/ui-widgets/assets/lucide/` + `src/icons.rs` | the bundled Lucide outlines and their licence (Task 3) |
| `crates/ui-core/src/announce.rs` | `announce` (Task 4) |
| `docs/component-contract.md` | the contract (Task 5) |
| `crates/ui-widgets/src/{progress,snackbar,dialog,icon,icon_button}.rs` | the first widget group (Task 6) |
| `examples/widget-pack/` | the outsider's proof (Task 7) |
| `crates/ui-gallery/src/{drawing,widgets}.rs` | gallery pages (Tasks 2, 3, 6, 7) |
| `crates/ui-layout/src/{style,flex,tree,lib}.rs` | row wrap: `FlexWrap`, `LayoutStyle::wrap` (Task 2b, added in execution) |
| `crates/ui-widgets/src/containers.rs`, `crates/ui-gallery/src/home.rs` | `Flex::wrap`; the home screen's Pages card as one wrapping row (Task 2b) |
| `vendor/accesskit_android/` (`src/node.rs`, `PATCHES.md`) | "label, value" content descriptions for non-text nodes (Task 7 review, added in execution) |

---

### Task 1: A line primitive in the renderer

**Files:** `crates/ui-render/shaders/line.wgsl` (new), `crates/ui-render/src/scene.rs`, `src/instances.rs`, `src/vulkan/pipelines.rs`, `src/vulkan/frame.rs`, `src/vulkan/ring.rs`, `build.rs` if it lists shaders; tests beside each.

**Interfaces:**
- Produces:
  ```rust
  /// A straight segment with round caps, in physical px.
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Line { pub from: Point, pub to: Point, pub width: f32, pub color: Rgba }
  impl Scene { pub fn push_line(&mut self, l: Line); }
  pub enum Kind { Shadow, Quad, Line, Glyph, ColorGlyph }   // Line draws in scene order like the others
  ```
  Use the crate's existing point type if it has one; otherwise two `[f32; 2]`. Antialiased by distance to the segment in the fragment shader (a capsule), 1 px feather, premultiplied like `quad.wgsl`. Clips apply as for quads.
- `push_line` drops a line whose endpoints, width or colour are not finite, whose width is ≤ 0, or whose colour alpha is 0; a zero-length line draws a dot of diameter `width`. Width is clamped to 4,096 px.
- `ring::ARRAYS` becomes 5 and the instance ring packs lines; the ring's size and overflow warning behave as today.

- [ ] **Step 1: Write failing tests**: `scene.rs`: `a_line_is_batched_in_scene_order` (quad, line, quad → three batches of kinds Quad, Line, Quad), `a_line_respects_the_clip`, `bad_lines_are_dropped` (NaN endpoint, infinite width, width 0, alpha 0 → no instance), `a_zero_length_line_is_kept`, `width_is_clamped`; `ring.rs`: `lines_are_packed_after_quads_with_their_stride`; the shader-validation test the crate already has for the other shaders, extended to `line.wgsl`.
- [ ] **Step 2: Run** `cargo test -p ui-render` and see them fail.
- [ ] **Step 3: Implement** the instance type (`bytemuck::Pod`, 16-byte aligned like the others), the shader, the pipeline (copy the quad pipeline's blend and vertex setup), and the draw call in `frame.rs`.
- [ ] **Step 4: Run the tests and the global checks** (the NDK clippy compiles the Vulkan code).
- [ ] **Step 5: List the changed files.** Say that the look on a device is checked in Task 8.

---

### Task 2: The canvas element and `Painter`

**Files:** `crates/ui-core/src/canvas.rs` (new), `src/element.rs`, `src/paint.rs`, `src/view.rs`, `src/lib.rs`; `crates/ui-gallery/src/drawing.rs` (new page "Drawing"), `home.rs`, `lib.rs`; tests in `crates/ui-core/src/tests.rs` or `canvas/tests.rs`, and `ui-gallery` tests.

**Interfaces:**
- Consumes: `Scene::push_quad`, `push_shadow`, `push_line` (Task 1), `push_clip`/`pop_clip`, the text painter the paint walk already uses.
- Produces:
  ```rust
  /// Draws into an element's box. Coordinates are dp, with (0, 0) at the box's top-left; the
  /// painter converts to px, applies the element's opacity and transform, and clips to the box.
  pub struct Painter<'a> { /* scene, text painter, origin, scale, opacity, size */ }
  impl Painter<'_> {
      pub fn size(&self) -> (f32, f32);                         // the box, in dp
      pub fn fill_rect(&mut self, rect: Rect4, radii: [f32; 4], color: Rgba);
      pub fn stroke_rect(&mut self, rect: Rect4, radii: [f32; 4], width: f32, color: Rgba);
      pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Rgba);
      pub fn polyline(&mut self, points: &[(f32, f32)], width: f32, color: Rgba);   // at most 4,096 points; the rest are ignored
      pub fn shadow(&mut self, rect: Rect4, radii: [f32; 4], style: ShadowStyle);
      pub fn text(&mut self, text: &str, at: (f32, f32), style: &TextStyle, color: Rgba);   // one line, no wrap
      pub fn with_clip(&mut self, rect: Rect4, f: impl FnOnce(&mut Painter<'_>));
  }
  impl BuildCx {
      /// An element that paints with `paint`. `paint` re-runs when a signal it read changes
      /// (a repaint, never a relayout) and whenever the element is painted after its size,
      /// the theme or the scale changed.
      pub fn canvas(&mut self, style: LayoutStyle, paint: impl Fn(&mut Painter<'_>) + 'static) -> ElementId;
  }
  ```
  `Rect4` stands for the crate's existing dp rectangle type (`(x, y, w, h)` if it has none; name it `PaintRect`). Colours passed to the painter are final colours: a widget resolves theme roles before calling it, inside the paint closure, so a theme switch repaints.
- Every method drops non-finite or negative geometry instead of panicking; an alpha of 0 draws nothing.
- The canvas is a leaf for layout and has no accessibility role by itself; the caller sets `semantics` on it.
- The paint callback runs inside the paint walk: it must not create or set signals (a debug assertion, the same rule bindings have).

- [ ] **Step 1: Write failing tests**: `a_canvas_paints_in_its_box_in_dp` (a 100 × 50 dp canvas at scale 2 with `fill_rect(0,0,10,10)` → one quad at the element's px origin, 20 × 20 px), `a_canvas_is_clipped_to_its_box`, `a_canvas_repaints_when_a_signal_it_read_changes_and_requests_no_layout` (layout pass count unchanged), `an_empty_paint_draws_nothing`, `bad_geometry_is_dropped` (NaN, infinity, negative width → no instance, no panic), `a_polyline_is_capped_at_4096_points`, `opacity_and_transform_apply_to_what_a_canvas_draws`, `painter_text_draws_glyphs_at_the_position`, `a_steady_canvas_allocates_nothing_per_frame` (the crate's allocation-counting pattern).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement** the element kind, the paint-walk branch and the `Painter`.
- [ ] **Step 4: Gallery page "Drawing"**: a small line chart fed by a signal with a button that changes the data, and a row of shapes (filled, stroked, shadowed, clipped). Tests: the page builds, has labels, and the button repaints the chart without a layout pass.
- [ ] **Step 5: Run the tests and the global checks. List the changed files.**

---

### Task 3: Icons

**Files:** `crates/ui-text/src/icon.rs` (new), `src/atlas.rs`, `src/lib.rs`; `crates/ui-core/src/icon.rs` (new), `src/element.rs`, `src/paint.rs`, `src/view.rs`, `src/lib.rs`; `crates/ui-widgets/assets/lucide/` (new: the SVG sources used, `LICENSE`), `crates/ui-widgets/src/icons.rs` (new, generated and checked in), `scripts/gen-icons.ts` (new; run with `bun`), `README.md`, `deny.toml` only if `cargo deny` asks.

**Interfaces:**
- Produces:
  ```rust
  // ui-core
  /// A vector icon: outlines in a square view box, stroked or filled.
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct IconData {
      pub name: &'static str,          // for the atlas key and for tests; never shown
      pub view_box: f32,               // 24.0 for Lucide
      pub paths: &'static [&'static str],   // SVG path data
      pub stroke: Option<f32>,         // Some(2.0): stroke with round caps and joins; None: fill
  }
  impl BuildCx {
      /// A square element of `size` dp showing `icon` in `color` (re-run when what `color` reads changes).
      pub fn icon(&mut self, icon: IconData, size: f32, color: impl Fn() -> Rgba + 'static) -> ElementId;
  }
  impl Painter<'_> { pub fn icon(&mut self, icon: IconData, rect: Rect4, color: Rgba); }
  // ui-widgets
  pub mod icons { pub const CHECK: IconData = …; /* one const per bundled icon, SCREAMING_SNAKE of the Lucide name */ }
  ```
- Rasterising (`ui-text/src/icon.rs`): parse the path data with `zeno`, stroke or fill it, scale `view_box` to the pixel size, render an 8-bit mask, insert it into the mask atlas under a key that cannot collide with a glyph key (extend the key type with an icon variant; do not fake a font id). The pixel size is the dp size × scale rounded to whole px, then snapped up to the next multiple of 2 px so an animated size cannot flood the atlas. A mask larger than a quarter of the atlas's maximum side is refused (the icon is not drawn; one `Warning`).
- Path data is trusted (it is compiled in), but the parser must still never panic on a malformed string from an outside crate: a bad path draws nothing and raises one `Warning`.
- Bundled set: only what P2 and milestones 2.5 and 3 need, about 40 icons. Take the list from the spec's widget groups and Memento's screens: `check`, `x`, `chevron-left`, `chevron-right`, `chevron-down`, `chevron-up`, `arrow-left`, `plus`, `minus`, `search`, `eye`, `eye-off`, `copy`, `trash-2`, `pencil`, `more-vertical`, `more-horizontal`, `settings`, `lock`, `unlock`, `key-round`, `user`, `log-out`, `refresh-cw`, `info`, `triangle-alert`, `circle-alert`, `circle-check`, `star`, `tag`, `folder`, `file-text`, `link`, `share-2`, `download`, `upload`, `menu`, `filter`, `sun`, `moon`. If a name does not exist in the pinned Lucide release, use its current name and say so.
- `scripts/gen-icons.ts` reads `assets/lucide/*.svg` and writes `src/icons.rs` (the `<path d>` strings, with `<circle>`, `<rect>`, `<line>`, `<polyline>`, `<polygon>`, `<ellipse>` converted to path data). The generated file is checked in; a test fails if it is stale (re-derive in the test from the SVGs with a small in-test parser, or compare a hash recorded by the script; choose one and say which). The SVGs come from one pinned Lucide release (record the version and commit in `assets/lucide/README.md`), with its `LICENSE` (ISC) copied beside them.

- [ ] **Step 1: Write failing tests**: `ui-text`: `an_icon_is_rasterised_once_per_size` (second request hits the atlas), `stroked_and_filled_outlines_give_coverage_where_expected` (a known pixel inside a filled square is 255, outside 0; a stroked line of width 2 at scale 1 covers 2 px), `sizes_snap_to_2_px`, `an_oversized_icon_is_refused_with_a_warning`, `a_malformed_path_draws_nothing_and_warns`, `icon_pixels_are_wiped_on_eviction` (the atlas's wipe-counting pattern); `ui-core`: `an_icon_paints_one_tinted_mask_quad`, `the_tint_follows_a_signal_without_relayout`; `ui-widgets`: `every_bundled_icon_parses_and_has_coverage` (all consts rasterise to a non-empty mask at 24 px), `icons_rs_is_up_to_date`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement** the rasteriser and atlas key, the element and painter method, the script, the assets and the generated file.
- [ ] **Step 4: Gallery**: add an "Icons" card to the Drawing page: a grid of all bundled icons with their names as accessibility labels, at two sizes and in two colour roles.
- [ ] **Step 5: README**: a short "Icons" section (where they live, how to add one, the licence). Run the tests and the global checks (`cargo deny check` must stay clean). List the changed files.

---

### Task 4: `announce`

**Files:** `crates/ui-core/src/announce.rs` (new), `src/a11y.rs`, `src/app.rs`, `src/lib.rs`; `crates/platform-android/src/a11y.rs`; tests beside them.

**Interfaces:**
- Produces:
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub enum Urgency { Polite, Assertive }
  /// Asks screen readers to speak `text`. Does nothing while no accessibility service is active.
  pub fn announce(text: impl Into<String>, urgency: Urgency);
  ```
  Callable inside the runtime (a handler, an effect, a plugin reply callback); outside it, it panics like the other runtime functions.
- How it reaches the platform is the implementer's design, within these rules: it goes through the accessibility tree AccessKit already carries (for example a hidden live-region node whose value changes), never the plugin channel and never a new JNI function unless AccessKit's Android adapter cannot express it (then say why, and keep it to one function); the host's throttle treats an announcement as urgent (sent on the frame it happens, like focus changes); at most 4 announcements are kept between two accessibility updates, the oldest dropped; while no service is active nothing is stored; the text is never logged, and each stored copy is zeroized once handed to the adapter or dropped.
- Read first: `crates/ui-core/src/a11y.rs` (how `Live::Polite` nodes are built), `crates/platform-android/src/a11y.rs` (the throttle: `AccessibilityChange`, what counts as urgent), and the review backlog entry on the announce API (`docs/plans/2026-11-11-mobile-review-backlog.md`).
- (Execution, Task 4 review, 2026-11-14) The wipe rule is relaxed to bounded retention. A screen reader fetches the node after the event reaches it, so a node gone by then is never spoken (an urgent update in the next frame, or the next routine update of an animation, would remove it). The adapter keeps its own unwiped copy while the node is in its tree anyway, so an early wipe of ours bought no secrecy. The rule now reads: **an announcement's text is zeroized when its node leaves the tree handed to the adapter: at most about 1 s plus one interval after its first hand-over, or at once when it is dropped (overflow, deactivation, lock, background, app drop).**
  - Each handed-over announcement stays in every build with the same node id, text and politeness (no second event) until `ANNOUNCE_KEEP_MS` (1,000) has passed. It is timed by an `after` timer owned by the app's scope. The timer is armed outside a frame, so it counts from the next frame: never early, at the cost of one extra empty frame per build that hands announcements over. When it fires, the tree is marked changed as a routine change, and the next build leaves the node out (that build counts as "a later build has carried it"). Nothing ticks while nothing is shown.
  - The cap of 4 (`MAX_ANNOUNCEMENTS`) covers waiting and shown announcements together; the oldest shown one goes first. Texts are cut at 1,000 characters (`MAX_ANNOUNCE_CHARS`). The lock path (`App::clear_text_caches`) and going to the background (`App::set_foreground(false)`) drop every announcement. `App::pending_announcements()` lets tests see what waits without building the tree. `App::set_accessibility_active` tells the app whether a service is active; the Android host turns it on with the adapter's first tree and off in `A11y::deactivate`.
  - Added tests: `a_shown_announcement_survives_an_immediate_urgent_update_and_is_not_spoken_twice`, `a_shown_announcement_leaves_after_a_second_and_is_wiped_then`, `the_expiry_update_is_routine_and_requests_nothing_more`. `announcement_text_is_wiped_after_the_update_and_when_dropped` now pins the new rule.

- [ ] **Step 1: Write failing tests**: `ui-core`: `an_announcement_appears_in_the_next_tree_update_as_a_live_change`, `nothing_is_kept_while_accessibility_is_off`, `a_burst_keeps_the_latest_four`, `announcement_text_is_wiped_after_the_update_and_when_dropped`, `debug_output_never_shows_the_text`; `platform-android`: `an_announcement_is_sent_at_once_even_mid_scroll`, `an_announcement_raises_one_platform_event` (with the suite's adapter probe).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Mark the backlog entry fixed** in the backlog's existing style. Run the tests and the global checks. List the changed files.

---

### Task 5: The public-API pass and the component contract

**Files:** `docs/component-contract.md` (new), `docs/README.md`, `README.md`; `crates/ui-core/src/**`, `crates/ui-widgets/src/**`, `crates/ui-text/src/lib.rs`, `crates/ui-layout/src/lib.rs` (visibility and docs only).

**What to do:**
1. List every item `ui-widgets` uses from `ui-core`, `ui-layout`, `ui-text` and `ui-render` (re-exports included). For each: it must be `pub`, documented, not `#[doc(hidden)]`, and reachable from the crate root or a public module. Fix what is not. Anything `ui-widgets` reaches through a `pub(crate)` helper or a `#[cfg(test)]`-only path that an outside crate would also need becomes public with docs, or the widget is changed to use the public way.
2. Public structs and enums that may grow get `#[non_exhaustive]` and, for structs, a constructor or builder, as `TextStyle` has. Do not change behaviour.
3. Add `#![warn(missing_docs)]` to `ui-core`, `ui-layout` and `ui-widgets` if the crates pass it after this task; if a crate has more than 30 gaps left, document what the widgets and the canvas need and list the rest in the report instead.
4. Write `docs/component-contract.md`: the rules from spec §5.4 with a "how to check it" line for each (which test pattern, which gallery check), a "how to write a widget" walk-through using the public API (builder struct, `View` impl, theme roles, semantics, keyboard, tests), and a "how to write a custom-drawn widget" section using the canvas and icons.
5. Record the public surface: a test (or a checked-in `docs/public-api.txt` produced by a documented command, without a new tool dependency) that fails when a public item of `ui-core` or `ui-widgets` is removed or renamed, so a later change to it is a conscious one. If that cannot be done without a new tool, say so and skip it.

- [ ] **Step 1: Do items 1–3**, running `cargo doc` with `-D warnings` and the tests as you go.
- [ ] **Step 2: Write the contract and link it** from `docs/README.md` and the README.
- [ ] **Step 3: Item 5.**
- [ ] **Step 4: Run the global checks. List the changed files and every item whose visibility changed.**

---

### Task 6: The first widget group

**Files:** `crates/ui-widgets/src/{progress,snackbar,dialog,icon,icon_button}.rs` (new), `src/lib.rs`, `src/tests.rs` (or one test file per widget if `tests.rs` would pass 5,000 lines); `crates/ui-gallery/src/widgets.rs` (new page "Widgets"), `home.rs`, `lib.rs`, gallery tests.

**Interfaces** (builders in the style of `button`, `text_field`; all take theme roles):
```rust
pub fn icon(icon: IconData) -> Icon;                 // .size(dp) default 24, .color(ColorRole) default OnSurface, .label(text) for a meaningful icon; decorative (hidden from accessibility) without one
pub fn icon_button(icon: IconData, label: impl Fn() -> String + 'static) -> IconButton;   // .on_tap(f), .variant(ButtonVariant), .enabled(signal); 48 dp target, the label is its accessibility name, Role::Button
pub fn spinner() -> Spinner;                         // indeterminate; .size(dp) default 24; .label(text) default "Loading"; Role::ProgressIndicator; animates only while painted
pub fn progress_bar(value: impl Fn() -> Option<f32> + 'static) -> ProgressBar;   // Some(0..=1) determinate, None indeterminate; announces its value through semantics, not `announce`
pub fn dialog(open: Signal<bool>, title: impl Fn() -> String + 'static, body: impl View + 'static) -> Dialog;   // .action(label, f) up to 3, .dismissible(bool) default true
pub fn snackbar_host(content: impl View) -> SnackbarHost;        // wraps a screen; provides the place snackbars show
pub fn show_snackbar(message: impl Into<String>);                // .with_action via `Snackbar::new(message).action(label, f).show()`
```
- **Spinner:** eight dots on a circle, drawn with the canvas, whose opacity steps round once a second; no arc primitive. It requests frames only while it is painted and its app is in the foreground. With the system's "remove animations" setting unknown to the framework today, it always animates; note that in the report.
- **Dialog:** modal. A scrim over everything (`set_on_top`), the card centred and at most 560 dp wide, inside the safe area. Focus moves into the dialog when it opens and returns to the element that had it when it closes; keyboard focus cannot leave it; Back (and the scrim, when dismissible) closes it; the content behind is hidden from accessibility while it is open; its title is announced when it opens (`announce`, polite). Closing sets `open` to false; the dialog never owns that state.
- **Snackbar:** one at a time per host: a new one replaces the current one. Shown above the safe area's bottom for 4 s (10 s with an action), then gone; its timer belongs to the host's scope. Its message is announced (polite) when it shows. A swipe down dismisses it.
- Each widget meets the component contract (Task 5). Colours and sizes only from the theme; add theme roles only if a needed one is missing, and say which.

- [ ] **Step 1: Write failing tests**, per widget: it builds with the expected role, label and at least 48 dp of touch target where it is tappable; colours come from the theme in light and dark (compare instance colours with the theme, as the existing button tests do); it follows font scale; it allocates nothing per frame at rest (spinner: nothing beyond its animation's own state); plus: `a_spinner_requests_frames_only_while_painted`, `a_progress_bar_clamps_and_reports_its_value`, `a_dialog_traps_focus_and_restores_it`, `back_closes_a_dialog_and_nothing_behind_is_reachable`, `a_dialog_gone_with_its_screen_leaves_no_overlay` (Review Focus 5), `a_dialog_announces_its_title_once`, `a_snackbar_shows_announces_and_leaves_after_4_s` (the suite's fake clock), `a_second_snackbar_replaces_the_first`, `a_snackbar_action_runs_once_and_dismisses`, `a_snackbar_host_gone_cancels_its_timer`, `an_icon_without_a_label_is_hidden_from_accessibility`, `an_icon_button_is_named_by_its_label_and_activates_with_the_keyboard`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement the five widgets.**
- [ ] **Step 4: Gallery page "Widgets"** showing each one with controls to trigger it (open the dialog, show a snackbar with and without an action, a progress bar driven by a button). Gallery tests: the page builds, each control does what its label says.
- [ ] **Step 5: Run the tests and the global checks. List the changed files.**

---

### Task 7: The outsider's proof

**Files:** `examples/widget-pack/Cargo.toml`, `examples/widget-pack/src/lib.rs` (new crate `widget-pack-example`, `#![forbid(unsafe_code)]`, `publish = false`, the workspace licence); workspace `Cargo.toml`; `crates/ui-gallery/Cargo.toml`, `src/widgets.rs`; `docs/component-contract.md` (link to it).

**What it is:** a crate that depends ONLY on `ui-core` and `ui-widgets` (for the theme) and `plugin-demo`, uses only their public API, and contains:
- `strength_meter(score: impl Fn() -> u8 + 'static) -> impl View`: a custom-drawn four-segment bar (canvas), coloured by theme roles, with `Role::Meter`-style semantics (value 0–4 and a text such as "weak" / "strong"), meeting the component contract.
- `sparkline(values: impl Fn() -> Vec<f32> + 'static) -> impl View`: a small line chart (canvas `polyline`).
- `device_badge() -> impl View`: a one-line view that calls `plugin_demo::device_info` and shows the model, as the plugin-wrapper proof.

- [ ] **Step 1: Write failing tests** in the example crate: each view builds, paints the expected number of instances for known input, exposes its semantics, and meets the contract's checks; `device_badge` shows the model from a `TestNative` answer and `Missing` when there is none.
- [ ] **Step 2: Implement.** If anything needed is not public, stop: fix it in the framework crate with docs and a test (or report NEEDS_CONTEXT if it is a design question), never by reaching around.
- [ ] **Step 3: Show the three views** in a card on the gallery's Widgets page ("From an outside crate").
- [ ] **Step 4: Run the global checks. List the changed files and anything that had to be made public.**

---

### Task 8: Proof on the phone

Run by the controller. Needs the maintainer's phone (Xiaomi 2511FPC34I). Before every tap or swipe, check the gallery is the focused window; stop if it is not.

- [ ] **Step 1:** `scripts/build-android.sh debug`, install, launch; the log has `fonts=system`, a `vulkan=` line and no error lines.
- [ ] **Step 2: Frame times and memory** against the Global Constraints' baseline: List page fling (`frames=120`, `ui_avg_us` under 1,000), settled PSS and GPU memory.
- [ ] **Step 3: The new pages** through the accessibility tree and one screenshots-allowed build for the look: Drawing (the chart changes when its button is tapped; lines are smooth, not jagged; icons are sharp at both sizes and tinted in both themes), Widgets (the dialog opens, traps focus, closes with Back; a snackbar shows and leaves; the spinner animates and the app is idle again after leaving the page: 0 CPU ticks over 20 s on the home screen).
- [ ] **Step 4:** A release build's size for one phone (baseline about 4.2 MB): record the change the icons and widgets make.
- [ ] **Step 5:** Record everything under "Execution notes" below.

---

## Execution notes

These notes record what changed against the plan above, and why.

### Task 2b: row wrap in `ui-layout` (added in execution)

- (Execution, Task 2 review, 2026-11-14) The gallery wrapped its Pages buttons with a transform trick, which hid lower-row buttons when the top row scrolled out (holders are culled by their own box). Ruled: add wrapping rows to the layout engine as their own task and delete the trick; the P3 chip and tag widgets need wrap anyway.
- **A row may wrap: `FlexWrap::Wrap` (`LayoutStyle::wrap`), `row(...).wrap()` in `ui-widgets`.** Lines fill in order, `gap` separates lines too, each line is as tall as its tallest child; columns do not wrap. A wrapping row whose children fit on one line lays out exactly as the same row without wrap. The non-wrap path is a pure code move (`place_line`, `justify_line`), and every earlier `ui-layout` test passes untouched. Files: see the File Structure rows marked Task 2b.
- **A deliberate difference from CSS:** a wrapping row with no width of its own whose children fit at the width offered to it, but not at its content width, stays on one line and fills the offered width; CSS would wrap it at its content width. The rule keeps the measuring pass and the layout pass in agreement (review round 1 found them breaking lines at different widths with percentage children). Recorded in the contract ("Layout: wrapping rows"). A percentage child of a content-sized row is measured from its content, with or without wrap: a backlog item.
- The home screen's recorded values are pinned by `the_home_screen_is_unchanged_at_font_scale_1`; `pages_buttons_wrap_inside_their_card_at_font_scale_2` is no longer ignored.

### `Painter::measure_text` (Task 2, added in execution)

- **`Painter::measure_text(text, style) -> (width, line height)` in dp**, laid out as `text` lays it out (font scale and bold text included), so a label can be centred or right-aligned. It shares `text`'s per-call layout cache: each call takes a slot in call order, and a call with the same text and style as one of the 8 calls before it in the same paint shares that layout (measure, then draw, lays out once). The gallery's chart right-aligns its axis labels with it.
- (Execution, fix wave) At most `MAX_PAINTER_TEXTS` (256) `text` and `measure_text` calls per paint keep a layout; a later call draws nothing or measures `(0.0, 0.0)`, and the canvas raises one `CanvasTextsCut` warning in its life.

### `Semantics::modal` and `Role::ProgressIndicator` (Task 6, added in execution)

- **`Semantics::modal: bool`** (default false): while a modal element is shown, everything outside its subtree is left out of the accessibility tree and the focus order, and the node carries AccessKit's `modal` flag. The dialog card uses it. Review round 1 found `move_focus` paging a scroller behind a shown modal; it now enters the modal.
- **`Role::ProgressIndicator`**, mapped to AccessKit's (Android's adapter makes it a `ProgressBar`): the spinner and the progress bar use it.

### `Ticker::sleep` and `Env::power_saving` (Task 6, added in execution)

- (Execution, Task 6 fix rounds 3–4, 2026-11-15) **`Ticker::sleep(delay_ms)`**: a running ticker skips its calls until a later frame and asks for no frames meanwhile; its wake time is in `App::next_deadline_ns` (no lead), and a frame in which a ticker ran and goes on is drawn. Stepped motion uses it: the spinner draws 8 times a second, the indeterminate progress bar's sweep 32 (`SWEEP_FPS`), not one per display frame. Called outside a frame it counts from the next frame, as `after` does.
- (Execution, Task 6 fix round 6, 2026-11-15) **`Env::power_saving: Signal<bool>`** (false at start), set with `App::set_power_saving`, written only on a change. The Android host sets it from `PowerManager.isPowerSaveMode()` or `ActivityManager.isLowRamDevice()` (`ui.host.PowerSaving`), through `nativePowerSaving`, before the first frame, on each `onStart`, and on each `ACTION_POWER_SAVE_MODE_CHANGED` (a receiver registered at run time from `onStart` to `onStop`, not exported; no permission, no manifest change). While it is true the progress bar sweeps 16 times a second (`SLOW_SWEEP_FPS`), from its next step; the spinner keeps 8.

### `#[non_exhaustive]` and the field-bag decision (Task 5 review)

- **`ShadowStyle`, `EditColors` and `InputConfig` are `#[non_exhaustive]` with a `const fn new`; `IconData` got a `const fn new`, and the icon generator uses it** (the 40 generated `IconData::new` literals in `ui_widgets::icons`, one per bundled icon; the generated file's 41st constant is `ALL`, a slice of the 40, not a literal). No outside users existed, so it was cheapest then. The docs of `EditColors::new` and `InputConfig::new` state their argument order; builder setters are a backlog item.
- **Field-bag structs stay plain `Default` structs:** `LayoutStyle`, `Semantics`, `Edges`, `Insets` and `Modifiers` (about 230 call sites) are built with struct-update syntax from their default; adding a field is a minor change for callers that follow that rule. **Host-facing enums stay exhaustive** (`PlatformRequest`, `ImeEdit`, `InputKind`, `EnterAction`, `Capitalize`, `MenuAction`, `AccessibilityChange`), so a host must handle a new case. Both recorded in the contract.
- `Semantics::disabled` keeps its behaviour (out of the focus order, no accessibility actions, touch handlers still run); its doc was corrected and the contract says so in bold. Widgets remove their own handlers while disabled.
- (Execution, fix wave) `Urgency` is `#[non_exhaustive]` too.

### Renames

- `ui_widgets::shadow` → **`raised_shadow`**, and the free function `text_style(TypeStyle)` → the method **`TypeStyle::text_style()`** (Task 5 review: they had just become public).
- (Execution, fix wave) `ui_widgets::Variant` → **`ButtonVariant`**, and **`ui_widgets::MIN_TOUCH`** (48 dp) is public; the contract's chip example and the text field use it.
- **Lucide 1.73.0 renamed seven icons**, so their constants follow the new names: `trash-2` → `TRASH`, `more-vertical` → `ELLIPSIS_VERTICAL`, `more-horizontal` → `ELLIPSIS`, `unlock` → `LOCK_OPEN`, `triangle-alert` → `TRIANGLE_EXCLAMATION_POINT`, `circle-alert` → `CIRCLE_EXCLAMATION_POINT`, `filter` → `FUNNEL`. The 40 constants and `ALL` are in `ui_widgets::icons`.

### The vendored AccessKit adapter (Task 7 review)

- **On Android a non-text node's value is read through its content description, "label, value"** ("Password strength, Weak, 1 of 4"): TalkBack ignores the text of image-like nodes, so a meter's or a progress bar's value was never read. The change lives in `vendor/accesskit_android/src/node.rs` and is recorded in its `PATCHES.md`, beside the earlier local changes; edit texts and text labels are unchanged. A numeric range on `Semantics` (Android's `RangeInfo`) is a backlog item.
- (Execution, fix wave) A test pins that a password input's value never becomes a content description.

### The Widgets page

- (Execution, Task 6) **The Widgets page is the eighth button of the home screen's Pages card.** It wraps to a third row, so the recorded home-screen values (positions, scroll range, tonal index, counts) were re-recorded, each change explained by the 56 dp third row: a page nobody can open cannot be shown on the phone.

### Focus on a detached element (fix wave)

- **The app clears the focus when the focused element is no longer attached to the root**, as it already did for a removed one. `App::sync_input` checks it after every flush round, before the keyboard's target is read, so a detached text field takes the "left" path: the keyboard hides, its composition finishes, and typing no longer reaches it. An element detached and attached again within one flush keeps the focus. Virtual-list rows are disposed when they leave the range, the navigator clears the focus on a push, and the swipe sheet's buttons are disposed when it closes, so no widget relied on a detached focus.
- The dialog's chained-dialog limit now depends on build order: a second dialog built after the first gives the focus back to the original opener; one built before it leaves the focus on nothing. Documented on `dialog` and in the backlog's window-level overlay item; both orders are tested.

### Task 8: proof on the phone (2026-11-15)

Xiaomi 2511FPC34I, 1268 × 2756, 120 Hz, Android 16; debug APK (`android-dev` profile) of the working tree. "Settled" means after opening the List page, flinging it and returning to the home screen, as in the memory plan. CPU is the process's user + system ticks (100 a second), so 100 ticks in 10 s is 10% of one core.

| Check | Result | Baseline (memory plan) |
| --- | --- | --- |
| Launch | `fonts=system`, `vulkan=1.3`, no warning or error line, no crash | same |
| List fling | `frames=120`, `ui_avg_us` 816–930, `ui_p99_us` 1949–2499, `render_avg_us` 309–370 | `frames=120`, `ui_avg_us` about 950 on a deep fling |
| Settled total PSS | 99.3–104.1 MB over three passes | 102 MB |
| Settled graphics (EGL + GL mtrack) | 23.4 + 14.1 = 37.5 MB | 37.5 MB |
| Settled GPU memory | 82.4 MB (86,437,888 bytes) | 82.4 MB |
| Just launched total PSS | 134–137 MB | 131 MB (an open item there) |
| Home screen at rest | 0–1 ticks in 20 s, 0 in 60 s, no `frames=` line | 0 |
| Release size for one phone (arm64) | about 4.84 MB (4.78 MB library + 0.06 MB Kotlin) | about 4.2 MB |

- **New pages:** on the Drawing page the chart redraws on "New data", lines are smooth, and the icons are sharp at both sizes and tinted in light and dark. On the Widgets page the dialog opens, Tab stays between its two actions, and Back closes it without leaving the app; a snackbar shows and leaves after 4 s; the outside crate's card is there. On this phone the eight Pages buttons fit on two rows.
- **The spinner cost half a core, and no longer does.** The first pass measured 516 ticks in 10 s (`frames=120`) for a showing spinner, whose picture changes 8 times a second. With `Ticker::sleep` it asks for a frame per step: 66 ticks in 10 s.
- **The indeterminate bar, the same way:** 268 ticks in 5 s at the display's rate; 240 ticks in 10 s at 30 frames a second; 241 at 32 (the rate that lines up with the spinner's steps); 87 in 10 s with the phone's battery saver on (16 a second, `Env::power_saving`), with or without a spinner beside it. Turning battery saver on and off while the bar swept changed the rate with the app open.
- **A frame costs more CPU time when frames are spaced out:** about 8 ms of CPU time a frame at 30 a second against about 4.3 ms at 120. Not traced; the CPU's speed between frames is the likely cause.
- **The display:** four fixed modes (30, 60, 90, 120 Hz), no variable refresh. It stayed in the 120 Hz mode at rest and with only the bar moving: the reason for the frame-rate hint in the roadmap (item 11). Corrected 2026-11-16 (measured with the compositor's records): without a hint the panel is at 60 Hz at rest, dropping about a second after the last frame, and at 120 Hz during a fling and while the spinner or the bar shows. The 2026-11-15 reading "120 Hz at rest" was wrong.
- **Seen and fixed:** the chart's last dot was cut by the canvas edge (the plot is now inset by the dot's radius). **Seen and left for the maintainer's eye:** the dimming behind an open dialog looks light in dark mode.
- **Not checked:** the look of the bar at 16 a second in a screenshot (that build blocked screenshots); the 5 ticks a fresh launch spends in its first minute, which were not traced; anything with TalkBack, by the maintainer's decision.

