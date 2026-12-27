# Metal slice A: the gallery's scene set on Metal against the CPU reference (design)

**Date:** 2026-12-06
**Status:** approved by the maintainer on 2026-12-06; the plan is `docs/plans/2026-12-06-metal-scene-set.md` (written 2026-12-06; revised the same day for the maintainer's decisions on the handle and on rule 17, and for the builder check). Revised for the maintainer's decision of 2026-12-06: no Cargo feature; the handle is public in `testing`, as `testing::reference` is (constraint 1). The slice is item 1 of the first Metal slice's §8 ("The scene set on Metal"). The sibling slice B design (D-RENDER-25, D-IOS-18) asks that this slice lands first. The maintainer's decisions at the stop (2026-12-07), after the measurement of 172 frames (no pixel above 4 levels, largest 2): option A of §5.4, the bound in force on every frame with no exclusion and no draw error; the default run holds one phone size in both themes (the Poco, picked for its worst cases), and the full set is an ignored test run by hand and in "Verify a change" when Metal code changes (§5.5, open question 1, answered); options B to E are not chosen (plan, task 4). Built on 2026-12-07 ([plan](../plans/2026-12-06-metal-scene-set.md), [D-RENDER-24](../decisions.md#d-render-24)). Open point 3 is ruled: the gallery calls the public `scene::shadow_spread` (`3.0 * blur.max(0.0)`, the reach of `shadow_vs_main`), so the design's copy of the reach and its test `shadow_reach_matches_the_reference` do not exist, and `shadows_are_masked_at_their_drawn_edges` pins the harness's use of it.
**Note, 2026-12-07 (the final review of the slice):** §5.1's table says a `Device` code of a failed compile or command buffer is followed by the same error on every later call. The code does not do that. A failure the draw finds (the wait or the encoding) is returned by every later call; a failure the readback finds is returned once and does not poison the renderer, so a later `draw` can return `Ok`; a failed shader compile is an error of `new`. A caller drops the renderer after any `Err`. The table above stays as it was written.
**Surfaces:** `crates/framebind-render` (one public module for Apple targets, `testing::metal`, and its three names in the public-API list), `crates/framebind-gallery` (one test module). No `Cargo.toml`, `Cargo.lock` or scanner change. Edits to shared files are small and additive (§5.7).
**Decision label (proposed):** D-RENDER-24, the scene set on Metal and the public test handle. `docs/decisions.md` has D-RENDER-23 as its last render heading.
**Read first:** [`2026-12-05-metal-backend-slice-1-design.md`](2026-12-05-metal-backend-slice-1-design.md) (constraint 5 with its amendment, §4.2 choice 4, §8 item 1) and its plan's "Execution notes"; `docs/decisions.md` D-RENDER-23, D-TEST-12, D-API-18; `AGENTS.md` rules 12, 17, 20, 39.

Paths are relative to `framebind/`. "To verify" marks a statement the builder checks on this Mac before code relies on it.

## 1. Intent and the why

Slice 1 proved that Metal draws Framebind's position-coordinate shaders correctly on the M4, on hand-built scenes and on the fuzzer's 64 by 64 scenes. It did not draw a real screen. This slice draws the gallery's scene set (S1 to S9 and the seven calibration scenes, both phone configurations, both themes, every frame) on Metal and compares each frame with the CPU reference renderer, which the gallery's tests already use. Real screens bring what the fuzzer never drew: nearest glyphs (the fuzzer draws every glyph scaled), thousands of instances on 3.5 million pixels, atlas growth inside a scene (S4 at font scale 1.3), a translucent full-surface scrim (S3), and box edges at fractional pixel positions from the 3.25 and 2.625 scales.

As in slice 1, the slice measures first and stops for the maintainer before any tolerance is written into a test.

## 2. Constraints

1. **The handle is public, with no feature (the maintainer, 2026-12-06).** `framebind_render::testing::metal::Renderer`, gated only by `#[cfg(target_vendor = "apple")]`, documented as test support, and listed in `docs/public-api/framebind-render.txt` (regenerated with `UPDATE_PUBLIC_API=1`, rule 12). This is D-TEST-12's pattern for `testing::reference` and D-API-18's for `testing::instances`. No Cargo feature, no scanner change, no second build of any crate.
2. **A small surface (rule 39).** Only `Renderer`, `new` and `draw` are public, with the `RenderError`, `Scene`, `TextureUpload`, `Rgba`, `Size` and `Image` types they use, all public today. A comparison helper lives in the gallery's tests or stays crate-private; the skip rule sits inside `new`, with no name of its own (choice 2).
3. **Measure first (the maintainer, 2026-12-06).** The first step measures on the real screens and stops for the maintainer before a tolerance is pinned in a test.
4. **The Metal bound in force** (slice 1, amended 2026-12-06): no pixel more than 4 levels from the reference in any channel, any number at 1 to 4; scenes with a non-finite value or a drawn edge within 1/256 px of a pixel centre were left out; an exact guard holds opaque colours byte for byte. This slice neither widens it nor excludes a class on its own: only the maintainer does (slice 1 §5.7).
5. **The public-API test reads source text, not the compiled crate.** `crates/framebind-core/tests/surface/mod.rs` lists every `pub` item of every non-test file and skips only `tests.rs`, `tests/`, `test_support` and items or out-of-line modules under an attribute that starts with `#[cfg(test)]` or `#[cfg(fuzzing)]` (`is_unshipped_cfg`; read in the code). An item under `#[cfg(target_vendor = "apple")]` is therefore listed on every host, Linux included, and the list is the same file on every platform. Hiding an out-of-line test module is per folder (`test_modules_declared_for`), so `#[cfg(test)] mod tests;` in `src/testing/metal.rs` hides `src/testing/metal/tests.rs`, and `src/testing/metal.rs` does not collide with the private `src/metal.rs`.
6. **What the gallery cannot reach.** Slice 1's helpers are crate-private test code: `metal_or_skip`, `SKIP_VARIABLE`, `level_counts`, `has_edge_tie`, `has_non_finite` and `MAX_METAL_CHANNEL_DELTA` (`src/metal/tests.rs`), and `shadow_vs_main` (`testing::reference::shaders`, `pub(crate)`). They stay so (constraint 2). The gallery's test code builds at opt-level 0; `framebind-render`, and so the public `compare_rgba`, at opt-level 2 in the dev profile.
7. **Layout does not snap boxes.** `framebind-core/src/paint.rs`: "Nothing is rounded here (glyph placement snaps to pixels inside `framebind-text`)." A box edge at d dp lands at 3.25 d px on the Poco, on a pixel centre line when d ≡ 2 (mod 4), and at 2.625 d px on the Pixel 6, on a centre line when d ≡ 4 (mod 8). Fractional scroll offsets (S1, S2) move every edge. A scene-level exclusion of edge ties, as slice 1 used, is likely to leave out nearly every frame; the measurement counts it (§5.4).
8. **The set's size.** `screenshots/reference/scene-set.txt` holds 172 `image` lines for `aarch64-apple-darwin`: 43 frames, each at 2 configurations in 2 themes. A Poco frame is 1268 × 2756 = 3,494,608 px (14 MB of RGBA). The largest frame packs 132,352 instance bytes (`cost` lines, `instance_bytes`); the ring gives each of its 2 slots 2 MiB (`RING_BYTES` 4 MiB, `FRAMES_IN_FLIGHT` 2).
9. **The shared folder.** Another session (`claude2`) edits `framebind/` at the same time; the gallery's files may hold its changes. Each edit to a shared file is small and additive, after `git diff -- <file>`. The work is committed with a temporary index (`GIT_INDEX_FILE`) when the maintainer asks.
10. **Rule 7.** No test output prints a pixel, a position or an image: names, counts and times only.

## 3. Goals, non-goals, anti-goals

**Goals**
- The public handle `framebind_render::testing::metal::Renderer` on Apple targets (§5.1).
- A gallery harness that draws every frame of the set through `App`, feeds one upload stream to both the reference and Metal, and compares the two images.
- The measuring step on all 172 frames, with per-pixel attribution to edge ties (§5.3), and its stop.
- After the maintainer's answer: the tests of the option the maintainer picks (§5.4).

**Non-goals**
- Any other shader set on Metal (clamped, opaque path, depth, partial redraw): slice 1 §8 items 2 to 7. The reference's `render` is the position-coordinate routing, which is what Metal draws.
- A `Backend` for Metal, a layer, a host.
- Golden Metal hashes: the GPU's rounding is not the CPU's, and a driver update can move a level.

**Anti-goals**
- A public name beyond the three of constraint 2.
- Widening the Metal bound, or leaving a class out, without the maintainer.
- A Metal test that passes without a device, except under `FRAMEBIND_METAL_TESTS=skip`.

## 4. Choices

**Choice 1: how the gallery reaches Metal.**

| Option | Trade-off |
| --- | --- |
| a. A test-only Cargo feature (`metal-test`) turned on in the gallery's dev-dependencies, the module out of the list | Considered and rejected (the maintainer, 2026-12-06). The public-API test scans text and lists a feature-gated `pub` item anyway, so the list stays only with a scanner change that calls a feature any dependent can turn on "unshipped". And the workspace checks unify the feature on: `cargo test --workspace` and clippy `--all-targets` build `framebind-render` with it, `-p framebind-render`, `cargo doc` and step 4a without it, so every crate on render builds twice and no step lints or documents the gated code. D-API-18, D-TEST-11, D-TEST-12 and D-TEST-13 rejected a feature for the same unification |
| b. Public in `testing`, Apple targets only, in the list | **Chosen** (the maintainer, 2026-12-06). One build; `cargo doc` and every clippy step on this Mac check it; three names in the list |

**Choice 2: where the skip check, the counting and the classing live** (constraints 2, 6).

| Option | Trade-off |
| --- | --- |
| a. The skip rule in `Renderer::new`; the counting and classing in the gallery's test module | No new public name. The skip rule has one reader. The gallery holds the level counts, the 1/256 px test and the shadow's drawn quad (bounds grown by 3 × blur); slice 1's versions are crate-private test code the gallery cannot call. The counting runs at opt-level 0 |
| b. More public names (`skip_requested`, `compare`, `Comparison`) | One copy, at opt-level 2; against constraint 2 |

**Chosen: a** (constraint 2; the skip rule in the handle is the coordinator's call, 2026-12-06). `Renderer::new` returns `Ok(None)` when no Metal device exists and `FRAMEBIND_METAL_TESTS` is exactly `skip`, through the same crate-private decision slice 1's `metal_or_skip` reads (`skips_metal`), so the gallery copies nothing for it. The 3 × blur growth stays a copy in the gallery's tests (the coordinator's call, 2026-12-06), with a doc comment naming its twin (`shadow_vs_main` in `testing/reference/shaders.rs`), and a gallery test holds it against the public reference: `shadow_reach_matches_the_reference` draws one blurred shadow with `testing::reference::render` and checks that the pixels just outside `bounds + 3 × blur` keep the clear colour and the pixels just inside do not. The run-time cost is kept small by §5.3's fast path: `compare_rgba` (public, opt-level 2) gives each frame's differing pixels and largest difference, and the gallery's own pass runs over a frame only when its largest difference is above 4 or when the measurement asks for every count.

**Choice 3: a skipped frame and the warnings, with no `take_warnings`.** The private `Renderer::draw` returns `Ok` for a frame whose slot was late (it notes `FenceTimeout` and keeps the uploads); `read_image` then returns `Unsupported("metal no unread frame")`. A ring overflow drops instances, which reads as a pixel difference. **This design's call:** the handle's `draw` returns `Err` for both. A skipped frame gives `read_image`'s error; a frame that noted a warning (`RingOverflow`, `FenceTimeout`, an atlas plan warning) gives `Unsupported(kind)` with the warning's kind (`&'static str`, as `Warning::kind` is). A warning kind is reported the first time it is noted and then at most once per 600 frames (`vulkan/warnings.rs`, `REPORT_EVERY_FRAMES`); a job's renderer is new and draws at most 11 frames, so a first warning reaches its frame's check (read in the code).

**Choice 4: a pass of its own, or folded into the golden pass.**

| Option | Trade-off |
| --- | --- |
| a. A pass of its own in `scene_set/metal.rs` | Draws every reference image again (the golden pass keeps hashes, not images): about 70 CPU-seconds more |
| b. Metal drawn inside `golden::measure_all` | One reference render per frame; but the golden tests then need a Metal device, and `golden/measured.rs` changes |

**Recommended: a** for the measuring step. The tests after the stop revisit it with the measured times (§5.5).

**Choice 5: one renderer at a time, in the new file's own loop** (the coordinator's call, 2026-12-06). The Metal side of the measuring step and of the later tests runs serially over the 64 jobs (16 scenes, 2 configurations, 2 themes) in `scene_set/metal.rs`, not through `each_scene_job`'s threads: `each_scene_job` and `WAIT_TIMEOUT_MS` do not change. A job's handle lives for its frames, since the text painter's uploads arrive incrementally (the coordinator's call), and is dropped before the next job's opens. The reference images come from the same serial loop, on the same thread: the reference needs the job's own upload stream, and the parallel harness keeps hashes, not images (holding all 172 would take about 2.4 GB).

## 5. The design

### 5.1 The handle

`src/testing.rs` gains, beside `pub mod reference;`:

```rust
/// The Metal renderer for tests and tools (Apple targets): draws a [`Scene`] off-screen and reads
/// the image back.
#[cfg(target_vendor = "apple")]
pub mod metal;
```

`src/testing/metal.rs`; the names and the draw-then-read shape are the coordinator's calls:

| Item | Behaviour |
| --- | --- |
| `pub struct Renderer` | Holds the private `crate::metal::Renderer`, nothing else; no `Debug` that could print an image. Kept alive across a scene's frames |
| `pub fn new(surface: Size) -> Result<Option<Renderer>, RenderError>` | A renderer for `surface` px, `Ok(Some(..))` with a Metal device. With no device: `Ok(None)` when `FRAMEBIND_METAL_TESTS` is exactly `skip`, after printing the one line slice 1 prints, and `Unsupported("metal")` otherwise (the coordinator's call, 2026-12-06). Also `Device(i32::MIN)` for a side of 0 or above 16,384 px, or a buffer Metal did not make; `Device(code)` with the `NSError` code when the MSL does not compile |
| `pub fn draw(&mut self, scene: &Scene, uploads: Vec<TextureUpload>, clear: Rgba) -> Result<Image, RenderError>` | Applies `uploads` in order, draws `scene` over `clear`, waits for the frame (at most 1 s, `WAIT_TIMEOUT_MS`) and returns the image. `Unsupported("metal no unread frame")` when the frame was skipped; `Unsupported(kind)` when the frame noted a warning (choice 3); `Device(i32::MIN + 1)` when the readback wait ends first; `Device(code)` when the command buffer failed, and every later call returns the same error |

The module doc says: test support, as `testing::reference` is; Apple targets only; draws the position-coordinate shader set only; a `Device` code prints as "vulkan error {code}" (slice 1 §9 item 4, open there), and the doc names each Metal code's meaning while the `METAL_*` constants stay `pub(crate)`. Every item has a doc comment (`missing_docs`). The handle adds no `unsafe` and widens no other visibility.

**The list gains exactly four lines**, in this order of the sorted file (`testing.rs` lines sort before `testing/` lines, `metal` before `reference`):

```
testing.rs: mod metal
testing/metal.rs: Renderer::draw
testing/metal.rs: Renderer::new
testing/metal.rs: struct Renderer
```

The first goes after `testing.rs: fn instances` and before `testing.rs: mod reference`; the other three after `testing.rs: struct InstanceData` and before `testing/reference.rs: fn render`. To verify: the regenerated file differs by these four lines only.

**What it costs.** The private module was already compiled for every Apple build; now it is also reachable from a public item, so `metal.rs`'s `#![cfg_attr(not(test), expect(dead_code, reason = "only tests draw with Metal in this slice"))]` changes: in a non-test Apple build `new`, `draw` and `read_image` are used and items such as `committed_frames` stay dead (to verify by compiling; the builder keeps the attribute if the compiler shows it fulfilled, with a reason that names the test handle, or narrows it). An Apple app that never calls the handle links none of it, as D-TEST-12 measured for the reference on Android; no Apple app exists to measure it on, so this is not measured.

**The handle's own tests** (rules 6, 65, 69), in `src/testing/metal/tests.rs`, run by `cargo test -p framebind-render` on a Mac: `draw_returns_the_frame_it_drew` (a known quad against the reference, within the bound); `a_skipped_frame_is_an_error` (a slot made late by hand under slice 1's `with_short_waits`, as `idle_looks_at_every_kept_slot` does; those seams are `pub(super)` in `metal/tests.rs`, so the builder widens what the test needs to `pub(crate)` under `cfg(test)`); `a_ring_overflow_is_an_error`; `an_unusable_surface_is_refused`. Slice 1's `only_the_exact_skip_value_skips_metal` covers the skip decision `new` reads. The no-device path is not a test: `Gpu::new` has no `cfg(test)` hook and none is added, so it stays a recorded manual break (§6 item 3), for the handle and the gallery alike (the coordinator's call, 2026-12-06).

