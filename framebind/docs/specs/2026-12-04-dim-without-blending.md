# Drawing the navigator's dim without a blended layer (design)

**Status:** approved with the maintainer's decisions of 2026-12-04 (§14). Built and committed on 2026-12-05 (`3e18ce5b`, `f23c62c3`, `3c69fae0`, `26bb1b18`; the model's numbers in `6339cd09`, the device proof in `ab2f1046`): on the Test Lab Pixel 8 the transition reads 0.735 mJ per presented frame against the Compose twin's 0.720 (1.02, level; [results](../../benchmarks/results/android/2026-12-05-pixel8-probe9-dim.md)). Not run: the two phone checks of §11 (the look of a push and a pop beside the twin, and an emoji on a darkened page). The sections below are the design as approved; the plan's Execution notes record each departure. This is fix F4 of [the GPU-gap plan](../plans/2026-12-04-gpu-gap-compose.md) (§8, F4). The plan is [`../plans/2026-12-04-dim-without-blending.md`](../plans/2026-12-04-dim-without-blending.md).

**Decision ids (labels):** D-API-21 (the public property `Visual::darken` and its scene twin `Scene::set_darken`), D-RENDER-22 (the scene darkens every primitive's colour when it converts it to an instance). `docs/decisions.md` has no D-RENDER-21 heading: the scale-transform design proposes D-RENDER-21 as a label, and the stage 3 plan names D-RENDER-21 for incremental present. The decisions are recorded in `docs/decisions.md` as [D-API-21](../decisions.md#d-api-21) and [D-RENDER-22](../decisions.md#d-render-22).

**Code facts read on 2026-12-04** (each task of the plan reads its files again):

- **The navigator** (`crates/framebind-widgets/src/navigator.rs`): `DIM` is 0.3 (line 31). `Stack::looks` gives the screen below a pushed one `dim: DIM * above`, where `above` is the cover of the screen above it (line 366). Screens below the highest one at rest are parked outside the clip and not painted (lines 355 to 361).
  - `build_screen` (lines 503 to 551) builds `slot → page → [content, shield]`. The page has the theme background (lines 527 to 529). The shield draws the dim as its background: `Rgba(0, 0, 0, alpha)` with `alpha = round(dim × 255)` (lines 546 to 549). The shield also blocks input through `bind_pass_through` (line 545).
  - A push clears the focus (lines 596 to 600). The container's background is the theme background, and the container clips (lines 745 to 749).
- **The paint walk** (`crates/framebind-core/src/paint.rs`): `Paint` carries the inherited `opacity` (lines 116 to 131), set to 1.0 at the root (line 269).
  - `paint_element` multiplies in the element's own opacity (line 370), and every colour is faded by it: the shadow, fill and border in `paint_box` (lines 456, 469, 471); the text (line 501); the editor (`EditPlace::opacity`, line 512); the icon (line 568); the canvas (`Place::opacity`, line 584); the focus ring (`note_ring`, line 436).
  - Children inherit it (line 624).
  - **On-top elements** are put off when the walk meets them (lines 227 to 230) and painted after the whole tree, in the order met (doc lines 162 to 166; `resume_put_off`, lines 327 to 352).
  - **The focus ring** is painted after the main walk, under the on-top layers (lines 332 to 336), or at the very end for an on-top element (lines 443 to 448).
  - `zoom` and `origin` travel down the walk as opacity does (module doc, lines 7 to 12).
- **Opacity** (`crates/framebind-core/src/style.rs`): `Visual` is `#[non_exhaustive]` with public fields, built from `Visual::default()` and builder methods (lines 7 to 55, 173 to 222). `opacity()` maps NaN to 1 and clamps to 0..=1 (lines 309 to 311). `fade` rounds the faded alpha to 8 bits (lines 314 to 320).
- **Colours in the renderer** (`crates/framebind-render`):
  - `Rgba` is straight 8-bit sRGB (`color.rs`). `to_linear_premul` decodes sRGB and premultiplies by alpha in `f32`; the alpha is `byte / 255`.
  - Every instance holds linear premultiplied `f32` colours, converted one primitive at a time (`instances.rs`, lines 141 to 237: `quad_instance_of`, `shadow_instances`, `line_instances`, `glyph_instances`).
  - A `ColorGlyphInstance` (lines 85 to 100) has public `bounds`, `uv`, `clip` and `opacity`, which are in the public-API list (`docs/public-api/framebind-render.txt`, lines 83 to 86), a crate-private `sequence: u32` at byte 52, and a private `_pad: [f32; 2]`: 8 spare bytes at 56 to 63. With one field crate-private and one private, no outside crate builds it by literal.
- **The colour-glyph shader** (`shaders/color_glyph.wgsl`, line 63) returns `vec4(texel.rgb * texel.a, texel.a) * in.opacity`. The colour atlas is `R8G8B8A8_SRGB`, so sampling decodes to linear (`vulkan/atlas_texture.rs`, line 21).
  - Vertex attribute `i` of a layout is shader location `i` (`vulkan/pipelines.rs`, line 57 and `vertex_attributes`, lines 1045 to 1051). `COLOR_GLYPH_LAYOUT` reads `bounds`, `uv`, `clip` and `opacity`, locations 0 to 3 (lines 108 to 113).
  - The depth variant's layout, `COLOR_GLYPH_DEPTH_LAYOUT` (`vulkan/pipelines/pass_b.rs`, lines 73 to 82), adds `sequence` as a fifth attribute, location 4, which `color_glyph_depth.wgsl` reads at `@location(4)` (lines 8 to 9).
  - `a_variant_layout_adds_only_the_sequence` (`pass_b/tests.rs`, lines 55 to 78) holds every depth layout to the base's attributes followed by `sequence` last, and every base attribute ending at or before `sequence`'s offset. The `// SAFETY:` comment of the pass B pipelines (`pipelines.rs`, lines 914 to 926) names that test and `a_depth_variant_adds_the_sequence_input`.
  - The SPIR-V words are pinned by hash, a vertex and a fragment hash per entry. `color_glyph` and `color_glyph_position` are in `EXISTING_WORD_HASHES` (`src/shaders/tests.rs`, line 60), and `color_glyph_clamped` is in `LATER_WORD_HASHES` (line 227). `color_glyph_depth` is not pinned by hash: the depth-variant tests check it against its base, `color_glyph_clamped` (the list after line 262). `color_glyph` and `color_glyph_position` are the sets that the opt-outs `StageChoice::Off` of stages 0b and 1 keep (D-RENDER-15, D-RENDER-17).
- **The text painter** pushes a colour glyph with `opacity: color.3` and no other colour (`crates/framebind-text/src/layout.rs`, lines 426 to 431). `ColorGlyph` is a public struct with public fields (`scene.rs`, lines 64 to 71), built by literal there.
- **The scene** drops a quad filled with exactly the clear colour when nothing is under it (D-RENDER-12; `Scene::push_quad`, `scene.rs` lines 466 to 470; `set_clear_color` line 647, `paints_nothing` line 656, `clear` line 679). `Clipped<T>` is `{ item, clip }` (lines 162 to 165).
  - `Scene` is `#[derive(Default)]` (line 426), and `App::frame` makes a scene with `unwrap_or_default()` when it has no spare one (`crates/framebind-core/src/app.rs`, line 1060). Every new field's default is therefore what a fresh scene draws with.
  - `Scene::wipe` (lines 690 to 718) overwrites every list with zeroed entries (`ZERO_SHADOW` and the other `ZERO_*` constants, from line 778). Its doc says the padding bytes inside an entry, "three padding bytes in each colour glyph", are not promised to be overwritten. Its tests are in `scene/tests/wipe.rs`.
- **The opaque path** (stage 2) decides on the instance: `quad.fill[3] == 1.0` (`pack/opaque.rs`, line 675). It takes the interior's fill from the instance (line 616). Damage (stage 3) hashes the instance bytes (`damage.rs`, lines 726 to 739).
- **The swapchain** is `R8G8B8A8_SRGB` or `B8G8R8A8_SRGB` (`vulkan/select.rs`, lines 44 to 47). Blending runs in linear light.
- **The reference renderer** blends premultiplied-over in linear `f32` (`dst × (1 − srcA)`) and writes 8-bit sRGB after every primitive (`testing/reference/blend.rs`, `blend_into`). It encodes by nearest level (`SrgbTables::encode`). Its doc table names what it does not model: a GPU's blend precision and tile precision (`testing/reference.rs`, lines 10 to 30).
- **The cost model's weights** on the Poco: flat area 0.01638 ns/px, blended plain area 0.06842 ns/px (`crates/framebind-gallery/src/tests/scene_set/weights.rs`, lines 95 to 96).
- **The island dialog** draws its scrim, shadow and surface with a canvas `Painter` (`crates/framebind-widgets/src/dialog/island_view.rs`, lines 200 to 221). The dialog's overlay is on top (`dialog.rs`, line 312). Other on-top users: the snackbar host (`snackbar.rs`, line 295), the swipe sheet (`swipe.rs`, line 489) and the field menu (`field/menu.rs`, lines 219 and 415).
- **Images:** the scene has five kinds (`Kind`, `scene.rs` lines 121 to 134), and none is an image. D-RENDER-11 covers decoders; there is no image primitive.
- **The Compose twin** draws its dim as `drawRect(Black.copy(alpha))` after the page's content (`benchmarks/android-compose/app/src/main/java/dev/framebind/composetwin/PageLook.kt`, lines 37 to 46): a blended rectangle, as the gallery draws today.

## 1. The problem

On the Test Lab Pixel 8 (probe 9, `matrix-1euumo8d5ad7q`, [results](../../benchmarks/results/android/2026-12-04-pixel8-probe9-transition.md)), the gallery's page transition reads more GPU energy than the Compose twin:

| Arm (median of 3) | GPU mW (range) | mJ per presented frame | Presented a second |
| --- | --- | --- | --- |
| Framebind (`report=0,open=s7`) | 8.9 (8.6 to 9.0) | 0.686 | 11.3 |
| Framebind, `depth=0` | 8.5 (8.4 to 8.9) | 0.652 | 11.3 |
| Framebind, `opaque=0` | 18.0 (17.3 to 18.8) | 1.490 | 11.3 |
| Compose | 7.2 (6.9 to 7.3) | 0.503 | 12.0 |

- The gap is 1.7 mW: 0.183 mJ, or 36%, more per presented frame (1.36 times the twin). Rule 17 makes it an open defect.
- The depth path is not the cause: `depth=0` saves 0.3 mW, inside the spread. The opaque path matters: `opaque=0` doubles the GPU.
- Since F3 (a) (`d42dac53`), the twin draws the same pushed-page background and the same 0.3 dim, as a blended rectangle.

**The dim carries the gap (measured).** A second probe 9 run (`matrix-2xlea4gjzad3j`, [results](../../benchmarks/results/android/2026-12-04-pixel8-probe9-no-dim.md)) used a test build of the gallery with `DIM` set to 0, against the twin with its dim:

| Arm (median of 3) | GPU mW (range) | mJ per presented frame |
| --- | --- | --- |
| Framebind, no dim | 7.8 (7.1 to 7.9) | 0.590 |
| Framebind, no dim, `depth=0` | 7.4 (7.1 to 8.6) | 0.554 |
| Framebind, no dim, `opaque=0` | 16.7 (16.6 to 17.3) | 1.392 |
| Compose, with its dim | 8.1 (7.4 to 8.2) | 0.579 |

- Without the dim the gallery reads 1.02 times the twin's energy per frame: level. With the dim it reads 1.36 times.
- The twin's own per-frame energy moves between runs (0.503 and 0.579 mJ), so the reading is the ratio to the twin within one run.
- So the blended dim carries essentially the whole gap. The host cost model had put the dim at 23% of a push's modelled time (the gap plan, §5.1: 120 µs a frame with the dim, 93 µs without); the device shows its cost is larger than the model's share.

## 2. Goals and non-goals

Goals:

- **Exactly today's pixels** (the maintainer, 2026-12-04): the same pixels as today's dim, with no blended layer over the page below. Flat pixels are bit for bit. Antialiased and translucent pixels differ by up to one level per stacked translucent layer on the reference, and the gate holds S7 to at most 2 levels (§7).
- One mechanism that every paint path takes: boxes, shadows, text, colour glyphs, icons, lines, editors, canvases.
- A frame with no dim (alpha byte 0), and every frame of a tree that never uses the property, has instance bytes equal to today's.
- No heap operation per steady frame (rule 11). No frame at rest.
- Level with the Compose twin: the ratio to the twin within one probe 9 run (§11).

Non-goals:

- Group opacity, or any offscreen layer.
- Lightening, tinting, or any colour filter other than darkening towards black.
- Changing the dim's look, its 0.3 maximum or its curve.
- The twins: the Compose and Flutter twins already draw the dim (F3 (a)) and do not change.

## 3. Options

| Option | How | Cost | Verdict |
| --- | --- | --- | --- |
| A. Leave it | The blended shield stays | The gap stays: an open defect under rule 17 unless the maintainer records an exception | Rejected while a cheaper drawing with the same pixels exists |
| B. Drop the dim | `DIM` to 0 (the gap plan's F3 (b)) | A visible change to every app's push | Rejected: the maintainer chose twin parity, F3 (a), on 2026-12-04 |
| C. A "multiply" quad | A new primitive with blend factors `src × 0 + dst × (1 − a)` | It is still a full-area blended pass: each pixel is read, blended and written. Only the quad shader's maths for a square quad is saved. The area stays in the blended class | Rejected: by the model it saves little or nothing of the area cost (inferred; not measured) |
| D. Clip the dim to the part of the page below that shows | Cut the shield to the area not under the pushed page | The dim is drawn in pass B, which tests depth against pass A's interiors, so the pushed page's interior already rejects the covered part (D-RENDER-18). What is left is the part that shows | Rejected: no saving beyond what depth already does |
| E. Darken colours in the walk, rounded to 8 bits | `paint.rs` scales each colour's linear value by `1 − a` and rounds it back to an `Rgba` before it reaches the scene | No renderer change for quads, shadows, lines, grey glyphs and icons. But it needs a change at every call site that turns a colour into a primitive: `paint_box`, `paint_text`, `paint_icon`, `EditPlace` (the caret and the selection marks), `Place` and the canvas `Painter`. A path that forgets it draws an undimmed colour on a dimmed page. Colour glyphs cannot be dimmed: their only colour input is `opacity` (`layout.rs`, line 430). So it also needs a new public field on `ColorGlyph` (a breaking change: an exhaustive struct built by literal) and a new argument on `TextPainter::draw_layout_scaled`. Distance from the blended form, in the scratch model of §7: up to 2 levels, on 29% of the pixels where translucent layers stack | Rejected |
| **F. A darken carried down the walk and applied by the scene at instance conversion** | `Visual::darken` travels down the walk as opacity does. Before an element paints, the walk sets it as the scene's current darken (`Scene::set_darken`). The scene stores it with each primitive it accepts. Converting a primitive to its instance multiplies the linear premultiplied red, green and blue by `1 − darken`, in `f32`. A colour glyph carries the factor in its instance's spare bytes, and its shader multiplies the colour | One application point for four kinds (`instances.rs`, lines 141 to 237) and one shader change for colour glyphs. Every call site is covered, the canvas and the editor included, with no change to them. Two new public names in two crates. One more byte per stored primitive. Distance from the blended form, in the same model: flat pixels bit-equal; up to 1 level for one translucent layer and up to 2 where two stack. Against an exact single-rounding value it is closer than today's form (§7) | **Chosen** |
| G. A darken attribute in every instance kind | Each instance carries a factor, and each shader multiplies by it | Vertex-format and shader changes for all kinds and every pipeline set (today's, 0b, clamped, depth), for a value the CPU can fold into colours that are already premultiplied `f32` | Rejected in favour of F, which changes only the colour-glyph shaders |
| H. Draw the page below once into an offscreen image and show it darkened | A layer cache: one textured opaque quad per frame | An image of the surface's size (10.4 MB at 1,080 × 2,400 RGBA8), an image primitive that does not exist (D-RENDER-11), and the layer cache that the renderer design set aside (§4.6) | Rejected: memory (pillar 2) and size of the work |

## 4. The chosen design

### 4.1 The property

`Visual` gains one field and one builder (names in §9):

- `pub darken: f32`. It is the alpha of a black layer laid over the element and its subtree, in 0..=1: 0, the default, changes nothing, and 0.3 is 30% darker. Every colour that the element and its descendants paint in the tree's order has its red, green and blue, linear and premultiplied, multiplied by `1 − darken`. Alpha is unchanged. Bad values are mapped as `opacity()` maps them, with 0 as the "not set" value: NaN is 0, below 0 and negative infinity are 0, above 1 and positive infinity are 1. A new crate-private helper, `darken(v)`, sits beside `opacity(v)` in `style.rs`.
- Its doc states the bound against a black layer drawn over the box: flat pixels equal, and up to one level per stacked translucent layer at antialiased and translucent pixels. The S7 figure, measured by the gate (§7), is added to the doc when the gate has run (plan task 5).
- `Visual::darken(self, darken: f32) -> Self`, `#[must_use]`, as `Visual::opacity`.

It is a paint-only property, like opacity. Changing it repaints without a relayout (the `Visual` doc, line 7), and it has no effect on input or accessibility.

### 4.2 The walk

- `Paint` gains `darken: f32`, the darken of every ancestor together. The root starts at 0.0 (`start_walk`).
- `PaintedBox` gains `darken`. Two darkens compose as two black layers do: `p + a − p × a` for the inherited `p` and the element's own `a = darken(v.darken)`, computed beside `op` in `paint_element` (line 370). With no darkened ancestor (`p = 0`) the sum is `a` exactly, bit for bit, so a single darken reaches the scene unchanged.
- Before `paint_element` pushes anything, it sets the scene's darken to the box's: `scene.set_darken(at.darken)`. Its shadow, quad, text, editor, icon and canvas are then all pushed under it. The walk keeps the last value it set and calls the setter only when the value changes, so a tree with no darken makes no call after the first.
- `push_children` hands the box's darken to each child, as it hands `at.op` (line 624).
- **On-top elements and the focus ring are not darkened by their ancestors** (§4.6 says why: today's dim does not cover them). When the walk puts off an on-top element (lines 227 to 230), its `Paint` keeps its opacity and its darken is set to 0. An on-top element's own darken, and its descendants', still apply. The ring is pushed at darken 0.
- At the walk's end, and around the ring, the walk sets 0.0. `Scene::clear` also resets it to 0.0, so a later push by anyone else is never darkened by a value left from the walk.

### 4.3 The scene

- `Scene` gains its current darken as a byte, `darken: u8`, and `pub fn set_darken(&mut self, darken: f32)`.
  - **The byte's default is 0**, so `Scene::default()`, which `App::frame` uses for a fresh scene (`app.rs`, line 1060), darkens nothing. A stored `f32` factor would default to 0.0 and paint every colour black; the byte avoids that. A test pins that `Scene::default()` has darken 0. `clear` resets the byte to 0.
  - The setter clamps to 0..=1 and maps NaN to 0, the same mapping as the property.
  - **It takes the darken in steps of 1/255**, as an alpha byte: `byte = round(darken × 255)`. The factor applied at conversion is `1 − byte / 255`, computed there in `f32`. That is the value the blend unit uses for a black quad of that byte (`to_linear_premul` gives `srcA = byte / 255`, and the blend computes `dst × (1 − srcA)`). So a darken equals black at that byte exactly, and the navigator can set `DIM × cover` as it is.
- `Clipped<T>` gains `darken: u8`, the byte. Each `push_*` stores the current byte with the primitive. `Clipped` stays crate-private.
- **`Scene::wipe`** (lines 690 to 718) overwrites the new byte with the rest: each `ZERO_*` constant gains `darken: 0`. Its doc's padding sentence changes: each entry now has padding after the byte as well as the colour glyph's three bytes. The wipe test (`scene/tests/wipe.rs`) checks the byte is overwritten.
- **The clear-colour rule (D-RENDER-12).** `push_quad` drops a clear-coloured quad only when the current darken is 0: `self.darken == 0 && self.clear_color == Some(q.fill) && self.paints_nothing(&q)`. A darkened background in the clear colour is not the clear colour on screen, so it is kept. A negative test pins this: without the check, the page below loses its darkened box and the old dim's pixels are not reproduced.
- **Conversion.** `quad_instance_of`, `shadow_instances`, `line_instances` and `glyph_instances` multiply the first three channels of each converted colour by the primitive's factor: the fill and border of a quad, the colour of a shadow, line and glyph. A line's thin-width scale is applied as today, and the two products are in a fixed order. At byte 0 the factor is exactly 1.0 and every product is by 1.0, which changes no bit. The docs of each instance's colour fields ("linear premultiplied") add "darkened by the primitive's darken".
- **Colour glyphs: the instance.** `ColorGlyphInstance` replaces its first spare `f32` (byte 56) with `pub(crate) color_factor: f32`, so its size stays 64 bytes. The field is crate-private, as `sequence` is (rule 39): no outside crate builds the instance by literal, since `sequence` and `_pad` already keep it from doing so, and nothing outside the crate reads the factor. So the public-API list does not change for it. The struct's doc ("its colors come from the color atlas, scaled by `opacity`") adds that their red, green and blue are multiplied by `color_factor`.
- **Colour glyphs: the locations.** Attribute `i` is location `i`, so the factor is the fifth attribute of `COLOR_GLYPH_LAYOUT`, at location 4, in the base shaders (`color_glyph`, `color_glyph_position`, `color_glyph_clamped`). In the depth variant that location is taken by `sequence`, so `sequence` moves to location 5:
  - `color_glyph_depth.wgsl` reads `@location(5) sequence`, and its comment keeps "at byte 52";
  - `COLOR_GLYPH_DEPTH_LAYOUT` (`pass_b.rs`, lines 73 to 82) is the five base attributes, the factor included, then `sequence`;
  - `a_variant_layout_adds_only_the_sequence` (`pass_b/tests.rs`, lines 55 to 78) still holds the base's attributes first and `sequence` last. Its check that every base attribute ends at or before `sequence`'s offset changes, for the colour glyph, to "no base attribute overlaps `sequence`'s four bytes": the factor sits at byte 56, after `sequence` at 52, because `sequence`'s offset is fixed by `sequence_offset` and by the depth comment. The test's comment records this reason;
  - the `// SAFETY:` comment at `pipelines.rs` lines 914 to 926 names that test, and its wording is checked against the changed test.
- **Colour glyphs: the shaders.** The four colour-glyph shaders (`color_glyph`, `color_glyph_position`, `color_glyph_clamped` and `color_glyph_depth`, which composes the clamped one) read the factor as a flat attribute and pass it in their varying struct. They return `vec4(texel.rgb * texel.a * in.color_factor, texel.a) * in.opacity`. The colour atlas decodes sRGB at sampling, so the multiply is in linear light, the space blending uses.
- **Colour glyphs: the replica.** The reference replica's varying structs for the colour glyph (`testing/reference/shaders.rs`, lines 357 and 423) gain the factor, and `color_glyph_color` (line 396) takes it.
- **Colour glyphs: the pins.** Three pinned entries change, each with its vertex and fragment hash: `color_glyph`, `color_glyph_position` and `color_glyph_clamped`. The tests' lists are updated with a note of why. The change reaches the opt-out paths too, since `color_glyph` and `color_glyph_position` are what stages 0b and 1 keep when they are turned off. The maintainer accepted this change on 2026-12-04.
- **The cost model and stage 2.** A darkened opaque quad stays opaque: its alpha is not touched. So `pack/opaque.rs` cuts it as today, and its interior's flat fill is the darkened instance fill (line 616). The cost model classifies by alpha and area, which do not change.
- **Stage 3** (paused) hashes instance bytes, which now hold the darkened colours and the colour glyph's factor. A change of darken is damage.

### 4.4 How it composes

The factor below is `k = 1 − darken`, in the scene's 1/255 steps.

| With | Result | Why it equals the blended dim (where §4.5 holds) |
| --- | --- | --- |
| Opacity | Alpha is faded by opacity, and red, green and blue by opacity and `k`. The two commute | Premultiplied "over" is linear in the source and destination colours: scaling every source's colour and the starting destination by `k` scales the result by `k` |
| Nested darken | `p + a − p × a`: the factors multiply, as two black layers do | The same linearity |
| Transforms, `zoom` | No interaction: darken is colour only | Positions are unchanged |
| Clips | No interaction: a clipped primitive keeps its factor | Pixels outside the clip are not written in either form |
| Shadows | The colour's red, green and blue times `k`; a black shadow is unchanged (0 × k) | The shadow darkens the destination by its alpha in both forms |
| Grey glyphs and icons (D-RENDER-09) | The tint times `k`; coverage unchanged | `tint × coverage` scales by `k` |
| Scaled glyphs (linear sampling) | As grey glyphs: the sampled coverage is unchanged | As above |
| Colour glyphs (emoji) | Their decoded, premultiplied colour times `k` in the shader | The same linearity, in linear light after the sRGB decode |
| Lines | The colour times `k` | As quads |
| Editors (caret, selection marks) | Pushed inside `paint_element` under the element's darken | As quads |
| Canvases, the island dialog's included | Everything the `Painter` pushes inside `paint_canvas` is under the element's darken: an island dialog built inside the page as an ordinary child darkens with it | As quads and shadows |
| Overlays inside the page | An overlay that is an ordinary child of the page, drawn over the page's content in the tree's order, is darkened with the page | Today's shield, the page's last child, is drawn after it and covers it |
| On-top elements (a dialog's overlay, a field menu, a snackbar host, a swipe sheet) | Painted after the tree at darken 0 from their ancestors | Today they are painted after the whole tree, so after the shield, and are not covered by it |
| The focus ring | Painted at darken 0 | Today it is painted after the main walk, so after the shield, and is not covered by it |
| Images | None exist. A future image kind gets its factor in its own conversion, and the test that walks every `Kind` (§10) fails until it does | |

### 4.5 When it equals the blended dim

Black at alpha `a` over a pixel of linear colour `c` gives `c × (1 − a)`. Darken `a` on a subtree gives the same pixels as today's shield when every pixel the shield covers is painted by that subtree from an opaque base. That holds when:

1. the element that carries the darken paints an opaque background, at full opacity (its own and inherited), with square corners, over its whole box; and
2. the dim's box is that element's box.

The navigator meets both. The page has the theme background, opaque, with radii 0 (`navigator.rs`, lines 527 to 529). The shield is the page's last child at `fill_parent` (lines 520 to 525), so it covers exactly the page's box.

Where the conditions do not hold (a translucent, rounded or faded box), darken still darkens what the subtree paints, but not what lies under it. The doc of `Visual::darken` states this.

### 4.6 What today's dim covers, and how the design reaches all of it

Today's shield is one blended quad over the page's box, pushed in the main walk after the page's background and content. It covers exactly the pixels that the main walk wrote inside that box before it, and nothing written after it:

| Painted today | Under the shield? | With darken |
| --- | --- | --- |
| The page's background | Yes | Darkened: the page carries the darken |
| The page's content, every kind, in the main walk (boxes, shadows, text, emoji, icons, lines, editors, canvases, and overlays that are ordinary children drawn over the content) | Yes | Darkened: every element of the subtree sets the inherited darken on the scene before it pushes (§4.2), and the scene applies it at conversion (§4.3) |
| Anything earlier in the main walk inside the page's box: the navigator container's background, a screen further below | Yes, but hidden under the page's opaque background | Hidden the same way |
| Content of the page that overflows its box | No | Darkened, but never on screen: the page fills the navigator vertically, its left edge is at or past the navigator's clip, and on the right the pushed page, opaque, starts at `w × (1 − cover)`, at or left of the page's right edge `w × (1 − cover / 4)` (`Stack::looks`, line 365). So the overflow is under the clip or under the pushed page (read from the code; not run) |
| On-top elements of the page (put off, painted after the tree) | No: painted after the shield | Not darkened (§4.2) |
| The focus ring of an element in the page (painted after the main walk) | No: painted after the shield | Not darkened (§4.2). A push clears the focus (`navigator.rs`, lines 596 to 600), so the ring is absent during a push in any case |

So the design darkens the same set of primitives as today's dim. Flat pixels are bit for bit; antialiased and translucent pixels round at other points and differ by up to one level per stacked translucent layer (§7).

### 4.7 The navigator

- `build_screen`: the page's visual reads the look and sets `darken(look.get().dim)`, which is `DIM × cover`. The scene takes it in the 1/255 steps of today's shield byte (`round(dim × 255)`, line 547), so flat pixels match bit for bit in the reference (§7).
- The shield keeps its pass-through binding, which blocks input while the screen is covered (line 545). Its visual binding goes: it paints nothing.
- The docs that describe the dim change in the same task (guideline 62): `DIM` (line 30), `Look::dim` (line 53) and the doc of `build_screen` (lines 500 to 502, "under a shield that dims it"). The navigator's doc on input (lines 660 to 662, "a shield over it takes the touch") stays true.

## 5. At rest, and when `a` is 0

- **At rest** the screens below the top one are parked outside the clip and not painted (`navigator.rs`, lines 355 to 361). No darkened subtree is painted at rest, and no frame is asked for. A predictive back held still asks for no frame either: the finger holds the top screen's shift and `Stack::step` reports no motion once the springs settle (lines 305 to 335). That is read from the code, not run.
- **At `a = 0`** (the alpha byte is 0: the start of a push, the end of a pop, any screen not covered) the factor is exactly 1.0. The walk then sets nothing new, every conversion multiplies by 1.0, and the page's background in the clear colour is dropped by D-RENDER-12 as today. The instance bytes equal today's, and the scene-set lines of S7's "feed" and "text page" frames do not move.
- A tree that never sets `darken` has every instance byte as today: every scene-set line other than S7's four dimmed frames is unchanged.

## 6. Rule 11

- `Paint` and `PaintedBox` grow by one `f32` each. The walk's stack and put-off list are the kept `Vec`s they are today, and their capacity in elements is kept.
- `Clipped<T>` gains one byte of field per stored primitive; with alignment its size grows by up to 4 bytes. The scene's five `Vec`s keep their capacity across `clear`. On a S7 slide frame (about 1,300 primitives) that is at most about 5 KB more of capacity, allocated once.
- `ColorGlyphInstance` keeps its 64 bytes.
- The walk does one comparison per element. The conversion does three more multiplies per instance, on the render path that already converts each colour.
- The navigator's page visual binding re-runs on each frame of a push, in place of the shield's binding, which re-runs on each frame today.
- **Expected heap operations per frame:** none new. No test pins a navigator push frame's count today: the 46 in `crates/framebind-gallery/src/tests/dialog_motion.rs`, line 17, is a comment. The plan's first code task measures today's count and pins it, and the navigator task holds it unchanged. A no-frame-at-rest test runs after the push settles (guideline 31).

## 7. Exactness against the blended form

**The reference's model.** The reference renderer writes 8-bit sRGB after every primitive. The two forms therefore round at different points:

- The blended form rounds the finished page, then darkens it and rounds again.
- Darken scales each colour in `f32`, then rounds after each write.

**A scratch model** reproduces `blend.rs`'s maths in Python with numpy `float32`: decode by table, premultiplied over, encode to the nearest level. It is not the reference renderer, and the plan's gate measures the reference itself. The scratch file was deleted after the run. It covers one channel, every dim byte from 1 to 77 (`round(0.3 × 255)`), and every sRGB level or a fine sample of them:

| Pixel | Darken against the blended form | Darken against the exact value (one rounding) | Blended form against the exact value |
| --- | --- | --- | --- |
| An opaque flat fill (a page background, a card's interior) | Equal, every level and every byte | | |
| One translucent layer over an opaque base (a glyph's coverage, an antialiased edge) | Up to 1 level, on 24.7% of such pixels | | |
| A black shadow over an opaque base | Up to 1 level, on 26.2% | | |
| A black shadow, then an antialiased edge, over an opaque base (2 million random cases) | Up to 2 levels, on 27.7% | Up to 1 level, on 11.9% | Up to 1 level, on 25.3% |
| The same, option E (each colour rounded to an `Rgba` in the walk) | Up to 2 levels, on 29.3% | Up to 1 level, on 21.1% | |

So the difference sits only on pixels where a translucent write landed: glyph edges, antialiased box edges and shadow ramps. **The bound:** up to one level per stacked translucent layer, so a pixel under more layers can differ by more. S7 is measured by the gate below, which requires 2 or less. Darken is the closer of the two forms to the exact value.

**The gate** (plan task 4; the bound accepted by the maintainer on 2026-12-04) runs on the reference renderer, on S7's four dimmed frames, through `render_ordered` with depth (the default path), `render_ordered` in runs, and `render_clamped`. Each frame is drawn in two forms: the navigator's structure with today's shield, and the same structure with darken. Pass means all of:

- the largest channel difference over the image is at most 2 levels;
- the sampled points inside flat areas are equal, bit for bit (the page background, a card's interior, the incoming page);
- the count of differing pixels is recorded. No bound is set on it, since the share of translucent pixels depends on the frame.

A larger difference stops the work, and the maintainer decides.

**On a device.** The GPU's blend precision is not modelled. The reference table notes that a tile may keep more precision between draws (not confirmed for Mali). With more precision both forms move towards the exact value, so their difference shrinks. No device check compares two different scenes: the readback check of D-RENDER-15 compares two pipeline sets drawing one scene. The device proof here is energy (§11). The look can be judged by eye on the Poco, with the maintainer's word.

## 8. Accessibility

None. Darken is paint only: it changes no node, label, role, bound or action, and a subtree at darken 1 stays in the accessibility tree, unlike opacity 0 (the `Visual::opacity` doc, lines 27 to 29). The screens below are hidden from accessibility services by `Look::hidden` as today (`navigator.rs`, lines 540 to 543). A test pins that the tree is the same at darken 0 and 0.3.

## 9. The public names (decided 2026-12-04)

| Name | Crate | What it is |
| --- | --- | --- |
| `Visual::darken: f32` | `framebind-core` | The field (§4.1): the alpha of black, 0 unchanged, 0.3 is 30% darker. `Visual` is `#[non_exhaustive]`, so a new field is an addition (rule 40, D-API-03) |
| `Visual::darken(self, f32) -> Self` | `framebind-core` | The builder, as `Visual::opacity` |
| `Scene::set_darken(&mut self, f32)` | `framebind-render` | The scene's current darken (§4.3). It is public because `framebind-core`, an outside crate of `framebind-render`, calls it (rule 39). It follows `Scene::set_clear_color` |

No limit constant: the range 0..=1 is the value's own, as opacity's is, and opacity has none. `CHANGELOG.md` gets "Added, not breaking" lines. `docs/public-api/framebind-core.txt` and `framebind-render.txt` are regenerated (rule 12).

How they follow the naming guide:

- Rule 21: the name says what the value does, and it reads without its doc.
- Rule 82, by analogy (it is written for widget options, and the `Visual` builders follow the same form): the builder is named for what it sets, with no `set_` or `with_`.
- Rule 79: `set_darken` sets a value once on the scene, as `set_clear_color` does.
- Rule 81: no abbreviation.
- Rules 86 and 87: no unit suffix; the value is an alpha, as `opacity` is, not a length or a time.
- One value, one word in both crates, and each doc names the other. No rule binds two Rust crates' twins; this follows guideline 41 and rule 90, which ask that for Rust and Kotlin twins.

The value is the alpha of black, as the navigator, the twin and Material describe a scrim. Nested values compose as two black layers do (§4.2), with the single darken passed through bit for bit.

## 10. Tests

Each is written first and seen to fail (rule 6, guideline 65). The plan's tasks name the break each one is checked against.

**`framebind-render`** (`scene/tests/`, `instances/tests.rs`, `testing/reference/tests/`, `shaders/tests.rs`):

- At darken 0, a scene of every kind gives instance bytes equal to the same scene pushed with no call.
- At darken `a`, each kind's colour has red, green and blue exactly `to_linear_premul(c)[i] × (1 − round(a × 255) / 255)`, and alpha unchanged: quad fill and border, shadow, line (with its thin-width scale), glyph. A colour glyph carries the factor.
- `set_darken(0.3)` gives the factor of byte 77 exactly, `1 − 77/255`.
- One test walks every `Kind` (through `INSTANCE_KINDS`), so a new kind without the factor fails.
- The clear-colour rule: a clear-coloured quad under darken above 0 is kept; at 0 it is dropped as today.
- Bad values: NaN is 0, negative infinity and -1 are 0, positive infinity and 2 are 1 (guideline 69).
- `Scene::default()` has darken 0: a scene of every kind pushed into a default scene gives instance bytes equal to today's.
- `Scene::clear` resets the darken to 0, and `Scene::wipe` overwrites every stored darken byte (`scene/tests/wipe.rs`).
- The opaque path: a darkened opaque quad is still split, and its interior's fill is the darkened fill. The damage hash of a primitive differs between darken `a` and 0.
- `ColorGlyphInstance` is 64 bytes, `sequence` keeps byte 52 and `color_factor` is at byte 56. `COLOR_GLYPH_LAYOUT` has the factor at location 4; `COLOR_GLYPH_DEPTH_LAYOUT` has `sequence` at location 5, and `a_variant_layout_adds_only_the_sequence` passes with its changed overlap check.
- The reference replica of the colour glyph darkens the colour and not the alpha.
- The SPIR-V hashes of the quad, shadow, line, glyph and opaque shaders are unchanged, and the three colour-glyph entries are re-pinned. The depth-variant tests still pass for `color_glyph_depth`.
- The synthetic exactness check of §7 on the reference: a background, a black shadow, a translucent fill, a glyph, a colour glyph and a line. A black quad at byte `b` over them is compared with the same scene under `set_darken(b / 255)`, for the bytes 1, 20, 58 and 77. Flat pixels are equal, and the largest difference is at most 2.

**`framebind-core`** (`paint/tests*`, `style/tests.rs`, through `App` and the scene):

- `Visual::default().darken` is 0, and the builder sets it.
- Bad values reach the scene mapped: NaN, negative infinity and -1 as 0, positive infinity and 2 as 1.
- A subtree at 0.3: every quad, shadow, glyph, colour glyph, line, icon, editor caret and canvas fill under it is darkened by 0.3. A sibling painted after the subtree is not (the reset). Nested 0.5 in 0.5 gives 0.75. A single darken under no darkened ancestor reaches the scene bit for bit. With opacity 0.5 the alpha is faded and the colour is faded and darkened.
- An element with darken 0 gives instance bytes equal to the same tree without it.
- An on-top element inside the subtree is not darkened by it, and its own darken still applies. The focus ring of an element in the subtree is not darkened.
- The darkened element's background in the clear colour is kept.
- The accessibility tree is the same at darken 0 and 0.3.
- Heap: frames that change the darken on each frame make the binding's operations and none in the walk. No frame is asked for at rest.

**`framebind-widgets`** (`navigator/tests.rs`):

- The `Drawn` helper reads a screen by its colour darkened by some factor: a quad whose alpha equals the colour's and whose red, green and blue are the colour's times `k`, for one `k` in (0, 1]. `dims()` becomes the list of each screen's `(x, 1 − k)`. Every existing assertion on positions and on the dim's amount is kept. Only how the dim is read changes, because the dim is now in the colour and not in a black quad.
- No black translucent quad is ever drawn during a push, a pop or a predictive back.
- The page below is darkened by exactly `round(0.3 × cover × 255)/255`.
- At rest, nothing is darkened and the page background is dropped (`assert_rest`).
- The shield still blocks input on a covered screen (the existing input tests, unchanged).

**`framebind-gallery`:**

- The gate of §7 on S7's frames (plan task 4).
- The pinned heap count of a S7 push frame, measured before the change and unchanged after it.
- The scene-set goldens, re-recorded for S7's four dimmed frames only (plan task 5).
- `a_page_background_is_drawn_while_it_slides_over_another_page` (`gpu_energy.rs`, line 326): it finds quads in the clear colour exactly, so the darkened page below is not counted. By reading, it passes unchanged; the task runs it.

## 11. The device proof

The proof is probe 9, run again unchanged with the F4 release build (`scripts/lab-energy.sh --probe 9`), on the Test Lab Pixel 8, with the same Compose twin APK (`d42dac53`). It has 12 arms of 40 s in three passes.

The aim is level with Compose, read as the ratio of the gallery's GPU energy per presented frame to the twin's, within one probe 9 run (the twin's own reading moves between runs: 0.503 and 0.579 mJ on 2026-12-04):

| Run | Ratio to the twin |
| --- | --- |
| With the blended dim (`matrix-1euumo8d5ad7q`) | 1.36 |
| With `DIM` at 0, a test build (`matrix-2xlea4gjzad3j`) | 1.02 |
| With F4 | expected between 1.02 and an upper guess of about 1.10 (§12; inferred) |

**"Level"** means the F4 run's ratio is within the spread of the twin's own arms in that run: the gallery's median mJ per presented frame (floor 1.13 mW) is at or under the twin's highest arm's. The gallery's median GPU mW is read the same way.

The other arms: `GtransitionNoDepth` falls with the default arm (runs mode still draws interiors flat). `GtransitionNoOpaque` is the control: without the opaque path the darkened page box is drawn by the quad shader, in the blended class, as the dim was, so this arm stays about where it was (18.0 mW with the dim, 16.7 mW without).

**If the device reads behind** by more than the spread after F4 (decided 2026-12-04), the plan's task 7 records the reading and the remaining gap goes to the maintainer with the numbers, as an open item. It is not more work in this plan.

The Test Lab run starts a release build on a device. Whether that start creates the colour-glyph pipelines, with their new attribute, is inferred, not read; plan task 1 reads when the pipelines are made. Drawing an emoji on a device is not part of S7. The plan lists it as a check with the maintainer's word for the Poco.

## 12. The expected saving

**On the device (measured bounds).** Without the dim the gallery reads 1.02 times the twin; with it, 1.36 times. The blended dim's whole cost, about a third of the twin's per-frame energy, is at stake.

**What F4 keeps of it (inferred).** F4 is not the no-dim build: it draws the page below's background as a darkened opaque quad, where the no-dim build dropped it as the clear colour. That box goes down the flat path of stage 2 (pass A), and depth rejects it where the pushed page and the page's own cards cover it. Its cost is the part of the dim F4 keeps.

- By the Poco weights a flat pixel costs `0.01638 / 0.06842 = 24%` of a blended one. If the device kept that ratio and the box were as large as the dim, F4 would read about `1.02 + 0.24 × 0.34 = 1.10` times the twin. That is an upper guess, not a measure: it takes the box as large as the dim and the weights of another GPU. Plan task 6 records the box's visible area per dimmed frame.
- Depth rejects the box under the cards and under the pushed page, which the dim was not, so the box is smaller than the dim; and on this GPU blended area costs much more than flat (`opaque=0` more than doubles the GPU in both runs). Both push the reading towards 1.02.
- So F4 is expected between 1.02 and the upper guess of about 1.10 times the twin. The device decides (§11).

**By the model** (the gap plan's §5.1 numbers): the dim is 27 µs of a push's mean 120 µs a frame; F4 moves its area from the blended class to the flat class, about 20.5 µs saved, a mean of about 99.5 µs. The model gave the dim about 64% of the per-frame gap; the device run shows it carries all of it. Plan task 6 computes the model's number on the built change.

## 13. Risks

| Risk | Where it shows | Guard |
| --- | --- | --- |
| A fresh scene darkens everything | Every colour black on a frame drawn into `Scene::default()` | The darken is a byte with default 0, the factor is computed at conversion, and a test pins the default |
| The factor's vertex location collides with the depth variant's `sequence` | A pipeline that reads the factor as the paint-order number, or the reverse | The factor at location 4, `sequence` moved to 5; the layout test and the depth-variant input test; the `// SAFETY:` comment checked against them |
| A primitive pushed after the walk (or after a subtree) keeps a darken above 0 | A sibling or a later widget drawn darker | Every element sets its value before it pushes; the walk sets 0 at its end and around the ring; `Scene::clear` resets; a test of a sibling after a darkened subtree |
| An on-top element or the ring takes its ancestors' darken | A dialog or menu of the page below looks darker during a push than today | The put-off `Paint` starts at darken 0; the ring is pushed at 0; tests of both |
| A paint path outside the five kinds' conversions (a future image kind) | An undimmed image on a dimmed page | The test over every `Kind`; the doc of `set_darken` names the conversion as the one place |
| The clear-colour drop removes the darkened background | The page below drawn without its darkened box: wrong pixels | The darken check in `push_quad` and its negative test |
| The darken reaches the scene off the shield's byte | Flat pixels one level off | The scene's 1/255 steps; the test of `set_darken(0.3)` against byte 77; the gate's flat points |
| A translucent, rounded or faded element given a darken is read as an overlay | An app expects an overlay's pixels | The doc states the conditions of §4.5; the navigator meets them and a test pins its page as opaque with radii 0 |
| The colour-glyph shader and pipeline change (`unsafe` Vulkan code) | A start failure or wrong emoji | The NDK clippy line; the reference replica; the SPIR-V pins; the Test Lab start; an emoji check on the Poco with the maintainer's word |
| The flat page box costs more on the device than the weights say | The ratio stays above level | Task 7 measures; `GtransitionNoOpaque` as the control; a remaining gap goes to the maintainer (§11) |
| Golden lines move beyond S7's four dimmed frames | An unintended change elsewhere | Task 5 checks that the diff of `scene-set.txt` touches only those frames' `image`, `cost` and `modelled` lines |
| Builders in `crates/framebind-android`, `crates/framebind-core/src/app/wipe.rs` and `plugins/live-update/**` | Conflicts | This work touches none of those files |

## 14. Decided 2026-12-04

1. **Measure first: done.** A Test Lab run of a test build with `DIM` at 0 read 1.02 times the twin's energy per frame, against 1.36 with the dim (§1). The dim carries the gap; F4 is built.
2. **The names:** `Visual::darken` (field and builder) and `Scene::set_darken`, the alpha of black: 0 is unchanged, 0.3 is 30% darker. The navigator sets `darken = DIM × cover` on the page below.
3. **Exactly today's pixels.** The design darkens what today's dim covers and nothing else: the page's background and everything the page paints in the main walk, overlays drawn over its content included (§4.6). Today's dim does not cover the on-top elements and the focus ring, which are painted after it, so they are painted at darken 0 and look as today.
4. **The gate's bound** is accepted: flat pixels bit for bit, and on S7 at most 2 levels at antialiased and translucent pixels. In general the bound is up to one level per stacked translucent layer (§7).
5. **The colour-glyph shader change** is accepted as part of the design, with its three re-pinned SPIR-V entries (§4.3).
6. **If the device still reads behind after F4,** task 7 records the reading, and a remaining gap of more than the spread goes to the maintainer with the numbers, as an open item, not as more work in this plan (§11).
