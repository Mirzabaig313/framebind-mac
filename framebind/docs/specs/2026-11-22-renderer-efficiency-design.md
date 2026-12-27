# Renderer efficiency (design)

**Date:** 2026-11-22
**Status:** approved 2026-11-22 (the stage order, 0b's bound, the Arm tools, the battery time and the experiment support). Stage 0b is built and the default since 2026-11-28; stage 1 is built and the default since 2026-11-29; stage 2 is built and the default since 2026-11-30; stage 3 is built and paused in the Lab state (2026-11-30; the renderer work moves to CPU efficiency). An experiment: every stage is built behind a switch, proved pixel-identical, measured, and only then made the default (§7, §9).
**Surfaces:** `framebind-render` (scene cost, packing, shaders, Vulkan backend), `framebind-android` (options, frame report, lab switches), `framebind-core` (re-exports, `Env` report), `framebind-gallery` (scene set, lab page, meter). Kotlin: none.
**Read first:** [`../plans/2026-11-21-gpu-energy-investigation.md`](../plans/2026-11-21-gpu-energy-investigation.md) ("Findings"), [`../architecture.md`](../architecture.md) §7 and §14, [`../status.md`](../status.md) "GPU energy", [`../../benchmarks/results/android/2026-11-21-pixel-6.md`](../../benchmarks/results/android/2026-11-21-pixel-6.md).

Paths are relative to `framebind/`. Names marked **(proposed)** do not exist; every other code name was checked with `grep` on 2026-11-22. A claim about GPU hardware is marked **documented by** a source read for this spec (listed in §17), or **not confirmed**. **(inference)** marks a reading no source confirms. The maintainer's decisions are in §16, each with a recommendation. Facts about which phones support which Vulkan features belong to the GPU feature survey (`docs/specs/2026-11-22-gpu-feature-support.md`, another agent's file); this spec names only what each stage needs and checks at run time.

## 1. The problem and the numbers

### 1.1 Measured

On a Pixel 6 (Mali-G78, Android 17), release builds, one battery window per app (one minute of List flings, one minute at rest), batterystats read before and after with no reset:

| App | Whole phone's GPU part | The app's CPU part | Frames over the same motion |
| --- | --- | --- | --- |
| Gallery (Framebind) | 0.82 mAh | 0.147 mAh | 1,597 |
| Compose twin | 0.20 mAh | 0.225 mAh | 1,609 |
| Flutter twin (Impeller, Vulkan) | 0.13 mAh | 0.285 mAh | |

The frame count is equal, so the cost is per frame, in the drawing. The CPU part is the lowest of the three. The Pixel 6 is no longer available.

### 1.2 What one List frame draws today

From the retained meter (`crates/framebind-gallery/src/tests/gpu_energy.rs`), 1080 × 2400 px, scale 2.625, scrolled frame:

| What | Instances | Clipped area (px²) | Share |
| --- | ---: | ---: | ---: |
| Three backgrounds in the clear colour (shell, navigator, page) | 3 | 7,211,268 | 62.4% |
| Red swipe backings | 11 | 2,061,288 | 17.8% |
| Row fills | 11 | 2,061,288 | 17.8% |
| Dividers (quads) | 10 | 28,350 | 0.2% |
| Rounded Back button | 1 | 20,910 | 0.2% |
| Glyphs | 556 | 180,749 | 1.6% |
| **Total** | **592** | **11,563,853** | overdraw 4.46×, 5.46× with the clear |

### 1.3 What the two fixes in progress remove (assumption)

Another agent builds two scene-level fixes. This design assumes both land, and assumes they act as follows. Fix 1's uncommitted code was read (not built or run) on 2026-11-22: `Scene::set_clear_color` (a new public method) and `paints_nothing` in `src/scene.rs` drop an opaque quad in the clear colour with no visible border whose clipped extent meets nothing pushed before; its doc says a stack of such backgrounds is dropped whole. Fix 2's effect is assumed from its brief:

1. The `Scene` drops a quad in the clear colour when nothing is drawn under it this frame. Assumed effect: the shell background goes, then the navigator's (nothing is under it any more), then the page's. All 7,211,268 px² go.
2. `swipe_row` owns its backing and paints only the strip a swipe uncovers. Assumed effect at rest: all 2,061,288 px² of backing go.

The List frame left after both:

| What | Area (px²) | Share of draw |
| --- | ---: | ---: |
| Row fills (opaque, fractional top and bottom edges) | 2,061,288 | 90.0% |
| Glyphs (blended) | 180,749 | 7.9% |
| Dividers | 28,350 | 1.2% |
| Back button (rounded) | 20,910 | 0.9% |
| **Total** | **2,291,297** | overdraw 0.88×, 1.88× with the clear |

Two consequences shape this design:

- On the List, little hidden work is left after the fixes. A further gain there comes from the **cost per pixel** (blending, distance maths, the clip test), which an area meter cannot see. So the meter becomes a cost model with per-class weights (§9.1).
- Hidden-surface removal is argued from other app shapes (cards with shadows, sheets, dialogs, transitions), not from the List.

**Stage 0 starts with a re-measure** of the List and of the scene set (§8) on top of the two fixes. If the fixes act differently from the assumption above, the numbers in §7 are recomputed before any later stage is built.

### 1.4 What the renderer does per pixel today