### 5.2 The harness

`src/tests/scene_set/metal.rs`, a child of the module that holds `Shown`, so it reads its private fields with no edit to it. Its own helpers (choice 2): the level counts, the tie mask with the 3 × blur copy, the class counts.

Per job, one after another (choice 5): `Shown::new(id, config, dark)`, then `let Some(mut metal) = metal::Renderer::new(size)? else { return };` at the configuration's surface (the test returns `Result`). Per frame: `let scene = shown.draw(frame)`; `let uploads = shown.app.text_painter_mut().take_uploads()` (it drains, so once per frame); `shown.atlases.apply(&uploads)`; the reference image from `render(&scene, shown.clear, shown.surface, &shown.atlases)`; then `metal.draw(&scene, uploads, shown.clear)` and the comparison. The reference and Metal see one stream in one order.

### 5.3 The measuring step

**What runs.** Every frame of `SceneId::ALL` at both `Config::ALL` in both `THEMES`: 172 images, in the file's own serial loop (choice 5). An ignored test, `metal_spread_by_scene`, run by hand: `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery metal_spread_by_scene -- --ignored --nocapture`. It asserts nothing beyond what makes a number meaningful: each frame draws with no error.

**Per-pixel attribution.** The gallery builds a mask of the pixels a tied edge touches, from `testing::instances(&scene)`. For each quad, grey glyph and colour glyph (its bounds) and each shadow (its drawn quad, bounds grown by 3 × blur) with an edge e where `|e − 0.5 − round(e − 0.5)| ≤ 1/256`: the pixel column `round(e − 0.5)` (a vertical edge) over the rows the primitive spans, or the row (a horizontal edge) over the columns it spans, within the surface, the clip ignored (so the mask is a superset). A tie is exact when the offset is 0, near otherwise. Lines have no mask, as in slice 1; they are counted apart.

