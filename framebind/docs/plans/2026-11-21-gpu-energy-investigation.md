# GPU energy: investigation brief

Date: 2026-11-21. Status: part one investigated; findings below. Part two is not started. This file is a self-contained brief for an agent that has not seen the earlier work. Read it, then `framebind/AGENTS.md`.

## 1. The problem

Framebind is a Rust UI framework that draws its own UI through Vulkan (`framebind/crates/framebind-render`). Its gallery app uses four to six times the GPU energy of a native app for the same scroll.

Measured on a Pixel 6 (Android 17, Mali-G78, stock OS), release builds, one battery window per app: one minute of List flings (one every 3 s), then one minute at rest. Android's batterystats is read before and after the window, with no reset.

| App | Whole phone's GPU part | The app's CPU part |
| --- | --- | --- |
| Gallery (Framebind) | 0.82 mAh | 0.147 mAh |
| Compose twin (native) | 0.20 mAh | 0.225 mAh |
| Flutter twin (Impeller on Vulkan) | 0.13 mAh | 0.285 mAh |

The gallery presents the same number of frames as the Compose twin in this test (1,597 against 1,609 over the same motion). So the cost is per frame, in the drawing.

Results and method: `framebind/benchmarks/results/android/2026-11-21-pixel-6.md` (sessions 2 to 4). The open defect is recorded in `framebind/docs/status.md`, "GPU energy". It falls under the second pillar, efficiency (D-SCOPE-23).

## 2. What is ruled out

Do not spend time on these again.

- **Refresh rate.** All three apps run at 90 Hz while scrolling and 60 Hz at rest.
- **Composition.** All three layers go to the hardware composer (DEVICE). The gallery's layer is opaque with blend None.
- **Frame count.** Equal to the Compose twin's.
- **CPU.** The gallery's is the lowest of the three.
- **Render pass set-up**, read in `src/vulkan/pipelines.rs` (about lines 341 to 345): one sample, `load_op` CLEAR, `store_op` STORE, no depth or stencil attachment. No MSAA.
- **Swapchain**, read in `src/vulkan/swapchain.rs` and `select.rs`: present mode FIFO, pre-transform IDENTITY when supported, composite alpha INHERIT when supported, image usage COLOR_ATTACHMENT only.

## 3. Facts about the renderer

Paths are under `framebind/crates/framebind-render/`.

- **Five pipelines**, one per instance kind (`src/scene.rs`, `enum Kind`): Shadow, Quad, Line, Glyph, ColorGlyph. Each instance is a quad drawn as a 4-vertex strip.
- **Shaders:** `shaders/*.wgsl` (362 lines in all), compiled to SPIR-V at build time by `naga` in `build.rs`.
  - `quad.wgsl` (69 lines): a rounded-rectangle signed-distance function per pixel (`rounded_rect_distance`, with `length`), for every quad, also for a plain rectangle with no radius.
  - `shadow.wgsl` (92 lines): a Gaussian shadow of a rounded rectangle, computed per pixel with `exp`, `sqrt` and an error-function approximation (`gaussian`, `erf2`, `shadow_x`).
  - `common.wgsl`: `outside_clip` tests each fragment against the instance's clip rectangle, and `quad.wgsl` and `shadow.wgsl` call `discard` for a fragment outside it.
- **Blending is on for every pipeline** (`pipelines.rs`, `premultiplied_over`, about line 496): `ONE`, `ONE_MINUS_SRC_ALPHA`. There is no opaque path.
- **Every instance carries its own clip rectangle**, tested in the fragment shader. No scissor rectangle is set per batch.
- **The whole surface is drawn again on every frame.** There is no partial update (`VK_KHR_incremental_present` is not used).
- **Batching** (`src/scene.rs`, `Scene::place`, `new_layer`): a primitive that would draw under an earlier overlapping primitive of a later kind starts a new layer, so a long list stays a few batches. One `cmd_draw` per batch (`src/vulkan/frame.rs`, `draw_batches`).
- **The frame's clear colour** is the app's background colour (`frame.rs`, about line 254). Check whether a full-surface background quad is drawn as well.
- The gallery's List page: 72 dp rows with text, dividers, a top bar, and a footer line.

## 4. Leads, in the order to check them

These are leads, not findings. For each one: find out whether it applies, how many pixels or instances it touches on a List frame, and what the fix costs.

