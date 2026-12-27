# Metal slice A: the gallery's scene set on Metal against the CPU reference (implementation plan)

**Status:** written 2026-12-07 from the approved design. Tasks 1 to 3 are built, reviewed and committed (`ae4074be`) and ended at the stop. The maintainer decided on 2026-12-07 (task 4): option A with no exclusion, the Poco frames in both themes in the default run, the full set by hand and in "Verify a change" step 3b. Tasks 4 and 5 are built on 2026-12-07: the Poco frames in both themes hold the bound in the default run (17.3 s, 86 frames), the full 172 frames in the ignored test (31.5 s), and the docs record them ([D-RENDER-24](../decisions.md#d-render-24)).

**Goal:** a public test handle, `framebind_render::testing::metal::Renderer` (Apple targets only), draws every frame of the gallery's scene set on Metal, and each image is compared with `testing::reference::render`: first measured and reported to the maintainer, then held by the tests of the option the maintainer picks.

**Architecture:** design [`../specs/2026-12-06-metal-scene-set-design.md`](../specs/2026-12-06-metal-scene-set-design.md).

- `framebind-render`: `src/testing/metal.rs` wraps the private `crate::metal::Renderer` in a public `Renderer` with `new` and `draw`; `draw` draws, reads the frame back and turns a skipped frame or a noted warning into an `Err` (design §5.1, choice 3). The skip rule moves from the test module to `src/metal.rs` so `new` and the slice 1 tests share it (open point 1).
- `framebind-gallery`: `src/tests/scene_set/metal.rs`, a child of the module that holds `Shown`, runs the 64 jobs one after another, feeds one upload stream to the reference and to Metal, and counts the differences per pixel, split by a mask of the pixels that tied edges touch (design §5.2, §5.3, choice 5).
- The measuring test is ignored and run by hand; its results go to the maintainer, who picks one option of design §5.4.

Decision id (label): D-RENDER-24.

**Tech stack:** Rust 1.100.0; the existing `objc2` 0.6.5, `objc2-foundation` 0.3.2 and `objc2-metal` 0.3.2 of slice 1. No new crate, feature or build step.

**Spec:** [`../specs/2026-12-06-metal-scene-set-design.md`](../specs/2026-12-06-metal-scene-set-design.md). Read it beside this plan: §5.1's tables are the contract of task 1, §5.3 the contract of tasks 2 and 3.

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 1, 6, 7, 9, 12, 17 to 20, 39, guidelines 42, 62, 63, rules 65, 69, 81, 84, 88, 93 to 96, "Verify a change"); the [slice 1 plan](2026-12-05-metal-backend-slice-1.md) (its Execution notes hold the facts this slice builds on); `docs/decisions.md` D-RENDER-23, D-TEST-12, D-API-18.

**Checked at HEAD (`fe2d0ebd`, 2026-12-07):** `screenshots/reference/scene-set.txt` holds 172 `image aarch64-apple-darwin` lines and 86 `cost` lines, the largest `instance_bytes=132352`; the four list lines of design §5.1 sort where it says (lines 229 to 232 of `docs/public-api/framebind-render.txt` today); the private `crate::metal::Renderer` has only `pub(crate)` methods, so the scanner, which lists `pub fn` inside an `impl` of any public type's name, lists none of them once a public `Renderer` exists; `QuadInstance`, `ShadowInstance`, `LineInstance`, `GlyphInstance` and `ColorGlyphInstance` have every field the gallery reads public (`bounds`, `uv`, `clip`, `radii`, `fill`, `border`, `border_width`, `color`, `points`, `half_width`, `opacity`, `radius`, `blur`); `WARN_RING_OVERFLOW` and `WARN_FENCE_TIMEOUT` are public in `vulkan`; the gallery has no `bytemuck`.

## Global Constraints

- Never commit, stage, stash or push (rule 1). Each task ends with "List the changed and new files for the coordinator"; the coordinator commits later with a temporary index (`GIT_INDEX_FILE`) holding only this slice's files.
- **The shared folder.** Another Claude session edits `framebind/` at the same time.
  - Before editing any existing file, run `git diff -- <file>`. When it shows changes this slice did not make, edit only by adding: new lines, or words added to a line that holds none of the other session's changes. Change nothing of theirs, and name the file and its foreign changes in the task's file list.
  - Never reformat, rename or move code in a shared file.
  - Never run `cargo fmt`: run `cargo fmt --check`, and fix only this slice's files with `rustfmt --edition 2024 <file>`.
  - `docs/public-api/framebind-render.txt` is written only by the regeneration, after `git diff --quiet -- docs/public-api/framebind-render.txt`; a foreign change there stops the task for the coordinator.
  - No file swaps: never overwrite a working file to compare with HEAD. A recorded break (rule 65) edits only this slice's code in place and is undone at once; a break in a file that holds foreign changes is made in a scratch copy under the session's scratchpad, deleted after.
  - `target/` is shared: no second target folder for routine work, `CARGO_INCREMENTAL=0` on every cargo command.
- **The sibling slice B** (`docs/specs/2026-12-06-metal-window-design.md`) runs in parallel. Its first task moves host code out of `crates/framebind-android` into a new `crates/framebind-host` and touches no Metal file; its later tasks touch `src/metal*` only after this slice is committed. This slice touches nothing under `crates/framebind-android`, `crates/framebind-host`, `src/vulkan/` or the root `Cargo.toml` members list.
- **Unchanged files** (design §5.6): every `Cargo.toml`, `Cargo.lock`, `crates/framebind-core/tests/surface/`, `crates/framebind-gallery/src/tests/scene_set/golden.rs` and `golden/` (`measured.rs`, `ppm.rs` included), `screenshots/reference/scene-set.txt`; `each_scene_job` and `WAIT_TIMEOUT_MS` do not change.
- **The handle** (design constraints 1 and 2). Public in `testing`, gated only by `#[cfg(target_vendor = "apple")]`, no Cargo feature. Exactly three public names (`Renderer`, `Renderer::new`, `Renderer::draw`) and exactly four new lines in the list. No `Debug` on `Renderer`. The handle adds no `unsafe`. Visibility widens only where the plan names it (task 1, step 4).
- **Measure first** (design constraint 3). No tolerance is pinned in a test before the maintainer answers at task 3's stop.
- **The Metal bound in force** (slice 1, amended 2026-12-06): no pixel more than 4 levels from the reference in any channel, any number at 1 to 4. This slice neither widens it nor leaves a class out on its own; only the maintainer does.
- **No device, no pass.** With no Metal device `Renderer::new` returns `Err(Unsupported("metal"))`; only `FRAMEBIND_METAL_TESTS=skip`, that exact value, makes it print one line and return `Ok(None)`. Every other error stays an error.
- **Rule 7.** No test output prints a pixel, a position or an image: names, counts and times only. `ImageDifference` is never formatted with `Debug` (its `first_differing_px` is a position). No PPM is written in this slice: `golden/ppm.rs` is private to `golden` and `golden.rs` stays unchanged (design §8 leaves it to the builder; this plan takes "no").
- **Rule 17** (design §7, settled): slice 1's exception covers this slice; the SwiftUI twin stays owed by the iOS host slice.
- **Size and names.** A file at most 3,500 lines, a source file aiming at 1,500 (rule 18); a non-test function at most 100 lines, 4 levels of nesting, complexity 25, 7 arguments (rules 19, 96); short full-word names, no new `mod.rs` (rules 81, 84); a test name at most 8 words (rule 88).
- **Tests first** (rule 6). Each new test is seen failing before its code exists. Each guard test records one break (rule 65) in the task's Execution note.
- **Words.** Plain present tense in comments and docs; no "will", "yet", "soon" or "should" for facts, no em dashes, no marketing words (guideline 63). No plan-task id in a code comment (guideline 62). The handle's docs use no intra-doc link to a `pub(crate)` item (`cargo doc -D warnings` refuses one).
- **Shell.** `cat` is `bat` on this machine: use `command cat` and `command grep`.
- **Command lines** used by the tasks, run from `framebind/`:
  - the host clippy line: `CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings`;
  - the NDK clippy line: `CARGO_INCREMENTAL=0 ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-host -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings`;
  - the two function-limit lines: `CARGO_INCREMENTAL=0 CLIPPY_CONF_DIR=lints cargo clippy --workspace --exclude accesskit_android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity` and `CARGO_INCREMENTAL=0 CLIPPY_CONF_DIR=lints ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-host -p framebind-render -p framebind-gallery-android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`;
  - the doc line: `CARGO_INCREMENTAL=0 RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`.
  Each passes with `Finished` and no warning or error line.

## Review Focus

1. **Non-finite edges in the mask.** A NaN or infinite bound reaches the gallery's mask on a real screen only through a defect, and `round()` of NaN cast with `as` gives column 0. A non-finite edge marks no pixel, and an instance holding one counts in `non_finite` (task 2: `non_finite_edges_mark_nothing`, `non_finite_values_are_counted`).
2. **Primitives off the surface.** Scrolled content puts edges at negative positions and past the surface's width or height. The mask marks only pixels inside the surface, with no panic and no wrap to another row (task 2: `edges_off_the_surface_mark_nothing`).
3. **The 1/256 boundary.** An edge exactly 1/256 px from a centre line is a near tie, one 1/128 px away is none, one on the line is exact (task 2: `exact_and_near_ties_are_told_apart`).
4. **The frame after an error on one handle.** A skipped frame notes `FenceTimeout` and an overflow notes `RingOverflow`; neither fails the next clean frame on the same handle, because `draw` drains the warnings on every call. The `draw` doc states that a kind is reported at most once per 600 frames (task 1: the second draws of `a_skipped_frame_is_an_error` and `a_ring_overflow_is_an_error`).
5. **Images of unequal size.** The counts refuse two images of different sizes or a byte length that is not whole pixels, rather than compare a part (task 2: `unequal_images_are_refused`).

## File Structure

| File | Change |
| --- | --- |
| `crates/framebind-render/src/testing.rs` | the gated `pub mod metal;` with its doc (task 1) |
| `crates/framebind-render/src/testing/metal.rs` | new: the handle (task 1) |
| `crates/framebind-render/src/testing/metal/tests.rs` | new: the handle's tests (task 1) |
| `crates/framebind-render/src/metal.rs` | `SKIP_VARIABLE`, `skips_metal` and `skip_missing_device`, moved in from `metal/tests.rs`; `#[cfg(test)] pub(crate) mod tests;`; the dead-code attribute (task 1) |
| `crates/framebind-render/src/metal/tests.rs` | the skip rule imported from `super`; `with_short_waits` and `mod slots` `pub(crate)` (task 1) |
| `crates/framebind-render/src/metal/tests/slots.rs` | `stall_slot` and `unstall_slot` `pub(crate)` (task 1) |
| `docs/public-api/framebind-render.txt` | the four lines of design §5.1, regenerated (task 1) |
| `crates/framebind-gallery/src/tests/scene_set.rs` | one `#[cfg(target_vendor = "apple")] mod metal;` line (task 2) |
| `crates/framebind-gallery/src/tests/scene_set/metal.rs` | new: the harness, its helpers and tests, the measuring test (tasks 2, 3); the bound constant, the comparison and its tests (task 4) |
| `CHANGELOG.md`, `docs/reference/framebind-render.md`, `docs/guides/testing.md`, `docs/decisions.md`, `docs/README.md` | tasks 1 and 2; completed in task 5 |
| `docs/status.md` | task 3; completed in task 5 |
| `AGENTS.md`, `docs/architecture.md`, `docs/specs/2026-12-05-metal-backend-slice-1-design.md` (§8 item 1), the design's status line, this plan | task 5 |

## Tasks

### Task 1: The public handle `testing::metal` (size: M)

**Files:**
- Create: `crates/framebind-render/src/testing/metal.rs`, `crates/framebind-render/src/testing/metal/tests.rs`
- Modify: `crates/framebind-render/src/testing.rs` (after `pub mod reference;`), `crates/framebind-render/src/metal.rs` (the module attribute, the `mod tests` line, the moved skip rule), `crates/framebind-render/src/metal/tests.rs` (the skip rule's lines, `with_short_waits`, `mod slots`), `crates/framebind-render/src/metal/tests/slots.rs` (two `fn` lines), `docs/public-api/framebind-render.txt` (regenerated), `CHANGELOG.md`, `docs/reference/framebind-render.md`, `docs/guides/testing.md` (§16), `docs/decisions.md`, `docs/README.md`

**Interfaces:**
- Consumes: the private `crate::metal::Renderer` (`new(Size) -> Result<Renderer, RenderError>`, `draw(&mut self, &Scene, Vec<TextureUpload>, Rgba) -> Result<FrameStats, RenderError>`, `read_image(&mut self) -> Result<Image, RenderError>`, `take_warnings(&mut self) -> Vec<Warning>`), `crate::metal::NO_UNREAD_FRAME`.
- Produces:
  - in `src/metal.rs`: `pub(crate) const SKIP_VARIABLE: &str = "FRAMEBIND_METAL_TESTS"`; `pub(crate) fn skips_metal(value: Option<&str>) -> bool` (true only for `Some("skip")`); `pub(crate) fn skip_missing_device<T>(value: Option<&str>, made: Result<T, RenderError>) -> Result<Option<T>, RenderError>`: `Ok(Some(made))` for `Ok`; for `Err(Unsupported("metal"))` with `skips_metal(value)`, prints the one line slice 1 prints (`no Metal device: FRAMEBIND_METAL_TESTS=skip skips this test`) and gives `Ok(None)`; every other error as it is.
  - `framebind_render::testing::metal::Renderer` (a struct with one private field, `inner: crate::metal::Renderer`), `pub fn new(surface: Size) -> Result<Option<Renderer>, RenderError>`, `pub fn draw(&mut self, scene: &Scene, uploads: Vec<TextureUpload>, clear: Rgba) -> Result<Image, RenderError>`. Task 2 calls these two only.

- [ ] **Step 1: Read the shared files.** `git diff -- crates/framebind-render/src/testing.rs crates/framebind-render/src/metal.rs crates/framebind-render/src/metal/tests.rs crates/framebind-render/src/metal/tests/slots.rs docs/public-api/framebind-render.txt CHANGELOG.md docs/reference/framebind-render.md docs/guides/testing.md docs/decisions.md docs/README.md`. Record each foreign change; a change in the public-API list stops the task.

- [ ] **Step 2: Move the skip rule, behaviour unchanged.** `SKIP_VARIABLE` and `skips_metal` move from `metal/tests.rs` to `metal.rs` as `pub(crate)`, beside the constants, and `skip_missing_device` is added there. `metal/tests.rs` imports the first two from `super`, and `device_or_skip` becomes `skip_missing_device(value, made).unwrap_or_else(|error| panic!("{error:?}"))`, so the skip rule and its printed line exist once (rule 20). The tests `only_the_exact_skip_value_skips_metal`, `a_missing_device_skips_only_on_request` and `another_error_never_skips` stay as they are and read the moved code. Run `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal::tests`. Expected: the three pass with every other metal test.

- [ ] **Step 3: Write the handle's failing tests** in `src/testing/metal/tests.rs`. So that they compile against something, `src/testing.rs` gains the gated `pub mod metal;` with its doc (step 6 shows it) and `src/testing/metal.rs` holds only its module doc and `#[cfg(test)] mod tests;`. Each device test starts with `let Some(mut renderer) = Renderer::new(..).expect("..") else { return };`, so a missing device without the opt-out fails it.
  - `draw_returns_the_frame_it_drew`: on 32 by 32, an opaque whole-pixel quad (bounds 8, 8, 16, 16, fill `Rgba(200, 40, 40, 255)`, no radius, no border) over `Rgba(30, 60, 90, 255)`: the image has width and height 32 and `image.pixels == render(..).image.pixels` byte for byte (slice 1's exact guard test holds opaque whole-pixel quads equal). Then the same handle draws an empty scene over `Rgba(0, 0, 0, 255)`: equal to its own reference, so the handle returns the new frame.
  - `a_skipped_frame_is_an_error`: one frame draws; `crate::metal::tests::slots::stall_slot(&mut renderer.inner, 1)`; `crate::metal::tests::with_short_waits(|| renderer.draw(..))` is `Err(RenderError::Unsupported(NO_UNREAD_FRAME))`; `unstall_slot(&mut renderer.inner, 1)`; the next draw is `Ok` and its pixel at (4, 4) is the clear colour (the skipped frame's `FenceTimeout` was drained with it).
  - `a_ring_overflow_is_an_error`: on 16 by 16, `RING_BYTES / u64::from(FRAMES_IN_FLIGHT) / size_of::<QuadInstance>() + 1` quads (as slice 1's `an_oversized_scene_drops_and_warns`): `Err(RenderError::Unsupported(WARN_RING_OVERFLOW))`; then the same handle draws an empty scene: `Ok`.
  - `an_unusable_surface_is_refused`: `(0, 64)`, `(64, 0)` and `(16_385, 1)` give `Err(RenderError::Device(i32::MIN))`. It needs no device: the size check runs before Metal is asked.

- [ ] **Step 4: Widen the seams the tests need** (design §5.1; open point 2). `src/metal.rs`: `#[cfg(test)] mod tests;` becomes `#[cfg(test)] pub(crate) mod tests;`. `src/metal/tests.rs`: `with_short_waits` becomes `pub(crate)`, and `mod slots;` becomes `pub(crate) mod slots;`. `src/metal/tests/slots.rs`: `stall_slot` and `unstall_slot` become `pub(crate)`. Nothing else widens.

- [ ] **Step 5: Run the tests.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render testing::metal`. Expected: fails to build, no `Renderer` in `testing::metal`.

- [ ] **Step 6: Write the handle.** The line step 3 added to `src/testing.rs`, after `pub mod reference;`, with the doc of design §5.1:

  ```rust
  /// The Metal renderer for tests and tools (Apple targets): draws a [`Scene`] off-screen and reads
  /// the image back.
  #[cfg(target_vendor = "apple")]
  pub mod metal;
  ```

  `src/testing/metal.rs`:
  - `new` is `skip_missing_device(std::env::var(SKIP_VARIABLE).ok().as_deref(), crate::metal::Renderer::new(surface))`, mapped into the wrapper.
  - `draw` runs, in this order: `self.inner.draw(scene, uploads, clear)?`; `let image = self.inner.read_image();`; `let warnings = self.inner.take_warnings();` (always, so a warning belongs to its own frame); then `image?`, then `Err(RenderError::Unsupported(warning.kind))` for the first warning, else `Ok(image)`. A skipped frame therefore gives the read's `Unsupported("metal no unread frame")`, not its `FenceTimeout`.
  - The module doc: test support, as `testing::reference` is; Apple targets only; draws the position-coordinate shader set only (the routing of `testing::reference::render`); the handle is kept for a scene's frames, because the text painter's uploads arrive a frame at a time. Each `Device` code by value, in plain words: `-2147483648` (`i32::MIN`) a surface side of 0 or above 16,384 px, or a buffer, texture or command buffer Metal did not make; `-2147483647` the readback wait ended first; `-2147483646` a command buffer that failed with no `NSError`; any other value the `NSError` code of a failed compile or command buffer, after which every call returns the same error. A `Device` code prints as "vulkan error {code}".
  - `draw`'s doc: at most 1 s per wait; a skipped frame and a noted warning are `Err`; a warning kind is reported the first time and then at most once per 600 frames on one renderer, so a caller drops the renderer after an `Err`.
  - Every item has a doc comment (`missing_docs`); `Renderer` derives nothing.

- [ ] **Step 7: The dead-code attribute.** Compile the library alone on the Mac (`CARGO_INCREMENTAL=0 cargo clippy -p framebind-render -- -D warnings`). Items such as `committed_frames` stay dead outside tests, so `expect(dead_code)` is expected to stay fulfilled: keep it with the reason `"only tests and the public test handle draw with Metal; some items serve the tests alone"`. If the compiler reports it unfulfilled, narrow it to the items it names, each with its own `#[cfg_attr(not(test), expect(dead_code, reason = ..))]`. Record the outcome.

- [ ] **Step 8: Run the tests again.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render testing::metal` and `metal::tests`. Expected: the four new tests pass, with every slice 1 test. Recorded breaks, each undone at once: `draw` returns `Ok` of an image built from the read's error path (drop the `image?` line and return a zeroed `Image` instead): `a_skipped_frame_is_an_error` fails; the warning check removed: `a_ring_overflow_is_an_error` fails; warnings taken only on success: the second draw of `a_skipped_frame_is_an_error` fails; `skips_metal` accepting `SKIP`: `only_the_exact_skip_value_skips_metal` fails. Slice 1's manual no-device break, for the handle (design §6 item 3): `Gpu::new` returns `Err(RenderError::Unsupported("metal"))` (in place in `src/metal/device.rs`, undone at once; a scratch copy if the file holds foreign changes); with `FRAMEBIND_METAL_TESTS=skip`, `Renderer::new` returns `Ok(None)` after its one line and the handle's device tests return; without it they fail naming `Unsupported("metal")`. Record both runs' counts. This break runs now, before slice B's later tasks touch `src/metal*`.

- [ ] **Step 9: The public-API list.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render --test public_api`. Expected: fails, `added: ["testing.rs: mod metal", "testing/metal.rs: Renderer::draw", "testing/metal.rs: Renderer::new", "testing/metal.rs: struct Renderer"]`, nothing removed. Then `git diff --quiet -- docs/public-api/framebind-render.txt` (exit 0), `UPDATE_PUBLIC_API=1 CARGO_INCREMENTAL=0 cargo test -p framebind-render --test public_api`, and `git diff -- docs/public-api/framebind-render.txt`: exactly those four added lines, in the places design §5.1 names.

- [ ] **Step 10: The docs this task touches** (check each sentence against the code, guideline 62).
  - `CHANGELOG.md`, newest first: "**Added, not breaking: `framebind-render`: `testing::metal` (`Renderer`, `Renderer::new`, `Renderer::draw`), Apple targets only** ([D-RENDER-24](docs/decisions.md#d-render-24), 2026-12-07)": a test handle that draws a scene on Metal off-screen and reads the image back; `new` returns `Ok(None)` only with no device and `FRAMEBIND_METAL_TESTS=skip`; a skipped frame or a noted warning is an `Err`. Migration: none.
  - `docs/decisions.md`: **D-RENDER-24** after D-RENDER-23, in the file's form, holding what is decided now: the public handle and why no feature (design choice 1, both findings, D-API-18, D-TEST-11 to 13), choices 2 to 5 (choice 2 with the coordinator's ruling of 2026-12-07: the gallery calls the public `scene::shadow_spread`, no copy), the skip rule's move (open point 1), and the rule 17 answer. Its status line says the measurement and the maintainer's pick follow (task 5 completes it).
  - `docs/reference/framebind-render.md`: the "Public modules" line names `testing::metal` (Apple targets only); Contents item 9 and the "Metal backend" section gain the handle: its three names, `new`'s `Ok(None)`, `draw`'s errors and the `Device` codes, and "adds no public name" becomes a statement about slice 1.
  - `docs/guides/testing.md` §16: a paragraph on `testing::metal::Renderer` for tests outside the crate, its `Ok(None)` under the opt-out, and its errors.
  - `docs/README.md`: the design's line in the specs list and this plan's row in the plans table ("Metal A").

- [ ] **Step 11: Verify.** From `framebind/`:
  - `CARGO_INCREMENTAL=0 cargo fmt --check`: no line for this slice's files.
  - The host clippy line; the NDK clippy line (the handle is not compiled there); both function-limit lines; the doc line.
  - `CARGO_INCREMENTAL=0 cargo test -p framebind-render`: `test result: ok` for every binary, `public_api` included.
  - `CARGO_INCREMENTAL=0 cargo test -p framebind-render --release a_steady_frame_allocates_nothing`: `1 passed`.

- [ ] **Step 12: List the changed and new files for the coordinator**, with the foreign changes of step 1.

### Task 2: The gallery's Metal harness (size: M)

**Files:**
- Create: `crates/framebind-gallery/src/tests/scene_set/metal.rs`
- Modify: `crates/framebind-gallery/src/tests/scene_set.rs` (one line after `mod island;`), `docs/guides/testing.md` (§16)

**Interfaces:**
- Consumes: `framebind_render::testing::metal::Renderer` (task 1); `framebind_render::scene::shadow_spread`; `framebind_render::testing::{instances, reference::{render, compare_rgba, Image, ImageDifference}}`; `Shown` and its fields, `THEMES`, `theme_name` (parent module); `SceneId::ALL`, `Config::ALL`, `Frame` (`crate::scene_set`).
- Produces, for tasks 3 and 4 (all private to `scene_set/metal.rs`):
  - `const METAL_BOUND_LEVELS: u8 = 4;` whose doc names its twin, `MAX_METAL_CHANNEL_DELTA` in `framebind-render`'s `src/metal/tests.rs`;
  - `enum Tie { Exact, Near }` and `fn edge_tie(edge: f32) -> Option<Tie>`: with `offset = (edge - 0.5) - (edge - 0.5).round()`, `Exact` when `offset == 0.0`, `Near` when `offset.abs() <= 1.0 / 256.0`, `None` otherwise and for a non-finite edge;
  - `fn drawn_shadow_rect(shadow: &ShadowInstance) -> [f32; 4]`: the bounds grown by `framebind_render::scene::shadow_spread(shadow.blur)` on each side, the public reach every shadow draws to; no copy of the rule (open point 3, the coordinator's ruling);
  - `struct TieMask { width: u32, height: u32, marks: Vec<u8>, tied_edges: u64 }` with `const EXACT: u8 = 1` and `const NEAR: u8 = 2` as bits of `marks` (one byte per pixel, row order), `fn tie_mask(scene: &Scene, surface: Size) -> TieMask`, and the step it repeats per rectangle, `fn mark_rect(mask: &mut TieMask, rect: [f32; 4])` (`[x, y, w, h]`), which the tests also call;
  - `#[derive(Default)] struct FrameCounts { px: u64, d1: u64, d2: u64, above: u64, above_exact_tie: u64, above_near_tie: u64, above_off_tie: u64, largest: u8, largest_off_tie: u8, tie_px: u64 }` and `fn frame_counts(reference: &Image, metal: &Image, mask: &TieMask) -> FrameCounts`;
  - `#[derive(Default)] struct Classes { lines: u64, scaled_glyphs: u64, color_glyphs: u64, non_finite: u64 }`, `fn classes(scene: &Scene) -> Classes`, and `fn any_non_finite(values: &[f32]) -> bool`, which `classes` calls on each instance's public fields;
  - `struct MetalFrame<'a> { frame: &'a Frame, scene: &'a Scene, reference: &'a Image, metal: &'a Image }`, `#[derive(Default)] struct JobTimes { open: Duration, reference: Duration, metal: Duration, compare: Duration }`, and `fn draw_job(id: SceneId, config: Config, dark: bool, each: impl FnMut(MetalFrame<'_>)) -> Result<Option<JobTimes>, RenderError>` (`Ok(None)` under the opt-out with no device);
  - `fn each_job() -> impl Iterator<Item = (SceneId, Config, bool)>`: the 64 jobs in the order of `each_scene_job`.

- [ ] **Step 1: Read the shared files.** `git diff -- crates/framebind-gallery/src/tests/scene_set.rs docs/guides/testing.md`. Edit by adding only.

- [ ] **Step 2: Add the module.** `crates/framebind-gallery/src/tests/scene_set.rs`: `#[cfg(target_vendor = "apple")] mod metal;` in the list of `mod` lines. Inside `metal.rs`, the handle is named by its full path or `use framebind_render::testing::metal::Renderer;` (the file's own module name is not in its scope).

- [ ] **Step 3: Write the failing helper tests** in `metal.rs` (no device; the gallery's scene-set files keep tests beside their helpers):
  - `exact_and_near_ties_are_told_apart`: `edge_tie(10.5)` is `Exact`; `edge_tie(10.5 + 1.0 / 512.0)` and `edge_tie(10.5 - 1.0 / 256.0)` are `Near`; `edge_tie(10.5 + 1.0 / 128.0)` and `edge_tie(10.0)` are `None`.
  - `a_tied_edge_marks_its_column_over_its_rows`: on 16 by 16, one quad of bounds `(10.5, 4.0, 3.25, 4.0)` (its other edges, 13.75, 4.0 and 8.0, are no ties): column 10 is marked `EXACT` on rows 4 to 7 only, and no other pixel is marked; `tied_edges` is 1. A horizontal tie (a quad of bounds `(2.0, 6.5, 5.0, 3.0)`) marks row 6 on columns 2 to 6 only. The span is the rows (or columns) whose centres lie in `[start, end)`, with no margin (design §8's choice, taken here; a margin changes this test and `edges_off_the_surface_mark_nothing` together and is recorded).
  - `shadows_are_masked_at_their_drawn_edges`: a shadow of bounds x 16.5, blur 2.0 marks column 10 (its drawn edge 10.5); a shadow of bounds x 10.5, blur 1.25 (drawn edge 6.75) marks nothing at column 10; a shadow of blur -2.0 and bounds x 10.5 marks column 10 (a negative blur grows nothing, as the twin does). The expected columns are worked out by hand from 3 × blur, so the test pins the harness's use of `shadow_spread` at the drawn edge with no copy of the rule in the code.
  - `glyphs_are_masked_at_their_bounds`: a grey glyph and a colour glyph with a tied bound mark their column.
  - `non_finite_edges_mark_nothing` (Review Focus 1): `edge_tie` of `f32::NAN`, `f32::INFINITY` and `f32::NEG_INFINITY` is `None`; `mark_rect` on a fresh 16 by 16 mask with `[f32::NAN, 2.0, 4.0, 4.0]`, `[0.5, f32::NAN, 4.0, 4.0]`, `[0.5, 2.0, f32::INFINITY, 4.0]` and `[0.5, 2.0, 4.0, f32::NAN]` marks no pixel, column 0 and row 0 included. The test calls `mark_rect` directly: `Scene::push_*` drops some non-finite values and keeps others, and the gallery cannot reach the render crate's raw push helpers.
  - `edges_off_the_surface_mark_nothing` (Review Focus 2): on 16 by 16, a tied edge at x -3.5, one at x 20.5 and one at y 40.5 mark nothing; a quad of bounds `(-4.0, -2.0, 14.5, 6.0)` (right edge 10.5, row centres from -1.5 to 3.5) marks column 10 on rows 0 to 3 only.
  - `frame_counts_split_by_the_mask`: two 4 by 4 images equal but for: one pixel 1 level apart, one 2 apart, one 5 apart on an exact-tie pixel, one 9 apart on a near-tie pixel, one 6 apart off the mask. Expected: `px` 16, `d1` 5, `d2` 4, `above` 3, `above_exact_tie` 1, `above_near_tie` 1, `above_off_tie` 1, `largest` 9, `largest_off_tie` 6, `tie_px` the marked count.
  - `unequal_images_are_refused` (Review Focus 5): `frame_counts` panics for images of 4 by 4 and 8 by 2, and for a pixel vector whose length is not a multiple of 4.
  - `classes_count_lines_and_glyph_kinds`: a scene of one line, one grey glyph at its source size, one grey glyph at twice its source size, one colour glyph: `lines` 1, `scaled_glyphs` 1 (a glyph or colour glyph whose `bounds[2..4]` differs from its `uv[2..4]`, the vertex stage's flag), `color_glyphs` 1, `non_finite` 0.
  - `non_finite_values_are_counted`: `any_non_finite` is true for a slice holding `f32::NAN`, `f32::INFINITY` or `f32::NEG_INFINITY` among finite values, and false for finite values only (including `f32::MAX` and `-0.0`). Called directly, as `mark_rect` is, so task 4's "`non_finite` is 0" has a count that can be non-zero (rule 65).

- [ ] **Step 4: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery scene_set::metal`. Expected: fails to build.

- [ ] **Step 5: Write the helpers.**
  - `tie_mask` reads `testing::instances(scene)`: for each quad, grey glyph and colour glyph its `bounds`, for each shadow `drawn_shadow_rect`. For each edge with `edge_tie(e)` not `None`: the pixel column `round(e - 0.5)` over the rows the primitive spans (a vertical edge), or the row over the columns it spans (a horizontal edge), within the surface; the clip is ignored, so the mask is a superset. Positions are converted to indices only after a finite check and a range check against the surface (`i64` first, never `as usize` from a float). A pixel touched by both kinds holds both bits. `tied_edges` counts every tied edge, on or off the surface (slice 1's per-scene exclusion reads it). Lines are not masked.
  - `frame_counts` asserts equal width, height and pixel length, and a length that is a multiple of 4 (as slice 1's `level_counts` does), then one pass over the pixels: the largest channel difference per pixel, the counts of design §5.3, the split by `marks`, and `above_off_tie` for pixels above 4 with no bit.
  - `classes` counts from `testing::instances(scene)`; `non_finite` counts instances of any kind for which `any_non_finite` holds over its public fields.

- [ ] **Step 6: Write the job loop.** `draw_job` follows design §5.2: `Shown::new(id, config, dark)`; `let Some(mut metal) = Renderer::new(shown.surface)? else { return Ok(None) };`; for each `frame` of `id.frames()`: `let scene = shown.draw(frame)`; `let uploads = shown.app.text_painter_mut().take_uploads()` (it drains, so once per frame); `shown.atlases.apply(&uploads)`; the reference image from `render(&scene, shown.clear, shown.surface, &shown.atlases).image`; `metal.draw(&scene, uploads, shown.clear)?`; then `each(MetalFrame { .. })`, timed as `compare`. The other three times are the renderer's open, the reference renders and the Metal draws with their reads. The handle is dropped when the job ends, before the next job's opens. The loop keeps its own lines rather than `golden/measured.rs`'s `render_scene`, whose `Shown::render` drains the uploads inside it (design §8; `measured.rs` stays unchanged). Rendering the reference on a scoped second thread while Metal draws is allowed (design §5.3) and recorded if done.

- [ ] **Step 7: Run the tests again.** `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery scene_set::metal`. Expected: the ten tests pass. Recorded breaks, each undone at once: `drawn_shadow_rect` returning the bounds without `shadow_spread` (`shadows_are_masked_at_their_drawn_edges` fails); the 1/256 in `edge_tie` widened to 1/2 (`exact_and_near_ties_are_told_apart` fails); the range check of `tie_mask` removed (`edges_off_the_surface_mark_nothing` fails or panics).

- [ ] **Step 8: Docs.** `docs/guides/testing.md` §16: the gallery's Metal harness (`crates/framebind-gallery/src/tests/scene_set/metal.rs`): one renderer at a time over the 64 jobs, one upload stream for both renderers, the tie mask and its two kinds, and the measuring command of task 3.

- [ ] **Step 9: Verify.** `CARGO_INCREMENTAL=0 cargo fmt --check` (no line for this slice's files); the host clippy line; `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery`: `test result: ok` (task 3 adds the measuring test). This task changes no code the NDK line or the function limits compile (gallery test code only).

- [ ] **Step 10: List the changed and new files for the coordinator.**

### Task 3: Measure the scene set on Metal, then stop for the maintainer (size: S)

**Files:**
- Modify: `crates/framebind-gallery/src/tests/scene_set/metal.rs` (the measuring test), `docs/status.md`, this plan's Execution notes

**Interfaces:**
- Consumes: everything task 2 produces.
- Produces: the measurement the maintainer decides on; no new name for task 4.

- [ ] **Step 1: Write the measuring test.** `metal_spread_by_scene() -> Result<(), RenderError>`, `#[ignore = "a measurement, run by hand"]`. For each job of `each_job()` it calls `draw_job` and, per frame, `tie_mask`, `frame_counts` (on every frame, no fast path) and `classes`. It asserts only what makes a number meaningful: each frame draws with no error (the `?`). It prints, counts and times only (rule 7):
  - one line per frame: `metal | <scene> | <frame> | <config> | <theme> | px=… d1=… d2=… above=… above_exact_tie=… above_near_tie=… largest=… largest_off_tie=… tie_px=… lines=… scaled_glyphs=… color_glyphs=… non_finite=…`, with `<theme>` from `theme_name`;
  - one line per job: `metal job | <scene> | <config> | <theme> | open_ms=… reference_ms=… metal_ms=… compare_ms=…`;
  - a total line: frames; frames with `above > 0`; frames with `above_off_tie > 0` (a pixel with both bits counts in both tie counts and never in `above_off_tie`, so the three do not add up to `above` when bits overlap); frames slice 1's per-scene exclusion leaves out (`tied_edges > 0` or `non_finite > 0`); the run's wall time.
  A job that returns `Ok(None)` prints the skip line once and the test returns.
  Field names may change within design §5.3's meanings (design §8); record the final ones.

- [ ] **Step 2: Run it in debug.** `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery metal_spread_by_scene -- --ignored --nocapture`. Copy the per-frame lines, the job lines and the total into this task's Execution note. Expected: 172 frame lines, 64 job lines, every frame drawn with no error.

- [ ] **Step 3: Run it under the debug layer.** `MTL_DEBUG_LAYER=1 CARGO_INCREMENTAL=0 cargo test -p framebind-gallery metal_spread_by_scene -- --ignored --nocapture 2>&1 | command grep -iE 'MTLDebug|validation|failed assertion'`. Expected: one line, the banner "Metal API Validation Enabled"; any other line is a defect, reported. Record the run's time.

- [ ] **Step 3a: The no-device break, for the gallery** (design §6 item 3), made as in task 1 step 8: with `FRAMEBIND_METAL_TESTS=skip`, `metal_spread_by_scene` prints the skip line once and returns; without it, it fails naming `Unsupported("metal")`. Undone at once; record both results.

- [ ] **Step 4: Investigate any frame with pixels above 4 outside the mask** as a defect (slice 1 constraint 5; `superpowers:systematic-debugging`). Start from the lowest such frame; candidate classes to compare with the reference's table in `src/testing/reference.rs`: lines (unmasked), nearest glyphs (the fuzzer never drew one at this scale), atlas growth inside a scene (S4 at font scale 1.3: `queue_uploads` drops the steps before an atlas's last resize, where `ReferenceAtlases::apply` applies every step), the S3 scrim, and edges a primitive draws that the mask does not model (a rounded corner, a border's inner edge). Report candidate causes with evidence. Change no code to make a frame pass, widen no bound, leave out no frame or class, pin no tolerance. A scratch experiment runs only in a throwaway test deleted after, and its result is reported, not kept. If lines differ by more than 4 levels, report the line class as its own finding (design §5.4).

- [ ] **Step 5: `docs/status.md`.** A section for this slice: design, plan, D-RENDER-24; task 1's handle and task 2's harness; the measured totals and times; "waiting for the maintainer's pick of design §5.4".

- [ ] **Step 6: Verify.** `CARGO_INCREMENTAL=0 cargo fmt --check` (no line for this slice's files); the host clippy line; `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery`: `test result: ok`, `metal_spread_by_scene` `ignored`; `git status` shows only this slice's files beside the other session's changes.

- [ ] **Step 7: List the changed and new files for the coordinator.**

- [ ] **Step 8: Stop, report, and wait for the maintainer's word.** Send the coordinator the per-frame table, the job times, the totals, both runs' wall times, the debug-layer result and step 4's findings. Ask for the maintainer's decisions on: the option of design §5.4 (A to E); for option B, N; for option D, the subset; the wall-time budget the Metal scene set may add to `cargo test --workspace` on this Mac (design §5.5, open question 1); and whether the comparison tests keep their own pass or fold into the golden pass (design choice 4, with the measured times). **Tasks 4 and 5 do not start until the coordinator says so.**

### Task 4: The Metal bound on the scene set, option A (size: M)

Starts on the coordinator's word after task 3's stop.

**The maintainer's decisions (2026-12-07), from task 3's measurement** (172 frames; no pixel above 4 levels, on or off a tie; largest 2 on 10 frames, all dark theme, translucent scrims and dims; light theme at most 1; the debug run 64 s, of which the reference 23.9 s, Metal 1.8 s and the gallery's counting at opt-level 0 35.1 s; `compare_rgba` over the 172 frames 0.93 s):
1. **The rule is the bound in force, option A of design §5.4:** no pixel more than 4 levels from the CPU reference in any channel, any number at 1 to 4, on every frame, with no exclusion (ties need no special treatment), and no draw error.
2. **The default run** (every `cargo test --workspace` on a Mac) holds one phone size in both themes (about 15 s). The full 172 frames are an ignored test run by hand, and "Verify a change" runs it when Metal code changes.

Options B to E of design §5.4 are not chosen. Design choice 4 is settled by the same numbers: the tests keep their own pass, and `golden.rs` stays unchanged.

**The phone size of the default run: the Poco X8 Pro** (`Config::POCO`, 1268 by 2756 px at 3.25). It holds the worst cases the measurement found: every frame with a tied edge (S2 "scrolled" and "scrolled 1 px down" are tied on the Poco only; S8 "settled" on both sizes) and the one frame with both a tie and a 2-level pixel (S8 "settled", dark). The Pixel 6 is smaller and faster but holds neither the S2 ties nor that frame. Both themes run, because every 2-level frame is in the dark theme.

**Files:**
- Modify: `crates/framebind-gallery/src/tests/scene_set/metal.rs` (the bound constant, the comparison, two device tests, three tests that need no device), this plan's Execution notes

**Interfaces:**
- Consumes: `draw_job`, `each_job`, `MetalFrame`, `tie_mask`, `frame_counts`, `classes`, `frame_line` (task 2 and 3, as built); `framebind_render::testing::reference::compare_rgba`; `Config::POCO`.
- Produces (private to `scene_set/metal.rs`):
  - `const MAX_METAL_CHANNEL_DELTA: u8 = 4;`, which replaces `TOP_BUCKET_LEVELS` (one value, one name, rule 20; the three places that read it change their link). Its doc: the largest channel difference Metal may show against the CPU reference on any pixel, any number of pixels at 1 to it; set by the maintainer in the amendment of the first Metal slice (2026-12-06) and held on the scene set with no exclusion by D-RENDER-24 (2026-12-07); it is also the lower edge of the report's top bucket; its twin is `MAX_METAL_CHANNEL_DELTA` in `framebind-render`'s `src/metal/tests.rs`, which is crate-private test code, and the two change together. The shared name follows rule 90.
  - `type Job = (SceneId, Config, bool);` if the file does not have one.
  - `fn within_bound(reference: &Image, metal: &Image) -> bool`: asserts equal width and height, then `compare_rgba(&reference.pixels, &metal.pixels, reference.width).max_channel_delta <= MAX_METAL_CHANNEL_DELTA` (`compare_rgba` panics on unequal lengths; never formatted with `Debug`, rule 7).
  - `fn bound_failure(job: Job, frame: &MetalFrame<'_>) -> Option<String>`: `None` when `within_bound` holds and `classes(frame.scene).non_finite == 0`; otherwise the detailed pass, `tie_mask` and `frame_counts`, and `Some(frame_line(..))`: names and counts per level, on and off a tie, never a pixel or a position.
  - `struct BoundRun { frames: u64, expected: u64, failures: Vec<String> }`; `fn check_bound(jobs: impl IntoIterator<Item = Job>) -> Result<Option<BoundRun>, RenderError>`: `draw_job` for each job, `bound_failure` for each frame, `expected` the sum of `id.frames().len()` over the jobs; `Ok(None)` when `draw_job` gives `Ok(None)` (the opt-out with no device); a draw error is the `Err`.
  - `fn assert_bound_run(run: &BoundRun)`: panics unless `frames == expected`, `expected > 0` and `failures` is empty; the message gives the count of failing frames and joins their lines.

- [ ] **Step 1: Read the shared files.** `git diff -- crates/framebind-gallery/src/tests/scene_set/metal.rs crates/framebind-gallery/src/tests/scene_set.rs`. This slice owns `metal.rs`; a foreign change there stops the task for the coordinator.

- [ ] **Step 2: Write the failing tests that need no device.**
  - `the_bound_allows_four_levels_not_five`: two 4 by 4 images equal but for one channel of one pixel: 4 levels apart, `within_bound` is true; 5 levels apart (up or down), false; any number of pixels at 4 levels, true. The literals 4 and 5 are in the test, so changing the constant alone fails it; its message names the twin in `framebind-render`'s `src/metal/tests.rs`. Images of 4 by 4 and 8 by 2 make `within_bound` panic.
  - `a_failing_frame_reports_its_counts`: with an empty `Scene` and two 4 by 4 images, `bound_failure` is `None` for equal images and for a 4-level pixel; for a 6-level pixel it is `Some(line)` and the line equals `frame_line` of the same job, frame name and counts (`above=1`, `largest=6`, `largest_off_tie=6`), so the failure carries the per-level counts of the measurement and nothing else.
  - `a_run_that_draws_too_few_frames_fails`: `assert_bound_run` panics for `BoundRun { frames: 0, expected: 86, failures: vec![] }`, for `frames: 85, expected: 86`, for `expected: 0`, and for one failure line; it returns for `frames == expected > 0` with no failure. This keeps a loop that draws nothing from passing (rule 65).

- [ ] **Step 3: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery scene_set::metal`. Expected: fails to build (`within_bound`, `bound_failure`, `BoundRun` do not exist).

- [ ] **Step 4: Write the constant and the helpers** of the Interfaces block. `TOP_BUCKET_LEVELS` goes; `frame_counts`, `FrameCounts` and `Spread` read `MAX_METAL_CHANNEL_DELTA`, and the measuring test's output does not change.

- [ ] **Step 5: Write the two device tests.**
  - `poco_frames_stay_within_the_metal_bound` (default run): `check_bound(each_job().filter(|&(_, config, _)| config == Config::POCO))`, then `assert_bound_run`; `Ok(None)` returns. A doc comment gives the maintainer's decision of 2026-12-07 and why the Poco (the worst cases above).
  - `every_frame_stays_within_the_metal_bound`: the same over `each_job()`, `#[ignore = "the whole scene set on Metal, about 30 s; run by hand and when Metal code changes"]`.
  Both return `Result<(), RenderError>`, so a draw error or a warning fails them with its `RenderError` (names and codes only).

- [ ] **Step 6: Run them.**
  - `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery scene_set::metal`: the three new tests and `poco_frames_stay_within_the_metal_bound` pass; record the Poco test's time (expected about 17 s in debug: about 57% of the reference's 23.9 s, since the Poco frames are 1.35 times the Pixel 6's pixels, plus about 1 s of Metal, 0.5 s of `compare_rgba` and the app's frames).
  - `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`: passes; record the time (expected about 30 s).
  - Recorded breaks, each undone at once: `MAX_METAL_CHANNEL_DELTA` set to 1: `the_bound_allows_four_levels_not_five` fails, and `poco_frames_stay_within_the_metal_bound` fails naming the Poco's 2-level dark frames with their counts (the device test can fail, rule 65); `within_bound` with `<` for `<=`: `the_bound_allows_four_levels_not_five` fails; `check_bound` counting one frame per job: `poco_frames_stay_within_the_metal_bound` fails on the frame count; `bound_failure` skipping the `non_finite` check: no test fails, since no real frame holds one; record that `classes_count_non_finite_instances` and `non_finite_values_are_counted` hold the count and that the check is one `||`.

- [ ] **Step 7: Verify.** `CARGO_INCREMENTAL=0 cargo fmt --check` (no line for this slice's files); the host clippy line; `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery`: `test result: ok`, with `metal_spread_by_scene` and `every_frame_stays_within_the_metal_bound` `ignored`; `MTL_DEBUG_LAYER=1 CARGO_INCREMENTAL=0 cargo test -p framebind-gallery poco_frames_stay_within_the_metal_bound 2>&1 | command grep -iE 'MTLDebug|validation|failed assertion'`: the banner line only.

- [ ] **Step 8: List the changed and new files for the coordinator.**

### Task 5: The docs, the closing runs and the whole verify (size: M)

Starts after task 4 is reviewed.

**Files:**
- Modify: `docs/decisions.md` (D-RENDER-24 completed; one line each in D-RENDER-23 and D-TEST-12), `docs/reference/framebind-render.md`, `docs/guides/testing.md`, `docs/status.md`, `AGENTS.md` (the map row, two Commands lines, "Verify a change" step 3b, all added), `docs/architecture.md` (§15), `CHANGELOG.md` (only if task 4 changed what the entry says), `docs/README.md`, `docs/specs/2026-12-05-metal-backend-slice-1-design.md` (a status line on §8 item 1), the design's status line, this plan (status, Execution notes)

**Interfaces:**
- Consumes: every name above; the results recorded in tasks 1 to 4.
- Produces: the docs of design §10; the closing runs.

- [ ] **Step 1: Read each shared doc's diff.** `git diff -- AGENTS.md docs/decisions.md docs/architecture.md docs/status.md docs/reference/framebind-render.md docs/guides/testing.md docs/README.md CHANGELOG.md docs/specs/2026-12-05-metal-backend-slice-1-design.md`. In files with foreign changes, add only; a line the design asks to change that holds a foreign change stops the step for the coordinator.

- [ ] **Step 2: Write the docs** (each sentence checked against the code, guideline 62).
  - `docs/decisions.md`: D-RENDER-24's decision and status gain the measurement (totals, times, findings of task 3 step 4), the maintainer's decisions of 2026-12-07 (option A with no exclusion; the Poco in both themes by default, the full set by hand and in "Verify a change" step 3b; options B to E not chosen; choice 4 settled as a pass of its own), the gallery's `MAX_METAL_CHANNEL_DELTA` and its twin, and the tests built with their times; D-RENDER-23 gains a line: "The scene set" is D-RENDER-24's, and "No public name is added" holds for slice 1 only; D-TEST-12 gains a line: the scene set is also drawn on Metal (D-RENDER-24).
  - `docs/reference/framebind-render.md`, "Metal backend": the gallery's tests hold the Metal bound on the scene set through the handle (the Poco frames by default, all 172 by hand).
  - `docs/guides/testing.md` §16: `poco_frames_stay_within_the_metal_bound` (default run, its time), `every_frame_stays_within_the_metal_bound` (ignored, its command and time), the rule with no exclusion, the fast path and what a failure prints, and the gallery's constant with its twin.
  - `AGENTS.md` (add only): the `framebind-render` row of the repository map names the public test handle; the Commands table gains a "Metal scene set" row with the full-set line (`CARGO_INCREMENTAL=0 cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`) and the measuring line (`CARGO_INCREMENTAL=0 cargo test -p framebind-gallery metal_spread_by_scene -- --ignored --nocapture`); "Verify a change" gains `3b.` after 3a (the maintainer approved such a line, 2026-12-07): on a Mac, when Metal code changed (`crates/framebind-render/src/metal.rs`, `src/metal/`, `src/testing/metal.rs`, `build.rs`'s MSL step, `shaders/msl.rs`, `shaders/slots.rs` or a WGSL shader), the full-set line ([D-RENDER-24](docs/decisions.md#d-render-24)).
  - `docs/architecture.md` §15: the Metal row names `src/testing/metal.rs` (the handle) and the gallery's `tests/scene_set/metal.rs` (the harness). Run `scripts/check-doc-facts.sh`.
  - `docs/status.md`: the slice built, the maintainer's decisions of 2026-12-07, the test times, and open items.
  - `docs/README.md`: the design's line says built; this plan's row gives the date and the tasks.
  - The slice 1 design §8 item 1 and this design's status line: built, with this plan's link; this design's status line already records the maintainer's decisions of 2026-12-07 and gains open point 3's ruling (the public `scene::shadow_spread` replaces its copy and `shadow_reach_matches_the_reference`); this plan's status line.

- [ ] **Step 3: The breaks of design §6 item 3.** Each is recorded in tasks 1 to 3 (the no-device break in task 1 step 8 and task 3 step 3a); task 4's tests record their own. Check that the Execution notes hold every one; run none again in `src/metal*`, which slice B may be editing by then.

- [ ] **Step 4: The debug-layer runs.** `MTL_DEBUG_LAYER=1 CARGO_INCREMENTAL=0 cargo test -p framebind-render metal 2>&1 | command grep -iE 'MTLDebug|validation|failed assertion'` and the same for `cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`. Expected: the banner line only.

- [ ] **Step 5: The whole "Verify a change"** (AGENTS.md at HEAD; steps 1 to 9 and 12, with 3a, 3b, 4a and 7a; step 10 applies, the public-API list changed; step 11 does not, no device check). Each passes; report failures exactly as printed.
  1. `CARGO_INCREMENTAL=0 cargo fmt --check`: no line for this slice's files.
  2. The host clippy line.
  3. `CARGO_INCREMENTAL=0 cargo test --workspace`: every binary `ok`. 3a. `CARGO_INCREMENTAL=0 cargo test -p framebind-render --release a_steady_frame_allocates_nothing`: `1 passed`. 3b. `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`: `1 passed` (Metal code changed in this slice).
  4. The NDK clippy line. 4a. Both function-limit lines.
  5. The doc line.
  6. `CARGO_INCREMENTAL=0 cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.
  7. `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/measure-test.sh`, `scripts/compare-test.sh`, `scripts/check-size-test.sh`, `scripts/check-size.sh`, `scripts/check-doc-facts-test.sh`, `scripts/check-doc-facts.sh`, `scripts/battery-ab-test.sh`, `scripts/lab-energy-test.sh`, `bun test scripts/`: exit 0 each. 7a. `scripts/check-target-deps-test.sh` and `scripts/check-target-deps.sh`: exit 0.
  8. `(cd android && ./gradlew :host:testDebugUnitTest :plugin-demo:testDebugUnitTest :plugin-live-update:testDebugUnitTest :gallery:testDebugUnitTest)`: `BUILD SUCCESSFUL`.
  9. `scripts/build-android.sh debug`: `BUILD SUCCESSFUL`, the gallery APK written.
  10. `git diff -- docs/public-api/framebind-render.txt`: the four lines of design §5.1 only; `command grep -rn 'testing::metal' docs CHANGELOG.md`: every example names `new` and `draw` with their current signatures.
  12. Delete the temporary files this slice made (scratch copies, throwaway tests); `git diff --quiet -- Cargo.lock`; `git status` shows only this slice's files beside the other session's changes.

- [ ] **Step 6: List the changed and new files for the coordinator**, with the foreign changes of step 1.

## Open points for the coordinator

1. **The skip rule moves out of the test module.** The design says `Renderer::new` reads `skips_metal` and lists `metal/tests.rs` only for seams (constraint 6, §5.6). `skips_metal` and `SKIP_VARIABLE` are private items of `src/metal/tests.rs`, which is `#[cfg(test)]`, and the gallery builds `framebind-render` without `cfg(test)`, so non-test code cannot call them. Task 1 moves both to `src/metal.rs` as `pub(crate)`, with a new `skip_missing_device` that the handle's `new` and slice 1's `device_or_skip` both call, so the rule and its printed line exist once. No public name is added.
2. **The seams are wider than the design says.** The design calls the seams `pub(super)` in `metal/tests.rs`. Only `with_short_waits` is; `stall_slot` and `unstall_slot` are private functions in `src/metal/tests/slots.rs`, and `mod tests` (in `metal.rs`) and `mod slots` (in `metal/tests.rs`) are private modules. For `crate::testing::metal::tests` to reach them, task 1 makes five items `pub(crate)`, all under `cfg(test)`: the `tests` module, `with_short_waits`, the `slots` module, `stall_slot`, `unstall_slot`. `slots.rs` is not in the design's file list.
3. **Resolved: the coordinator's ruling, 2026-12-07: the public `scene::shadow_spread` replaces the design's copy.** `framebind_render::scene::shadow_spread(blur)` is `3.0 * blur.max(0.0)`, the reach of `shadow_vs_main`, and is already public, so the gallery calls it (rule 20; no new public name). The design's copy and its test `shadow_reach_matches_the_reference` (design choice 2, §6 item 3's 2 × blur break) are dropped; `shadows_are_masked_at_their_drawn_edges` pins the harness's use of it. To note in the design's Execution notes (or its status line) when the slice is recorded.
4. **The design's status line.** It says this plan was written and revised on 2026-12-06 for the maintainer's decisions on the handle and rule 17; this file is new on 2026-12-07 and carries those decisions as the design states them.
5. **A repeated warning on one handle is `Ok`.** `take_warnings` reports a kind the first time and then at most once per 600 frames (`vulkan/warnings.rs`), so a second overflow on one handle within 600 frames returns `Ok` (design choice 3 accepts this: a job's handle is new and draws at most 11 frames). Task 1 states it in `draw`'s doc and drains the warnings on every call, so a stale warning never fails a later frame.

## Execution notes

### Tasks 1 and 2: the recorded breaks (2026-12-07)

Design §6 item 3's breaks, each made in place or in a scratch copy and undone at once; the results are from the tasks' reports.

- The handle (task 1): `draw` returning a zeroed 1 by 1 image in place of `image?` fails `a_skipped_frame_is_an_error`; the warning check removed fails `a_ring_overflow_is_an_error`; warnings taken only on success fails `a_skipped_frame_is_an_error`; `skips_metal` made case-insensitive (it accepts `SKIP`) fails `only_the_exact_skip_value_skips_metal`.
- The no-device break (task 1): `Gpu::new` returning `Err(Unsupported("metal"))` in `src/metal/device.rs`. With `FRAMEBIND_METAL_TESTS=skip` the handle's three device tests print the skip line and the module passes (4 passed); without it, 3 fail with `a Metal renderer: Unsupported("metal")`. The gallery's side is the `sandbox-exec` run of task 3 below.
- The harness (task 2): the drawn shadow's spread multiplied by 0 fails `shadows_are_masked_at_their_drawn_edges` (this replaces the design's 2 × blur copy break, which went with the copy: the gallery calls `scene::shadow_spread`); `NEAR_TIE_PX` widened from 1/256 to 1/2 fails `exact_and_near_ties_are_told_apart` and six more; the range check of `line_index` removed fails `edges_off_the_surface_mark_nothing`; the finite check of `mark_rect` removed fails `non_finite_edges_mark_nothing`; the `any_non_finite` call for glyphs dropped fails `classes_count_non_finite_instances`; the four size asserts of `frame_counts` each fail their own test; `Tie::Near` mapped to `EXACT` fails `a_near_tie_has_its_own_bit`; the near-tie count made `marks == NEAR` fails `a_pixel_with_both_kinds_counts_in_both`; the scaled-glyph count removed for colour glyphs fails `a_scaled_colour_glyph_is_counted_as_scaled`; the upper clamp of `centre_span` replaced by `max(0)` fails `a_centre_span_is_cut_to_its_limit`.
- Task 4's breaks are in its note below.

### Task 3: the measurement (2026-12-07, Apple M4, debug build)

- The test is `metal_spread_by_scene` in `crates/framebind-gallery/src/tests/scene_set/metal.rs`. The per-frame line has the fields of design §5.3 plus `tied_edges` (tied edges seen, on the surface or off it). The job line has `open_ms`, `reference_ms`, `metal_ms` and `compare_ms`; the total line has `frames`, `frames_above`, `frames_above_off_tie`, `frames_with_a_tie_or_non_finite` and `wall_ms`. The mask's span is the half-open `[start, end)` of pixel centres along the edge (task 2); a pixel at the corner of two tied edges can stay unmarked, which counts it as above-the-bucket off a tie. No frame reached that case, because no frame has a pixel above 4 levels.
- Run 1 (debug): 172 frame lines, 64 job lines, every frame drawn with no error; `metal total | frames=172 frames_above=0 frames_above_off_tie=0 frames_with_a_tie_or_non_finite=8 wall_ms=64396` (`test result: ok`, 64.40 s in the harness, 67.5 s for the whole command including cargo).
- Run 2 (`MTL_DEBUG_LAYER=1`): the same 172 frame lines byte for byte; the only match of `MTLDebug|validation|failed assertion` is the banner "Metal API Validation Enabled"; `wall_ms=63914`.
- By scene (frames; pixels at 1 or more levels; at 2 or more; above 4; largest): S1 12, 51,218, 0, 0, 1. S2 12, 407,647, 0, 0, 1. S3 12, 323,859, 7, 0, 2. S4 16, 53,162, 0, 0, 1. S5 12, 13,321, 0, 0, 1. S6 44, 1,483,512, 0, 0, 1. S7 24, 465,966, 3,444, 0, 2. S8 4, 139,855, 2, 0, 2. S9 8, 4,864,072, 704, 0, 2. The seven calibration scenes, 4 frames each: plain quad 0, 0, 0, 0; rounded quad 64, 0, 0, 1; shadow 257,556, 0, 0, 1; glyphs 35,594, 0, 0, 1; lines 0, 0, 0, 0 (322 line instances); batches 2, 0, 0, 1 (800 line instances); empty 0, 0, 0, 0.
- The 8 frames with a tied edge: S2 "scrolled" and "scrolled 1 px down" on the Poco in both themes (1 tied edge, 1,212 mask pixels, largest 1) and S8 "settled" on both configurations in both themes (3 to 5 tied edges, 72 or 195 mask pixels, largest 1; 2 on the Poco, dark). In each, the largest difference outside the mask equals the largest overall.
- The 10 frames with a largest difference of 2 are in the dark theme (S3 dialog, S7 slide frames 3 and 9, S8 settled on the Poco, S9 part way and settled); none has a tied edge except the S8 one.
- Wall time per part, summed over the 64 jobs of run 1: reference 23.9 s, Metal draw and read 1.8 s, the gallery's counting at opt-level 0 35.1 s, renderer opens 0.2 s (the rest, about 3 s, is the app driving the scenes). A throwaway test (deleted) timed the same frames through `compare_rgba` (opt-level 2): 0.93 s for all 172, and 0 frames with a largest difference above 4.
- The no-device break (step 3a) edited no file (`src/metal*` belongs to the other slice for now): the test binary ran under `sandbox-exec` with `(deny iokit-open)`, which hides the GPU. With `FRAMEBIND_METAL_TESTS=skip` the test printed the one skip line and passed; without it, it failed with `Error: Unsupported("metal")`.
- The full per-frame and per-job lines are in the task 3 report of the coordinator's folder; this note holds the summaries. Task 3 pins no tolerance; it waits for the maintainer's pick of design §5.4.

### Task 4: the Metal bound on the scene set (2026-12-07, Apple M4, debug build)

- The bound is `MAX_METAL_CHANNEL_DELTA` = 4 in `crates/framebind-gallery/src/tests/scene_set/metal.rs`; it replaces `TOP_BUCKET_LEVELS`, and the measuring test's output is unchanged. `check_bound` draws jobs through `draw_job`, `bound_failure` gives a failing frame's `frame_line` (names and counts), `assert_bound_run` refuses a run with fewer frames than its jobs hold, an empty run and any failure. `golden.rs` is unchanged.
- `poco_frames_stay_within_the_metal_bound` (default run): 86 frames (the 32 Poco jobs, both themes), 17.3 s in the harness. `every_frame_stays_within_the_metal_bound` (ignored): 172 frames, 31.5 s. Both pass; with `MTL_DEBUG_LAYER=1` the Poco test's only match is the banner line.
- Tests first: the new tests did not build before `within_bound`, `bound_failure`, `BoundRun`, `check_bound` and `assert_bound_run` existed.
- Breaks, each undone at once: the constant set to 1 fails `the_bound_allows_four_levels_not_five`, `a_failing_frame_reports_its_counts`, `frame_counts_split_by_the_mask` and `poco_frames_stay_within_the_metal_bound` (the last prints the Poco's 2-level dark frames with their counts: S3 dialog, S7 slide frame 9, S8 settled, S9 part way and settled); `<` for `<=` in `within_bound` fails `the_bound_allows_four_levels_not_five`; `check_bound` counting one frame per job fails `poco_frames_stay_within_the_metal_bound` with "the run did not draw every frame"; `bound_failure` without the `non_finite` check fails no test, because no real frame holds a non-finite value: `classes_count_non_finite_instances` and `non_finite_values_are_counted` hold the count, and the check is one `&&` term. Fix round 1 adds `a_non_finite_scene_fails_the_bound` (a quad with an infinite border width, equal images: `bound_failure` gives the frame line with `non_finite=1`); with the term removed it fails, with it restored it passes. The Poco test also asserts its filter keeps 32 jobs (every scene, both themes).

### Task 5: the docs and the closing runs (2026-12-07, Apple M4)

- Docs written: `docs/decisions.md` (D-RENDER-24 gains the measurement, the maintainer's rule, the constant and its twin, the tests built with their times; a line each in D-RENDER-23 and D-TEST-12), `docs/guides/testing.md` section 16 (the bound on the scene set, both tests with commands and times, the fast path and what a failure prints, the twin constants), `docs/reference/framebind-render.md` ("Limits and tests"), `docs/architecture.md` section 15 (the Metal row names the handle and the gallery's harness), `docs/status.md`, `docs/README.md`, `AGENTS.md` (the map row, the "Metal scene set" command row, "Verify a change" step 3b, added only), the two designs' status lines and item 1 of the first slice's section 8, and this plan. `CHANGELOG.md` is unchanged: its entry still states what the handle does.
- Shared files read first with `git diff`: `AGENTS.md`, `docs/architecture.md`, `docs/decisions.md`, `docs/guides/testing.md`, `docs/README.md`, `docs/status.md` hold slice B's changes (the `framebind-host` crate, its renames and moved paths) on other lines; every edit here is an added line or words added to a line with none of them. The scene-set design's status line already held the coordinator's record of the maintainer's decisions of 2026-12-07; the added sentences follow it.
- The debug-layer runs: `MTL_DEBUG_LAYER=1 cargo test -p framebind-render metal` (81 passed, 3 ignored) and the same for `every_frame_stays_within_the_metal_bound -- --ignored` (1 passed, 29.86 s) print the banner "Metal API Validation Enabled" only.
- The breaks of design §6 item 3 are recorded above (tasks 1 to 4); none was run again.
- The first NDK clippy run of "Verify a change" step 4 failed inside slice B's files (`crates/framebind-android/src/lib.rs:209`, a private `renderer` method of `framebind-host/src/app_config.rs`); a later run, after slice B's edit, passed. The per-crate NDK forms for `framebind-render` passed on every run.


### The final review's fix wave (2026-12-07)

- The task 5 docs review and the final whole-slice review gave 17 items, all fixed in one wave and checked by one re-review. The departures from the tasks above: `each_job()` (task 2) is removed and the tests call `scene_jobs()`, the parent module's list of jobs, which its `each_scene_job` uses too; the printed field `frames_left_out_by_slice_1` is `frames_with_a_tie_or_non_finite`; `skips_metal` is private; the test helpers `CLEAR`, `surface` and `quad` are defined once in `framebind-render`'s `src/metal/tests.rs`, and `blank_image` once in the gallery's `scene_set.rs`.