**One line per frame**, counts only (rule 7):

`metal | S2 Card feed | scrolled | Poco X8 Pro | dark | px=… d1=… d2=… above=… above_exact_tie=… above_near_tie=… largest=… largest_off_tie=… tie_px=… lines=… scaled_glyphs=… color_glyphs=… non_finite=…`

`d1` and `d2` count pixels at 1 or more and 2 or more levels; `above` counts pixels above 4; `above_exact_tie` and `above_near_tie` count those the mask holds; `largest_off_tie` is the largest difference outside the mask; the last four count instances by class (`non_finite` is expected to be 0 on real screens). Then one line per job with times in ms (renderer open, reference, Metal draw and read, compare) and a total line: frames, frames with `above > 0`, frames with `above` outside the mask, frames that slice 1's per-scene exclusion would leave out (any tie or non-finite value).

**Run time.** The reference part is the golden pass's work again, now on one thread: D-TEST-12 records the `scene_set` group at about 67 CPU-seconds for 160 images. Metal adds per frame one draw, a 14 MB readback copy and a 14 MB wipe, and per job one renderer open with five run-time MSL compiles (64 jobs). The measurement runs the gallery's full count on every frame at opt-level 0. Estimated at about two minutes on this Mac, not measured; the step measures it and the builder reports it at the stop. If the builder renders each frame's reference on a scoped second thread while Metal draws the same frame, that is within the call (one renderer at a time), and the Execution notes say so.

