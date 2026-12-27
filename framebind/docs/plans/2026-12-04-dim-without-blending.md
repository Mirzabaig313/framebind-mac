# Drawing the navigator's dim without a blended layer (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status:** approved with the maintainer's decisions of 2026-12-04 (design §14). Tasks 1 to 6 are done (tasks 1 and 2 in `3e18ce5b`, task 3 in `f23c62c3`, task 4 in `3c69fae0`, task 5 in `26bb1b18`, task 6 in `6339cd09`); task 7's Test Lab proof is done (level with the Compose twin: 0.735 against 0.720 mJ a presented frame, 1.02); its two phone checks wait for the phone; task 8's closing docs are done (2026-12-05), and its whole-change review is next.

**Goal:** the page below a push is darkened by `Visual::darken`, carried down the paint walk and applied by the scene to every primitive's colour, in place of a blended black layer over it. A push darkens the same primitives as today's dim: flat pixels bit for bit, antialiased and translucent pixels up to one level per stacked translucent layer on the reference (S7 held to 2 or less), the focus ring and on-top elements as today. A frame with no dim, and every tree that never sets a darken, has instance bytes equal to today's. The transition reads level with the Compose twin: the ratio of GPU energy per presented frame within one probe 9 run on the Test Lab Pixel 8.

**Architecture:** design [`../specs/2026-12-04-dim-without-blending.md`](../specs/2026-12-04-dim-without-blending.md).

- `Visual::darken`, the alpha of black, travels down the walk as opacity does, composing as two black layers do (design §4.1, §4.2).
- The walk sets it as the scene's current darken before each element paints (`Scene::set_darken`). On-top elements and the focus ring take none from their ancestors, since today's dim does not cover them (design §4.6).
- The scene takes the darken in steps of 1/255 and stores the byte (`u8`, default 0, so `Scene::default()` darkens nothing) with each primitive, computes the factor `1 − byte / 255` at conversion, and multiplies the linear premultiplied red, green and blue when it converts a primitive to its instance. Colour glyphs carry the factor in their instance's spare bytes, and their shaders multiply (design §4.3).
- The navigator sets `darken = DIM × cover` on the page below, in place of the shield's black background (design §4.7).

Decision ids (labels): D-API-21, D-RENDER-22.

**Tech stack:** Rust 1.100.0, WGSL through naga at build time, `ash` 0.38. No new dependency (rule 3).

**Inputs:** the design; [the GPU-gap plan](2026-12-04-gpu-gap-compose.md) (§5, F4, F5, §10); probe 9's results [with the dim](../../benchmarks/results/android/2026-12-04-pixel8-probe9-transition.md) and [without it](../../benchmarks/results/android/2026-12-04-pixel8-probe9-no-dim.md); [`../../AGENTS.md`](../../AGENTS.md) (rules 6, 11, 12, 17, 39 to 41, guidelines 31, 47, 48, 62, 63, 65, 69, rules 79 to 96); the scale-transform plan for shape ([plan](2026-12-01-scale-transform.md)).

**Where the work stands (keep this line current):** (2026-12-05) tasks 1 to 7 are built, verified and committed (`3e18ce5b`, `f23c62c3`, `3c69fae0`, `26bb1b18`, `6339cd09`, `ab2f1046`). The device proof reads level with the Compose twin (0.735 against 0.720 mJ a presented frame). Task 7's two phone checks (the look of a push and a pop beside the twin, an emoji on a darkened page) are not run: they wait for the maintainer's word that the phone is free. Task 8's closing docs are written (decisions D-API-21 and D-RENDER-22, architecture §15, the references, `docs/status.md`, the design's status, the twins' parity rows); its whole-change review is next.

## Global Constraints

- Never commit, stage or stash (rule 1). Other builders edit `crates/framebind-android`, `crates/framebind-core/src/app/wipe.rs` and `plugins/live-update/**` at the same time: this work touches none of them. Never swap files to test against HEAD; copy to a scratch folder for a red run.
- Tests first, each with a recorded break (rule 6, guideline 65): the task's Execution note names what was removed to see each test fail.
- Byte identity where nothing is darkened: tasks 2 and 3 leave `screenshots/reference/scene-set.txt` unchanged; task 5 changes only S7's four dimmed frames' lines.
- Rule 11: no heap operation per steady frame from this change; each new per-frame path has a heap-count test and a no-frame-at-rest test (guideline 31); the navigator's push frame keeps the count task 1 measures.
- No device use without the maintainer's word; no `adb` (rule 16). The Test Lab run of task 7 is started by the maintainer or with the maintainer's word (their Firebase project and `gcloud` sign-in).
- Public items: doc comments, regenerated `docs/public-api/*.txt`, a `CHANGELOG.md` "Added, not breaking" line (rule 12, "Verify a change" step 10). The names are decided: `Visual::darken` and `Scene::set_darken` (design §9).
- Names: rules 79 to 91; a test name is at most 8 words. No plan-task id or decision id in a code comment unless the id explains the choice (guideline 62).
- Docs and comments: plain present tense; no "will", "yet", "soon" or "should"; no em dashes (guideline 63).
- "Verify a change" steps 1 to 10, step 4a included, after every code task; the NDK clippy lines after task 2 (it changes `unsafe` pipeline code).

## Model tiers

Builders: Sonnet 5.5, high (tasks 2 to 6 and the docs of task 8; task 1 may be the controller). Every task review: Opus 5.5, medium. One review and one fix round per task; the controller checks the fix. Task 8's whole-change review: Opus 5.5, medium. Sizes: **S** (under about 150 changed lines), **M** (150 to 400), **L** (over 400).

## Review Focus

1. **Darken 0 is today.** The factor is exactly 1.0 there and every product is by 1.0; the clear-colour drop runs as today; no golden line outside S7's four dimmed frames moves.
2. **Exactly today's pixels.** The darken reaches the scene in the shield's 1/255 steps; on-top elements and the focus ring take no darken from their ancestors, as today's dim does not cover them.
3. **One application point.** Every primitive kind converts its colour with the primitive's factor; no paint path (canvas, editor, icon) applies it on its own; the scene's state is reset after the walk, around the ring and by `clear`.
4. **The clear-colour rule.** A darkened clear-coloured quad is kept; its negative test fails without the check.
5. **Exactness.** The gate of task 4 runs on the reference before any device run, with the pass criterion fixed in this plan.
6. **No allocation per frame.** Task 1's pinned count holds; no frame at rest.
7. **The navigator's tests keep every assertion.** Only how the dim is read changes.

## File Structure

| File | Change |
| --- | --- |
| `crates/framebind-render/src/scene.rs` | `Scene::set_darken` (1/255 steps); the darken byte in `Scene` and in `Clipped` (`u8`, default 0); reset in `clear`; the darken check in `push_quad`; `Scene::wipe`, its `ZERO_*` constants and its padding doc |
| `crates/framebind-render/src/instances.rs` | conversions multiply red, green and blue by `1 − byte / 255`; `pub(crate) color_factor` in `ColorGlyphInstance` in place of the first `_pad` word (byte 56); the struct's doc and each instance colour's doc |
| `crates/framebind-render/shaders/color_glyph.wgsl`, `color_glyph_position.wgsl`, `color_glyph_clamped.wgsl` | the factor at `@location(4)`, its varying and the multiply |
| `crates/framebind-render/shaders/color_glyph_depth.wgsl` | `sequence` moves from `@location(4)` to `@location(5)` |
| `crates/framebind-render/src/vulkan/pipelines.rs` | `COLOR_GLYPH_LAYOUT` gains the factor as its fifth attribute (location 4); the `// SAFETY:` comment at lines 914 to 926, checked against the changed tests |
| `crates/framebind-render/src/vulkan/pipelines/pass_b.rs`, `pass_b/tests.rs` | `COLOR_GLYPH_DEPTH_LAYOUT`: the five base attributes, then `sequence` (location 5); `a_variant_layout_adds_only_the_sequence`'s overlap check for the colour glyph, with the reason in its comment |
| `crates/framebind-render/src/testing/reference/shaders.rs` | the replica's colour-glyph varying structs (lines 357 and 423) gain the factor; `color_glyph_color` takes it |
| `crates/framebind-render/src/shaders/tests.rs` | the three colour-glyph SPIR-V entries re-pinned (`color_glyph`, `color_glyph_position` in `EXISTING_WORD_HASHES`; `color_glyph_clamped` in `LATER_WORD_HASHES`), with the reason |
| `crates/framebind-render/src/scene/tests/` (`wipe.rs` included), `instances/tests.rs`, `testing/reference/tests/` | the render tests of design §10 |
| `crates/framebind-core/src/style.rs` | `Visual::darken` field and builder; crate-private `darken(v)` |
| `crates/framebind-core/src/paint.rs` (and `paint/darken.rs` if `paint.rs` passes its aim) | `Paint` and `PaintedBox` carry it; the walk sets the scene's value; put-off elements and the ring at 0; the resets |
| `crates/framebind-core/src/paint/tests*`, `style/tests.rs` | the core tests of design §10 |
| `crates/framebind-widgets/src/navigator.rs`, `navigator/tests.rs` | the page's darken; the shield's visual removed; the docs; the `Drawn` helper |
| `crates/framebind-gallery/src/tests/` (a new `dim.rs` beside `dialog_motion.rs`; the gate under `tests/scene_set/`) | the heap pin of a S7 push frame; the gate |
| `screenshots/reference/scene-set.txt` | S7's four dimmed frames re-recorded |
| `docs/public-api/framebind-core.txt`, `framebind-render.txt`; `CHANGELOG.md`; `docs/decisions.md`; `docs/architecture.md` §15; `docs/reference/framebind-core.md`, `framebind-render.md`; `docs/status.md`; the GPU-gap plan's F4; `benchmarks/results/android/` | docs |

## Tasks

### Task 1: Read the facts the design leaves open, and pin today's heap count (controller or Sonnet 5.5, high; review Opus 5.5, medium; size: S)

Files: this plan's Execution notes; one new test file in `framebind-gallery` (`src/tests/dim.rs`, registered in `src/tests.rs`).

- [x] Read the colour-glyph path and record it:
  - how `build.rs` and `shaders/compose.rs` compose `color_glyph_depth.wgsl` from the clamped shader;
  - the attribute table (`vulkan/pipelines.rs`, lines 108 to 113) and the depth variant's `sequence` at location 4;
  - the replica's colour-glyph functions (`testing/reference/shaders.rs`, lines 357 to 478);
  - the SPIR-V pins (`src/shaders/tests.rs`): `color_glyph` and `color_glyph_position` (line 60), `color_glyph_clamped` (line 227), and the depth-variant checks of `color_glyph_depth` (after line 262);
  - when the backend creates the colour-glyph pipelines (at start, or on first use), which decides whether task 7's Test Lab start covers the new attribute.
