# A scale in the element transform (design)

**Status:** approved as proposed (the maintainer, 2026-12-01): the public names (`Transform::scale`, `Transform::scale_about`, `Transform::then_translate`, the fields `scale` and `pivot`, `MAX_TRANSFORM_SCALE` and `MIN_TRANSFORM_SCALE`), the pivot as fractions of the box, gesture deltas in screen dp, linear glyph sampling while scaled (with the atlas gutter if it is missing), and the scene S8. The direction is approved ("both, in two steps", the maintainer, 2026-12-01): step 1, a fading dialog and `Env::reduce_motion`, is being built in `framebind-widgets/src/dialog.rs` and `framebind-core`'s `Env`; this design is step 2. Nothing here is built. The plan is [`../plans/2026-12-01-scale-transform.md`](../plans/2026-12-01-scale-transform.md).

**Decision ids (labels, proposed):** D-API-19 (the public names of the scale), D-RENDER-21 (the scale is applied in the paint walk; text is sampled with linear filtering while scaled).

**Code facts read on 2026-12-01** (each task of the plan reads its files again):

- `framebind-core/src/style.rs`: `Transform` is `#[non_exhaustive]` with public `dx` and `dy` (dp), `Transform::IDENTITY`, `Transform::translate`, and `Default`. Its doc says a scale may come and that `bind_transform` destructures it exhaustively so a new field fails to compile there.
- `framebind-core/src/view.rs` `BuildCx::bind_transform`: moves `e`'s children, "its own box stays put"; clamps each coordinate to ±`MAX_DP`, NaN to 0; writes `Tree::set_transform(e, (dx, dy))`.
- `framebind-core/src/element.rs`: `Element::transform: (f32, f32)`.
- `framebind-core/src/paint.rs`: the walk is an explicit stack of `Step::Paint(Paint { id, origin, clip, scroller, opacity, lifted })`; `push_children` adds `element.transform` to each child's origin (line 541); everything pushed to the scene is `dp * self.scale` (`px_rect`), where `self.scale` is the viewport's px per dp. `Hit { id, origin, x, y, w, h }` holds the painted box in absolute dp and the unclipped border-box origin; a pointer minus `origin` is local dp.
- Readers of `Hit::origin` and the painted origins: `app.rs` 1053 (painted origins for input), 1414 (a press at a box's centre), 2859 to 2925 (where the next paint puts a target, for reveal); `app/hit_path.rs` 62; `editable.rs` 99 and 507 (local point to caret px); `accessibility.rs` (every node's bounds are its hit box; the window root alone carries the viewport scale as an `Affine`; line 888 adds an editor's origin to its runs).
- `framebind-core/src/canvas.rs` `Painter`: `origin` (dp, ancestors' translations included) and `scale` (px per dp); it maps dp to px with a translation and one factor.
- `framebind-text` `TextPainter::draw_layout(scene, layout, origin, color)`: pushes the glyphs of a layout laid out at a px width; layouts and glyph rasters are keyed by px size.
- `framebind-render`: `Quad`, `Shadow`, `Glyph`, `ColorGlyph`, `Line`, all in physical px. A glyph's atlas rectangle `uv` is independent of its `bounds` (`glyph.wgsl`: `uv = (uv.xy + corner * uv.zw) / atlas_size`), so a glyph quad drawn larger or smaller than its raster samples the whole raster. The atlas sampler is `NEAREST` for both filters (`vulkan/pipelines.rs` 1063, pinned by `vulkan/pipelines/tests.rs` 172).
- Stage 2 (the opaque path, the default since 2026-11-30) reads final px bounds of each `Quad`; stage 3 (partial redraw, paused in the Lab since 2026-11-30) hashes the packed instance bytes and their px extents (`damage.rs`).
- The Compose twin's dialog (`benchmarks/android-compose/.../SheetsScreen.kt`, `FixtureDialog`) is a platform `Dialog` window; it animates in and out (about 50 frames each way on the Poco, `benchmarks/results/android/2026-12-01-poco-evening-round.md` line 48). The gallery's dialog has no motion today.

## 1. The problem

A dialog on Android enters at 0.9 scale and 0 alpha and grows to 1.0 and full alpha; it leaves the other way. Menus, popups and Material container motion use the same kind of scale. Framebind's `Transform` is a translation only, so a widget cannot draw a subtree smaller or larger than its layout. Step 1 gives the dialog a fade; this step adds the scale.

## 2. Goals and non-goals

Goals:

- A uniform scale about a pivot, on the same `Transform` that `bind_transform` already takes, composed with its translation.
- Everything in the subtree scales together: boxes, radii, borders, shadows (blur and extent), lines, icons, canvases, text, the focus ring.
- Input and accessibility follow the paint: a scaled child is hit where it is drawn, and its node's bounds are the box it is drawn in.
- At scale 1, every scene is byte-equal to today's (§9).
- No heap operation per frame (rule 11), no frame at rest.

Non-goals:

- **Non-uniform scale (different x and y factors), rotation, skew, perspective.** Each breaks something the renderer relies on: radii stop being circular under non-uniform scale, and rotation makes clips and hit boxes non-axis-aligned. A later design can add them with a matrix path; this one keeps every mapped rectangle a rectangle.
- **Scaling the element's own box.** As with the translation, the transform applies to the element's children; the element's own box, background and shadow stay put. A widget that wants its whole panel scaled wraps the panel in an element that carries the transform (the dialog does, §10).
- **Layout.** Layout frames do not change; a scale is a paint effect, like the translation today.

## 3. The public API

### 3.1 Options

| Option | Shape | Verdict |
| --- | --- | --- |
| A. Two new fields on `Transform` | `scale: f32` and `pivot: (f32, f32)` as fractions of the binding element's box; constructors for each use | **Chosen** |
| B. A separate `Scale` type and `BuildCx::bind_scale` | a second binding beside `bind_transform` | Rejected: two bindings on one element raise the question of their order, and rule 39 asks for a small surface. |
| C. A general 2D affine (`[f32; 6]`) | one matrix | Rejected: invites rotation and skew, which §2 rules out; the pivot becomes the caller's arithmetic. |
| D. The pivot in dp, not fractions | `pivot: (f32, f32)` dp from the box's top-left | Rejected as the default: the common pivot is the centre, and in dp the caller must read the element's layout frame every time it changes size. Fractions match Compose's `TransformOrigin` and Android's default `pivotX`/`pivotY` (the view's centre). |

### 3.2 The proposed names (**needs the maintainer's word**)

On `Transform` (`#[non_exhaustive]` already; rule 40 holds: fields added, nothing removed):

- `pub scale: f32`: the uniform factor; 1 is no scale.
- `pub pivot: (f32, f32)`: the point that stays put, as fractions of the binding element's border box ((0, 0) top-left, (0.5, 0.5) the centre, the default).
- `Transform::scale(factor: f32) -> Transform`: a scale about the centre, no translation.
- `Transform::scale_about(factor: f32, pivot: (f32, f32)) -> Transform`: a scale about `pivot`.
- `Transform::then_translate(self, dx: f32, dy: f32) -> Transform`: adds a translation to a scale (`#[must_use]`), for a menu that grows and slides.
- `Transform::IDENTITY` gains `scale: 1.0, pivot: (0.5, 0.5)`; `Transform::translate` keeps its signature and sets `scale: 1.0`.
- Limits (rule 41): `pub const MAX_TRANSFORM_SCALE: f32 = 8.0` and `pub const MIN_TRANSFORM_SCALE: f32 = 0.0` in `style.rs`.

Alternatives for the maintainer: `scaled` for `scale`, `scale_around` or `scale_at` for `scale_about`, `origin` for `pivot` (Compose's word, but `origin` already means the painted top-left throughout `paint.rs` and `canvas.rs`, so `pivot` avoids a clash; rule 87 on one name per idea).

### 3.3 The order and composition

A transform maps a child's point `q` (dp, as laid out) to `P + k * (q - P) + (dx, dy)`, where `P` is the pivot in absolute dp on the binding element's box and `k` is `scale`. Scale first, then translate: a menu that grows from its anchor and slides keeps its pivot at the anchor.

Nested transforms compose as each element's map applied to its children's mapped points: the walk carries one accumulated map `x' = a + z * x` per axis (one shared `z`, two offsets), the same shape at every depth, so nesting costs two multiply-adds per point. The pivot of an inner transform is its binding element's box as drawn by the outer transforms.

### 3.4 Bad values

`bind_transform` already clamps `dx` and `dy`. A scale is clamped to `MIN_TRANSFORM_SCALE..=MAX_TRANSFORM_SCALE`; NaN is 1 (the identity, so a broken animation shows the layout, not nothing); a pivot is clamped to 0..=1 per axis, NaN 0.5. A scale of exactly 0 (after clamping) paints none of the subtree and hits none of it, as a fully faded subtree is painted but not hit today: the walk does not descend, so no division by 0 is ever reached (§6).

## 4. Where the scale is applied

### 4.1 Options

| Option | How | Cost | Verdict |
| --- | --- | --- | --- |
| A. In the paint walk | Every rect, radius, border width, shadow blur and offset, line end and width, and glyph quad is mapped on the CPU before it is pushed | Two multiply-adds per coordinate on the scaled subtree only; no new instance field, no shader change for quads, shadows and lines | **Chosen** |
| B. A per-instance matrix in the shaders | Each instance carries `(z, ax, ay)`; every vertex shader maps it | Twelve more bytes in every instance of every frame (scaled or not); every pipeline set (today's, 0b, clamped, depth) changes; the clamp of stage 1, the interiors of stage 2, the damage extents of stage 3 and the cost model all read px bounds and must each learn the map | Rejected |
| C. A per-draw matrix (push constant) | A scaled subtree is its own batch with a map in the push constants | A batch split per scaled subtree, and the same four readers of px bounds as B | Rejected |
| D. Draw the subtree to a texture and scale the texture (what Android does: the window manager scales the dialog window's buffer) | An offscreen layer per scaled subtree, composited as one textured quad | Memory for the layer (a full-width dialog at 2.75 px/dp on the Poco is several MB), a render pass switch, and the layer caching the renderer design weighed and set aside (renderer design §4.6) | Rejected for now; it is the path to rotation and to cheap repeated frames of a static subtree, and belongs with §4.6 if that returns |

Why A: the renderer's stages are built on final px bounds (the snapped clip of stage 1, the opaque interior and strips of stage 2, the damage extents of stage 3, the cost model). With the map applied before the scene, each of them sees an ordinary quad with fractional bounds, which they already handle. The renderer does not learn that a scale exists, except for glyph sampling (§5).

### 4.2 What the walk maps

The walk keeps the accumulated map in each `Paint` step as `zoom: f32` beside the existing `origin` (whose meaning becomes "the parent's content origin as drawn"). `push_children` computes each child's origin and zoom from the parent's transform. In the element's own paint (boxes, text, icon, canvas, ring), a dp length `l` becomes `l * zoom` before `* self.scale`, and a dp point is `origin + zoom * local`. Concretely:

- `Quad`: bounds mapped; `radii * zoom`; `border_width * zoom`.
- `Shadow`: bounds (with its offset) mapped; `radius * zoom`; `blur * zoom`, so the spread (3 sigma) scales with the box. Culling (`culled`) uses the mapped box with the mapped spread.
- `Line`: ends mapped; `width * zoom`. A line thinner than 1 px after scaling takes today's rule (1 px wide, fainter).
- Icons and glyphs: quad bounds mapped; atlas rect unchanged (§5).
- Canvas: `Painter` keeps its one-factor mapping `(origin + local) * scale` and its public API, so `Place.origin` is the drawn origin divided by the zoom (exact at 1.0) and `Place.scale` the viewport scale times the zoom; a canvas's own text and icons are made at the scaled size.
- Focus ring: drawn around the mapped box with `RING_WIDTH_DP * zoom` and `RING_OFFSET_DP * zoom`, so it shrinks with the panel as Android's does.
- Editors: the caret and selection marks are quads and scale like quads; the caret's blink is unchanged.

## 5. Text while scaled

### 5.1 Options

| Option | Look | Cost | Verdict |
| --- | --- | --- | --- |
| A. Glyphs from the atlas at their unscaled raster, drawn into the scaled quad with linear filtering | Slightly soft text during motion, like Android's scaled window; exact again at scale 1 | No new raster, no layout; one sampler choice per glyph draw | **Chosen** |
| B. Re-raster at `px * zoom` every frame | Sharp at every step | A new layout and new rasters per distinct size: a 150 ms enter at 60 Hz is 9 sizes, at 120 Hz 18, each laying out the dialog's text again and filling the atlas with sizes used once; breaks rule 11 (layout allocates) and churns the atlas | Rejected |
| C. Atlas rasters at nearest filtering (today's sampler) | Jagged, shimmering edges while scaling | none | Rejected: visibly worse than Android |
| D. Re-raster only at the end of motion | as A, then sharp | as A | Not needed: at the end the scale is 1, where A already draws today's exact glyphs |

What Android does: the dialog enter and exit animations (`@android:anim/dialog_enter`, `dialog_exit` in AOSP, scale 0.9 to 1.0 and alpha) run in the window manager, which scales the dialog window's composited buffer with bilinear filtering; text is not re-rastered during the animation. Option A matches that look. (The animation resource names and values are from AOSP's framework resources; plan task 8 records the twin's measured duration and curve from the device rather than from this note.)

### 5.2 How linear filtering is chosen

The atlas sampler is `NEAREST` today and is pinned by a test, so a glyph drawn 1:1 is byte-exact. A glyph whose quad size differs from its atlas rect takes the linear path:

- `Glyph` and `ColorGlyph` gain nothing public: the scene marks a glyph as scaled when its bounds' size differs from its `uv` size (a comparison the packer makes, in place).
- The descriptor set gains a second sampler (`LINEAR`, clamp to edge); the glyph and colour-glyph fragment shaders choose per instance from one flag bit in the instance's existing padding (the packing of stage 2 keeps sequence numbers there; plan task 1 confirms a spare bit, or the flag goes into the colour's unused byte of the clip word; the cheaper of the two is chosen there and recorded).
- Linear filtering reads neighbouring texels, so each atlas entry needs one texel of empty padding. `framebind-text/src/colr/glyph.rs` has `PAD = 1.0` for colour glyphs; plan task 1 reads the grey atlas's packer and adds a one-texel gutter if it has none. A gutter costs atlas area, not per-frame work.
- At scale 1 the flag is clear and the shader samples `NEAREST` as today: byte-equal (§9).

Rejected: a second glyph pipeline or batch kind for scaled glyphs. It splits batches inside a dialog's text and adds a pipeline to each of the four sets; the flag costs one select in the fragment shader.

## 6. Hit testing and accessibility

`Hit` stores the painted box as drawn (mapped), so `hit_path`'s `contains` test is unchanged and a scaled child is hit where it shows. `Hit` gains `zoom: f32` (crate-private). Every reader that turns a pointer into local dp divides by it: `(pointer - origin) / zoom`. The readers are listed in the code facts above; plan task 4 greps for every use of `Hit::origin` and of the painted origins and changes each, with a test per reader. A subtree at zoom 0 is not walked, so no hit has zoom 0.

Gesture deltas (drag, fling) reach widgets in screen dp today. Under a scale they stay in screen dp (option chosen): the motions that scale (dialog enter and exit, a menu opening) do not drag what they scale, and a widget that needs local deltas divides by its own zoom. The rejected option, local deltas everywhere, changes every recognizer for a case no current widget has.

Accessibility: every node's bounds are its hit box (`accessibility.rs`, module doc), so a scaled node's bounds are its drawn box with no node transform; the window root keeps the only `Affine`. An editor's text runs (line 888) map through its origin and zoom. TalkBack's focus rectangle therefore follows the panel as it grows. The plan keeps this covered by automated tests (the maintainer does not walk TalkBack by hand).

The reveal check (`app.rs` 2859 to 2925, "where the next paint puts" a target) composes the same map, so a reveal inside a scaled subtree aims at the drawn box.

## 7. Clips

Built as written, with one note: the translation of a transform is in the dp of the binding element's parent, so under an outer scale it is multiplied by that scale's zoom (`child_space` in `paint.rs`); at zoom 1 it is today's addition. The walk keeps clips in dp in drawn space. A clipping element inside a scaled subtree has its box mapped before it becomes the clip, so the clip is the drawn box (still an axis-aligned rectangle, because the scale is uniform and has no rotation). The binding element's own clip (a scroll viewport) is its own box and does not scale, as its own box does not move under a translation today. `scroller` (the visible box of the nearest clipping scroller) is mapped the same way. Stage 1 snaps each clip to whole px as today; a scaled clip is just a clip with fractional edges.

## 8. The renderer's stages

- **Stage 1 (clamping):** unchanged. Glyph quads clamp to the snapped clip as today; the linear flag only changes sampling.
- **Stage 2 (the opaque path):** a scaled opaque quad stays opaque: its fill and border alphas do not change, and the interior rule (§6.2 of the renderer design) is computed from its px bounds, which may be fractional, as any quad's can. Depth sequence numbers and runs are unchanged: the map changes positions, not draw order. A scale does make interiors smaller during motion and can drop one under the 256 px floor; that is the existing rule.
- **Stage 3 (partial redraw, paused):** damage comes from the packed instance bytes and extents, so a frame of scale motion is damage over the old and new extents of every scaled instance, with no new rule. A dialog's whole panel changes each frame of its enter, which usually passes `MAX_DAMAGE_PERCENT` and draws whole; that is correct.
- **The cost model:** reads px bounds, so a scaled scene is costed as drawn. One new scene in the scene set (§9) gives the motion a cost.

## 9. What does not change at scale 1

The scale path is taken only when the accumulated zoom is not exactly 1.0. At exactly 1.0 the walk runs today's arithmetic (`origin + transform` additions in today's order) and today's `* self.scale`, because `P + 1.0 * (q - P)` is not always bit-equal to `q` in `f32`. A child of a subtree that scales back to exactly 1 also returns to today's path only if its accumulated zoom is exactly 1.0; otherwise it takes the mapped path (a nested 0.5 then 2.0 is mapped, which is correct and not byte-promised).

Proof:

1. The scene-set golden hashes (`screenshots/reference/scene-set.txt`) are unchanged by every task.
2. A new test paints a tree with and without `bind_transform(e, || Transform::IDENTITY)` (and with `Transform::scale(1.0)`) and compares the scene's instance bytes: equal.
3. The atlas sampler test (`pipelines/tests.rs` 172) still pins `NEAREST` for the existing binding; the new `LINEAR` sampler is a second binding with its own test.
4. The SPIR-V of every pipeline set other than the glyph and colour-glyph shaders is unchanged (pinned by hash as stage 1 did); for those two, a reference-renderer test shows byte-equal output with the flag clear.

## 10. The first user: the dialog

After step 1 (fade and `reduce_motion`), the dialog's panel sits in a wrapper element that binds `Transform::scale(s)` with `s` from the same animation as the alpha: enter 0.9 to 1.0, exit 1.0 to 0.9, with the alpha going 0 to 1 and back. The scrim fades and never scales. With `Env::reduce_motion` on there is no scale (and step 1's rule for the fade applies). Durations and curves come from step 1's animation; plan task 8 compares them with the twin's measured frames. The panel is hit where drawn during motion; a tap during the exit lands on the shrinking panel or on the scrim beneath it, as on Android.

## 11. Rule 11: no allocation per frame

- `Paint` grows by one `f32`; the walk's stack is the kept `Vec` it is today.
- `Element::transform` becomes a small `Copy` struct (`dx, dy, scale, pivot`); `set_transform` writes it in place and marks a repaint only on a change, as today.
- `Hit` grows by one `f32`; the hit list is the kept `Vec` it is today.
- Text takes the drawn glyph quads from the layout already laid out at the unscaled width; no new layout and no new raster during motion (§5).
- An animated scale writes a signal per frame like any animation (the existing exception in rule 11 for motion); at rest no frame is requested.
- Tests (guideline 31): a heap-count test over frames of an animated scale (0 heap operations per steady frame after the first), and a no-frame-at-rest test after the dialog's enter settles.

## 12. The native twin comparison (rule 17)

The Compose twin's dialog already animates in and out (`SheetsScreen.kt`, `FixtureDialog`, a platform `Dialog`), so the twin needs no new page: the gallery's Sheets page dialog with step 1 and step 2 is compared with it, release build against release build, on the Poco and the Test Lab Pixel 8. Recorded per open and close: frames drawn, the durations of the enter and exit (from frame timestamps), UI-thread CPU per frame, GPU time per frame (timestamps), and frames over budget. The results file goes in `benchmarks/results/android/`, and it states the one difference that is not a choice: Android scales a composited window buffer in the compositor, so part of the twin's cost lands in SurfaceFlinger, which probe 8's compositor report (`scripts/lab-energy-compositor-report.ts`) measures for both apps.

## 13. How it is measured

- **Host:** the reference renderer's images of the new scene S8 (proposed name: "dialog at 0.95", a dialog panel with text, a shadow, a border, an icon and a button, at scale 0.95 about its centre) and of S3 at scale 1 (byte-equal); the cost model's figure for S8.
- **Poco (debug and release):** `scripts/measure.sh` over ten opens and ten closes of the Sheets dialog: frames per open and close, `ui_avg_us` and its peak, GPU timestamps per frame; settled memory within the budget of AGENTS.md "Device check" (the scale adds no memory beyond the atlas gutter).
- **Test Lab Pixel 8:** the same sequence through `scripts/lab-energy.sh` with the CPU report, for the CPU focus that is the current priority (2026-11-30).
- **Pass:** at scale 1, every hash byte-equal; during motion, no frame over budget on the Poco in release, UI-thread CPU per frame of motion within 10% of the fade-only dialog of step 1 (the mapping is a few multiply-adds per instance); no heap operation per steady frame.

## 14. Risks

| Risk | Where it shows | Guard |
| --- | --- | --- |
| A reader of painted origins misses the zoom, so a tap or caret lands off | input inside a scaled subtree | plan task 4 lists every reader by grep and adds a test per reader |
| Bit drift at scale 1 | the goldens | the exact-1.0 branch and §9's tests |
| Atlas bleed under linear filtering | a faint line at glyph edges during motion | the one-texel gutter, a reference test that samples a glyph's edge at 0.9 |
| Soft text during motion is judged worse than the twin | the look | the twin comparison; Android's window scale is soft too; option B stays documented |
| Interiors shrink below 256 px during motion and the opaque path draws more blended area for those frames | GPU time during motion | measured in §13; brief by design |
| Scale above 1 magnifies glyph rasters and looks blurred | later users (a popup overshoot) | `MAX_TRANSFORM_SCALE` caps it; a user above about 1.1 is noted in the doc of `Transform::scale` |
| `dialog.rs` is being changed by step 1 now | merge conflict | plan task 8 starts after step 1 is committed and reads the file fresh |

## 15. Open questions for the maintainer

1. The public names (§3.2): `scale`, `pivot`, `Transform::scale`, `Transform::scale_about`, `Transform::then_translate`, `MAX_TRANSFORM_SCALE`, `MIN_TRANSFORM_SCALE`.
2. The pivot as fractions of the binding element's box (chosen) against dp.
3. Gesture deltas in screen dp under a scale (chosen) against local dp.
4. Linear filtering while scaled (chosen) against re-rastering; and the one-texel atlas gutter if the grey atlas has none.
5. Whether menus and popups (later users) need scale above 1 (an overshoot); the cap is 8 and the doc warns past about 1.1.
6. The new scene S8 in the scene set (its golden hash is new; the others stay).
7. Group opacity, outside this spec: step 1's fade (`7476c6f4`) multiplies each instance's alpha, so mid-fade the card's surface, button fills, text and shadow are each translucent and the scrim and the page show through them, while Android fades the dialog's window as one layer. The scale does not change this. Fading a subtree as one layer needs it drawn to an offscreen target first (the layer cache that the renderer design set aside, §4.6) or an equivalent; it is a separate gap for the maintainer to rank.
