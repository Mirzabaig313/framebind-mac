# COLRv1 colour emoji (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Emoji draw in colour on phones whose only emoji font is COLRv1. The maintainer's POCO X8 Pro (HyperOS) has only `NotoColorEmoji.ttf` (COLRv1) and `NotoColorEmojiFlags.ttf`, so today every emoji except flags is blank.

**Architecture:**
- `ttf-parser` 0.25.1 (already in the APK through rustybuzz) walks a glyph's COLRv1 paint graph and calls a `colr::Painter` with outline, paint, clip, layer and transform steps.
- We write that painter in `ui-text`: a CPU rasteriser that builds paths, fills coverage with `zeno` (already in the APK through swash), and shades solid, linear, radial and sweep gradients. It also handles clips, offscreen layers with the COLR composite modes, and affine transforms.
- The result is a premultiplied RGBA bitmap at the glyph's pixel size, packed into the existing colour atlas. Nothing changes in the GPU path.
- The maintainer chose to build this ourselves (2026-11-11) rather than add `skrifa`.

**Tech Stack:** Rust 1.99 workspace `mobile/`; `ttf-parser =0.25.1` and `zeno =0.3.3` become direct dependencies of `ui-text`. These are the versions already in `Cargo.lock`, so the app carries no new crate. Existing pieces: the colour atlas, the `ColorGlyph` batch and `emoji_without_color`.

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §4.3 (colour emoji atlas) and §5. The M2b plan's "After the maintainer's phone test" notes in `mobile/docs/plans/2026-11-11-m2b-scroll-motion.md` describe the gap.

## Global Constraints

### Dependencies

- No new crates in the tree. `ttf-parser` and `zeno` are added to `[workspace.dependencies]` at exactly the versions in `Cargo.lock`, with a comment that they are already shipped through rustybuzz and swash. Keep their feature sets: check `cargo tree -e features -i ttf-parser` before and after, and don't enable anything that adds code.
- `#![forbid(unsafe_code)]` stays in ui-text.

### Behaviour

- **Robustness.** A malformed COLR table, a cyclic or very deep paint graph, huge transforms, NaN coordinates or a zero-size glyph never panic and never allocate without bound.
  - Cap the paint depth at 64. ttf-parser has its own guard; add ours on top for layers and clips.
  - Cap the canvas at the atlas's maximum glyph size.
  - When something fails, fall back to drawing the base glyph's monochrome outline. If that is empty, set the existing `emoji_without_color` diagnostic.
- **Colours.**
  - Palette 0.
  - Foreground (palette index 0xFFFF) is black, as for COLRv0 (documented).
  - Stop alpha multiplies the palette alpha.
  - Compositing is in premultiplied linear-light or sRGB space; pick sRGB (8-bit, like browsers and Skia for COLRv1) and document it.
- **Quality.**
  - Antialiased coverage from zeno.
  - Gradients evaluated per pixel at pixel centres.
  - Output is premultiplied RGBA8, which the colour-glyph path un-premultiplies into its straight-alpha atlas (check what the atlas expects and match it).
- **Performance.** A 48 px emoji rasterises in well under 2 ms on the Mac in release. Measure it. Results are cached in the atlas like other colour glyphs, so each glyph is drawn once per size.

### Checks and output