- [x] Read how the gate of task 4 reaches its parts: `feed::page_opening` is `pub(super)` in `scene_set` (`scene_set/feed.rs`, line 31), and the navigator's `fill_parent` is `pub(crate)` in `framebind-widgets` (`containers.rs`, line 82). Record the choice: the gate builds the same absolute, zero-inset layout from `LayoutStyle` itself, and reaches the feed page either from a test module inside `scene_set` or through a `pub(crate)` widening of `page_opening`. No public item is added for the gate (rule 93).
- [x] List every reader of a `Clipped` primitive's colour: `instances.rs`, `damage.rs`, `cost.rs`, `cost/opaque.rs` and the reference. Record which ones convert through the four iterators and `quad_instance_of`, and any that reads `item.fill` or `item.color` directly.
- [x] Record what S7's four dimmed frames ("slide frame 3", "slide frame 6", "slide frame 9", "back held half way") hold in the screen below beyond the main walk: on-top elements and a focus ring (expected none). Read `scene_set/frames.rs` and the scene's hits. The gate's pixels do not depend on it, since both are painted at darken 0 as today; the note says what the frames exercise.
- [x] Measure today's heap operations of a S7 push frame. Use the Pixel 6 configuration at 60 Hz, steady frames after the first of the push, with `framebind_test::heap::count`, as `dialog_motion.rs` does. Write the test that pins the number (`a_push_frame_makes_the_pinned_heap_operations`) and the no-frame-at-rest test after it settles. These two tests pass on today's code by design: they are the one exception to tests-first in this plan, a baseline that task 5 holds. Their break is recorded instead: one more allocation in the push frame (a `Vec` made in the page's visual binding) fails the pin.
- [x] Record how task 6 computes the mean modelled time of a push (24 frames to rest at 60 Hz, Pixel 6 configuration, depth path, Poco weights), as the GPU-gap plan's §5.1 did in a scratch copy. Record today's value (expected about 120 µs) from the test itself.

Verify a change, steps 1 to 10.

### Task 2: The scene's darken (Sonnet 5.5, high; review Opus 5.5, medium; size: M; `unsafe`: yes, the colour glyph's vertex attributes)

Files: `scene.rs`, `instances.rs`, the four colour-glyph shaders (`color_glyph_depth.wgsl` included), `vulkan/pipelines.rs` (the layout and the `// SAFETY:` comment at lines 914 to 926), `vulkan/pipelines/pass_b.rs`, `pass_b/tests.rs`, `testing/reference/shaders.rs`, `src/shaders/tests.rs`, `scene/tests/wipe.rs`, their tests; `docs/public-api/framebind-render.txt` (`Scene::set_darken` only); `CHANGELOG.md`.

- [x] Failing tests (design §10, `framebind-render`):
  - darken 0 gives equal instance bytes for a scene of every kind;
  - `Scene::default()` has darken 0, and a scene of every kind pushed into it gives today's instance bytes;
  - at darken `a` each kind's red, green and blue are `to_linear_premul(c)[i] × (1 − round(a × 255) / 255)` and alpha is unchanged (quad fill and border, shadow, line with its thin-width scale, glyph);
  - `set_darken(0.3)` gives the factor of byte 77 exactly;
  - a colour glyph carries the factor;
  - the test over every `Kind`;
  - the clear-colour rule: kept above 0, dropped at 0;
  - bad values: NaN, negative infinity and -1 are 0; positive infinity and 2 are 1;
  - `clear` resets to 0;
  - `wipe` overwrites every stored darken byte (`scene/tests/wipe.rs`);
  - a darkened opaque quad is split with the darkened interior fill;
  - the damage hash differs between darken `a` and 0;
  - `ColorGlyphInstance` is 64 bytes, with `sequence` at byte 52 and `color_factor` at byte 56;
  - `COLOR_GLYPH_LAYOUT` has the factor at location 4, and `COLOR_GLYPH_DEPTH_LAYOUT` has `sequence` at location 5, last;
  - `a_variant_layout_adds_only_the_sequence` and `a_depth_variant_adds_the_sequence_input` pass with the changed overlap check for the colour glyph;
  - the replica darkens a colour glyph's colour and not its alpha;
  - the SPIR-V hashes of the quad, shadow, line, glyph and opaque shaders, in all their sets, are unchanged.
- [x] The synthetic exactness test on the reference (design §10): a background, a black shadow, a translucent fill, a glyph, a colour glyph and a line. A black quad at byte `b` over them is compared with the same scene under `set_darken(b / 255)`, for `b` in 1, 20, 58 and 77, through `render`, `render_clamped` and `render_ordered` (depth and runs). Flat sampled pixels are equal and `compare_rgba`'s `max_channel_delta` is at most 2.
- [x] Build:
  - `Scene::set_darken`, with the clamp, the NaN mapping and the 1/255 steps;
  - the darken byte in `Scene` and in `Clipped`, stored by every `push_*`; the `ZERO_*` constants and the padding sentence of `wipe`'s doc;
  - the check in `push_quad`;
  - the multiply in `quad_instance_of` and the three iterators;
  - `pub(crate) color_factor` in `ColorGlyphInstance`, the attribute at location 4 in `COLOR_GLYPH_LAYOUT`, `sequence` at location 5 in `COLOR_GLYPH_DEPTH_LAYOUT` and `color_glyph_depth.wgsl`, and the multiply in each colour-glyph shader;
  - the docs of `ColorGlyphInstance` and of each instance's colour fields (now darkened);
  - the replica's varying structs and `color_glyph_color`.

  Re-pin the three colour-glyph SPIR-V entries (`color_glyph`, `color_glyph_position`, `color_glyph_clamped`), with a comment that says why they moved. The depth-variant checks of `color_glyph_depth` pass unchanged.
- [x] Doc comments name the 1/255 steps, the conditions of design §4.5 and the twin name in `framebind-core` (written in task 3). If `color_factor` cannot stay `pub(crate)`, the controller stops and lists it for the maintainer as a third public name.
- [x] Recorded breaks:
  - remove the darken check in `push_quad`;
  - drop the multiply from one conversion;
  - remove the reset in `clear`;
  - drop the 1/255 rounding, so the byte-77 test fails;
  - store the factor as an `f32` that defaults to 0.0, so the default-scene test fails;
  - leave `sequence` at location 4, so the layout tests fail;
  - leave a shader's multiply out.

Verify a change, steps 1 to 10, the NDK clippy line and the NDK function-limits line included. `scene-set.txt` unchanged.

### Task 3: `Visual::darken` and the walk (Sonnet 5.5, high; review Opus 5.5, medium; size: M)

Files: `style.rs`, `paint.rs` (or `paint/darken.rs`), their tests; `docs/public-api/framebind-core.txt`; `CHANGELOG.md`.

- [x] Failing tests (design §10, `framebind-core`), through `App` and the scene:
  - the default is 0, and the builder sets the value;
  - a subtree at 0.3 darkens every kind it pushes: a box, a shadow, text, a colour glyph, an icon, an editor's caret and selection, a canvas fill and line;
  - a sibling after the subtree is not darkened;
  - nested 0.5 in 0.5 gives 0.75;
  - a single darken with no darkened ancestor reaches the scene bit for bit;
  - composition with opacity 0.5;
  - darken 0 gives instance bytes equal to no binding;
  - an on-top element inside the subtree is not darkened by it, and its own darken still applies;
  - the ring of a focused element inside the subtree is not darkened;
  - the darkened clear-coloured background is kept;
  - the accessibility tree is the same at 0 and 0.3;
  - bad values: NaN, negative infinity and -1 are 0; positive infinity and 2 are 1 (guideline 69).
- [x] Heap: a tree whose darken binding changes on each frame makes the binding's operations and none in the walk (pin the number); no frame is asked for at rest.
- [x] Build:
  - `Visual::darken` and its builder, and `darken(v)` beside `opacity(v)`;
  - `Paint` and `PaintedBox` carry the composed darken (`p + a − p × a`);
  - `paint_element` sets the scene's value before it pushes, calling the setter only on a change;
  - `push_children` hands it on;
  - a put-off element's `Paint` keeps its opacity and starts at darken 0;
  - the ring is pushed at darken 0;
  - the walk sets 0 at its end.
- [x] The `Visual` doc for `darken` states what it does (the alpha of black; 0.3 is 30% darker), the conditions under which it equals an overlay (design §4.5), the bound (flat pixels equal; up to one level per stacked translucent layer at antialiased and translucent pixels), that on-top elements and the focus ring take no darken from their ancestors, that it does not affect input or accessibility, and its twin `Scene::set_darken`.
- [x] Recorded breaks:
  - drop the reset at the walk's end;
  - drop the hand-on in `push_children`;
  - let a put-off element keep its ancestors' darken;
  - push the ring under the element's darken.

Verify a change, steps 1 to 10. `scene-set.txt` unchanged.

### Task 4: The gate: S7's frames on the reference, before any device run (Sonnet 5.5, high; review Opus 5.5, medium; size: S)

Files: one test file under `crates/framebind-gallery/src/tests/scene_set/` (`dim_gate.rs`).

The gate runs before the navigator changes, so both forms exist side by side in the test. The test builds the navigator's screen structure itself (`slot → page → [content, shield]`, `fill_parent`, the page on the theme background) around S7's feed page. It places the screens at the x positions and dim values of S7's four dimmed frames, read from the navigator's own frames, and draws them two ways:

- form A: the shield with `Rgba(0, 0, 0, round(dim × 255))`, today's form;
- form B: no shield background, and the page at `darken(dim)`.

The test builds its own copy of the structure, as task 1 recorded, so it needs no seam into `navigator.rs` and adds no public item.

- [x] For each of the four frames, both configurations (Pixel 6, Poco X8 Pro) and both themes, draw A and B through `render_ordered` with depth, `render_ordered` in runs and `render_clamped`, and compare with `compare_rgba`.
- [x] **Pass criterion (accepted by the maintainer on 2026-12-04, fixed before the test runs):**
  - `max_channel_delta` is at most 2 in every comparison;
  - the sampled flat points are equal, bit for bit: the page below's background, a card's interior, and the incoming page's background;
  - the differing-pixel count of each comparison is recorded in this task's Execution note, with no bound.
- [x] A failure stops the plan: the controller reports the numbers to the maintainer and builds nothing further.
- [x] Recorded break: make `set_darken` skip its 1/255 rounding, and see the flat points differ.

Verify a change, steps 1 to 10.

### Task 5: The navigator darkens the page below (Sonnet 5.5, high; review Opus 5.5, medium; size: M)

Files: `crates/framebind-widgets/src/navigator.rs`, `navigator/tests.rs`; `screenshots/reference/scene-set.txt`; the task 4 gate (it gains form C, the real navigator).

- [x] Change the tests first:
  - `Drawn::x(c)` matches a quad whose alpha equals `c`'s and whose red, green and blue are `c`'s linear values times one factor `k` in (0, 1];
  - `dims()` becomes each screen's `(x, 1 − k)`.

  Every existing assertion is kept: x positions, the dim's amount, at rest no dim. The reason goes in the task's note: the dim is now in the colour, not in a black quad.
- [x] New failing tests:
  - no translucent black quad is ever drawn during a push, a pop or a predictive back;
  - the page below is darkened by exactly `round(0.3 × cover × 255)/255`;
  - the page carrying the darken is opaque with radii 0 (design §4.5);
  - at rest nothing is darkened and the page backgrounds are dropped;
  - the shield still blocks input (the existing input tests, unchanged).
- [x] Build `build_screen`:
  - the page's visual reads the look and sets `darken(look.get().dim)`, which is `DIM × cover`;
  - the shield keeps `bind_pass_through` and loses `bind_visual`;
  - update the docs of `DIM`, `Look::dim` and `build_screen` (design §4.7);
  - add the S7 figure the gate measured ("S7 measured at N levels or less") to the doc of `Visual::darken`.
- [x] The task 4 gate gains form C (S7's real frames through the navigator) against form A, with the same criterion. Task 1's heap pin holds unchanged, and its no-frame-at-rest test passes.
- [x] Re-record the goldens with `UPDATE_SCENE_SET=1 cargo test -p framebind-gallery scene_set`, on the Mac (the file holds `aarch64-apple-darwin` lines only).
  - The diff must touch only the lines of "S7 Transition" whose frame is "slide frame 3", "slide frame 6", "slide frame 9" or "back held half way": 16 `image` lines (4 frames × 2 configurations × 2 themes), 8 `cost` lines and 32 `modelled` lines (4 stages).
  - The review checks this with `git diff -U0 screenshots/reference/scene-set.txt | grep '^[-+][a-z]' | grep -vE 'S7 Transition \| (slide frame [369]|back held half way) \|'`, which prints nothing.
  - The task's note gives each `depth` line's ns before and after.
  - The hash changes are justified by task 4's and this task's gate.
- [x] Run the other tests that read S7 and record that they pass unchanged:
  - `tests/scene_set/opaque.rs` (`the_target_scenes_save_modelled_area` and the rise check at line 396);
  - `tests/scene_set/damage.rs` (`the_list_and_transition_take_full_damage`);
  - `tests/scene_set/shapes.rs` (S7's pages, lines 405 to 471);
  - `tests/gpu_energy.rs` (`a_page_background_is_drawn_while_it_slides_over_another_page`);
  - `tests/lab_page/open.rs` (`s7_open_pushes_the_text_page_back_pops`).

  A failure is analysed, not re-pinned, unless the reason is the darkened page box and the note says so.
- [x] Recorded breaks:
  - leave the shield's black background in place, so the "no black quad" test fails;
  - drop the darken check in `push_quad` (from task 2), so the gate fails on the page below's background.

Verify a change, steps 1 to 10.

### Task 6: The model's numbers (Sonnet 5.5, high; review Opus 5.5, medium; size: S)

Files: this plan's Execution notes; the GPU-gap plan's F4 entry.

- [x] With task 1's method, compute the mean modelled time of a push (24 frames to rest) after the change, and set it beside task 1's value. The expected value is about 99.5 µs against about 120 µs (design §12).
- [x] Record the `depth` and `runs` modelled lines of the four dimmed frames before and after, from task 5's diff.
- [x] From the cost of each dimmed frame under the depth path (`Scene::cost_for`, the depth stage, as the `modelled` lines use), record the darkened page box's visible area: its flat area after depth, in px and as a share of the surface, beside the dim's blended area before the change.
- [x] Record the ratio to the twin this predicts for the Pixel 8: between 1.02 (the no-dim run) and the upper guess of about 1.10 (design §12; inferred), narrowed by the box's measured area against the dim's.
- [x] Add a dated line to the GPU-gap plan's F4: built, and its model numbers. The device result goes in task 7.

Checks: `scripts/check-doc-facts.sh`; grep the changed docs for `will|yet|soon|should` and em dashes.

### Task 7: The device proof on the Test Lab Pixel 8 (controller, with the maintainer's word for the run; no `adb`)

- [x] Build the release gallery (`scripts/build-android.sh release`). Use the Compose twin's release APK of `d42dac53`, as probe 9 did.
- [x] Run probe 9 unchanged: `scripts/lab-energy.sh --probe 9 --compose <apk>`, then `--run`, with the maintainer's Firebase project. Read it with `bun scripts/lab-energy-cpu-report.ts <folder> --gpu-floor 1.13`.
- [x] Write `benchmarks/results/android/<date>-pixel8-probe9-dim.md` with:
  - every arm's GPU mW, mJ per presented frame, frames a second and CPU;
  - the ratio to `Ctransition` in this run, beside 1.36 (with the blended dim) and 1.02 (with `DIM` at 0);
  - the verdict by design §11's definition of "level";
  - `GtransitionNoOpaque` read as the control.
- [x] **If the reading is behind** by more than the twin's spread in the run (decided 2026-12-04): record it in the results file and in this plan's Execution notes, and hand the remaining gap to the maintainer with the numbers, as an open item in `docs/status.md`. No further work on it belongs to this plan.
- [ ] With the maintainer's word that the phone is free, check two things on the Poco:
  - the look of a push and a pop, by eye: `scripts/compare.sh run page:transition --apps gallery,compose`, release against release;
  - an emoji on a darkened page (any gallery page with a colour glyph, pushed over), which covers the colour-glyph shader on a device.

### Task 8: Closing docs and the whole-change review (Sonnet 5.5, high for the docs; Opus 5.5, medium for the review)

- [x] Update these docs:
  - `docs/decisions.md`: D-API-21 and D-RENDER-22, with the ids fixed against the file at that time, the names and the decisions of design §14; D-RENDER-12 gains a line on the darken check;
  - `docs/architecture.md` §15 (where to change what: the one conversion point);
  - `docs/reference/framebind-core.md` (`Visual::darken`) and `framebind-render.md` (`Scene::set_darken`, the colour-glyph instance);
  - `docs/status.md`;
  - the design's status line;
  - this plan's "Where the work stands" and Execution notes.
- [ ] Grep each changed doc for `will|yet|soon|should` and em dashes; nothing prints. Search the guides and references for the shield's dim (`command grep -rn 'shield\|dims it\|the dim' docs benchmarks AGENTS.md crates/framebind-widgets/src/navigator.rs`; the twins' READMEs describe the gallery's dim in their parity rows) and update each sentence that the change makes untrue (guideline 62).
- [ ] The review reads the whole change against the Review Focus. One fix round.

## Order and dependencies

1 → 2 → 3 → 4 → 5 → 6 → 7 → 8. Task 2 may start beside the end of task 1 once its colour-glyph facts are recorded. Task 4 is the gate: tasks 5 to 7 start only after it passes. Task 7 needs the maintainer's word for the run.

## Decided 2026-12-04

1. The dim is measured to carry the gap (1.02 times the twin without it, 1.36 with it); F4 is built.
2. The names: `Visual::darken` and `Scene::set_darken`, the alpha of black.
3. Exactly today's pixels: the page and everything it paints in the main walk are darkened; on-top elements and the focus ring, which today's dim does not cover, are not.
4. The gate's bound: flat pixels bit for bit; on S7 at most 2 levels at antialiased and translucent pixels; in general up to one level per stacked translucent layer.
5. The colour-glyph shader change and its three re-pinned SPIR-V entries, the opt-out sets included.
6. A remaining gap after F4 beyond the spread goes to the maintainer with the numbers (task 7).

Still needs the maintainer's word: the Test Lab run of task 7 and the Poco checks.

## Risks

As the design's §13. In addition: task 3 touches the paint walk, the hottest path on the UI thread. Its review first runs the List fling heap-count tests and checks that the goldens are unchanged.

## Execution notes

### Task 1 (2026-12-05)

Facts read, with the code that holds them:

- **The colour-glyph path.** `build.rs` compiles `color_glyph`, `color_glyph_position` and `color_glyph_clamped` from their files (with `common.wgsl`, and `clamp.wgsl` for the clamped one); `shaders/compose.rs` makes `color_glyph_depth` from the clamped shader by renaming its `vs_main` to the plain `vs_base` and adding the wrapper `color_glyph_depth.wgsl`, which writes the depth of `sequence`. Attribute `i` of an `InstanceLayout` is location `i` (`vertex_attributes`). The base layout had four attributes (bounds, uv, clip, opacity) and the depth layout added `sequence` as the fifth, at location 4. The replica's colour-glyph functions are `color_glyph_vs_main`, `color_glyph_fs_main`, `color_glyph_position_vs_main`, `color_glyph_position_fs_main`, `color_glyph_position_shade` and `color_glyph_color` in `testing/reference/shaders.rs`; four snapshot tests hold their WGSL text (`clamp.rs`, `position.rs`, `glyph.rs`, `depth_shader.rs`). Three SPIR-V pins moved: `color_glyph` and `color_glyph_position` in `EXISTING_WORD_HASHES`, `color_glyph_clamped` in `LATER_WORD_HASHES`; `color_glyph_depth` has no hash, and its checks against its base pass unchanged. The quad, shadow, line, glyph and opaque pins did not move.
- **When the pipelines are made.** `Pipelines::fill` makes today's five (the colour glyph's included) in `init`, and `VulkanBackend::new` makes the position set, the clamped set and the depth groups before it returns, from the renderer config, so a start covers every colour-glyph pipeline the config asks for, the new attribute included. A failure of the base pipeline is a start error; a failure of the position, clamped or depth set is a warning and the backend draws with today's pipelines. An emoji drawn on a device is not needed for a pipeline to be checked at start.
- **The gate's reach.** `feed::page` and `feed::page_opening` are `pub(super)` in `scene_set`, so a test under `tests/scene_set/` cannot call them; `fill_parent` is `pub(crate)` in `framebind-widgets`, so the gallery cannot either. Choice for task 4: the gate builds the zero-inset absolute layout from `LayoutStyle` itself and takes the feed page by widening `feed::page` to `pub(crate)` (a visibility change inside the gallery, no public item), or lives in a test module under `scene_set`. Neither adds a public item.
- **Readers of a `Clipped` primitive's colour.** Every one goes through the four iterators and `quad_instance_of`: `pack` (`put(scene.*_instances())`), `damage` (`walk_scene`), `cost/opaque` and `pack/opaque` (`quad_instance_of`, `quad_instances`), `testing::instances`, and the reference (`render*` read `testing::instances` or the packed frame). The direct reads of `item.*` are not colours: `cost.rs` reads `q.border.3` and the quad's alpha, `pack/opaque.rs` reads `fill[3]` of the instance, `lines.rs` and `damage.rs` read geometry.
- **S7's four dimmed frames** hold the feed page (cards with titles, text and "Open" buttons) and the text page (text); they build only columns, cards, text, buttons and scroll views, so no on-top element and no focus ring is on screen (a push also clears the focus). The frames exercise the page's flat background, the cards' shadows and interiors, glyphs and the pushed page's opaque background sliding over them.

The heap pin: `crates/framebind-gallery/src/tests/dim.rs`, S7 on the Pixel 6 (1,080 by 2,400 px, density 2.625) at 60 Hz, `heap::count` around `App::frame`. A push is 24 drawn frames: the first makes 510 operations (it builds the pushed screen and is not pinned), the other 23 make 46, except the second and fourth of them (indices 1 and 3 of the steady frames), which make 47; the same in every push after the first, and `dialog_motion.rs`'s "a navigator transition's frame makes 46" agrees. The pop's frames make 46 too, with 61 on one and 573 on the last. The frame after the last drawn frame draws nothing and makes none. `a_push_frame_makes_the_pinned_heap_operations` and `no_frame_is_asked_after_a_push_settles` pass on today's code by design (the plan's one exception to tests-first). Recorded breaks, in a scratch copy: a `Vec` made in the shield's visual binding (`vec![1u8; 8]` kept alive with `black_box`) gives 50 and 51 for 46 and 47, and the pin fails; `Stack::step` answering "still moving" always makes the push never settle and both tests fail ("the motion never ends").

The mean modelled time of a push (task 6's method): a throwaway test in a scratch copy of `framebind-gallery` (deleted) builds S7 as the heap pin does, draws each frame of the push at 60 Hz, and takes `scene.cost_for(Size { w: 1080, h: 2400 }, &OPAQUE)` (the depth stage) and `weights::modelled_ns` (the Poco's weights) of each drawn frame, 24 in all, the last the settled text page. Today's value: **130.2 µs** a frame (130.17), and 134.9 µs over the 23 frames that move. It is not the plan's "about 120 µs": that number came from the gap plan's own run, whose frame grid differs (its slide frame 3 is 245 µs against 262 and 214 µs here for the third and fourth frames). Task 6 sets the new mean beside this one, from the same method. Per frame: 192 µs for the feed at rest, 334 µs the first frame (2.41 M px blended), 92 µs near rest; the runs stage is 782 µs a frame.

### Task 2 (2026-12-05)

Built as designed, with these places and departures.

- **Where the byte lives.** `Scene::darken: u8` (private, default 0, reset by `clear`, which `wipe` calls) and `Clipped::darken: u8` (stored by each `push_*`, and 0 in the `ZERO_*` constants). `Scene::set_darken` maps NaN to 0 before the clamp, then `round(clamp(d, 0, 1) * 255)`, the expression of the navigator's shield byte. `darken_factor(byte)` is `1.0 - f32::from(byte) / 255.0`, exactly 1.0 at 0 and 0.0 at 255, the blend's own `1 - srcA`.
- **Each colour reader.** One function, `instance_color(color, darken)` in `instances.rs`, multiplies red, green and blue and leaves alpha; `quad_instance_of` (fill and border), `shadow_instances`, `line_instances` (darken first, then the thin-width scale on all four channels) and `glyph_instances` call it. Pack, damage, the opaque path (`cost/opaque`, `pack/opaque`), `testing::instances` and the reference read those instances, so none needed a change. The clear-colour drop in `push_quad` runs only when the byte is 0.
- **The colour glyph.** `ColorGlyphInstance::color_factor: f32` (`pub(crate)`, byte 56, in place of the first padding word; the last four bytes stay padding). `COLOR_GLYPH_LAYOUT` has it as its fifth attribute (location 4); `COLOR_GLYPH_DEPTH_LAYOUT` is those five and then `sequence` (location 5). `color_glyph`, `color_glyph_position` and `color_glyph_clamped` read `@location(4) color_factor`, pass it flat (varying location 4, 5 and 4) and return `vec4(texel.rgb * texel.a * in.color_factor, texel.a) * in.opacity`; `color_glyph_depth.wgsl` reads `@location(5) sequence`. The replica's two varying structs carry the factor and `color_glyph_color` takes it. No public name is added but `Scene::set_darken`: `docs/public-api/framebind-render.txt` gains that one line.
- **Departure: the colour-glyph instance bytes at darken 0.** The factor is 1.0 there, so bytes 56 to 60 of a colour glyph's instance are `0x3f800000` where they were zero. Every other kind's instance bytes are today's. No golden line reads instance bytes (`scene-set.txt` holds image hashes, hidden counts and costs). `instances_carry_no_number_by_default` is narrowed for that one kind (its number's bytes and the padding after the factor are zero, the factor is 1.0).
- **Departure: tests outside the plan's list.** `tests/shader_layout.rs` (an integration test, so it cannot name `color_factor`) changes in two places: `color_glyph_attributes_match_rust_struct` allows the number's four-byte gap (a new `assert_matches_with_gap`) and names the factor as `opacity + 8`; `a_depth_variant_adds_the_sequence_input` accepts that the colour glyph's attribute bytes sum to its number's offset plus the factor's four. `sequence_numbers_fit_the_existing_padding` takes the colour glyph out of its list (its number is no longer where the shader's attributes end) and pins the offsets 52 and 56 instead. `pass_b/tests.rs`: the overlap check of `a_variant_layout_adds_only_the_sequence` is "no base attribute overlaps the number's four bytes", with the reason in its comment; the new `colour_glyph_factor_is_four_and_number_five` pins both locations. The cost and damage tests that build a `Clipped` by literal gain `darken: 0`.
- **Departure: the twin name.** The plan has the doc of `set_darken` name `Visual::darken`. That name does not exist until task 3, so the doc does not name it (guideline 62); task 3 adds the sentence when `Visual::darken` is built.
- **Docs.** The CHANGELOG entry (no decision ids, whose anchors do not exist until task 8); the instance and `Scene` docs; `docs/reference/framebind-render.md` (the `set_darken` row, the instance paragraph, the clear-colour rule) and `docs/architecture.md` (the instance line), since the change makes their old text untrue; the rest of task 8's docs stay.
- **Red runs** (scratch copy, `-p framebind-render` only, target deleted after). First, with the names stubbed and no behaviour (`set_darken` empty, the factor field 0.0), before any shader or layout change: 20 lib tests failed (`a_changed_darken_damages_its_extent`, `instances_carry_no_number_by_default`, the pack's `a_darkened_opaque_quad_splits_with_darkened_fill`, eight of the scene's darken tests, `the_clamped_replicas_match_the_sources`, `the_depth_replica_matches_its_source`, `the_colour_glyph_replica_matches_the_shader_source`, `the_position_replicas_match_the_variant_sources`, the three reference darken tests, `colour_glyph_factor_is_four_and_number_five`), the public-API list test, and two `shader_layout` tests. With the behaviour built and the shaders changed, the two SPIR-V pin tests failed with the new hashes, which are pinned now. One more run then passed all 941 lib, 5 `public_api`, 22 `shader_layout` and the doc tests.
- **Recorded breaks** (each alone, in the scratch copy): without `self.darken == 0 &&` in `push_quad`: `a_darkened_clear_coloured_quad_is_kept` and `..._covers_what_is_under_it`; the shadow conversion without the multiply: `darken_scales_the_colour_of_every_kind` and `every_kind_takes_the_darken`; no reset in `clear`: `clear_resets_the_darken` and `wipe_leaves_no_darken_to_draw_with`; no `.round()` in `set_darken`: six tests, `set_darken_takes_steps_of_one_255th` and `darken_scales_the_colour_of_every_kind` among them (the exact byte-77 factor); a factor that is 0.0 when the byte is 0: every drawing test of the crate fails (a default scene paints black), `a_default_scene_darkens_nothing` among them; `sequence` left at location 4 in the shader: the build fails (naga rejects the duplicate location), and with the layout alone left at four base attributes plus `sequence`, `a_variant_layout_adds_only_the_sequence` and `colour_glyph_factor_is_four_and_number_five` fail; the multiply left out of `color_glyph_clamped`: its SPIR-V pin and `the_clamped_replicas_match_the_sources`. Two of the first batch of runs read stale shader words (rsync kept the restored shaders' old mtimes, so cargo did not rebuild them); the runs were repeated after touching every file, and the figures above are the clean ones.
- **The synthetic exactness check** (`testing/reference/tests/darken.rs`): a page, a black shadow under a translucent fill, an opaque card, a glyph, a colour glyph, a line and a rounded card with a border, on 64 by 64 px, a black quad at bytes 1, 20, 58 and 77 against the same content under `set_darken(byte / 255)`, through `render`, `render_clamped` and `render_ordered` with depth and in runs: six flat points are equal in every routing and `max_channel_delta` is at most 2. It does not run with a bound above 2.

**Review of tasks 1 and 2 and its fix round (2026-12-05).** One review (Opus 5.5, medium, by reading; the maintainer's word) found no defect in the colour paths, the reset, the clear-colour drop, `set_darken`'s input handling, the vertex layouts against the four colour-glyph shaders (traced by hand), the CPU replica, the heap pin or the public API, and judged the narrowed `instances_carry_no_number_by_default` right (it still pins the number's bytes and the pad, and checks the factor exactly). It found names and sentences, which the controller fixed:
- **A misleading name:** `darken_changes_a_primitive_that_was_pushed_before_it` asserted the opposite (the earlier quad keeps factor 1.0); it is `each_primitive_keeps_its_own_darken`. `a_darkened_clear_coloured_quad_covers_what_is_under_it` checked that a later clear-coloured quad over the kept one is kept; it is `a_kept_darkened_quad_keeps_later_clear_quads`.
- **Rule 88 (at most 8 words):** `darken_scales_the_colour_of_every_kind`, `negative_and_not_a_number_values_darken_nothing`, `clear_coloured_quad_is_dropped_at_darken_zero`, `a_darkened_opaque_quad_splits_with_darkened_fill`, `darken_scales_colour_glyph_rgb_but_not_alpha` and, in the gallery, `no_frame_is_asked_after_a_push_settles`; the names in the notes above follow.
- **Guideline 62:** the module comment of `instances.rs` and the instances paragraph of `docs/reference/framebind-render.md` said field order is always the `@location` order; both now name the colour glyph's depth variant as the exception, as `docs/architecture.md` does. The comment over the number's offset check in `tests/shader_layout.rs` now says the colour glyph's number sits before its last attribute.
- Verify after the fix: `cargo fmt --check`, clippy with `--all-targets` on `framebind-render` and `framebind-gallery`, their tests (941 and 223 passing), `scripts/check-doc-facts.sh` and `scripts/check-size.sh` pass. Renames and comments only, so the NDK lines and the device are not rerun.

### Task 3 (2026-12-05)

Built as designed, with these places and departures.

- **Where it lives.** `Visual::darken` (field, default 0.0) and its builder in `style.rs`, with the crate-private `darken(v)` (NaN is 0, then the clamp to 0..=1, so negative infinity and -1 are 0 and positive infinity and 2 are 1) beside `opacity(v)`, and `compose_darken`. `paint.rs`: `Paint` and `PaintedBox` carry `darken`; `paint_element` composes the inherited value with the element's own, calls `Painting::set_darken` before it pushes anything (the setter calls `Scene::set_darken` only when the value changes; the walk keeps the last value it set), and `push_children` hands the box's value on. `paint.rs` stays at about 800 lines, so no `paint/darken.rs`.
- **Departure: the composition's form.** The design's `p + a - p * a` gives 0.99999994 for `p` = 1 and `a` = 0.3 in `f32`. `compose_darken` computes `p + a * (1 - p)`, the same value in exact arithmetic, which is exactly `a` at `p` = 0 (the bit-for-bit case) and exactly 1 at `p` = 1. The `Visual` doc and the changelog still say "as two black layers do".
- **Departure: the ring and the walk's end share one function.** `push_ring_left` and the ring push in `resume_put_off` were the same code, so they are now `push_ring_now`, which sets the scene to 0 before it pushes the ring. The walk also sets 0 at its start (the setter's remembered value assumes a scene at 0, and `paint` is given any scene) and at its end.
- **Departure: where the heap test lives.** The plan's heap check needs the counting allocator, which `framebind-core`'s own unit tests do not use (guideline 22). It is `crates/framebind-test/tests/darken_heap.rs`, a sibling of `scale_heap.rs`: a holder whose visual binding follows a signal (`darken(0.05 + v)`), holding a bordered box with a shadow, a text, an icon and a canvas, against the same holder bound to an opacity. Pinned: **10 heap operations per frame of motion** (the signal write and the binding's re-run), equal to the opacity's, so the walk and the conversion add none; no frame is asked for at rest (`assert_at_rest`, `assert_steady`).
- **Departure: a colour glyph is checked by its `Debug` text.** `ColorGlyphInstance::color_factor` is `pub(crate)` in `framebind-render`, so a `framebind-core` test reads it from the derived `Debug` output (`color_factor: 0.6980392`, and `1.0` undarkened). The test builds its painter from the Latin text font and the COLRv1 emoji subset of `framebind-text/tests/fixtures/`, read by `include_bytes!`.
- **Tests outside the plan's list.** The two exhaustive `Visual { .. }` literals in `tests.rs` gain `darken` (0.0 in `card_visual`; NaN in the "robust" tree, which already sets NaN for every other number). `Scene::set_darken`'s doc names `Visual::darken` as its twin, the sentence task 2 left for this task. `docs/public-api/framebind-core.txt` gains `Visual.darken` and `Visual::darken`; `CHANGELOG.md` gains one entry. The reference docs, `decisions.md` and the rest stay with task 8.
- **Tests added** (17 in `framebind-core`, 2 in `framebind-test`): in `style/tests.rs` the default, the builder, the helper's bad values and the composition; in `tests/darken.rs` every kind (box, border, shadow, text, emoji, icon, canvas fill, line and shadow, an editor's selection, composing underline and caret) against the same tree undarkened, darken 0 equal to no binding, a later sibling, nested 0.5 in 0.5 (191 steps), one darken against `Scene::set_darken` by hand, opacity above and below, an on-top element (no ancestor darken; its own 0.5 and its child's composed 0.75 apply), the focus ring, the darkened clear-coloured background kept, the accessibility tree equal at 0 and 0.3, the bad values through the walk, and the scene left at 0 after the walk.
- **Recorded breaks** (scratch copy, `-p framebind-core` and `-p framebind-test` only, the copy and its target deleted after):
  - the walk never sets the scene's darken: 10 tests of `tests/darken.rs` fail (every one that expects a darkened colour);
  - no reset at the walk's end: `the_walk_leaves_the_scene_undarkened`;
  - `push_children` hands on 0: `a_subtree_darkens_every_kind_it_pushes`, `nested_darkens_compose_as_two_layers`, `a_sibling_after_the_subtree_is_not_darkened`, `darken_and_opacity_compose` and `an_on_top_elements_own_darken_still_applies`;
  - a put-off element keeps its ancestors' darken: `an_on_top_element_takes_no_ancestor_darken` and `an_on_top_elements_own_darken_still_applies`;
  - the ring pushed under its element's darken: `the_focus_ring_takes_no_ancestor_darken`;
  - extra: one allocation in the setter fails both heap tests (`a_darken_frame_makes_the_pinned_operations`, `a_darken_costs_what_an_opacity_costs`); a composition that drops the outer value fails the style test and five walk tests; NaN mapped to 1 fails `the_darken_helper_maps_bad_values` and `bad_darken_values_clamp_or_vanish`.
- **Verify.** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast` (41 test binaries, 3,690 passed, 0 failed), both function-limit lines (host and NDK), the NDK clippy line, `cargo doc` with warnings denied, `cargo deny check`, the script checks, `bun test scripts/` (86 passed), the Gradle unit tests and `scripts/build-android.sh debug` pass. `screenshots/reference/scene-set.txt` is unchanged (no test re-recorded it). `battery-ab-test.sh` was skipped: `compare.sh`, `battery-ab.sh` and the other scripts are unchanged. One first run of `cargo test --workspace` stopped at a failing test binary of 5 tests (the tree was shared with two other builders); it was not identified, and the rerun with `--no-fail-fast` passed every binary.

**Review of task 3 and its fix round (2026-12-05).** One review (Opus 5.5, medium, by reading; the maintainer's word) found the composition, the hand-on through the walk, the put-off elements, the ring, the resets, the other painters, the heap pin, the public-API list and the CHANGELOG claim right. It found one test that could not fail and four doc points; the controller fixed them:
- **`darken_leaves_the_accessibility_tree_alone` compared two empty trees:** `App::accessibility_tree` builds from what the last frame drew, and the test drew none. It now draws a frame for each app and checks that the tree holds the text "Hello" before comparing; a throwaway test showed that the tree without a frame lacks it, so the old form fails the new check.
- **The equality claim** in the `Visual::darken` doc and its CHANGELOG entry now also needs that nothing the element or its subtree paints falls outside its box (its own shadow, an overflowing child), since the box-sized layer would not cover those pixels.
- **A nested on-top element:** the doc said an on-top element's descendants take its darken; one that is itself on top is put off again at darken 0 (`paint.rs`, `lifted` is false for children). The doc and the CHANGELOG entry say so.
- **`docs/architecture.md`, the paint walk:** `push_ring_left` was renamed `push_ring_now`; the paragraph names it and `set_darken`, and says how darken composes, when the scene's value is set, and the resets. This plan's status line no longer says nothing is built.

### Task 4 (2026-12-05)

The gate passes its criterion, which was not changed: `max_channel_delta` is 1 in all 48 comparisons (at most 2 is allowed), and all 144 sampled flat points are equal bit for bit.

- **Where it lives.** `crates/framebind-gallery/src/tests/scene_set/dim_gate.rs` (445 lines) and its `mod` line. It builds the navigator's structure itself: a container (the theme background, clipped), and for each screen a slot at `x` holding a page on the theme background with the content and a shield, each filling its parent. The below screen is the feed page, the above one the text page. Form A gives the shield `Rgba(0, 0, 0, round(dim × 255))` (the navigator's own expression); form B gives the shield no background and the page `Visual::darken(dim)`. The slot's pass-through and semantics are not copied (they do not paint).
- **The frames.** The x of both screens and the dim were read from the navigator's own frames: a scratch copy printed each screen's `Look` after each of S7's frames; the last `Look` before the frame ends is the one drawn (deleted after). Poco X8 Pro (width 390.15 dp): slide frame 3 below x -21.547024, above x 303.96573, dim 0.0662724; slide frame 6 -63.068054, 137.88162, 0.19397904; slide frame 9 -84.56657, 51.88756, 0.26010224; back held half way -93.63692, 15.6061535, 0.28800002. Pixel 6 (411.43 dp): -22.721964, 320.5407, 0.0662724; -66.507095, 145.40018, 0.19397904; -89.1779, 54.716938, 0.26010224; -98.74285, 16.457142, 0.28800002. The table is in the test as constants.
- **A guard on the copy.** `the_copied_structure_draws_the_navigators_frames` draws form A of the copy and the real navigator's S7 frame (`Shown::new(SceneId::Transition, ..)`) through `render_clamped` and requires 0 differing pixels, in every frame, configuration and theme. It passes, so the copy and the positions are what the navigator draws.
- **Comparisons.** Each frame is drawn in both forms through `render_ordered` with depth, `render_ordered` in runs and `render_clamped`, 4 frames × 2 configurations × 2 themes × 3 routings = 48 comparisons with `compare_rgba`. The differing-pixel count is the same in the three routings of a frame, and `max_channel_delta` is 1 in every one. Differing pixels, of 3,494,608 (Poco, 1268 × 2756) and 2,592,000 (Pixel 6) in a frame:

  | Frame | Poco light | Poco dark | Pixel 6 light | Pixel 6 dark |
  | --- | --- | --- | --- | --- |
  | slide frame 3 | 45,862 | 28,701 | 37,694 | 24,399 |
  | slide frame 6 | 31,215 | 19,802 | 23,906 | 17,576 |
  | slide frame 9 | 14,742 | 7,932 | 13,311 | 6,873 |
  | back held half way | 5,864 | 2,773 | 4,842 | 2,313 |

  The most is 1.3% of the Poco's pixels (slide frame 3, light) and 1.5% of the Pixel 6's. No bound holds the counts.
- **Flat points.** Three places in each frame: the page below's background (24 px from the left edge, 52 dp from the top, in the feed's top padding), a card's interior (24 px, 72 dp, inside the first card's padding above its title) and the incoming page's background (3 px from the right edge, 52 dp). They are compared in each of the three routings (144 samples) and are equal in all. `sampled_points_are_flat_and_distinct` requires each point to be a flat region of form A (the pixels 2 px away on both axes hold its colour) and the three colours to differ, so the equality is not a check of an edge or of one colour. Poco light, slide frame 3, in form A and B alike: background (240, 240, 243), card (247, 247, 247), incoming (247, 247, 250).
- **Departures.** `feed::page` is `pub(crate)` and `scene_set::text_page` (its module and its `page`) is `pub(crate)`, which the test needs; the plan named only the feed page. The test's `shown_with` builds a `Shown` by a struct literal with the steps of `Shown::new`, since a `Shown` for a view of the test's own has no constructor and `tests/scene_set.rs` gets only the `mod` line. The comparisons are recorded by a `dim gate:` line of `eprintln!` in the max-delta test (read with `--nocapture`).
- **One reading on the units.** The reference blends in linear light, so one step of the darken byte moves an sRGB channel by about half a level at these colours. A darken byte off by 1 gives a flat-point difference of 1 level, and the criterion's 2 levels is about 3 to 4 bytes (12 bytes gave 7 levels).
- **Recorded breaks** (scratch copy of `framebind/` with its own target, deleted after; the tree was not touched):
  - `darken_byte` truncating instead of rounding: `flat_points_are_equal_bit_for_bit` fails (slide frame 3, the card interior, at both configurations, light theme: shield 247, darken 248, in all three routings); the max-delta test still passes at 1, since the criterion lets 2 through;
  - `darken_byte` adding 12 to every non-zero byte: `the_darkened_page_stays_within_two_levels` fails (max delta 7 in slide frame 3, over 2,491,736 pixels at the Poco, light) and so does the flat-point test. An earlier try that added 4 to every byte moved the shield form too (the walk sets darken 0 at its start), so it was not a break of the comparison and was dropped;
  - the above screen's x in slide frame 3 at 303.0 instead of 303.97: `the_copied_structure_draws_the_navigators_frames` fails (108,748 pixels differ at the Poco, light);
  - the card's sample moved to 86 dp, into the title: `sampled_points_are_flat_and_distinct` fails (slide frame 6, the card interior, at the Poco in both themes).
- **Verify.** See the report of this task; `screenshots/reference/scene-set.txt` is unchanged (this task re-records nothing).

### Task 5 (2026-12-05)

Built as designed, with these places and departures.

- **The build.** `build_screen` (`navigator.rs`) makes the page's visual `background(theme).darken(look.get().dim)`, where `Look::dim` is `DIM × cover` as before; the shield keeps `bind_pass_through` and has no visual. The `look` signal is made before the page's binding now (it was made after it); its place among the scope's signals changes nothing. The docs of `DIM`, `Look::dim` and `build_screen` say the page darkens its colours and why it is opaque with square corners. The `Visual::darken` doc gains the gate's figure: S7's four dimmed frames differ from a black layer by 1 level or less in every channel (the plan's "S7 measured at N levels or less", N = 1). `benchmarks/android-compose/README.md`, in the Push and pop row, says the gallery's page below now darkens its own colours where the twin draws a black layer.
- **The changed tests, and why.** `Drawn::x(c)` takes a quad whose alpha is `c`'s and whose red, green and blue are `c`'s linear values times one factor `k` in (0, 1] (`dark_factor`), and `Drawn::dims()` is the `(x, 1 − k)` of each screen colour painted darkened. The dim is in the colour of the page below now, not in a black quad over it, so reading "a black quad with some alpha" would find nothing. `Drawn` holds a `Quad` (bounds, radii, fill) in place of a pair, for the new radii test. Every existing assertion is kept: the x positions, the dim's amount (at most 0.31 mid-way, one dim with no edge), no dim at rest, and the input tests, which did not change.
- **New tests** (4, in `navigator/tests.rs`): `no_translucent_black_quad_is_drawn` (every frame of a push, a pop, a cancelled and an invoked predictive back, with a guard that some frame shows a darkened screen); `the_page_below_is_darkened_by_whole_bytes` (the dim of each frame is `round(0.3 × cover × 255) / 255`, the cover read from the screen's x; 20 or more darkened frames); `the_darkened_page_is_opaque_with_square_corners` (the darkened page-background quads have alpha 1 and radii 0); `at_rest_no_page_is_darkened_or_drawn` (no darkened colour and no theme-background quad at rest, since it is the cleared surface). Red run first, in a scratch copy with the old `navigator.rs`: five tests failed: three of the new ones (all but the rest-state test, which guards what must not change and passed) and `push_then_pop_disposes_screen_after_animation` and `predictive_back_without_an_edge_only_dims`, whose `dims()` came back empty.
- **The gate's form C** (`dim_gate.rs`, now 486 lines): the real navigator's S7 frames, through the three routings, against form A. The criterion is the same and was not changed: `max_channel_delta` is 1 in all 48 comparisons of C against A, and the 144 flat points are equal bit for bit in A, B and C. The differing-pixel counts of C against A are those of B against A, frame for frame (task 4's table). Form B (the copy) against form C differs in 0 pixels in every routing, so the copy is the navigator's structure (`the_darken_copy_draws_the_navigators_frames`; the guard that compared the copy's shield form with the navigator before is gone: the navigator no longer draws that form). Five tests, `the_navigators_dim_stays_within_two_levels` the new one; `flat_points_are_equal_bit_for_bit` reads C too.
- **Heap and rest.** Task 1's two tests (`dim.rs`) pass unchanged: a push frame makes 46 heap operations (47 on two of them) as before, and no frame is asked for after the push settles.
- **The goldens**, re-recorded with `UPDATE_SCENE_SET=1 cargo test -p framebind-gallery scene_set` after `e404c0c1` (the island spring) was committed, so only S7's lines moved. The diff holds 56 lines changed (16 `image`, 8 `cost`, 32 `modelled`), and the review's check (`git diff -U0 ... | grep '^[-+][a-z]' | grep -vE 'S7 Transition \| (slide frame [369]|back held half way) \|'`) prints nothing. The `cost` lines change only in `batches`, `draws` and `clip_runs` (instance counts and areas are the same; in seven lines batches and draws go from 5 to 6, as the kept page background is pushed in the first layer and the pushed page's background, overlapping the lower page's glyphs, starts a third; in slide frame 3 on the Poco the pushed page, at about 988 px, does not reach those glyphs, so its quads join the cards' layer: batches and draws 5 to 4, clip runs 5 to 6). Each `depth` line's ns, before and after:

  | Frame | Poco X8 Pro | Pixel 6 |
  | --- | --- | --- |
  | slide frame 3 | 323,203 to 201,815 | 244,641 to 154,601 |
  | slide frame 6 | 200,435 to 167,207 | 151,920 to 127,250 |
  | slide frame 9 | 147,431 to 159,595 | 110,637 to 119,771 |
  | back held half way | 123,487 to 154,761 | 92,411 to 115,756 |

  The `runs` lines fall in every frame (for example 1,145,393 to 988,417 on the Poco in slide frame 3). The two later frames' `depth` ns rise by 8% to 25%: the darkened page's opaque flat box, which takes the place of the blended dim quad, costs more under the depth model there than the blended quad did, since the page background is no longer dropped as the clear colour. This is the figure task 6 analyses (it computes the box's visible area against the dim's); the explanation is not checked here.
- **The other tests that read S7** pass unchanged: `opaque.rs` (`the_target_scenes_save_modelled_area`, the rise check, and the rest of the file's 9 tests), `damage.rs` (`the_list_and_transition_take_full_damage`), `shapes.rs` (7 tests, S7's pages included), `gpu_energy.rs` (`a_page_background_is_drawn_while_it_slides_over_another_page`) and `lab_page/open.rs` (`s7_open_pushes_the_text_page_back_pops`).
- **Recorded breaks** (scratch copy with its own target, deleted after):
  - the shield's black background put back beside the page's darken: `no_translucent_black_quad_is_drawn` fails ("a translucent black quad: [0.0, 0.0, 0.0, 0.023529412]"), and only it;
  - `push_quad` without its `self.darken == 0 &&` check, so a darkened clear-coloured page background is dropped: `the_darkened_page_is_opaque_with_square_corners` fails (no darkened background quad), and in the gate `the_darkened_page_stays_within_two_levels`, `the_navigators_dim_stays_within_two_levels` and `flat_points_are_equal_bit_for_bit` fail (max delta 7 to 35 in the Poco's light theme, over 194,012 pixels in slide frame 3).

**Review of task 5 and its fix round (2026-12-05).** One review (Opus 5.5, medium, by reading only: the disk was short) found nothing Critical or Important; the controller fixed its five Minor points: the note's batch and draw sentence above; the vacuous opacity assertion in `the_darkened_page_is_opaque_with_square_corners` removed with a comment (`dark_factor` matches only a quad of the background's alpha); `at_rest_no_page_is_darkened_or_drawn` seen to fail on a break (`.darken(look.get().dim + 0.01)` in `build_screen`, in a scratch copy: at rest it found the page darkened by 3/255); form A's docs in the gate say it is the earlier look and why no test pins it now; the navigator's doc says `darken` matches a black layer within one level at antialiased pixels.

*Why `depth` rises in slide frame 9 and "back held half way" (the review's analysis, for task 6 and task 7).* Before, the page below's background was dropped as the clear colour and the dim was a blended quad whose part under the pushed page's interior was priced as hidden (weight 0). Now the darkened background is kept (the clear-colour drop runs only at darken 0) and is opaque, and `FrameCost::add_cut_quad` prices its whole interior as `opaque_flat` without hiding the part under the pushed page. So the model's change is about 0.01638·|whole background| minus 0.06842·|visible strip| ns/px² (the Poco's weights); the two are equal at a cover of about 0.81, and the four frames' covers are 0.22, 0.65, 0.87 and 0.96, so the last two rise. With the page height 2,522 px the formula matches all eight `depth` changes within about 400 ns (one draw); `0b` and `clamp` move by exactly one draw (375.5 ns), `runs` by the flat-against-blended difference. On a phone with depth ordering, pass A draws opaque interiors front to back with the depth test on, so the hidden part fails the early depth test before shading: the review's estimate of the real change is a fall in every frame (Poco: −130k, −59k, −22k and −6.4k ns; Pixel 6: −97k, −44k, −16k and −4.8k ns), somewhat smaller in truth since rejected fragments still cost raster throughput. Folding the darken into the clear colour never fires in the navigator (the darkened page is shifted and lies inside the safe area) and would gain at most the flat strip; not done. Task 6 reports the `depth` rise as a model artefact, or prices hidden pass A interiors at the `hidden` weight in depth frames (a change to other scenes' numbers, its own decision); task 7 measures.

### Task 6 (2026-12-05)

Analysis only: no source file of the shared tree changed. The numbers come from a throwaway test in a scratch copy of `framebind/` (deleted after), which prices each frame with `Scene::cost_for` under `OPAQUE` and `weights::modelled_ns` (the Poco's weights) and, for each quad, also records its area and the part of it under the interiors of later quads (the model's own `hidden_area`). The copy's `depth` and `runs` ns equal the goldens' in all 16 lines on both sides of `26bb1b18`, and its "before" run (the navigator of `26bb1b18~1`) gives task 1's 130.17 and 134.92 µs again, so the recording changed no cost. The Pixel 6 configuration (1,080 by 2,400 px, density 2.625) is the Pixel 8's size and density, so it stands for the Test Lab phone; the weights are the Poco's, so every ratio below is inferred, not measured.

**Two prices of a kept interior.** `FrameCost::add_cut_quad` counts a kept opaque interior whole as `opaque_flat`, also where a nearer interior covers it (the module doc of `cost/opaque.rs` says so). On a phone with depth ordering pass A draws the interiors front to back with the depth test on, so the covered part fails the test before it is shaded. Each figure is given twice: "as is" (the model's code, its goldens) and "hidden priced" (the part of each kept interior under a later interior priced at the `hidden` weight, 0 in the Poco's weights; computed from the areas, and applied to the frames before the change as well, so a pair is like with like). The model's code is not changed: pricing hidden interiors is a separate decision for the maintainer.

**The mean of a push** (24 drawn frames at 60 Hz, the Pixel 6 configuration; the push after a pop gives the same):

| Price | Before the change | After | Change |
| --- | --- | --- | --- |
| As is, 24 frames | 130.17 µs | 131.48 µs | +1.31 µs (+1.0%) |
| As is, the 23 that move | 134.92 µs | 136.29 µs | +1.37 µs |
| Hidden priced, 24 frames | 110.77 µs | 81.84 µs | -28.93 µs (-26%) |
| Hidden priced, the 23 that move | 114.67 µs | 84.49 µs | -30.18 µs |
| `runs` stage, 24 frames | 781.51 µs | 683.58 µs | -97.93 µs (-12.5%) |

The design expected 99.5 µs against about 120 µs (-20.5 µs). As is, the mean does not fall: it rises 1.31 µs. The change is the sum of three terms a frame: the box's whole area priced flat (a mean 1.888 M px² × 0.01638 = 30.93 µs), less the dim's visible blended area (a mean 0.438 M px² × 0.06842 = 29.99 µs), plus one more draw in most frames (375.5 ns; the Poco's slide frame 3 has one fewer). Hidden priced, the box counts only its visible part (a mean 0.042 M px², 0.69 µs), so the sum is 0.69 - 29.99 + 0.38 = -28.9 µs, the measured change. The design took the box as large as the dim (27 µs moved from the 0.068 class to the 0.016 class, -20.5 µs). The box is the whole page background (86.9% of the surface in slide frame 3, 69.9% in "back held half way"), while the dim was priced only where the pushed page does not cover it (71.8% to 3.8%): the dim is drawn after the page below's content and under the pushed page, the box before the cards and under the pushed page. The Poco's push (1,268 by 2,756 px, 25 frames) gives the same two results: 174.38 to 177.72 µs as is, 148.14 to 110.69 µs hidden priced.

**The four dimmed frames, `depth` and `runs` ns**, from the diff of `screenshots/reference/scene-set.txt` in `26bb1b18`, with the hidden-priced `depth` beside them:

| Frame | Phone | `depth` before to after | `depth`, hidden priced | `runs` before to after |
| --- | --- | --- | --- | --- |
| slide frame 3 | Poco X8 Pro | 323,203 to 201,815 | 318,548 to 151,841 | 1,145,393 to 988,417 |
| slide frame 3 | Pixel 6 | 244,641 to 154,601 | 241,096 to 117,336 | 857,387 to 740,507 |
| slide frame 6 | Poco X8 Pro | 200,435 to 167,207 | 180,456 to 104,615 | 1,045,281 to 906,254 |
| slide frame 6 | Pixel 6 | 151,920 to 127,250 | 137,099 to 80,766 | 782,498 to 678,838 |
| slide frame 9 | Poco X8 Pro | 147,431 to 159,595 | 119,739 to 91,391 | 993,715 to 863,868 |
| slide frame 9 | Pixel 6 | 110,637 to 119,771 | 90,027 to 68,994 | 743,557 to 646,794 |
| back held half way | Poco X8 Pro | 123,487 to 154,761 | 92,373 to 84,040 | 970,165 to 844,252 |
| back held half way | Pixel 6 | 92,411 to 115,756 | 69,299 to 63,099 | 726,324 to 632,435 |

As is, `depth` rises in the two later frames, as the review of task 5 explained. Hidden priced, it falls in all eight lines, by more than that review's estimate (for example the Poco's slide frame 3 by 167k ns, not 130k): the estimate took the box as visible wherever the pushed page does not cover it, but the cards' interiors cover most of the rest of it too.

**The areas, in px² and as a share of the surface** (the dim's visible blended area before is the `blended_plain` area the dim quad adds after the depth stage takes its hidden part out; the box's visible flat area is its kept interior less the part under a later interior):

| Frame | Phone | Dim before: whole, visible blended | Box after: whole interior, visible flat |
| --- | --- | --- | --- |
| slide frame 3 | Pixel 6 | 2,256,005 (87.0%), 1,862,019 (71.8%) | 2,253,180 (86.9%), 194,530 (7.51%) |
| slide frame 6 | Pixel 6 | 2,001,881 (77.2%), 845,649 (32.6%) | 1,999,145 (77.1%), 66,086 (2.55%) |
| slide frame 9 | Pixel 6 | 1,870,303 (72.2%), 319,788 (12.3%) | 1,866,605 (72.0%), 24,912 (0.96%) |
| back held half way | Pixel 6 | 1,814,789 (70.0%), 98,838 (3.81%) | 1,811,380 (69.9%), 7,612 (0.29%) |
| slide frame 3 | Poco X8 Pro | 3,021,286 (86.5%), 2,492,156 (71.3%) | 3,016,440 (86.3%), 249,768 (7.15%) |
| slide frame 6 | Poco X8 Pro | 2,680,959 (76.7%), 1,133,606 (32.4%) | 2,678,760 (76.7%), 77,228 (2.21%) |
| slide frame 9 | Poco X8 Pro | 2,504,746 (71.7%), 427,866 (12.2%) | 2,502,360 (71.6%), 29,068 (0.83%) |
| back held half way | Poco X8 Pro | 2,430,401 (69.5%), 130,447 (3.73%) | 2,426,760 (69.4%), 8,772 (0.25%) |

The surface is 2,592,000 px² (Pixel 6) and 3,494,608 px² (Poco). The box's visible area is 0.29% to 7.5% of the surface, against 3.8% to 72% for the dim; over the push it is 1.01 M px² of 45.3 M (2.2%) as the Pixel 6 sees it, against the dim's 10.5 M visible.

**The predicted ratio to the twin on the Pixel 8** (inferred). The method is the design's: the dim carries 0.34 of the twin's per-frame energy (1.36 with the dim, 1.02 without), and F4 keeps the box's cost as a share of the dim's cost, each priced by area times its Poco weight: ratio = 1.02 + 0.34 × (box area × 0.01638) / (dim visible area × 0.06842), summed over the 24 frames of the push (the pop is not computed; probe 9 runs both).

| Price of the box | Share of the dim's cost kept | Ratio, the push | Ratio, the four frames (Pixel 6; Poco) |
| --- | --- | --- | --- |
| As is (whole interior flat) | 1.03 | 1.37 | 1.23; 1.23 |
| Hidden priced (visible part only) | 0.023 | 1.03 | 1.03; 1.03 |

The two bounds do not sit inside the design's 1.02 to 1.10 together: hidden priced gives 1.03, at the low end of it, narrowed by the box's visible area (2.3% of the dim's cost, where the upper guess took the box as large as the dim); as is gives 1.37, the same as the blended dim's 1.36, because it prices the box's whole area, 4.3 times the dim's visible area, at a quarter of the blended weight. Which holds depends on what a fragment under a nearer interior costs on the Pixel 8's GPU in pass A: with `h` ns/px² for it, the push's ratio is about 1.028 + 20.9 × `h` (0 gives 1.03, the flat weight 0.01638 gives 1.37). The 0.34 and the weights are another GPU's and the dim's share of the device's energy was measured at one operating point, so the figure is a guide for task 7's reading, not a bound on it.

**Task 7, the device proof (2026-12-05, the maintainer's word for the run).** The release gallery of `6339cd09` was built in a clean copy of HEAD (the tree held part S task 13's unfinished work); the Compose twin is the `d42dac53` APK probe 9 used on 2026-12-04 (`lab-keep/probe9/compose-release.apk`, the same bytes as the fair rerun's). Probe 9 ran unchanged, with `--async` (`matrix-10yzvhq4iaw97`, from 4:39 PM, 14 test cases passed); read with `bun scripts/lab-energy-cpu-report.ts <folder> --logcat <logcat> --gpu-floor 1.13`. Results: [`2026-12-05-pixel8-probe9-dim.md`](../../benchmarks/results/android/2026-12-05-pixel8-probe9-dim.md). The gallery's transition reads 0.735 mJ a presented frame against the twin's 0.720 (1.02, the ranges overlapping), GPU 9.4 against 9.8 mW (inside the spread): **level**, by design §11's definition, where the blended dim read 1.36. Corrected after the whole-change review: the run does not settle task 6's two bounds (the `depth=0` arm, which shades the covered part, reads 1.06 times the twin, not about 1.37: this GPU's cost of flat overdraw is below the model's price, by a mechanism the run does not show); `depth=0` reads 4% dearer than the default arm, where on 2026-12-04 it read cheaper (the sign changed); and the move from 1.36 to 1.02 rests largely on the twin reading 43% higher than on 2026-12-04, since the gallery's default arm over its own `opaque=0` control is about the same with the blended dim (0.460) and the darken (0.455). A confirming run is open. CPU 189.0 against 209.2 mW (ahead); display +4.1 mW (+1.6%, beyond the spread, an OLED rail that follows emitted light: open, recorded in the results). The control (`opaque=0`, 2.20 times) behaves as before. Not run: the two phone checks (the look of a push and a pop beside the twin; an emoji on a darkened page), which wait for the maintainer's word that the phone is free.

### Task 8 (2026-12-05)

The closing docs (the first two items of the task; the whole-change review is not part of this note). Each sentence was checked against the code it describes (`scene.rs`, `instances.rs`, the colour-glyph shaders, `pipelines.rs`, `pass_b.rs`, `style.rs`, `paint.rs`, `navigator.rs`).

- **Decision ids.** `docs/decisions.md` had no D-API-21 and no D-RENDER-22 heading, so both labels are the ids: [D-API-21](../decisions.md#d-api-21) after D-API-20, and [D-RENDER-22](../decisions.md#d-render-22) after D-RENDER-20. D-RENDER-21 is not a heading in the file and stays a label in the stage 3 plan and the scale-transform design. D-RENDER-12 gains a "Changed 2026-12-05" line: the clear-colour drop runs only at darken 0, with the three tests that pin it.
- **Docs written.** `docs/architecture.md` §15 (a row for the darken with its one conversion point, `instance_color`; the "Add a paint primitive" row names it; the scene paragraph's drop rule says "pushed under no darken"); `docs/reference/framebind-core.md` (the `darken` row of the `Visual` table, the on-top and canvas-painter sentences, the `clear` row); `docs/reference/framebind-render.md` (the `Scene::set_darken` row, the `push_quad` and `wipe` rows, the instance tables' colour cells, a paragraph under `ColorGlyphInstance` for `color_factor` and the shaders); `docs/status.md` (an F4 bullet under "GPU energy" with the commits and the device result, and a "Waits for the phone" row); the design's status line and its note on the ids; this plan's two status lines.
- **The search** (`command grep -rn 'shield\|dims it\|the dim' docs benchmarks AGENTS.md crates/framebind-widgets/src/navigator.rs`, then `dim` as a word). Corrected as untrue after the change: `docs/reference/framebind-widgets.md`, `Navigator::push` ("dims (black at up to alpha 0.3)" read as a black layer; now the page's `Visual::darken`); the Flutter twin's parity row in `benchmarks/android-flutter/README.md` (a sentence for 2026-12-05, as the Compose twin's row already had one from task 5). Left as true: the navigator's own docs (task 5 wrote them), `docs/flutter-parity.md` ("shifts and dims"), the Compose README's Transition bullet and the Flutter README's scene line (they describe the twins' black layer), `benchmarks/README.md` item 10 (the platform-views twin's view), the dialog's shield (`docs/reference/framebind-widgets.md`, `decisions.md` D-VIEW-13 and D-API-20: a different shield), the other plans, specs and dated results (history).
- **Not confirmed from the code:** nothing in the new text rests on a claim the code does not show. The device figures are copied from the results file; the "level" reading is that file's verdict by design §11.

**The whole-change review and its fix round (2026-12-05).** One review of all of F4 (Opus 5.5, medium, by reading) found no code defect: the byte's path from `Visual::darken` to the shaders, the layouts, every colour reader (pack, stage 2, damage and partial redraw, the cost model, the reference), the resets, the clear-colour drop and the navigator fit together, and the docs match the code and each other. It found the device proof reported as more conclusive than its files show; the controller corrected the results file, task 7's note, `docs/status.md` and the GPU-gap plan: the run is level by design §11's rule, but it does not settle task 6's two bounds (`depth=0`, which shades the covered part, reads 1.06 times the twin, not about 1.37), `depth=0` now reads dearer than the default arm where it read cheaper on 2026-12-04, and the move from 1.36 to 1.02 rests largely on the twin reading 43% higher than on 2026-12-04 (the gallery's ratio to its own `opaque=0` control is 0.460 with the blended dim and 0.455 with the darken). A confirming run is open: the same probe again, or with the blended-dim build as an extra arm of one matrix. The captured logcat (4 of 10 gallery starts) has no renderer warning and reports `depth=1` where asked; the emoji check stays with the phone. Minor points fixed: the twins' comments (`PushLook.kt`, `push_dim.dart`) no longer call a black layer the gallery's way; `docs/architecture.md`'s instance paragraph says the depth variant is the exception to the field order; `docs/flutter-parity.md`'s colour filters row names `Visual::darken`; the render reference states that a backend outside the crate cannot read `color_factor`; task 8's docs box is ticked. Open: the reference fuzzer never calls `set_darken` (cross-routing equality with darkened primitives rests on `testing/reference/tests/darken.rs`), handed to its own task, done in "The fuzzer covers the darken" below.

### The fuzzer covers the darken (2026-12-05)

The whole-change review found that the reference fuzzer never called `Scene::set_darken`, so its routing checks (`render`, `render_clamped`, and `render_ordered` with depth and in runs) never drew a darkened primitive. Files: `crates/framebind-render/src/testing/reference/fuzz.rs` and `tests/fuzz.rs`; `docs/guides/testing.md` (the "Random scenes" item). No scene, instance or shader code changed.

- **What the generator does.** `generate_with(seed, tell_clear, Darkening::Mixed)` draws the plain scene of the seed and, in half of the scenes, calls `set_darken` before the opening background and before each step, once in two times, so darkened and plain primitives of every kind mix. A value is, in tenths: 0 (three), 1 (one), a mid value in 0.05 to 0.95 (two), an exact step of 1/255 (two), a value a quarter step either side of the edge between two steps, which round to neighbouring bytes (one), and past the range (-0.25 or 1.5) or NaN (one). The darken has its own `SplitMix64`, seeded from `seed ^ DARKEN_SEED_MASK`, so the main generator draws the same numbers in every mode: the primitives, clips, layers and the clear colour of a seed are the plain scene's (`a_darkened_scene_keeps_the_plain_primitives`), and the clear-colour rule still sees one set of numbers told or not. Eight new counts (`Darkened*` by kind, clear-coloured quads included, `FullDarken`, `MixedDarken`) are read from the kept primitives after the scene is built; `the_generator_reaches_every_kind_and_odd_value` holds each at 20 or more in 2,000 scenes (in them: 248 shadows, 1,331 quads, 404 clear-coloured quads, 201 lines, 339 glyphs, 219 colour glyphs, 551 full darkens, 532 mixed scenes).
- **Kept seeds and signatures.** The signature hashes the survey, the instance counts, the geometry and the batches. `generate(seed, tell_clear)` is unchanged (`Darkening::Off`: no darken call, the second generator is not read), the counts that existed hash as before (`PLAIN_COUNTS`; the new counts are last), and the darken counts and bytes are hashed only when some kept primitive has a darken above 0. So no recorded signature moved, and no kept seed was re-recorded or dropped: all seven lines of `seeds.txt` are as they were. The kept seeds name the plain scene, the one their recorded breaks were made on, and the pack and opaque tests still call `generate` for the scenes they were tuned on. `every_kept_seed_still_passes` accepts a line whose signature is the plain scene's or the darkened one's, and replays each seed, plain and darkened, through the rule check and both orderings with and without the rule. A failure of a darkened scene prints the darkened scene's signature and its `darkening` in the message.
- **Finding: colour glyphs never drew in the fuzzer.** Before the change, `Generator::atlases` sent a grey `Resize` and a region for the colour atlas but no `ColorResize`, so the colour atlas had no texture and every fuzzed colour glyph drew nothing. A first red run showed it: with the darken left out of the colour glyph in the `render` path only, 0 of 1,026 scenes with a darkened colour glyph differed from the depth routing. The `Mixed` scenes now upload `ColorResize`, and `darkened_runs_draw_their_colour_glyphs` holds that a colour glyph changes a pixel in at least 90 of the first 1,000 scenes (185 do). The plain scene keeps its empty colour atlas, so the images of the kept seeds are as before; its colour glyphs still draw nothing, and the 10,000-scene runs now use `Mixed`. With the texture present, every routing check passes on all 10,000 seeds: no failing seed, nothing loosened.
- **Tests, and what they pass on.** The checks of the run each take a `Darkening` (`rule_keeps_the_image`, `clamp_keeps_the_image`, `larger_surface_keeps_the_image`, `orderings_agree`) and the 10,000-seed tests pass `Mixed`: `ten_thousand_scenes_keep_clear_colour_rule_identical`, `fuzzed_scenes_clamp_like_the_clip_test`, `fuzzed_lines_clamp_on_a_larger_surface` (its tight-clip lines keep their darken), and `fuzzed_scenes_agree_in_three_orderings` (10,000 seeds without the rule and 10,000 with it). New tests: `a_darkened_scene_is_deterministic_for_a_seed`, `a_darkened_scene_keeps_the_plain_primitives`, `darkening_changes_the_image_of_many_scenes` (317 of the first 1,000 scenes change; the floor is 150), `darkened_runs_draw_their_colour_glyphs`. The floors of the existing checks are as they were. Their comments carry the new run's counts where those moved: the rule's clear-colour scenes with an interior 682 to 927 (a darkened background is kept), scenes where a clip removes pixels 537 to 550, depth hiding a write 562 to 575 (colour glyphs now draw).
- **Recorded breaks** (scratch workspace of `framebind-render` only, in the scratchpad, built into the shared target folder, deleted after; the darken left out in one routing's conversion, selected by an environment variable). `render` and `render_clamped` read `testing::instances`, the depth and runs routings read the packer's `walk_scene`: the multiply left out of `testing::instances` for one kind at a time, and out of `walk_scene` for one kind at a time, each fails `fuzzed_scenes_agree_in_three_orderings` for every kind (shadows seed 34, quads seed 0, lines seed 6, glyphs seed 10, colour glyphs seed 28; the same seeds in either routing), and `every_kept_seed_still_passes` for quads and glyphs (seeds 0 and 2463 in the darkened replay). `self.darken == 0 &&` dropped from `push_quad`: `ten_thousand_scenes_keep_clear_colour_rule_identical` fails at seed 10 (the rule drops a darkened opaque background in the told scene, 4,096 pixels differ). A break in the multiply of all routings at once is not a routing difference and is the unit tests' (`darken.rs`, task 2).
- **Not covered.** The generator does not push a darkened primitive through `framebind-core`'s paint walk, and `render_clamped` is not compared with `render` where both are broken the same way (the unit tests of task 2 hold the conversion).

**Task 7, the confirming run and the look (2026-12-05, the maintainer's word for the run and for the phone).** Probe 9 again with the same APKs (`matrix-2o7m8354bpk20`, 14 cases passed): the gallery's transition 0.591 mJ a presented frame against the twin's 0.497, **1.19, behind** by design §11's rule (the gallery's median above the twin's highest arm, 0.538); GPU power 7.8 against 7.1 mW (inside the spread); CPU ahead (209.5 against 238.9 mW). The gallery's default arm equals the 2026-12-04 run with the dim off (0.591 against 0.590 mJ) and is 14% under the blended dim (0.686): the darken removes the dim's whole cost, which is F4's aim. Against the twin, whose readings ranged from 0.497 to 0.720 mJ over four runs, the two darken runs read 1.02 and 1.19. By the plan's rule for a reading behind, the remaining gap goes to the maintainer as an open item in `docs/status.md`, and no further work on it belongs to this plan. The look on the Poco (`scripts/compare.sh run page:transition --apps gallery,compose --runs 1`, release builds of `b4179a49`): the maintainer could not judge it; the one run shows the gallery's first frame late in 9 of 20 bursts against the twin's 2. The emoji check was not run. Results: [`2026-12-05-pixel8-probe9-dim.md`](../../benchmarks/results/android/2026-12-05-pixel8-probe9-dim.md).


### The blended-dim lab switch (2026-12-06)

The maintainer's decision after the two probe 9 runs read 1.02 and 1.19 against a twin whose own readings swung from 0.497 to 0.720 mJ a frame: a before-and-after inside one Test Lab run, where the same gallery build draws the navigator's old blended dim in an extra arm. This note covers the switch and its tests; the probe arm in `android/lab-energy` is a later step and is not built.

- **Options and the maintainer's yes.** Every way to switch the dim at run time needed a new public name: `Navigator` has no option, `Look::dim` and the page's visual are private, and the gallery cannot reach the widgets crate's internals or read a system property (`framebind-gallery` forbids `unsafe`). Rejected: a public `NavigatorConfig` with a `navigator_with` (a lab concept in the product API); a copy of the navigator (650 lines, off the real navigator's motion, and `spring_toward` and `valid_scale` are crate-private); a Cargo feature (two builds, not one); a shared `app_local` key in core (a new public type too). The maintainer approved option A and its four names on 2026-12-06: `framebind_widgets::navigator_with_blended_dim` (`#[doc(hidden)]`), `framebind_android::LabScreen::TransitionBlendedDim`, the lab key `dim=blend`, and `framebind_gallery::gallery_on_transition_blended_dim`.
- **Design.** `navigator` and `navigator_with_blended_dim` both call one private builder with a private `DimDraw::{Darken, Blend}` stored on `Shared`. `Darken` is today's code (the page's visual `darken(look.dim)`, no visual on the shield). `Blend` leaves the page undarkened and binds the shield to `Rgba(0, 0, 0, round(look.dim × 255))` when the alpha is above 0, the code of `26bb1b18`. The hidden function is in the regenerated `docs/public-api/framebind-widgets.txt` (a doc-hidden public item is still listed) and has a CHANGELOG entry that says it is lab-only. In `framebind-android`, `lab_property` parses `dim=blend` (`DimDraw::Blend`, a lab-only type of a private module; a repeated key or any other value is ignored and counted, as `fling=` is) and `merge` turns `open=s7` with it into `LabScreen::TransitionBlendedDim`; `dim=blend` beside any other screen or none is counted once and the screen opens as it would alone; an app with no lab root counts the refused screen as before. The gallery adds `Choice::s7_feed_blended_dim` and `Controls::blended_dim` (the pattern of `island`), and `scene_set/transition.rs` builds the navigator the `Controls` ask for.
- **Tests, and what they pass on.** `framebind-widgets` (3): the blended mode draws one black layer over the page below with alpha `round(DIM × cover × 255) / 255` in all frames of a push, a pop and the predictive backs and darkens no page; its frames move the screens as the default does (same frame count, same x, same `wants_next`); at rest the blended navigator asks for no frame and draws no layer. That the default navigator draws no black layer is the existing `no_translucent_black_quad_is_drawn`, which now reads the same `black_layers` helper. `framebind-android` (11): the key parsed, malformed and repeated values counted, `open=s7,dim=blend` in either order and among other keys, `dim=blend` beside every other screen and alone counted once, an invalid `open` beside `dim=blend` counted twice with no screen, `open=s7` alone stays the plain transition, ignored without the lab override, no allocation; the host's three lab-root cases. `framebind-gallery-android` (4): the case starts on the feed, pushes and pops three times, idles at rest, and only it draws a black layer during a push (the plain case draws none). `framebind-gallery` (4): the dim gate's form D, S7's four dimmed frames through the real navigator in blend mode, equal to form A in every pixel in 48 comparisons (4 frames, 2 configurations, 2 themes, 3 routings); the blended push's heap pin, 46 operations a steady frame as the darkened one (the shield adds a visual to an element the navigator already built); no frame at rest after a push and a pop; the blended start's flow. Recorded breaks, each seen failing and restored: the blend arm drawing no layer, and also darkening the page (widgets); `merge` leaving S7 plain, and not counting a misplaced `dim=blend` (android); the lab root without its arm, and `Choice::s7_feed_blended_dim` without the flag (gallery-android); `floor` in place of `round` for the alpha, and `Controls::blended_dim` ignored by S7's page (the gate fails in all 48 comparisons). The default path is checked by the unchanged gate (forms B and C), task 1's heap pin, the no-frame-at-rest test and `screenshots/reference/scene-set.txt`, none edited.
- **Departures.** The widgets tests' red run failed to compile (`navigator_with_blended_dim` did not exist), as the earlier F4 tests did; the other crates' tests were written before the code in a scratch copy of HEAD, and their red is the recorded breaks above, not a separate run. `docs/architecture.md` §15 listed the accepted lab keys without `fling`; it now lists `fling` and `dim`.
- **Review (2026-12-06), five minor findings, all fixed.** The module doc of `lab_property.rs`, the doc of `merge` and of `Merged::screen` named only `open` as setting the screen; they now describe `dim`. Seven new test names were over 8 words (rule 88) and are shortened. The new widgets test that the default draws no black layer repeated `no_translucent_black_quad_is_drawn`: it is removed and the old test uses the `black_layers` helper, so the filter exists once. `scene_set/transition.rs` boxed the navigator's view in both branches, one more heap allocation for every build of the plain S7: each branch now hands its own view type to a small `mount` function, so nothing is boxed. The rejection of an invalid `open` beside `dim=blend` had no test: `bad_open_with_dim_blend_counts_both` covers `open=s8`, `open=S7` and an empty `open`.

The blended-dim probe arm (2026-12-06): the step the note above calls later is built. Probe 9's arm list is now `Gtransition`, `GtransitionBlend`, `GtransitionNoOpaque`, `Ctransition`: `GtransitionBlend` is `report=0,open=s7,dim=blend` (26 bytes of the 91 the property holds), the same S7 transition with the old blended black layer, from the same APK, so one Test Lab run gives the before and after. It replaces `GtransitionNoDepth` in `NINE_FIRST` because the last run took 1,130 s for 12 arms and a fifth arm would leave about 2 minutes inside the 25-minute timeout; the plan is still three passes (the second backwards) of 40 s arms with the same warm-up. The `GtransitionNoDepth` entry stays in `ArmProbe.APPS` and its pair stays in `COMPARISONS`, so files of earlier runs read and the arm can return. The report reader compares `GtransitionBlend` against `Gtransition`. `scripts/lab-energy-test.sh` and `scripts/lab-energy-compositor.test.ts` check the new list and the new pair. The first Test Lab run used the arm on 2026-12-06 (`matrix-g1ky1f9lv4o3a`, the gallery built from `5d47402e`'s tree, [results](../../benchmarks/results/android/2026-12-06-pixel8-probe9-blend.md)): the darkened dim reads less than the blended dim in all three passes (medians 0.619 against 0.673 mJ a presented frame, −8%), and the transition stays behind the Compose twin (0.619 against 0.457, 1.35 by medians; 1.08 to 1.18 inside one phase of a RenderEngine shift on the device from arm 6 on; 6% of the gap is the gallery presenting fewer frames). Task 7's verdict stands: F4 removes the dim's cost, and the gap to the twin is open for the maintainer. The maintainer then set the verdict per push-and-pop cycle (D-PERF-10), and probe 11 on 2026-12-06 (`matrix-3g9ywu77xsgea`, recording off, the apps in turns; [results](../../benchmarks/results/android/2026-12-06-pixel8-probe11-cycle.md)) reads level: 18.57 against 18.26 mJ a cycle, ratio 1.017, 95% interval 0.965 to 1.069. The transition's gap is closed on the Test Lab Pixel 8; the phone steps of task 7 remain.

### Task 7's phone steps (2026-12-06)

The look, with the maintainer at the Poco X8 Pro (HyperOS OS3.0.306.0.WPJINXM, Android 16; the gallery's release build of `5d47402e`'s tree and the Compose twin's release build of `b4179a49`; [results](../../benchmarks/results/android/2026-12-06-poco-session.md)). In light mode the maintainer pushed and popped S7 in the gallery and in the Compose twin: the darkening and the text page's light grey background (the theme background, `Rgba(247, 247, 250)`) look the same in both. The Compose twin "feels a bit smoother" by eye; on 2026-12-05 the first frame of a push came late on this phone in 9 of 20 bursts, and the smoothness is an open defect under rule 17. In dark mode the darkening is hard to see (the feed is nearly black). The emoji on a darkened page was not checked: no gallery page pushes over a page that shows a colour emoji (the Text page has emoji, and nothing is pushed over it), so the colour-glyph shader's factor is still not run on a device.