| Fact | Where |
| --- | --- |
| Every pipeline blends premultiplied over (`ONE`, `ONE_MINUS_SRC_ALPHA`) | `src/vulkan/pipelines.rs`: `premultiplied_over`, used by every `create_pipeline` |
| Every fragment shader tests its instance's clip and may `discard` | `shaders/common.wgsl`: `outside_clip`; each `fs_main` |
| Every quad runs the rounded-rectangle distance, even with radius 0 | `shaders/quad.wgsl`: `rounded_rect_distance`, `fs_main` |
| `local` (position against the rectangle's centre) is interpolated from the vertices | `quad.wgsl` and `shadow.wgsl`: `vs_main` |
| One render pass, colour only, `load_op` CLEAR, `store_op` STORE, initial layout UNDEFINED, no depth | `pipelines.rs`: `create_render_pass` |
| The scissor is the whole surface and never changes | `src/vulkan/frame.rs`: `begin_frame_commands` |
| The whole surface is drawn every frame; present carries no damage | `frame.rs`: `draw_batches`, `present` |
| Nothing in paint snaps to pixels; glyphs snap inside `framebind-text` | `crates/framebind-core/src/paint.rs` module docs; `framebind-text/src/layout.rs` |
| Scroll and swipe translations are not rounded, so fractional edges are the normal case | no rounding in `framebind-widgets/src/scroll*`, `swipe*` |
| The footer's `gpu … ms` is **CPU** time on the render thread to upload, record and submit, not GPU time | `framebind-android/src/host.rs`: `stats_text`; `framebind-render/src/backend.rs`: `FrameStats::record_and_submit_us` |
| Shaders are WGSL compiled by naga 30.0.1 at build time; no relaxed precision is reachable | investigation, lead 6 |

A zero-radius quad's coverage is exactly 1 only for pixels whose centre lies at least half a pixel inside every edge: `outer = clamp(0.5 - d, 0, 1)` reaches 1 only at `d <= -0.5`. For a rectangle from `x0` to `x1`, those are the pixel columns `ceil(x0)` to `floor(x1) - 1`, the pixels wholly inside it. Every other covered pixel is a partial edge pixel.

## 2. Goals and non-goals

### 2.1 Goals

1. Cut the GPU cost per frame for many app shapes, not only the List: long lists, card feeds with shadows, stacked sheets and dialogs, text-heavy pages, forms, pages where only a spinner or caret changes, full-screen transitions.
2. **The same pixels.** Every stage is pixel-identical to the renderer before it, proved on the host and on the phone (§5). One stage, 0b, is allowed a bounded difference, which the maintainer accepts or refuses (§16, question 2).
3. Rule 11 holds: zero UI-thread heap operations per steady frame, no frame at rest; the render thread's steady heap test stays exact.
4. CPU per frame stays at or under today's (the CPU lead over Compose is kept).
5. Memory: no stage adds more than 0.5 MiB of settled memory on the test phone unless the maintainer accepts its stated cost (the settled budget is 3 MB of slack).
6. Each stage carries over to a future Metal backend or says why not (§14).
7. App developers can switch each stage on or off before it is the default, and read the numbers for their own screens (§10).

### 2.2 Non-goals

- Relaxed precision or `f16` shaders (closed by the investigation, lead 6).
- A new shading language, a runtime shader compiler, or any new dependency.
- Composition changes: the layer already goes to the hardware composer as opaque.
- Changing the look. A visible change (for example snapping scroll offsets to whole pixels) is a separate decision (§16, question 1).
- The optional advanced GPU track (custom shaders, custom surfaces, games): another agent's spec. §12 names the hooks this design keeps room for.

## 3. What each GPU family needs for its own hidden-surface removal

| Family | Mechanism | What it needs | Source |
| --- | --- | --- | --- |
| Arm Mali (G78, G720) | Early ZS test; Forward Pixel Kill (FPK): an in-flight fragment is killed when a later fragment at the same position writes opaque data | FPK triggers on a later **opaque** write. Discard, alpha to coverage or shader depth writes send a quad to the late ZS path, and FPK is off with late ZS | Opaque trigger and in-flight kill: documented by Arm ("Killing pixels", 2013). Discard and late ZS: Arm community forum answers, seen as search excerpts only: **not confirmed** from a page read. Whether blending alone stops a fragment from being an FPK occluder: **not confirmed** (the investigation cites Arm's draw-order page saying so; that page returned no text here). Whether FPK works with no depth attachment: **not confirmed** |
| Arm Mali, 2D content | Depth test with layer order as Z | Split each sprite into an opaque region (only fully opaque pixels) and a transparent region; draw opaque regions front to back with depth test and write, then transparent regions back to front with depth test and no write. Arm reports the same image with about 35% fewer fragment threads in its test scene | documented by Arm ("Mali Performance 7: Accelerating 2D rendering") |
| Arm Mali, newer | Fragment Prepass | Mali-G725, G625 and Immortalis-G925; not the G78 or G720 | documented by Arm (Fragment Prepass blog, title and excerpt; body not read): **not confirmed** beyond the GPU list |
| Arm Mali | Transaction Elimination (TE): a tile whose content matches memory is not written | A swapchain image counts as "safe" even when transitioned from UNDEFINED; other images through UNDEFINED invalidate signatures | documented by the Vulkan Samples "Layout transitions" page. Which Mali GPUs have TE: **not confirmed** |
| Qualcomm Adreno | Low-resolution Z (LRZ), built during binning | Being a low-resolution depth buffer, it needs a depth attachment and depth test (inference; the page does not say so in words). It cannot be used when late Z is required. Discarding draws do not feed LRZ during binning | documented by the Mesa freedreno LRZ page (reverse-engineered), except where marked inference. Qualcomm's own guide: **not confirmed** (search excerpts only) |
| Imagination PowerVR | Tile-based deferred rendering with hidden-surface removal (HSR) | HSR removes opaque overdraw regardless of submission order; blended elements still cost (1.2 coloured fragments per pixel in the guide's example, blamed on blended UI). Discard: "Do not use discard" is a separate rule of the guide, not read | documented by Imagination ("Hidden Surface Removal Efficiency"). Need for a depth buffer: **not confirmed** |
| Apple GPUs | TBDR with HSR | Opaque first, then alpha test or discard, then translucent; opaque meshes need no sorting among themselves | Apple WWDC20 sessions on Apple GPUs (10631, 10632) and the TBDR article, seen as search excerpts: **not confirmed** from a page read |

What every family agrees on (inference from the rows above): the content that hidden-surface removal can remove is **opaque, not blended, not discarding**. Today the renderer has none. A depth test is the one mechanism that works on all four families; Mali and PowerVR also remove some overdraw without it, in ways this spec cannot confirm for this renderer.

## 4. Candidates

Each candidate: what it is, the gain, the app shapes it helps, cost and risk, memory, how it interacts with the others, and Metal.

### 4.1 An opaque path

**What.** A pipeline with blending off, no `discard`, no distance maths: the fragment shader returns a flat colour. It draws the **opaque interior** of every quad whose fill is fully opaque after opacity: the integer pixel rectangle whose pixels are wholly inside the quad, inset by the border width and kept clear of the corner radii, then intersected with the clip (§6.2). The rest of the quad (its edge pixels, its border band, its corners) is drawn by the existing quad shader as up to four **strips**.

**Why the pixels stay the same.** In the interior the existing shader computes `d + max(bw, 0) <= -0.5` (`bw` the border width), so `outer = inner = 1` and the output is `fill * 1 + border * 0 = fill`, with alpha 1, so the blend gives `src + dst * 0 = src`. The flat shader writes the same `fill`. A margin of 1/64 px keeps rounding from moving `d` across `-0.5` (§6.2). Edge pixels keep today's partial coverage because the strips are today's shader on today's instance.

**The alternative, routing only pixel-aligned quads.** Scroll offsets are fractional (§1.4), so on a moving list almost no quad is pixel-aligned. Rejected as the only rule; it is the special case where the strips are empty.

**Gain.** On the post-fix List, the row fills' interiors are about 98.8% of their area (at most one partial pixel row at each row edge: 11 rows × 2 × 1,080 px ≤ 23,760 px²). So about 89% of the draw area moves from "blended, distance, clip test" to "opaque, flat". The saving per pixel is not known until the weights are calibrated (§9.1). It also makes every opaque pixel a candidate for the GPU's own culling (§3).

**App shapes.** All: lists, cards (interior), sheets, dialogs' panels, buttons with solid fills, page and bar backgrounds that are not in the clear colour.

**Cost and risk.** Medium. The packer splits quads on the render thread, writing straight into the ring (no heap). Risks: a wrong interior changes pixels (caught by §5); instance counts grow (one quad becomes up to five instances), which reaches `RING_BYTES` sooner; a separate pipeline adds a pipeline switch per layer.

**Memory.** None beyond the ring's existing 4 MiB; the opaque instance is 32 bytes (§6.3), smaller than a quad's 96.

**Interactions.** Needs position-derived coordinates and integer clipping (§4.3, stage 0b and 1) so the strips draw exactly their pixels. Overlapping quads in one batch cannot keep painter's order when interiors and strips are drawn as two groups, so the opaque path ships with an ordering rule: depth (§4.2a) or, without depth, run splitting (§7, stage 2). It is the input of hidden-surface removal (§4.2).

**Metal.** Carries over: a render pipeline with blending off and a flat fragment function.

### 4.2 Hidden-surface removal for opaque content

Three options.

**(a) A depth attachment.** Each primitive gets a depth value from its paint order (later is nearer). Pass A draws every opaque interior front to back with depth test and write. Pass B draws everything else (strips, glyphs, lines, shadows, translucent quads) in today's order with depth test on and depth write off. A blended fragment under a later opaque interior fails the depth test before it is shaded. This is Arm's documented 2D method (§3), and the one mechanism every family in §3 supports.

Why the pixels stay the same: painter's order gives, at each pixel, the last opaque fill and then every blended primitive after it, in order. Pass A leaves the last opaque fill (the nearest), pass B draws only the blended primitives with a later sequence number, in order. The same blends happen in the same order.

**(b) CPU-side occlusion in the scene.** Drop an instance wholly inside a later opaque cover. Exact only for whole instances; partial cover needs splitting. It saves instance upload and vertex work too. A bounded version (the K largest later covers, `K` a named constant, for example 16) costs O(n · K) per frame on the render thread with no heap.

**(c) Rely on each GPU's own removal.** With §4.1 in place, Mali's FPK and PowerVR's HSR see opaque content. But Adreno's LRZ needs a depth attachment, FPK's behaviour without depth is not confirmed, and blended content under opaque content is not removed by any of them in painter's order (inference).

**Gain.** On the post-fix List: about nothing (no hidden opaque left). On a card feed: the middle of every card's shadow. A shadow quad of a 358 × 120 dp card with blur 8 dp and offset 2 dp (`raised_shadow_style`) covers 406 × 168 dp; the card covers 358 × 120 dp of it, about 63%, and the shadow shader is the costliest per pixel. On a dialog: the scrim and page content under the dialog panel. On an opaque sheet: everything under it. On a transition with an opaque incoming page: the covered part of the outgoing page.

**Cost and risk.** Medium to large. A second render pass layout (colour plus depth), framebuffers with the depth view, per-instance depth for quads (in the existing padding, no stride change), batch depth for glyphs through push constants, a reverse-ordered opaque array. Risk: depth precision (16 bits allow 65,535 sequence numbers; a frame with more falls back to painter's order for that frame, `MAX_DEPTH_SEQUENCE` (proposed)); risk that the GPU runs the depth test late because a pass B shader discards (stage 1 removes discard first).

**Memory.** One depth image per frame in flight. As a transient attachment with lazily allocated memory and `store_op` DONT_CARE it needs no physical memory on a tiler (from the Vulkan definition of lazily allocated memory; whether a given driver backs it with none: **not confirmed**, measured in stage 2). Without that memory type: 2 × D16 = 2 × 6.7 MiB on the Poco (1268 × 2756 × 2 bytes each), far over the budget, so such a device uses stage 2's fallback without depth (§7, §16 question 9).

**Interactions.** Needs §4.1 (an opaque path to write depth), and §4.3 (no discard in pass B shaders so early tests stay early). Option (b) can follow as a cheap addition; it is not needed for correctness.

**Metal.** Carries over: depth textures with memoryless storage on Apple GPUs (inference from Metal's storage modes; not confirmed for every device), the same two passes.

**Recommendation:** (a), with (b) as an optional later step.

### 4.3 No fragment `discard`

**What.** Remove the clip test from the fragment shaders. Two ways to clip without it:

- **Integer scissor per clip run.** `outside_clip` keeps pixel `n` when its centre `n + 0.5` is in `[clip.x, clip.x + clip.w)`, so the kept columns are `ceil(clip.x - 0.5)` up to (not including) `ceil(clip.x + clip.w - 0.5)`: an integer scissor matches it exactly. One `cmd_set_scissor` and one draw per run (6 runs on the List).
- **Vertex clamping to the same integer rectangle.** The vertex shader clamps each corner of the quad to the snapped clip rectangle. A clamped edge lands on an integer, which the rasteriser's sub-pixel grid holds exactly, and no pixel centre lies on an integer, so no tie rule or snapping can flip a pixel. An edge of the quad inside the clip keeps its own (fractional) coordinate, as today. The set of covered pixels is exactly today's set minus the pixels the fragment test discards.

Vertex clamping changes where `local` (and a glyph's atlas coordinate) is interpolated from. So the shaders first compute those values from `@builtin(position)` and flat inputs instead of interpolating them (stage 0b): then each pixel's value depends only on its position, and clamping changes only which pixels are drawn.

**Choice.** Vertex clamping for quads, shadows, glyphs and colour glyphs: it costs no extra draws and it is what the opaque path's strips need anyway (a strip is the quad clamped to the strip's rectangle). Lines are rotated quads; an axis-aligned clamp cannot express their clip. A line whose extent lies inside its clip needs no clip; a line that crosses its clip keeps the fragment test in a `line_clipped` pipeline (proposed), drawn in pass B where it hides nothing anyway.

**Gain.** Removes the clip comparisons from every fragment, and the fragments outside their clip (372,920 px², 3.1% on today's List). Makes early tests and FPK possible for every shader but the clipped line (§3).

**App shapes.** All; most where clips cut a lot (scroll views, fields, nested clipping).

**Cost and risk.** Small to medium. Shader changes in all five shaders, the snapped clip computed on the CPU (packer) or in the vertex shader. Risk: glyph sampling with a position-derived coordinate picks another texel for a scaled colour glyph (stage 0b's tolerance covers it).

**Memory.** None.

**Metal.** Carries over (vertex function arithmetic; Metal has scissor rectangles too).

### 4.4 Cheaper shader variants

- **Zero-radius quads.** Part of §4.1: their interiors go to the flat shader. Their strips keep the general shader, which is exact and covers a few percent of their area.
- **Rounded quads with corner-only distance work (nine-slice).** §4.1's interior already keeps the distance maths out of the middle band. A full nine-slice (corner squares only for the distance) adds geometry for the edge bands, which on cards are a small share (inference). Not a stage; revisit if the card-feed scene shows the strips of rounded quads as a large class.
- **Shadows.** The middle of a shadow under an opaque card is removed by §4.2 (the hollow shadow comes free). What remains is the fringe: a band about `3σ + |dy|` wide around the card. A cache of blurred shape profiles (keyed by radius and sigma, shape only, no user content) replaces the erf and exp maths with texture reads. Medium cost. Stage 4, conditional on the card-feed scene's measured fringe cost after stage 2.

### 4.5 Partial redraw

**What.** Redraw only what changed. Four parts:

1. **Damage from the scene, not from the tree.** The render thread keeps one 64-bit hash per packed instance of the last frame (its kind and its bytes, which hold the clip) and its extent (four `u16`, since a surface side is at most `MAX_DAMAGE_SURFACE_PX`, 16,384) in two fixed arrays (`MAX_DAMAGE_INSTANCES`, 16,384 entries each: 128 KiB of hashes and 128 KiB of extents, 256 KiB). The old extent is kept because a hash alone cannot say where a moved instance was. The new frame's instances are hashed in draw order and compared by draw position. Damage is the union of the old and new extents of instances that differ. A changed instance count with a difference before its end, an atlas upload in the frame, a new clear colour, a resize or a new swapchain mean full damage. No change to the core, the paint walk or the widgets.
2. **Buffer age.** The acquired swapchain image holds the frame drawn into it some frames ago. The backend records, per swapchain image, the frame number it last drew; the region to draw is the union of the damage of every frame since (a small ring of damage rectangles, `DAMAGE_HISTORY` (proposed), at least the swapchain's image count). Past the history: full damage.
3. **Drawing.** A second render pass with `load_op` LOAD and initial layout PRESENT_SRC, render area and scissor set to the region. Every batch is still issued; the binning stage drops primitives outside the scissor (inference about cost).
4. **Present.** `VK_KHR_incremental_present` passes the region to the presentation engine when the device has it. Its rectangles are "a rectangle of the given image that has changed since the last image was presented to the given swapchain" (documented by the Vulkan reference page); what Android's compositor does with them on a given phone is **not confirmed**.

Whether a Vulkan swapchain image keeps its content between present and the next acquire on Android is **not confirmed** here. Stage 3 checks it on the phone first (a marker drawn, the image re-acquired, read back in the lab), and keeps full redraw on a device where the check fails.

**The alternative, a retained offscreen target.** Draw the damage into a full-size image kept between frames, then copy the whole image to the swapchain each frame. It costs 14 MB on the Poco (one full-surface image, priced in `vulkan/select.rs`) and a full-surface copy per frame, which costs about as much as redrawing a simple screen (inference). Rejected.

**Gain.** For pages where a spinner, caret or footer changes: a 48 × 48 dp spinner is 156 × 156 px on the Poco, 0.7% of its 3,494,608 px. For a scroll or transition: nothing (the damage is the viewport). Arm's TE (§3) already skips writing unchanged tiles on Mali, so the extra gain of partial redraw there is the shading, not the write (inference).

**App shapes.** Spinners, progress bars, carets, clocks, live counters, the footer line: every app with a small moving part while the rest stands still.

**Cost and risk.** Large. Risks: a missed damage source shows stale pixels (the full-damage rules above and §5's sequence tests guard it); per-image history bugs on rotation and resize.

**Memory.** 256 KiB: 128 KiB of hashes and 128 KiB of extents, and a few hundred bytes of history.

**Wiping.** No new retained pixels: the swapchain images exist today and hold old frames today. Outside the damage, every image holds exactly what the current scene shows. A secret that leaves the screen is a changed instance, so its region is damage.

**Metal.** The damage computation is platform-neutral and lives outside `vulkan/`. Whether `CAMetalLayer` drawables keep content between frames is **not confirmed**; a Metal backend may keep full redraw.

### 4.6 Layer caching

**What.** Render a subtree that moves but does not change (a scrolling list body, a page sliding in a transition) into an offscreen image once, then draw that image moved each frame.

**Gain.** Only where drawing the content costs more than sampling a texture of the same area: shadows, many glyphs, future blur. After stages 1 and 2, a list body costs about one surface of flat opaque fill plus a few blended glyphs, about what one texture read over the same area costs (inference); the gain is small or negative. Transitions: two full-screen layers.

**Cost and risk.** Large. Each full-screen layer is 14 MB on the Poco, over the memory goal. It holds rendered user content, possibly a revealed secret, so it needs a byte bound, a wipe (a clear before free), drops on background, lock and memory trim, and no caching of a subtree with a field where `InputKind::holds_secret` is true (rules 8, 36, 37).

**Verdict.** Not built. Revisit when blur or other costly effects exist (D-IOS-17, step 3), with the scene set showing a measured gain.

**Metal.** Would carry over; no reason to build it there either.

### 4.7 Other findings in the code

| Item | Finding | Verdict |
| --- | --- | --- |
| Colour load and store | CLEAR and STORE are right for a presented image; the swapchain image through UNDEFINED is "safe" for TE (§3) | Keep. Never clear with a full-surface draw (fix 1 removes the last one) |
| Depth attachment ops | none today | Stage 2: CLEAR, DONT_CARE, transient, lazily allocated |
| Precision | closed (naga 30.0.1 emits no `RelaxedPrecision`) | No work |
| Instance sizes | `QuadInstance` 96 bytes, `GlyphInstance` 64 bytes, written per frame into a host-visible ring | Fine; the opaque instance is 32 bytes |
| Pipeline switches | one per batch kind change; stage 1 adds `line_clipped`, stage 2 the opaque pipeline | Fine |
| Present mode | FIFO, no frame at rest | Keep |
| Footer label | `gpu … ms` is CPU time | Rename to `render`, add the real GPU time from timestamps (stage 0, §16 question 6) |

### 4.8 Comparison

| Candidate | Gain (post-fix) | Helps | Cost | Risk | Memory | Needs | Metal |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4.3 No discard (vertex clamping) | outside-clip fragments; enables early tests everywhere | all | small to medium | low | none | 0b | yes |
| 4.1 Opaque path | about 89% of List draw area becomes flat opaque; per-pixel saving to calibrate | all | medium | medium | none | 4.3, and 4.2a or run splitting (stage 2) | yes |
| 4.2a Depth HSR | about 0 on List; about 63% of each card shadow; content under sheets and dialogs | cards, sheets, dialogs, transitions | medium to large | medium | 0 with lazily allocated memory, else 13.3 MiB | 4.1, 4.3 (same stage as 4.1) | yes |
| 4.2b CPU whole-instance culling | upload and vertex work of hidden instances | sheets, stacks | small | low | none | 4.1 | yes (platform-neutral) |
| 4.5 Partial redraw | about 99% of fragment work on spinner and caret frames | small moving parts | large | medium | 256 KiB | none (independent) | partly |
| 4.4 Shadow profiles | shadow fringe ALU | card feeds | medium | low | ≤ 128 KiB | 4.2a | yes |
| 4.6 Layer cache | small or negative after 4.1 to 4.3 | costly static content | large | high (secrets, memory) | 14 MB per full-screen layer | none | yes |

## 5. Pixel identity: definition and proof

**Definition.** Two renderers are pixel-identical on a scene when the presented images are equal byte for byte (R8G8B8A8 sRGB) on the same device.

**Existing infrastructure.** `tests/shader_layout.rs` and `src/vulkan/pipelines/tests.rs` check the WGSL inputs against the Rust structs, not pixels. `src/instances/tests.rs` holds a CPU replica of `line.wgsl` with a test that fails when the shader's source changes (`the_cpu_replica_matches_the_shader_source`). No rasteriser runs on the host. `screenshots/` is empty. No GPU runs in the tests.

**Missing, and added in stage 0 (proposed):**

1. **A CPU reference renderer** (test code): replicas of the five shaders' fragment maths, following the line replica's pattern, each guarded by a source snapshot test; a rasteriser that covers a pixel when its centre is inside the (clamped) rectangle; premultiplied-over blending in `f32`; sRGB encoding to 8 bits. It renders a scene twice: through today's path (painter's order, fragment clip test) and through the stage under test (opaque interiors, strips, clamping, depth order). The two images must be equal. This proves the **routing logic** (interiors, strips, clamps, depth order) phone-free. It does not prove the GPU's arithmetic.
2. **Scene fuzzing**: seeded random scenes (fractional rectangles, radii, borders, opacity, nested clips, overlapping kinds) through the same comparison, 10,000 cases per run, with a fixed seed list kept for regressions.
3. **A device readback check** (lab only, in the gallery's lab page, §8): the backend renders a scene into two offscreen images (format of the swapchain), once with the stage off and once on, copies both to host buffers, compares them, logs `identity scene=<n> differing=<count> max_delta=<d>` (numbers only), and wipes both buffers. This proves the GPU's rasterisation and blend arithmetic agree.

**Stage 0b's tolerance.** Computing `local` from the position instead of interpolating it changes values by rounding. It is the one change measured against the current renderer with a tolerance: the readback reports the differing pixels and the largest channel difference; the maintainer accepts or refuses (§16, question 2). Every later stage is compared against stage 0b, byte for byte, with no tolerance. In 0b the glyph shaders stay on position coordinates, because stage 1's clamping needs them, and that rests on a precondition: a glyph's bounds are whole pixels and 1:1 with its atlas texels, so each pixel centre is the middle of a texel and no rounding can change the texel it reads. The framework's text layout guarantees it (`push_glyphs` in `framebind-text/src/layout.rs` floors the pen position and adds whole-pixel bearings, and the icon path rounds); a glyph pushed by hand at a fractional origin can have a texel edge under a pixel centre, and the two routings can then pick different texels.

## 6. Recommended architecture

### 6.1 The frame, after every stage

```
Scene (UI thread, unchanged API)
  │
  ▼  render thread: pack (no heap; writes straight into the ring)
  ├─ opaque interiors   → opaque array, reverse paint order, each with its sequence number
  ├─ everything else    → today's arrays, today's order; a quad with an interior becomes ≤ 4 strips
  ├─ cost accumulators  → when the frame report is on (§10.2)
  └─ instance hashes    → damage region (stage 3)
  │
  ▼  one render pass: colour (CLEAR, or LOAD within the damage) + transient depth
  ├─ pass A: opaque pipeline, front to back, depth test and write, blend off, no discard
  └─ pass B: today's batches in today's order, depth test, no depth write,
             vertex clamping instead of discard (lines crossing a clip: line_clipped)
  │
  ▼  present (with damage rectangles when incremental present exists)
```

The paint walk and every widget stay as they are; the `Scene` API gains only `Scene::cost` (beside fix 1's `Scene::set_clear_color`). All new work is on the render thread, so rule 11's UI-thread count is untouched by construction.

### 6.2 The opaque interior and the strips

For a quad with fill alpha 255 after opacity, coordinates within `OPAQUE_COORD_LIMIT` (proposed, 16,384 px), and border alpha 255 or border width 0:

- `ε = 1/64` px (proposed `INTERIOR_MARGIN`). Within the coordinate limit an `f32` resolves far finer than ε, so `d` computed by the shader cannot cross `-0.5` for a pixel claimed as interior (the rounding bound, a GPU's `length` included, is in `src/pack/opaque.rs`).
- Interior columns: from `ceil(x0 + bw + ε)` to `floor(x1 - bw - ε)` (exclusive), rows likewise, where `bw` is the border width. With a radius `r` (the largest of the four, limited as the shader limits it), the interior is the larger of the two bands that avoid the corners: the full-height band for a wide quad and the full-width band for a tall one. The full-width band insets its columns by `bw` and its rows by `max(bw, r - 1/2)`, measured from the pixel's edge (its centre lies half a pixel further in); the full-height band is the other way round.
- Intersected with the snapped clip (§4.3). An interior under 256 px is dropped (Arm's rule of thumb for small opaque regions, §3); the quad then draws whole, as today.
- Strips: the quad's covered area (the pixels whose centre it holds, within the snapped clip) grown by one pixel on every side, held to the snapped clip and the surface, minus the interior, as up to four rectangles (top, bottom, left, right), each drawn as the original instance clamped to the strip. The growth is for the device: it snaps vertices to a sub-pixel grid, so a left or top edge just past a pixel centre can cover that pixel, which a strip cut at the exact covered area would lose.

**Correction (2026-11-25, stage 2 task 2):** this section first said the interior is "the horizontal band for a wide quad" with rows inset by `r + bw`, said strips were cut at the covered area, and gave the interior's `d` as at most -0.5 in §4.1 without the border width. The built rule is the text above: the band is chosen by pixel count (a wide quad gets the full-height band), the inset is `r - 1/2` from the pixel's edge, the strips are grown by one pixel, and `d + max(bw, 0) <= -0.5`. The rounding bound is in the module doc of `src/pack/opaque.rs`: about 1/128 px, half the margin, including a GPU's `length`.

A CPU test evaluates the quad shader's replica at every claimed interior pixel of the fuzzed scenes and asserts `outer == 1.0 && inner == 1.0` exactly.

### 6.3 New and changed types (all crate-private unless marked public)

| Type or item | Where | What |
| --- | --- | --- |
| `OpaqueInstance` (proposed) | `src/instances.rs` | `rect: [u16; 4]` (integer px, the surface fits in 16 bits), `fill: [f32; 4]` (the same linear premultiplied value as the quad's), `seq: u32`, padding: 32 bytes |
| sequence number in `QuadInstance`, `ShadowInstance`, `LineInstance`, `ColorGlyphInstance` | `src/instances.rs` | in the existing `_pad`, no stride change. Glyph batches take theirs from the push constants (`GlyphInstance` has no padding; a glyph batch never needs to be ordered against itself for depth, inference checked by §5) |
| push constants | `shaders/common.wgsl`, `PUSH_CONSTANT_BYTES` | 16 → 32 bytes: adds the batch's sequence base (Vulkan's minimum push constant size is 128 bytes) |
| `opaque.wgsl`, `line_clipped` variant | `shaders/` | flat colour, depth from `seq`; the line shader with the clip test |
| `pack` split | `src/vulkan/ring.rs` → `src/pack.rs` and `src/pack/opaque.rs` (proposed, platform-neutral) | interiors and strips, cost accumulators, hashes |
| `depth.rs` | `src/vulkan/` (proposed) | transient depth images, the depth render pass, framebuffers |
| `damage.rs` | `src/` (proposed, platform-neutral) | hashes, history, region |
| `timing.rs` | `src/vulkan/` (proposed) | timestamp query pool |
| `FrameCost` (proposed, public) | `src/cost.rs` | area per class, counts; `Scene::cost(surface)` (proposed, public) |
| `RendererOptions`, `Stage`, `Switch` (proposed, public) | `src/options.rs` | §10.1 |

## 7. Stages

Each stage: built behind its switch (`Stage::…`, §10.1), off by default; proved (§5), measured (§9), then made the default by a maintainer decision.

### Stage 0: measure and prove (no behaviour change)

- **0a. Meter and reference.** Re-measure the List on top of the two fixes (§1.3). Move the meter's area arithmetic into `framebind-render` as `Scene::cost` (proposed, public; §10.2) with the classes of §9.1. Build the scene set (§8). Build the CPU reference renderer and fuzzing (§5). Add GPU timestamps (§9.3) and the frame report (§10.2). Rename the footer's `gpu` to `render` and add the GPU time when known. Log the GPU's name and driver version on the existing `vulkan=` line (`VkPhysicalDeviceProperties::deviceName`; a hardware name, not user data), so the Poco's GPU is read from the phone, not from a web page.
- **0b. Position-derived coordinates.** `quad.wgsl`, `shadow.wgsl`, `glyph.wgsl`, `color_glyph.wgsl` compute `local` and atlas coordinates from `@builtin(position)` and flat inputs. Measured against the current renderer with the tolerance of §5.
- **Gain:** none by design. It makes every later stage provable.
- **Tests:** snapshot tests of the shader replicas; the reference renderer's own tests (hand-computed small scenes, as the meter's clipping fixture); the timestamp path's pure parts (query result decoding) without a GPU.
- **Risks:** the readback harness is new `unsafe` Vulkan code in `framebind-render` (rule 9), lab only.

### Stage 1: no discard (vertex clamping)

- **Changes:** `common.wgsl` (snapped clip function), the four shaders' `vs_main` (clamp) and `fs_main` (no clip test), `line_clipped` pipeline in `pipelines.rs`, `frame.rs` routing lines by whether their extent is inside their clip.
- **Gain by the model:** removes outside-clip area (3.1% of today's List) and the clip ALU on 100% of fragments; enables early tests for all but clipped lines.
- **Risks:** the integer snap formula at clip edges exactly on a half pixel; empty intersections (a quad clamped to nothing draws zero area, which a degenerate strip handles).
- **Tests:** fractional and half-pixel clip edges, empty and disjoint clips, nested clips, negative sizes, each through the reference comparison; the fuzz set.
- **Measurement:** §9; target scenes: all.

### Stage 2: the opaque path with depth ordering (opaque path and hidden-surface removal together)

**Why the two ship together.** Quads in one batch overlap (a card over a page fill, a button over a card). With interiors in one draw and strips in another, painter's order breaks: drawing interiors first lets an earlier quad's strip blend over a later quad's interior; drawing strips first lets an earlier interior cover a later strip. Either changes pixels. Depth ordering fixes both by construction (§4.2a). So the opaque path is one stage with its ordering rule:

- **With depth** (the device has a lazily allocated memory type and D16): pass A draws every interior front to back with depth test and write; pass B draws everything else in today's order with depth test and no write. This also removes hidden work (§4.2), so hidden-surface removal comes in the same stage.
- **Without depth** (fallback, proposed): painter's order with run splitting. Inside a quad batch, a run draws its interiors, then its strips; a run is valid when no strip of an earlier quad in it overlaps an interior of a later quad. The packer keeps the strips of the current run in a fixed list (`MAX_RUN_STRIPS` (proposed), 64) and tests each new interior against them exactly; on an overlap or a full list, the run ends. On a list of rows the strips (one partial pixel row at each row edge) do not touch the next row's interior, so runs stay long (inference, checked on S1 by the meter's draw count). No hidden work is removed in this mode. **Corrected 2026-11-26 (stage 2 task 4):** each piece enters the run's list cut to the pixels its quad can write (its bounds snapped out to whole pixels, within its snapped clip). Cut so, a row's strips do not reach the next row's interior at any scroll offset; uncut, the strips' one-pixel growth (§6.2) makes them reach it whenever the row edge's fraction is above one half. A quad drawn whole enters the list by the same extent, so an earlier scrim cannot be drawn over a later interior. A run ends when a new interior overlaps a kept piece, when its 64 kept pieces are full (16 quads of four strips: a page fill and 15 rows), or at an instance of another kind, so a line or glyph batch between rows ends it. The constant is `MAX_RUN_PIECES`. The draw count on S1 is stage 2 task 11's measurement.

Details:

- **Changes:** `pack/opaque.rs` (interiors, strips, runs), `OpaqueInstance`, `opaque.wgsl`, the opaque pipeline (blend off), `depth.rs` (transient D16 images, CLEAR and DONT_CARE, the depth render pass and framebuffers), sequence numbers in the instances' padding and the push constants, a reverse-ordered opaque array in `ring.rs`, fallback to painter's order past `MAX_DEPTH_SEQUENCE`, the run-splitting path.
- **Draws:** with depth, one more draw per frame (all interiors in one instanced draw, front to back); without depth, one more draw per run.
- **Gain by the model:** S1, about 89% of the post-fix draw area moves from "blended plain" to "opaque flat", hidden class about 0. S2, the card interiors move to "opaque flat" and about 63% of each shadow moves to "hidden". S3, the page and scrim under the dialog panel and everything under the sheet move to "hidden". S5, solid button interiors move to "opaque flat". S7, the covered part of the outgoing page moves to "hidden" where the incoming page is opaque.
- **Target scenes for gates B and C:** S1, S2, S3, S7.
- **Risks:** interior errors (caught by §5 and the exact `outer == inner == 1.0` test); a depth tie (sequence numbers are unique per primitive; strips of one quad share one and never overlap each other); instance growth against `RING_BYTES` (the meter reports instance bytes per scene; a scene past 50% of a frame's ring slice is flagged); a run-splitting bug in the fallback (the reference comparison runs every scene in both modes).
- **Tests:** interiors with borders, radii (asymmetric, clamped to half the side), opacity below 1, negative sizes, coordinates past `OPAQUE_COORD_LIMIT`, an interior under 256 px; overlapping quads in one batch in both modes; a blended primitive drawn after an opaque one still shows; the sequence overflow fallback; both themes.
- **Optional 2b:** CPU whole-instance culling against the K largest later covers (§4.2b), measured on S3.

### Stage 3: partial redraw (independent of stages 1 and 2)

- **Changes:** `damage.rs`, a LOAD render pass, per-image history in the swapchain wrapper, `VK_KHR_incremental_present` when present.
- **Gain by the model:** the "unchanged but redrawn" class (§9.1): on spinner and caret frames about 99% of fragment work.
- **Target scenes:** S6 and S5's caret frames, as frame sequences. Replay of one scene cannot measure it (one scene has no damage), so gate C uses live frames: GPU time per frame from timestamps over the S6 sequence (ten spinner steps, repeated 30 times), stage on against off. S1 and S7 must show no rise (full damage every frame).
- **Risks:** stale pixels from a missed damage source.
- **Tests:** frame sequences on the reference renderer, simulating 2 to 5 swapchain images in rotation: a spinner step, a caret blink, a row inserted (index shift: full damage), an atlas upload (full damage), a theme switch, a resize, a secret field masking again. Each frame of each simulated image must equal a full redraw.
- **Pre-check on the phone:** swapchain content kept between present and acquire (§4.5).

### Stage 4: shadow fringe profiles (conditional)

Built only if, after stage 2, the card-feed scene's shadow class is still among its two costliest classes by the calibrated model. A bounded cache of blurred profiles keyed by (radius, sigma) in px, shape only (`MAX_SHADOW_PROFILES` (proposed), 32 entries, at most 128 KiB, replace the least recently used). Target scene: S2; the shadow class's cost per pixel falls, its area does not.

### Stage order and why

1. Stage 0 (prerequisite for every proof).
2. Stage 1 (smallest; needed by stage 2, whose strips are clamped quads).
3. Stage 2 (the largest gain on every app shape, and the hidden work of stacked content).
4. Stage 3 (independent; may run in parallel with stage 2, §16 question 12).
5. Stage 4 (conditional).
6. Layer caching: not built (§4.6).

## 8. The scene set

Built from the public widget API (`card`, `column`, `row`, `scroll_view`, `text`, `text_field`, `secret_field`, `divider`, `dialog`, `spinner`, `progress_bar`, `navigator`, and `BuildCx` visuals where no widget exists), in the gallery's tests and on a lab page of the gallery (§16 question 7). Each runs in both themes, at two display configurations: the Poco's (1268 × 2756, density 520, scale 3.25) and the Pixel 6's (1080 × 2400, scale 2.625).

| # | Scene | What it exercises | Frames |
| --- | --- | --- | --- |
| S1 | The gallery's List page (existing meter) | opaque rows at fractional offsets, glyphs | top; scrolled; two frames 1 px apart |
| S2 | Card feed: a scroll view of `card`s with a title, two lines of text and a button, at a fractional offset | rounded opaque interiors, shadows under cards, strips | scrolled; two frames 1 px apart |
| S3 | Stacked sheets: a page of cards; an opaque sheet (a column with background, absolute position) over the lower 60%; then a `dialog` with its scrim over both | hidden content under opaque layers, a full-surface blended scrim | each layer added in turn |
| S4 | Text-heavy page: paragraphs filling the screen, font scale 1 and 1.3 | glyph area, atlas growth, blended small quads | static; scrolled |
| S5 | Form: text fields with borders, labels, a primary button, a focus ring, a visible caret, a masked `secret_field` | borders, rounded quads, the caret, the secret mask | static; caret on; caret off |
| S6 | Small change: S2 or S5 at rest with a `spinner` stepping | damage, frames at rest | ten spinner steps |
| S7 | Transition: `navigator` mid-slide between S2 and S4, and mid predictive back | two full pages moving | three points of the slide |

The List page alone does not decide any stage. A stage passes on the scene set as a whole (§9.5).

## 9. Measurement

### 9.1 The cost model

The meter becomes `Scene::cost(surface) -> FrameCost` (proposed), computed per instance with the same clipped-area arithmetic as today's meter and the same documented limits (continuous areas, not fragment counts; helper lanes and edge rasterisation not modelled). Classes, by where each pixel is drawn after the stages that are on:

| Class | Pixels counted |
| --- | --- |
| opaque flat | opaque interiors (stage 2) |
| blended plain | zero-radius quad pixels in the general shader (strips, translucent fills) |
| rounded | general-shader pixels of quads with a radius or a border |
| shadow | shadow pixels drawn |
| glyph | grey and colour glyph rectangles |
| line | line extents (the meter today refuses lines; stage 0 adds the rotated-rectangle clip) |
| hidden | fragments (primitive pixels, so three primitives under one interior pixel count 3) that fail the depth test because a later opaque interior covers them (removed by stage 2 with depth; computed by the reference renderer in tests, and on the phone as the area drawn minus the samples an occlusion query around pass B counts, §10.2; corrected 2026-11-26, it read "pixels") |
| unchanged but redrawn | pixels outside the damage region of a frame sequence (removed by stage 3) |
| outside clip | rasterised and discarded (removed by stage 1) |

**Weights.** The modelled cost is `Σ area(class) × weight(class) + draws × draw_weight`. The weights are calibrated on the Poco in stage 0: one full-screen calibration scene per class, drawn in replay mode (§9.3), GPU time per pixel per class. The Arm Mali Offline Compiler gives static cycle counts per shader for named Mali GPUs (G78, G720) without a phone; it is a tool and needs the maintainer's yes (§16 question 3). Until calibrated, gains are stated as area moved between classes, not as energy.

### 9.2 What the Poco can measure without root

The recorded results name the phone (Poco X8 Pro, model 2511FPC34I, build `POCO/klee_in/klee:16/…`) but **no GPU**. Xiaomi's and GSMArena's spec pages list a MediaTek Dimensity 8500-Ultra with a Mali-G720 MC8: **not confirmed on the device** (stage 0 logs it). If it is a Mali-G720, it is a newer generation than the Pixel 6's G78, where the energy was measured; both are Mali, so no measurement in this design covers Adreno or Apple GPUs.

| Measure | How | Root | What it tells | Quality |
| --- | --- | --- | --- | --- |
| The footer's `gpu … ms` | today's line | no | CPU time to upload, record and submit | **not GPU time**; renamed in stage 0 |
| GPU time per frame | Vulkan timestamp queries around the frame's command buffer (stage 0) | no | GPU duration of the frame on the device's clock | good for work at a fixed GPU frequency; DVFS changes frequency with load (§9.3) |
| GPU time per pass, replay mode | the same, on R offscreen passes of one scene (§9.3) | no | GPU work with the GPU kept busy | the main gate |
| `dumpsys gfxinfo` | existing in `compare.sh` | no | HWUI frames only: the twins, not the gallery | context only |
| SurfaceFlinger frame times | `--latency` (existing), Perfetto FrameTimeline | no | present times; GPU completion through the buffer's fence | proxy for latency, not work; **not confirmed** which column is GPU completion on this phone |
| GPU frequency and load | MediaTek procfs or sysfs nodes; Perfetto `power/gpu_frequency` ftrace event | no root needed to try | frequency to turn time into cycles | **not confirmed** readable on HyperOS (SELinux); stage 0 probes it, read-only |
| Perfetto GPU counters and render stages | `gpu.counters`, `gpu.renderstages` data sources | no | per-pass hardware counters | needs the vendor's producer; **not confirmed** on this phone; stage 0 probes with `perfetto --query` |
| Arm Streamline (Performance Studio) | gator on the phone, a debuggable APK | no | Mali counters: fragments shaded, FPK occluder quads, early ZS kills, TE killed tiles | non-root profiling of debuggable apps is supported (Arm, search excerpts: **not confirmed** from a page read); one forum report says fewer counters without root. A tool: needs a yes (§16 question 3). With the Perfetto counters unprobed, the likeliest way to see whether HSR really happens |
| batterystats per app | existing `compare.sh` battery scenario | no | the power model's estimate; on the Poco the CPU part only | no GPU part on this phone |
| Whole-phone discharge | battery counters (charge counter, current) through `dumpsys battery` or Perfetto's `android.power` data source, **on battery power**, cable out | no | total phone energy over a long window | the closest to energy; noisy, coarse; §9.4 |
| Thermal status | `dumpsys thermalservice` (existing) | no | throttling | a gate (status 0 before and after), not a measure |

### 9.3 GPU time and frequency scaling

A lighter frame can run at a lower GPU clock for the same time, so per-frame GPU time understates a saving (inference from how DVFS works). The design measures two ways:

- **Replay mode** (lab, proposed `debug.framebind.replay=<R>`, honoured only with the lab override, §10.1): the backend renders the current scene R times (R = 32) into an offscreen image of the surface's size, each pass with its own clear, timestamps around each pass, then presents once. The GPU stays busy, so the governor holds a high clock and time tracks work. Reported: median ns per pass over 20 frames × R passes. The offscreen image costs 14 MB while replay mode is on, and is wiped (cleared) and freed when it ends.
- **Live frames**: timestamps on every frame while the frame report is on, for the developer numbers (§10.2).

Timestamps are written outside the render pass. On a tiler, a timestamp inside a render pass does not isolate one draw's cost (inference; **not confirmed** for Mali-G720), so the design never relies on per-draw timestamps.

### 9.4 Whole-phone battery A/B

Pixel identity makes the screen's energy equal between the two arms, so the difference is GPU, memory and CPU.

- The same release APK, the stage switched by the lab property (§10.1), alternating ABAB, 10 minutes per arm, List flings and the S6 rest scene, fixed manual brightness, thermal status 0 before each arm.
- The phone runs on battery: an on-device driver script started through `adb shell` (`nohup`), which checks the focused window before every input (rule 16) and sends the flings, so the cable can be pulled; Perfetto records the battery counters in the background; the results are pulled after the cable is back.
- The phone's battery statistics are never reset.
- Reported: mAh per arm from the charge counter, with the spread between repeats. A difference smaller than the spread is "no verdict".

This needs the maintainer at the phone for about 40 minutes per stage (§16 question 8).

### 9.5 Pass and fail, per stage

A stage becomes the default only when all of A to D pass on the Poco and the host; E is reported, not required.

| Gate | Rule |
| --- | --- |
| A. Identity | Byte-equal on the reference renderer for every scene (§8), both themes, both display configurations, and the fuzz set; byte-equal in the device readback on the Poco for every scene. Stage 0b: within the tolerance the maintainer accepted |
| B. Model | The modelled cost (Poco weights) is not higher on any scene than before (0.5% tolerance), and lower on the stage's target scenes by at least half its predicted amount |
| C. GPU time | Replay mode, 5 alternating runs a side (stage 3: live frames over the S6 sequence, §7): on the stage's target scenes (§7), the median falls by at least half the modelled saving; on other scenes, no rise beyond the run-to-run spread; thermal status 0 before and after. If timestamps prove unusable on the Poco (no valid bits, or values that do not track work), gate C is replaced by Streamline's fragment counters if question 3 is answered yes, else gate E becomes required |
| D. CPU, heap, memory | Every pinned heap count exact (UI and render thread); render record time per frame on S1 not higher than +10% or +50 µs, whichever is larger; UI time unchanged; settled PSS and GPU memory within 0.5 MiB of the stage before, unless the stage's stated memory cost was accepted |
| E. Battery | The A/B of §9.4: reported; a rise beyond the spread blocks the default |

None of the gates needs a phone that reports GPU energy. A confirmation on such a phone (a Pixel 6 or later) after stage 2 is welcome, not a gate. Rule 17's comparison with the Compose twin is recorded on the Poco through §9.4 (gallery against twin, each on battery) and the frame metrics `compare.sh` already reads.

## 10. Experiment support for app developers

### 10.1 Renderer switches

**Where the switch lives.** `AppConfig` (in `framebind-android/src/app_config.rs`) is `#[non_exhaustive]` and built only with `AppConfig::new`, so a builder method is additive:

```rust
framebind_android::app!(|| {
    AppConfig::new(root).renderer(            // AppConfig::renderer (proposed)
        RendererOptions::new()              // framebind_render, re-exported by framebind_core (proposed)
            .with(Stage::OpaquePath, Switch::On)
            .with(Stage::PartialRedraw, Switch::Off),
    )
});
```

- `RendererOptions` (proposed): `#[non_exhaustive]`, `const fn new()`, `with(Stage, Switch)`, `frame_report(bool)`, `overdraw_view(bool)`, `lab_override(bool)`. It lives in `framebind-render` (platform-neutral); the Android host hands it to the backend's constructor (`VulkanBackend::new_android`), so the `Backend` trait does not change, and a future iOS host takes the same value.
- `Stage` (proposed): `#[non_exhaustive]` enum, one variant per stage: `ClampedClip`, `OpaquePath`, `PartialRedraw`, `ShadowProfiles`, and `HiddenCulling` for the optional 2b. Whether `OpaquePath` uses depth or the fallback is the backend's choice per device, not a switch: both modes give the same pixels.
- `Switch` (proposed): `Default`, `On`, `Off`.
- `framebind-app.properties` is not used. It is the Gradle plugin's build manifest; carrying run-time renderer options there needs generated Rust or a JNI read, and Gradle configuration is ask-first (rule 4). One place, in Rust, serves every host.

**The lab override.** For the A/B of §9.4 the same release APK switches stages without a rebuild: the system property `debug.framebind.renderer` (proposed; for example `opaque=1,depth=0`), read once in `nativeCreate` as `debug.framebind.frame_stats` is today (`framebind-android/src/lib.rs`: `frame_stats_switch`). It is honoured only when the app passed `lab_override(true)` (the gallery does; an app built on the framework does not by default). The value is parsed strictly as hostile input (rule 38): at most `PROP_VALUE_MAX` bytes, known keys only, values `0` or `1`; anything else is ignored and counted as one warning.

**States of a stage.**

| State | Default | Switch | Record |
| --- | --- | --- | --- |
| Lab | off | `Switch::On` turns it on | `docs/reference/framebind-render.md` table "Renderer stages" (proposed), with the date |
| Default | on | `Switch::Off` opts out | `CHANGELOG.md` entry (a behaviour change; how to opt out); a decision in `docs/decisions.md` |
| Settled | on | ignored; the variant is `#[deprecated]` with a note | `CHANGELOG.md` entry |
| Removed | on | the variant is gone (a pre-1.0 minor, D-API-12) | `CHANGELOG.md` entry: delete the `with` call |

A stage moves from Lab to Default only through the gates of §9.5, and from Default to Settled after one minor release with no open defect against it.

**The security rule.** A switch exists only between two states that both keep every security property: wiping of glyph, staging and any retained pixels, `FLAG_SECURE`, every bound of §14 of the architecture, masking. No switch turns a security property off. A stage that cannot keep one is not built.

### 10.2 Numbers a developer can read

| Number | Source | Exact or estimate | Cost when on |
| --- | --- | --- | --- |
| Painted area per class (§9.1) | cost accumulators in the packer | estimate (continuous area, not fragments) | O(instances) on the render thread, fixed-size accumulators, no heap |
| Overdraw factor | the same, over the surface's area | estimate | included above |
| Hidden area | Vulkan occlusion queries around pass B: samples that passed, against the area drawn (stage 2 with depth); not available otherwise | sample counts; exact only with precise occlusion queries (a device feature; support is the survey's subject), otherwise only zero or non-zero; the area difference is an estimate | one query pair per sampled frame, once a second |
| GPU time per frame | timestamp queries (§9.3) | exact GPU duration on the device clock | two timestamps per frame; results read after the fence wait into a fixed array |
| UI time per frame | `Host` (existing `last_ui_us`) | exact CPU time | existing |
| Render record time | `FrameStats::record_and_submit_us` (existing) | exact CPU time | existing |
| Frames drawn at rest | the host counts frames presented during seconds with no input event and no timer, ticker or animation step | exact count (expected 0) | a counter |
| Instances, batches, draws | the packer | exact | counters |
| Damage area (stage 3) | `damage.rs` | exact (rectangle union) | included in stage 3 |

**Cost when off:** one branch per frame on the render thread; no query pool is made; nothing is computed. Rule 11 holds when on: everything per frame is on the render thread with fixed storage; the UI thread receives the report once a second (below).

**How they are read.**

- `FrameReport` (proposed, public, `#[non_exhaustive]`, `Copy`, in `framebind-render`, re-exported by `framebind-core`) with every number above (`Option` where a source may be missing), and a `Display` that prints one line of `key=value` numbers.
- The render thread publishes the latest report as `last_render_us` is published today (`render_thread.rs`: `Shared`). The host merges the UI numbers in `Host::show_frame_stats`, at most once a second and only on a frame that is drawn anyway, and writes `Env::frame_report` (proposed) through `App::set_frame_report` (proposed), only while `Env::show_frame_stats` is true. That signal write costs about a dozen heap operations once a second, the same as today's `Env::frame_stats` line; with the line hidden it costs nothing.
- The existing switch `debug.framebind.frame_stats` (`statistics.rs`: `FRAME_STATS_PROPERTY`) also turns on a once-a-second `report …` log line beside the `frames=` line, as a line of its own so `scripts/compare.sh`'s parsers of the `frames=` line keep working.
- The gallery footer shows `ui … ms · render … ms · gpu … ms` (the last from timestamps, `--` when unknown).

**Changes to `FrameStats`.** `backend.rs`: `FrameStats` is public with a public field and no `#[non_exhaustive]`; `framebind-android`'s test support builds it by literal. Adding the GPU fields breaks literal construction outside the crate: a pre-1.0 change with a changelog entry (§16 question 4).

### 10.3 The overdraw view

An optional debug overlay that tints each pixel by how many times it is shaded, after Android's "Debug GPU overdraw" (true colour, blue, green, pink, red for 1, 2, 3, 4 and 5 or more).

- **How it is drawn.** Two more subpasses in the frame's render pass. Subpass 1 draws every instance again with count variants of the five pipelines (the same vertex shaders, a fragment shader that writes 1/255, blend ONE + ONE) into a transient, lazily allocated R8 count attachment, with the same depth test as the real draw, so it counts what the GPU shades. Subpass 2 reads the count as an input attachment and blends the palette at 50% over the colour attachment. The count counts whole rectangles (a glyph's whole quad), so it never shows glyph shapes.
- **Debug only.** The count pipelines, their shader words and the subpasses are compiled only under `cfg(debug_assertions)`. In a release build `RendererOptions::overdraw_view(true)` does nothing and raises one warning; there is no code path to turn on. A debug build also takes `debug.framebind.overdraw=1` (proposed).

### 10.4 Privacy rule for developer tools

These tools print numbers only: never text, payloads, pixels or glyph shapes (rule 7). They take no screenshot and read back no presented image (the identity readback of §5 is a lab check that compares two buffers on the device, logs counts, and wipes both). They open no network connection. Nothing leaves the device unless the developer copies it. `FLAG_SECURE` stays as the host sets it.

### 10.5 How an outside developer reports results

A guide page (proposed, `docs/guides/renderer-numbers.md`) gives the manual way:

1. Set `debug.framebind.frame_stats` to 1 (`adb shell setprop`), start the app, open the screen.
2. Copy three `report …` lines and the `vulkan=… gpu=… driver=…` line from logcat.
3. Paste them into an issue with the phone's model and Android version, typed by the developer, using the table the guide gives (screen, state, the stages switched on).

No telemetry of any kind: the framework sends nothing anywhere.

## 11. Items for every app (from the "beyond native" list)

| Item | In this design | Reason |
| --- | --- | --- |
| Efficiency budgets as tests | Yes: `Scene::cost` and `FrameReport` are public (stage 0), so an app's tests assert an overdraw factor, an area budget, a draw count and zero frames at rest through `App`, as the framework's own tests do | serves every app at no run-time cost |
| Content-aware frame rate | No new work here: [`2026-11-16-frame-rate-hint.md`](2026-11-16-frame-rate-hint.md) (R-CORE-1) owns it; partial redraw makes its low-rate frames cheaper | already specified |
| Tile-friendly rendering | Yes, as rules every stage keeps: one render pass per frame, colour CLEAR or LOAD and STORE, depth CLEAR and DONT_CARE as a transient attachment, the swapchain image through UNDEFINED (safe for TE, §3), no full-surface clear by a draw | costs nothing; keeps Mali's TE working |
| Secret glyphs | A text-crate item, recorded here: today a revealed secret's glyphs enter the shared grey atlas by glyph key (the set of characters, not their order), wiped on eviction and by `TextPainter::clear_glyphs`; proposed: mark such entries when rasterised for a field where `InputKind::holds_secret` is true, and evict and wipe them when the field masks again | a security gain for every app with a secret field; belongs to `framebind-text` |
| Pipeline cache | Roadmap, low priority: a `VkPipelineCache` saved in the app's private storage holds compiled pipelines of the framework's own shaders (no user content), validated by the header Vulkan defines (vendor, device, cache UUID) | helps start time only, a recorded low-priority gap (D-SCOPE-23) |

## 12. Hooks for an optional advanced track

The advanced GPU track (custom shaders, custom surfaces, games) is another agent's spec. This design keeps room for three hooks without designing them:

1. **A custom draw node** in the `Scene`: a rectangle, a clip and an id, drawn at its place in paint order by a painter registered on the backend. Stage 2 reserves its sequence number; stage 3 treats it as damaged every frame unless its painter reports otherwise; it ends a layer, as a later kind does today.
2. **A render-target handle**: an opaque id for an offscreen image owned by the backend, which a scene primitive can sample; bounded and wiped by the rules of §13.
3. **A frame clock**: the frame time and present timing a custom painter needs (the frame time exists in `App::frame`; present timing does not).

## 13. Security and memory

| Stage | New memory | Holds user content | Wipe and bounds |
| --- | --- | --- | --- |
| 0 | timestamp and occlusion query pools (bytes); replay image 14 MB in the lab only | replay image: rendered frames | replay image cleared and freed when replay ends; lab only |
| 1 | none | no | nothing to wipe |
| 2 | ring space (within the fixed 4 MiB); 2 transient depth images, 0 physical bytes with lazily allocated memory, else the fallback without depth | instances, as today; depth values derived from geometry, never glyphs | the ring as today (wiped whole at the backend's drop); depth transient, never stored |
| 3 | 128 KiB of hashes and 128 KiB of extents (256 KiB), a few hundred bytes of history | hashes and extents of instances (geometry and colours) | fixed bounds; overwritten with zeros on swapchain teardown, on a purge and on drop; no new pixels retained (§4.5) |
| 4 | ≤ 128 KiB of shadow profiles | no (shape only) | bound and replacement rule; a row in architecture §14 |
| Overdraw view | transient count attachment | counts of rectangles | debug builds only |
| Layer cache (not built) | 14 MB per full-screen layer | yes, possibly a secret | the rules it would need are in §4.6 |

**Threat notes for cached pixels.** Any image that holds rendered pixels holds what the user saw, a revealed password included. This design adds no such image to a release build: stages 1 to 4 keep only geometry, depth and shape data. The swapchain images exist today and are unchanged in what they hold (§4.5). If a later design adds retained pixels (a layer cache, a blur backdrop), it needs: a named byte bound, a clear before free, drops on background, lock and memory trim, no caching of a subtree that holds a secret field, and a row in the architecture's §14 (rules 8, 36, 37).

New `unsafe` (rule 9): the depth images and render pass, query pools, the readback harness, the LOAD render pass and incremental present, all inside `framebind-render/src/vulkan/`, each block with its `// SAFETY:` comment.

## 14. What carries over to Metal

| Stage | Metal | Note |
| --- | --- | --- |
| 0 meter, reference, report | yes | platform-neutral (`cost.rs`, the reference renderer); Metal has GPU timestamps through counter sample buffers (not confirmed per device) |
| 0b position-derived coordinates | yes | the WGSL sources are the same; naga also writes MSL (not tried) |
| 1 vertex clamping | yes | vertex arithmetic |
| 2 opaque path | yes | a pipeline state with blending off |
| 2 depth ordering | yes | memoryless depth textures (not confirmed per device); Apple's own HSR handles opaque, and depth adds the rejection of blended content under opaque (inference) |
| 3 partial redraw | partly | the damage computation is platform-neutral; whether a `CAMetalLayer` drawable keeps its content is not confirmed, so Metal may keep full redraw |
| 4 shadow profiles | yes | a texture |
| Switches and report | yes | `RendererOptions` and `FrameReport` live in `framebind-render` |
| Overdraw view | partly | input attachments map to tile shaders or programmable blending on Apple GPUs (not confirmed) |

## 15. Rules check

- **Rule 11:** every per-frame addition is on the render thread with fixed storage; the UI thread gets one signal write a second only while the report is shown. The render thread's steady heap test (`render_thread/tests.rs`: `steady_frames_leave_the_render_thread_off_the_heap`) and `vulkan/flow/tests.rs`: `steady_frames_allocate_nothing` stay exact; each stage adds its own heap-count test.
- **Rule 9:** `unsafe` only in `framebind-render` (§13).
- **Rule 3:** no new dependency for any stage. One tool asked for (§16 question 3).
- **Rules 18, 19:** new subjects in new files (`pack.rs`, `pack/opaque.rs`, `damage.rs`, `cost.rs`, `options.rs`, `vulkan/depth.rs`, `vulkan/timing.rs`); tests in their own files.
- **Public API:** additive (`AppConfig::renderer`, `RendererOptions`, `Stage`, `Switch`, `FrameReport`, `Scene::cost`, `FrameCost`, `Env::frame_report`, `App::set_frame_report`), except `FrameStats` (§16 question 4). `docs/public-api/*.txt` regenerated with each.
- **Rule 42:** each stage moving to Default gets a decision in `docs/decisions.md`; each limit (`MAX_DEPTH_SEQUENCE`, `MAX_DAMAGE_INSTANCES`, `DAMAGE_HISTORY`, `MAX_SHADOW_PROFILES`, `OPAQUE_COORD_LIMIT`) gets a row in architecture §14.

## 16. Open questions for the maintainer

1. **Snap translations to whole pixels?** Scroll, swipe and navigation offsets are fractional today, so every moving edge is a partial pixel. Compose and platform views scroll by whole pixels (their scroll values are integers; not confirmed here from a page read). Snapping removes the strips on moving content and keeps glyphs from jittering against row edges. It changes the look (motion steps of one pixel). **Recommendation:** a separate decision after stage 2, behind its own switch, measured on S1, S2 and S7.
2. **Accept stage 0b's bounded difference?** **Recommendation:** yes, when at most one level per channel differs on at most 0.1% of pixels in every scene; otherwise refuse and keep interpolation, which limits stages 1 and 2 to scissor clipping and pixel-aligned interiors.
3. **Arm Performance Studio (Streamline and the Mali Offline Compiler) as lab tools?** No crate depends on them. Streamline is the only way to see FPK and early ZS kills on the Poco; the offline compiler calibrates the cost model per shader. **Recommendation:** yes, lab only, installed on the dev machine.
4. **`FrameStats`:** add `#[non_exhaustive]` with a `const fn new` now, in one pre-1.0 change with a changelog entry, so later fields are additive. **Recommendation:** yes.
5. **The reference renderer's home:** a non-default cargo feature of `framebind-render` (proposed `reference`) enabled by the gallery's dev-dependency, so the gallery's scene tests can use it. It is a `Cargo.toml` change. **Recommendation:** yes.
6. **Rename the footer's `gpu` to `render` and add the real GPU time.** **Recommendation:** yes, in stage 0.
7. **A lab page in the gallery** for the scene set, the identity check and replay mode, shown only in debug builds or with the lab override. **Recommendation:** yes; it is not compared against the twins.
8. **Battery A/B on battery power:** about 40 minutes at the phone per stage, cable out. **Recommendation:** yes for stages 2 and 3, and 4 if built; skip for stage 1.
9. **Devices without lazily allocated memory:** stage 2 runs there without depth (run splitting, no hidden-work removal) rather than allocate 13.3 MiB (the Poco's figure). **Recommendation:** yes.
10. **Layer caching:** not built; revisit with blur (D-IOS-17 step 3). **Recommendation:** confirm.
11. **A phone that reports GPU energy** (Pixel 6 or later) for one confirmation after stage 2. **Recommendation:** borrow one if possible; not a gate.
12. **Stage 3 (partial redraw) in parallel with stage 2?** They touch different files except `frame.rs` and the render pass. **Recommendation:** after stage 1, in parallel if two people work on it, otherwise after stage 2.
13. **The scene fixes' assumed effect (§1.3).** **Recommendation:** stage 0 re-measures first; if fix 1 keeps any background, record it and recompute §7's numbers before stage 1.

## 17. Sources

Read for this spec (page text retrieved):

- Arm, "Killing pixels: a new optimization for shading on Arm Mali GPUs" (2013): https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/killing-pixels---a-new-optimization-for-shading-on-arm-mali-gpus
- Arm, "Mali Performance 7: Accelerating 2D rendering using OpenGL ES": https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/mali-performance-7-accelerating-2d-rendering-using-opengl-es
- Khronos, Vulkan Samples, "Layout transitions": https://docs.vulkan.org/samples/latest/samples/performance/layout_transitions/README.html
- Khronos, `VkPresentRegionKHR` and `VK_KHR_incremental_present` reference pages: https://docs.vulkan.org/refpages/latest/refpages/source/VkPresentRegionKHR.html, https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_incremental_present.html
- Mesa, freedreno "Low Resolution Z Buffer": https://docs.mesa3d.org/drivers/freedreno/hw/lrz.html
- Imagination, "Hidden Surface Removal Efficiency": https://docs.imgtec.com/starter-guides/powervr-architecture/html/topics/hidden-surface-removal-efficiency.html

Seen only as search excerpts (claims from them are marked not confirmed):

- Arm, "Immortalis-G925: the fragment prepass": https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/immortalis-g925-the-fragment-prepass
- Arm community forum, "If early-Z is disabled, FPK is also disabled": https://community.arm.com/support-forums/f/mobile-graphics-and-gaming-forum/51302/if-early-z-is-disabled-fpk-is-also-disabled
- Arm, Streamline and Performance Studio pages: https://developer.arm.com/community/arm-community-blogs/b/mobile-graphics-and-gaming-blog/posts/streamline-for-developers
- Qualcomm Snapdragon Game Developer Guide, FAQ: https://developer.qualcomm.com/sites/default/files/docs/adreno-gpu/snapdragon-game-toolkit/gdg/gpu/faq.html
- Apple, WWDC20 sessions on Apple GPUs and "Tailor your apps for Apple GPUs and tile-based deferred rendering": https://developer.apple.com/videos/play/wwdc2020/10631/
- Xiaomi, Poco X8 Pro specifications: https://www.mi.com/global/product/poco-x8-pro/specs/ ; GSMArena: https://m.gsmarena.com/_poco_x8_pro_5g-14506.php
- Arm, Transaction Elimination: https://arm.com/technologies/graphics-technologies/transaction-elimination
