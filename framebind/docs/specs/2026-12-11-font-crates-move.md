# Moving the font crates to harfrust and skrifa, with script itemisation (design)

**Status:** built 2026-12-21 by [its plan](../plans/2026-12-11-font-crates-move.md) with option (c) of [D-TEXT-10](../decisions.md#d-text-10), without skrifa ([D-TEXT-11](../decisions.md#d-text-11)); the text below is the design as written on 2026-12-11. Roadmap R-OSS-4 and parity M24; decision [D-TEXT-05](../decisions.md#d-text-05) (the move approved on 2026-11-19; on 2026-12-11 the maintainer put it before the first public release, 0.1.0). Section 9 holds the questions for the maintainer.

**Code facts read on 2026-12-11** from the working tree (branch `redesign`, uncommitted changes of other sessions included). Each task of the plan reads its files again. Registry facts were read the same day from crates.io, the crates' repositories and the sources cargo downloaded; the spike of section 2.4 compiled and ran them.

---

## 1. Every use today

### 1.1 The crates and where they are declared

- `framebind/Cargo.toml` `[workspace.dependencies]`: `rustybuzz = "=0.20.1"`, `ttf-parser = "=0.25.1"` (its comment: "Already shipped through rustybuzz"), `swash = "=0.2.10"`, `zeno = "=0.3.3"`.
- `crates/framebind-text/Cargo.toml` is the only framework crate that depends on them. No other crate under `crates/` or `fuzz/` names `rustybuzz`, `ttf_parser` or `swash` (searched): `framebind-android`, `framebind-apple`, `framebind-host`, `framebind-test` and the gallery reach fonts only through `framebind-text`'s public API (`Font`, `FontData`, `FontCollection`, `TextPainter`).
- `Cargo.lock` holds, besides the two crates and their own dependencies (`core_maths`, `libm`, `log`, `smallvec`, `bitflags`, `bytemuck`, `unicode-bidi-mirroring`, `unicode-ccc`, `unicode-properties`, `unicode-script`), **skrifa 0.44.0, read-fonts 0.41.0 and font-types 0.12.7, through swash 0.2.10**. So skrifa is already in the APK today; D-TEXT-03's rejected option ("skrifa's COLRv1 painter (a new dependency …)") no longer holds as written.
- `deny.toml` `[advisories] ignore`: RUSTSEC-2026-0206 (rustybuzz unmaintained) and RUSTSEC-2026-0192 (ttf-parser unmaintained).

### 1.2 Call sites, by file (all under `crates/framebind-text/src/`)

| File | Crate and call | What it does |
| --- | --- | --- |
| `font/mod.rs` | `rustybuzz::Face::from_slice` (`Font::face`) | The shaper's face, built again on every call: shaping, coverage, line metrics, colour format. |
| `font/mod.rs` | `ttf_parser::Face::parse` (`Font::ttf_face`) | The plain parser view for COLRv1 painting, weight decisions and the size check of a glyph. |
| `font/mod.rs` | `swash::FontRef::from_index` (`Font::font_ref`) | The rasteriser's view; `Font::from_data` refuses a font swash cannot open. |
| `font/mod.rs` | `face.raw_face().table(rustybuzz::ttf_parser::Tag)`, `face.tables().colr` (`Font::color_format`) | Which colour format a font has: `sbix`, `CBDT`+`CBLC`, `COLR` v0 layers with `CPAL`, COLRv1 that ttf-parser reads, an unreadable `COLR`. |
| `font/mod.rs` | `ttf_parser::fonts_in_collection` (`collection_fits`) | The hostile-font pre-pass: the collection header's face count fits the file. |
| `font/mod.rs` | `ttf_parser::RawFace::parse`, `.table(Tag)` (`counts_fit`, `variation_stores_fit`) | The pre-pass reads the table directory, then checks counts in `cmap` (records, format 12, 13 and 14 lists), `COLR` v1 lists, and the item variation stores of `HVAR`, `VVAR`, `MVAR`, `GDEF`, `COLR`; refuses a face with `CFF2` and `fvar` (D-TEXT-06). The checks themselves read raw bytes (`be16`, `be32`). |
| `font/guard.rs` | `rustybuzz::Face::from_slice` inside `catch_unwind` (`shaper_face_builds`) | Refuses a font on which rustybuzz 0.20.1 panics while it builds its face (a `GSUB`/`GPOS` coverage range that ends below its start overflows in a build with overflow checks). Shaping itself is not inside `catch_unwind`. |
| `font/face.rs` | `ttf_parser::fonts_in_collection`, `RawFace::parse`, `name::Table::parse`, `name_id`, `PlatformId` (`find_postscript`) | The face of a collection with a given PostScript name, through the `name` table, then `fvar` named instances (D-TEXT-09). |
| `shape/mod.rs` | `rustybuzz::UnicodeBuffer`, `guess_segment_properties`, `set_direction(LeftToRight)`, `rustybuzz::shape(&face, &[], buffer)`, `glyph_infos`, `glyph_positions` (`shape_run`) | Shaping one font run: a new face and a new buffer per run, script and direction guessed from the run's first strong letter, direction then forced left to right (`ltr`), glyph id cut to `u16` (else 0), positions scaled by `px / units_per_em`. |
| `weight/mod.rs` | `ttf_parser::Face` (the rustybuzz face derefs to it), `set_variation(wght)`, `variation_axes`, `tables().hvar`, `tables().avar`, `weight()`, `has_non_default_variation_coordinates`, `variation_coordinates` (`vary`, `raster`, `wght_axis`) | Every weight decision: shaping sets `wght` on its face; rasterising gets normalised coordinates for swash and a synthetic-bold strength. `wght_axis` refuses an axis without `HVAR` (rustybuzz's bounding-box advance adds `i16`s) and an `avar` map outside the spec (ttf-parser's `i16` arithmetic). |
| `wrap/mod.rs` | `font.face()`, `units_per_em`, `ascender`, `descender` (`Metrics::new`) | Line metrics of the primary font, once per layout. |
| `fallback/mod.rs` | `font.face()`, `tables().cmap`, `raw_face().table(b"cmap")`, `ttf_parser::cmap::{Format, Subtable}`, `Subtable::glyph_index`, `codepoints`, `is_unicode` (`Coverage::of`, `mark_subtable`, `mark_if_mapped`) | The code points a font covers, as a bitset, within a work bound: formats 4, 12 and 13 are walked from raw bytes; formats 0, 2, 6 and 10 through ttf-parser's lookups. |
| `layout/mod.rs` | `font.ttf_face()`, `ttf_parser::OutlineBuilder`, `outline_glyph` (`too_big_for_grey`) | The outline's bounding box, before rasterising, so a huge glyph is refused before a bitmap is made. |
| `layout/mod.rs` | `colr::draw(&ttf_face, ttf_parser::GlyphId, px)` (`rasterise`) | COLRv1 glyphs through the crate's own painter. |
| `layout/mod.rs` | `swash::scale::{ScaleContext, Render, Source, StrikeWith}`, `image::{Content, Image}`, `swash::zeno::{Format, Vector}` (`rasterise`, `TextPainter.scale`) | Everything else is rasterised by swash, unhinted, at a sub-pixel offset, with `normalized_coords` and `embolden`: colour bitmaps (`CBDT`, `sbix`, PNG decoded inside swash), `COLR` v0 layers, outlines as coverage. |
| `colr/mod.rs` | `ttf_parser::colr::{ClipBox, CompositeMode, Paint, Painter}`, `GlyphId`, `OutlineBuilder`, `Transform`; `impl GlyphOutlines for ttf_parser::Face` | `ColrRaster`, the COLRv1 painter: a premultiplied `f32` canvas, layer, clip and transform stacks, zeno coverage, all 28 blend modes. ttf-parser walks the paint graph and calls it. |
| `colr/glyph/mod.rs` | `Face`, `tables().colr`, `contains`, `clip_box(glyph, variation_coordinates)`, `paint_color_glyph(glyph, PALETTE, FOREGROUND, …)`, `units_per_em`, `raw_face().table(b"COLR")` (`draw`, `painted_bounds`) | One COLRv1 glyph: budget, bounds (clip box, else a bounds pass), placement, paint, blank check. |
| `colr/budget/mod.rs` | `ttf_parser::GlyphId` (type only) | `visits`: counts the paints the walk visits from the raw `COLR` bytes, before any walk (`MAX_PAINT_VISITS` 4,096; a cycle or nesting past 64 counts as over). |
| `colr/canvas.rs` | `ttf_parser::RgbaColor` | Solid colour type. |
| `colr/composite/mod.rs` | `ttf_parser::colr::CompositeMode` | The blend modes. |
| `colr/gradient.rs` | `ttf_parser::colr::{ColorStop, GradientExtend}` | Linear, radial and sweep colour lines. |
| `colr/path/mod.rs` | `ttf_parser::OutlineBuilder`; `zeno::{Command, Mask, Point, Scratch}` | Outlines and clip boxes to pixel-space paths, zeno coverage. |
| `icon/mod.rs` | `zeno` only | Icon paths (not a font crate; unchanged). |
| `lib.rs` (inline `test_support`) | `ttf_parser::RawFace::parse`, `font.face().glyph_index`, `number_of_glyphs` | Test fixtures: the variable Latin font built from tables, glyph ids of the fixture. |
| `fuzz_entry.rs` (`cfg(fuzzing)`) | `ttf_parser::GlyphId`, `font.ttf_face()`, `tables().colr`, `contains`, `number_of_glyphs` | The `colr` target: open as the framework does, then draw up to 16 COLRv1 glyphs. |

Test files that name the crates: `colr/tests.rs` (ttf-parser's painter types throughout, and a parsed face), `colr/glyph/tests.rs`, `colr/budget/tests.rs`, `font/tests.rs` (the rustybuzz panic and ttf-parser overflow regressions, lines 166 to 210), `weight/tests.rs`, `fallback/tests.rs` (a comment), `layout/tests.rs` (comments on swash's behaviour).

### 1.3 Fuzz targets

`fuzz/fuzz_targets/colr.rs` calls `framebind_text::fuzz_entry::colr` (font bytes plus a 4-byte tail: size and first glyph). `fonts_xml.rs` parses `fonts.xml` and calls `FontCollection::from_fonts_xml` with a loader that reads no file, so no font parser runs. No target shapes text or opens arbitrary bytes as a font outside the COLR path (`guard.rs` says so).

### 1.4 Public API

No public item of any framework crate names a type of `rustybuzz`, `ttf-parser` or `swash` (`docs/public-api/framebind-text.txt` and the signatures read). The public items whose documented behaviour names the shaper are `TextError::BadFont` ("shaping tables on which the shaper panics while it builds its face"), `ShapedGlyph` (`id: u16`, `x`, `y`, `font`) and `shape(font, text, px)`. The move changes their docs, not their signatures.

---

## 2. The new crates, from the registry

### 2.1 Versions, MSRV, licences, owners, activity

Read on 2026-12-11 (crates.io API `crates/<name>` and `/owners`, `cargo info`, GitHub repository API).

| Crate | Latest | Released | `rust-version` | Licence | crates.io owners | Repository, last push |
| --- | --- | --- | --- | --- | --- | --- |
| `harfrust` | 0.16.2 | 2026-11-27 (0.16.0 on 11-12, 0.16.1 on 11-19; 14 releases since 2026-06-02) | 1.85 | MIT | dfrg, rsheeter, drott, behdad | `harfbuzz/harfrust`, 2026-12-08 |
| `skrifa` | 0.50.0 | 2026-11-10 | 1.85 (0.45.x said 1.89) | MIT OR Apache-2.0 | rictic, wmedrano, cmyr, dfrg, rsheeter, anthrotype, drott | `googlefonts/fontations`, 2026-12-11 |
| `read-fonts` | 0.47.0 | 2026-11-10 | 1.85 | MIT OR Apache-2.0 | as skrifa | as skrifa |
| `font-types` | 0.12.7 | 2026-10-15 | 1.85 | MIT OR Apache-2.0 | as skrifa | as skrifa |
| `swash` (kept, see 2.3) | 0.2.10 | 2026-07-17 | none declared | Apache-2.0 OR MIT | waywardmonkeys, dfrg, nicoburns | `dfrg/swash`, 2026-11-13 |
| `yoke` (new, transitive) | 0.8.4 | | 1.82 | Unicode-3.0 | Manishearth, the ICU4X release team | `unicode-org/icu4x` |

Every `rust-version` is at or below the pinned 1.100.0; the spike built all of them with `cargo +1.100.0` (2.4). harfrust's changelog for 0.16.2 says it tracks HarfBuzz 15.2.0. Its 0.16.0 entry lists "Bound shaping work across OpenType lookups, contextual matching, cluster merging, syllable scanning and AAT processing" and "Leave buffers reusable after a shaping panic"; 0.16.2 lists four shaping fixes made after HarfBuzz 15.2.0.

### 2.2 The dependency trees (spike, `cargo tree -e normal`)

- **harfrust 0.16.2:** `bitflags`, `bytemuck`, `read-fonts 0.47.0`, `smallvec`, `yoke 0.8.4`. **skrifa 0.50.0:** `bytemuck`, `once_cell`, `read-fonts 0.47.0`, `smallvec`, `yoke`. **read-fonts 0.47.0:** `bytemuck`, `foldhash 0.2.0`, `font-types 0.12.7`, `once_cell`, `smallvec`, `yoke`. Optional features left off: harfrust `icu`, `libm`, `tracing`, `wasm`; skrifa `libm`, `spec_next`, `type1`.
- **Crates new to the root lock:** `yoke` 0.8.4, `zerofrom` 0.1.8, `stable_deref_trait` 1.2.1, and the build-time proc macros `yoke-derive` 0.8.4, `zerofrom-derive` 0.1.8 and `synstructure` 0.14.0 (yoke's default `derive` and `zerofrom` features, which read-fonts and skrifa turn on). Owners and licences: question 9.9. harfrust uses `Yoke` for its AAT table caches, read-fonts for a CFF font kept beside its `Arc`'d bytes.
- **Crates that leave:** `rustybuzz`, `ttf-parser`, `core_maths`, `libm`, `log` (if nothing else uses it), `unicode-bidi-mirroring`, `unicode-ccc`, `unicode-properties`, `unicode-script` (each only through rustybuzz in this lock; to be confirmed with `cargo tree -i` in the last task).

### 2.3 The version triangle: swash pins skrifa

swash 0.2.10 declares `skrifa = ">= 0.31.1, <= 0.44"`. harfrust 0.16.2 and skrifa 0.50.0 need `read-fonts ^0.47`. So:

- **(a) Matched, older:** harfrust **0.12.0** (2026-07-03) is the last release on `read-fonts ^0.41` (0.13.0 needs `^0.43.0`, 0.13.1 and 0.13.2 `^0.43.2`, 0.13.3 `^0.43.3`); with skrifa 0.44.0 and swash 0.2.10 the tree holds one skrifa and one read-fonts (spike: `cargo tree -d` prints nothing). It lacks 0.16.0's shaping work bounds, and its API (`ShaperData`, `ShaperInstance`, `Shaper::shape(UnicodeBuffer, …) -> GlyphBuffer`) is not 0.16's (`read_fonts::model::Font`, `ShaperFont`, `harfrust::shape(&ShaperFont, &mut Buffer, ShapeOptions)`), so moving up later is a second port.
- **(b) Latest, swash kept:** harfrust 0.16.2 and skrifa 0.50.0 on read-fonts 0.47.0, swash 0.2.10 on skrifa 0.44.0 and read-fonts 0.41.0: **two skrifa and two read-fonts** (spike: `cargo tree -d`; `cargo deny check` warns `duplicate` for both, which `multiple-versions = "warn"` allows). swash's `main` raised the bound to `<= 0.50` on 2026-11-13 (commit "Bump upper bound of `skrifa` to 0.50 (#152)"); no release carries it on 2026-12-11. A swash release with that bound removes the duplicate with a lock update and no code change. A git dependency is refused by `deny.toml` (`unknown-git = "deny"`).
- **(c) Latest, swash removed:** the framework rasterises outlines itself (read-fonts' outlines into zeno, as `colr/path` already does), paints COLR v0 through its own painter, and decodes `CBDT` and `sbix` PNG strikes itself. read-fonts hands out PNG bytes (`Pixels::Png`), not pixels, so this needs a PNG decoder: a new dependency (rule 3) or code of our own.

### 2.4 The spike (2026-12-11; deleted after)

A throwaway crate in the session's scratch folder, built with `cargo +1.100.0`, `CARGO_TARGET_DIR` inside it, no file of the repository touched.

- **Differential shaping, rustybuzz 0.20.1 against harfrust 0.16.2.** Seven fonts (the fixtures `MPLUS1p-Latin.ttf` and `NotoColorEmoji-COLRv1-subset.ttf`, the scene set's `MPLUS1p-Regular.ttf`, and this Mac's GeezaPro (Arabic), Kohinoor (Devanagari), SFHebrew and SFNS), ten texts (Latin with ligature and kerning pairs, Cyrillic and Greek, digits, Japanese, mixed Latin and Cyrillic, Arabic, Devanagari conjuncts, Hebrew, an emoji ZWJ, skin-tone and keycap set, combining marks), each with the direction forced left to right and guessed: **136 of 140 shapings equal** in glyph id, cluster, advances and offsets. The 4 that differ are text the font lacks (Devanagari and combining marks in the emoji subset): `.notdef` marks get `x_offset` -638 where rustybuzz gave -1275 (and `y_offset` 64 once); ids, clusters and advances equal.
- **Paragraph flags.** The same seven fonts and ten texts, direction forced left to right, today's rustybuzz call (no flags) against harfrust with `BEGINNING_OF_TEXT | END_OF_TEXT`: 68 of 70 equal; the 2 that differ are the same `.notdef` cases. Pre and post context (`set_pre_context`, `set_post_context`) was not run: it matters only where a run is split, which step 3 brings, with its own pins.
- **Weight.** SFNS (variable, with `HVAR`) at `wght` 400, 700 and 900: rustybuzz's `set_variation` and a harfrust instance (`font.instance_builder().variations([("wght", w)]).build()`) give equal ids and advances.
- **Amended 2026-12-12 (the maintainer: "Accept"):** task 2's corpus found the SFNS advances at `wght` 700 and 900 differ from rustybuzz's: harfrust adds the varied `GPOS` kerning of PairPos format 1 pairs (lookups 3 and 4; for example "01" at 700, +10 units), which rustybuzz drops through ttf-parser's open bug harfbuzz/ttf-parser#245 (the device offsets in `PairSet` records use the wrong base; fix in PR #246). `hb-shape` 15.2.0 gives harfrust's values exactly and CoreText within its fractional rounding (the digits at 700: rustybuzz 22,647 units, harfrust and HarfBuzz 22,717, CoreText 22,714.5); `avar` is not involved. The difference is 0.08 to 0.35 dp per affected pair at 17 dp, up to about 1 dp over a digit string at 900, in variable fonts kerned this way only. So the allowed shaping differences are the `.notdef` mark offsets (Devanagari, combining marks, Arabic, Hebrew) and this correction; the weight pins record harfrust's values. Android's own variable system fonts are not checked (no system image on the development Mac).
- **Time** (this Mac, release, host; not the phone): a 295-byte mixed Latin and Japanese paragraph in `MPLUS1p-Regular` shapes in about 40 µs with rustybuzz (a face built per run, as `Font::face` does) and 38 µs with a kept face; harfrust with a kept `Font` and a reused `Buffer` takes about 8 µs. Building a rustybuzz face costs about 1.4 µs; `ShaperFont::new` on a warm `Font` about 12 ns; `harfrust::Font::new` (with a copy of the 1,758,688-byte file into a fresh `Vec`) about 25 µs, once per font.
- **Heap operations per shaped run** (a counting global allocator in the spike, `MPLUS1p-Regular`, a 13-byte Latin text and a 45-byte mixed text; each count includes the spike's own result list, the same in both): rustybuzz 56 per run (a face and two buffers each time); harfrust 67 on the first shaping with a fresh `Font` and `Buffer` (its caches fill), then 30 per run with both kept (30 and 32 on other texts). The 30 include a shape plan built per call; keeping a `ShapePlan` per font, script and direction could cut them further (not checked).
- **Size proxy:** four `cdylib`s for `aarch64-linux-android` with the framework's release profile (`lto`, one codegen unit, `strip`, `opt-level` 3), each shaping a text and, per glyph, drawing its outline, walking its colour paint and (where swash is in) rendering it through swash:

  | Variant | Bytes | Against today |
  | --- | --- | --- |
  | Today: rustybuzz, ttf-parser, swash (skrifa 0.44) | 1,688,048 | |
  | (b) harfrust 0.16.2, skrifa 0.50, swash (skrifa 0.44 too) | 1,977,584 | +289,536 |
  | (a) harfrust 0.12.0, skrifa 0.44, swash | 1,653,272 | -34,776 |
  | (c) harfrust 0.16.2, skrifa 0.50, no swash | 1,273,304 | not comparable: it has no rasteriser and no PNG decoder |

  A proxy, not the APK: the gallery's library holds more of each crate than these calls reach. The plan measures the real library (section 7).
- **`cargo deny check`** (cargo-deny 0.20.2, `framebind/deny.toml` copied beside each spike manifest): today's set, (a) and (b) each pass `advisories ok, bans ok, licenses ok, sources ok`. (a) and (b) warn `advisory-not-detected` for the two ignores (the crates are gone), and (b) warns `duplicate` for `read-fonts` and `skrifa`. Nothing in either set is refused: every licence is in the allow list (yoke and zerofrom are Unicode-3.0), and no advisory is open against harfrust, skrifa, read-fonts, font-types or yoke.
- **API shapes confirmed by compiling:** `harfrust::Font` is `read_fonts::model::Font`, and `skrifa::Font` is the same type (skrifa 0.50 re-exports `read_fonts::model::*`; its older `FontRef` and `MetadataProvider` API is kept "so that existing code builds, and hidden from the documentation"). `Font::new(source, index)` takes a `Blob`, which is `From<Arc<dyn AsRef<[u8]> + Send + Sync>>`: the same owner type `FontData` holds. One `Font` served shaping (`ShaperFont::new(&font)`, `harfrust::shape`, `Buffer::clear`, `set_flags`), weight instances (`instance_builder().variations(..).build()`), outlines (`font.outline_glyphs().get(gid)?.draw(&DrawOptions, DrawMemory::from(&mut buf[..]), &mut sink)`, with caller-owned scratch memory), colour (`font.color_glyphs().get(gid)?.paint(&mut sink)` with a `PaintSink`) and bitmaps (`font.bitmap_strikes().select_bitmap(gid, ppem)`). `harfrust::unicode::script(u32) -> Script` is public without the `icu` feature and uses the shaper's own data. **Read in the sources, not compiled:** `palettes()`, `charmap()`, `names()`, `metrics()` (`hhea_line`, `typo_line`), `Buffer::set_pre_context`/`set_post_context`/`set_length`, `ColorGlyph::clip_box`/`extents`, `ControlBoundsSink`, `F2Dot14::to_bits`.
- **`unsafe`** (lines matching `unsafe {`, `unsafe fn` or `unsafe impl` in each crate's `src/`, from the downloaded sources): harfrust 0.16.2, skrifa 0.50.0 and read-fonts 0.47.0 have none and set `#![forbid(unsafe_code)]`; font-types 0.12.7 has 1 (a cast of a checked byte slice to a table header, `table_data.rs`); yoke 0.8.4 has 62 (doc examples included); swash 0.2.10 has 54 and rustybuzz 0.20.1 has 14, neither forbids it; ttf-parser 0.25.1 forbids it.
- **Fuzzing upstream:** fontations has cargo-fuzz targets for skrifa's charmap, colour and outlines (`fuzz/fuzz_targets/fuzz_skrifa_*.rs`) and an OSS-Fuzz project (`google/oss-fuzz` `projects/fontations`); harfrust has `fuzz/fuzz_targets/fuzz_shape.rs` and an OSS-Fuzz project (`projects/harfrust/project.yaml` exists). How often either runs, and its findings, were not checked.

---

## 3. The API mapping

The new font object is one `read_fonts::model::Font` per `framebind_text::Font`, built once from the `FontData` owner and kept in the `Font` (it is `Arc`-backed and caches the shaping tables, the charmap and the CFF parse inside). Variable faces get one more `Font` per weight used, from `instance_builder`, kept beside it. "No change" below means the spike or the read code shows equal output; "not checked" is marked.

| Today | Replacement | What changes |
| --- | --- | --- |
| `Font::face()`: `rustybuzz::Face::from_slice` per call | `Font::model()`: the kept `model::Font`; `ShaperFont::new(&model)` per run (12 ns) | The "cached shaping face" rider (BL O-I10) is done. Built at `Font::from_data`, after the pre-pass. |
| `Font::ttf_face()`, `Font::font_ref()` | The same kept `model::Font`; `font_ref()` stays while swash stays (2.3 b) | One parse of the table directory per font instead of one per call. |
| `guard::shaper_face_builds` (`catch_unwind` around the face) | A load probe in `catch_unwind`: `model::Font::new`, `ShaperFont::new`, one shaping of a short text; and `catch_unwind` around every `shape_run`, outline draw and colour paint, a panic giving an empty run, no outline or `ColrGlyph::Failed` | harfrust builds its layout caches when first used, not in a constructor, so a panic on a hostile `GSUB`/`GPOS` can come at shaping time: today's guard does not cover that, the new one does. A buffer after a caught panic is cleared before reuse (harfrust 0.16.0: "Leave buffers reusable after a shaping panic"). |
| `rustybuzz::UnicodeBuffer::new()` per run | One `harfrust::Buffer` kept by the painter (UI thread), `clear()` per run (keeps its allocation) | Fewer heap operations per layout (section 5.1). Sensitive text: section 6.4. |
| `guess_segment_properties()` (script of the run's first strong letter) | Step 2: unchanged call, plus `BEGINNING_OF_TEXT` on a paragraph's first run and `END_OF_TEXT` on its last. Step 3: `set_script(Some(run.script))` from itemisation (section 4), then `guess_segment_properties()` for what is left, `set_direction(LeftToRight)` while `ltr`, and `set_pre_context`/`set_post_context` with the neighbouring text where a run of one script is split (a chunk cut) | Step 2: equal on the spike's corpus with the flags (2.4). Step 3: a Cyrillic word after Latin in one font is shaped with the Cyrillic script; the context is not measured by the spike and gets its own pins in step 3. |
| `rustybuzz::shape(&face, &[], buffer)` | `harfrust::shape(&shaper_font, &mut buffer, ShapeOptions::new())` returns `Result` | An `Err` (no direction, no shaper) gives an empty run, as an unusable face does today. |
| `glyph_infos`, `glyph_positions`: `glyph_id: u32`, `cluster: u32`, `x_advance`, `y_advance`, `x_offset`, `y_offset` (font units) | Same names and units in harfrust | No change: `u16::try_from(id).unwrap_or(0)` and the scaling by `px / units_per_em` stay. Clusters: equal on the spike's corpus; the default cluster level is `MONOTONE_GRAPHEMES` in both (`HB_BUFFER_CLUSTER_LEVEL_DEFAULT` in each crate's `buffer.rs`). Advances and offsets: equal on 136 of 140, `.notdef` mark offsets differ (2.4). |
| `weight::vary(&mut face, w)`: `set_variation(wght)` on the face | `Font::instance(weight)`: `instance_builder().variations([("wght", w)]).build()`, kept per weight (a small bounded list per font), shaped with `ShaperFont::new(&instance)` | Equal on SFNS at 400, 700 and 900 (2.4). The `HVAR` requirement in `wght_axis` stays until a test shows harfrust's advance without `HVAR` does not overflow (not checked). |
| `weight::raster`: `variation_coordinates()` as `i16` F2Dot14 for swash | `instance.normalized_coords()` (`F2Dot14`), converted with `to_bits()` for swash's `normalized_coords` | No change in swash's input. |
| `Metrics::new`: `ascender()`, `descender()` | `model.metrics()` and the raw `OS/2` table; ttf-parser 0.25.1's rule written out (read in `lib.rs`, `ascender`): the OS/2 typographic value when `USE_TYPO_METRICS` is set (with the `MVAR` `hasc` delta); else `hhea`'s; when that is 0, the OS/2 typographic value, and when that is 0 too, the Windows value (with `hcla`). `descender` follows the same rule | A test pins equal ascent and descent on the fixtures before and after (step 0). Whether read-fonts' `MVAR` deltas equal ttf-parser's for a variable primary font is not checked. |
| `Coverage::of`: `tables().cmap`, `Subtable::glyph_index`, `codepoints`, `is_unicode`, `Format` | Formats 4, 12, 13 already read raw bytes and stay. Formats 0, 6, 10: read-fonts' subtable types (`read_fonts::tables::cmap::Cmap0`, `Cmap6`, `Cmap10`, each with `map_codepoint`). Format 2: a raw reader of our own, as for 4, 12 and 13 (read-fonts 0.47 has a `Cmap2` type but no `map_codepoint` for it, read in `tables/cmap.rs`) | The work bounds (`MAX_UNICODE_SUBTABLES`, `MAX_LOOKUPS`, the byte budget) stay as they are. The cost per lookup of read-fonts' types is not checked; the `cmap_work` counter keeps pinning the number of lookups. |
| `find_postscript`: `name::Table`, `fvar` raw | read-fonts' raw `name` table (`read_fonts::tables::name::Name`, `name_record`, `string`) and the same raw `fvar` reader; collection count from read-fonts' `FileRef` | Same results on the chain tests' Mac fonts (they run in `fallback/chain/tests.rs`). |
| `collection_fits`, `counts_fit`, `variation_stores_fit`: `RawFace::parse`, `.table(Tag)` | read-fonts' `FileRef`/`FontRef::table_data(Tag)` for the directory; the checks keep reading raw bytes | Each check is kept or dropped by section 6.2. The `CFF2`+`fvar` refusal goes (D-TEXT-06). |
| `color_format`: `raw_face().table`, `tables().colr` | `model.tables()` or `FontRef::table_data` for `sbix`, `CBDT`, `CBLC`, `COLR`, `CPAL`; `model.color_glyphs().version()` | ttf-parser reads a `COLR` only with a `CPAL`; read-fonts' rule is to be pinned by the existing `font/tests.rs` colour-format tests (not checked). |
| `too_big_for_grey`: `outline_glyph(… Nothing)` box | `outline.draw` into read-fonts' `ControlBoundsSink` at the instance's location | ttf-parser computes the box from the outline's points, not the `glyf` header ("Skip bbox. We use calculated one.", `tables/glyf.rs`); `ControlBoundsSink` computes it from the drawn path's points. Expected equal; a test on the fixtures pins it. |
| `colr::draw`: `paint_color_glyph(glyph, PALETTE, FOREGROUND, &mut raster)` with ttf-parser's `Painter` | `model.color_glyphs().get(gid)?.paint(&mut raster)` with read-fonts' `PaintSink` (`push_transform`, `pop_transform`, `push_clip_glyph(gid)`, `push_clip_box`, `pop_clip`, `fill(Brush)`, `fill_glyph`, `push_layer(CompositeMode)`, `pop_layer`) | **Colours:** ttf-parser resolves palette 0 and multiplies alpha; read-fonts gives `palette_index` and `alpha`, so `ColrRaster` resolves palette 0 (`model.palettes().get(0)`) and the foreground (index 0xFFFF) itself. **Gradients:** read-fonts gives a linear gradient as two points (reduced from P0, P1, P2), stops normalised to 0..1, sweep angles in degrees clockwise; `gradient.rs` changes to that form. **Outlines:** `push_clip_glyph` names a glyph where ttf-parser called `outline_glyph` then `push_clip`; `ColrRaster` draws the outline itself through the same `Font`. **Variation:** the instance carries the location (no coordinates argument). **Limits:** read-fonts' walk stops at 16,384 nodes (`MAX_NODES`), at depth 64 (`MAX_RECURSION_DEPTH`) and on a cycle, with an error; ttf-parser walked a DAG as a tree with no node limit. COLR v0 glyphs can go through the same `PaintSink` (2.3 c); in (b) swash keeps drawing them. |
| `colr::budget::visits(raw, GlyphId)` | Unchanged walk of raw bytes; `GlyphId` becomes a `u16` | Kept or dropped by question 9.3. |
| `ColrGlyph` `clip_box(glyph, coords)` | `ColorGlyph::clip_box()` (at the instance's location), else `ColorGlyph::extents()` | `painted_bounds` (a bounds pass of our own) can use `extents()` or stay; to be decided in the task by test equality on the Noto subset. |
| swash `ScaleContext`, `Render` (outlines, CBDT/sbix, COLR v0) | Unchanged in (a) and (b) | No change in glyph pixels from the shaper move. In (b), when swash moves to skrifa 0.50 (a lock update), its outlines come from skrifa 0.50's scaler: pixels can change then (section 5.2). |
| Hinting | Unhinted, as today (`hint(false)`; `DrawOptions` without hinting) | No change. |

**Amended 2026-12-12 (the maintainer: "Keep the circle"):** with `BEGINNING_OF_TEXT` on a paragraph's first run, a paragraph that starts with a combining mark draws HarfBuzz's dotted circle (U+25CC) before the mark. Android's minikin sets no buffer flags and draws the bare mark; Framebind keeps the circle, which shows an orphan mark clearly. harfrust 0.16.2 does not read `END_OF_TEXT`, so setting it changes nothing today.

---

## 4. Script itemisation

### 4.1 What splits a run

Today `FontCollection::itemise_after` returns runs of one font each, and `shape_run` lets the shaper guess the script from the run's first strong letter, so "Latin and Кириллица" in one font is shaped as Latin throughout. The design adds a second split inside each font run, at script changes (UAX #24), and records the script on the run.

- **Script data:** `harfrust::unicode::script(cp)`, the shaper's own table: no new dependency, and the itemiser and the shaper agree on every code point. `unicode-script` 0.5.9 leaves with rustybuzz, and adding it back as a direct dependency would need approval (rule 3) for data the shaper already has.
- **Resolution rule** (HarfBuzz's and Pango's practice, simplified): a `Zinh` (Inherited) character takes the script of the character before it. A `Zyyy` (Common) or `Zzzz` (Unknown) character takes the script of the last strong character before it in the paragraph; Common text at the start of a paragraph takes the first strong script after it. Paired brackets are not matched (the shaper sees "(" in the script around it); Script_Extensions are not read (harfrust's public API has none). Both are recorded limits.
- **Run record:** `(Range<usize>, font: u32, script: Script)`, in text order and covering the text. Neighbouring runs with equal font and script merge, as runs of one font merge today. Emoji keep their font run; their script is whatever the rule gives (Common), which the emoji font shapes the same.
- **Where:** a pure function `script_runs(text, carry) -> runs` in `fallback/` (or a new `script/` module), applied to each font run inside `itemise_after`, so `shape_text_after` keeps one loop over runs. It reads `char`s and pushes ranges: no allocation beyond the run list `itemise_after` already returns.

### 4.2 Chunks, the carry and the cache

- `Carry` gains `script: Option<Script>` (the last strong script before the chunk). The chunk after a cut then resolves its leading Common text as the whole paragraph does.
- `wrap::chunk_ends`' invariant (rule 2, "the fonts are settled at `b`") gains "and the script is settled at `b`": a cut after a text cluster settles it, because Common text after a strong letter looks back, not ahead. Only a paragraph's leading Common text looks ahead, which the existing `first` rule already keeps inside one chunk. The doc's last assumption ("a font draws a character the same whichever script its run starts with … Latin, Greek and Cyrillic in the primary font") goes: each run now carries its own script. The task rereads the invariant's proof and keeps its tests (`wrap/tests.rs`: chunked equals whole).
- `ParaCache` entries are told apart by size, weight and carry (`ParaCache::find`); the carry's new field takes part with no change of the key's hash (text and variant only).
- Sensitive text: the run list is one of the working copies D-SEC-12 lists ("the itemiser's run ranges"); script values add nothing that the ranges do not already show.

### 4.3 Line breaking and bidi (R-CORE-18)

- Line breaking is unchanged: paragraphs split at UAX #14 mandatory breaks (`unicode-linebreak`, D-TEXT-04), are shaped whole (or in chunks), and lines are chosen over grapheme positions. More runs per paragraph do not add break candidates; a run boundary is not a break opportunity.
- Today's `ltr` forcing stays, so clusters ascend along each run, as line layout needs. When bidi lands (R-CORE-18, tier 2), the run record gains a third key, the bidi level, and the direction comes from the level instead of `ltr`; the script split of this design is the one bidi itemisation needs (UAX #9 runs are split by script and font before shaping in HarfBuzz-based stacks). This design adds no bidi behaviour: Arabic and Hebrew stay laid out left to right (D-TEXT-02's cost).

### 4.4 Per-frame cost (rule 11)

Itemisation runs inside `wrap::layout`, which runs when a text, its style or its width changes, and not on a steady frame: a laid-out paragraph comes from `ParaCache` and a layout from the element's kept layouts. The script lookup is a table read per character, with no heap operation. A steady frame's heap count stays 0. The plan's tests: a mixed-script text laid out, then `assert_steady` (zero heap operations over steady frames) and `assert_at_rest`, in `framebind-test`'s harness.

---

## 5. What moves in tests

### 5.1 Heap counts

`framebind-text` has no counting allocator: its unit tests pin work with counters instead, and those stay meaningful across the move: `FontCollection::paragraphs_shaped` and `slot_checks` (`wrap/tests.rs`, including the 100k-character Japanese scale test `editing_a_long_note_reshapes_one_paragraph`, the "O-I10 scale test" of R-OSS-4's done line), `Wiped::Run` and the other wipe counters (`count_wipe`), `INDEX_READS` (`font/mod.rs`), `cmap_work` (`fallback/mod.rs`), `TextPainter::rasterised` (`layout/mod.rs`).

The exact heap pins live in other crates, in constants. The ones whose counted frame or event lays out or rasterises text, and so contains shaping operations, are candidates to move (read from their names and files; the exact set is what the test run of each step reports):

- `framebind-widgets`: `search_field.rs` `FIRST_KEY_OPS` 265, `CLEAR_OPS` 174; `segmented.rs` `BOLD_CHANGE_FRAME_OPS` 274; `chip.rs` `CHOICE_OPS` 120; `tab_bar.rs` `CHOICE_OPS` 158, `HIDE_OPS` 419, `SHOW_OPS` 715; `soft.rs` `INSTALL_OPS` 106, `FIRST_FRAME_OPS` 195; `look.rs` `SWITCH_OPS` 42; `form/field_read_only.rs` `TAP_OPS`, `KEY_OPS` 59; `builtins/top_bar.rs` `LARGE_PUSH_OPS`, `PLAIN_PUSH_OPS`; `navigator/tests.rs` `REDUCED_PUSH_OPS`; `avatar.rs` `SELECT_FRAME_OPS` 35, `DESELECT_FRAME_OPS` 18; `grouped_list.rs` `PRESS_OPS`, `RELEASE_OPS`.
- `framebind-gallery`: `list_page.rs` `CHIP_OPS` 12,964, `KEY_OPS` 12,437 (with `KEY_OPS_SLACK` 6); `list_data.rs` `SEARCH_OPS`, `CHOOSE_OPS`; `home_page.rs` `ADD_ONE_OPS` 424, `REDUCE_MOTION_OPS` 316; `tab_form.rs` `TAB_SWITCH_OPS` 7,145, `RETAP_POP_OPS` 7,030, `KEYBOARD_SHOW_OPS`, `KEYBOARD_HIDE_OPS`, `NEXT_FIELD_OPS`; `dialog_motion.rs` `SERVICE_FRAME_OPS`, `SERVICE_EXIT_FRAME_OPS`; `dim.rs` `PUSH_FRAME_OPS`.
- `framebind-test/tests`: `ime_query_heap.rs` `SECRET_RANGE_OPS` 7 (a secret text reshapes on every layout); `reduce_motion_heap.rs` `OVERRIDE_CHANGE_OPS` 24.
- `framebind-android/src/host/tests/secret_field.rs` `CARET_MOVE_OPS` 20; `framebind-apple/src/ffi/tests/input.rs` `COMMIT_HEAP_OPS` 153 (Apple host tests, run on a Mac).
- Pins of frames that only move, fade or repaint (`SCALE_FRAME_OPS`, `DARKEN_FRAME_OPS`, `BINDING_WRITE_OPS`, the island and switch frame pins) lay out nothing; a change there is a regression.

**How they are re-derived.** The cost per run is not constant: the spike measured 56 heap operations per run with rustybuzz, and with harfrust 67 for the first shaping with a fresh font object and buffer, then 30 per run (2.4, host). So the rule is:

1. A pin whose counted frame lays out and rasterises nothing does not move. If it moves, that is a regression.
2. The first task adds one pin that isolates shaping: `crates/framebind-test/tests/shaping_heap.rs` (its own test binary, as `scale_heap.rs` is). It lays out fixed paragraphs (Latin, Japanese, mixed Latin and Cyrillic) on a `TestApp` twice: the first layout of a font (cold) and a later layout of new text (warm). It pins both, recorded on rustybuzz first. Each step that changes shaping records the new cold and warm numbers there.
3. A pin elsewhere whose counted frame shapes is re-recorded in the same change, with its old value in the change's description. The reviewer checks the change against the number of runs the frame shapes (read from `paragraphs_shaped`, or counted from the texts the frame lays out) times the warm change per run, plus the cold change for each font shaped for the first time in that frame. A change outside that is explained before the number is accepted.

Expected direction: fewer operations once a font is warm, more where a run splits into script runs (step 3), and a one-time cost per font.

### 5.2 The scene set's golden numbers

`screenshots/reference/scene-set.txt` holds 172 `image` lines (FNV-1a hash of each frame's RGBA, size, hidden writes), 86 `cost` lines and 344 `modelled` lines, for `aarch64-apple-darwin`. The scene set draws with `MPLUS1p-Regular.ttf` (`framebind-gallery/src/tests/mod.rs`, `FONT`), on which the spike's corpus shapes identically.

- **Shaper switch (steps 2 and 3):** with swash unchanged, a frame's pixels change only where its glyph ids or positions change. Expected: no `image` line changes. A `cost` or `modelled` line changes only if a frame's glyph count changes. Any changed line is a finding to explain from the differential test of step 0 (which text, which glyph), not something to rewrite away.
- **COLR port (step 5):** the scene set draws no COLRv1 glyph unless a scene holds an emoji in a COLRv1 font (it loads only MPLUS1p): expected no change; the COLR tests pin the painter instead (`colr/tests.rs`, `layout/tests.rs` `colrv1_*`).
- **Rasteriser input change:** only when swash moves to a skrifa past 0.44 (2.3 b, a lock update in its own change) or under option (c). Outline coverage can move by antialiasing levels; then `UPDATE_SCENE_SET=1 cargo test -p framebind-gallery scene_set` rewrites the lines and the reviewer reads the diff: only `image` lines of frames with text change, `cost` and `modelled` lines stay (the same quads and glyph instances), and the failure images written under the target folder are looked at for a frame or two. Never in the same change as a shaping change, so each diff has one cause.

### 5.3 The Metal bound

`poco_frames_stay_within_the_metal_bound` (default run) and `every_frame_stays_within_the_metal_bound` (`--ignored`) compare Metal with the CPU reference on the same scene and the same atlas uploads. The bound (`MAX_METAL_CHANNEL_DELTA` 4) is not re-derived. Both are run after a step whose glyph pixels change (5.2's last point); a step that changes no `image` line needs only the default run of `cargo test --workspace`.

### 5.4 Unit and fuzz tests that change with the code

- Ported with their code, assertions unchanged: `colr/tests.rs` (the painter's tests build `Paint` and `Transform` values of ttf-parser: they move to read-fonts' `Brush`, `Matrix`, `BoundingBox` and `CompositeMode`; every pixel assertion stays), `colr/glyph/tests.rs`, `colr/budget/tests.rs`, `weight/tests.rs`, `fallback/tests.rs`, the `lib.rs` fixtures (`latin_glyph`, `variable_latin_bytes` read raw tables through read-fonts).
- `font/tests.rs`' hostile-font regressions (the rustybuzz coverage-range panic, the ttf-parser variation-store overflows, the `cmap` and `COLR` count tests) stay as tests of `Font::from_bytes`: each still expects `BadFont`, now through the kept pre-pass or the new `catch_unwind` probe. A test whose reason was a rustybuzz or ttf-parser fault is renamed for what it checks and keeps its fixture (rule 6: no test deleted to pass).
- New tests (written first, failing on the old code where they can): the differential corpus (5.1, step 0), script runs, chunked-equals-whole on mixed scripts, the load probe catching a panic, a CFF2 variable face accepted and a hostile CFF2 store that gives no panic and a bounded time, drawn or refused (D-TEXT-06), the sensitive buffer wipe (6.4).
- Fuzz corpora: the `colr` seeds (a font file with 4 bytes appended, `docs/guides/testing.md` §15) stay valid input. New targets bring their own seeds (6.3). No corpus is committed; the guide's seed list is updated.

---

## 6. Security and safety

### 6.1 What parses untrusted bytes, before and after

System font files (read-only mappings on system partitions, D-SEC-05) and, by D-TEXT-08, fonts an app ships. Today three parsers read every loaded face: rustybuzz (with ttf-parser inside), ttf-parser directly, swash. After the move: read-fonts (through harfrust and skrifa) and, in options (a) and (b), swash. harfrust, skrifa and read-fonts forbid `unsafe` (2.4); the `unsafe` in the new tree is yoke's (a dependency of both, used for self-referencing caches) and one cast in font-types; swash's 54 sites stay in (a) and (b), as today.

### 6.2 The pre-pass, check by check

`Font::from_data` keeps its order: the checks on raw bytes, then the parsers. Each check is kept for as long as a parser it protects still reads the bytes; the plan's step 4 feeds each check's own fixture (in `font/tests.rs`) to read-fonts and harfrust in a debug build (overflow checks on) with the check turned off in a scratch copy, and records the result in the check's comment.

| Check | Protects today | After the move |
| --- | --- | --- |
| `collection_fits` | ttf-parser's debug assertion on a huge face count | Keep: swash and read-fonts read the collection header; cheap. Re-justify in its comment. |
| `MAX_CMAP_RECORDS` (64) | ttf-parser's and rustybuzz's walks of encoding records | Keep: `Coverage::of` walks records itself, and read-fonts' charmap selection walks them once per font. |
| Format 12, 13, 14 counts | ttf-parser's debug assertion | Keep until step 4's test shows read-fonts refuses them without a panic; `Coverage::of` reads 12 and 13 raw and relies on the counts. |
| `COLR` v1 list counts | ttf-parser's debug assertion | Keep: `budget::visits` reads the lists raw. |
| `variation_stores_fit` | ttf-parser's `u16` and `i16` arithmetic in deltas | Keep until step 4's test (not checked for read-fonts). |
| `CFF2` with `fvar` refused | ttf-parser evaluates the store for every such face | **Drop** (D-TEXT-06 lifted, an R-OSS-4 rider), with a hostile CFF2 store test that expects no panic and a bounded time. swash in (a) and (b) draws CFF2 outlines through skrifa 0.44, which is also checked parsing. |
| `wght_axis`: `HVAR` required, `avar` map in spec | rustybuzz's bounding-box advance (`i16`), ttf-parser's `avar` arithmetic | Keep both until a test shows harfrust and read-fonts handle the fixtures (not checked). |
| `guard::shaper_face_builds` | rustybuzz's face build | Replaced by the load probe and the per-call `catch_unwind` (section 3), which also covers shaping. |
| `FontData::as_bytes`' address check | An owner that changes its bytes after the pre-pass | Kept on every read: the `Blob` handed to read-fonts wraps the `FontData` (an `AsRef<[u8]>` that calls `as_bytes`), not the raw owner, so read-fonts' reads go through the check (question 9.7). |

`catch_unwind` needs `panic = "unwind"`, which every profile has (as today). A caught payload is dropped with `drop_panic_payload` (rule 53). The per-call wrap costs nothing measurable on the path that does not panic; it runs on layout and rasterise, not per steady frame.

**A font after a caught panic.** Today's guard is sound because the face it builds is local to the closure and dropped by the unwind. The new `model::Font` is kept and fills its caches when first used, so a panic can leave it half-filled. The rule: a panic caught in any call on a font's model retires that font. Its model and weight instances are dropped, and it is never parsed again. A fallback slot becomes missing, as an unreadable file is, and its text goes to the next font. A retired primary font shapes every run to no glyphs and rasterises nothing; it does not parse again on each layout. A test pins each case with a test-only panic hook. The wrap catches every panic in the call, `FontData::as_bytes`' assertion included. Today that assertion panics out of the text code. Under the wrap it retires the font instead, so the moved bytes are never parsed, and tests still see the assertion fire (question 9.7).

### 6.3 Fuzz targets

- **Keep `colr`**, its entry ported (`fuzz_entry::colr` opens the font as the framework does and paints through the new `PaintSink`). Keep `fonts_xml` (no font parser).
- **Add `font_open`:** arbitrary bytes through `Font::from_bytes(bytes, index from a tail byte)`, then the reads a loaded font gets: `color_format`, coverage, line metrics, PostScript name lookup. Asserts no panic escapes and the work stays bounded.
- **Add `shape`:** a font file plus a tail (pixel size, weight, the text as UTF-8 after a length): `Font::from_bytes`, a `FontCollection::single`, `TextPainter::layout` at a fixed width, then `draw` into a scene (rasterising every glyph it shows). Asserts clusters ascend, every glyph's font id is 0, no panic escapes `catch_unwind`. This closes `guard.rs`' note that no target shapes text.
- Seeds: `MPLUS1p-Latin.ttf`, `NotoColorEmoji-COLRv1-subset.ttf` and the hostile fixtures `font/tests.rs` builds (written once by a seed script, as `seed-codec-vectors.sh` writes the codec seeds), each with a tail. Each new target runs for `-max_total_time=600` before its step is done (the guide's rule), and the stable check line `RUSTFLAGS="--cfg fuzzing" CARGO_TARGET_DIR=<scratch> cargo check -p framebind-text -p framebind-android` runs after each change to an entry.
- `fuzz/Cargo.lock` is re-synced to the root lock after each lock change (AGENTS.md, `fuzz/` row).

### 6.4 Secret text and the scratch buffers (the R-OSS-4 rider)

- **The shaper's buffer.** Today rustybuzz's buffers are out of reach (D-SEC-12, "Rejected"). harfrust's `Buffer` is reachable: `clear()` keeps its allocation, and `set_length(n)` after `clear()` writes zeroed items over both of its lists up to `n` (read in `buffer.rs`: `enlarge` resizes both `Vec`s with default items). The design: plain text shapes in the painter's kept buffer; a sensitive layout shapes in a buffer of its own, which after the last run is cleared, set to the largest `len()` it showed after any of its runs (the layout records it; zero-filling what shaping left there), passed through `zeroize::optimization_barrier`, and dropped. Room that shaping used past that length inside a call is not observable through the public API and is not reached; the drop hands all of the buffer's blocks to the app's allocator, which zeroes them when `app!` installed `ZeroOnFree` (the default; `zero_on_free = off` turns it off, `ZeroOnFreeChoice`). What harfrust keeps elsewhere (its separate output list, context, plan caches) is not reached and stays in D-SEC-12's "left to the allocator" list.
- **The rasteriser's scratch.** swash's `ScaleContext` and zeno's `Scratch` cannot be wiped through their APIs (backlog). The design owns their lifetime instead: `TextPainter::wipe` (the lock, sign-out and background path) replaces `scale` with a new `ScaleContext` and drops the COLR painter's scratch, so the old blocks are freed through `ZeroOnFree`. read-fonts' outline drawing takes caller memory (`DrawMemory::from(&mut [u8])`), so where the framework draws outlines itself (`too_big_for_grey`, the COLR painter's glyph clips, and every outline in option (c)) the scratch is a buffer the painter owns and wipes on `wipe`.
- **`Debug`:** no new type prints text, glyph ids, offsets or positions (rule 7, D-SEC-12's `Debug` rule); a run record with a script prints its length only.

---

## 7. Rule 17: showing the move is level or better

The move changes no screen, so the comparison is old crates against new crates in the same app, with the native twin as the reference that the gallery stays level with or ahead of.

| Measure | How | Level or better means |
| --- | --- | --- |
| Shaping time per paragraph | A host benchmark test in `framebind-text` (ignored, `--nocapture`, release): the Text page's 18 paragraphs (`scene_set/text_page.rs`), the 100k-character Japanese note, and a mixed-script set (Latin, Cyrillic, Greek, Arabic, Devanagari, emoji), µs per paragraph, run on rustybuzz in step 0 and on harfrust after step 3 (host numbers only; the device side is the next row). | New ≤ old per paragraph (the spike: about 8 µs against 40 µs for 295 bytes on the host). |
| Layout on the device | `scripts/compare.sh run page:transition --apps gallery,compose --variant release` (S7 pushes the 18-paragraph Text page; the Compose twin's `TextPageModel` holds the same paragraphs) before and after, and `scripts/compare.sh run page:text --apps gallery,twin` for the frozen views twin's context. | The push frame's UI time no worse than before, and level with or ahead of Compose as before. |
| Memory | `scripts/measure.sh release` settled PSS (`pss_settled_kb`) and GPU memory, before and after. | Settled PSS within the budget of "Verify a change" step 11 and not above the old reading beyond run-to-run spread. |
| APK size | `scripts/compare.sh run size` and the arm64 `.so` size of the release build, before and after. | (a): smaller or equal (proxy -34,776 bytes). (b): larger by the duplicate until swash's release (proxy +289,536 bytes): an exception the maintainer accepts or refuses (question 9.1). |
| Energy, if asked | `scripts/lab-energy.sh` on the Test Lab Pixel 8 with the transition probe (11). | Not required for a dependency swap; listed for completeness. |
| iOS | The gallery's Text page under Mac Catalyst (`scripts/build-apple.sh catalyst`) against the SwiftUI twin's Text page (`benchmarks/apple-swiftui`, `--open text`), before and after. | No script measures text layout time on Apple today (none found in `scripts/`; not checked further): question 9.11. |

Device runs need the phone free (the maintainer says when) or Test Lab; the results file goes under `benchmarks/results/android/` with the commit of each side.

---

## 8. The steps, plan-ready

Order: smallest safe step first, each step green on its own. Every step ends with "Verify a change" steps 1 to 9 (the Gradle unit tests and the Android debug build included: the library links the new crates for both Android targets), 9a on a Mac at steps 2, 4, 5 and 7 (Apple's fonts, PingFang, SF and Apple Color Emoji's `sbix`, go through the changed parsers), 3b on a Mac when glyph pixels change, 10 at step 7, its doc updates (guideline 62), and no commit unless the maintainer asks.

Which step owns each call site of section 1.2:

- **Step 2:** `Font::face` in `shape_run` and `Metrics::new`; `weight::vary`.
- **Step 4:** `Font::face` in `Coverage::of` and `color_format`; `Font::ttf_face` in `TextPainter::entry` (with `weight::raster` and `wght_axis`) and in `too_big_for_grey`; `collection_fits`, `counts_fit` and `variation_stores_fit`; `font/face.rs`; the `lib.rs` test support.
- **Step 5:** `colr/` (all files), `Font::ttf_face` in `rasterise`'s COLRv1 branch, the `colr` fuzz entry.
- **Step 7:** `font/guard.rs` (replaced in step 1, deleted here).
- **Unchanged:** `Font::font_ref` and swash's calls in `rasterise`, while swash stays (question 9.1). Model tiers are those of 2026-12-03 (Sonnet high implementers, Opus medium for every review, Opus high where the task needs design judgment); no Haiku on any step that touches the hostile-font checks, the guard, fuzzing or secret wiping.

**Step 0. Baselines on the old crates (tests only).** Files: `crates/framebind-text/src/shape/tests.rs` (a differential corpus: per font and text, a hash of ids, clusters and positions, recorded now), `crates/framebind-test/tests/shaping_heap.rs` (new, 5.1), a host benchmark test (ignored) in `wrap/tests.rs`, `font/tests.rs` (ascent and descent of each fixture pinned). Tests: they pass on rustybuzz; the heap pin's number is recorded. Model: Sonnet high; review Opus medium.

**Step 1. The new font object behind the existing API.** Files: `Cargo.toml` (workspace deps: harfrust and skrifa (or read-fonts) at the versions of question 9.1, `default-features` as needed, comments in the file's style with licence and reason), `crates/framebind-text/Cargo.toml`, `font/mod.rs` (`Font` keeps a `model::Font` built from a checking `Blob`; the load probe in `catch_unwind` beside the old guard), `deny.toml` unchanged. Tests first: a font the probe refuses (a fixture that panics harfrust in debug, if one is found; else a test of the wrap with an injected panic through a test-only hook), `FontData`'s address check still firing through a model read. Lock: `Cargo.lock` and `fuzz/Cargo.lock`. Needs the maintainer's yes for the new transitive crates (rule 3, 2.2). Model: Sonnet high; review Opus medium.

**Step 2. Shaping on harfrust.** Files: `shape/mod.rs` (`shape_run` on `ShaperFont` and a kept `Buffer`, per-call `catch_unwind`), `weight/mod.rs` (`vary` becomes the instance cache), `wrap/mod.rs` (`Metrics::new` from the model; the shaper named in docs), `layout/mod.rs` (the painter owns the buffer). Tests first: step 0's corpus (expect equal except the listed `.notdef` cases, whose hashes the reviewer checks against 2.4), weight tests, the heap pin's new value with `d` (5.1). Then the moved pins elsewhere, each with its old and new value. Scene set: expect no change. Model: Sonnet high; review Opus medium.

**Step 3. Script itemisation.** Files: `fallback/mod.rs` (`Carry.script`, script runs inside `itemise_after`, the run record), `shape/mod.rs` (`set_script`, flags, context), `wrap/mod.rs` (`chunk_ends` invariant doc and its proof's rule 2), docs. Tests first: `script_runs` cases (Latin then Cyrillic, leading Common, Inherited marks, emoji between scripts, carry across a chunk), chunked equals whole on mixed scripts, the 100k scale test unchanged, `assert_steady` after a mixed-script layout. Model: Opus high (design judgment); review Opus medium.

**Step 4. Font reading on read-fonts.** Files: `fallback/mod.rs` (`Coverage::of` formats 0, 2, 6, 10), `font/face.rs` (`find_postscript`), `font/mod.rs` (pre-pass directory reads, `color_format`, CFF2 refusal removed), `layout/mod.rs` (`too_big_for_grey`), `lib.rs` test support. Tests first: coverage equality on the fixtures and the chain tests' Mac fonts, the CFF2 tests, each pre-pass check's fixture through `Font::from_bytes` with the check off in a scratch copy (6.2), so read-fonts, harfrust and swash (which still opens every font) all read it in a debug build; the result is written in the check's comment. Model: Sonnet high, Opus high for the pre-pass review of each check; review Opus medium.

**Step 5. The COLRv1 painter on read-fonts' `PaintSink`.** Files: `colr/` (all), `fuzz_entry.rs`, `layout/mod.rs` (`rasterise`'s COLRv1 branch). Tests first: every `colr/tests.rs` pixel test ported with its expected pixels unchanged; palette and foreground resolution; gradients in read-fonts' form; the node-limit error giving `Failed`. Then `cargo fuzz run colr` for 600 s. Model: Opus high; review Opus medium.

**Step 6. The scratch and the sensitive buffer.** Files: `layout/mod.rs` (`wipe` replaces the `ScaleContext`, the COLR scratch and the outline buffer), `shape/mod.rs` and `wrap/mod.rs` (the sensitive buffer, 6.4), `docs/decisions.md` D-SEC-12 and the `TextStyle::sensitive` docs. Tests first: after `wipe`, a new context (an identity check through a test counter); the sensitive buffer's reachable items read zero after the layout. Model: Sonnet high; review Opus medium.

**Step 7. The old crates leave.** Files: `Cargo.toml` and `crates/framebind-text/Cargo.toml` (rustybuzz, ttf-parser out), `font/guard.rs` (deleted, its tests moved to the probe's), `deny.toml` (the two ignores out; the `[bans]` duplicates comment updated), `fuzz/` (targets `font_open` and `shape`, their seeds, `Cargo.toml` `[[bin]]` entries), both lock files, `docs/public-api/*.txt` regenerated (expect no item change), and the docs sweep: `docs/architecture.md` §6, `docs/reference/framebind-text.md` (the hostile-font paragraph, `sensitive`), `docs/decisions.md` (D-TEXT-03's rejected option, D-TEXT-05 status, D-TEXT-06 lifted, D-SEC-05 cost, D-SEC-12), `AGENTS.md` (the "two font crates" trap removed, the `fuzz/` row's target list), `docs/guides/testing.md` §15, `docs/roadmap.md` R-OSS-4 and parity rows "Mixed scripts in one run" and "Variable fonts", the review backlog's "Unmaintained font crates" item, `CHANGELOG.md`. Checks: `cargo deny check` with no ignore and no `advisory-not-detected` warning; `cargo tree -i` for every crate in 2.2's "leave" list; `scripts/check-target-deps.sh`; each new fuzz target for 600 s. Model: Sonnet high; review Opus medium.

**Step 8. Device measures (rule 17).** Section 7's runs, when the phone is free, and the results file. Model: Sonnet high for the runs' write-up; the maintainer reads the verdicts.

**Separate, after the move:** the lock update to a swash release on skrifa 0.50 (option b), with its own scene-set and Metal runs (5.2); real Bold files per weight (question 9.5).

---

## 9. Questions for the maintainer

**Answered 2026-12-11 ([D-TEXT-10](../decisions.md#d-text-10)):** 9.1 option (c), swash dropped now (the framework rasterises on zeno, paints COLR v0 itself, decodes `CBDT` and `sbix` with the `png` crate); 9.9 approved; 9.2, 9.3, 9.5 to 9.8, 9.10 and 9.11 as recommended; 9.4 answered by (c): COLR v0 goes through the framework's painter in this move. Section 8's steps change accordingly in the move's plan.

1. **Which versions.** (a) harfrust 0.12.0 with skrifa 0.44.0: one copy of each, smaller, but an older shaper without 0.16's work bounds and a second port later. (b) harfrust 0.16.2, skrifa 0.50.0, read-fonts 0.47.0, swash 0.2.10 kept: the current shaper, a duplicate skrifa and read-fonts (proxy +289,536 bytes) until swash publishes its raised bound, then a lock update. (c) As (b) without swash: no duplicate and no swash `unsafe`, but the framework rasterises outlines, COLR v0 and colour bitmaps itself and needs a PNG decoder. **Recommendation: (b)**, pinned exactly (`=0.16.2`, `=0.50.0`), steps 1 to 7 as written; if swash has not released by the 0.1.0 cut, decide then between shipping the duplicate as a recorded size exception and (c).
2. **A fallback to rustybuzz during the move.** **Recommendation: no.** One shaper at each step; the differential corpus and the moved pins are the safety net, and the old crates leave at the end of the same piece of work.
3. **The COLR budget.** read-fonts' walk has its own node limit (16,384), depth limit (64) and cycle check. **Recommendation: keep `colr::budget`** (4,096 visits): `MAX_PAINT_PIXELS` multiplies the visit count by the canvas size to bound the pixel work, and read-fonts' limit is four times larger.
4. **COLR v0 through our painter.** **Recommendation: not in this move**; swash keeps drawing v0 layers (no pixel change). Reopen with option (c).
5. **The R-OSS-4 riders.** **Recommendation:** in: script itemisation, the cached face, CFF2 variable faces, the scratch (as "owned lifetime", 6.4). Out, as its own task after the move: real Bold files per weight, because it changes font ids, `Carry` and the `chunk_ends` invariant again and needs no font crate.
6. **The pre-pass checks.** **Recommendation:** keep every check except the CFF2 refusal until step 4's test shows read-fonts and harfrust handle its fixture; keep them even then where they bound our own raw readers (`cmap`, `COLR`). They run once per font load.
7. **`FontData`'s address check on read-fonts' reads.** **Recommendation: yes**, hand read-fonts a `Blob` that wraps the `FontData` so every read asserts the owner's bytes did not move (two compares per read). Under the per-call `catch_unwind` (6.2), a failed assertion retires the font instead of ending the text code's call with a panic; the moved bytes are still never parsed.
8. **A native mixed-script comparison.** The Compose twin's Text page is Latin. **Recommendation:** measure on the existing Text and Transition pages and with the host benchmark's mixed-script set; add mixed-script paragraphs to both the gallery's and the twin's Text page only if the maintainer wants a device number for them (a twin change).
9. **The new transitive crates (rule 3), in (b) and (c).** `yoke` 0.8.4 and `zerofrom` 0.1.8 (crates.io owners Manishearth and the ICU4X release team, Unicode-3.0), `stable_deref_trait` 1.2.1 (Kimundi, jpernst, Storyyeller; MIT OR Apache-2.0), and the build-time proc macros `yoke-derive` 0.8.4 and `zerofrom-derive` 0.1.8 (the ICU4X owners, Unicode-3.0) and `synstructure` 0.14.0 (mystor, MIT). They come with read-fonts 0.47; option (a), on read-fonts 0.41, has none of them. **Recommendation: approve** them with the move; cargo-deny accepts every licence.
10. **D-TEXT-03's record.** Its rejected option says skrifa would be a new dependency; skrifa 0.44 has shipped through swash since then. **Recommendation:** update the record in step 7 to say the painter stays ours for its limits and wipes, now walked by read-fonts.
11. **The iOS half of rule 17.** No script measures text layout time on Apple. **Recommendation:** accept the Android device measures, the host benchmark and a look at the Catalyst Text page beside the SwiftUI twin's for this move, as a recorded exception; an Apple measuring script is its own task.

## 10. What blocks the move

- **Nothing blocks steps 0 to 7 technically.** Option (b)'s duplicate disappears only with a swash release that nobody in this project controls; it is a size cost, not a refusal (`cargo deny` warns).
- **Approvals:** question 9.1 (versions) and 9.9 (the new transitive crates, rule 3) before step 1.
- **Device measures** (section 7) need the phone free or a Test Lab run.