- Checks from `mobile/`:
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p platform-android -p ui-render -- -D warnings`
- For the last task, also `./scripts/build-android.sh release --allow-screenshots`.
- No commits. List changed files.

## Review Focus

1. **Gradient geometry matches the OpenType spec.**
   - Linear: p0/p1/p2 with the p2 rotation rule (project onto the line perpendicular to p0p2).
   - Radial: two-circle (c0, r0, c1, r1), including the cases where one circle contains the other and r0 = 0.
   - Sweep: the angle is measured counter-clockwise in font space (y up), so watch the y-flip to pixel space.
   - Extend modes Pad, Repeat and Reflect, with stops outside 0..1 and stops at equal offsets.
   - Tests check analytic pixel values.
2. **Transforms and the y-axis.** Font units have y up and pixels have y down. Nested transforms (translate, scale, rotate and skew about a centre, matrix) compose in the right order, and gradients use the inverse transform at their paint time.
3. **Composite modes.** All 28 COLR modes: Clear, Src, Dest, SrcOver, DestOver, SrcIn, DestIn, SrcOut, DestOut, SrcAtop, DestAtop, Xor, Plus, Screen, Overlay, Darken, Lighten, ColorDodge, ColorBurn, HardLight, SoftLight, Difference, Exclusion, Multiply, Hue, Saturation, Color and Luminosity. Each follows the W3C Compositing and Blending formulas on premultiplied pixels and is tested against hand-computed values.
4. **Clips.** Nested glyph clips and clip boxes intersect. A clip pushed inside a layer is popped before the layer composites. Antialiased clip edges multiply coverage.
5. **Real emoji.** With a small checked-in subset of Noto Color Emoji COLRv1 (OFL), common emoji draw non-empty with their expected dominant colours and no NaN or transparent holes: 😀, 👍🏽, ❤️, 🎉, 🚀, 👨‍👩‍👧 and a keycap.

---

### Task 1: COLRv1 painter and rasteriser in `ui-text`

**Files:**
- Create: `mobile/crates/ui-text/src/colr/{mod.rs,canvas.rs,path.rs,gradient.rs,composite.rs}`
- Modify: `mobile/crates/ui-text/src/lib.rs`, `mobile/crates/ui-text/Cargo.toml`, `mobile/Cargo.toml`

**Interfaces:**
- Produces:
  ```rust
  pub(crate) struct ColrRaster { .. }   // owns a premultiplied RGBA8 canvas w×h, a layer stack, a clip stack, a transform stack
  impl ColrRaster {
      pub(crate) fn new(width: u32, height: u32, font_to_px: Affine) -> Self;   // font units → pixel space, y flipped
      pub(crate) fn finish(self) -> Vec<u8>;                                     // premultiplied RGBA8, row-major
  }
  impl<'a> ttf_parser::colr::Painter<'a> for ColrRaster { .. }   // outline_glyph via ttf_parser::Face::outline_glyph into a zeno path; paint; push/pop clip, clip box, layer, transform
  pub(crate) struct Affine { pub a: f32, pub b: f32, pub c: f32, pub d: f32, pub e: f32, pub f: f32 }   // with compose, invert, apply
  ```
  - The painter needs the `Face` to outline glyphs. Hold a `&Face` (lifetime) or an outline callback; pick one and document it.
  - Gradient stops come from `ttf_parser` (`stops(palette, variation coords)`); use default coordinates, since there are no variations.
- [ ] **Step 1: Write the failing unit tests.** They drive the `Painter` trait directly with synthetic steps; no font is needed for most.
  - `solid_square_fills_exact_pixels`
  - `transform_translate_scale_rotate_skew_compose`
  - `y_axis_is_flipped`
  - `linear_gradient_p2_rotation_rule`
  - `linear_extend_pad_repeat_reflect`
  - `radial_two_circle_including_contained_and_r0_zero`
  - `sweep_counter_clockwise_in_font_space`
  - `stops_with_equal_offsets_and_outside_unit_range`
  - `clip_glyph_and_clip_box_intersect`
  - `layers_composite_with_every_mode` (all 28 modes, each against hand-computed premultiplied values for a fixed pair of colours)
  - `antialiased_edges_partial_coverage`
  - `nan_and_huge_inputs_never_panic`
  - `deep_nesting_is_capped`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5:** Measure the stripped arm64 `.so` delta (it may be near zero until Task 2 uses the painter). **List changed files.**

---

### Task 2: Use it for COLRv1 glyphs, with a real-font fixture

**Files:**
- Modify: `mobile/crates/ui-text/src/{font.rs,layout.rs,fallback.rs}`; tests and fixtures in `mobile/crates/ui-text/tests/fixtures/`.
- Create:
  - `mobile/crates/ui-text/tests/fixtures/NotoColorEmoji-COLRv1-subset.ttf`: about 10 emoji, subset with fontTools `pyftsubset`. If fontTools isn't installed, install it into a throwaway venv in the scratchpad. The source is the OFL `Noto-COLRv1.ttf` from `googlefonts/noto-emoji` at a pinned tag; record the URL, the tag and the subset command in `fixtures/README.md`.
  - `mobile/crates/ui-text/tests/fixtures/OFL-NotoColorEmoji.txt`, the licence.

**Interfaces:**
- Consumes: Task 1 `ColrRaster`.
- Produces:
  - A colour glyph from a COLRv1-only font is drawn with `ColrRaster` at its pixel size.
  - Its bounds come from the ClipList box when present (scaled and y-flipped), otherwise from the union of painted outline bounds, plus 1 px of padding.
  - The result goes into the colour atlas exactly like CBDT/COLRv0 glyphs, including the negative cache and the size limits.
  - `emoji_without_color` is now set only when COLRv1 drawing fails.
  - COLRv0 and bitmap fonts keep their swash path.
- [ ] **Step 1: Write the failing tests:**
  - `colrv1_emoji_draw_in_color` (each fixture emoji: non-empty, at least two distinct opaque colours, no NaN, bounds inside the atlas entry)
  - `dominant_colors_match` (😀: a yellow-ish dominant hue; ❤️: red; 🚀: has white or grey and red; checked as hue ranges, not exact pixels)
  - `zwj_family_draws_one_glyph`
  - `skin_tone_modifier_changes_colors` (👍 vs 👍🏽)
  - `keycap_draws`
  - `colrv1_drawn_once_per_size` (a rasterise counter)
  - `bad_colr_falls_back_to_outline_then_diagnostic` (a corrupted copy of the fixture)
  - `emoji_without_color_stays_false_for_colrv1`
- [ ] **Step 2: Run them.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS. Measure the rasterise time for a 48 px emoji in release and report it.
- [ ] **Step 5:** Record the `.so` delta. **List changed files.**

---

### Task 3: Gallery and phone build

**Files:**
- Modify: `mobile/crates/ui-gallery/src/{scripts.rs,tests.rs}` (the Text page's emoji status line and samples), spec §4.3 (the colour emoji row and the `.so` size), `mobile/README.md` if a check changed.

**Interfaces:**
- The Text page's emoji line shows "color emoji: yes" when the host reports no `EmojiWithoutColor`. Keep the existing host wiring.
- Add a "Faces and hands" sample line with at least six common emoji, and keep the ZWJ and flag lines.
- [ ] **Step 1: Write the failing test:** `text_page_draws_color_emoji_with_colrv1_fixture`. Use the fixture font in a test `FontCollection` where the emoji family is COLRv1; the scene has `color_glyphs` for the emoji lines and no blank gaps (each emoji cluster maps to a colour glyph).
- [ ] **Step 2: Run it.** Expected: FAIL. **Step 3: Implement. Step 4: Run.** Expected: PASS.
- [ ] **Step 5: Build the APK:**
  1. Run `./scripts/build-android.sh release --allow-screenshots` and copy the result to `~/Downloads/memento-m2b-gallery.apk`.
  2. Report the arm64 `.so` size against 2,904,336 B.
  3. List what to check on the phone: faces, hands with skin tones, family, flags, the mixed paragraph, and the footer time on the Text page.
- [ ] **Step 6: List changed files.**

---

## Execution notes (2026-11-11)

All 3 tasks were built and reviewed (Task 3 reviewed inline by the controller). `cargo test --workspace` passes; fmt, clippy and the arm64 NDK clippy are clean. The APK is `~/Downloads/memento-m2b-gallery.apk`. Stripped arm64 `.so`: 3,082,832 B (+178 KB for the COLRv1 renderer; about 3.1 of the 5 MB budget). A 48 px emoji rasterises in 97 µs mean (201 µs worst, 😀) on the Mac in release, once per glyph size.

### Decisions

- **Built ourselves**, on ttf-parser 0.25.1's COLRv1 `Painter` and zeno 0.3.3. Both were already in the APK and are now direct dependencies at the same versions, with no feature changes.
- **Canvas.** Premultiplied f32 sRGB, converted to RGBA8 by `finish()`, with full-size layers and a clip-mask stack.
- **Standard compliance.** All 28 W3C modes are implemented. The sweep angles get the spec's +1.0 bias, which ttf-parser 0.25.1 doesn't apply.
- **Robustness.**
  - While any push is ignored, nested pushes are ignored too, and `degraded()` reports it.
  - Geometry far outside the canvas is flattened and clipped with Sutherland–Hodgman to the canvas plus 1 px, instead of being clamped.
- **Bounds.** Taken from the ClipList, otherwise from the painted outlines, plus 1 px. Palette 0, foreground black.
- **Fallback.** `degraded()` or an empty result falls back to the outline. `emoji_without_color` is reported only when neither colour nor an outline is available.
- **Fonts.** `ColrV1` and `UnreadableColr` are now distinct kinds. A COLRv1 font listed first (Android 13+) wins emoji fallback by coverage.
- **Fixture.** A 32 KB OFL subset of Noto COLRv1, from noto-emoji tag `v2026-09-24-unicode18_0`, path `2D/fonts/`. Provenance is in the fixtures README.

### Parked

- Layers composite without re-applying enclosing clips: exact for SrcOver and every blend mode, with a 1 px AA fringe for the intersection modes.
- Fonts with both v0 and v1 records take the swash path.
- If a device's COLRv1 font maps regional indicators, they would shadow the flags font. Check on the phone.
- The +178 KB was not broken down with cargo-bloat.