**The stop.** The builder runs the step once in debug, once with `MTL_DEBUG_LAYER=1`, sends the maintainer the per-frame table, the job times and the totals, and waits. A frame with pixels above 4 outside the mask is a defect to investigate first (slice 1 constraint 5), not a class to drop; the builder does not pin a tolerance, widen the bound or leave a frame out.

### 5.4 The tests after the stop: options for the maintainer

The maintainer picks with the measurement in hand. Every option also asserts: each frame draws with no error (so no warning), `non_finite` 0, and the skip rule of slice 1.

| Option | What a test holds | Fits when the measurement shows |
| --- | --- | --- |
| A. Per-pixel rule | No pixel above 4 levels outside the tie mask, on all 172 frames | `above` outside the mask is 0 everywhere |
| B. A with a cap on ties | A, and pixels on the mask at most N levels, N from the measurement | Tie pixels differ by a small, stable amount |
| C. Slice 1's per-scene rule | Frames with any tie or non-finite value left out; no pixel above 4 on the rest | Enough frames stay (the total line counts them) |
| D. A or B on a subset by default | The Pixel 6 light frames (43) in `cargo test --workspace`; the full set as an ignored test run by hand on a Mac | The full set's time is over the budget (§5.5) |
| E. Recorded counts | A file of per-frame counts, keyed by GPU, compared exactly | Not recommended: a driver update moves a level |