1. **`discard` in the fragment shaders.** On a tile-based GPU a shader that can `discard` switches off the hidden-surface removal the GPU does for opaque geometry and can force later fragment tests. Every quad and shadow fragment runs the clip test and may `discard`. Replacing the per-fragment clip with a scissor rectangle per batch (or clamping the quad's vertices to the clip on the CPU or in the vertex shader) removes it. This is the first lead: it touches every pixel of every frame.
2. **No opaque path.** A fill with alpha 1 and no corner radius needs no blending and no distance function. Count how many of a List frame's quads are opaque rectangles. A second quad pipeline with blending off and a trivial fragment shader, or a branch-free fast case, removes the cost for them.
3. **Overdraw.** Count how many times a pixel is shaded on a List frame: clear, any background quad, card, row, divider, text. With blending on for everything, each layer costs a read and a write of the tile.
4. **Shadows.** The shadow shader is the most expensive per pixel, and a shadow quad covers the whole card plus its blur reach. Count shadow pixels per frame. A shadow that does not change between frames can be drawn once into the atlas and reused (a nine-slice), or its quad can be hollow, since the card covers the middle.
5. **Distance function inside large rectangles.** A rounded card needs the distance function only near its corners. A nine-slice or a branch that skips the function away from the corners cuts it.
6. **Precision.** The fragment shaders use `f32` everywhere. Check whether `naga`'s SPIR-V writer can emit `RelaxedPrecision` (the version in `Cargo.lock`) and whether WGSL in that version has a way to ask for it. If it cannot, close this lead with that fact.
7. **Whole-surface redraw.** Only worth it for frames where a small area changes (a blinking caret, a spinner, the footer line), not for a scroll. Note the cost of `VK_KHR_incremental_present` and a damage rectangle, but do not build it for this defect.
8. **GPU work at rest.** The frame count at rest is 0 on the test phone. Confirm it in the Pixel 6 raw rows before spending time here.

An outside suggestion list named four items: check the attachments and MSAA (done: section 2), an opaque fast-path pipeline (lead 2), nine-patch geometry or tight bounds for rounded cards and shadows (leads 4 and 5), and relaxed precision (lead 6). It did not name `discard` or the per-fragment clip.

## 5. What to deliver

Part one needs no phone.

1. **A count for one List frame** of the gallery, from the scene the app builds (a test that builds the List page through `App`, takes the `Scene`, and sums instance areas clipped to their clip rectangles): pixels shaded per pipeline, the share that are opaque rectangles, the share inside shadow quads, and the overdraw factor (shaded pixels divided by surface pixels). Keep the test: it is the meter for every fix.
2. **For each lead:** applies or not, with file and line; the share of a List frame it touches (from the count); the fix in one paragraph; its size (small, medium, large); and its risk to the rules in section 6.
3. **A ranked list of at most three fixes** to build first, by expected saving against effort.
4. Write the result as "Findings" at the end of this file.

Part two, building a fix, starts only when the maintainer says so.

## 6. Rules that bind any fix

From `framebind/AGENTS.md`:

- **Rule 11:** zero UI-thread heap operations per steady frame, and no frame requested at rest. Tests count allocations (`crates/framebind-android/src/test_support.rs`); every pinned count stays exact.
- **Rule 9:** `unsafe` only in `framebind-render` and `framebind-android`, each block with a true `// SAFETY:` comment.
- **Rule 8:** glyph and icon pixels are wiped when evicted; the staging buffer's used range is wiped (D-SEC-08). A cache of rendered shadows must not hold secret pixels.
- **Rule 6:** tests first; a test must be able to fail.
- **Rule 18 and 19:** a file holds at most 3,500 lines, a function at most 60; tests live in their own files.
- **Rule 3:** no new dependency or tool without asking.
- The look must not change: the same pixels for rounded corners, shadows and clips, checked by the existing scene and shader tests (`tests/shader_layout.rs`, `src/vulkan/pipelines/tests.rs`).
- No commit, stash or branch change. No phone and no `adb` without the maintainer's word.
- Shell: `cat` and `grep` are aliased on this machine; use `command cat` and `command grep`. Set `CARGO_INCREMENTAL=0`.

Checks before a change counts as done: the list in `AGENTS.md`, "Verify a change before calling it done".

## 7. How a fix is proven

- **On the computer:** the count from section 5 drops as predicted, and every test passes.
- **On a phone:** the whole phone's GPU part of batterystats over the battery window, gallery against the Compose twin, on a phone that reports GPU energy. The Pixel 6 does. The usual test phone (Poco X8 Pro) does not show a GPU part. The script is `framebind/scripts/compare.sh run battery --apps gallery,compose`; it reads before and after and never resets the phone's statistics. Read each app's batterystats line straight after its own window (a pair run at 100% charge starts a new statistics period).
- **The target:** the GPU part level with the Compose twin's (about 0.2 mAh for the window), without losing the lead in CPU time per frame.
- Per-app battery totals from that phone are not used as evidence: batterystats shares the screen's energy between apps in a way these runs did not explain.

## Findings

Investigation: 2026-11-21. No renderer, shader, production gallery, dependency, build configuration or API changes. No phone, `adb`, staging, commit, stash or branch change. The retained additions are a gallery test module and its registration.

### The retained meter and its limits

`crates/framebind-gallery/src/tests/gpu_energy.rs` uses the existing gallery `Phone` harness: `App::new(..., gallery)`, a tap on the real List page button, frames until the navigation transition finishes, then `App::frame`'s `Scene`. It measures the top and a scroll position, in both themes, and asserts that no further frame is drawn at rest. Run from `framebind/`:

```sh
CARGO_INCREMENTAL=0 cargo test -p framebind-gallery gpu_energy -- --nocapture
```

The representative scroll frame uses:

- 1080 × 2400 physical pixels, 2,592,000 surface pixels; scale 420/160 = 2.625 and font scale 1. The Pixel 6 raw rows record these display settings and night mode; dark is the primary result.
- The existing host-test font, `website/public/pdf-fonts/MPLUS1p-Regular.ttf`, not the Pixel's system font. Safe insets are the existing test fixture's 48 dp top / 24 dp bottom, not measured Pixel insets. The fixed footer is `ui 0.31 ms · gpu 0.12 ms`. Text area and the exact list height consequently are a reproducible proxy, not an exact reconstruction of a captured phone frame.
- Scroll offset 72,036.25 dp, well inside the list with partially clipped rows at both ends. There is no horizontal swipe, press, overscroll, focus ring or navigation transition.

For each instance the meter sums its rectangle's area intersected with its clip and the physical surface. Shadows use the vertex shader's expanded bounds, including 3 sigma on every side. Glyphs count their entire atlas rectangles, including transparent texels. It also reports the surface-clipped rectangle area **before** the shader clip, batch count and consecutive clip runs. The List has no Line instances; the meter explicitly fails if that changes, rather than treating a rotated line as its axis-aligned bounding box.

These are continuous areas in pixel-square units, rounded below to 0.1, not measured fragment invocations. Fractional edges, helper lanes, triangle rasterization and GPU culling are not modeled. Hidden work is deliberately not subtracted. The clear is reported separately: `loadOp=CLEAR` is not a full-screen fragment shader draw or necessarily a memory read/write per pixel. This meter neither measures energy nor proves which shader operation dominates the Mali-G78.

The arithmetic has independent hand-calculated clipping cases, including empty/disjoint clips and surface edges. A second fixture checks a 30 × 40 shadow with sigma 2: 42 × 52 = 2,184 before clipping and 10 × 20 = 200 after clipping, plus plain, grey-atlas and color-atlas rectangles. The clip test was observed failing with clipping omitted (`1200.0` instead of `200.0`), then passing with clipping implemented. The List test has reviewed area/count ceilings, so increases fail instead of merely printing a new number. Its analysis and allocations run in tests only, not on a production frame path.

### One scroll frame

| Pipeline | Instances | Surface-clipped area before shader clip | Area after shader clip | Share of clipped draw area |
| --- | ---: | ---: | ---: | ---: |
| Shadow | 0 | 0 | 0 | 0% |
| Quad | 36 | 11,751,168.1 | 11,383,104.2 | 98.437% |
| Line | 0 | 0 | 0 | 0% |
| Glyph | 556 | 185,605.0 | 180,748.7 | 1.563% |
| ColorGlyph | 0 | 0 | 0 | 0% |
| **Total** | **592** | **11,936,773.1** | **11,563,852.9** | **100%** |

**Clipped draw overdraw: 4.461363×. Including one surface-equivalent clear: 5.461363×.** Before the shader clip the rectangle-area factor is 4.605237×. The difference, 372,920.2 pixel-square units, is 3.124% of the pre-clip area. Those fragments currently enter a shader just to be discarded, subject to the estimator's limits.

| Quad category, disjoint in this fixture | Instances | Clipped area | Share of all clipped draw area |
| --- | ---: | ---: | ---: |
| Full-surface shell background, same colour as clear | 1 | 2,592,000.0 | 22.415% |
| Navigator container and current page backgrounds, same colour again | 2 | 4,619,268.1 | 39.946% |
| Red swipe backings | 11 | 2,061,288.0 | 17.825% |
| Row fills over those backings | 11 | 2,061,288.0 | 17.825% |
| Dividers, implemented as quads, not Lines | 10 | 28,350.0 | 0.245% |
| Rounded Back button | 1 | 20,910.0 | 0.181% |

Thus **35/36 quads (97.222% by count)** are alpha-1, zero-radius, zero-border rectangles. They cover 11,362,194.2 pixel-square units: **99.816% of Quad area, 98.256% of all draw area**. This is a candidate classification, not proof of alpha 1 at every sample: the existing shader antialiases the inner half-pixel of even a zero-radius rectangle's edge. A fractional moving edge must keep its current partial coverage.

The three theme-background draws alone cover 7,211,268.1 pixel-square units, **62.360%** of draw area, or 2.782125 surfaces, on top of the clear. They are the shell, navigator container and current page, **not Home content accidentally painted behind List**: `crates/framebind-widgets/src/nav.rs:325–359` parks covered screens outside the clip. Sources of the actual backgrounds are `crates/framebind-gallery/src/lib.rs:218–223`, `crates/framebind-widgets/src/nav.rs:518–520` and `:744–747`; the general paint walk emits each at `crates/framebind-core/src/paint.rs:266–278`. `paint.rs:455–460` selects the same root background for the clear; `crates/framebind-render/src/vulkan/frame.rs:254–278` clears it and sets a surface-wide scissor.

There are **2 draw batches**, Quad then Glyph, but **6 consecutive clip runs** across them. Splitting batches for exact per-run scissors means six draws here, not one draw per row or glyph. No reordering is needed.

At the top: the same 36 quads and all the same clipped quad-category areas, 477 glyphs / 150,805.0 glyph area, total 11,533,909.2, overdraw 4.449811× (5.449811× including clear). Light and dark produce identical geometry/counts at both sampled offsets.

### Lead-by-lead assessment

Paths below are relative to `framebind/`. Sizes describe future implementation plus regression tests; none of these fixes is built here.

#### 1. Fragment `discard`: applies, but not a proven standalone explanation

**Evidence and reach:** every fragment shader has the clip/discard, not just Quad and Shadow: `crates/framebind-render/shaders/quad.wgsl:58–61`, `shadow.wgsl:73–77`, `line.wgsl:68–71`, `glyph.wgsl:35–39`, `color_glyph.wgsl:39–43`; the comparison is in `common.wgsl:29–35`. The generated fragment SPIR-V for all five kinds contains a kill/terminate instruction. This touches all 592 instances, all 11,563,852.9 clipped area (100%), plus the 372,920.2 outside-clip area. Existing scissoring is only surface-wide (`src/vulkan/frame.rs:278`), and the draw loop does not change it (`:307–342`).

**Fix, size, risks:** **medium**. Split each existing batch into consecutive equal-clip ranges, set an exact scissor and remove fragment clipping, or clamp emitted vertex rectangles while deriving local coordinates and atlas UVs from the original rectangle. Keep paint order and do not substitute a batch-wide union clip. With sample centers at `n + 0.5`, each hard clip endpoint maps to the integer scissor endpoint `ceil(edge - 0.5)`, clamped to the surface; test fractional edges explicitly. Vertex clamping also needs empty-intersection handling and original shadow/UV coordinates. Reuse existing storage or stream ranges; no per-frame UI allocations (rule 11). Vulkan recording changes stay in render with valid safety comments (rule 9); no cache or pixel retention is needed (rule 8). Add negative and fractional clipping tests first (rule 6). Six draws versus two can add CPU cost, so preserve the CPU lead when measured.

**Qualification:** [Arm's draw-order guidance](https://support.arm.com/documentation/101897/0304/Optimizing-application-logic/Optimizing-the-draw-call-render-order) identifies both late ZS/discard **and alpha blending** as obstacles to Forward Pixel Kill. This renderer has no depth attachment and enables blending for everything. Removing `discard` alone does not establish that all covered backgrounds disappear automatically. The newer Fragment Prepass described by Arm starts at Mali-G725/Immortalis-G925, not this G78. The defensible standalone prediction is removal of clip comparisons and outside-clip fragment entry, not a fourfold energy saving. Pair a no-discard opaque path with lead 2 to address both obstacles.

#### 2. No opaque path: applies to almost all the draw area

**Evidence and reach:** `crates/framebind-render/src/vulkan/pipelines.rs:419–420` selects the same blend state for every pipeline; `:496–506` enables premultiplied-over. `shaders/quad.wgsl:62–68` always evaluates the distance and coverage/border formula. Candidate plain opaque rectangles are 35 instances / 11,362,194.2 area / **98.256%** of all draw area, including the backgrounds and backings counted above. These shares overlap lead 3, not independent savings.

**Fix, size, risks:** **medium**. Route proven full-coverage, alpha-1 rectangles to a blending-disabled, no-discard simple-colour path; keep the general pipeline for rounded, bordered, translucent and partially covered edge samples. Removing `length` can also begin with a zero-radius analytic scalar-distance fast case that preserves the existing coverage and blending exactly. Do not merely check `fill.a == 1`: fractional row/divider edges still have partial output alpha, and replacing them with an opaque trivial fragment shader changes the pixels. Preserve edge strips or prove sample coverage for the routed rectangle, including negative dimensions supported by Scene. Stream classification/runs without heap work, keep painter's order, and keep render-only unsafe changes documented (rules 11, 9). No secret cache or new dependency is needed (rules 8, 3). Tests first must cover fractional translations, pressed/transparent fills, borders, radii and clips. The area meter's numerator is unchanged by a shader-only fast case; pipeline routing and the phone's energy are the evidence for that case.

#### 3. Overdraw: applies, with more background layers than the brief names

**Evidence and reach:** see the disjoint categories above. Three clear-colour backgrounds occupy **62.360%** of draw area. Backings occupy another **17.825%** before opaque row fills (`crates/framebind-gallery/src/list.rs:121–141`, `:188–195`); dividers add 0.245% (`:169`; `crates/framebind-widgets/src/containers.rs:267–280`). Total draw overdraw is **4.461363×**, with a further surface-equivalent clear. There are no shadowed list cards in this state.

**Fix, size, risks:** **small** for suppressing only the redundant full-surface root draw when it exactly matches the clear; **medium** for the broader redundant-background / covered-backing work. Derive eligibility from existing visual/layout/clip inputs, not an app-specific List switch. Start with the clear-equivalent root, then omit navigation background coverage only while the identical underlying colour and current transition state make it redundant. Keep page backgrounds during slide/predictive-back states that expose different content. For backings, omit only the portion actually covered by alpha-1 row samples; preserve antialiased fringes and reveal the backing during swipe/return/commit (`crates/framebind-widgets/src/swipe.rs:589–594`). Whole-backing deletion at fractional row edges is not a pixel-identical fix. The upper-bound eligible background-plus-backing area is 80.186%, not a measured saving or permission to drop those edge samples. Do not introduce a general allocating occlusion engine or alter hit testing/semantics (rule 11). No new unsafe or secret-pixel cache is required (rules 9, 8); first test root colour/opacity/coverage, both themes, partial clips, navigation transitions and swipe intermediate states (rule 6).

Alpha blending adds tile-local processing; these sums do **not** imply one external-memory read and write for each covered layer. Hardware culling, tile storage and writeback are separate from this geometric count.

#### 4. Shadows: do not apply to this List frame

**Evidence and reach:** **0 instances, 0 area, 0%**, at both offsets in both themes. The expensive code exists at `crates/framebind-render/shaders/shadow.wgsl:51–69,73–91`, and its vertex rectangle expands at `:35–39`; it is not invoked for this scene. List uses flat rows, not the Home page's shadowed cards (`crates/framebind-gallery/src/list.rs:146–195`).

**Fix, size, risks:** no shadow work for this defect. A future bounded shape-only nine-slice cache is **large**; hollow shadow geometry under a proven opaque cover is **medium**. Either needs pixel-equivalence tests for corners, blur extents, clips and fractional movement (rule 6); no allocation in steady frames (rule 11). Cache only public shape parameters/alpha coverage, never render text or underlying scene pixels into it, and define bounds, eviction and wiping/staging behaviour before adding it (rule 8). Keep any Vulkan work inside render (rule 9), with no unapproved dependency (rule 3).

#### 5. Distance functions in large rectangles: applies chiefly to plain fills, not rounded cards

**Evidence and reach:** `crates/framebind-render/shaders/quad.wgsl:50–54,62–68` runs the rounded-rectangle formula over **11,383,104.2 area / 98.437%**. Of this, plain opaque rectangles are 98.256% of the whole frame; the only rounded shape is the Back button, **20,910.0 area / 0.181%**, not a large card. The actual corner subset is smaller still, so even eliminating all Back-button work cannot save more than that area share.

**Fix, size, risks:** **small** for a zero-radius distance/coverage fast case, already included in lead 2; **medium** for a separate rounded-corner/interior geometry split. Prefer the former on this workload. A central strip can avoid the corner `length`, but still needs the original antialias and border-distance behaviour near straight edges, and a nine-slice adds geometry/batching complexity for at most 0.181% here. Keep coordinates/coverage identical, without seams under fractional scaling, and test asymmetric/clamped radii and borders first (rule 6). Use fixed/reused geometry, no frame allocations or scene-pixel cache (rules 11, 8); no reason to add unsafe outside render or a dependency (rules 9, 3).

#### 6. Relaxed precision: closed for the current WGSL → Naga SPIR-V path

**Evidence and reach:** `Cargo.lock:421–422` pins **Naga 30.0.1**. Its `src/back/spv/mod.rs:1001–1042,1055–1120` exposes no relaxed-precision writer flag/option, and its SPIR-V backend has no `RelaxedPrecision` emission. The WGSL attribute parser (`src/front/wgsl/parse/mod.rs:155–233`) has no such attribute; even GLSL precision hints carry a `TODO: Encode precision hints in the IR` (`src/front/glsl/ast.rs:343`). The fragment words produced by the current build contain **zero RelaxedPrecision decorations** for all five shaders. `framebind-render/build.rs:27–41,54–55` uses empty writer flags, only the SPIR-V Shader capability and validation capabilities for immediates.

**Fix, size, risks:** no small flag change exists here. The theoretical reach is all fragment arithmetic, **100%** of this frame, but **0% is eligible through an exposed relaxed-precision switch**. WGSL `enable f16` is a distinct real 16-bit type, not permission to execute f32 at relaxed precision; it needs shader/device capability work, and Naga's `src/back/spv/writer.rs:2072–2082` explicitly requires Float16. A writer fork, post-processing SPIR-V or explicit f16 path is **large** and outside this defect's first fixes. It risks clip-coordinate precision and visible shadow/AA differences, needs independent error/pixel tests and build/capability approval, and may need a new tool/dependency (rules 6, 3). It must not change allocation or secret-pixel handling (rules 11, 8), and any device/unsafe edits remain in render (rule 9).

#### 7. Whole-surface redraw: real, but not the first scroll fix

**Evidence and reach:** render area/scissor use the full extent (`crates/framebind-render/src/vulkan/frame.rs:259–278`), all scene batches are replayed (`:305–342`), and `PresentInfoKHR` carries no damage region (`:121–126`). This reaches the **entire 2,592,000-pixel surface** each submitted frame and all **11,563,852.9 clipped draw area / 100%** of this scene, even if only the footer changed. During a List scroll the 2,061,288.0-pixel list viewport (79.525% of the surface) changes, so a tiny-damage assumption does not hold.

**Fix, size, risks:** **large; defer**, as the brief requests. `VK_KHR_incremental_present` communicates present damage; it does not itself preserve swapchain contents or avoid shading. A real partial renderer needs damage propagation, per-swapchain-image validity/history (or a retained render target), preservation/load/layout rules, expanded text/blur/moved-element damage, and full redraw on creation/resize/out-of-date. Its metadata must be bounded/reused and it must request no frames at rest (rule 11). Retained pixels can include secrets and need an explicit clearing/lifetime design (rule 8); Vulkan unsafe contracts need review (rule 9), and dependencies need approval (rule 3). Tests first need alternating swapchain images, overlapping/repeated damage, deletion and resize, not just a single footer update (rule 6).

#### 8. Work at rest: no local reproduction, Pixel raw confirmation is missing

**Evidence and reach:** the new `App` test observes `None` from a subsequent frame after each measured settled state: **0 additional scenes / 0 area** locally. This does not prove the Android host submits zero frames on a phone. The **six** saved `benchmarks/results/android/raw/2026-11-21-pixel6-*.tsv` files contain only `battery`, `page:list` and `settled` scenarios; none contains a rest-only scenario or idle-frame measure. `...compose-page-list-b.tsv:12–14` has `rest_gaps=9`, `rest_ms_total=19910.37` and `rest_ms_max=2265.85` in one motion run, not a zero-frame rest-window count. Session 4's refresh-rate samples in `benchmarks/results/android/2026-11-21-pixel-6.md:122–126` describe display refresh, not app frame production.

**Fix, size, risks:** **not demonstrated; no scheduling change**. A maintainer-authorized future rest-only measurement is **small**; it closes this evidence gap without changing the renderer. Do not call a 60 Hz display or a gap between flings evidence that the app draws at 60 Hz or at 0 Hz. If a host scheduling defect is measured, retain a host-level no-submit-at-rest regression first and preserve the pinned allocation counts (rules 6, 11); no cache, new tool, dependency or unsafe is justified by this investigation (rules 8, 3, 9). No phone is used to resolve the gap here.

### Ranked first fixes, after maintainer approval

1. **Remove provably redundant background draws (lead 3).** Start with the exact clear-equivalent, full-coverage root case: **2,592,000 area / 22.415%** removed, drawing overdraw 4.461363× → **3.461363×**, small effort and no shader/unsafe change. Carefully extending the proof to the two navigation backgrounds reaches an upper bound of **7,211,268.1 / 62.360%**, medium effort; keep transition semantics. This is a better first measured reduction than a shadow cache.
2. **A coverage-preserving opaque rectangle path with no fragment discard (leads 1 and 2; lead 5's plain-rectangle fast case).** Medium effort; currently **98.256%** of clipped draw area is candidate geometry, though less remains after item 1. Exact clipping and AA-edge handling are prerequisites, not optional follow-ups. A six-run scissor split is feasible here; compare its CPU cost with vertex clamping. This removes unnecessary arithmetic/blending and permits opaque-GPU optimizations; the amount of energy saved is unknown without the battery test.
3. **Stop shading the fully covered parts of swipe backings (lead 3).** Medium effort; **up to 2,061,288.0 / 17.825%** of current draw area, with antialiased fringes and reveal/return/commit states preserved. Prefer explicit coverage/reveal bounds from existing inputs over a general-purpose occlusion engine. This saving overlaps the opaque-path opportunity, so do not add the percentages as independent gains.

No claim that these attain 0.2 mAh is made. Geometry removal drops this meter's area totals; changing only shader math, blending or the placement of clipping can leave the scene-area total unchanged. For those cases inspect generated shaders/pipeline routing and measure the same battery window and CPU/frame on the authorized phone. The two existing shader-layout suites validate ABI/layout, not pixel-identical rendering of every fractional clip/AA case; future fixes need coverage tests as well.

### Execution and validation

The existing brief serves as the plan for this investigation, not authorization for part two. No implementation spec for an optimization is added. The only departure from the assumptions is recorded above: the checked-in Pixel rows do not substantiate the stated rest-frame count, and the reproducible scene uses a host font/inset fixture rather than unrecorded device assets.

Final local checks:

- `cargo fmt --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- `cargo test --workspace`: **1,796 passed, 0 failed, 3 already ignored**, including doctests, allocation-count tests, render tests and both shader-layout suites. The existing ignored cases are two manual timing measurements and the system-emoji-font fixture. The final focused meter run passes all three new tests and reproduces the numbers above.
- The prescribed arm64-v8a NDK clippy command: pass.
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`: pass.
- `cargo deny check`: pass, `advisories ok, bans ok, licenses ok, sources ok`; existing duplicate-version warnings for `jni`, `jni-sys`, `syn`, `thiserror` and `thiserror-impl`.
- `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/measure-test.sh`, `scripts/compare-test.sh`, `scripts/check-size.sh`: pass. The first comparison-parser invocation timed out at 60 s; the complete rerun with a 180 s allowance passes. These parser suites replace `adb` with fakes and use no phone.
- Host and demo-plugin Kotlin unit-test command: pass (host tests up-to-date). `scripts/build-android.sh debug`: pass, `BUILD SUCCESSFUL in 52s`; nothing is installed or launched. Gradle prints its existing deprecation warning.
- Additional gallery-only `clippy::too_many_lines` check: pass, no warnings. An extra **global** audit with `-D warnings -W clippy::too_many_lines` fails on pre-existing layout/vendor functions, starting with `error: this function has too many lines (70/60)` at `crates/framebind-layout/src/flex.rs:294:1`, followed by existing 62/60, 75/60 and 67/60 layout functions and vendor cases. None is changed. This is separate from the prescribed clippy check, which passes.

Every Cargo command uses `CARGO_INCREMENTAL=0`. Host test/check/doc runs use an isolated target directory and `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` to limit disk use, with offline dependency resolution; Android's APK build uses its existing `android-dev` profile. These invocation settings change no repository build configuration. The isolated target directory, generated docs and logs are removed after recording these results, reclaiming about 2.3 GB. Existing shared build caches and unrelated work are not cleaned.

Device checks, actual Pixel font/insets, GPU invocation counters, visual comparison on a device and post-fix battery/CPU measurements are not verified, by instruction. No public API, build script, Gradle plugin or native twin changed, so their conditional regeneration/test steps do not apply.

## Part two: fixes 1 and 3

Built on 2026-11-22 after the maintainer approved ranked fixes 1 (the clear-colour backgrounds) and 3 (the swipe backings). Fix 2 (an opaque path with no fragment discard) is not built. No shader, Vulkan, build configuration or dependency change; no `unsafe`; no phone. Uncommitted.

### What is built

- **Fix 1 ([D-RENDER-12](../decisions.md#d-render-12)).** `Scene::set_clear_color` tells the scene the frame's clear colour. The scene keeps one bounding box of every primitive it accepted since its last `clear` (every kind and layer; a shadow by its blurred extent, a line by its feathered box). `push_quad` drops a quad filled with exactly the clear colour, opaque, with no border that shows, with no NaN radius, whose clipped extent does not meet that box. A dropped quad starts no layer and does not grow the box. `App::frame` takes `paint::clear_color` before the paint and passes it to `paint::paint`, which tells the scene first; the same value is `DrawnFrame::clear`. Hits, semantics, the focus ring and layout are unchanged.
- **Fix 3 ([D-VIEW-10](../decisions.md#d-view-10)).** `SwipeRow::backing(edge, role)`. With a backing the row comes in a box holding a canvas under the row; the canvas reads the content's x and paints the colour of the edge the content moved towards over the strip it uncovered, one physical pixel under the content's edge, held to the row, and nothing at x = 0. The gallery's List page calls it on both edges in Danger and drops its own always-painted backing element.

### The meter, before and after

One List scroll frame (1080 × 2400 px, scroll offset 72,036.25 dp), dark and light alike:

| | Quads | Glyphs | Quad area (px²) | Glyph area | Total area | Overdraw (surfaces on top of the clear) | Batches / clip runs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Before | 36 | 556 | 11,383,104.2 | 180,748.7 | 11,563,852.9 | 4.461363 | 2 / 6 |
| After fix 1 | 33 | 556 | 4,171,836.1 | 180,748.7 | 4,352,584.8 | 1.679238 | 2 / 5 |
| After fixes 1 and 3 | 22 | 556 | 2,110,548.1 | 180,748.7 | 2,291,296.8 | 0.883988 | 2 / 5 |

By category after both fixes: shell, navigator and page backgrounds 0 (was 3 quads, 7,211,268.1); swipe backings 0 at rest (was 11, 2,061,288.0); row fills 11, 2,061,288.0; dividers 10, 28,350.0; the rounded Back button 1, 20,910.0. The top of the list reads 22 quads and 477 glyphs over 2,261,353.1 px², 0.872436 surfaces (4.449811 before). These are areas, not energy: **the energy effect is not measured**; the next step is the same battery window on the Pixel 6.

### Execution notes

- **The trace before the fix.** A temporary print of the scroll frame's pushes (removed) showed the three backgrounds as the frame's first three pushes, before any glyph: the shell (full surface) and the navigator container and page (each 1080 × 2138.55 px from y = 126). The rule removes all three; the meter's drop of 7,211,268.1 px² matches the brief's figure.
- **Where the colour is told.** The brief proposed telling the scene before the paint walk. It is told inside `paint::paint` (a new `clear` parameter), so the second paint of a frame whose atlas repacked tells the cleared scene again; `Scene::clear` forgets both the colour and the box, so a recycled scene never carries an old frame's colour. Test: `a_repainted_frame_drops_the_clear_coloured_background_too`, seen failing with the colour told once before the first paint only.
- **The border rule, made exact.** "No visible border" is width 0, or a transparent border colour at a finite width. A negative width with a visible colour takes from the fill's coverage in the shader, and a NaN width or radius makes coverage undefined, so those are kept.
- **One bounding box.** The union is one box (constant room and time per push, no heap), so a background in a gap between two earlier draws is kept. Recorded by `what_was_drawn_is_kept_as_one_box_so_a_gap_between_two_draws_keeps_it`; it never drops a quad that could change a pixel.
- **Where the backing lives (departure).** The brief named a builder method on `swipe_row`. A canvas child of the row cannot draw the strip: the row's translation moves every child of the row, and a canvas is clipped to its own (moved) box, which never holds the strip. So a row with a backing is built inside a box, with the canvas as the box's first child and the row second; the box is laid out as the gallery's backing element was (the default style), and it is what the view returns. A row without a backing builds exactly as before, and `examples/widget-pack` has no swipe row. The canvas is hidden from accessibility services, so the List page's tree has the same nodes as before.
- **The seam.** One physical pixel (`1 / Env::scale` dp) under the content's edge, held to the row.
- **Not pixel-identical at rest (fix 3 only).** The old backing had the row's bounds, so at a fractional scroll offset a row's antialiased top or bottom edge blended over red; it now blends over the clear colour, and that faint red tint is gone. The Findings named this ("whole-backing deletion at fractional row edges is not a pixel-identical fix"); it is accepted as intended and not seen on a phone. Fix 1 has no such difference: a dropped quad was the clear colour over the clear colour.
- **The resisted edge.** The gallery's rows have a handler only towards the end; towards the start they resist up to 15%, and the old always-painted backing showed red there. The List page sets Danger on both edges so that stays.
- **Per-frame cost.** The canvas runs in each paint of each visible row and pushes nothing at rest. `a_swipe_backing_repaints_off_the_heap_at_rest_and_held_and_rests_without_frames` (the Android host's counting allocator) pins 0 UI-thread heap operations over 120 steady frames at rest (the path every List frame takes) and over 120 with the content held off its place, and no frame wanted once it is back; each window was seen failing (240 operations) with an allocation added to the paint. Against the old backing element, a backed row has one more element (the canvas, with its scope and tracker made at build) and one callback per paint; frame time is not measured (no phone).
- **Tests changed because the root's background is no longer a quad.** Each now reads `DrawnFrame::clear` or the remaining quads: `framebind-core` `paints_background_border_shadow_and_text_in_order`, `scale_multiplies_coordinates`, `dark_toggle_repaints`, `tap_on_element_removed_during_press_is_dropped` (now also checks the button's quad before the removal), `boxed_views_build`; the canvas tests' `drawn_quads` helper (used by eight tests), `an_empty_paint_draws_nothing`, `bad_geometry_is_dropped`; `an_icon_paints_one_tinted_mask_quad`, `an_icon_keeps_no_children_and_sits_in_its_content_box`; `framebind-android` `config_change_relayouts`, `insets_keep_content_off_the_system_bars`, `resize_forwards_only_changes_and_relayouts` (now checks the first card's landscape width, the layout fact the root quad stood for), `a_power_saving_change_wants_a_frame_and_redraws_what_reads_it` (its element is the root, so it reads the clear colour); `framebind-gallery` `gallery_builds_and_paints_at_phone_size` (every visible part, none skipped, lies in the safe area); `framebind-widgets` `dark_theme_switch_changes_colors_without_rebuild`. The meter test's ceilings are 22 quads and the areas above; its check that the drawn area exceeds one surface no longer holds and is replaced by "no backing at rest" and "row fills cover more than half a surface". The public-API lists of `framebind-render` and `framebind-widgets` are regenerated.
- **New tests**, each seen failing with its guard broken: `framebind-render` `scene/tests/clear_color.rs` (9 tests: dropped over nothing, kept over each earlier kind, kept beside or clipped away, the one-box case, kept across a new layer, kept for another colour, a translucent fill, a visible, negative or NaN border and a NaN radius, a transparent border dropped, nothing dropped without a colour, `clear` forgets both); `framebind-core` `tests/clear_color.rs` (the repainted frame); `framebind-gallery` `a_page_background_is_drawn_while_it_slides_over_another_page` (push and pop mid-slide keep it, rest drops it) and `a_list_row_shows_red_only_where_a_swipe_uncovers_it`; `framebind-widgets` `swipe/tests/backing.rs` (5 tests: at rest, mid-swipe towards each edge at scale 1 and 2.625, the return spring, the commit slide, the strip function's edges); `framebind-android` `host/tests/swipe_backing.rs`.
- **Left as found.** `bad_geometry_is_dropped` (87 lines) is over rule 19's 60 lines from before this change, which shortens it by 3 lines; its split belongs to the clean-up pass ([R-DX-8](../roadmap.md#r-dx-8-size-and-clarity-clean-up)). `paint::paint` is split in the review's fix round (below).

### Fix round after the review (2026-11-22)

The independent review found no critical or important issue; every minor finding is fixed:

- **Tests made stronger again.** `card_app` (`framebind-core` tests) puts a page in its own colour over the root, so `paints_background_border_shadow_and_text_in_order` again asserts a filled background quad first in paint order and `scale_multiplies_coordinates` again asserts `[0, 0, 800, 1600]` for an element filling the root at scale 2; `dark_toggle_repaints` asserts the clear colour changed. The Android host's `config_change_relayouts` and `insets_keep_content_off_the_system_bars` assert no full-surface quad, and `resize_forwards_only_changes_and_relayouts` asserts the landscape height through the home scroll view's accessibility bounds (seen failing with the host's viewport height set to its width). The meter asserts every category's count and area and the total within 1 px², so a change in either direction fails.
- **The surface itself.** No CPU rasteriser exists, and the Vulkan clear is recorded inside `unsafe` code that needs a device, so the strongest check is in the render crate: a reference compositor (`shown_at`: the clear colour converted as the pass converts it, then each batch in order) shows every pixel centre of a navigator mid-slide the same with and without the rule (`what_the_rule_drops_changes_no_pixel_of_the_reference`), and a root background alone leaves an empty scene whose every sampled pixel is the clear colour. The host's `FramePacket` carries that `clear` with its scene unchanged.
- **Guards with no test before:** the clip in the quad's area, `Bounds::covered` for a negative size, NaN and infinite bounds (NaN, or an infinite origin with an infinite size, is culled; an infinite size is dropped over nothing and kept over content), each seen failing with its guard removed. The swipe backing has a removal test (held and springing back: no panic, no strip, no frame after), a strip test at scale 3, and the host heap test holds both edges with the exact strip checked against the content's quad (seen failing with the start backing removed and with no seam). The removal test still passes with the ticker made never to stop, because removing the row disposes its ticker; no guard in the backing code is specific to removal, so it pins the framework's disposal for a backed row.
- **Cost and wording.** `push_quad` compares the fill with the clear colour first and computes the clipped area only on a match, so a quad of another colour, or any quad of a scene told no colour, costs one comparison; `place` is unchanged. Docs and comments as the review asked.
- **Rule 19.** `paint::paint` (262 lines with its signature before) is split by Extract Function with no behaviour change; the paint tests pass unedited and the heap counts stay exact. Lines with signature, after the re-review's naming pass: `paint` 60, `start_walk` 28, `culled` 10, `Painting::resume_put_off` 26, `paint_element` 39, `push_hit` 24, `note_ring` 10, `push_ring_left` 6, `paint_box` 31, `paint_text` 55, `paint_icon` 18, `paint_canvas` 14, `push_children` 34. The naming pass (rule 21, no behaviour change): `place` became `push_hit` and its result `Placed` became `PaintedBox` (no longer confused with `canvas::Place`); the element's box `own` is passed once instead of also living in `PaintedBox`; `culled` is one expression ending in `clip.is_some_and(..)`; the padding parameter is `padding_edges`; the ring note moved into `note_ring`; `Painting`'s scale field is `scale`, as `Tree::scale`. Two lines changed shape without changing behaviour: the step `match` became a `let ... else` (the enum has two variants), and the final ring push moved into `push_ring_left`. `SwipeRow::build` is 57 lines and not changed.