Lines (the calibration scene "lines" and any line in S1 to S9) have no class reader; if they differ by more than 4 levels, the line class is a finding for the maintainer before any option is built.

### 5.5 Run time in `cargo test --workspace`

Each Metal comparison test adds the reference renders of its frames (about 0.4 CPU-seconds per Poco frame, from the D-TEST-12 figures) unless folded into the golden pass (choice 4 b), plus the Metal times the step measures; the tests use the `compare_rgba` fast path of choice 2. The budget question for the maintainer: how much wall time may the Metal scene set add to `cargo test --workspace` on this Mac, and is the full set or a subset (option D) in the default run? Answered at the stop, with the measured times (open question 1).

### 5.6 Files

**Created:** `crates/framebind-render/src/testing/metal.rs`; `crates/framebind-render/src/testing/metal/tests.rs`; `crates/framebind-gallery/src/tests/scene_set/metal.rs`; after approval, `docs/plans/2026-12-06-metal-scene-set.md`.

**Changed:** `crates/framebind-render/src/testing.rs` (the gated `pub mod metal;` and its doc); `crates/framebind-render/src/metal.rs` (the dead-code attribute); `crates/framebind-render/src/metal/tests.rs` (the seams the handle's tests need, `pub(super)` to `pub(crate)` under `cfg(test)`); `docs/public-api/framebind-render.txt` (the four lines of §5.1, regenerated); `crates/framebind-gallery/src/tests/scene_set.rs` (one `#[cfg(target_vendor = "apple")] mod metal;` line); `CHANGELOG.md` (one "Added, not breaking" entry for `framebind-render`'s `testing::metal`, migration none).

**Unchanged:** every `Cargo.toml` (the gallery reaches the handle through its existing dev-dependency on `framebind-render`), `Cargo.lock`, `crates/framebind-core/tests/surface/`, `golden.rs` and `screenshots/reference/scene-set.txt`.

### 5.7 Shared files

`crates/framebind-gallery/src/tests/scene_set.rs`, `CHANGELOG.md` and the docs of §10 are files `claude2` may edit. Before each edit the builder reads `git diff -- <file>`; with foreign changes it only adds lines, changes nothing of theirs, and names the file in its list. `docs/public-api/framebind-render.txt` is written only by the regeneration, after `git diff --quiet` on it; a foreign change there stops the task for the coordinator. No `cargo fmt` that rewrites other files (`rustfmt --edition 2024` on this slice's files). Commits use a temporary index holding only this slice's files.

## 6. Verification

From `framebind/`, `CARGO_INCREMENTAL=0`:

1. "Verify a change" steps 1 to 10 and 12 of `AGENTS.md` (3a, 4, 4a and 7a included). On this Mac steps 2, 4a and 5 compile, lint and document the handle. Step 10: the regenerated `docs/public-api/framebind-render.txt` is part of the change and its diff is the four lines of §5.1; `command grep -rn 'testing::metal' docs CHANGELOG.md` finds every example the docs give. Step 11 does not apply.
2. `cargo test -p framebind-render` (the handle's tests) and `cargo test -p framebind-gallery` pass.
3. Breaks (rule 65), each undone at once: `draw` returning `Ok` for a skipped frame (`a_skipped_frame_is_an_error` fails); the warning check removed (`a_ring_overflow_is_an_error` fails); `skips_metal` accepting `SKIP` (`only_the_exact_skip_value_skips_metal` fails); the 3 × blur copy changed to 2 × blur (`shadow_reach_matches_the_reference` fails); the tie mask's 1/256 test widened to 1/2 (the gallery's mask tests fail); slice 1's manual no-device break (`Gpu::new` returns `Unsupported("metal")`), recorded in the Execution notes: with `FRAMEBIND_METAL_TESTS=skip`, `Renderer::new` returns `Ok(None)` after its one line and the handle's and the gallery's Metal tests return; without it they fail naming `Unsupported("metal")`.
4. The measuring step (§5.3) in debug and with `MTL_DEBUG_LAYER=1`: no validation message besides the banner.
5. `scripts/check-target-deps.sh` exits 0; `git diff --quiet -- Cargo.lock`; `git status` shows only this slice's files.

## 7. Rule 17

Rule 17 asks for a native twin and a recorded benchmark for every framework feature. Slice 1's exception (the maintainer, 2026-12-05; D-RENDER-23) rests on the slice having no app, window or screen to compare against SwiftUI, and is recorded for slice 1 only. This slice is the same kind of work: it compares the framework with itself (Metal against the CPU reference), off-screen, with no host; its public handle is test support, not a feature an app uses. **Settled:** the exception covers this slice, and the SwiftUI twin stays owed by the iOS host slice (slice 1 §8 item 9); the full rule applies to slice B, which builds a SwiftUI twin. This is the coordinator's reading of the maintainer's answer of 2026-12-06: every option the question offered named slice A as covered.

## 8. Left to the builder

- The names of the measuring test's line fields, within §5.3's meanings.
- The mask's span along an edge (the rows or columns whose centres lie within the primitive's extent, with or without one pixel of margin), recorded in the Execution notes.
- Whether a failing Metal frame writes the Metal and reference images as PPM under the target folder (`golden/ppm.rs`'s rules), never in the repository.
- The dead-code attribute's final form and reason, as the compiler shows.
- Whether the harness's frame loop shares `golden/measured.rs`'s `render_scene` or keeps its own six lines.
- Whether each frame's reference renders on a scoped second thread while Metal draws (§5.3).

## 9. Open questions

The only open items are the decisions at the stop. Rule 17 is closed (§7).

1. **At the stop:** which option of §5.4, and the wall-time budget for `cargo test --workspace` (§5.5).

### Calls made in this document

The maintainer's (2026-12-06): no Cargo feature; the handle public in `testing`, Apple targets only, in the list. Rule 17: slice 1's exception covers this slice (§7; the coordinator's reading of the maintainer's answer).

The coordinator's calls, 2026-12-06:
- The path `framebind_render::testing::metal::Renderer`; `new` and `draw(scene, uploads, clear) -> Image`, draw then read back; one handle kept alive across a scene's frames; only these three names public.
- `new(surface) -> Result<Option<Renderer>, RenderError>` holds the skip rule: `Ok(None)` with no device under `FRAMEBIND_METAL_TESTS=skip`, `Unsupported("metal")` with no device otherwise (choice 2, §5.1).
- The no-device path is a recorded manual break, not a test, for the handle and the gallery (§5.1, §6 item 3).
- The shadow's 3 × blur growth is a gallery copy naming its twin, held against the public reference by `shadow_reach_matches_the_reference` (choice 2).
- The Metal side runs one renderer at a time in `scene_set/metal.rs`'s own loop; `each_scene_job` and `WAIT_TIMEOUT_MS` do not change; the run time is measured and reported at the stop (choice 5, §5.3).

This design's: a skipped frame and a noted warning as `draw` errors (choice 3); the gallery's own counting and tie mask (choice 2); the reference images from the same serial loop (choice 5); a pass of its own for the measuring step (choice 4); the per-pixel tie mask with exact and near ties split (§5.3); the label D-RENDER-24; a `CHANGELOG.md` entry, since a public item is added.

## 10. Docs owed

Sequenced after `claude2`'s current edits to the same files.

- `docs/decisions.md`: D-RENDER-24 (new: the public handle and why no feature, with choice 1's two findings and D-API-18, D-TEST-11 to 13; choices 2 to 5; the measurement and the maintainer's pick at the stop; the rule 17 answer); a line in D-RENDER-23 ("The scene set" points to D-RENDER-24, and "No public name is added" holds for slice 1 only); a line in D-TEST-12 that the scene set is also drawn on Metal.
- `docs/reference/framebind-render.md`: "Public modules" and "Metal backend" gain `testing::metal`, its three names and its errors; "adds no public name" becomes slice 1's statement only.
- `docs/guides/testing.md` §16: the scene set on Metal, the measuring command, and `Renderer::new`'s `Ok(None)` under the skip rule.
- `CHANGELOG.md`: the entry of §5.6.
- `AGENTS.md`: the `framebind-render` row of the map names the public test handle; the Commands table gains the measuring line.
- `docs/architecture.md` §15: where to change what (the handle, the gallery's Metal harness).
- `docs/status.md`: the slice and its results.
- The plan with its "Execution notes" (rule 42), this design's line in `docs/README.md`, and a status line on slice 1's design §8 item 1 pointing here.
