# The glass pass: Framebind's own Liquid Glass, on Metal and then Vulkan (implementation plan)

**Status:** written on 2026-12-14. Task 1 built and reviewed (not committed); task 2 built and reviewed, fix round 1 applied (not committed); task 6 built on task 2 and reviewed, fix round 1 applied with task 2's (not committed); task 4 built (not reviewed, not committed); task 10's first part, the fallback draw, built and reviewed, fix round 1 applied (not committed); task 3 built (not reviewed, not committed); task 7 built (not reviewed, not committed); tasks 8 and 9 built (not reviewed, not committed); tasks 5, the rest of 10 and 11 built (their execution notes; not committed when these were written); tasks 12 and 13 not started. The maintainer decided its open choices on 2026-12-14 ("Decided by the maintainer" under "Decisions for the maintainer"); G3 is b, against the plan's recommendation. It plans phase 6a to 6c and the renderer half of 6e of the look design ([`../specs/2026-12-08-apple-look-design.md`](../specs/2026-12-08-apple-look-design.md), section 14), from its section 17 (the pass), 8.7 (the glass tokens), 5.4 and 5.5 (the `glass` feature that `framebind-look-glass` turns on) and L32 (Glass follows macOS 27 and iOS 27). It answers the maintainer's request of 2026-12-14, "i want to apple glass this translucent to frosted", made over Apple's own Liquid Glass slider (Clear to Tinted, in Appearance), with the glass drawn for real and one value from clear to tinted. Today every glass part of the Glass look (bars, floating buttons, sheets, the tab bar capsule) paints its opaque `fallback` (`crates/framebind-widgets/src/material.rs`, `Material::paint`), because no renderer pass draws glass. The design's decisions G2 to G6 and G8 to G15 are open, and so are the plan's own (GP1 to GP14, "Decisions for the maintainer"); every task names the decisions it waits for.

**Goal:** a Glass-look app shows its bars, floating buttons, sheets and the tab bar capsule as real glass on Metal (the Mac and the iPhone) and then on Vulkan (Android, later Windows and Linux): the content under each surface blurred, saturated, lifted and tinted, bent in a lens band at the edge, with a rim highlight; one value sets the glass from clear (see-through) to tinted (frosted); Reduce Transparency, Increase Contrast, power saving and a weak GPU draw the opaque fallback; a still screen draws no frame, a frame whose backdrop did not change reuses its blur, and the cost is measured against SwiftUI's `glassEffect` and a Compose `RenderEffect` twin (rule 17).

**Architecture:**

- **One instance kind, shared by both backends.** `framebind-render` gains `Kind::Glass`, `GlassInstance` and `Scene::push_glass`. A glass instance samples what is drawn before it (its backdrop), never what is drawn after it, and never pixels outside the app's own surface (design 17.1).
- **The backdrop is redrawn, not read back** (design 17.2, decision G6 a, open). Before the main pass, the instances drawn before a glass surface that meet its reach are drawn again at half size into a sub-rectangle of a small off-screen target. The drawable keeps `framebufferOnly` on Metal; the swapchain keeps its usage on Vulkan; the main pass stays one pass.
- **The blur is a dual Kawase blur at half size and below** (decision G11 a, open): levels down to a quarter, an eighth and a sixteenth and back up, the level count and tap offset chosen per sigma by a pure level plan. Tap offsets are multiples of half a texel, so the GPU's bilinear weights are multiples of 1/4 and exact.
- **The main pass composites.** A `Glass` fragment shader reads the blurred sub-rectangle, bends the sample in the lens band, applies saturation and lift, mixes in the tint, adds the rim highlight, the specular line and the glow, and draws the border, with the quad's distance-field antialiasing. The glass's content (label, icon) draws after it.
- **A cached blur.** Each glass sub-rectangle carries a backdrop key: a 64-bit FNV-1a hash of what its backdrop pass draws (the instances that meet its reach, their bytes as the GPU reads them, the sub-rectangle's place and size, the level plan, the surface size). An equal key reuses the kept blurred texture with no backdrop or blur pass. The key hashes instance bytes, not atlas texels, so an atlas upload, eviction or replacement in the frame (a glyph slot refilled under an instance whose bytes did not change), a purge and a new surface clear every kept key, as the damage tracker treats an atlas upload as full damage (`src/damage/mod.rs`). On Metal, which redraws every frame in full, this is what keeps a spinner elsewhere on the screen from re-blurring the bars. On Vulkan, partial redraw adds the second saving: a frame whose damage meets no reach leaves the glass as the loaded image holds it.
- **Clear to Tinted is one value resolved by the look.** `framebind-core` holds the value in `Env` (proposed `GlassLevel`, decision GP2); the Glass look mixes its three tint tiers (`tint_clear`, `tint`, and a new tinted end) into the one `tint` the renderer draws. The renderer never sees the level.
- **The fallbacks stay where they are.** Reduce Transparency, Increase Contrast and power saving make the look's tokens opaque (`framebind-look-glass/src/tokens.rs`, `glass_surface`); the renderer draws a glass instance as its fallback fill when it cannot run the pass (a weak GPU, the budget, a bound) or when the core paint walk finds a secret under the reach (G10).
- **The CPU reference draws the same pass** (backdrop redraw at half size, the same dual Kawase taps with each level rounded to 8-bit sRGB as the GPU's target format stores it, the same composite maths), so the golden hashes and the Metal bound of "Verify a change" step 3b cover glass.
- **The feature.** `framebind-look-glass` enables `framebind-core`'s `glass` feature, which enables `framebind-render`'s (design 5.4, L3 a, decided). Without it the paint walk turns a `GlassStyle` into its fallback quad and no pass code is compiled.

**Tech stack:** Rust 1.100.0; WGSL compiled by `naga` at build time (SPIR-V; MSL on Apple targets); `objc2-metal` and `ash` as declared today; Swift 6.4 and the macOS 27.0 SDK of `/Applications/Xcode-beta.app` for the SwiftUI twin; Kotlin and Compose for the Compose twin. No new outside crate, tool or asset (rule 3).

**Spec:** the look design, sections 5.4, 5.5, 8.7, 8.8, 14 (phase 6 rows), 15.2 and 17. Read beside it: [`2026-12-08-apple-look.md`](2026-12-08-apple-look.md) (its format, its Global Constraints), [`2026-12-11-essentials-images.md`](2026-12-11-essentials-images.md) and [`2026-12-11-essentials-drawing.md`](2026-12-11-essentials-drawing.md) (lanes E5 and E10 add instance kinds, `Kind::ALL`, scenes S10 Pictures and S11 Drawing, and change `INSTANCE_KINDS`), [`2026-12-06-metal-scene-set.md`](2026-12-06-metal-scene-set.md) (the Metal bound, D-RENDER-24), the measured Apple values in `../../../.superpowers/sdd/2026-12-08-apple-look/glass-held-values.md`.

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md): rules 3, 4, 6, 9, 11 to 13, 17 to 21, 23; guidelines 22, 25, 31, 36, 40, 41, 47, 48, 62, 63, 65, 69; rules 79 to 96; "Verify a change" with 3a, 3b, 4, 4a, 7a and 9a; the four pillars (security; efficiency, where battery and GPU cost over hours count and a measure that reads "behind" native is a defect). The root `CLAUDE.md`.

**Where the work stands (keep this line current):** (2026-12-14) task 1 is built, not reviewed or committed: the level plan, the reference blur and the Metal blur passes, all test-only, with the Metal bound holding on the checker, line grid and photo fixtures (largest difference 2 levels; Task 1's note). (2026-12-14) task 2 is built on lane E5's pending images work, reviewed, its fix round applied with task 6's (Task 6's note, "Fix round 1"), not committed: `Kind::Glass` (right after `Kind::Shadow`), `GlassInstance`, `Scene::push_glass`, `GlassCost`, the `glass` feature in `framebind-render` and `framebind-core` (turned on by `framebind-look-glass`), `INSTANCE_KINDS` 7; no backend draws glass (Task 2's note). (2026-12-15) task 6 is built on task 2, reviewed, its fix round applied, not committed: the glass plan (`draw_plan/glass/mod.rs`: glass layers, sub-rectangles, backdrops, the backdrop key and its cache, the backdrop steps, the damage growth), pure code that no backend runs (Task 6's note). (2026-12-15) task 4 is built, not reviewed or committed: `GlassLevel`, `Env::glass_level` and `Env::glass_level_override` in `framebind-core`, which no look reads (Task 4's note). (2026-12-17) task 10's first part, the fallback draw, is built and reviewed, its fix round applied, not committed: every backend and the reference draw each glass surface as its fallback quad (Task 10's note), so "no backend draws glass" above reads "no backend runs the glass pass". (2026-12-17) task 7 is built, not reviewed or committed: the glass shader, the backdrop variants, the 48-byte push block and the whole pass on the CPU (`testing/reference/glass/pass.rs`), which only tests run (Task 7's note). Tasks 5, 5a, 5b, the rest of 10, and 11 to 13 are not started. (2026-12-18) tasks 8 and 9 are built, not reviewed or committed: the glass scenes S10 to S13 with their golden lines (Task 8's note), and the glass pass on Metal (Task 9's note), so "no backend runs the glass pass" above reads "Vulkan does not run it". `framebind-look-glass` exists with `GLASS` and glass tokens that paint their fallback (look plan task 7). (2026-12-17) task 3 is built, not reviewed or committed: `GlassStyle`, `Visual::glass`, the paint walk's push and the secret rule in `framebind-core`, and `Scene::glass_reach` (Task 3's note); no widget sets `Visual::glass`. Lanes E5 and E10, both planned and not built, add instance kinds before this plan's would land. (2026-12-22) tasks 3, 5, 5b, 7, 8 and 9 are committed (9f68c5b6). Task 14 (Apple's glass, the fitted model) was written, not started: its "For the maintainer" choices M1 to M10 wait for the maintainer before any code. (2026-12-24) Task 14's steps 1 to 6 are built, not reviewed or committed (its notes, steps 1 to 6): Metal draws the fitted model. The large rows are refitted and the drawing is a blur ladder in place of the Kawase plans and the full-size layer, so M5's band is no question any more ("Task 14, the large sizes and the cost"); not reviewed or committed, and the last changes have not run on Metal. Its fix round 1 is built, not committed ("Task 14, fix round 1"): a press shows on glass, and light glass has Apple's dark outline and shadow.

## Research: Apple's Clear to Tinted setting and how Apple describes its glass

Read on 2026-12-14. Words used: **confirmed** (Apple says it on a page or in a video, or an SDK header shows it), **reported** (press or forum, not Apple's own page), **inferred** (this plan's reasoning), **not found** (searched, with what was searched).

| Question | Answer | Confidence | Source |
| --- | --- | --- | --- |
| Does the setting exist, and where? | Yes. iPhone: Settings, Appearance, Liquid Glass: "Drag the slider to the right to increase the tint of Liquid Glass, and to the left to make Liquid Glass more clear." Mac: System Settings, Appearance, a row named "Liquid Glass": "Drag the slider to adjust the appearance of app icons, all the way to the left for clear, all the way to the right for the heaviest tinting, or anywhere in between" (Apple's dash written here as a comma; Apple's Mac page names app icons; whether the same slider sets window glass is not stated there). Both pages are the 27 guides (their links carry `/27/`) | confirmed | Apple Support, "Adjust iPhone display and text settings" (`support.apple.com/en-nz/guide/iphone/iphd6804774e/ios`); "Change Appearance settings on Mac" (`support.apple.com/guide/mac-help/change-appearance-settings-mchlp1225/mac`) |
| Accessibility settings and the slider | "If you turned on Reduced Transparency or Increased Contrast in Accessibility settings, you need to turn them off to change the look for Liquid Glass." | confirmed | the iPhone page above |
| Apple's design guidance names the setting | "people can choose a preferred look for Liquid Glass in their device's settings, or turn on accessibility settings that reduce transparency or increase contrast in the interface", and the variants' "appearance ... can differ in response to certain system settings"; "If you use standard components from system frameworks, this experience adapts automatically" | confirmed | HIG Materials (`developer.apple.com/tutorials/data/design/human-interface-guidelines/materials.json`); "Adopting Liquid Glass" (`.../documentation/technologyoverviews/adopting-liquid-glass.json`) |
| Which OS versions | iOS, iPadOS and macOS 26.1 added a two-way choice, Clear or Tinted (iPhone: Settings, Display & Brightness, Liquid Glass; Mac: System Settings, Appearance). iOS 27 and macOS 27 replaced it with a continuous slider, Clear to Tinted, its default at the middle, with marks named in the press "Most transparent" (or "Ultra Clear", beta 5), "Default" and "Most tinted". Apple is quoted in the press: "we're adding a new slider and settings to adjust Liquid Glass, so you can set it anywhere from ultra clear to fully tinted" | 26.1 and its places: reported (TechCrunch reports Apple's statement to it, paraphrased); the 27 slider and its places: confirmed by the Apple Support pages above; the marks, the default and Apple's quote: reported | TechCrunch, 2025-10-20; MacRumors and 9to5Mac, 2025-10-20 and 2026-06-15, 2026-08-11 (iOS 27 beta 5), 2026-09-22 (macOS 27); the Apple Newsroom page was not found |
| Can an app read the setting? | No public API was found. Searched on this Mac, in the Xcode-beta 27.0 SDKs, following symlinks: every `.h` under `iPhoneOS27.0.sdk/System/Library/Frameworks` (4,548 files), `MacOSX27.0.sdk/System/Library/Frameworks` (24,324) and `MacOSX27.0.sdk/System/iOSSupport/System/Library/Frameworks` (5,259, the Catalyst UIKit the gallery builds against), and every iOS, macOS and Mac Catalyst `.swiftinterface` of SwiftUI and SwiftUICore, for `glassLevel`, `glassAppearance`, `LiquidGlass`, `tintedGlass`, `GlassTint` and `prefersTinted` (no hit); the headers that name glass at all were read (`UIGlassEffect.h`, `NSGlassEffectView.h`, `UIButtonConfiguration.h`, `UIBarButtonItem.h` and the like: API to draw glass, none to read the setting). By name: `UIAccessibility.h` has Reduce Transparency and Darker System Colors only; `UITraitCollection.h`'s iOS 26 and 27 additions hold no glass trait; every `ios(27.0)` and `ios(26.1)` to `ios(26.4)` UIKit addition was read; SwiftUI's `EnvironmentValues` has `accessibilityReduceTransparency` and no glass member; AppKit's `NSAccessibility.h` has `accessibilityDisplayShouldReduceTransparency` and `...IncreaseContrast` only. Not checked: a later 27.x SDK (only 27.0 is installed) and the 26.x SDKs (not installed; an API added in 26.1 to 26.4 would show in the 27.0 SDK, and none does). A forum thread asking this question for AppKit (`developer.apple.com/forums/thread/805589`) could not be read (the forum asked for a human check); a search engine's summary of it says an Apple engineer named no API and pointed to "Adopting Liquid Glass": reported only. A private `defaults` key, if one exists, is not an API and is not used | confirmed for the 27.0 SDK headers; reported for the forum | the SDK files above |
| Are `UIGlassEffect.Style.regular` and `.clear` that setting? | No. They are the app's choice of variant (`UIGlassEffectStyleRegular`, `UIGlassEffectStyleClear`; SwiftUI `Glass.regular`, `.clear`, `.identity`, with `tint(_:)` and `interactive(_:)`; AppKit `NSGlassEffectView.Style`), not a read of the user's slider. WWDC25: "There are two variants of Liquid Glass: Regular, which is versatile and adaptive, and Clear, which is permanently transparent and needs a dimming layer for legibility." The HIG: over bright content, "consider adding a dark dimming layer of 35% opacity" | confirmed | `UIGlassEffect.h`, `NSGlassEffectView.h`, SwiftUICore's interface (`public struct Glass`); WWDC25 "Meet Liquid Glass" (session 219); HIG Materials |
| Three things this plan keeps apart | (1) the user's slider, Clear to Tinted; (2) Apple's variants `.regular` and `.clear`; (3) the look's `tint_clear` token (design 8.7). Apple does not say how (1) maps onto (2), and the design does not say how (3) maps onto either | inferred | the rows above |
| How the glass is drawn: lensing | "The primary way Liquid Glass visually defines itself is through something called Lensing"; "Where as previous materials scattered light, this new set of materials dynamically bends, shapes, and concentrates light in real time"; objects "materialize in and out by gradually modulating the light bending and lensing" | confirmed (no numbers) | WWDC25 219 transcript |
| Blur and luminosity | "The regular variant blurs and adjusts the luminosity of background content to maintain legibility"; scroll edge effects blur and reduce the opacity of content under bars; the clear variant is "highly translucent" | confirmed (no numbers) | HIG Materials |
| Highlights | "Light sources shine on materials to produce highlights that respond to geometry and motion"; "in some cases, the lighting responds to device motion"; on interaction "the material illuminates from within" | confirmed (no numbers) | WWDC25 219 |
| Tint | "Selecting a color generates a range of tones that are mapped to content brightness underneath the tinted element ... changing its hue, brightness and saturation depending on whats behind"; a solid fill "breaks the visual character of Liquid Glass"; "The amount of tint and the dynamic range shift to always ensure buttons remain legible" | confirmed (no numbers) | WWDC25 219 |
| The adaptive shadow | "The element is aware of what's behind it and increases the opacity of its shadow when it is over text. Conversely, it lowers the opacity of its shadow when it is over a solid light background"; larger glass "casts deeper, richer shadows, has more pronounced lensing and refraction effects, and a softer scattering of light" | confirmed (no numbers) | WWDC25 219 |
| The accessibility settings | "Reduced Transparency, makes Liquid Glass frostier and obscures more of the content behind it. Increased contrast, makes elements predominantly black or white and highlights them with a contrasting border and Reduced Motion decreases the intensity of some effects and disables any elastic properties" | confirmed | WWDC25 219 |
| Any number for blur radius, tint alpha, lens width, highlight strength | None from Apple. The design's 8.7 values are measured by eye on macOS 27.3 or estimated; the held values (menus, alerts) are measured pixels on macOS 27.3 | not found from Apple | design 8.7; `glass-held-values.md` |
| A weak GPU on Android | `WindowManager.isCrossWindowBlurEnabled()` (Android 12): "Cross-window blur might not be supported by some devices due to GPU limitations. It can also be disabled at runtime, e.g. during battery saving mode, when multimedia tunneling is used or when minimal post processing is requested ... the app might want to change its theme to one that does not use blurs", with `addCrossWindowBlurEnabledListener` called on the main thread | confirmed (Android's docs) | `developer.android.com/reference/android/view/WindowManager#isCrossWindowBlurEnabled()` |
| The Compose twin's blur | `RenderEffect.createBlurEffect(radiusX, radiusY, edgeTreatment)` on a `RenderNode` or a view (Android 12) | confirmed | Android's `RenderEffect` reference |

**What follows for the plan.** No public API reads the slider on iOS 27 or macOS 27 (27.0 SDK), so the level is an app-level value with the system's default as its start (decision GP2). Native chrome (phase 4) follows the slider by itself; Framebind's own glass follows the app's value, so the two can differ when the user moves the slider (a recorded gap, open point 3). Apple's numbers for the tinted end are not published: they are measured on this Mac with the maintainer moving the slider (task 12; an agent does not change system settings).

## Global Constraints

- **Never commit, stage, stash or push** (rule 1). Each task ends with "List the changed and new files for the coordinator". No `git add`, `git commit`, `git stash`, `git checkout`, `git reset` or `git push`.
- **The shared folder.** Other agents edit `framebind/` at the same time: lanes E5 (images) and E10 (drawing) change the same renderer lists (`Kind`, `kind_index`, `INSTANCE_KINDS`, `pack::ARRAYS`, the instance layout tables, `vertex_format.rs`, the shaders, the reference, the scene set), the look plan's tasks change `framebind-widgets` and `framebind-look-glass`, and the gallery redesign changes the gallery's pages.
  - Before editing an existing file, run `git diff -- <file>`; where it shows changes this plan did not make, edit by adding lines and name the file in the task's file list.
  - Never run `cargo fmt`. Run `CARGO_INCREMENTAL=0 cargo fmt --check` and fix this plan's files with `rustfmt --edition 2024 <file>`.
  - No file swaps (as the look plan's constraints say). A recorded break edits this plan's own new code in place and is undone at once; a break in a shared file is made in a scratch copy under `.superpowers/sdd/scratch/`, deleted after.
- **Kind order and numbers come from HEAD.** This plan does not fix `INSTANCE_KINDS`, a scene number or a kind index. Each renderer task reads them at its start: if E10's `Kind::ALL` exists, `Kind::Glass` joins it; the glass scenes take the next free scene numbers (S12 and S13 when E5's S10 and E10's S11 are in, S10 and S11 otherwise; this plan calls them "Glass bars" and "Glass sheet").
- **Every kind gets a backdrop variant.** Lanes E5 (pictures) and E10 (gradients, arcs, turned variants) add shaders; each kind that can sit under glass is drawn by the backdrop pass, so each needs its backdrop variant (its fragment position through `surface_px`, task 7). Whichever lands second adds the variants for the other's kinds, in the same task.
- **Approved changes only.** The `glass` feature rests on L3 a (decided 2026-12-08). The decisions in "Decisions for the maintainer" are open: a task that rests on one waits for it, and its first step checks the answer. Any other crate, feature, tool, build step, Gradle or script change that is not listed here stops the task (rules 3 and 4).
- **Rule 23.** No platform name, type or `cfg(target_os)` in `framebind-core` or `framebind-widgets`. `GlassStyle`, `GlassLevel`, `Kind::Glass` are neutral; the platform parts are `metal/` and `vulkan/`.
- **Rule 11.** No UI-thread heap operation on a steady frame with glass and no frame at rest on a still glass screen; the Metal heap test (`a_steady_frame_allocates_nothing`, release) holds with glass on screen; the backdrop targets are made once and kept. New per-frame paths ship with a heap-count test at the exact number and a no-frame-at-rest test (guidelines 31, 48).
- **The Metal bound.** "Verify a change" step 3b runs after every task that changes what Metal draws. The bound of 4 levels (D-RENDER-24) is the maintainer's; no task loosens it. A glass frame over it stops the task (decision GP8).
- **Xcode per command.** Every command that needs Xcode sets `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer` on itself. Nothing runs `xcode-select`. No agent changes a system setting (Reduce Transparency, Increase Contrast, the Liquid Glass slider, Low Power Mode): the maintainer does, at a person-only step.
- **Device and lab use.** No `adb` and no phone unless the maintainer says it is free (rule 16). Firebase Test Lab iOS runs: 5 a day on physical devices, shared with another session; ask the maintainer before each run.
- **Size and names.** Rules 18 to 21 and 79 to 96. `src/scene/mod.rs` (987 lines) and `src/cost/mod.rs` (696) stay under 1,500: glass code goes in new files (`src/glass/`, `src/scene/glass.rs`, `src/cost/glass.rs`).
- **Words.** Plain present tense; no "will", "yet", "soon" or "should" for facts; no em dashes; no plan-task id in a code comment (guidelines 62, 63).
- **Shell.** `cat` is `bat` here: `command cat`, `command grep`.

## Review Focus

1. **Nothing old moved.** Every existing `scene-set.txt` line is unchanged after each task; the main pass's shader maths for the five old kinds give the same bits (the `surface_px` routing of task 7 is identity in the main pass, proved by unchanged hashes).
2. **The backdrop is what was drawn before.** A glass instance never samples itself, a later instance, another glass surface (it draws as its fallback in a backdrop) or a pixel outside the surface; the reach is `reach_px` of the level plan (the half-size texel's footprint, the blur's exact support and the composite's read) from every place the surface reads, the lens's inside its bounds included (corrected 2026-12-17), not a guess. Two glass surfaces in one scene batch share a glass layer when neither's bounds meet the later one's reach; when they do, the glass layer splits inside the batch and the later surface's backdrop holds the earlier one as its fallback quad (decided by task 6). A surface's own shadow is never in its backdrop (task 6, "Decided by review").
3. **The cache is sound.** A changed backdrop instance inside a reach always re-blurs (a test per kind of change: moved, recoloured, added, removed, clip changed, surface resized, level plan changed), and so does any atlas upload, eviction or replacement and a purge; a change outside every reach, with no atlas change, never does.
4. **Rule 11.** Exact heap counts on the paint walk with glass, on the Metal render thread with glass, and on Vulkan's; `assert_at_rest` on a still glass screen.
5. **Hostile numbers.** NaN, infinite, negative and huge blur, lens, radius, saturation, lift, alpha and level values are dropped or clamped before the scene, each with a negative test (guideline 69); none panics.
6. **Secrets.** A secret element under a glass reach draws the fallback (when G10 a is chosen), tested.
7. **The fallbacks.** Reduce Transparency, Increase Contrast and power saving give the same image as the solid fallback scene; a weak GPU and the budget give the fallback with one warning.
8. **Rule 23** grep: `command grep -rn 'target_os\|Apple\|iOS\|Mac\b\|Android' crates/framebind-core/src crates/framebind-widgets/src` shows no new line from this plan.

## Decisions this plan rests on

Decided: L3 a (Glass is the package `framebind-look-glass`, which turns the `glass` feature on), L4 a and L16 a (the app picks the look per platform crate), L6 (`Env::reduce_transparency`, `Env::increase_contrast`, and the proposed `Env::window_active`), L32 a (Glass follows macOS 27 and iOS 27), G1 a (native chrome first, then Framebind's own glass), G7 a (glass on Vulkan too), M30 b (the gallery's Glass trees have no golden frames), D-RENDER-23 to D-RENDER-25 (Metal draws the position shader set; the Metal bound of 4), D-RENDER-20 (partial redraw from instance hashes), D-PERF-08 and D-PERF-09 (the cost model).

Open, and the tasks wait for them where named: G2 (glass before 26: plain material), G3 (Reduce Transparency), G4 (Increase Contrast), G5 (power saving), **G6 (how the backdrop is made: the whole plan rests on its recommended a)**, G8 (weak GPU and budget), G10 (secrets under glass), **G11 (the blur: the plan rests on its recommended a, dual Kawase)**, G12 (text on clear glass), G13 to G15 (the classic option and Framebind's own bars), and GP1 to GP14 below.

## What 8.7 asks the renderer for, and where this plan draws it

| 8.7 token (Draws: render) | This plan | Task |
| --- | --- | --- |
| `tint`, `tint_panel`, `tint_sheet` | the one `GlassStyle::tint` the look resolves, mixed over the processed backdrop | 5 (look), 7 (shader) |
| the Clear to Tinted range | `tint_clear`, `tint`, and a new tinted end, mixed by the level | 4, 5 |
| `blur_dp` (12, 22, 28) | the level plan, counting the half-size target as the first level (as design 8.7 does): 3 levels (half, quarter, eighth) for 12 dp, 4 (a sixteenth more) for 22 dp, 4 with a widened last offset for 28 dp at 3x; task 1 sets each count against the reference's Gaussian | 1, 6, 7 |
| `saturation`, `lift` | applied in the composite, in sRGB-encoded values (the CSS filters the values were read from work there), then back to linear for the mix | 5, 7 |
| `highlight` (the 135 degree rim gradient) | in the composite, from the distance field; the five stops as 8.7 gives them (corrected 2026-12-17), in a band `highlight_width_px` wide (8.7: 1 dp) | 7 |
| `specular` (1.5 dp inner line, top and left) | in the composite, as a band inside the edge weighted by the normal's dot with the light | 7 |
| `border` shared with `highlight` | in the composite; the border's 0.5 dp line under the rim | 7 |
| `glow` (inner glow, 14 dp, sheet 24 dp) | in the composite, a band of the distance field | 7 |
| `lens_dp` | the lens band: the sample moves along the edge's inward normal, by two lens widths at the edge and none `lens_px` in, so the rim shows a mirrored copy of what lies further in (corrected 2026-12-17 from the maintainer's capture of macOS's glass; it read outward before) | 7 |
| The mock-up's CSS lens stand-in (a re-blurred 3 dp band) | not used: the real bend replaces it | |
| `shadow` (two shadows with spread; the adaptive opacity) | not in this plan: one `ShadowStyle` as today; the second shadow and the spread are core work, the adaptive opacity is open (open point 4) | |
| `selected` (the lozenge's inner top line) | not in this plan (phase 6d, widgets) | |
| `prominent` (tones mapped to the brightness under it) | not in this plan; the prominent button stays a solid accent fill (open point 5) | |
| `edge_effect` (the scroll edge effect) | not in this plan unless G12 takes a; then a glass instance with no lens (a follow-up task) | |
| `fallback`, with Increase Contrast | drawn today; the renderer's own fallback path reuses it | 2, 10 |

Not in this plan, by the design's phases: 6d (widgets on glass while held; Framebind's own glass bars and tabs and their behaviours, G15), 6f (`GLASS_CLASSIC`, G13, G14), `Env::material_style` and the plain material before 26 (G2), the content colour that adapts to the backdrop (G12 a), merging nearby glass shapes, interactive glass.

## File Structure

| File | Change | Task |
| --- | --- | --- |
| `crates/framebind-render/src/glass/mod.rs` (new), `src/glass/levels.rs` (new), `src/glass/tests/` (new) | the level plan (sigma to levels and offsets, the kernel's support and the reach), the backdrop key, the glass constants | 1, 6 |
| `crates/framebind-render/src/testing/reference/glass.rs` (new), `src/testing/reference/tests/glass.rs` (new), `src/testing/reference/mod.rs`, `shaders.rs` | the reference's backdrop redraw, dual Kawase and composite | 1, 7 |
| `crates/framebind-render/src/metal/glass.rs` (new), `src/metal/tests/glass.rs` (new), `src/metal/render_core.rs`, `src/metal/encode.rs`, `src/metal/pipelines.rs`, `src/metal/report.rs`, `src/metal/mod.rs` | Metal's targets, passes, cache and glass pipeline | 1 (blur only), 9 |
| `crates/framebind-render/Cargo.toml` (`[features] glass = []`), `crates/framebind-core/Cargo.toml` (`glass = ["framebind-render/glass"]`), `crates/framebind-look-glass/Cargo.toml` (`framebind-core` with `features = ["glass"]`) | the feature (L3 a) | 2 |
| `crates/framebind-render/src/scene/mod.rs`, `src/scene/glass.rs` (new), `src/scene/tests/glass.rs` (new), `src/instances/mod.rs`, `src/instances/tests.rs`, `src/vertex_format.rs`, `src/pack/mod.rs`, `src/cost/mod.rs`, `src/cost/glass.rs` (new), `src/cost/tests/glass.rs` (new), `src/report/mod.rs` | `Kind::Glass`, `GlassInstance`, `push_glass`, batching, the cost class, the report | 2 |
| `crates/framebind-render/src/draw_plan/mod.rs`, `src/draw_plan/glass.rs` (new), `src/draw_plan/tests/` (the existing `tests.rs` moves to `tests/mod.rs` when the folder gains a part; rule 84), `src/warnings/` | glass layers, sub-rectangles, steps, warnings | 6 |
| `crates/framebind-render/shaders/common.wgsl`, every `*_position.wgsl` and `line.wgsl`, `shaders/glass.wgsl`, `shaders/blur_down.wgsl`, `shaders/blur_up.wgsl` (new), `shaders/msl.rs`, `shaders/slots.rs`, `build.rs`, `src/shaders/mod.rs`, `src/pipelines.rs`, `tests/shader_layout.rs` | `surface_px`, the backdrop prelude, the blur and composite shaders | 7 |
| `crates/framebind-core/src/style/mod.rs` (`Visual::glass`), `src/style/glass.rs` (new: `GlassStyle`), `src/paint.rs`, `src/tests/glass.rs` (new), `src/lib.rs`; `crates/framebind-test/tests/glass_heap.rs` (new) | `GlassStyle`, the paint walk, the secret rule | 3 |
| `crates/framebind-core/src/glass_level.rs` (new), `src/view/mod.rs` (`Env`), `src/app/env_and_root.rs`, `src/tests/glass_level.rs` (new) | the Clear to Tinted value (shape by GP2) | 4 |
| `crates/framebind-widgets/src/material.rs`, `src/look.rs` (`LookInput`), the widgets that call `Material::paint` (`containers.rs`, `tab_bar.rs`, `dialog/mod.rs`, `dialog/island_view.rs`; `grouped_list.rs` asks for `Card`, solid), `src/tests/material.rs` (new) | glass tokens with the new fields, the resolution into `GlassStyle` | 5 |
| `crates/framebind-look-glass/src/tokens.rs`, `src/tests.rs` | the tinted end, saturation, lift, highlight, specular, glow | 5 |
| `crates/framebind-gallery/src/scene_set/glass.rs` (new), `src/scene_set/calibration.rs`, `src/scene_set/mod.rs`, `src/tests/scene_set/` (the golden readers, `weights.rs`, `metal.rs`), `src/lab/look.rs` | the glass scenes, the calibration scenes, the Lab page's glass level control | 5 (lab control), 8 |
| `screenshots/reference/scene-set.txt` | the new scenes' lines, added only | 8 |
| `crates/framebind-render/src/vulkan/glass/mod.rs` (new), `src/vulkan/glass/tests.rs` (new), `src/vulkan/frame.rs`, `src/vulkan/partial/mod.rs`, `src/vulkan/pipelines/mod.rs`, `src/vulkan/purge/mod.rs`, `src/vulkan/timing/mod.rs`, `src/vulkan/occlusion/mod.rs` | Vulkan's images, passes, damage growth, timing | 11 |
| `crates/framebind-apple/src/...`, `apple/FramebindHost/.../DisplaySettings.swift` | `Env::window_active` from the scene's key state (one export, through the export queue) | 10 |
| `android/host/...` (Kotlin) and `crates/framebind-android/src/...` | the cross-window blur value into `Env` (GP7; withdrawn 2026-12-26, no change) | 10 |
| `benchmarks/apple-swiftui/Sources/GlassPage.swift` (new), `benchmarks/android-compose/app/src/main/.../GlassScreen.kt` (new), `benchmarks/results/apple/`, `benchmarks/results/android/` | the twins' Glass pages and the results | 12 |
| `docs/architecture.md` §14, `docs/reference/framebind-render.md`, `docs/reference/framebind-core.md`, `docs/reference/framebind-widgets.md`, `docs/public-api/*.txt`, `CHANGELOG.md`, `docs/decisions.md`, `docs/status.md`, `docs/roadmap.md` (R-IOS-12), `docs/guides/testing.md` (section 11, the glass scenes) | docs | each task, 13 |

## Tasks

Sizes: S (a day or less of agent work), M (a task with tests and docs), L (several files across crates). Tiers from the root `CLAUDE.md` table: **several files** (`opus`, effort `medium`), **design judgment** (`opus`, effort `high`); every task's reviewer `opus` at `medium`.

The steps every task shares, in this order (written once here):

1. **Re-read and settle.** Read the task's sources and every file it lists at HEAD; `git diff` each and record foreign changes; read the kind order, `INSTANCE_KINDS` and the scene numbers at HEAD. Check the answers to the decisions the task waits for. Return to the coordinator before code with the final names (rules 79 to 91), any value no source gives, and any departure from this plan.
2. **Failing tests**, run and recorded (they first fail to build, then on the assertion the task names under "Fails first").
3. **Code.**
4. **Run** `CARGO_INCREMENTAL=0 cargo test -p <each crate touched>`, and `-p framebind-gallery -p framebind-look-glass` when core, widgets or the renderer changed; the no-feature line `CARGO_INCREMENTAL=0 cargo test -p framebind-core -p framebind-render -p framebind-widgets` (design 17.8) from task 2 on; read `git diff -- screenshots/reference/scene-set.txt` (added lines only); regenerate the public-API lists and read the diff; record each recorded break.
5. **Verify**: "Verify a change" steps 1 to 5, 7 and 7a, with `rustfmt --edition 2024` on this task's files only; 3a and 3b on a Mac when the task changed what Metal draws; 4 and 4a when `framebind-render` changed; the Apple clippy lines when Metal code changed; 9 (`scripts/build-android.sh debug`); then the rule 23 grep.
6. **Docs** in the same change (guidelines 36, 42, 62): `docs/architecture.md` §14 for each new limit, the crate references, `CHANGELOG.md`.
7. **List the changed and new files** and write the task's execution note under "Execution notes".

### Task 1: The blur, its CPU reference and the Metal bound on a checker (size: M; tier: design judgment)

Waits for: G11 (the blur), GP8 only if the bound fails. Runs first: the rest of the plan rests on its answer, so it is the first thing built.

**Why first.** The Metal bound allows 4 levels of difference on any pixel against the CPU reference. A blur chains passes through 8-bit targets, and each GPU pass rounds, filters and converts sRGB. If the bound cannot hold on a blur, every later glass frame fails step 3b, so this task proves it on the simplest input before any scene or instance exists.

**Files:**
- Create: `crates/framebind-render/src/glass/mod.rs` (`#[cfg(feature = "glass")]` from task 2; in this task behind `#[cfg(test)]` and the test handle only), `src/glass/levels.rs`, `src/glass/tests/levels.rs`; `src/testing/reference/glass.rs` (the reference blur), `src/testing/reference/tests/glass.rs`; `shaders/blur_down.wgsl`, `shaders/blur_up.wgsl`; `src/metal/glass.rs` (the blur passes only, on a given texture), `src/metal/tests/glass.rs`
- Modify: `build.rs` and `shaders/msl.rs` (the two blur shaders join the MSL list and the SPIR-V build), `src/testing/reference/mod.rs`, `src/metal/mod.rs` (`mod glass`)

**Interfaces (proposed):**
- `pub(crate) struct LevelPlan { levels: u8, offset_halves: u8 }`: the number of levels, the half-size target counted as the first (1 to `MAX_BLUR_LEVELS`; 1 is the half-size copy with no blur pass), and the tap offset in half texels, so every bilinear weight is a multiple of 1/4.
- `pub(crate) fn level_plan(sigma_half_px: f32) -> LevelPlan`: from the sigma at half size, in px; a non-finite or negative sigma is 0 (no blur: the backdrop copy alone).
- `pub(crate) fn support_px(plan: LevelPlan) -> f32`: how far one output pixel's taps reach in surface px, summed over the passes (half-size centre to centre, doubled).
- `pub(crate) fn reach_px(plan: LevelPlan) -> f32`: `HALF_TEXEL_FOOTPRINT_PX` (1) + `support_px` + `COMPOSITE_READ_PX` (2): how far anything drawn can reach a pixel of the glass through the half-size read, the blur and the composite's bilinear read. It is the reach every rule uses (tasks 2, 3 and 6) with the lens added, in place of 3 sigma: a later draw or a secret field outside it never shows through the glass.
- `pub(crate) const MAX_BLUR_LEVELS: u8 = 4;` (design 17.2, proposed 4).
- Reference: `pub fn blur(src: &Image, plan: LevelPlan) -> Image` in `testing::reference`, each pass sampling as the GPU does (bilinear at half-texel offsets, clamped to the sub-rectangle, the sRGB texels decoded to linear before filtering) and each level's output rounded to 8-bit sRGB, as an `RGBA8Unorm_sRGB` texture stores it.

**Steps:**
- [ ] **Failing tests.** `levels.rs`: `plan_grows_with_sigma` (more levels or a wider offset never lowers the support); `offsets_are_whole_half_texels`; `nan_sigma_is_no_blur`; `support_holds_the_impulse_response` (the reference's response to a one-pixel impulse is zero past `support_px`, and not zero one pixel inside it). Reference: `blur_of_a_flat_image_is_flat`; `blur_keeps_mean_within_one_level`; `plan_matches_gaussian_sigma` (the response's second moment within 10% of the asked sigma for 12, 22 and 28 dp at 2x and 3x; the tolerance is a proposal, settled in step 1); `levels_round_like_the_target` (a level written as floats and as sRGB 8-bit differs, and the reference keeps the 8-bit one). Metal (`metal/tests/glass.rs`, skipped by `FRAMEBIND_METAL_TESTS=skip` as the others): `blur_matches_reference_on_fixtures` (a 2 px checker, a 1 px line grid and a photo-like gradient fixture, each blurred at every plan of the three tiers, compared per pixel with `compare_rgba`: no channel over 4).
- [ ] **Code.** The level plan, the reference blur, the two blur shaders (down: 5 taps, the centre at 4/8 and four corners at 1/8; up: 8 taps; the standard dual Kawase weights, offsets from the plan), the Metal passes on an off-screen texture.
- [ ] **Fails first:** `blur_matches_reference_on_fixtures` fails to build, then on the first pixel over 4 if the reference does not round per level (recorded break: the per-level rounding removed).
- [ ] **Stop rule.** If a pixel stays over 4 with the reference rounding as the GPU does, the task stops, writes the counts per level and per fixture (`metal_spread_by_scene`'s format) in its note, and returns to the maintainer (GP8). It does not loosen the bound and does not change the bound's test.
- [ ] **Verify** with 3a and 3b.

### Task 2: `Kind::Glass`, `GlassInstance`, `push_glass`, the feature and the cost class (size: M; tier: several files)

Waits for: task 1; GP5 (the shape of `INSTANCE_KINDS`), GP14 (the kind's place). Shares lists with lanes E5 and E10: one of the three edits them at a time, in the order the coordinator sets.

**Files:** as the File Structure's rows for task 2.

**Interfaces (proposed):**
- `framebind_render::scene::Glass` (a field-bag struct, as `Quad`): `bounds: Rect`, `radii: [f32; 4]`, `tint: Rgba` (already resolved for the level), `fallback: Rgba`, `border: (f32, Rgba)`, `blur_px: f32`, `lens_px: f32`, `saturation: f32`, `lift: Lift` (`contrast`, `brightness`), `highlight: Highlight` (five stops: position and alpha along the 135 degree axis; corrected 2026-12-17), `highlight_width_px: f32` (added 2026-12-17: the rim's width), `specular: (f32, f32)` (width px, alpha), `glow: (f32, f32)` (width px, alpha), `flags: GlassFlags` (`fallback_only`: draw the fallback fill, set by the paint walk's secret rule and by the renderer's own fallback).
- `Kind::Glass`, placed right after `Kind::Shadow` in the draw order (GP14 a: a glass surface is a background its content sits on; its own shadow draws under it in the same layer).
- `Scene::push_glass(&mut self, g: Glass)`. Its layer rule: a glass push starts a new layer unless the current layer holds only shadows and glass; it is placed with its **reach** (bounds grown by `reach_px` of its level plan plus `lens_px`), not its bounds, so a later push of an earlier kind that meets the reach also splits. Consequence, recorded in `Scene`'s doc: shadows in the glass's own layer (its own shadow, as a rule) draw under it and are not in its backdrop. A NaN in bounds, radii, blur, lens, saturation or lift drops the push; negative blur and lens are 0, saturation is clamped to 0..=4 and lift to 0..=2 (proposed bounds, named constants).
- `GlassInstance` (`#[repr(C)]`, `Pod`): bounds, radii, tint and fallback (linear premultiplied, darkened by `instance_color` as every colour), border colour and width, highlight stops, specular, glow, saturation, lift, lens, the sub-rectangle's place in the backdrop target (filled by the packer from the draw plan, task 6), clip; its size a multiple of 16. Its layout table joins `vertex_format.rs`.
- `INSTANCE_KINDS` one more than at HEAD (GP5 a); `Scene::instance_counts` and `instance_capacities` grow with it: a breaking change with a `CHANGELOG.md` entry, as E5's and E10's.
- Cost: `FrameCost::glass: GlassCost` (`#[non_exhaustive]`, `const fn new`): `surfaces`, `backdrop_instances`, `backdrop_area_px` (at half size), `blur_area_px` (the sum of every pass's written area), `composite_area_px`, `reused` (surfaces whose backdrop key matched; 0 from `Scene::cost`, which sees one scene). `Scene::cost` fills all but `reused`; the report's line gains `glass=` with the surfaces and areas (the scripts that read the report line, `compare.sh` and the lab-energy readers, are checked by their tests in step 7 of "Verify a change"; a parser that reads by position gets the new field at the end).
- The feature: `framebind-render`'s `glass` gates `src/glass/`, the draw plan's glass steps, the backends' glass code and the glass shaders; without it `push_glass` stores the instance and every backend draws it as its fallback quad (one path for "no pass" in every build). `Kind::Glass` and `GlassInstance` exist in every build (GP5 a).
- When `src/glass/` leaves `cfg(test)` for the feature, this task mounts it from `lib.rs` (task 1 mounts it from `testing/reference/glass/mod.rs`), adds the `docs/architecture.md` §14 rows for `MAX_BLUR_LEVELS`, the offset bounds (`MIN_OFFSET_HALVES`, `MAX_SHALLOW_OFFSET_HALVES`, `MAX_OFFSET_HALVES`), `MIN_BLUR_SIGMA_HALF_PX` and the reach margins (`HALF_TEXEL_FOOTPRINT_PX`, `COMPOSITE_READ_PX`) (guideline 36), and, once lane E5 has landed `metal/pipelines.rs`, merges `metal/glass.rs`'s `function` with `pipelines.rs`'s `entry_point` (rule 20).

**Steps:**
- [ ] **Failing tests** (`scene/tests/glass.rs`, `cost/tests/glass.rs`, `instances/tests.rs`): `glass_starts_layer_over_quads`; `reach_meeting_later_kind_splits_layer`; `shadow_before_glass_shares_layer`; `nan_glass_is_dropped`; `negative_blur_is_none`; `glass_instance_layout_matches_table`; `cost_counts_backdrop_under_reach`; `wipe_clears_glass_instances`; `without_feature_glass_draws_fallback` (the reference draws a glass scene as the scene of its fallback quads, hash for hash).
- [ ] **Code**, then the CHANGELOG entry for `INSTANCE_KINDS` and the order of `Kind`.
- [ ] **Recorded break:** the layer rule tested against bounds in place of the reach (`reach_meeting_later_kind_splits_layer` fails).
- [ ] **Verify** with 3b (the instance tables and the scene-to-instance code changed; every existing hash unchanged).

### Task 3: `GlassStyle` and the paint walk in `framebind-core` (size: M; tier: several files)

Waits for: task 2; G10 for the secret rule (with G10 b the rule is left out and the test inverted). The paint walk pushes glass from this task on, and task 2 draws no glass on any backend, so a surface pushed before a backend draws glass would draw nothing: task 10's fallback draw lands before task 5 makes any widget set `Visual::glass` (decided by the review of task 2, 2026-12-15). This task's tests read the scene, not pixels, so it can land before the fallback draw.

**Interfaces (proposed):**
- `framebind_core::GlassStyle` (`#[non_exhaustive]`, `Copy`, `const fn new(tint, fallback)` and `with_*` copies for the rest, in dp: `with_blur_dp`, `with_lens_dp`, `with_saturation`, `with_lift`, `with_highlight`, `with_specular`, `with_glow`, `with_border`); `Visual::glass: Option<GlassStyle>` and its builder `Visual::glass(style)` (additive: `Visual` is `#[non_exhaustive]`).
- The paint walk: for an element with `glass`, push its shadow as today, then `push_glass` with dp turned into px at the walk's scale (opacity multiplies tint, fallback and border alphas; darken passes through as the scene's state), then its children. Without the `glass` feature: one fallback `Quad` with the style's border, as `Material::paint` draws today.
- **The secret rule** (G10 a): the walk keeps the bounds of every element painted this frame whose `InputKind::holds_secret` is true, in a fixed array of `MAX_GLASS_SECRETS` (proposed 16; past it every later glass draws its fallback, the safe side, with one warning); a glass whose reach meets one is pushed with `fallback_only`. The reach is task 2's: the bounds grown by render's `reach_px` of the glass's level plan plus `lens_px`, so a secret field one pixel outside the bounds but inside the reach falls back too. Kept in the walk's recycled state (rule 11).

**Steps:**
- [ ] **Failing tests** (`src/tests/glass.rs`): `glass_visual_pushes_one_glass`; `glass_respects_opacity_and_darken`; `secret_under_reach_draws_fallback`; `secret_outside_reach_keeps_glass`; `secret_bound_overflow_falls_back`; `nan_glass_values_never_reach_scene`. In `crates/framebind-test/tests/glass_heap.rs`: `steady_glass_frame_allocates_nothing` (0 heap operations after a warm-up); `still_glass_screen_wants_no_frame` (`assert_at_rest`).
- [ ] **Recorded break:** the reach test replaced by a bounds test (`secret_under_reach_draws_fallback` fails for a field under the lens band only).

### Task 4: The Clear to Tinted value in `framebind-core` (size: S; tier: several files)

Waits for: GP2 (its shape). Can run beside tasks 2 and 3.

**Interfaces (proposed, GP2 a):**
- `framebind_core::GlassLevel` (`Copy`, `Eq`; decided in review: no `#[non_exhaustive]`, the field is private): a value in 1/255 steps from clear (0) to tinted (255), `GlassLevel::CLEAR`, `GlassLevel::DEFAULT` (128: Apple's slider starts at its middle, reported), `GlassLevel::TINTED`; `GlassLevel::from_fraction(f32)` clamps and takes NaN as `DEFAULT`; `GlassLevel::fraction(self) -> f32`.
- `Env::glass_level_override: Signal<Option<GlassLevel>>`, `None` at start, written by the app (a settings control); `Env::glass_level: Signal<GlassLevel>`, kept at `override.unwrap_or(GlassLevel::DEFAULT)` the way `Env::reduce_motion` follows its override. This is the reduce-motion shape with the system half fixed at the default because no host can read the system's slider (Research). If Apple adds an API, `Env::system_glass_level` and `App::set_glass_level` are added beside it, the resolve becomes `override.unwrap_or(system)`, and no app changes.

**Steps:**
- [ ] **Failing tests** (`src/tests/glass_level.rs`): `glass_level_starts_at_default`; `override_sets_level_once` (a binding that reads `Env::glass_level` reruns once, a frame is wanted); `equal_override_wants_no_frame`; `fraction_round_trips_each_step`; `nan_fraction_is_default`. Heap: `level_change_allocates_nothing` in a `framebind-test` binary.
- [ ] **Recorded break:** the equality check removed (`equal_override_wants_no_frame` fails).

### Task 5: The widgets and the Glass look resolve glass (size: M; tier: several files)

Waits for: tasks 3 and 4; GP3 (the tinted end's values) and GP4 (what the level moves); task 10's fallback draw (decided by the review of task 2, 2026-12-15): once a widget sets `Visual::glass`, a backend without the pass must draw each glass surface as its fallback quad, or the Glass look's bars, buttons and sheets draw nothing from this task until tasks 9 and 11.

**Interfaces (proposed):**
- `GlassTokens` (`framebind-widgets`) keeps `new` with its 7 arguments (rule 96) and gains `with_*` copies: `with_tint_tinted(Rgba)`, `with_saturation(f32)`, `with_lift(Lift)`, `with_highlight(..)`, `with_specular(..)`, `with_glow(..)`, `with_blur_tinted_dp(f32)` (only if GP4 b); the fields stay public (additive: `#[non_exhaustive]`).
- `LookInput` gains `glass_level: GlassLevel` through `LookInput::with_glass_level` (additive), read from `Env::glass_level` by `theme_source`'s memo (one more signal in the memo; a level change that leaves the theme equal reruns no binding).
- `Material::glass_style(self, colors) -> Option<GlassStyle>` (`pub(crate)`) resolves a `Glass` material into core's `GlassStyle`: the tint is the level's mix of `tint_clear` (0), `tint` (128) and `tint_tinted` (255), each colour channel and alpha interpolated in two halves (GP4 a: tint only). The widgets that today call `Material::paint` for a glass material set `Visual::glass` instead and keep `paint` for `Solid`.
- `framebind-look-glass`: `GlassSet` gains `tint_tinted` per theme (estimates until task 12 measures, GP3), `saturation` and `lift` per tier from 8.7, the highlight stops, specular and glow. Reduce Transparency, Increase Contrast and power saving keep giving the opaque tokens: the fallbacks win over the level, as Apple's iPhone page says its accessibility settings lock the slider.
- The gallery's Lab page gains a "Glass" control beside "Look": a segmented control "Clear", "Default", "Tinted" that writes `Env::glass_level_override` (the gallery has no slider widget; phase 3f builds one).

**Steps:**
- [ ] **Failing tests:** in widgets, `glass_material_sets_visual_glass`; `solid_material_keeps_fill`; `level_mixes_three_tints` (0, 128 and 255 give the three tiers exactly; 64 gives the midpoint of clear and default); in the look, `fallbacks_beat_the_level` (Reduce Transparency at `TINTED` and at `CLEAR` gives the same opaque tokens); `tinted_end_is_more_opaque` (alpha rises with the level in both themes); the look's existing tests unchanged.
- [ ] **Recorded break:** the level read as `DEFAULT` always (`level_mixes_three_tints` fails).
- [ ] **Person-only check (after task 9):** the maintainer opens the Mac gallery, moves the Lab page's Glass control and judges clear to frosted.

### Task 5a: Content under the bars: the floating tab bar and top bar (size: M; tier: design judgment)

Added on 2026-12-17: the maintainer saw the native Mac gallery's tab bar in a strip of its own ("its not floting why is black strip") and asked for a bar that floats over the content, as in their glass reference. Design 10.2 left the scroll view's part to phase 4; the glass pass needs it, since a bar with nothing behind it has nothing to show. Until it lands, `tab_form::shell` lays the page above the bar in one column.

Waits for: look task 5 (it holds `framebind-widgets`); one agent in `framebind-widgets` at a time, so before or after look task 5b, not beside it. It does not wait for the glass pass: with the fallback (task 10's first part) the bar already floats, with a plain tint.

**Interfaces (proposed):**
- `ScrollView` and `VirtualList` (measured rows included) take a content inset that follows state: the content draws under the bars to the window's edge, and its first and last rows come to rest clear of them.
- The scrollbar, the edge glide, `ScrollHandle`'s targets, and bringing a focused field or an accessibility target into view all use the visible box between the insets.
- The gallery's Glass layout places its bars over the page (absolute, inside the safe area) and passes their height as the inset; the bar's shadow and hairline come from the look. The Soft layout keeps its attached bar (design 9.4).
- A tap on the bar never reaches the row under it; a tap beside the capsule does.
- The floating bar hugs its tabs, centred, with a maximum width, instead of spanning a wide window; it stays visible when a page opens; the bar keeps one colour and only the chosen tab carries the accent (Apple's tab bar rules, read through liquidglassdesign.com/blog/liquid-glass-tab-bar on 2026-12-17). Shrinking the bar on scroll (Apple's `tabBarMinimizeBehavior`, off unless an app asks) is a later option, not this task.

**Steps:**
- [ ] **Failing tests:** the last row of a list rests above the bar and scrolls under it; the first row rests under a top bar; the scrollbar ends at the bar; a focused field near the bottom comes to rest above the bar; a tap on the bar does not reach the row under it, a tap beside the capsule does; the keyboard up hides the bar and the inset goes; a steady fling under the bar allocates nothing; the accessibility order still reads the page, then the bar.
- [ ] **Recorded break:** the inset taken out of "bring into view" (the focused field stays under the bar).
- [ ] Goldens of the Glass pages at both densities regenerated, each changed line explained.

In a wide `Compact` window the drawn sidebar (look task 5b) replaces the tab bar; this task is for the iPhone, narrow windows and the top bar.

### Task 5b: The gallery's Glass page: the three materials and a transparency slider (size: S; tier: several files)

Added on 2026-12-17: the maintainer asked for a control in the gallery "to see how much" transparency there is.

Waits for: task 5 (the look resolves glass) and the slider widget (`df6b50ff`, built). The page can be built on the fallback draw; it shows real glass once task 9 (Metal) lands, and the two are checked together.

**What it holds:**
- A colourful, scrolling background (shapes and a gradient from the theme's accents, drawn by the canvas; no image file), so blur, tint and bent edges can be judged. A plain page shows nothing.
- On it, in glass: a floating bar, two buttons, a card with text, and a button that opens a sheet.
- **Glass:** a segmented control with Regular, Clear and Blur.
- **Transparency:** a slider from Tinted (0 %) to Clear (100 %) with the live percentage beside it and a Reset to Apple's default. It writes `Env::glass_level_override` (`1 - GlassLevel::fraction`), so the whole gallery follows, not only this page; both choices last as long as the app runs.
- A line that says why nothing moves when the system's Reduce Transparency or Increase Contrast is on (the fallbacks win), instead of a dead slider.

**Steps:**
- [ ] **Failing tests:** the slider writes the level and the percentage follows; Reset gives the default; the switch changes the look's material everywhere; with Reduce Transparency the line shows and the glass stays opaque; a still page wants no frame; the slider's drag allocates no more than its pinned count; labels and values for the accessibility tree.
- [ ] The SwiftUI twin gets the same page with the system's own glass (rule 17), with task 12.

### Task 5c: The content inset in core's keys and in a measured list's anchoring (size: S; tier: several files)

Added on 2026-12-23 from task 5a's review: two limits task 5a recorded, accepted for now and named here so they are not lost.

- **The keys' paging and "focus what came into view"** (`App::key_event` in `framebind-core`) page by the whole viewport and take a row under a floating bar as in view, because core does not know a scroll view's content inset. It matters only with a hardware keyboard at `Touch` (a tablet). Core needs the box between the insets: a scrollable element's insets beside its frame (set by the widgets' scroll view), read by the key paging and by the reveal of the focused element.
- **A measured list's anchoring** (`list/measured.rs`) takes the rows under a top bar as above the view, so a height change of a row under the top bar moves the rows that show. No caller has a top inset today (the gallery's top bars stay attached). The anchor is the first row at or below the inset's start, not the viewport's.

**Steps:**
- [x] **Failing tests:** Page Down under a floating bottom bar lands the next row just above the bar, and Page Up under a top bar just under it; Tab to a row under the bar brings it above the bar; in a measured list with a top inset, a row under the top bar that grows moves none of the rows between the bars.
- [x] **Recorded breaks:** the inset left out of each of the three.

### Task 6: The draw plan for glass: layers, sub-rectangles, the backdrop key (size: L; tier: design judgment)

Waits for: tasks 1 and 2; G6 a.

**Interfaces (proposed)** (pure code in `src/draw_plan/glass.rs`, tested without a device; built as `src/draw_plan/glass/mod.rs`, Task 6's note):
- **Glass layers.** Consecutive glass instances (in draw order, across scene layers) join one glass layer when nothing drawn between them meets any of their reaches (design 17.2 step 1). `MAX_GLASS_LAYERS` (proposed 4): a layer past it draws its instances as their fallback and notes `WARN_GLASS_LAYERS` once. Decided by review (2026-12-15; "Decided by review" below): a later surface joins when nothing drawn between the layer's first surface and it, but the shadows of its own scene layer, meets *its own* reach; two surfaces in one scene batch split there when the later one's reach meets the earlier one's bounds, its backdrop then holding the earlier one as its fallback quad; a surface's own shadow is never in its backdrop.
- **Pictures.** No backend draws a picture, so the plan leaves pictures out: they are neither drawn between surfaces nor in a backdrop. When a backend draws pictures, pictures join both (a picture is drawn between and is a backdrop instance, hashed by its instance bytes, generation included), and a picture upload in a frame clears every kept key, as an atlas upload does. Whichever lands second, lane E5 or this plan, does it. (Ended on 2026-12-26, see "Pictures behind glass (2026-12-26)" below.)
- **Sub-rectangles.** Each glass instance gets one sub-rectangle of its reach (task 2's: bounds grown by `reach_px` plus `lens_px`; every reach in this task is that one), at half size, rounded out to whole half-size pixels, packed in rows (shelf packing) into the layer's target; the packer writes the place into the instance (task 2's field). A target past `MAX_BACKDROP_SIDE_PX` (proposed 4,096) falls back with `WARN_GLASS_TARGET`.
- **Backdrop instances.** For each sub-rectangle, the instances drawn before its layer whose clipped extent meets the reach, at most `MAX_BACKDROP_INSTANCES` (proposed 2,048) a layer (past it: the fallback and `WARN_GLASS_BACKDROP`); glass among them draws as its fallback quad.
- **The backdrop key.** `backdrop_key(..) -> u64`: FNV-1a 64 over the surface size, the sub-rectangle's place and size, the level plan, the clear colour, and each backdrop instance's kind and bytes as the GPU reads them, in draw order (the damage module's hash, `src/damage/mod.rs`, reused, not copied: rule 20). Kept per glass layer in a fixed array of `MAX_GLASS_LAYERS` entries; equal keys for every sub-rectangle of a layer mark it reused. A frame with an atlas upload, eviction or replacement, a purge, a new surface or a failed frame clears every kept key first (step 1 reads how `src/damage/mod.rs` and `FrameFacts` take the same facts, and reuses them).
- **Steps.** `Step::BackdropBegin { layer }`, `Step::BackdropDraw { .. }` (the plain layout's draws, through the backdrop pipelines), `Step::Blur { level, direction }`, `Step::BackdropEnd`; a reused layer emits none of them. The main pass binds the layer's blurred texture before its glass batch.
- **Vulkan damage growth** (used by task 11): a frame's damage that meets a reach grows to the layer's reach; damage that meets none leaves the glass out of the region. Decided by review (2026-12-15): the damage grows by each surface's own pixels, not the layer's reach (design 17.4 says so since).

**Steps:**
- [ ] **Failing tests:** `bars_share_one_glass_layer`; `label_between_splits_glass_layers`; `fifth_layer_draws_fallback`; `backdrop_holds_only_instances_under_reach`; `glass_in_backdrop_is_fallback`; `key_changes_for_each_backdrop_change` (moved, recoloured, added, removed, clip changed, darken changed, surface resized, plan changed); `key_ignores_change_outside_reach`; `atlas_upload_clears_every_key`; `purge_clears_every_key`; `reused_layer_emits_no_backdrop_step`; `damage_meeting_reach_grows_to_layer`; `subrects_never_overlap`.
- [ ] **Recorded break:** the key computed over the sub-rectangle's bounds without its instances (`key_changes_for_each_backdrop_change` fails on "recoloured").

### Task 7: The shaders and the CPU reference of the whole pass (size: L; tier: design judgment)

Waits for: task 6; GP13 (the backdrop map's carrier).

**What it does:**
- **`surface_px`.** Every position shader and `line.wgsl` reads the fragment position through one function in `common.wgsl`, `surface_px(position)`, where it reads `in.position.xy` today. In the main pass it returns the position unchanged (bit for bit). The backdrop prelude, composed in `build.rs` and `shaders/msl.rs` as `METAL_TO_CLIP` is today, maps a target pixel to surface px with the sub-rectangle's origin in surface px and the scale 2; its `to_clip` does the inverse. Where those three numbers travel is GP13: lane E10 (its answered Q10 d) reads two of the push block's three reserved words in its turned variants, and a turned run under a reach is redrawn in the backdrop pass, so the reserved words cannot carry both. So the backdrop redraws with the same fragment maths at half size; its antialiasing band is one surface px, half a target px, which the blur hides and the reference copies.
- **`glass.wgsl`** (vertex and fragment): the distance `d` to the rounded rectangle as `quad_position.wgsl` computes it (shared code, not a copy: the corner function moves to `common.wgsl`, rule 20), the edge normal from the distance field's gradient; the lens: `depth = -d`, `bend = 2 * lens_px * (1 - depth / lens_px)^2` for `depth < lens_px`, the sample moved by `bend` along the inward normal (corrected 2026-12-17: measured on macOS's own glass; `lens_px` is held to a quarter of the shorter side); the blurred sample from the sub-rectangle, clamped half a texel inside it; saturation and lift on the sRGB-encoded value (the CSS formulas the 8.7 values come from: the saturate matrix, then `(v - 0.5) * contrast + 0.5`, then `v * brightness`), decoded back to linear; the tint mixed in linear premultiplied (as every blend of the renderer; GP9); the rim highlight from the five stops (corrected 2026-12-17) along the 135 degree axis inside a band `highlight_width_px` wide (1 dp); the specular band weighted by the normal against a light at the top left; the glow band; the border; coverage `clamp(0.5 - d, 0, 1)` as the quad's.
- **The reference** draws a glass scene in the same order: the backdrop redraw through `surface_px`'s mapping, task 1's blur, the composite with the same maths in `f32`.
- **Duties from task 6's plan** (the review of task 6, 2026-12-15): each `GlassStep::BackdropDraw` is scissored to its surface's region (`GlassSurface::region`), in the reference and in both backends, so an instance in two surfaces' backdrops writes neither's place twice; and the backdrop prelude checks the half-size texel's footprint again (task 6 confirmed it for a point sample at the texel's corner, scale 2: `HALF_TEXEL_FOOTPRINT_PX` 1).

**Steps:**
- [ ] **Failing tests:** `surface_px_is_identity_in_main_pass` (every existing golden hash unchanged: the guard of Review Focus 1); `backdrop_prelude_maps_subrect`; reference: `glass_over_flat_colour_is_tinted_flat` (no lens shows on a flat backdrop away from the rim); `lens_pulls_content_from_beyond_edge`; `highlight_strongest_at_top_left`; `fallback_only_draws_fallback_quad`; `glass_never_samples_outside_subrect`; `shader_layout` test for `GlassInstance`; the WGSL and MSL build tests for the three new shaders.
- [ ] **Recorded break:** `surface_px` given a scale of 2 in the main pass (every golden hash fails).
- [ ] **Verify** with 3b (shaders changed).

### Task 8: The glass scenes and their golden lines (size: M; tier: several files)

Waits for: tasks 3 and 7. M30 b holds: no Glass tree of the gallery is drawn; the scenes are built in `scene_set/glass.rs` from core's `Visual::glass(GlassStyle ...)` with fixed numbers copied from 8.7 (light and dark: tint, blur 12 and 28 dp, lens 12 dp, saturation, lift, highlight), because `framebind-gallery` does not depend on the look package.

**The frames** (Poco X8 Pro and Pixel 6 sizes, light and dark, as every scene):

| Scene | Frames | What it covers |
| --- | --- | --- |
| `Calibration::Glass` | one 200 x 120 dp glass rectangle, radius 24, over a fixed checker of quads | the per-pixel weight of the glass class; the simplest Metal bound case |
| `Calibration::GlassLens` | a 44 dp capsule over 1 px stripes and text | the lens band, the rim highlight, the specular line |
| Glass bars (S12, or the next free number) | S2's card feed under a full-width glass top bar, a glass tab bar capsule and a 44 dp floating glass circle: "top", "scrolled", "scrolled 1 px down", and "spinner only" (S6's spinner outside every reach) | the common case; the cache (the "spinner only" frame's image equals the frame before it, and the draw plan reports the layer reused); the half-pixel motion |
| Glass sheet (S13, or the next free number) | S3's page under a full-width sheet of the sheet tier (28 dp), "half way" and "settled" | the deepest level plan; a large surface |
| Glass fallback | the glass bars scene with five glass layers (the fifth past `MAX_GLASS_LAYERS`), and with a secret field under the top bar | the renderer's and the walk's fallbacks |

- [ ] **Failing tests:** each new frame has `image` and `cost` lines; `fallback_frame_equals_solid_scene` (the reduce-transparency style of the bars scene draws the hash of the same scene built with solid fallback quads); `spinner_frame_reuses_backdrop`.
- [ ] **The `modelled` lines.** The Poco's weights (`weights.rs`) have no glass weight. Until the calibration scenes are measured on the Poco (task 12, with the phone free), a glass scene's `modelled` line carries the cost without glass and the marker `glass=unweighted`, and `weights.rs`' gates skip the glass class; the measured weight replaces it in task 12.
- [ ] **Run** `UPDATE_SCENE_SET=1 CARGO_INCREMENTAL=0 cargo test -p framebind-gallery scene_set`, read the diff (added lines only), then 3b.

### Task 9: Metal: targets, passes, cache and composite (size: L; tier: design judgment)

Waits for: tasks 7 and 8.

**What it does** (design 17.3, with the cache added):
- The backdrop targets: private `RGBA8Unorm_sRGB` textures (`MTLStorageMode.private`, default hazard tracking, so a frame that rewrites a texture waits for the frame still reading it on the same queue), made on the first frame with glass: per glass layer a half-size target (ping and pong) and one per lower level, sized up in steps of 128 px and kept.
- **Nothing drawn after a surface is redrawn into its backdrop** (task 3's secret rule rests on it: a password field on a glass sheet leaves the sheet glass). The passes draw `GlassPlan::steps` and nothing else; `backdrop_holds_nothing_pushed_after_it` (`draw_plan/glass/tests.rs`) pins the plan, and a change of the layering keeps that test.
- The backdrop and blur passes in a **command buffer of their own**, committed before the drawable's, so its `GPUStartTime` to `GPUEndTime` is the glass work's GPU time (for the budget, task 10, and the frame report's new `glass_gpu_ns`); a reused layer encodes nothing, and a frame whose every layer is reused commits no such buffer.
- The main pass binds each layer's result and draws `Kind::Glass` with the glass pipeline; the drawable stays `framebufferOnly`.
- **Release.** The targets are wiped and released by the purge (as the atlases), on lock and background, and when a frame with no glass is drawn `GLASS_TARGET_IDLE_NS` (proposed 10 s) after the last frame with glass: checked on frames the app draws anyway, so no timer and no frame at rest. The kept backdrop keys are cleared with them, so a later frame re-blurs.
- **A surface turned to its fallback for a secret leaves nothing behind.** A frame whose surfaces are all drawn as their fallback counts as a frame with no glass for `GLASS_TARGET_IDLE_NS`. When a surface turns to its fallback because of a secret (`fallback_only`), its layer's target is wiped or its key forgotten in that frame, so no blur of what was under it is kept past it.
- The frame report: `glass_gpu_ns`, and the cost's `reused` filled from the plan.
- **The keys' duties** (task 6's `BackdropKeys`): `GlassPlan::make` on every drawn frame, with glass or not; `BackdropKeys::commit` on every drawn frame, whether or not it encoded a backdrop pass (a frame whose layers are all reused commits no backdrop buffer, and still commits its keys: a frame left pending makes the next one forget every key); `BackdropKeys::frame_failed` on every path that planned a frame and did not draw it; `BackdropKeys::clear` on the purge, a new layer and a released or remade target.
- **The fallback draw's duties** (task 10's first part packs each surface as its fallback quad; every place it fixed that in is here):
  - **The form is an input.** The packer (`pack/mod.rs`) is shared by Metal and Vulkan, so which form it writes for glass is an input per backend and per frame, off for Vulkan until task 11, for a weak GPU and past the budget. Otherwise Vulkan reads 224-byte `GlassInstance`s at the quad pipeline's 96-byte stride.
  - **Both forms in one frame.** A frame can hold surfaces drawn as glass and surfaces drawn as their fallback, and one surface can need both forms: glass in the main pass, and its fallback quad in a later layer's backdrop. One array of one stride cannot hold them: the fallback quads keep an array of quads, and the placed `GlassInstance`s get one of their own.
  - **The walk hashes what a surface is drawn as** (`walk_scene`, the `Kind::Glass` arm): the placed `GlassInstance` for a surface drawn as glass, the fallback quad for one drawn as its fallback. Then a change of the tint, blur, lens, saturation, lift, highlight or place is damage when the pass runs, as it is not today.
  - **The places.** `pack/mod.rs`: `STRIDES` with the `const` check beside it, `put_by_kind`, `MAX_STAMPED_BYTES` (224 bytes is past it), `wanted_counts`; `damage/mod.rs`: `walk_scene`, `MAX_INSTANCE_BYTES` (224 bytes is past it); `instances::sequence_offset` (byte 200); `draw_plan/mod.rs`: `pipeline_of`, and `PipelineRef::binding`'s glass arm (glass samples its backdrop, so it needs a layout and a set of its own); the pipelines: Metal's `state(Kind::Glass)`, which is `None`, and Vulkan's `pipeline`, which returns a null handle (`vulkan/pipelines/mod.rs`, task 11); the reference: the two routings that draw from the scene (`testing/reference/mod.rs` and `clamped.rs`) and the read-back, number and draw of `ordered.rs`; the cost's `Kind::Glass` arm, which adds the fallback quad to the drawn classes.
  - **A glass batch splits** in the draw plan where the glass layer changes (another target to bind) and where the form changes (glass, or the fallback quad with its own array and pipeline).
  - **The tests that pin the fallback** change with it, for the surfaces drawn as glass: both `glass_draws_its_fallback_quad`, `glass_packs_its_fallback_quad`, `a_glass_batch_draws_its_fallback_quads`, `glass_damages_as_its_fallback_quad`, `glass_costs_its_fallback_and_the_pass`, `opaque_path_prices_glass_whole`, `glass_instance_layout_matches_table` (its `sequence_offset` line) and Metal's "no glass pipeline" check. Each stays for a surface drawn as its fallback.

**Steps:**
- [ ] **Failing tests** (`metal/tests/glass.rs`): `glass_scenes_match_reference` (every frame of task 8 within the bound); `unchanged_backdrop_encodes_no_backdrop_pass` (a counter in the plan's output: 0 backdrop steps on the "spinner only" frame); `changed_backdrop_reblurs`; `targets_released_after_idle`; `purge_wipes_glass_targets`; `steady_glass_frame_allocates_nothing` (the release heap test, step 3a, with the glass bars scene).
- [ ] **Recorded break:** the backdrop key ignored, every frame re-blurred (`unchanged_backdrop_encodes_no_backdrop_pass` fails).
- [ ] **Run** the whole scene set: `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`, and `metal_spread_by_scene -- --ignored --nocapture` for the counts.
- [ ] **Without the feature:** `cargo test -p framebind-render --test metal_without_glass` on its own; `cargo test --workspace` never runs it, since look-glass turns `glass` on through core (added 2026-12-22).
- [ ] **Catalyst:** `scripts/build-apple.sh catalyst --check` exits 0; the maintainer opens the gallery and judges the glass (person-only).

### Task 10: The fallbacks at run time: weak GPU, the budget, the inactive Mac window (size: M; tier: several files)

Waits for: task 9; G8 and GP6 (the GPU floor), GP7 (Android's source), GP11 (recovery); the Apple export queue for the window state. Its first part, the fallback draw, waits for task 2 only and lands before task 5 (decided by the review of task 2, 2026-12-15; "Order and parallel work").

**The fallback draw (first, before task 5).** Every backend that does not run the pass (all of them until tasks 9 and 11, and later a weak GPU, the budget and each surface the glass plan sends to its fallback) draws each glass instance as its fallback quad (`instances::glass_fallback_of`: the fallback fill and border over its bounds and radii, under its clip and darken), in the glass instance's place in the draw order: the Vulkan backend, the Metal renderer and the reference renderer (all three routings) alike, so the reference still agrees with both GPUs. Until it lands, a pushed glass surface draws nothing on any renderer (task 2's departure 1). Tests: `glass_draws_its_fallback_quad` (the reference, Metal and the packer: a scene with glass draws the hash of the same scene with each glass replaced by its fallback quad), with the recorded break of the glass batch skipped again. It changes what Metal draws, so step 3b runs.

**Interfaces (proposed):**
- **Weak GPU at creation.** Metal: `MTLDevice::supportsFamily` below the floor of GP6 makes the backend draw every glass instance as its fallback for the session, with `WARN_GLASS_GPU` once. Vulkan: a device without linear filtering, colour attachment and sampled use for the target format in `vkGetPhysicalDeviceFormatProperties`, or without timestamp queries for the budget, falls back the same way.
- **Android's own signal** (GP7 a; withdrawn 2026-12-26, see GP7): the Kotlin host reads `WindowManager.isCrossWindowBlurEnabled()` and its listener (Android 12; Java only, so the Kotlin half, D-PLUGIN-15) and sends the value through `RustBridge` to a new `Env::backdrop_blur_available: Signal<bool>` (true at start and on every host that has no such source); the Glass look reads it through `LookInput` and draws its opaque tokens when false, as with Reduce Transparency. A host input is checked in Rust before `App` (guideline 38).
- **The budget.** `GLASS_BUDGET_NS` (proposed 2,000,000, design 17.6): the glass work's GPU time (Metal: task 9's command buffer; Vulkan: timestamp queries around the backdrop passes, task 11) over it on 30 drawn frames in a row (`GLASS_BUDGET_FRAMES`) makes the backend draw fallbacks for the session (GP11 a) with `WARN_GLASS_BUDGET` once. Reused frames do not count either way.
- **The inactive Mac window** (design 17.6): `Env::window_active: Signal<bool>` (L6's name, true at start), set by the Apple host from the scene's activation state (which UIKit notification carries a Catalyst window's key state is to verify in step 1); the Glass look draws its opaque tokens when false. One export in the Apple host's export queue.

**Steps:**
- [ ] **Failing tests:** `weak_gpu_draws_every_glass_as_fallback` (a fake device answer in the pure part); `budget_trips_after_thirty_frames`; `reused_frames_do_not_count`; `budget_warning_noted_once`; `blur_unavailable_makes_look_opaque`; `inactive_window_makes_look_opaque`; the Apple export's hostile input tests (an unknown state code refused); the Android bridge's (a call before the app exists refused).
- [ ] **Recorded break:** the 30-frame run counted as a total (`budget_trips_after_thirty_frames` trips early).

### Task 11: Vulkan: images, passes, partial redraw and timing (size: L; tier: design judgment)

Waits for: task 9 (the shared plan and shaders proven on Metal first). Can run beside task 10.

**What it does** (design 17.4): device-local `VkImage`s with `COLOR_ATTACHMENT | SAMPLED`, in task 9's size classes, each with a render pass that clears, draws and stores; one descriptor set the glass pipeline samples; the backdrop and blur passes in the frame's command buffer before the main pass, with an image barrier from attachment write to shader read; the swapchain's usage unchanged. A glass instance is never opaque: it joins no opaque array and occludes nothing, so `Depth` and `Runs` never cull content under glass; the backdrop pass draws its instances in the plain layout. Partial redraw: damage that meets a surface's reach grows by that surface's own pixels (`GlassPlan::grow_damage`, task 6; decided by its review, 2026-12-15, in place of the whole layer), and a frame whose damage meets none leaves the glass in the loaded image with no backdrop pass. Duties from task 6's plan: the packer writes each glass instance's place (`GlassPlan::place`) before the damage walk hashes it, so a place that moves is a change; `MAX_DAMAGE_PERCENT` is checked again on the grown region, which can pass it; each `BackdropDraw` is scissored to its region (task 7); `BackdropKeys::commit`, `frame_failed` and `clear` as task 9 calls them. Duties from task 10's fallback draw, listed under task 9: this task turns the packer's glass form on for Vulkan; the damage walk hashes what each surface is drawn as, the placed `GlassInstance` for glass and the fallback quad for a fallback, so a change of the tint, blur, lens, saturation, lift or highlight is damage when the pass runs (with the fallback quad hashed for a surface drawn as glass, a tint change would leave the old pixels on a partial frame); a frame whose surface changes between the two forms is damage by its bytes; and Vulkan's `pipeline` and `PipelineRef::binding` get the glass pipeline, its layout and its set. The cache key holds across partial and full frames. A frame whose surfaces are all drawn as their fallback counts as a frame with no glass for the release of the targets, and a layer's target is wiped or its key forgotten when its surface turns to its fallback for a secret, as in task 9. Nothing drawn after a surface is redrawn into its backdrop, on a partial frame or a full one, in either ordering: the passes draw `GlassPlan::steps` and nothing else (task 3's secret rule rests on it; `backdrop_holds_nothing_pushed_after_it` pins the plan). Release: the purge clears the images with a clear pass; lock, background and drop free them after the frames in flight finish. Timestamps bracket the backdrop passes for the budget (`vulkan/timing/`).

**The opaque path's depth layout** needs a glass variant that writes the depth of the instance's paint-order number (byte 200), as the other shaders' `*_depth` variants do. Without it glass draws at depth 0, over what is later than it. The batch split is task 9's.

**Steps:**
- [ ] **Failing tests** (pure, in `vulkan/glass/tests.rs`): `glass_never_joins_opaque_array`; `partial_frame_away_from_glass_skips_backdrop`; `partial_frame_meeting_reach_redraws_glass`; `a_tint_change_is_damage` (a surface drawn as glass whose tint alone changes, and in turn its blur, lens, saturation, lift and highlight: the frame's damage holds its pixels; the same change on a surface drawn as its fallback gives none); `images_freed_after_frames_in_flight`; the reference's damage tests extended to glass (`testing/reference/tests/damage/`: the simulated swapchain with glass gives the full redraw's image).
- [ ] **Run** the NDK lines (steps 4 and 4a), `scripts/build-android.sh debug`, and the Android gallery on the Lab page's Glass look (person-only on the phone, when the maintainer says it is free).
- [ ] **Recorded breaks:** the damage growth removed (`partial_frame_meeting_reach_redraws_glass` fails); the fallback quad hashed for every surface (`a_tint_change_is_damage` fails).

### Task 12: Rule 17: the twins, the calibration and the measures (size: L, in two halves; tier: several files)

Waits for: task 9 for the Apple half, task 11 for the Android half; GP10 (the iPhone limits), GP12 (the lab-energy module).

**Apple half (M).**
- **The twin.** `GlassPage.swift` in `benchmarks/apple-swiftui`: the List page's rows scrolling under a capsule bar with `.glassEffect(.regular, in: .capsule)` and a 44 pt floating glass circle, `--open glass`; built as Mac Catalyst and as a macOS app (`scripts/build-apple.sh twin`, `twin-mac`), with a `swift test` for its plain parts. The gallery's same page: the List rows under the Glass look's glass top bar and floating button (the Glass trees of the gallery redesign, or a lab screen built for this when they are not in).
- **Calibration (person-only steps).** The maintainer sets the Liquid Glass slider to its left end, its middle and its right end in turn; at each, the agent captures the twin's window (`screencapture -l`) over the fixed backdrops (white, black, the checker, a photo-like gradient) and reads pixels, as the held-values probe did: the tint and alpha at each end (GP3), the blur's width, the rim's profile, the lens's offset. Then the maintainer turns Reduce Transparency and Increase Contrast on in turn, for G3 and G4's inputs. Every setting is put back as it was, and checked, by the maintainer. The values go into `tokens.rs` with "measured on macOS 27.3" comments.
- **The lens at a corner's diagonal.** Where a corner's radius is smaller than the lens, the edge normal turns at once from one side's to the other's inside the corner, so the bend jumps across the diagonal. A capsule has no such place. Look at it on a sheet and a panel, and compare with the system's.
- **Measures on the Mac**, release against release, the frame report off in both (the Apple host's switch, the look plan's note): frame time, `glass_gpu_ns` and `gpu_ns`, CPU time while scrolling and at rest, `phys_footprint`, `top`'s energy impact (two samples, the first dropped). The system's glass may run partly in the render server (design 4.9), so the twin's own numbers leave work out; the fair measure is the whole frame's GPU time of both processes in Instruments' Metal trace (design R10). A "behind" is an open defect (rule 17).
- **The iPhone** (Firebase Test Lab, the maintainer's go-ahead per run): only the `iphonese3` model has iOS 26 (26.3); none has 27, so the run is on 26.3, not L32's 27 (GP10). What a run gives: the gallery's own frame report lines from the device log and a video. Test Lab's iOS results list no GPU or energy numbers (to confirm in step 1). Robo drives an app through its accessibility tree, and whether the gallery's iOS accessibility adapter is in by then is not known here, so the run starts on the glass page through a launch argument. The twin's numbers on the iPhone are its screenshots only.

**Android half (M).**
- **The twin.** `GlassScreen.kt` in the Compose twin: the same list under a bar whose background is the list drawn again in a graphics layer with `RenderEffect.createBlurEffect` (Android 12), `--es open glass`.
- **Measures:** `compare.sh run page:glass --apps gallery,compose` (a new scenario with its parser test, `compare-test.sh` fixtures), `gfxinfo` GPU percentiles against the report's `gpu_ns` and `glass_gpu_ns` (measured differently, as `page:list-gpu` says), settled PSS and GPU memory, and an energy arm on the Pixel through Firebase Test Lab (probe 3's method), which needs a change in the `:lab-energy` Gradle module (rule 4: GP12). The Poco calibration run of `Calibration::Glass` gives the glass weight for `weights.rs` (task 8's marker removed).

### Task 13: Closing docs and the whole verify (size: S; tier: several files)

`docs/architecture.md` §14 rows for `DEEPEST_LEVEL` (task 14's ladder; `MAX_BLUR_LEVELS` is gone), `MAX_GLASS_LAYERS`, `MAX_BACKDROP_INSTANCES`, `MAX_BACKDROP_SIDE_PX`, `MAX_GLASS_SECRETS`, `GLASS_TARGET_IDLE_NS`, `GLASS_BUDGET_NS`, `GLASS_BUDGET_FRAMES`, each with its behaviour at the bound; `scripts/check-doc-facts.sh` passes; `docs/status.md`, `docs/roadmap.md` (R-IOS-12), `docs/decisions.md` (the entries the maintainer approved), `docs/guides/testing.md` §11 (the glass scenes); the design's section 17 gets a note where the plan departs from it (the cache, the separate command buffer, the layer rule); "Verify a change" in full.

The recount of `docs/reference/framebind-core.md` §19 (Completeness), done on 2026-12-26: 1,418 items (the note "Task 13, the documents" below). The task was: count each item of the list once, in the section that documents it, and set the table, the total and the prose to the count.

### Task 14: Apple's glass, the fitted model (size: L; tier: design judgment)

Written 2026-12-22 from the phase 2 hand-off (`../../../.superpowers/sdd/scratch/glass-model/PHASE2.md`, with `model.py`, `table2.md`, `slider_table.md` and `rim2.json` beside it) and the probe that captured Apple's glass (`../../../.superpowers/sdd/2026-12-08-apple-look/apple-glass/README.md`). Numbered 14 because task 13 (closing docs) exists; task 13 runs after this one. Waits for: tasks 3, 5, 5b, 7, 8 and 9 committed (9f68c5b6); the maintainer's answers to "For the maintainer" below, before any code. Replaces GP4 a (the level moves the tint only) and the 8.7 values for Metal; Vulkan keeps drawing the fallback until task 11.

**Goal.** The glass Metal draws is the model fitted to Apple's own captures on macOS 27.3, not the CSS-style mock-up of design 8.7: a tone curve on the luma of a mix of a sharp and a blurred backdrop, a lens with a band B wide and a curve L long, and a rim of a thin line and a glow that is bright at the top and bottom. Every number comes from a table at five slider anchors (0, 0.25, 0.5, 0.75, 1) and two size classes (small, large), per mode (dark, light) and material (Regular, Clear).

**What the maintainer sees.** The gallery's Glass bars and Small scene, drawn by Metal, under Apple's captures `a-<mode>-<kind>[-<slider>].png` in the layout of `glass-pictures/model2-*.png` (Apple above, ours below): dark and light; Regular at slider 0, 0.5 and 1; Clear. Then slider 0.25 and 0.75 on the probe scenes. The Home Appearance card's slider moves the blur, the tone and the rim, not the tint alone (GP4 a, corrected in Tasks 5 and 5b's note).

#### For the maintainer

Put to the maintainer before any code. One recommendation each.

| # | Choice | Recommendation | Breaking? |
| --- | --- | --- | --- |
| M1 | The shape of the model's numbers in `GlassStyle` | **a.** One `#[non_exhaustive]` `Copy` struct `GlassModel` in core (`tone: [f32; 4]` = q0, q1, q2, s; `mix: [f32; 2]` = a_dark, a_light; `blur_dp`; `sharp_dp`; `lens: [f32; 2]` = B and L as fractions of the shorter side with a dp cap each, four numbers; `rim: GlassRim` = `line: [f32; 2]` and `glow: [f32; 2]` (c, c_dark), `line_dp`, `glow_dp`, `side_power`, `floor`). `GlassStyle` holds `small` and `large` `GlassModel`s; the paint walk mixes them by the size class. b. A flat list of `with_*` setters as today | Breaking (core): `with_saturation`, `with_lift`, `with_highlight`, `with_specular`, `with_glow`, `with_lens_dp` and `with_blur_dp` go; `GlassStyle::new(tint, fallback)` stays and gains `with_model(small, large)` |
| M2 | Where the size class is mixed | **a.** In the paint walk, at push: `t = clamp((shorter dp − 62) / 43, 0, 1)`, then `GlassModel::mix(small, large, t)`, about 20 multiply-adds per surface on a painted frame, no allocation; the tables and the anchors are mixed once per level, material or mode change by the look. b. In the look per element (the look does not know sizes) | Not breaking beyond M1 |
| M3 | The shadow | **a.** `GlassStyle::with_shadow(dy_dp, sigma_dp, alpha_large)`: the walk pushes a `Shadow` (the existing kind) before the glass with alpha `alpha_large · t`; Clear passes none. The element's own `Visual::shadow` still draws when set; the look sets none on glass. b. The look writes `Visual::shadow` per element | Additive |
| M4 | `scene::Glass` and `GlassInstance` | **a.** As listed under "The API" below: the instance stays 224 bytes (the freed fields hold the new ones), so `STRIDES`, `MAX_STAMPED_BYTES` and `MAX_INSTANCE_BYTES` keep their values; `tint` leaves the instance (the fallback field carries the fallback). b. Grow to 240 or 256 bytes | Breaking (render): fields of `Glass` go and come; `GlassLift`, `GlassStop`, `GlassBand`, `MAX_GLASS_SATURATION` and `MAX_GLASS_LIFT` go |
| M5 | The small blur of Clear (the coordinator's answer 1, with a gap the hand-off leaves) | **a.** The full-size layer is made where `sharp_px < 2` **or** `blur_px < 4`. Where `blur_px < 4` it is blurred by `max(blur_px, sharp_px)` and read as both S and W (no Kawase pass for that surface). Clear at 0.5, large (sigma 1, sharp 4 in the table) is then drawn from the full-size layer at sigma 4 px at 2x, so the hand-off's "at most 7 px" for the sharp read becomes at most `ceil(3 · 4) + 1 = 13` px at 2x. b. Only where `sharp_px < 2`, as the hand-off's first line says, and Clear at 0.5 large keeps the half-size copy that answer 1 set out to remove | a: not breaking |
| M6 | The jump where a mixed value crosses 2 px (sharp) or 4 px (blur) | **a.** Accept: the form changes at one slider step and at one size; measured on the probe scenes at 0.25 and 0.75 before and after. b. Fade between the two forms over a band (both layers read, twice the cost there) | — |
| M7 | Reduce Transparency (G3 b) | **a.** Regular's slider-1 anchor (the most tinted) at every level and material, with the blur's sigma raised to the large row's 56 px at 2x and `mix` 0, until a capture of the system's glass with Reduce Transparency on exists. b. A capture first, the frosted style of today until then | Not breaking |
| M8 | The third material, `Blur` (no table in the hand-off) | **a.** Regular's anchors with the lens's B and L at 0 and the rim's four c at 0: the tone and the blur only. b. Drop `Blur` | Not breaking (a) |
| M9 | The inactive Mac window (the probe's 960 x 360 captures: no lens, no edge light, more blur) | **a.** Not in this task: task 10 gets a row "the inactive window draws the model with B, L and the rim at 0 and sigma from the inactive captures", fitted then. b. Fit it here | — |
| M10 | Light Regular's side line (answer 2) | **a.** Fit again with floor 0.1, keep the fit with the lower error on the rim band, and keep floor 0 only if the pictures show no side line in Apple's light Regular; both results in the note | — |

**Decided by the maintainer (2026-12-23):**

- **M1 and M4: a, replace.** `GlassStyle`'s old knobs go and `GlassModel` takes their place; `scene::Glass` and `GlassInstance` change the same way. Breaking before 1.0; the CHANGELOG says how an app moves.
- **M8: a, keep `Blur`**, as Regular's anchors with the lens's B and L and the rim's four c at 0.
- **M6: no visible step; the slider behaves as Apple's does, smoothly** (Apple's probe captures at 0, 0.25, 0.5, 0.75 and 1 change continuously). Not a: where a mixed value crosses 2 px (sharp) or 4 px (blur), the two forms are blended across a band (b), or another design with no step is used. The proof: pictures at slider steps of 0.05 around each crossing, beside Apple's captures where they exist, and a test that two neighbouring slider values differ by at most a stated bound.
- **M2, M3, M5, M7, M9, M10: a, as recommended.**

**The CHANGELOG entry (sketch, `framebind-core`, `framebind-render`, `framebind-widgets`, `framebind-look-glass`, Breaking):**

> Glass draws the model fitted to Apple's captures. `GlassStyle` loses `with_blur_dp`, `with_lens_dp`, `with_saturation`, `with_lift`, `with_highlight`, `with_specular` and `with_glow`, and gains `with_model(small, large)` with `GlassModel` and `GlassRim`, and `with_shadow`. `scene::Glass` loses `saturation`, `lift`, `highlight`, `highlight_width_px`, `specular`, `glow`, `tint` and `lens_px`, and gains `tone`, `mix`, `sharp_px`, `lens: GlassLens` and `rim`; `GlassLift`, `GlassStop`, `GlassBand`, `MAX_GLASS_SATURATION` and `MAX_GLASS_LIFT` are gone. **The move for an app:** an app that built a `GlassStyle` by hand takes `GlassTokens` from the Glass look (`framebind-look-glass`), or builds a `GlassModel` from one of its anchors (`glass_model(mode, material, slider)`); `tint` and `with_border` stay and are what the fallback and Increase Contrast draw. `GlassTokens` holds five anchors per material, not three styles.

#### The API

| Item | Gains | Loses | Kept |
| --- | --- | --- | --- |
| `GlassStyle` (core) | `small`, `large: GlassModel`; `shadow: Option<GlassShadow>` (dy, sigma in dp, alpha at t = 1); `with_model`, `with_shadow`; `GlassModel::mix` and `GlassStyle::mix` over every number | `blur_dp`, `lens_dp`, `saturation`, `lift`, `highlight_dp`, `highlight`, `specular`, `glow` and their `with_*` | `tint` (the look derives the fallback and Increase Contrast's fill from it), `fallback`, `border` |
| `scene::Glass` (render) | `tone: [f32; 4]`, `mix: [f32; 2]`, `blur_px` (kept, now the W sigma), `sharp_px`, `lens: GlassLens { band_px, curve_px }` (B, L), `rim: GlassRim` in px | `tint`, `lens_px`, `saturation`, `lift`, `highlight`, `highlight_width_px`, `specular`, `glow` | `bounds`, `radii`, `fallback`, `border`, `border_width`, `fallback_only`, `opacity` |
| `GlassInstance` (224 bytes) | `tone` 16 (q0, q1, q2, s), `lens_rim` 16 (B, L, line_w, glow_w), `rim_c` 16 (c_line, c_glow, c_line_dark, c_glow_dark), `rim_mix` 16 (side_power, floor, a_dark, a_light), `sharp` 16 (the full-size layer's place, texels), `sharp_origin` 4 | `tint` 16, `highlight_at` 20, `highlight_alpha` 20, `highlight_width_px` 4, `bands` 16, `filter` 16, `_pad` 12 (now 4) | `bounds`, `radii`, `fallback`, `border`, `clip`, `border_width`, `backdrop`, `color_factor`, `backdrop_origin`, `sequence`, `flags` (bit 1: read S from the full-size layer; bit 2: W is S), `opacity` |
| `glass::LENS_BEND` | — | gone | — |

The count, checked against `instances/mod.rs`: the kept fields are 136 bytes; the new ones 84; 220, padded to **224**. `sharp_px` and `blur_px` need not reach the GPU (the plan blurs; the shader reads only which layer, from `flags`). `sequence_offset` moves from byte 200; step 1 writes the layout table and the `shader_layout` test first. If WGSL's 16-byte vector alignment does not close at 224, M4 b (240) is the fallback, with `STRIDES`, `MAX_STAMPED_BYTES` and `MAX_INSTANCE_BYTES` moved and recorded.

#### Where the tables live

- **`framebind-look-glass/src/model.rs`** (new): the hand-off's table as `const` arrays, `[mode][material][anchor][size]` of `GlassModel`, values converted once from px at 2x to dp (lengths halved; the tone, `mix` and rim levels unchanged), each row with the line of `table2.md` it came from in a comment; the shared rim shape per mode and material; the shadow (dy 8 dp, sigma 16 dp, alpha 0.17 dark, 0.12 light, none for Clear); B and L as `(fraction, cap_dp)`: Regular (0.28, 33.5) and (0.20, 16.5), Clear (0.46, 43.5) and (0.32, 17.5).
- **Resolved on the CPU once per change.** `glass_surface` (`tokens.rs`) mixes the two anchors around the level (linear in the slider) for both size rows when the level, the material, the mode or an accessibility value changes; `ThemeSource::surface` keeps its rule (only bindings that paint glass read the level). The walk mixes the size class at push (M2). Never per frame of a still screen: nothing reruns at rest.
- **`GlassTokens`** holds the resolved `GlassStyle` per material, as Tasks 5 and 5b's note built it; its `at(level)` mixes five anchors in place of three styles.
- **The forms:**

| Input | Form |
| --- | --- |
| Reduce Transparency (G3 b) | M7 a: Regular, anchor 1, `blur` 56 px at 2x, `mix` 0, at every level and material; the level does not move it (Apple's guide) |
| Increase Contrast (G4 a) | the opaque fallback with the 1 dp border at 0.45, as today: no model |
| Power saving (G5 a) | the opaque fallback, as today |
| A weak GPU, the budget, a bound, a secret (G8, G10) | the fallback, as today |
| Vulkan until task 11 | the fallback, as today |

#### The shader (WGSL `glass.wgsl`, MSL through naga, the reference `testing/reference/glass/composite.rs`)

1. `d` from the shared corner function; `depth = max(-d, 0)`; `n` the inward normal from the gradient; `h` the shorter side in px.
2. `left = clamp(1 - depth / L, 0, 1)` (with `L > 0`; `L = 0` draws no lens: the CPU sets B to 0 too), `bend = min(B · left², max(h/2 − depth, 0))`, `at = position + n · bend`.
3. `S` = the full-size layer at `at` where the surface has one (flag), otherwise the half-size level 0 at `at`; `W` = S where the W flag is set (blur < 4, M5), otherwise the Kawase result at `at`. Both clamped half a texel inside their places, as today.
4. Re-encode S and W to sRGB (the targets are sRGB and read back decoded); `C = W + a_dark · min(S − W, 0) + a_light · max(S − W, 0)`; `Y = dot(C, rec709)`; `out = q0 + q1·Y + q2·Y² + s·(C − Y)`.
5. `side = floor + (1 − floor) · |n.y|^side_power`; `dark = 1 − mean(out)`; `out += side · ((c_line + c_line_dark·dark)·exp(−depth/line_w) + (c_glow + c_glow_dark·dark)·exp(−depth/glow_w)) / 255`, the rim times `color_factor` (the scene's darken; the tone's q0 is too, so a scrim darkens the glass as it does today's tint).
6. `clamp(out, 0, 1)`, decoded to linear, premultiplied by the coverage `clamp(0.5 − d, 0, 1)` and `opacity`; the border over it as today.

**The full-size layer** (where `sharp_px < 2` or M5's `blur_px < 4`): a full-size `RGBA8Unorm_sRGB` target per glass layer, sized in steps of 128 px as the half-size one; the backdrop drawn into it with the main pass's shaders and a map of scale 1 (Task 9's note, "A full-size backdrop": `BACKDROP_SCALE`, `surface_map`, `origin_half`, the packing and `MAX_BACKDROP_SIDE_PX` change together, and the backdrop variants that widen thin lines and average a glyph's four pixels are not used at scale 1), then one separable Gaussian pass pair at sigma `sharp_px` (or M5's) with at most `ceil(3σ)` taps a side, paired into bilinear taps. A surface whose full-size place passes a new bound `MAX_SHARP_SIDE_PX` (proposed 2,048 px) reads the half-size level 0, recorded with a warning kind. The layer goes with the half-size targets (purge, idle, a secret, the drop zeroes it), and its key is the surface's backdrop key with the scale in it.

**Metal** (`metal/glass/`): the target in `targets.rs`, the two passes in `passes.rs` in the glass command buffer, the composite binds both textures (the pipeline layout gains one texture). **The reference** draws the full-size layer with the same taps in `f32` rounded to 8-bit sRGB per pass, and the new composite.

#### Security: the reach and the secret rule

- **The reach, as the hand-off states it, guard included.** `read = grown(visible, B) ∩ bounds`; `reach = grown(read, reach_px(plan))`. With the full-size layer, `reach = max(that, grown(read, ceil(3 · σ_sharp) + 1))`, where `σ_sharp` is `sharp_px`, or M5's sigma where W comes from that layer; for a plan with no blur, `max(reach_px(NONE), ceil(3 · σ_sharp) + 1)`. The shader's guard keeps every read inside the bounds and on its own side of the middle.
- **It fits `glass_reach` as built** (`scene/glass.rs`): the one change is `LENS_BEND * glass_lens_px(g)` → `glass_lens_band_px(g)` (B after the CPU's clamps: at most `MAX_GLASS_BAND_PX` and 0.5 h), and the second grow for the full-size layer. `push_glass`, `Scene::glass_reach`, the draw plan's reach and the damage keep sharing `clipped_glass` and the one function, so they cannot drift. B is much larger than today's bend for Clear (43.5 dp against `2 · lens`), so a secret field further from a clear surface turns it to its fallback; that is the safe side.
- **The secret rule** in core does not change: it asks `Scene::glass_reach` with the model mixed for the surface's size (the walk mixes before it asks). `backdrop_holds_nothing_pushed_after_it` and `kept_backdrop_never_hides_a_moved_secret` must cover the full-size layer too: a surface turned to its fallback zeroes and lets go of both layers in that frame (Task 9's rule).
- **Hostile numbers** (`checked`): a NaN anywhere drops the surface as today; B, L, `line_w`, `glow_w` within `0..=MAX_GLASS_BAND_PX`, then B within `0..=0.5 h`; `blur_px` within `0..=MAX_GLASS_BLUR_PX`; `sharp_px` within `0..=MAX_GLASS_SHARP_PX` (new, 8); q0, q1, q2 within `-4..=4`, s within `0..=4` (`MAX_GLASS_TONE`, new); `a_dark`, `a_light`, `floor` within `0..=1`; the four rim c within `0..=255`; `side_power` within `0..=16`; `line_w` or `glow_w` of 0 draws no term (no division by 0 in the shader: the CPU writes an infinite fall-off as a 0 c).

#### Tests first (each must fail before its code)

| Test | File |
| --- | --- |
| `lens_bend_is_b_band_l_curve` (bend at depth 0, L/2, L is B, B/4, 0) | `src/testing/reference/glass/tests/composite.rs` |
| `lens_never_reads_past_the_middle` (a 24 dp capsule with Clear's B; every read on its own half) | the same |
| `reach_grows_by_bend_not_lens_bend` (`Scene::glass_reach` equals the formula for Regular, Clear and a no-blur plan) | `src/scene/tests/glass.rs` |
| `secret_inside_bend_reach_turns_surface_solid` (a secret B − 1 px outside the visible part under a clip falls back; one at B + reach_px + 1 does not) | `framebind-core/src/tests/glass.rs` |
| `sharp_layer_only_below_two_px` (and M5's `blur_px < 4`: the plan makes the full-size target only for those surfaces) | `src/draw_plan/glass/tests.rs` |
| `sharp_layer_reads_inside_its_reach` | `src/testing/reference/glass/tests/pass.rs` |
| `params_interpolate_between_anchors` (slider 0.375 = mean of 0.25 and 0.5; 83.5 dp = mean of the two rows) | `framebind-look-glass/tests/glass_model.rs` (new) and core's `GlassModel::mix` in `framebind-core/src/tests/glass.rs` |
| `hostile_glass_numbers_clamped` (NaN, infinite, negative B, L, sigma, sharp, q, s, a, rim, floor) | `src/scene/tests/glass.rs` |
| `glass_instance_layout_matches_table`, `shader_layout` (224 bytes, the new offsets, `sequence_offset`) | `src/instances/tests.rs`, `src/shaders/tests.rs` |
| `a_fallback_for_a_secret_leaves_no_blur` extended to the full-size texture | `src/metal/tests/glass_pass.rs` |
| `glass_scenes_match_reference` within 4 levels, after the shader change | `src/metal/tests/glass.rs` |
| `a_steady_frame_allocates_nothing_with_glass` with a Clear surface (the extra target) | `src/metal/tests/heap.rs` |

**Recorded breaks** (each in a scratch copy, each failing at least one test): the reach grown by `2 · L` (the old rule); the guard taken out; the full-size layer made for every surface; its reach left out of `glass_reach`; the anchors mixed in the wrong order (size then slider gives the same result only when linear: the test uses 0.375 and 83.5 dp together); NaN in `q2` kept; S and W mixed in linear (the fit is 3 to 4 times worse); the fallback for a secret keeping the full-size layer.

**The cost.** The heap test above (0 operations a steady frame). `glass_gpu_time` (`framebind-gallery/src/tests/scene_set/glass_time.rs`) on S10 against today's 1,325 µs (least, backdrop drawn again) and 1,231 µs (kept), in the same run, plus S10 with Clear bars for the full-size layer; the target memory of a full-width Clear bar and of a Clear sheet at the Poco's size in the note. The composite's ALU rises (two reads, a pow, two exp); if S10 kept rises more than 10 % over today's kept, say so with the numbers before going on.

**The pictures** (`.superpowers/sdd/scratch/glass-pictures/model3-*.png`): the list under "What the maintainer sees", plus `model3-*clear*` before and after M5 (answer 1).

**Verify** as task 9's steps, and: `cargo test -p framebind-render --test metal_without_glass`; Vulkan unchanged (`cargo test -p framebind-render` with and without `glass` on Linux through `on-box.sh`, its golden lines unchanged: the fallback quad is the same bytes); step 3b `every_frame_stays_within_the_metal_bound`; `scripts/build-apple.sh mac --check` and `catalyst --check`; the gallery installed in `/Applications` for the maintainer to judge.

#### Files

- core: `src/style/glass.rs` (`GlassModel`, `GlassRim`, `GlassShadow`), `src/paint.rs` (the size class, the shadow, the push), `src/tests/glass.rs`.
- render: `src/scene/glass.rs`, `src/glass/mod.rs` (`LENS_BEND` goes), `src/instances/mod.rs` and `tests.rs`, `src/pack/mod.rs` (the new fields), `src/draw_plan/glass/` (the full-size layer, its place and key), `shaders/glass.wgsl`, `src/shaders/glass.rs`, a full-size blur shader `shaders/sharp_blur.wgsl`, `src/metal/glass/{mod,targets,passes,pipelines}.rs`, `src/testing/reference/glass/{composite,pass}.rs` and their tests.
- look-glass: `src/model.rs` (new), `src/tokens.rs`; widgets: `src/material.rs` (`GlassTokens`); gallery: `src/scene_set/glass.rs` (the scenes' fixed numbers from the table), `screenshots/reference/scene-set.txt`.
- Docs: `CHANGELOG.md`, `docs/architecture.md` §14 (`MAX_SHARP_SIDE_PX`, `MAX_GLASS_SHARP_PX`, `MAX_GLASS_TONE`), the render and core references, design 8.7 and 17 (a note: the model replaces the 8.7 values).

#### Order (smallest first; each step compiles and its tests pass)

1. The layout: `GlassInstance`'s table and `shader_layout` at 224 bytes, the shader reading the new fields with the old maths mapped onto them (golden lines unchanged).
2. `scene::Glass`'s fields, `checked`, the reach with B and its guard, and `hostile_glass_numbers_clamped`, `reach_grows_by_bend_not_lens_bend`; core's secret test.
3. The composite's new maths in the reference, then WGSL and MSL; the lens tests; golden lines regenerated and read.
4. The full-size layer in the plan, the reference, then Metal; its reach, its heap and secret tests.
5. Core's `GlassModel`, the walk's size class and shadow; look-glass's tables and `GlassTokens`; `params_interpolate_between_anchors`.
6. The light Regular floor 0.1 fit (below), the pictures, the cost, the verify.

#### What could fail

- **The Metal bound of 4 levels breaks** on the tone (q2 · Y² amplifies a rounding step near Y = 1): compare GPU and reference per stage; GP8 a first (16-bit float targets for that surface), b only with numbers.
- **The layout does not close at 224:** M4 b, 240 bytes, with the three bounds and `sequence_offset` moved and recorded.
- **The cost:** a full-size layer for a full-screen Clear sheet is 14 MB at 1268 x 2756; `MAX_SHARP_SIDE_PX` bounds it, and a surface past it reads the half-size copy.
- **The pictures do not match** in light Regular (the tone fit's worst case) or in Clear's edges: stop and show the maintainer the pictures with the per-region error from `evaluate2.py`, before tuning by hand.

#### The light Regular side line (the coordinator's answer 2)

Before step 5, fit light Regular's rim again with `floor` 0.1 (`fit_rim2.py`, the other modes' shape), keep the fit with the lower error on the rim band while the side line shows in the picture, and keep floor 0 only if the pictures show Apple has no side line in light Regular. Both fits' numbers (line_w, glow_w, side_power, floor, rms) and the pictures go in this task's note.

**Size:** L, about 2,000 changed lines (render 1,100, core 300, look-glass 350, widgets and gallery 250), two review rounds; renderer reviewer `opus` at `xhigh` (the reach and the secret rule move).

## Cost and battery

Estimates; task 12 measures. Sizes on the test phone (1,268 x 2,756 px) and an iPhone at 3x (1,179 x 2,556 px, a 6.1 inch model). Blur 12 dp at 3x is a sigma of 36 px; its reach is about 3 sigma plus the 12 dp lens, 144 px a side (task 1 replaces 3 sigma with the plan's exact reach, `reach_px`).

| Surface | Backdrop draw at half size (written) | Blur passes alone (written) | Composite | GPU time per drawn frame, moving | Memory kept |
| --- | --- | --- | --- | --- | --- |
| A 44 dp floating circle (132 px at 3x) | (132 + 288)^2 / 4 = 44,100 px | about 69,000 px over 4 passes (1.5625 times the half-size area) | about 13,700 px | under 0.05 ms, estimate | about 0.4 MB with ping-pong and levels |
| Top bar and tab bar on the Poco (design 17.3) | 634 x 450 = 0.29 MP | about 0.45 MP | the bars' area | 0.1 to 0.3 ms, estimate (design 17.5) | 2.64 MB |
| A full-screen sheet on the Poco (28 dp tier) | 634 x 1,378 = 0.87 MP | about 1.43 MP over 6 passes (1.64 times the half-size area), the fourth level with the wider offset | the sheet's area | about three times the bars | 8.14 MB |

- **At rest:** nothing. No frame is drawn, and no glass work asks for one (no light that follows the device's motion, no timer).
- **Content scrolling under still bars:** the full cost above on every frame of the scroll.
- **Something changing outside every reach** (a spinner, a caret, a progress bar elsewhere): Metal redraws the frame in full, but the backdrop key matches, so only the composite runs (the "reused" row of the cost); Vulkan with partial redraw does not touch the glass at all.
- **Memory traffic** (design 17.5): 5.85 MB a frame for the bars, 0.70 GB a second at 120 Hz while scrolling; the sheet 18.5 MB a frame. Tile memory and caches change the real traffic.
- **Power saving** draws the opaque fallback (G5 a, open): the glass costs nothing then.
- **The cost model** gains the glass class (task 2): its areas are counted from the plan's sub-rectangles and passes, and its weight comes from `Calibration::Glass` on the Poco (task 12). Until then the `modelled` lines mark glass as unweighted (task 8).
- **Against native.** The system can draw its glass in the render server, once for every layer and with content outside the app (design 17.5); Framebind's pass runs in the app and sees only its own frame. Its advantages: no frame at rest, the reused blur, and on Vulkan no glass work on frames whose damage misses it. A measure that reads "behind" is an open defect until it reads level or ahead, or the maintainer accepts a recorded exception (rule 17).

## Order and parallel work

1. Task 1 first, alone: its answer decides whether the plan goes on as written (GP8).
2. Then tasks 2 and 4 in parallel (4 touches core's `Env`, 2 the renderer); task 3 after 2; task 10's fallback draw after 2 (decided by the review of task 2, 2026-12-15: it moves ahead of task 5, so a backend without the pass draws each glass as its fallback quad before any widget pushes glass).
3. Task 5 after 3, 4 and task 10's fallback draw. Task 5a (content under the bars, 2026-12-17) after look task 5; it waits for no glass task and can land before the pass. Task 5b (the gallery's Glass page) after 5. Task 6 after 1 and 2 (it can run beside 3 to 5).
4. Task 7 after 6; task 8 after 7 and 3; task 9 after 7 and 8.
5. The rest of task 10 and task 11 after 9, in parallel (10 edits the hosts and `Env`, 11 `vulkan/`).
6. Task 12's Apple half after 9 and 5, its Android half after 11; task 13 last.

Lanes E5 and E10 edit the same renderer lists as tasks 2, 7 and 8: the coordinator runs one of the three lanes' list-editing tasks at a time and each re-reads HEAD. The renderer tasks (1, 2, 6 to 9, 11) do not need phase 3 or 4a; only the widgets half of phase 6d does (GP1).

Sizes in all: XL (tasks 1 to 13: five L, six M, two S).

## Decisions for the maintainer

None of these is decided. Each lists its options, the plan's recommendation and the cost.

| # | Decision | Options | Recommendation | Cost |
| --- | --- | --- | --- | --- |
| G6 | How the backdrop is made (design 15.2, open) | a. Redraw the instances under each glass at half size before the main pass. b. Split the main pass and read the drawable back. c. A full-size off-screen frame copied each frame | a | Each instance under glass drawn twice at a quarter of the pixels; this plan rests on a |
| G11 | The blur (design 15.2, open) | a. Dual Kawase at half size and below. b. A separable Gaussian at half size | a; task 1 checks it against the reference's Gaussian and the Metal bound | b costs about 2 x sigma taps per pass (30 or more here) |
| GP1 | Do the renderer tasks wait for phases 3 and 4a, as the design's phase 6 row says? | a. No: tasks 1 to 11 depend on phase 1d only (built); only the widgets half of 6d waits for 3 and 4a. b. Keep the design's order | a: the pass and its tests need no new control | The design's row gets a note |
| GP2 | The shape of the Clear to Tinted value (no API reads Apple's slider) | a. `GlassLevel` in core; `Env::glass_level_override` (the app's, `None` at start) and `Env::glass_level` resolved to the override or the default; a system half added if Apple adds an API. b. The full reduce-motion trio now, with `App::set_glass_level` that no host calls. c. No `Env` value: a look option (`Look::with_glass_level`) | a: the app's choice, the reduce-motion shape, no public method that nothing calls (rule 93) | One core type and two `Env` signals; `LookInput` gains a field |
| GP3 | The tinted end's values | a. Measure the system's glass at the slider's two ends and middle on this Mac, with the maintainer moving the slider (task 12), and use estimates until then. b. Estimates only (the first frosted tints, 0.60 light and 0.70 dark, as the tinted end) | a | Two person-only sessions |
| GP4 | What the level moves | a. The tint's colour and alpha only. b. The tint and the blur (a wider blur at the tinted end), and the saturation | a until task 12's capture shows the system changing more; b moves the level plan and the cost with a setting | b: the level changes the blur's levels and the cost |
| GP5 | `INSTANCE_KINDS` and the feature | a. `Kind::Glass` and its array in every build (the constant one more, a breaking change with a CHANGELOG entry, as E5's and E10's); the feature gates the pass. b. The constant and the kind behind the feature | a: a public constant whose value depends on a feature breaks code that sizes arrays by it | a: one empty array in a Soft-only app |
| G10 | Secrets under glass (design 15.2, open) | a. The fallback where a secret element meets the reach. b. Blur over secrets | a | A fixed array in the paint walk (task 3) |
| G3 | Reduce Transparency (open) | a. The opaque fallback (the tokens today). b. A frostier glass, as WWDC25 describes the system's ("makes Liquid Glass frostier and obscures more of the content behind it") | a, with b's quote as input; task 12's capture shows what the system draws | b keeps the pass running for these users |
| G4 | Increase Contrast (open) | a. The opaque fallback with a 1 dp border at 0.45 alpha. b. A border only, glass kept | a; WWDC25: "predominantly black or white ... with a contrasting border" | |
| G5 | Power saving (open) | a. The opaque fallback. b. Half the blur size, at most 30 updates a second. c. Glass kept | a | Framebind's surfaces may differ from native bars in Low Power Mode |
| G8 and GP6 | A weak GPU | a. A GPU floor at creation plus the run-time budget. b. Glass always. For the floor: a. `MTLGPUFamilyApple6` (A13: the oldest iPhone that runs iOS 26; the iPads with an A12 that run iPadOS 26, the iPad 8, iPad mini 5 and iPad Air 3, are `Apple5` and get solid surfaces) and `Mac2` on an Intel Mac; b. `Apple7` (the design's wording, A14 and M1); c. no floor, the budget alone | a with floor a: Apple draws its own glass on those devices | A floor that is too high leaves glass off where the system draws it |
| GP7 | Android's source of "no blur here" | a. `WindowManager.isCrossWindowBlurEnabled()` and its listener into a new `Env::backdrop_blur_available`, read by the look. b. Vulkan device checks and the budget only | a: Android documents it for GPU limits, battery saving and minimal post processing | A Kotlin host change and one `Env` signal; a public name (rule 12). **Decided 2026-12-26: not sent.** Our glass does not follow Android's system blur setting. Phone makers switch it off on phones that can draw our glass, which does not use the system's blur at all; the battery saver already gives solid surfaces (`Env::power_saving`), and the framework has its own GPU floor and time budget. So b holds, and `Env::backdrop_blur_available` stays for a host that needs it |
| GP8 | If the blur cannot hold the Metal bound of 4 (task 1's stop rule) | a. Change the reference or the GPU's work until it holds (for example 16-bit float targets, double the memory). b. A separate, recorded bound for glass pixels. c. Stop the pass | a first; b only with the numbers in front of the maintainer | a: up to twice the target memory |
| GP9 | The colour space of the tint mix | a. Linear, as every blend of the renderer, with task 12 re-tuning the tint alphas. b. sRGB-encoded, as the CSS mock-up the values came from | a: one blending rule in the renderer | The 8.7 tints move after calibration |
| GP10 | The iPhone measure | a. Firebase Test Lab's SE 3 on iOS 26.3 (the only iOS 26 model; none on 27), recorded as differing from L32. b. Wait for an iPhone on iOS 27 | a, with the difference written in the results | Test Lab gives no GPU or energy numbers on iOS |
| GP11 | After the budget trips | a. Fallback for the rest of the session. b. Try again after `GLASS_RETRY_NS` (for example 60 s) | a: no flicker between looks; a thermally limited phone stays solid | b brings glass back after a short spike |
| GP12 | The energy arm on the Pixel | a. A glass arm in `:lab-energy` (a Gradle module change, rule 4). b. No energy arm; GPU time and frame time only | a: the efficiency pillar counts battery | One probe change and its script test |
| GP13 | Where the backdrop map travels (task 7; lane E10 reads two of the push block's three reserved words) | a. A second, backdrop-only block at a new slot (Metal `setVertexBytes` and `setFragmentBytes`; Vulkan a 16-byte push range of the backdrop pipelines' own layout). b. The push block grows from 32 to 48 bytes for every pipeline (Vulkan guarantees 128), with the main pass pushing zeros. c. The map in each backdrop instance (the instances are copied per sub-rectangle) | b: one carrier, room for E10's words and the map, and no second binding model | b changes `PUSH_CONSTANT_BYTES`, `PushBlock` and every pipeline layout once; the main pass's image is unchanged |
| GP14 | Where `Kind::Glass` sits in the draw order (lane E10's Q7 order is shadow, gradient, quad, picture, line, arc, glyph, colour glyph) | a. Right after shadow: a glass surface is a background its content sits on, and its own shadow draws under it. b. After gradient: a gradient background in the same layer then draws under the glass and outside its backdrop | a | A change to `Kind`'s order, breaking as E5's and E10's are, in the same CHANGELOG entry style |
| G12 | Text on clear glass (design 15.2, open) | as the design | as the design (a) | With a, the adaptive content colour and the edge effect join this plan as a follow-up task (M) |

### Decided by the maintainer (2026-12-14)

- **GP2 a.** Glass starts at Apple's default level, and an app can offer its own Clear, Default and Tinted choice (`Env::glass_level_override`); a system half joins it if Apple adds an API. The research found none in Xcode-beta 27.0's SDKs.
- **G3 b, not the plan's a.** Reduce Transparency draws a frostier glass, as WWDC25 describes the system's ("makes Liquid Glass frostier and obscures more of the content behind it"), not the opaque fallback. The pass keeps running for these users. Its values (a larger blur, a heavier tint) are estimates until task 12's capture of the system's glass with Reduce Transparency on; Apple's iPhone guide says the Liquid Glass slider cannot be changed while Reduce Transparency is on, so the level does not move this glass. Tasks 3, 5 and 8 take it: the look resolves a frosted style instead of the fallback, and task 8 draws a Reduce Transparency frame of glass, not of the fallback.
- **Three glass materials, Apple's regular as the default (the maintainer, 2026-12-17,** shown a picture of three glass kinds: "All three, Apple's as default"; then "drop Frosted"**).** One pass draws all three from `GlassStyle`'s values, with no new field:
  - `Regular` (the default): design 8.7's values, Apple's standard glass.
  - `Clear`: little blur, a light tint, the full lens; the most see-through.
  - `Blur`: the blur and the tint, no lens, no highlight band.
  There is no frosted material and no grain. An app picks a material for the look and can override one surface; `GlassLevel` (Clear to Tinted) still moves the tint of each. The gallery's Glass page (task 5b) gets a switch between the three and a transparency slider. The design's `MaterialStyle::Frosted` (no lens) is this list's `Blur`: task 3 renames it. Reduce Transparency's near-opaque fallback (G3 b) is not a material and stays. Carried by tasks 3 (the values and names), 5 (the look's tokens, the switch) and 8 (one scene per material).
- **The technical choices as the plan recommends:** G6 a, G11 a, GP1 a, GP3 a, GP4 a, GP5 a, G10 a, G4 a, G5 a, G8 and GP6 a with floor a, GP8 a, GP9 a, GP10 a, GP11 a, GP13 b, GP14 a, G12 a.
- **Rule 4 asks, allowed when their task comes:** GP12 a (the glass arm in `:lab-energy`) and GP7 a (`isCrossWindowBlurEnabled` into `Env::backdrop_blur_available`, a Kotlin host change; withdrawn 2026-12-26).

### Decided by review (2026-12-15)

Decided by the reviews of tasks 2 and 6, not by the maintainer:

- **The damage grows by each surface's own pixels**, not the layer's reach or bounds: a frame's damage that meets a surface's reach grows by the pixels that surface draws (`GlassPlan::grow_damage`). Growing to the layer would redraw the tab bar for a change under the top bar, and the two bars' bounding box passes `MAX_DAMAGE_PERCENT` on a phone. Design 17.4, task 6's and task 11's text say so.
- **A surface joins a glass layer by its own reach**: when nothing drawn between the layer's first surface and it, but the shadows of its own scene layer, meets its own reach (design 17.2 step 1 says so). Two surfaces in one scene batch split there when the later one's reach meets the earlier one's bounds.
- **The own-shadow rule**: when a glass surface starts a new scene layer and nothing of a later kind in the current layer meets that layer's last shadow, the new layer starts at that shadow, so a surface's own shadow is never in its backdrop. Its limits (recorded in `Scene`'s doc and Task 6's note): the rule reads only the last shadow and what covers it, so an unrelated uncovered shadow pushed just before a surface with no shadow moves too (a card's shadow sliver whose card the clip dropped); and every shadow of a glass layer's first scene layer is out of every backdrop of that layer (S1, S2, G1, G2 keep S2 out of G1's backdrop).
- **Task 10's fallback draw moves ahead of task 5**, so a backend without the pass draws each glass as its fallback quad before any widget pushes glass (tasks 3, 5 and 10, "Order and parallel work").

## Open points

1. **The tinted end's numbers are unmeasured** (GP3). Until task 12, `tint_tinted` is an estimate and says so in its comment.
2. **The Mac support page names app icons.** Apple's Mac page says the Liquid Glass slider adjusts "the appearance of app icons"; the iPhone page says it sets the tint of Liquid Glass. Whether the Mac slider changes window glass (toolbars, sidebars, menus) is checked by eye in task 12's capture.
3. **Native chrome and Framebind's glass can differ.** The system's bars follow the user's slider; Framebind's glass follows the app's value. Until an API exists, an app that wants the two to match offers its own control. Recorded, not solved.
4. **The adaptive shadow** (WWDC25: stronger over text, lighter over a plain light background) is not drawn; one shadow as today.
5. **Tinted (prominent) glass buttons** stay a solid accent fill; the mapped tones are not in this plan.
6. **The highlight's shape on macOS 27.3.** The held values show menus and alerts with a 1 pt white line at the top and the bottom and none on the sides, where 8.7's highlight is a 135 degree gradient; task 12's capture of a `glassEffect` capsule decides which the glass uses.
7. **The inactive Mac window's notification** on Mac Catalyst is to verify (task 10, step 1).
8. **iOS 26 device floor** (GP6): that the oldest iPhone running iOS 26 has an A13 was from memory. Checked by the review of task 10 on 2026-12-25 against Apple's feature set tables (A12 `Apple5`, A13 `Apple6`): true of iPhones. iPadOS 26 also runs on A12 iPads (iPad 8, iPad mini 5, iPad Air 3), which fall below the floor. Whether Apple reduces its own glass there is not known.
9. **The design's text** (17.2, 17.3) re-blurs on every drawn frame and puts the blur in the drawable's command buffer; this plan adds the backdrop key and a separate command buffer. Task 13 notes both in the design.

## Execution notes

### Task 1 (2026-12-14)

**What was built.** The dual Kawase blur, its CPU reference and its Metal passes, all test-only (no instance kind, scene or draw uses it):

- `crates/framebind-render/src/glass/levels.rs`: the level plan. `LevelPlan` (private `levels` and `offset_halves`, read through `levels()`, `offset_halves()`, `offset_texels()`), `LevelPlan::NONE`, `LevelPlan::every()` (the plans `level_plan` chooses from), `LevelPlan::sigma_half_px()` and `passes()`; `level_plan(sigma_half_px)`, `support_px(plan)` (the blur's own support), `reach_px(plan)` (the support plus `HALF_TEXEL_FOOTPRINT_PX` and `COMPOSITE_READ_PX`: what the layer rule, the secret rule and the backdrop key use), `level_size(half, level)`; the taps `DOWN_TAPS` (centre 4/8, four diagonals 1/8) and `UP_TAPS` (four axis taps at twice the offset 1/12, four diagonals at the offset 2/12) and `Pass` (the source centre of an output pixel: twice its position going down, half going up). Constants: `MAX_BLUR_LEVELS` 4, `MIN_OFFSET_HALVES` 2, `MAX_SHALLOW_OFFSET_HALVES` 4 (plans of 2 and 3 levels), `MAX_OFFSET_HALVES` 8 (plans of 4 levels), `MIN_BLUR_SIGMA_HALF_PX` 1.0.
- `src/testing/reference/glass/mod.rs`: the reference blur, `blur(&Image, LevelPlan) -> Image` and `blur_texels(Texels, LevelPlan, Rounding)`. Each tap is a bilinear read in `f32` of linear (decoded) texels at a position computed from the output pixel's centre, clamped half a texel inside the level (what a clamp-to-edge sampler reads); `Rounding::EachLevel` writes each pass's level as an `RGBA8Unorm_sRGB` target stores it and reads those bytes back.
- `shaders/blur_common.wgsl`, `blur_down.wgsl`, `blur_up.wgsl`: one triangle over the target; the sample positions come from `@builtin(position)` in source texels (so no y flip and no dependence on the clip space), are clamped half a texel inside a `region`, and are divided by the source size for the sampler. A 32-byte `var<immediate>` block: source size, offset, a reserved word, region.
- `src/metal/glass.rs`: `Blur` (the two pipelines, blending off, MSL compiled with the renderer's strict maths), `BlurTargets` (a half-size source, the levels below it, a half-size output, all private `RGBA8Unorm_sRGB`), `Blur::encode` (one render pass per level, load action "don't care", the up passes written back in place; a plan of one level is a blit copy). It samples with the renderer's own `Pipelines::linear()` sampler.

**The plan per sigma** (sigma at half size; support in surface px; the plan's sigma and support printed from `LevelPlan::sigma_half_px` and `support_px`):

| Tier | Sigma asked | Plan (levels, offset halves) | Plan's sigma | Support |
| --- | --- | --- | --- | --- |
| 12 dp at 2x | 12 | 4, 2 | 11.98 | 98 |
| 12 dp at 3x | 18 | 4, 3 | 17.15 | 126 |
| 22 dp at 2x | 22 | 4, 4 | 22.61 | 168 |
| 22 dp at 3x | 33 | 4, 6 | 33.52 | 238 |
| 28 dp at 2x | 28 | 4, 5 | 28.00 | 196 |
| 28 dp at 3x | 42 | 4, 8 | 44.51 | 308 |

`plan_matches_gaussian_sigma` holds each to the 10% tolerance the plan proposed (largest: 28 dp at 3x, 6.0% over). The 10% holds at these tier sigmas only: between two plans the nearest plan is off by up to about 19.7% (fix round 1). Every tier takes 4 levels, not the 3 the plan's table guessed for 12 dp: 3 levels reach 12 dp only with offsets of 4 to 7 half texels, and a scratch measure of the response's shape against a Gaussian of the same sigma (L1 distance of the normalised x-profile) gave 0.08 for (4, 2) against 0.13 for (3, 4) and 0.21 for (3, 7); an offset of one half texel gave 0.34 to 0.39 and a response that moved by up to 7% of its sigma with the pixel's place on the deepest grid, hence `MIN_OFFSET_HALVES` 2. One offset serves every pass: the "widened last offset" of the 28 dp tier is not needed.

**Departures from the plan, and why.**

1. **Where `src/glass/` is mounted.** `lib.rs` is open in lane E5, so `src/glass/mod.rs` is mounted from `testing/reference/glass/mod.rs` with `#[path = "../../../glass/mod.rs"] pub(crate) mod plan;` (its path is `crate::testing::reference::glass::plan`). Task 2 moves the mount to `lib.rs` behind the `glass` feature. Each new module is gated with an inner `#![cfg(test)]` in its own file (`src/glass/mod.rs`, `testing/reference/glass/mod.rs`, `metal/glass.rs`), so each shared file gained exactly one `mod` line: `testing/reference/mod.rs` (`pub(crate) mod glass;`), `metal/mod.rs` and `metal/tests/mod.rs` (`mod glass;`).
2. **The reference is a folder** (`testing/reference/glass/mod.rs` and `glass/tests.rs`, rule 84), not `glass.rs` with `tests/glass.rs`, so `testing/reference/tests/mod.rs` is untouched.
3. **`blur` is `pub(crate)`**, not `pub`: `LevelPlan` is crate-private, and no public-API list changes.
4. **A third shader file, `blur_common.wgsl`**, holds what both passes share (the block, the bindings, the vertex stage, the clamped tap), which two separate files would copy (rule 20). It is the blur shaders' prelude in place of `common.wgsl`: they draw no instance, and two `var<immediate>` blocks in one module are avoided.
5. **The shader list is in `build.rs` alone** (`BLUR_SHADERS`), compiled to SPIR-V and, on Apple targets, to MSL. `shaders/msl.rs` is unchanged: `metal/tests/msl.rs` (open in lane E5) includes it, and a new constant there would be unused in that test and fail clippy. `write_msl`'s per-shader body moved to `write_one_msl`, which both lists call.
6. **Bindings.** The source texture is `@binding(0)` and the sampler `@binding(2)`: the bindings `shaders/slots.rs` already maps to Metal's texture slot 0 and sampler slot 1 (`slots.rs` is not this task's file). Task 7 or 9 can give the blur names of its own.
7. **One duplicated helper.** `metal/glass.rs`'s `function` repeats the four lines of `pipelines.rs`'s private `entry_point`; `pipelines.rs` is open in lane E5. Merge them when that lane lands (rule 20). The sampler is not duplicated.
8. **An infinite sigma is no blur**, as a NaN or negative one is (the plan says "non-finite"); a finite sigma past the deepest plan gets that plan.
9. **`support_px`** is the distance from an output pixel's centre to the farthest half-size pixel centre with a weight that is not zero, along either axis, doubled to surface px; a half-size pixel's own extent (one surface px each side) is not in it. Task 6 adds that if the reach needs it. It is summed from each pass's reach, which `support_holds_the_impulse_response` checks exactly against the unrounded reference's impulse response for every plan of `LevelPlan::every()` and every phase of the deepest grid on both axes.
10. **The up taps** sit on whole half texels too: the four axis taps at twice the offset and the four diagonals at the offset, with the offset at least one texel (`MIN_OFFSET_HALVES`), so every up tap keeps the quarter-texel phase of its output pixel's centre and its weights stay 1/4 and 3/4.
11. **Fixtures.** Odd, non-square sizes (317 x 229 checker of 2 px, 263 x 301 grid of 1 px lines every 5 and 7 px, 341 x 187 photo-like ramps with a ripple and hard diagonal edges, no mirror or transpose symmetry), at the six tier plans and at two shallower plans (sigma 3: levels 2, offset 2; sigma 8: levels 3, offset 3).
12. **Not tested here:** the shaders' `region` clamp runs only with the whole texture as the region, where it reads what a clamp-to-edge sampler reads, so no test can fail on it; packed sub-rectangles (task 6) are what exercise it. **Not done here:** a `docs/architecture.md` §14 row for `MAX_BLUR_LEVELS` and the offset bounds (guideline 36): that file is not this task's, and only the tests read the constants. Step 4a's function limits run on non-test code and so do not reach this task's code, which is all `#[cfg(test)]`.

**Failing first.** The tests were written first and failed to build (`CARGO_INCREMENTAL=0 cargo test -p framebind-render --lib glass`), every error line as printed:

```
error[E0432]: unresolved imports `super::super::glass::Blur`, `super::super::glass::BlurTargets`
error[E0432]: unresolved import `crate::testing::reference::glass::blur`
error[E0432]: unresolved imports `crate::testing::reference::glass::plan::LevelPlan`, `crate::testing::reference::glass::plan::level_plan`
error[E0432]: unresolved imports `super::super::levels::DOWN_TAPS`, `super::super::levels::LevelPlan`, `super::super::levels::MAX_BLUR_LEVELS`, `super::super::levels::Pass`, `super::super::levels::UP_TAPS`, `super::super::levels::level_plan`, `super::super::levels::support_px`
error[E0432]: unresolved imports `crate::testing::reference::glass::Rounding`, `crate::testing::reference::glass::Texels`, `crate::testing::reference::glass::blur_texels`
error[E0432]: unresolved imports `super::plan::LevelPlan`, `super::plan::level_plan`
error[E0432]: unresolved imports `super::Rounding`, `super::Texels`, `super::blur`, `super::blur_texels`
error[E0689]: can't call method `abs_diff` on ambiguous numeric type `{integer}`
error[E0689]: can't call method `abs_diff` on ambiguous numeric type `{integer}`
error: could not compile `framebind-render` (lib test) due to 9 previous errors
```

(The two E0689 lines are in `reach_of` of the level tests: with `Texels` missing, the integer type of its coordinates was not known.)

**Recorded breaks** (each in this task's own code, undone at once):

- **Per-level rounding removed from the reference** (`round_to_target` never called): `levels_round_like_the_target` fails, `assertion left != right failed: LevelPlan { levels: 4, offset_halves: 2 }: rounding each level changed nothing`. `blur_matches_reference_on_fixtures` does **not** fail: without the rounding every pixel stays within 2 levels (checker and grid at most 1, photo at most 2). The plan's "Fails first" line expected it to fail on a pixel over 4; measured, the passes' rounding is about half a level and the blur averages it, so the guard of the rounding is `levels_round_like_the_target`.
- **Offsets not whole half texels** (`offset_texels` as `offset_halves * 0.4`): `offsets_are_whole_half_texels` fails, `assertion left == right failed: LevelPlan { levels: 2, offset_halves: 2 }: 0.8` (left 0.6, right 0.0); `plan_matches_gaussian_sigma` fails too, `sigma 12: LevelPlan { levels: 4, offset_halves: 3 } spreads 14.04, 17.0% off`.
- **`support_px` one pixel short** (one half-size px, 2 surface px, less): `support_holds_the_impulse_response` fails, `LevelPlan { levels: 2, offset_halves: 2 } phase 0: reach 7`; `nan_sigma_is_no_blur` fails as well (the support of no blur reads -2).
- **A tap weight that only the reference reads** (`Pass::Down`'s weight sum 9 in place of 8; `blur_down.wgsl` keeps its `/ 8.0`): `blur_matches_reference_on_fixtures` fails, `pixels differ by more than 4 levels:` with every pixel of every fixture above the bound (`metal glass | checker | levels=4 offset_halves=2 | px=72593 d1=72593 d2=72593 above=72593 largest=75`); `blur_of_a_flat_image_is_flat` fails, `assertion left == right failed: [200, 100, 50, 255] at sigma 2`; `blur_keeps_mean_within_one_level` fails, `LevelPlan { levels: 2, offset_halves: 2 } channel 0: 54.01450484478795 levels from 60.925956407549684`.
- **The plan's order broken** (`MAX_SHALLOW_OFFSET_HALVES` 8, so a 2-level plan with a wide offset comes after a 3-level one): `plan_grows_with_sigma` fails, `sigma 6: LevelPlan { levels: 2, offset_halves: 5 } after LevelPlan { levels: 3, offset_halves: 2 }`.

**The bound (GP8) holds.** No pixel is over 4 levels; the stop rule does not apply. Measured on this Mac, `blur_matches_reference_on_fixtures`, in `metal_spread_by_scene`'s format (`px` pixels, `d1` and `d2` pixels at least 1 and 2 levels off, `above` over 4, `largest` the largest channel difference):

```
metal glass | checker | levels=4 offset_halves=2 | px=72593 d1=137 d2=0 above=0 largest=1
metal glass | checker | levels=4 offset_halves=3 | px=72593 d1=318 d2=0 above=0 largest=1
metal glass | checker | levels=4 offset_halves=4 | px=72593 d1=318 d2=0 above=0 largest=1
metal glass | checker | levels=4 offset_halves=6 | px=72593 d1=1739 d2=0 above=0 largest=1
metal glass | checker | levels=4 offset_halves=5 | px=72593 d1=1382 d2=0 above=0 largest=1
metal glass | checker | levels=4 offset_halves=8 | px=72593 d1=3486 d2=0 above=0 largest=1
metal glass | checker | levels=2 offset_halves=2 | px=72593 d1=35767 d2=0 above=0 largest=1
metal glass | checker | levels=3 offset_halves=3 | px=72593 d1=122 d2=0 above=0 largest=1
metal glass | grid | levels=4 offset_halves=2 | px=79163 d1=5580 d2=0 above=0 largest=1
metal glass | grid | levels=4 offset_halves=3 | px=79163 d1=11841 d2=0 above=0 largest=1
metal glass | grid | levels=4 offset_halves=4 | px=79163 d1=14757 d2=0 above=0 largest=1
metal glass | grid | levels=4 offset_halves=6 | px=79163 d1=12860 d2=0 above=0 largest=1
metal glass | grid | levels=4 offset_halves=5 | px=79163 d1=13641 d2=0 above=0 largest=1
metal glass | grid | levels=4 offset_halves=8 | px=79163 d1=12434 d2=0 above=0 largest=1
metal glass | grid | levels=2 offset_halves=2 | px=79163 d1=4433 d2=0 above=0 largest=1
metal glass | grid | levels=3 offset_halves=3 | px=79163 d1=6682 d2=0 above=0 largest=1
metal glass | photo | levels=4 offset_halves=2 | px=63767 d1=24700 d2=482 above=0 largest=2
metal glass | photo | levels=4 offset_halves=3 | px=63767 d1=21706 d2=129 above=0 largest=2
metal glass | photo | levels=4 offset_halves=4 | px=63767 d1=22579 d2=464 above=0 largest=2
metal glass | photo | levels=4 offset_halves=6 | px=63767 d1=20132 d2=190 above=0 largest=2
metal glass | photo | levels=4 offset_halves=5 | px=63767 d1=17903 d2=32 above=0 largest=2
metal glass | photo | levels=4 offset_halves=8 | px=63767 d1=18319 d2=49 above=0 largest=2
metal glass | photo | levels=2 offset_halves=2 | px=63767 d1=13662 d2=1 above=0 largest=2
metal glass | photo | levels=3 offset_halves=3 | px=63767 d1=17224 d2=1 above=0 largest=2
```

The largest difference per fixture is 1 (checker), 1 (grid) and 2 (photo), at every plan. The checker at 2 levels shows half its pixels 1 level off: its one inner level is nearly flat, so one rounding the GPU takes differently from the reference's table moves every pixel at once. The sampler reads normalised coordinates (`position / size`), so a size that is not a power of two goes through a division on both sides; at these sizes it moved no pixel past 2 levels.

#### Fix round 1 (2026-12-14)

The review's findings, each fixed in this round. Every command ran through `.superpowers/sdd/one-at-a-time.sh`.

**The new tests failed first** (`cargo test -p framebind-render --lib glass`, every error line as printed):

```
error[E0432]: unresolved import `crate::testing::reference::glass::first_level`
error[E0432]: unresolved import `super::super::levels::reach_px`
error[E0432]: unresolved imports `crate::testing::reference::glass::composite_read`, `crate::testing::reference::glass::half_size_read`
error[E0599]: no method named `level` found for reference `&BlurTargets` in the current scope
error[E0369]: binary operation `==` cannot be applied to type `std::result::Result<(), backend::RenderError>`
error: could not compile `framebind-render` (lib test) due to 5 previous errors
```

(The E0369 line was the negative test's own mistake, `RenderError` has no `PartialEq`; it compares with `matches!` now.) `blur_starts_at_the_min_sigma`, `plan_sigma_stays_near_between_plans`, `worst_sigma_between_plans_within_twenty_percent`, `targets_refuse_unusable_sides` and the one-level check guard code that existed already, so each has a recorded break below instead.

**Important.**

1. **`reach_px`** (`src/glass/levels.rs`): `HALF_TEXEL_FOOTPRINT_PX` (1.0, a half-size texel holds what lies within one surface px of its centre) + `support_px` + `COMPOSITE_READ_PX` (2.0, the composite's bilinear read reaches up to one half-size texel). For (4, 2) it is 101 surface px (support 98). `reach_covers_half_read_blur_and_composite` draws one surface pixel of 1, reads it at half size (`half_size_read` in the reference: each half-size texel the mean of the surface texels it covers, a model of the footprint, not of how the backdrop pass draws), blurs it with no rounding and reads it back at surface size (`composite_read`: the bilinear read at each surface pixel's centre mapped to half size). Over every phase of the deepest level's grid (2 to 16 surface px), no pixel at `reach_px` or past it is not zero, and one pixel inside it is (`farthest == reach - 1`). It runs for no blur, every plan of 2 and 3 levels and the 4-level plans with offsets 2 and 3: the deeper ones take tens of seconds in a debug build, the margins do not depend on the plan, and `support_holds_the_impulse_response` covers the blur's own reach for every plan. Break: `COMPOSITE_READ_PX` 1.0 fails it, `LevelPlan { levels: 1, offset_halves: 0 } phase 0: a pixel 2 px away`. The plan now names `reach_px` in task 1's interface, in task 2's layer rule (bounds grown by `reach_px` plus `lens_px`), in task 3's secret rule (that reach, so a secret field inside it but outside the bounds falls back), in task 6 (every reach is task 2's) and in Review Focus 2.
2. **The one-level Metal path runs**: `SIGMAS_HALF_PX` holds 0.5 (no blur), and the read-back output must equal the fixture byte for byte. Break: `encode` returns `Ok(())` for one level without the copy: `blur_matches_reference_on_fixtures` fails, `checker: no blur does not copy the source`.
3. **The verify record** is below.

**Minor.**

1. `level_plan`'s doc and this note say the 10% holds at the tier sigmas only. Between plans the error reaches about 19.7%, just past the geometric middle of two plans (near 3.1, 7.0 and 14.3); below the lightest plan's sigma (2.61) it is larger, up to 2.61 times at `MIN_BLUR_SIGMA_HALF_PX`. `plan_sigma_stays_near_between_plans` sweeps the plan's own sigma from the lightest plan to the heaviest in steps of 0.01 (worst over 0.19 and at most 0.20); `worst_sigma_between_plans_within_twenty_percent` measures the reference's response at the worst point (over 10%, at most 20%). Break: `MAX_SHALLOW_OFFSET_HALVES` 3 (a wider gap between the 2- and 3-level plans) fails both, `0.24789238` and `sigma 4.681303: LevelPlan { levels: 3, offset_halves: 2 } spreads 5.85, 24.9% off`.
2. `blur_starts_at_the_min_sigma`: `level_plan(0.99)` is no blur and `level_plan(1.0)` is not. Break: `<=` in place of `<` in `level_plan`'s test: `assertion left != right failed`.
3. `Pass::weight_sum` is the sum of `taps()`' weights (rule 20). The divisor's break of the first round (the reference's down divisor 9, the shader's 8) still applies: the Metal test, the flat test and the mean test fail.
4. `MAX_BLUR_CHANNEL_DELTA` = 2 in `metal/tests/glass.rs`, asserted beside the unchanged `MAX_METAL_CHANNEL_DELTA`, with the reason in its doc (the measured largest is 1, 1 and 2; a tap in the wrong place can stay under 4). The reviewer's break, every Metal pass's offset half a texel wider (`plan.offset_texels() + 0.5` in `Blur::encode`), fails on every plan that blurs, on at least one fixture (the photo on all of them: largest 6 to 35; the checker's (4, 2) and (4, 3) stay at 2 and fail on the grid and the photo). Of the 24 lines of blurring plans, 17 are over the scene bound of 4 and 22 over the blur's bound of 2; the test's first assertion, the scene bound, reports it: `pixels differ by more than 4 levels:`.
5. `first_level_matches_reference_within_one` reads level 1 back after the down pass of a 2-level plan (`BlurTargets::level(1)`; the up pass writes level 0 and leaves level 1) and compares it with the reference's `first_level` (the down pass, rounded): at most 1 level on each fixture. Rechecked against the rounding break (the reference's per-level rounding removed): it still passes, and so does `blur_matches_reference_on_fixtures` (largest 2): comparing a level as bytes rounds it, so no GPU test can see the reference's inner rounding within 2 levels, and `levels_round_like_the_target` stays its guard (it fails, `rounding each level changed nothing`). The level-1 test guards how the GPU stores a level: break, the levels as `RGBA8Unorm` in place of `RGBA8Unorm_sRGB`: it fails, `checker: level 1 differs by 55 levels on 18285 pixels`, and the fixture test fails on the scene bound.
6. `targets_refuse_unusable_sides`: sides of 0 and of 16,385 on either axis are `Device(METAL_ALLOCATION_FAILED)`, and 1 x 1 is made. Break: the check removed: the test process aborts, `signal: 6, SIGABRT: process abort signal` (Metal refuses a texture of side 0 by aborting).
7. `painted` is defined once, in `src/test_support.rs`, and both test files use it.
8. `blur_matches_reference_on_checker` is `blur_matches_reference_on_fixtures`, in the code and in this plan.
9. `build.rs`'s `msl_options` doc names the blur shaders and their bindings.
10. Task 2's text says it merges `metal/glass.rs`'s `function` with `pipelines.rs`'s `entry_point` once lane E5 has landed.
11. Task 2's text says it mounts `src/glass/` from `lib.rs` and adds the §14 rows for `MAX_BLUR_LEVELS`, the offset bounds, `MIN_BLUR_SIGMA_HALF_PX` and the reach margins when the code leaves `cfg(test)`.

Also changed: `BlurTargets::output()` is gone (the tests read `BlurTargets::level(0)`), and the Metal test is split into `compare_fixture` and `with_metal_blur`.

**Verify record** (after the fixes, as printed; each through the lock):

- `rustfmt --edition 2024 --check` on this task's files (`src/glass/`, `metal/glass.rs`, `metal/tests/glass.rs`, `testing/reference/glass/`, `test_support.rs`, `build.rs`): exit 0.
- `CARGO_INCREMENTAL=0 cargo test -p framebind-render`: `test result: ok. 1141 passed; 0 failed; 5 ignored`, then `ok. 7 passed`, `ok. 23 passed`, `ok. 2 passed`, `ok. 1 passed`. Lane E5's two picture tests that failed in the first round's run (`pack::opaque::tests::a_picture_batch_takes_no_number`, `testing::reference::tests::opaque::pictures_shift_no_paint_order_number`) are that lane's; they passed in this run.
- Step 3a, `cargo test -p framebind-render --release a_steady_frame_allocates_nothing`: `test result: ok. 1 passed`.
- Step 3b, `cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 457 filtered out; finished in 20.90s`.
- `cargo clippy -p framebind-render --all-targets -- -D warnings`: exit 0 (its re-run after the last change first stopped on `error: couldn't create a temp dir: No such file or directory`, a shared `target/` collision; run again, exit 0).
- The two Apple clippy lines (`aarch64-apple-ios-macabi`, `aarch64-apple-ios`) on `framebind-render`: exit 0 both.
- The NDK clippy line on `framebind-render`: first `error: function first_level is never used` (only the Metal test reads it); `first_level` is now `#[cfg(target_vendor = "apple")]`, and the line is exit 0. The gate changes nothing on Apple targets, where the Apple lines ran before it.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-render --no-deps`: exit 0.
- `scripts/check-size.sh`: exit 0 (2 files over 3,000 lines and 6 source files over 1,500, all older).
- `cargo test -p framebind-render --lib glass`: `test result: ok. 15 passed`; the Metal lines are the first round's, plus `levels=1 offset_halves=0 ... d1=0 d2=0 above=0 largest=0` on each fixture.

**Re-review of fix round 1 (Sonnet, 2026-12-14): Ready.** The coordinator applied its minor notes: the plan's file table, cost estimate and `levels.rs` interface name `reach_px` and its two margins; `MAX_BLUR_CHANNEL_DELTA`'s doc says it is calibrated on this Mac's GPU with no headroom. Open for task 6: `half_size_read` models the footprint, so task 6 confirms that the real half-size draw reads only the 2 x 2 surface texels it covers, or widens `HALF_TEXEL_FOOTPRINT_PX`.

### Task 2 (2026-12-14)

Built in a snapshot of HEAD (54f23a2f) with lane E5's pending images work, so it lands after E5's commit. Not reviewed, not committed.

**Final names and values** (step 1; no source gave the values marked "chosen"):

- `scene::Glass` (field bag, `Clone`, `Copy`, `Debug`, `PartialEq`, no `Default`, as `Quad`): `bounds`, `radii`, `tint`, `fallback`, `border_width`, `border`, `blur_px`, `lens_px`, `saturation`, `lift: GlassLift { contrast, brightness }`, `highlight: [GlassStop { position, alpha }; 4]`, `specular: GlassBand { width_px, alpha }`, `glow: GlassBand`, `fallback_only: bool`. In `src/scene/glass.rs`.
- `Kind::Glass` at index 1, right after `Kind::Shadow` (GP14 a); `INSTANCE_KINDS` 7 (GP5 a); `pack::ARRAYS` 8.
- `instances::GlassInstance`, 192 bytes: `bounds`, `radii`, `tint`, `fallback`, `border`, `clip`, `highlight_at`, `highlight_alpha`, `backdrop` (crate-private, byte 128, all 0), `bands` (specular width and alpha, glow width and alpha), `filter` (saturation, contrast, brightness, lens), `border_width`, `sequence` (byte 180), `flags` (byte 184, bit 0 fallback only). `GLASS_LAYOUT` in `src/pipelines.rs`: 11 vectors and `border_width`, 12 attributes, within Vulkan's guaranteed 16.
- `Scene::push_glass`, `Scene::glass_instances`, `testing::InstanceData::glass`.
- Limits, public, in `scene/glass.rs` (chosen): `MAX_GLASS_SATURATION` 4 and `MAX_GLASS_LIFT` 2 (the plan's proposals), `MAX_GLASS_BAND_PX` 256 (lens, border, specular and glow widths; the plan named no lens bound, and an infinite lens made the reach infinite), `MAX_GLASS_BLUR_PX` 256 (past the deepest plan's sigma, 89 px at full size, so an infinite blur draws the deepest plan, not task 1's "no blur").
- `cost::GlassCost` (`#[non_exhaustive]`, `const fn new`): `surfaces`, `backdrop_instances`, `backdrop_area_px`, `blur_area_px`, `composite_area_px`, `reused`; `FrameCost::glass`. In `src/cost/glass.rs`. The report line ends with `glass_surfaces= glass_backdrop_instances= glass_backdrop_area_px= glass_blur_area_px= glass_composite_area_px= glass_reused=`. `scripts/compare.sh` reads the line by key (`gpu_ns=`), so nothing else reads it by position.
- The feature: `framebind-render` `[features] glass = []`; `framebind-core` `glass = ["framebind-render/glass"]`; `framebind-look-glass` depends on core with `features = ["glass"]`. In `cargo test -p framebind-gallery` (and step 3b) the feature is off: only the gallery apps and `-p framebind-look-glass` turn it on.

**What was built.**

- The layer rule (`Scene::place_glass`): dropped by bounds inside the clip (zero area, outside the clip, non-finite bounds or radii, any NaN); a new layer when any kind after glass in the order is in the current layer, whether or not it overlaps; the kind's extent recorded as the visible part (bounds inside the clip) grown by `reach_px(level_plan(blur_px / 2)) + lens_px`, so a later shadow inside the reach splits through the existing `place`. `painted` gets the visible part only. A fallback-only glass reaches its bounds (reach 0).
- No backend draws glass, as with pictures: `wanted_counts` packs none, the draw plan skips a glass batch (`has_atlas` false), Vulkan's `pipeline` returns a null handle, Metal's `layout_of` names `GLASS_LAYOUT` but `MSL_SOURCES` has no glass, the damage walk gives no glass instance (a frame with glass is full damage), the sequencer gives a glass batch no number, the reference renderer (all three routings) draws nothing for it, and the fuzz signature leaves the always-0 glass count out, so recorded seeds keep their signatures.
- The cost: `Scene::cost` adds each surface's model to `FrameCost::glass` only; a glass batch is in no drawn class, instance or byte count, batch, draw, clip run or overdraw, and the opaque path's run tally never sees it, as the packer does not (`a_scene_without_glass_costs_no_glass` holds the whole `FrameCost` equal, under `cost`, the default config and the clamped one, to the same scene with a `new_layer` in each glass's place: a glass push splits the layer, so the frame around it can have more batches and draws than with no glass at all; the first version of the test compared with no glass and failed on `batches: 5` against `4`). E5's picture batch is still counted in `batches`, `draws` and `clip_runs` though no backend draws it; not this task's to change. The backdrop instances are the instances of the layers before the surface's layer whose extent inside their clip meets its reach (shadows by their blurred extent, lines by their capsule's box, earlier glass by its bounds, pictures not counted); `blur_area_px` sums each pass's level at a quarter of the one above (1.640625 times the half-size area for 4 levels, as the plan's table). It allocates nothing.
- `src/glass/` is mounted from `lib.rs` in every build (the scene needs the reach); its inner `#![cfg(test)]` is gone, and `mod levels` carries `cfg_attr(not(test), expect(dead_code))` for the taps and passes only the blur reads. `metal/glass.rs` builds under `cfg(any(test, feature = "glass"))` with `expect(dead_code)` when built by the feature alone. The reference's `#[path]` mount (`plan`) is gone: every user imports `crate::glass`.
- `metal/glass.rs`'s `function` is merged into `pipelines.rs`'s `entry_point` (`pub(super)`).
- `docs/architecture.md` §14 rows: `MAX_GLASS_BLUR_PX`, `MAX_GLASS_BAND_PX`, `MAX_GLASS_SATURATION` and `MAX_GLASS_LIFT`, `MAX_BLUR_LEVELS`, the three offset bounds, `MIN_BLUR_SIGMA_HALF_PX`, and the reach margins `HALF_TEXEL_FOOTPRINT_PX` and `COMPOSITE_READ_PX`. The section 4 and pack lines, `docs/reference/framebind-render.md` and `docs/guides/testing.md` name the new order. CHANGELOG: one breaking entry (GP5).

**Departures from the plan, and why.**

1. **`without_feature_glass_draws_fallback` is `glass_fallback_is_its_quad`.** The reference renderer draws nothing for glass, as for pictures: drawing the fallback there while Vulkan, Metal and `render_ordered` (which reads the packed arrays, which hold no glass) draw nothing would make the reference disagree with the GPUs and with itself. The fallback is `instances::glass_fallback_of`, the instance of the fallback quad, checked byte for byte against `quad_instance_of` of that quad (darken and clip included); the draw that uses it comes with the pass (task 9) or the run-time fallbacks (task 10). Until then a pushed glass surface is invisible on every renderer; nothing pushes one (task 3 does).
2. **`flags: GlassFlags` is `fallback_only: bool`**: one flag, so no type for it. In the instance it is `flags` bit 0, which no attribute reads. No backend draws glass, so partial redraw gives no glass instance (a frame with glass is full damage); the bit is there for the hash once the pass draws.
3. **`border: (f32, Rgba)`, `specular: (f32, f32)`, `glow: (f32, f32)` are named fields** (`border_width` and `border` as in `Quad`, `GlassBand { width_px, alpha }`), and `Highlight` is `[GlassStop; 4]`.
4. **The feature gates the Metal blur passes only.** No draw plan step or shader of glass exists; `build.rs` still compiles the blur shaders in every build, since the plain `cargo test` runs task 1's Metal blur test.
5. **The reach is from the visible part.** The plan says "bounds grown by the reach"; a glass clipped to part of itself reaches from what its clip keeps, which is what its pixels can read.
6. **Open for task 6: a glass surface's own shadow can land in its backdrop.** A shadow pushed before its glass joins the current layer when it overlaps no later kind there; the glass then starts a new layer when that layer holds any later kind, so the shadow ends one layer before it and counts in its backdrop (`backdrop_instances`). Task 6 decides whether the backdrop leaves out the shadow drawn right before the glass.
7. **Same-layer glass.** Two glass surfaces in one layer share a batch; the later one's backdrop holds neither the earlier one nor the layer's shadows (as the plan's layer rule gives). Overlapping glass in one layer is a case task 6 may split.
8. **Test files touched outside the plan's list** because the counts' positions moved: `framebind-core` (`canvas/tests.rs`, `tests/caches.rs`), `framebind-widgets` (`tests/segmented.rs`, which compared index 1, glass after the change, so it would have passed on two zeros), `framebind-gallery` (`tests/gpu_energy.rs`, `lab_page/`, `scene_set/calibration.rs`, `scene_set/mod.rs`), `examples/widget-pack/src/tests/mod.rs`, and in the renderer `purge/tests.rs`, `testing/reference/tests/clamp.rs`, `draw_plan/tests.rs` (`QUADS` is `Kind::Quad.index()`) and the literal count arrays. Index reads now use `Kind::Quad.index()`.

**Failing first.** The tests were written first; `cargo test -p framebind-render --lib glass --no-run` failed to build, each error line with its count:

```
  37 error[E0599]: no method named `push_glass` found for struct `scene::Scene` in the current scope
  13 error[E0599]: no variant, associated function, or constant named `Glass` found for enum `scene::Kind` in the current scope
   9 error[E0609]: no field `glass` on type `cost::FrameCost`
   9 error[E0425]: cannot find type `GlassInstance` in this scope
   4 error[E0609]: no field `glass` on type `scene::Scene`
   4 error[E0425]: cannot find value `MAX_GLASS_BAND_PX` in this scope
   3 error[E0425]: cannot find type `Glass` in this scope
   3 error[E0422]: cannot find struct, variant or union type `Glass` in this scope
   2 error[E0609]: no field `glass` on type `InstanceData`
   2 error[E0433]: cannot find type `GlassCost` in this scope
   2 error[E0432]: unresolved import `crate::glass`
   2 error[E0425]: cannot find value `MAX_GLASS_BLUR_PX` in this scope
   2 error[E0422]: cannot find struct, variant or union type `GlassStop` in this scope
   2 error[E0422]: cannot find struct, variant or union type `GlassBand` in this scope
   1 error[E0432]: unresolved imports `crate::scene::Glass`, `crate::scene::GlassBand`, `crate::scene::GlassLift`, `crate::scene::GlassStop`
   1 error[E0432]: unresolved import `crate::scene::Glass`
   1 error[E0432]: unresolved import `crate::pipelines::GLASS_LAYOUT`
   1 error[E0432]: unresolved import `crate::instances::GlassInstance`
   1 error[E0432]: unresolved import `crate::cost::GlassCost`
   1 error[E0425]: cannot find value `MAX_GLASS_SATURATION` in this scope
   1 error[E0425]: cannot find value `MAX_GLASS_LIFT` in this scope
   1 error[E0425]: cannot find function `glass_fallback_of` in this scope
   1 error[E0422]: cannot find struct, variant or union type `GlassLift` in this scope
   1 error[E0277]: can't compare `[usize; 6]` with `[{integer}; 7]`
   1 error: could not compile `framebind-render` (lib test) due to 104 previous errors
```

The first run after the code failed 13 tests, each on the change: three cost tests on the test's own fixture (a bar whose reach crossed the surface's left edge, and a glass outside `mixed_batch`'s clip; the fixture moved), six `draw_plan` tests on `QUADS = 1`, `purge`, `clamp` and `caches` (index 1 read as quads), `clear_keeps_capacity` and the wipe test (the glass list empty). A later `framebind-core` run failed `a_recycled_scene_far_larger_than_the_last_frame_is_dropped` (`r[1] >= 1_000` read the glass room); fixed with `Kind::Quad.index()`.

**Tests added after the first verify** (a review of the change found the glass arms of the sequencer, the draw plan, the damage walk and the reference unguarded): `a_glass_batch_takes_no_number` (`pack/opaque/tests/mod.rs`), `glass_shifts_no_paint_order_number` (`testing/reference/tests/opaque.rs`: a scene with three glass batches between its kinds renders byte for byte as the scene without, through `render`, `render_clamped` and `render_ordered` in depth and runs, interiors equal), `glass_draws_nothing_on_metal` (`testing/metal/tests.rs`: the Metal handle's frame with glass between two quads equals the one without and the reference's), `no glass pipeline` in `metal/tests/pipelines.rs`, and the whole-`FrameCost` check above.

**Recorded breaks** (each in this task's own code, undone at once):

- **The layer rule by bounds** (`drawn[Glass]` recorded as the visible part, not grown by the reach): `reach_meeting_later_kind_splits_layer` fails (`assertion left == right failed` on the batches: the shadow inside the reach joins the layer and draws first), and so do `reach_grows_from_the_clipped_glass`, `negative_blur_is_none` and `hostile_glass_values_are_clamped` (`left: 0, right: 1` layers).
- **The split only on overlap** (`later.overlaps(drawn)` for `!later.is_empty()`): `glass_starts_layer_over_quads` fails (`left: [Batch { kind: Glass, range: 0..1 }, Batch { kind: Quad, range: 0..2 }]`), and `cost_counts_backdrop_under_reach` (`left: 0, right: 1` backdrop instances) and `earlier_layers_and_kinds_fill_the_backdrop` (`left: 4, right: 6`).
- **The sequencer numbers glass** (`Kind::Glass` taken out of `Sequencer::batch`'s skip): `a_glass_batch_takes_no_number` fails (`left: 4, right: 2`, the glyph batch after the glass), and `glass_shifts_no_paint_order_number` panics in the ordered render's own check (`testing/reference/ordered.rs:390`, `left: 2, right: 3`).
- **The lens not clamped** (`g.lens_px.max(0.0)`): `hostile_glass_values_are_clamped` fails, `left: inf, right: 256.0`.

**Verify** (in the snapshot, each through `.superpowers/sdd/one-at-a-time.sh`, with the shared target folder):

- `cargo test -p framebind-render` (feature off): `ok. 1175 passed; 0 failed; 5 ignored`, then `ok. 7 passed` (public API), `ok. 23 passed`, `ok. 2 passed`, `ok. 1 passed`. With `--features glass`: the same counts.
- `cargo test -p framebind-gallery` (feature off: `cargo tree -p framebind-gallery -e features -i framebind-render` shows no `glass`; the gallery apps turn it on): `ok. 467 passed; 0 failed; 2 ignored` (the scene-set goldens unchanged; `screenshots/reference/scene-set.txt` untouched). Its doc tests: `ok. 0 passed` (a first run failed on `extern location ... does not exist` while the shared target folder was deleted under it; rerun clean).
- `cargo test -p framebind-core -p framebind-widgets -p framebind-widget-pack-example -p framebind-look-glass -p framebind-test`: every line `ok` (core `1137 passed`, widgets `1065 passed`).
- Step 3a: `ok. 1 passed`. Step 3b (feature off): `ok. 1 passed; 0 failed; 0 ignored; 0 measured; 468 filtered out; finished in 38.03s`, after the added tests.
- `cargo clippy -p framebind-render --all-targets -- -D warnings` with the feature off on the host, both Apple targets and the NDK: clean. `cargo clippy --workspace --all-targets -- -D warnings` (feature on, through the gallery apps): clean, no error line (the shell printed no exit status) (two `unused dependency` manifest warnings of `framebind-gallery` and `framebind-motion`, not this task's). `-p framebind-render --features glass --all-targets`: clean. The two Apple lines (feature on): clean (a manifest warning of `framebind-apple`, not this task's); `aarch64-apple-ios-macabi -p framebind-render --features glass --all-targets`: clean. The NDK line (feature on): clean.
- Function limits, host and NDK lines: clean.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-render --no-deps`, plain and `--features glass`: clean (after fixing a redundant link target in `report/mod.rs`).
- Public API: regenerated; the diff adds the glass names only.
- `scripts/check-size.sh`: `file sizes: ok`. `scripts/check-doc-facts.sh`: `218 rows, 276 constants agree`.
- `rustfmt --edition 2024 --check` on every changed `.rs` file: exit 0.
- Not run: steps 4b, 6 to 9 and the whole `cargo test --workspace`; the function limits, the core and widgets tests and the workspace clippy ran before the added tests (test code only) and the cost walk's glass skip, and were not run again: the disk was at 4.4 GB after the last run.

### Task 6 (2026-12-15)

Built on task 2 as it stands in the working tree (its patch in `.superpowers/sdd/scratch/glass-task-2/`), not reviewed, not committed. No backend runs the plan: it is pure code, built by the tests and the `glass` feature (`#[cfg(any(test, feature = "glass"))]`, with `expect(dead_code)` outside the tests), and no scene of the scene set pushes glass.

**Final names and values** (no source gave the values marked "chosen"):

- `draw_plan/glass/mod.rs` (crate-private): `GlassPlan` (`new`, `make(scene, FrameFacts, &mut BackdropKeys)`, `layers`, `surfaces`, `backdrop(surface)`, `layer_of(glass)`, `draws_fallback(glass)`, `backdrop_of(glass)`, `place(glass, &mut GlassInstance)`, `steps(emit)`, `grow_damage(Damage)`, `note_warnings(&mut WarningLog)`), `GlassLayer` (`target`, `instances`, `key`, `reused`), `GlassSurface` (`glass`, `layer`, `plan`, `reach`, `visible`, `alloc`, `region`, `origin_half`), `BackdropRun` (`surface`, `kind`, `first`, `count`), `GlassStep` (`BackdropBegin { layer, target }`, `BackdropDraw { surface, kind, first, count }`, `Blur { layer, pass, source }`, `BlurRegion { surface }`, `BackdropEnd { layer }`), `BackdropKeys` (`new`, `clear`).
- Bounds: `MAX_GLASS_LAYERS` 4 and `MAX_BACKDROP_INSTANCES` 2,048 (the plan's proposals), `MAX_BACKDROP_SIDE_PX` 4,096 half-size texels (the plan's 4,096, in half-size texels), `MAX_GLASS_SURFACES` 64 (chosen: the plan names no bound on the surfaces, and the surface list and the 64-bit membership mask need one), `MAX_BACKDROP_RUNS` = `MAX_GLASS_LAYERS * MAX_BACKDROP_INSTANCES` (8,192), `ALIGN_PX` = `1 << (MAX_BLUR_LEVELS - 1)` (8). Warnings `WARN_GLASS_LAYERS` (`"GlassLayersFull"`), `WARN_GLASS_TARGET` (`"GlassTargetFull"`, also for a surface past `MAX_GLASS_SURFACES`) and `WARN_GLASS_BACKDROP` (`"GlassBackdropFull"`), each noted once a frame. `docs/architecture.md` §14 has a row for each bound.

**What was built.**

- **The walk.** The instances in draw order, batch by batch, with each batch's scene layer (`Scene::for_each_layer_batch`, new; `for_each_batch` calls it), pictures left out as task 2's cost leaves them out. Every extent is the damage module's (`clipped_extent`, extracted from `FrameWalk::instance`); a surface's reach is `glass_reach` cut to the surface and snapped out.
- **Glass layers.** A layer's backdrop is what is drawn before its first surface but the shadows of that surface's scene layer. A later surface joins when nothing drawn from the first surface up to it, but the shadows of its own scene layer, meets *its own* reach; what is drawn in between is kept as a damage `Region` (at most 8 rectangles that only grow: a needless split is possible, a wrong join is not). A fallback-only surface, one off the surface and one past a bound are drawn between as their fallback. Past `MAX_GLASS_LAYERS` a surface falls back; a later surface may still join the last layer when it meets nothing between.
- **Sub-rectangles.** The region is the reach at half size rounded out to whole texels (texel `h` holds surface px `2h` and `2h + 1`); the allocation is the region grown to a multiple of `ALIGN_PX` on each axis, placed in rows (shelf packing) at multiples of it, so each owns whole texels at every level and the blur's clamp to the region never reads another. The region sits at its allocation's corner.
- **Backdrops.** Runs of consecutive instances of one kind per surface, in draw order (an instance that meets several surfaces' reaches extends each one's run); an earlier glass surface is a glass run, drawn as its fallback quad.
- **The key.** One `u64` per layer: `fnv1a_64` chained over the surface size, the clear colour, each surface's index, level plan, allocation, region and origin, then each backdrop draw's surface and `hash_instance` (the damage module's, now `pub(crate)`) of its kind and instance bytes, an earlier glass's being `glass_fallback_of`'s, in draw order. `BackdropKeys` keeps one per layer; `make` clears them on an atlas upload (`FrameFacts::atlas_uploaded`, which is how an eviction's wipe and a refill reach the GPU); `clear` is for a purge, a new surface and a failed frame; a resize changes the key's header. A layer whose key is equal is `reused` and emits no step.
- **Steps.** For each layer not reused: `BackdropBegin`, its draws, then one `Blur` pass per level down from level 0 to the deepest any of its regions has and back up, each followed by `BlurRegion` for the regions whose plan reaches that level (a one-level region gets none), then `BackdropEnd`.
- **Damage growth.** `grow_damage` adds the pixels of each surface that draws as glass and whose reach the region meets, in draw order; full damage stays full.

**Departures from the plan, and why.**

1. **Files.** `draw_plan/glass/mod.rs` with `draw_plan/glass/tests.rs`, not `draw_plan/glass.rs` with `draw_plan/tests/`: task 2 changed `draw_plan/tests.rs`, and this way it neither moves nor changes (rule 84 holds). `draw_plan/mod.rs` gains one `mod glass` item. `src/warnings/` is unchanged: the warning names sit with the plan, as the other modules' do.
2. **The steps are `GlassStep`, not variants of `Step`,** with their own entry `GlassPlan::steps`. The backdrop passes run before the main pass (Metal in a command buffer of their own, Vulkan in passes of their own), and `vulkan/frame.rs` and Metal's encoder match on `Step`. `plan_draws` and `has_atlas(Kind::Glass) => false` are unchanged, so task 2's `glass_draws_nothing_on_metal` and `glass_shifts_no_paint_order_number` hold unedited. The main pass's bind of a layer's texture before a glass batch is `GlassPlan::layer_of`, which task 9 turns into a step when it draws glass; a glass batch can hold surfaces of two layers (overlapping glass in one scene batch), so that draw splits there.
3. **The join rule reads "their reaches" as the joining surface's own reach.** Read as "any of their reaches", the top bar's own title (drawn between the bars, inside the top bar's reach) would split the bars. Content between that meets the joining surface's reach splits (`label_between_splits_glass_layers`).
4. **Task 2's departure 6 (the own shadow) is decided: a surface's own shadow is never in its backdrop.** A shadow is solid under its caster, so a glass surface whose shadow sat one scene layer back would blur it across its whole interior, depending on whether unrelated content shared the layer. Fixed in the scene's layer rule (`Scene::place_glass`): when a glass surface starts a new layer and nothing of a later kind in the current layer meets that layer's last shadow, the new layer starts at that shadow. The shadow overlaps nothing it moves past, so no pixel changes; a surface's own shadow, pushed just before it, always qualifies; a card's shadow under its card does not (`covered_shadow_stays_in_backdrop`). Task 2's cost (`glass_backdrop_instances`) follows, as it reads the layers.
5. **Task 2's departure 7 (same-layer glass) is decided:** two surfaces in one scene batch share a glass layer when neither's bounds meet the other's reach; when the later one's reach meets the earlier one's bounds, the glass layer splits inside the batch and the later surface's backdrop holds the earlier one as its fallback quad (`overlapping_glass_in_one_batch_splits`).
6. **One key per layer**, folding every sub-rectangle, not one per sub-rectangle compared all-equal: the same decision, a fixed array of `MAX_GLASS_LAYERS` keys and no per-surface bound for the cache.
7. **The damage grows by each surface's own pixels, not the layer's reach** (design 17.4 says the layer's bounds). Growing to every surface of the layer would redraw the tab bar for a change under the top bar, and the two bars' bounding box passes `MAX_DAMAGE_PERCENT` on a phone: full damage on every scroll under one bar. A surface's composite reads only its own region, which the re-blurred target holds again exactly, so its own pixels suffice. The one pass in draw order grows a later surface whose reach a grown rectangle meets too; that is conservative, and a later layer's backdrop holds an earlier glass as its fallback, which the growth does not change.
8. **Extents.** The plan's backdrop and layer tests use the damage module's snapped extents; task 2's cost model uses float extents (`scene/glass.rs`), so an instance within a pixel of a reach can be in one count and not the other. Merging the two is left out of this task (the cost model is task 2's).
9. **The reach is cut to the surface**, so the blur's clamp to the region repeats the surface's edge rather than reading the clear colour past it.
10. **`MAX_BACKDROP_INSTANCES` counts draws**: an instance counted once for each surface whose reach it meets, which is what the backdrop pass draws.
11. **The half-size texel's footprint is confirmed for a point sample at scale 2** (task 1's fix-round note). The backdrop pass maps target texel `t` of a region to surface px `2 * (origin_half + t - region) + 1`, the corner of the 2 x 2 surface pixels it covers. The position shaders write a pixel from one sample: a quad and a line cover it up to half a pixel past their edge (`clamp(0.5 - d, 0.0, 1.0)` in `quad_position.wgsl` and `line.wgsl`), a shadow's extent holds its blur, a glyph samples its atlas inside its own bounds. So a texel reads nothing farther than one surface px from its centre: `HALF_TEXEL_FOOTPRINT_PX` (1) stays. No backdrop shader exists; task 7, which writes it, checks this again.

**Changes to task 2's lines, each named.**

- `scene/glass.rs`: `place_glass` starts the new layer at the last shadow when `last_shadow_uncovered` (new, private) says so; `push_glass`'s doc gains the rule (departure 4).
- `glass/mod.rs`: `MAX_BLUR_LEVELS` and `Pass` are re-exported for `any(test, feature = "glass")` (were `MAX_BLUR_LEVELS` for Apple targets only and `Pass` with `level_size`), and the module doc names the glass plan.
- Files task 2 also changed, on lines that are not task 2's: `damage/mod.rs` (`Region::add`, `hash_instance`, `shadow_reach` and `line_reach` are `pub(crate)`; `clipped_extent` extracted from `FrameWalk::instance`, rule 20), `scene/mod.rs` (`for_each_layer_batch`; `for_each_batch` calls it), `draw_plan/mod.rs` (the `mod glass` item), `docs/architecture.md` (§14 rows; the scene paragraph), `docs/reference/framebind-render.md` (`Scene::push_glass`'s row).

**Failing first.** The tests were written first, against a `draw_plan/glass/mod.rs` that held only `mod tests;`; `cargo test -p framebind-render --lib draw_plan::glass --no-run` failed to build, each error line with its count:

```
  12 error[E0433]: cannot find type `BackdropKeys` in this scope
  10 error[E0433]: cannot find type `GlassPlan` in this scope
   9 error[E0433]: cannot find type `GlassStep` in this scope
   7 error[E0425]: cannot find type `PixelRect` in this scope
   7 error[E0425]: cannot find type `GlassPlan` in this scope
   6 error[E0425]: cannot find value `MAX_GLASS_SURFACES` in this scope
   5 error[E0422]: cannot find struct, variant or union type `PixelRect` in this scope
   3 error[E0425]: cannot find value `MAX_BACKDROP_INSTANCES` in this scope
   2 error[E0425]: cannot find value `WARN_GLASS_TARGET` in this scope
   2 error[E0425]: cannot find value `MAX_BACKDROP_SIDE_PX` in this scope
   2 error[E0425]: cannot find value `MAX_BACKDROP_RUNS` in this scope
   2 error[E0425]: cannot find type `GlassStep` in this scope
   2 error[E0425]: cannot find type `BackdropKeys` in this scope
   1 error[E0624]: method `add` is private
   1 error[E0433]: cannot find type `GlassLayer` in this scope
   1 error[E0425]: cannot find value `WARN_GLASS_LAYERS` in this scope
   1 error[E0425]: cannot find value `WARN_GLASS_BACKDROP` in this scope
   1 error[E0425]: cannot find value `MAX_GLASS_LAYERS` in this scope
   1 error: could not compile `framebind-render` (lib test) due to 74 previous errors; 1 warning emitted
```

With the plan's code in and the scene rule as task 2 left it, one test failed, on the own shadow: `own_shadow_never_in_backdrop`, `assertion left == right failed`, `left: [Shadow, Quad, Glass]`, `right: [Quad, Shadow, Glass]` (the shadow one scene layer back, so in the backdrop). The scene rule above made it pass; the other 34 passed on the first run, so each has a recorded break below.

**Recorded breaks** (each in `draw_plan/glass/mod.rs`, undone at once by copying the kept file back; `cmp` checked it):

- **The plan's break: the key without its instances** (the `fold` of each draw removed from `add_draws`): `key_changes_for_each_backdrop_change` fails, `assertion left != right failed: recoloured: the key did not change` (`left: 6589798152164403497`, `right: 6589798152164403497`; every instance change fails the same way, and a first run with "moved" at the head of the list printed `moved: the key did not change`).
- **The reach filter by bounds** (`members` tests `surface.visible` in place of `surface.reach`): `backdrop_holds_only_instances_under_reach` fails, `left: [(Quad, 0, 1)]`, `right: [(Quad, 0, 2)]` (the card under the reach, not under the bounds, is lost).
- **No clear on an atlas upload** (`if false && facts.atlas_uploaded`): `atlas_upload_clears_every_key` fails, `assertion failed: !reused_after(&five_split_bars(), |_| {}, uploaded)`.
- **No damage growth** (`region.add` of the surface's pixels removed): `damage_meeting_reach_grows_to_glass` fails, its message `[PixelRect { x: 30, y: 100, w: 10, h: 10 }]` (the region holds the change only).
- **The own scene layer's shadows kept** (`members` without the `own_shadow` skip): `own_shadow_never_in_backdrop` fails, its message `[(Shadow, 0, 1)]`.
- **No alignment** (allocations rounded to 1 texel, not `ALIGN_PX`): `subrects_never_overlap` fails, `0 and 1 at 1` (two allocations share a texel at level 1).
- **The join ignoring what is drawn between** (`let joins = grouping.open;`): `label_between_splits_glass_layers` fails, `assertion left == right failed`, `left: 1`, `right: 2` (one layer).
- **A shadow's extent by its bounds** (`rect_reach(c.item.bounds)` in place of the damage module's `shadow_reach`): `backdrop_filters_by_extent_not_bounds` fails, `left: []`, `right: [(Shadow, 0, 1)]`.
- **The instance bound one short** (`MAX_BACKDROP_INSTANCES - 1`): `backdrop_past_bound_falls_back` fails, `assertion failed: !plan.draws_fallback(0)` (exactly the bound no longer fits).
- **No guard for a scene with glass and no layer** (the four lines after `group` removed): `glass_with_no_layer_plans_nothing` panics, `attempt to subtract with overflow` at `draw_plan/glass/mod.rs:591:32` (`layers[layer_count - 1]` in `fill`). This is also the test's failing run: the guard went in before a build could run (the disk), so this break stands for it.
- **The atlas clear after the no-glass return** (the clear moved below `if scene.glass.is_empty()`): `atlas_upload_without_glass_clears_keys` fails, `assertion failed: !plan.layers()[0].reused()`.

**Tests.** In `draw_plan/glass/tests.rs`. The plan's names are kept but two: `purge_clears_every_key` is `clear_forgets_every_key` (one `BackdropKeys::clear` serves the purge, a new surface and a failed frame) and `damage_meeting_reach_grows_to_layer` is `damage_meeting_reach_grows_to_glass` (departure 7). Added: `overlapping_glass_in_one_batch_splits`, `glass_apart_in_one_batch_share_layer`, `backdrop_filters_by_extent_not_bounds`, `own_shadow_never_in_backdrop`, `covered_shadow_stays_in_backdrop`, `unchanged_backdrop_is_reused`, `changed_backdrop_reblurs`, `resized_surface_reblurs`, `atlas_upload_without_glass_clears_keys`, `steps_draw_then_blur_each_level`, `blur_steps_skip_surfaces_with_fewer_levels`, `no_glass_plans_nothing`, `glass_with_no_layer_plans_nothing`, `fallback_only_glass_takes_no_layer`, `backdrop_of_names_the_region`, `region_covers_reach_at_half_size`, `wide_glass_past_target_side_falls_back`, `surfaces_past_bound_fall_back`, `backdrop_past_bound_falls_back`, `damage_meeting_no_reach_leaves_glass_out`, `fallback_glass_grows_no_damage`, `plans_and_keys_are_made_once`, `plan_follows_level_plan_of_half_sigma`, and the heap pins.

**Heap pins** (`alloc_count::heap_ops`, exact): `steady_glass_plan_allocates_nothing`: after two warm-up frames, eight frames whose backdrop changes every frame (the card under the top bar recoloured in turn), each `make`, `steps`, `grow_damage` and `note_warnings`: 0 heap operations, and steps were emitted. `unchanged_glass_plan_allocates_nothing`: four frames of an unchanged scene after one warm-up: 0 heap operations and no step. "At rest" is the second: a still screen draws no frame, so the plan runs on no frame at all; what can run while glass is still is a frame drawn for a change elsewhere (a spinner), and that frame allocates nothing and emits no backdrop step. `plans_and_keys_are_made_once`: the surface and run lists are made at `MAX_GLASS_SURFACES` and `MAX_BACKDROP_RUNS` and keep that room after a frame of ten surfaces.

**Verify** (each through `.superpowers/sdd/one-at-a-time.sh`, with the shared target folder; the disk went under 5 GB three times while other sessions built, and each step waited until it was over 5 GB again; one bug, below, was found by reading between two runs):

- **A bug found by reading:** a scene whose glass gives no layer (a lone fallback-only surface, a surface wholly off the surface, a surface of no pixel) indexed `layers[layer_count - 1]` in `fill` and panicked. `make` returns after `group` when no layer was opened; `glass_with_no_layer_plans_nothing` covers the three cases, and its break above is its failing run.
- `cargo test -p framebind-render` (feature off): `ok. 1212 passed; 0 failed; 5 ignored`, then `ok. 7 passed` (public API), `ok. 23 passed`, `ok. 2 passed`, `ok. 1 passed`.
- `cargo test -p framebind-gallery`: `ok. 467 passed; 0 failed; 2 ignored`, then `ok. 0 passed` (doc tests); `screenshots/reference/scene-set.txt` untouched (`git status` shows nothing for `screenshots/`).
- Step 3a, `cargo test -p framebind-render --release a_steady_frame_allocates_nothing`: `ok. 1 passed`.
- Step 3b, `cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored`: `ok. 1 passed; 0 failed; 0 ignored; 0 measured; 468 filtered out; finished in 28.06s`.
- Clippy on `framebind-render`, `-D warnings`, each with no warning or error line: the lib with `--features glass` (no `--all-targets`: the build that checks every `expect(dead_code)` on the plan and on `glass_fallback_of`); `--all-targets` on the host with the feature off and on; `--target aarch64-apple-ios-macabi`, `aarch64-apple-ios` and `aarch64-apple-darwin`, `--all-targets`, each with the feature off and on; the NDK line (`cargo ndk -t arm64-v8a clippy -p framebind-render --all-targets`), off and on.
- Function limits (`CLIPPY_CONF_DIR=lints`, `-D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`, `--no-deps`) on `framebind-render --features glass`, so the plan's non-test code is compiled: host and NDK, clean.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-render --no-deps`, plain and `--features glass`: clean.
- Public API: `UPDATE_PUBLIC_API=1 cargo test -p framebind-render --test public_api`: `ok. 7 passed`; `docs/public-api/framebind-render.txt` is byte for byte task 2's (no public name added).
- `rustfmt --edition 2024 --check` on `draw_plan/glass/mod.rs` (and its tests), `scene/glass.rs`, `scene/mod.rs`, `damage/mod.rs`, `glass/mod.rs`, `draw_plan/mod.rs`, `instances/mod.rs`: exit 0.
- `scripts/check-size.sh`: `file sizes: ok`. `scripts/check-doc-facts.sh`: `check-doc-facts: 233 rows, 294 constants agree` (rows of other sessions came in during the task).
- Not run (not asked for this task): the whole `cargo test --workspace`, the workspace clippy, steps 4b, 6 to 9, and the no-feature line for `framebind-core` and `framebind-widgets`.

#### Fix round 1 (2026-12-15)

One fix round for both reviews, task 2's and task 6's, in the shared tree, since the two commit together. Every build ran through `.superpowers/sdd/one-at-a-time.sh`, each after a `df` over 5 GB. The three contract changes are accepted, recorded as decided by review, not by the maintainer ("Decided by review" under "Decisions for the maintainer"). The new tests were written with their fixes, which were small while the builds were scarce; each passed at its first run, so each has a recorded break below, which is its failing run.

**Task 2's review.**

- **M1.** `glass_counts_as_painted_for_clear_colour` (`scene/tests/glass.rs`): `set_clear_color(C)`, a glass bar, then an opaque quad of `C` inside it; the quad is kept. Break: `place_glass`'s `self.painted = self.painted.union(drawn);` removed: `assertion left == right failed`, `left: 0`, `right: 1`.
- **M2, plan gap.** Task 10's fallback draw moves ahead of task 5: written into tasks 3, 5 and 10, "Order and parallel work" and "Decided by review". Plan text only.
- **M3.** `Scene`'s doc says exactly when a shadow stays out of a glass surface's backdrop, with the earlier non-overlapping quad case and the limit. Tests: `own_shadow_after_apart_quad_joins_glass` (a quad apart, then the bar's shadow, then the bar: the glass's layer starts at the shadow), `covered_shadow_stays_before_glass` (a card's shadow with its card over it stays in the card's layer) and `dropped_casters_shadow_joins_glass` (the reviewer's sliver: a card's shadow sliver kept inside the clip, its card dropped, then a bar with no shadow: the sliver moves into the bar's layer, under the bar and out of its backdrop; the limit as the rule gives it).
- **L1.** `a_glass_batch_records_no_step` (`draw_plan/tests.rs`): counts with the glass array at 1 and a glass batch between two quad batches give two draws and no `Bind` of the glass array. Break: `Kind::Glass => true` in `has_atlas`: the steps hold `Bind { pipeline: Kind(Clamped, Glass), array: 1 }, Draw { first: 0, count: 1 }`.
- **L2.** `every_kind_scene` (`metal/tests/mod.rs`) pushes a glass surface last, so step 3a's heap pin and the Metal backend tests run a frame with glass. "A frame with glass is full damage" still holds after task 6: the damage walk gives no glass instance and the walk's total counts the scene's glass, so the frame ends short of its count. `a_frame_with_glass_is_full_damage` (`damage/tests/mod.rs`) pins it over three frames, against the same squares without glass, which are a region from their second frame. Break: the walk's total without the glass (`sum - scene.glass.len()` in `DamageTracker::track`): `assertion left == right failed`, `left: Region(Region { .. len: 0 })`, `right: Full`. The docs that say it (`GlassPlan::grow_damage`, the plan's module doc, the reference's `GlassInstance` paragraph) say it as it is.
- **L3.** `docs/guides/renderer-numbers.md`: the frame report's line with the six `glass_*` keys. `docs/architecture.md`: `GlassInstance` in the instance list, and five structs, `GlassInstance` among them, carry `_pad`. `GlassInstance`'s doc: only `flags` changes the bytes on fallback.
- **L4.** `a_shadow_beside_its_glass_is_not_its_backdrop` is `own_shadow_stays_out_of_backdrop`; `clear_and_wipe_drop_the_glass` calls `wipe`; the empty `assert!(nan.is_nan())` and its variable are gone.
- **L5.** `glass_bounds_hold_past_and_at`: blur and lens 300 are 256, border 300 is 256, saturation 4.5 is 4, lifts 2.5 are 2; blur and lens 256 and saturation 4 stay.
- **L6.** Review Focus 2 and task 6's text say what task 6 decided for same-layer glass.

**Task 6's review.**

- **M1.** `earlier_scene_layer_shadow_splits_join`: the top bar's scene layer holds a tall shadow that reaches into the tab bar's reach, the tab bar in a later scene layer: two layers, the shadow in the tab bar's backdrop and not in the top bar's. Break: the last scene layer's shadows not added to what is drawn between (`Grouping::next_scene_layer`): `assertion left == right failed`, `left: 1`, `right: 2`.
- **M2.** `full_layer_keeps_no_key`: a frame with `MAX_BACKDROP_INSTANCES + 1` quads under the top bar, then one with one fewer: the second frame is not reused. Break `let live = true;`: `a layer never blurred is not reused`.
- **M3.** Keys are pending until the frame is drawn: `BackdropKeys::commit` keeps them, `BackdropKeys::frame_failed` drops them and forgets every kept key (its passes may have written a target), and a frame planned after one neither committed nor failed forgets the kept keys first, as the damage tracker treats its pending frame. `clear` stays for the purge, a new surface and a released target. Tests: `planned_frame_keys_wait_for_commit` (a drawn frame, then a planned frame of another backdrop never committed, then the first backdrop again: not reused; after a commit, reused) and `failed_frame_forgets_its_keys`. Breaks: the pending frame ignored in `begin`: `after a frame neither committed nor failed` (the test's first version, which planned twice with no drawn frame first, passed this break, since the kept keys were empty anyway; it now draws a frame first); `frame_failed` dropping the pending keys only: `a failed frame may have written the target`. Every test that reuses a layer commits its frames (a `draw` helper). The caller commits on every drawn frame, whether or not it encoded a backdrop pass (a frame whose layers are all reused, or that has no glass, commits too, or the next frame forgets every key): `BackdropKeys`' doc and task 9's duty line say so. That wording, a "yet" in `BackdropKeys`' doc and one in a test comment changed after the verify below; they are comments only, and `rustfmt --check` passed on both files after them.
- **L1.** `shelf_wraps_to_a_second_row` (allocations of 1,512, 1,512 and 1,408: the third starts the second row) and `shelf_past_height_falls_back` (two allocations of 2,112: the second row passes 4,096; `GlassTargetFull`). Break: the shelf never wraps: `the third does not fit the first row`, `left: (3024, 0)`, `right: (0, 32)`, and `assertion failed: plan.draws_fallback(1)`.
- **L2.** `blur_steps_follow_two_and_three_levels`: a 2-level and a 3-level surface in one layer: down from 0 (both), down from 1 (the second), up from 2 (the second), up from 1 (both). Break: `levels >= needs`: the 2-level region is blurred in every pass (`left` holds `BlurRegion { surface: 0 }` after `Blur { .., pass: Down, source: 1 }` and after `pass: Up, source: 2`).
- **L3.** `key_changes_for_each_kind_and_order` (a glyph recoloured, a covered shadow recoloured, two quads swapped, the clear colour changed), `key_changes_with_plan_alone` (plans (4, 2) and (4, 3) with lenses 34 and 6: equal reach and region, different keys) and `key_reads_each_glyph_in_its_place` (a glyph under no reach and one under the reach in two batches; recolouring the first leaves the key, recolouring the second changes it). Break: the cursor taken only for a member: `the glyph under no reach`, `left: 12651369707264134209`, `right: 11362415742760409604`.
- **L4.** `fill` returns for a draw position at or past the last layer's start before it takes a cursor.
- **L5.** `WARN_GLASS_SURFACES` (`"GlassSurfacesFull"`) for `MAX_GLASS_SURFACES`; `GlassTargetFull` is for `MAX_BACKDROP_SIDE_PX` only (`surfaces_past_bound_fall_back` expects the new one).
- **L6.** `MAX_BACKDROP_SIDE_PX` and `ALIGN_PX` count pixels of the half-size backdrop target: their docs, the module doc and the §14 row say so.
- **L7.** The limit is in the module doc, `Scene`'s doc, "Decided by review" and here: every shadow of a glass layer's first scene layer is out of every backdrop of that layer. `first_layer_shadows_stay_out` pins it (S1, S2, G1, G2: S2 meets G1's reach and is out of its backdrop).
- **L8.** The duties are in task 7's text (each `BackdropDraw` scissored to its region; the footprint checked again), task 9's (the keys' `commit`, `frame_failed` and `clear`), task 11's (the place written before the hash; `MAX_DAMAGE_PERCENT` checked again after the growth; the scissor), and in the docs of `GlassStep::BackdropDraw`, `GlassPlan::place` and `GlassPlan::grow_damage`.
- **L9.** Task 6's text has the pictures line: when a backend draws pictures, they join what is drawn between and the backdrops, and a picture upload clears the keys; lane E5 or this plan, whichever lands second.
- **L11.** The steady heap pin grows a damage region, not `Damage::Full`. `four_full_layers_keep_the_room`: four layers of exactly `MAX_BACKDROP_INSTANCES` draws, each draw a run of its own (8,192 runs), keep the lists' room.
- **L12.** The test count: at the hand-back `draw_plan/glass/tests.rs` held 37 tests, not the 39 the report gave; it holds 49 now (12 added).
- **L10:** nothing (the coordinator notes the pure move).

**Changed lines in shared docs** (each made with the Edit tool after a fresh read, or a replacement of the exact line):

- `docs/architecture.md`: the instance list (`GlassInstance` added), the `_pad` sentence (five structs), the `MAX_GLASS_SURFACES` row (`GlassSurfacesFull`), the `MAX_BACKDROP_SIDE_PX` row (its unit).
- `docs/guides/renderer-numbers.md`: the frame report's line (the six `glass_*` keys).
- `docs/specs/2026-12-08-apple-look-design.md`: 17.2 step 1 (the join rule and the own shadow, decided by review) and 17.4's partial redraw line (the growth by each surface's pixels).
- This plan: the status and "Where the work stands" lines (tasks 2 and 6 reviewed), Review Focus 2, tasks 3, 5, 6 (glass layers, pictures, damage growth), 7, 9, 10 (the fallback draw), 11 (the growth, the duties, the renamed test `partial_frame_meeting_reach_redraws_glass`), "Order and parallel work" items 2, 3 and 5, "Decided by review", and this note.

**Verify** (each through the lock, the shared target folder; feature off unless named):

- `cargo test -p framebind-render`: `ok. 1231 passed; 0 failed; 5 ignored`, then `ok. 7 passed`, `ok. 23 passed`, `ok. 2 passed`, `ok. 1 passed`. With `--features glass`: the same five lines (`1231 passed`).
- `cargo test -p framebind-look-glass` (the feature on, the plan's step 4 line): `ok. 44 passed`, then `ok. 2 passed`, `ok. 3 passed`, `ok. 2 passed`, `ok. 7 passed`, `ok. 3 passed`, `ok. 2 passed`, `ok. 3 passed`, `ok. 1 passed`, `ok. 0 passed` (doc tests); no line failed.
- `cargo test -p framebind-gallery`: `ok. 467 passed; 0 failed; 2 ignored`, `ok. 0 passed`; `screenshots/` untouched (the goldens unchanged).
- Step 3a: `ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1234 filtered out` (with glass in `every_kind_scene`). Step 3b: `ok. 1 passed; 0 failed; 0 ignored; 0 measured; 468 filtered out; finished in 35.06s`.
- Clippy on `framebind-render`, `-D warnings`, no warning or error line in any: the lib with `--features glass`; `--all-targets` on the host, `aarch64-apple-ios-macabi`, `aarch64-apple-ios`, `aarch64-apple-darwin` and the NDK line, each with the feature off and on.
- Function limits on `framebind-render --features glass`, host and NDK: clean. `cargo doc -p framebind-render --no-deps`, plain and `--features glass`: clean.
- Public API: `ok. 7 passed`; `docs/public-api/framebind-render.txt` is task 2's, byte for byte (`WARN_GLASS_SURFACES` and the keys' methods are crate-private).
- `rustfmt --edition 2024 --check` on every file this round touched: exit 0. `scripts/check-size.sh`: `file sizes: ok`. `scripts/check-doc-facts.sh`: `check-doc-facts: 240 rows, 301 constants agree` (other sessions' rows came in).
- The disk went under 5 GB three more times during the run (to 3.8 GB); each step waited until it was over 5 GB again. `CARGO_PROFILE_DEV_DEBUG=0` was not used: the shared target folder held the debug artifacts already, and a second profile would have added a set beside them.

**After the re-review (Ready).** `glass_bounds_hold_past_and_at` also checks the clamp constants themselves (`(MAX_GLASS_BLUR_PX, MAX_GLASS_BAND_PX) == (256.0, 256.0)`, and the past values against the literal 256), and `key_changes_for_each_kind_and_order` adds the same two quads, equal bounds, red then blue against blue then red. Break, the fold made commutative (`layer.key ^= fold(s as u64, hash)`): `assertion left != right failed: the same two instances in the other order` (`left` and `right` both `853220529325758735`). `cargo test -p framebind-render --lib -- draw_plan::glass scene`: `ok. 186 passed; 0 failed`; `rustfmt --check` on both test files: exit 0.

**The patch.** One combined patch against HEAD `8f0c082a`: `.superpowers/sdd/scratch/glass-task-6/glass-tasks-2-6.patch` (tasks 2 and 6 with this round's fixes). It holds only this plan's lines: the render crate, task 2's test edits in core, the gallery, widgets and the widget-pack example, and the docs; in shared files other sessions' hunks are left out (`docs/architecture.md`, `docs/guides/testing.md`, `CHANGELOG.md`, and in the widgets' `segmented.rs` only task 2's two hunks, so HEAD's `BOLD_CHANGE_FRAME_OPS` stays), and in this plan task 4's lines and note are left out. HEAD moved twice while this round ran; `git apply` of the patch to HEAD's files gives this plan's files byte for byte, checked file by file.

### Task 4 (2026-12-15)

Built as GP2 a decided, not reviewed, not committed. No look reads the level: task 5 mixes the tints by it.

**Final names and values.** `framebind_core::GlassLevel` (`src/glass_level.rs`): a `#[non_exhaustive]` struct over a private `u8` step, `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`; `CLEAR` (step 0), `DEFAULT` (step 128), `TINTED` (step 255); `from_fraction(f32)` rounds `fraction.clamp(0, 1) * 255` to the nearest step, NaN gives `DEFAULT`; `fraction(self)` is the step over 255. `Env::glass_level` (`Signal<GlassLevel>`, `DEFAULT` at start) and `Env::glass_level_override` (`Signal<Option<GlassLevel>>`, `None` at start). The crate-private `follow_glass_level(env)`, in `glass_level.rs`, is the effect that keeps the level at `override.unwrap_or(GlassLevel::DEFAULT)` and writes it only when it differs; `build_env_and_root` calls it after `follow_reduce_motion`.

**Departures from the plan, and why.**

1. **No "engaged" gate.** `keep_effective`, behind `Env::reduce_motion`, lets a direct write of the effective value stand until the override or the system value leaves its start value. With no system half the level is resolved from the first flush: the effect reads the level tracked, so a direct write of `Env::glass_level` is undone at the next flush. The `Env` doc says so.
2. **The heap test is a pinned count, not "allocates nothing".** `level_change_allocates_nothing` measured 24 heap operations for each override write that changes the level (the keeping effect and one reader rerun), the same as the reduce-motion override's pinned `OVERRIDE_CHANGE_OPS`: the runtime's cost for an effect rerun (`docs/architecture.md` §8), not a per-frame path. It is `level_change_costs_its_pinned_count` (`LEVEL_CHANGE_OPS`, 24), as `reduce_motion_heap.rs` pins its count (guideline 48). Added beside it: `equal_write_reruns_only_the_keeper` (`EQUAL_WRITE_OPS`, 10: an override write equal to the level reruns the keeping effect, which writes nothing, and nothing that reads the level). The binary is `crates/framebind-test/tests/glass_level_heap.rs`; the plan's `glass_heap.rs` is task 3's.
3. **Files outside the plan's row:** `src/lib.rs` (`mod glass_level` and `pub use glass_level::GlassLevel`), `src/tests/mod.rs` (`mod glass_level`), `crates/framebind-test/tests/glass_level_heap.rs`, `tests/public_api.rs` (`GlassLevel` in `mod paths`), `docs/public-api/framebind-core.txt`, `docs/reference/framebind-core.md`, `CHANGELOG.md`.

**Failing first.** The tests were written first, with no `glass_level` module and no `Env` fields; each build failed, each error line with its count:

```
cargo test -p framebind-core --lib --no-run
   2 error[E0609]: no field `glass_level` on type `Env`
   2 error[E0609]: no field `glass_level_override` on type `Env`
   1 error[E0432]: unresolved import `crate::GlassLevel`
   1 error: could not compile `framebind-core` (lib test) due to 5 previous errors
cargo test -p framebind-test --test glass_level_heap --no-run
   4 error[E0609]: no field `glass_level_override` on type `Env`
   1 error[E0609]: no field `glass_level` on type `Env`
   1 error[E0432]: unresolved import `framebind_core::GlassLevel`
   1 error: could not compile `framebind-test` (test "glass_level_heap") due to 6 previous errors
```

With the code in, the heap test as the plan named it failed on its expected 0: `assertion left == right failed`, `left: (24, 24)`, `right: (0, 0)` (departure 2); the first equal-write measure read `left: 10`, `right: 0`. The five core tests passed on the first run.

**Recorded break** (in `src/glass_level.rs`, the file kept in `.superpowers/sdd/scratch/glass-task-4/` and copied back at once; `cmp` showed no difference): the equality check removed (the level read, then written every run). `equal_override_wants_no_frame` fails, `assertion left == right failed: the level stayed the default`, `left: 33`, `right: 17`; `override_sets_level_once` fails too, `what reads it ran once`, `left: 33`, `right: 18` (the effect writes the signal it reads, so it reruns itself until the flush's bound). The other three passed.

**Verify** (each through `.superpowers/sdd/one-at-a-time.sh`, with the shared target folder and `CARGO_INCREMENTAL=0`; the disk stayed between 5.4 and 6.0 GB free):

- `cargo test -p framebind-core`: `ok. 1176 passed; 0 failed`, then `ok. 15 passed` (public API), `ok. 5 passed`, `ok. 5 passed`.
- `cargo test -p framebind-test --test glass_level_heap`: `ok. 2 passed; 0 failed`.
- `cargo clippy -p framebind-core -p framebind-test --all-targets -- -D warnings`: no warning or error line.
- Function limits (`CLIPPY_CONF_DIR=lints cargo clippy -p framebind-core --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`): clean.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-core --no-deps`: clean.
- Public API, after the plugin support A2 commit (`c81dc4f2`) was in: `UPDATE_PUBLIC_API=1 cargo test -p framebind-core --test public_api`: `ok. 15 passed`; `docs/public-api/framebind-core.txt` gains 9 lines, all this task's (`GlassLevel` and its five items, its re-export, the two `Env` fields).
- `rustfmt --edition 2024 --check` on the task's files and the lines it changed: exit 0.
- `scripts/check-size.sh`: `file sizes: ok`. `src/view/mod.rs` is 1,508 lines, now on the list of source files over 1,500 (judged in review, not refused).
- Not run (not asked for this task): the whole `cargo test --workspace`, the workspace clippy, steps 3a, 3b, 4, 4b and 5 to 9.

#### Fix round 1 (2026-12-15)

The review found the code correct; the fixes are tests, docs and one attribute.

- **The direct write has a test.** `direct_level_write_is_undone` (`src/tests/glass_level.rs`): with no override a direct write of `TINTED` reads `DEFAULT` after, and with `Some(TINTED)` a direct write of `CLEAR` reads `TINTED` after. **Recorded break** (the reviewer's): the level read untracked in the keeper (`env.glass_level.get_untracked() != want`), with which the five first tests pass. The new test fails: `assertion left == right failed`, `left: GlassLevel { step: 255 }`, `right: GlassLevel { step: 128 }`; the other five pass. The file was kept in `.superpowers/sdd/scratch/glass-task-4/` and copied back at once; `cmp` showed no difference.
- **More value checks** in `fraction_round_trips_each_step`: `from_fraction(-inf)` and `from_fraction(-0.0)` are `CLEAR`, `from_fraction(0.5)` is `DEFAULT`, `0.4999 / 255` is `CLEAR` and `0.5001 / 255` is step 1 (nearest step). `override_sets_level_once` also checks `next_deadline_ns()` is `None`, as its reduce-motion twin does.
- **No `#[non_exhaustive]` on `GlassLevel`:** its one field is private, so the attribute changed nothing (the interface line above says so). The public-API list records no attribute, so it is unchanged by this.
- **`STEPS` (255.0)**, a private constant, in place of the two bare `255.0`.
- **Docs to what core does** (guideline 62): `GlassLevel`, `Env::glass_level` and the reference say core keeps the level for a look to read, not that a look mixes its tints by it (task 5 does that); `DEFAULT` is "step 128 of 255, the middle; `from_fraction(0.5)` gives it", with the system slider's start left to this plan's Research; "today" dropped from the CHANGELOG entry, which also drops `#[non_exhaustive]`. `Env::glass_level_override` (code and reference) says to write only a change: an equal write asks for no frame but reruns the keeper (10 heap operations).
- **Heap wording.** `glass_level_heap.rs` and `reduce_motion_heap.rs` (comments only) name the three effect runs behind the 24 operations: the keeper, the keeper again after its own write (it reads the value tracked; the reviewer measured 20 with the read untracked), and the reader.
- **The reference's completeness count** is left as it was; task 13 now carries the recount with the three numbers (table 868, prose 895, list 1,087).
- **Rule 18.** `src/view/mod.rs` is 1,509 lines, 9 over the source file's aim of 1,500; judged acceptable. `Env` (its struct, lines 118 to 268) can move to `view/env.rs` as a separate pure move (guideline 61); not done here.

**Verify** (through `one-at-a-time.sh`, shared target, `CARGO_INCREMENTAL=0`; 5.4 GB free):

- `cargo test -p framebind-core`: `ok. 1177 passed; 0 failed`, then `ok. 15 passed` (public API), `ok. 5 passed`, `ok. 5 passed`.
- `cargo test -p framebind-test --test glass_level_heap --test reduce_motion_heap`: `ok. 2 passed; 0 failed` and `ok. 2 passed; 0 failed`.
- `cargo clippy -p framebind-core -p framebind-test --all-targets -- -D warnings`: no warning or error line.
- `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-core --no-deps`: clean.
- `UPDATE_PUBLIC_API=1 cargo test -p framebind-core --test public_api`: `ok. 15 passed`; the list's diff is still task 4's 9 lines.
- `rustfmt --edition 2024 --check` on the task's files: exit 0. `scripts/check-size.sh`: `file sizes: ok`.

### Task 10, the fallback draw (2026-12-15)

Built on HEAD 6b6a54a7, reviewed, fix round 1 applied (below), not committed. Only the first part of task 10; the rest waits for task 9.

**Design.** The ring's glass array holds each surface's fallback quad (`glass_fallback_of`, a 96-byte `QuadInstance`), and the draw plan draws a glass batch as one draw of that array with the quad pipeline of the frame's pass. `Step::Bind` names the pipeline and the array apart, so neither backend's drawing code changed (one comment in `vulkan/pipelines/mod.rs`), and there is no new `unsafe`. The quads are not put in the quad array: that would shift every quad batch's range and the runs' `source`. The scene keeps its glass list, which task 6's plan reads, unchanged.

- **Split frames.** The packer never cuts a fallback quad. It reaches the packer as `Kind::Glass`, so it ends the open run, and it draws whole in pass B or between runs.
- **Numbers.** Each surface takes one paint-order number, as a quad does. `sequence_offset(Kind::Glass)` is the quad's offset.
- **Damage.** The walk is given the fallback quad, so a frame with glass is a region like any other, not full damage (this replaces task 6's L2 note). A change of the tint, blur or lens alone is no damage, since none is drawn.
- **Cost.** The classes, batches, draws and bytes count the fallback quad, uncut; `FrameCost::glass` still prices the pass. The device's hidden-pixel number subtracts the query's count from this model, so leaving the quad out would have made it wrong.
- **Reference.** The fragment-clip and clamped routings draw the quad from the scene; the ordered one draws what the packer wrote and checks its number.

**The one price.** An opaque fallback is never cut into an interior and strips, so with the opaque path on it hides nothing drawn under it (those pixels are shaded twice) and it ends a run, which adds a draw. A bar painted as a plain quad, as the Glass look's bars are today, is cut. The damage, the numbers and the pixels are the quad's.

**Duties for the tasks that run the pass** are in tasks 9 and 11's own text.

**Tests.** New: `glass_draws_its_fallback_quad` (the reference in every routing and both orderings; and Metal, equal to its twin and within the Metal bound), `glass_packs_its_fallback_quad`, `a_glass_step_equals_a_full_redraw`, `opaque_path_prices_glass_whole`. Rewritten, because what they pinned was that glass draws nothing: `a_glass_batch_records_no_step` is `a_glass_batch_draws_its_fallback_quads`, `glass_is_never_packed` is `glass_packs_its_fallback_quad`, `a_glass_batch_takes_no_number` is `a_glass_batch_numbers_each_surface`, `a_frame_with_glass_is_full_damage` is `glass_damages_as_its_fallback_quad`, `a_scene_without_glass_costs_no_glass` is `glass_costs_its_fallback_and_the_pass`; `glass_shifts_no_paint_order_number` and `glass_draws_nothing_on_metal` are the two `glass_draws_its_fallback_quad`. The heap pins of the Vulkan frame loop (`steady_frames_allocate_nothing`, `steady_frames_with_damage_allocate_nothing`, `steady_frames_with_depth_allocate_nothing`) draw a glass bar.

**Failing first** (`1231 passed; 11 failed`), among them: the reference `between glyphs, Position: ImageDifference { differing_pixels: 2547, max_channel_delta: 197, .. }`; Metal `left: 4799253524509392003`, `right: 15654218433837115021`; the packer `left: 192`, `right: 96`; the numbers `left: [1, 2, 2, 2]`, `right: [1, 2, 3, 5]`; the hashes `left: 3000`, `right: 3010`.

**Recorded breaks** (each undone at once; the diff's checksum was the same after):

- **The glass batch skipped again** (`has_atlas` false for glass): `a_glass_batch_draws_its_fallback_quads` fails (no `Bind` of array 1) and Metal's `glass_draws_its_fallback_quad` (`left: 4799253524509392003`, `right: 15654218433837115021`). The reference does not read the draw plan, so it passes.
- **The reference skips glass:** both `glass_draws_its_fallback_quad` tests fail.
- **No glass packed; no batch number; glass given to the walk as a quad, or not given:** 5, 2, 4 and 7 tests fail.
- **A list per frame in `put_by_kind`; a box per glass in the walk:** the heap pins fail, `left: 20`, `right: 0`, on the plain frame, and on the frames with damage and with depth.

**Verify** (through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`):

- `cargo test -p framebind-render`, with the feature off and on: `ok. 1242 passed; 0 failed; 5 ignored`, and the integration tests `ok`.
- `cargo test -p framebind-gallery`: `FAILED. 484 passed; 4 failed; 2 ignored`. No scene-set golden failed. The four are pinned counts: `filter_change_costs_its_pinned_count` (8846 for 8783), `keyboard_show_and_hide_cost_their_pinned_counts` ((650, 886) for (638, 874)), `retap_pop_costs_its_pinned_count` (7106 for 7049), `tab_switch_costs_its_pinned_count` (5644 for 5567). The tree held other sessions' uncommitted core and widgets changes; whether they are the cause was not checked by a run without them.
- Step 3a: `ok. 1 passed`. Step 3b: `ok. 1 passed`, 41.97 s.
- Clippy `-D warnings` on render (host with the feature off and on, the lib alone off and on, `aarch64-apple-ios-macabi`, `aarch64-apple-ios`, `aarch64-apple-darwin`, the NDK line), the function limits (host and NDK), `cargo doc` with the feature off and on: exit 0.
- `public_api`: `ok. 7 passed`, no list changed. `rustfmt --check`, `check-size.sh`, `check-doc-facts.sh`: exit 0.
- Not run: the Vulkan backend on a device, and step 4b's desktop targets.

#### Fix round 1 (2026-12-17)

The review found no drawing bug. It accepted the damage as a region and the cost counting the fallback. The fixes are tests, one compile-time check, comments and this plan.

- **I1.** `cost_draws_equal_the_plan_around_glass` (`draw_plan/tests.rs`): a quad, a glass surface and a quad with the opaque path on, the cost's `draws` equal to the plan's `Step::Draw`s: 4 with depth, 5 in runs. Break, the cost's `other_kind()` skipped for glass: only this test fails, `Depth: the cost`, `left: 3`, `right: 4`.
- **Why `glass_costs_its_fallback_and_the_pass` has no `RendererConfig::new()`** (rule 6): that config turns the opaque path on, where the twin's plain quad is cut into an interior and strips and a glass surface's fallback never is, so the two costs differ and equality would be false. `opaque_path_prices_glass_whole` (one whole instance, one draw, no interior) and the test above pin that config instead.
- **I2, I3.** The duties are in tasks 9 and 11's own text, with the form as an input per backend and frame, both forms in one frame, every place and the tests that pin the fallback; task 11 has the failing test `a_tint_change_is_damage` and its break. The `Kind::Glass` arm of `walk_scene` says what the walk hashes.
- **M1.** The `glass` feature's comment in `Cargo.toml`.
- **M2.** `layered_scene_with_glass`: the last of its three surfaces reaches under the panel, and a fourth lies on the panel half under a badge. The overlap with the panel alone does not guard the rule (by reading, not by a run): the scrim before it is a whole quad, so the panel's interior ends that run by its overlap. The badge has an interior and meets no strip of the panel, so only the glass ends the run. Break, the packer's `other_kind()` skipped for glass: `glass_draws_its_fallback_quad` fails, `Depth: ImageDifference { differing_pixels: 230, max_channel_delta: 200, first_differing_px: Some((37, 40)) }`, and so do `a_glass_batch_draws_its_fallback_quads` and the new cost test.
- **M3.** A `const` assert beside `STRIDES`: the glass array's stride is `QUAD_LAYOUT.stride`. Break, another instance's stride: `error[E0080]: evaluation panicked: assertion failed`.
- **M4, M5.** "Where the work stands", and the five comments re-wrapped.

**Verify** (through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, HEAD f86a83de):

- `cargo test -p framebind-render`, with the feature off and on: `ok. 1243 passed; 0 failed; 5 ignored`, and the integration tests `ok`.
- Step 3a: `ok. 1 passed`. Step 3b: `ok. 1 passed`, 29.49 s.
- Clippy `-D warnings` on render (host with the feature off and on, the NDK line), the function limits (host and NDK), `cargo doc`, `rustfmt --check`: exit 0. `check-size.sh`: `file sizes: ok`. `check-doc-facts.sh`: `265 rows, 331 constants agree`.

### Task 3 (2026-12-17)

Built on HEAD be9dc028, not reviewed, not committed. G10 a. Nothing sets `Visual::glass`: task 5 does.

**Final names.** `framebind_core::GlassStyle` (`src/style/glass.rs`, `#[non_exhaustive]`): `tint`, `fallback`, `border: (f32, Rgba)`, `blur_dp`, `lens_dp`, `saturation`, `lift: GlassLift`, `highlight_dp`, `highlight: [GlassStop; 5]`, `specular: (f32, f32)`, `glow: (f32, f32)`; `const fn new(tint, fallback)` and the `const` copies `with_border(width_dp, color)`, `with_blur_dp`, `with_lens_dp`, `with_saturation`, `with_lift(contrast, brightness)`, `with_highlight(width_dp, stops)`, `with_specular(width_dp, alpha)`, `with_glow(width_dp, alpha)`. `Visual::glass: Option<GlassStyle>` and its builder. `GlassLift` and `GlassStop` re-exported from the renderer. `MAX_GLASS_SECRETS` (16; `MAX_SECRET_RECTS` until fix round 1), public by guideline 41, and the warning kind `GlassSecretsFull`, in `src/glass_secrets.rs`. In the renderer, `Scene::glass_reach(&self, &Glass) -> Option<Rect>` (approved by the coordinator): the levels' reach was crate-private, and a copy of its maths in core could drift. `push_glass` and `glass_reach` share `clipped_glass` (the checked values and the visible part) and the one `glass_reach` the draw plan reads.

**The secret rule, as built.**

- A secret is `TextContent::holds_secret` (a secret kind, a secret buffer, a sensitive style), the box of the element that is the text input (`Element::secret_box`: a field may draw what was typed in elements of its own), and a canvas that draws or measures text in a sensitive style.
- Its box is the element's, grown to its text's lines and half a line around them (a text can run past a box too small for it, and ink past its line), cut to its clip. The box and the reach are rounded out to whole px, and a shared edge counts.
- It is noted in the walk that paints it, so a secret that moves or appears counts in that frame. One culled by its clip does not.
- **Only secrets painted before the surface count** (decided with the coordinator). A password field on a glass sheet leaves the sheet glass. It rests on the plan giving a surface nothing drawn after it, which `backdrop_holds_nothing_pushed_after_it`, `kept_backdrop_never_hides_a_moved_secret` and `both_orderings_plan_the_same_backdrops` (`draw_plan/glass/tests.rs`) pin, and tasks 9 and 11 carry the duty in their text.
- A text input that was a secret once stays one until its element goes, as its text does (`secret_input`). Text whose sensitive style goes back to plain stops counting in that frame.
- An element that fades out counts until it is gone, at opacity 0 too.
- Past 16 secrets in a frame every later surface is its fallback; the warning is given once per app, and memory pressure (`Walk::release`) does not reset it.

**Other choices.** With `glass` set, `background` and `border` are not painted. Opacity is `scene::Glass::opacity`, which fades the finished surface (fix round 1). Without the feature the walk pushes one quad; the choice is `cfg!`, so both paths compile in every build. Lengths scale with the element's zoom, so a zoomed bar reaches as far as it is drawn. An element keeps its glass in a box apart from the rest of its `Visual` (fix round 1).

**What task 5 must know.**

- The level and the three materials are values of `GlassStyle`; nothing here is per material, and the enum's names are the look's to choose (no `Frosted` exists in the code).
- Put the glass on the element that has the radii and the shadow, and give it no background. Pass an opaque `fallback`: where a secret is under the glass, the fallback is what hides it.
- `with_highlight` takes five stops whose positions rise from 0 to 1.
- `Visual::opacity` fades the surface as a whole, its blur with it (fix round 1).
- `cargo test -p framebind-widgets` has core's `glass` feature off; `--features framebind-core/glass` turns it on.

**Open.** The whole tree with tasks 3 and 7 together was not checked by this task; core with the five-stop highlight was (`cargo test -p framebind-core --features glass`: `ok. 1333 passed; 0 failed`).

**Failing first.** With the tests in and no code: 11 errors, `no method named glass found for struct style::Visual` (3), `unresolved import crate::GlassStyle`, `unresolved imports crate::GlassStop, crate::MAX_SECRET_RECTS` among them. The plan's and the scene's tests were written with the method in; their breaks are below.

**Recorded breaks** (each in a scratch copy, 24; every one fails at least one test). The plan's: the bounds in place of the reach (`secret_under_reach_draws_fallback` and 9 more). Then:

- The rule: none at all (13 tests); the overflow ignored, and the warning given each paint (`secret_bound_overflow_falls_back`, `count: 2`); the boxes kept between paints (3 tests); the clip left out; the lines left out (`text_past_its_box_counts`); the input's box, the canvas, the text and the secret buffer left out; the mark asking no repaint (`once_secret_input_stays_one`); no rounding outward (`fractional_scale_rounds_outward`).
- The drawing: a faded glass pushed; the zoom left out; a NaN kept; the background drawn too, with the feature on and off; glass pushed with the feature off; a box allocated per secret (`steady_glass_frame_allocates_nothing`).
- The renderer: the reach from the whole bounds, and the fallback flag read (`glass_reach_is_what_the_push_records`); later instances let into the backdrops, and the layer started after its surface (`backdrop_holds_nothing_pushed_after_it` and 11 more each); any kept key reused (`kept_backdrop_never_hides_a_moved_secret` and 2 more).

**Verify** (on a copy of HEAD c2accefd with this task's files alone, whose `scene::Glass` still had four stops; a target folder of its own):

- `cargo test`, with the feature off and on: `framebind-core` `ok. 1302 passed; 0 failed` and `ok. 1319 passed; 0 failed`; `framebind-test` every line `ok`; `framebind-widgets` `ok. 1278 passed; 0 failed` both times; `framebind-render` `ok. 1248 passed; 0 failed; 5 ignored` both times.
- Clippy `-D warnings --all-targets` on core, test and render with the feature off and on, the NDK line, the function limits on the host with the feature off and on, and `cargo doc` with the feature off and on: exit 0.
- In the tree: `rustfmt --check` on this task's files, `check-size.sh` (`file sizes: ok`), `check-doc-facts.sh` (`268 rows, 335 constants agree`).
- Not run: the gallery's tests, steps 3a and 3b (nothing Metal draws changed: `push_glass` places a surface as before), the function limits on the NDK line, steps 4b and 9.
- A scratch copy built on the shared `target/` overwrites the tree's artifacts of the same crates. The first runs did that and gave false errors in both; a copy needs a target folder of its own.

#### Fix round 1 (2026-12-17)

The review: a real `secret_field` holds in 6,000 random layouts, in both states and every order. The fixes, all in core but where named:

- **I1, the size of an element.** `Visual` keeps `glass` inline and stays `Copy`; `Visual::split` gives an element a `PlainVisual` (76 bytes) and an `Option<Box<GlassStyle>>`. `Tree::set_visual` writes a changed style into the box. `element_keeps_its_glass_apart` holds `PlainVisual` at 76 bytes and `Element` at 1,720 or less; `moving_glass_style_allocates_nothing_more` holds an animated style at the cost of an animated opacity. An element whose glass goes to `None` gives the box back, so one that switches glass on again allocates again.
- **I2, the fallback.** `GlassStyle::in_px` makes it opaque in one place, whatever its alpha, with the feature off too (`see_through_fallback_is_drawn_opaque`).
- **I3, what is drawn past a field.** The walk hands a `secret` flag from a secret's box to its descendants, put-off on-top ones too. Each that draws something of its own (text, canvas, icon, glass, background, border) is noted; one inside a box noted before takes no place, and one that draws nothing is not noted (`cells_past_a_secret_field_count`, `box_inside_another_takes_no_place`).
- **I4, what an app marks.** `BuildCx::mark_secret(e)` in core, over the same flag, for good; `Text::sensitive()` in `framebind-widgets` (no argument: rule 82). `Visual::glass`, `docs/security.md`, the component contract and `docs/guides/building-an-app.md` say what is covered by itself and what an app marks.
- **M1, M2.** The margin around a text is half a line or half the font's size, the larger; a line is as wide as its farthest caret stop. **M3:** tests for the five guards. **M4** is in the text of tasks 9 and 11. **M5:** `MAX_GLASS_SECRETS`. **M6:** the line is wrapped. **M7:** the 12 `framebind-widgets` failures of the first run were not this task's: the shared `target/` held another copy's artifacts.
- **Opacity.** `scene::Glass::opacity` (task 7) takes the element's opacity, and `in_px` fades no colour. A fallback that fades over a secret covers it as well as a plain box at the same opacity (`fading_fallback_covers_as_a_plain_box`). At opacity 0 the scene drops the surface.

**Recorded breaks** (in a scratch copy, 18; each fails at least one test): the glass inline in the element (`element_keeps_its_glass_apart`); a box for each style (12 heap operations a frame for 10); a style change that asks no repaint (no test failed at first; `changed_glass_style_repaints` was written for it and fails); the fallback's alpha kept, with the feature on and off; the descendants left out, the flag not handed down, an empty box counted (`cells_past_a_secret_field_count`); the mark doing nothing (`marked_element_counts`); no margin, and the margin by the line alone (`tight_lines_count_by_font_size`); trailing spaces left out; a box inside another taking a place; a NaN apart from everything; a faded secret left out; the first canvas text alone; `Text::sensitive` ignored (2 tests); the opacity not handed over (4 tests); no fade with the feature off (2 tests).

**Verify** (a copy of HEAD eb8c78c4 with this task's files and task 7's frozen render tree; a target folder of its own, no debug info):

- `cargo test`, with the feature off and on: `framebind-core` `ok. 1319 passed; 0 failed` and `ok. 1347 passed; 0 failed`; `framebind-test` every line `ok`; `framebind-widgets` `ok. 1382 passed; 0 failed` both times; `framebind-render` `ok. 1298 passed; 0 failed; 5 ignored` both times; `public_api` of core, widgets and render `ok`.
- Clippy `-D warnings --all-targets` on core, test, render and widgets, the function limits on core, render and widgets, and `cargo doc` on the three, each with the feature off and on: exit 0. The NDK clippy line and the function limits on the NDK line: exit 0.
- In the shared tree `element_keeps_its_glass_apart` fails at 1,760 bytes: another lane's `Element::menu_keys` is inline there.
- Not run: the gallery's tests, steps 3a, 3b, 4b and 9.

### Task 7 (2026-12-17)

Built on HEAD 72cac05c and after, with task 3's lines in the same tree; not reviewed, not committed. No backend runs the pass: Metal and Vulkan draw each surface as its fallback quad, as before, and so does `testing::reference::render`.

**What was built.**

- **`surface_px`** (`shaders/common.wgsl`). The four `*_position.wgsl` shaders, `line.wgsl` and `glass.wgsl` read the fragment's position through it, once each. In the main pass it returns the position and reads no push constant. The replica's twin is `SurfacePx` (`testing/reference/shaders.rs`): the rasteriser (`raster::for_each_fragment`) hands every position replica the position it returns.
- **The push block is 48 bytes** (GP13 b): the 32 of before, then `surface_origin` (two `f32`), `surface_scale` and a reserved word. E10's three reserved words are where they were. The main pass pushes zeros on Metal and nothing more on Vulkan.
- **The backdrop variants** (`shaders/backdrop.rs`, beside `compose.rs` and `msl.rs`): each is its main-pass shader's text with the two maps replaced, on the Vulkan prelude and on Metal's y-flipped one alike. A missing or doubled match fails the build. `GlassSurface::surface_map()` gives the two numbers for a surface: the scale 2, and the surface position of the target's corner, `2 * (origin_half - region)`.
- **`glass.wgsl`**, its replica `testing/reference/glass/composite.rs`, and the pass on the CPU, `testing/reference/glass/pass.rs`: `render_glass(scene, clear, surface, atlases) -> Image` carries out `GlassPlan::steps` on one packed target a layer (each draw scissored to its region, each tap and read clamped to it, each level rounded as its 8-bit target stores it), then draws the main pass with the placed surfaces composited.
- **The instance** is 208 bytes with 14 attributes. New: the fifth stop, `highlight_width_px`, `color_factor` (the scene's darken) and `backdrop_origin` (the half-size texel at the region's corner, two 16-bit halves). `GlassPlan::place` writes the last with the region.
- **Vulkan's words and Metal's text** of the eight shaders: `src/shaders/glass.rs` (`BLUR_DOWN`, `BLUR_UP`, `GLASS`, `BACKDROP`) and `metal/glass.rs` (`GLASS_MSL`, `BACKDROP_MSL`), in builds with the `glass` feature. A test makes a Metal pipeline of each.

**Where the plan did not fit, and what was decided.**

1. **The composite could not find its place.** The region alone does not say which surface pixel its corner is (a reach is cut at the surface's edge, so it is not centred on the bounds). Hence `backdrop_origin`.
2. **The highlight** (the coordinator, 2026-12-17): five stops, as 8.7 gives them (white 0.95 at 0, 0.30 at 22%, 0 at 45% and 78%, 0.30 at 100%; dark 0.42 and 0.07 in the same places), and a width of its own. Both are public fields of `scene::Glass`, with core's `GlassStyle::in_px` changed in the same edit. `highlight_width_px` is checked by the rule of every other length of `Glass`: a NaN drops the push, a negative width is 0, and an infinite one is `MAX_GLASS_BAND_PX`. The coordinator's message said all three become 0; the scene treats no other length so, and core already turns a NaN into 0 before it.
3. **The distance functions are in `rounded_rect.wgsl`, not `common.wgsl`.** naga writes an unused function into every shader's words, which is why `clamp.wgsl` is a file of its own. The three quad shaders lost their copies, so the tests that held the copies equal now check that none defines a second.
4. **A glyph in a backdrop reads its atlas through the linear sampler.** A target pixel's centre maps to the corner between four surface pixels, and so, for an unscaled glyph, between four texels. The nearest sampler has four equally near texels there and rounding picks one, so a GPU and the reference could differ by a whole texel. The linear read is the mean of the four, which is what a half-size pixel holds.
5. **The light is darkened.** The white of the rim, the specular line and the glow is multiplied by the scene's darken; without it a bar on a dimmed page keeps a bright edge. The backdrop needs nothing: it is drawn from darkened instances. One limit: the dark style's contrast lifts black toward grey whatever the darken, so a dark glass dims a little less than the page around it.
6. **The glass is opaque where it covers.** Its colour holds the backdrop already, so its alpha is the coverage. Under a translucent clear colour it shows the backdrop as over black; whether any app clears to one was not checked.
7. **The depth is held at 0 on the antialiased fringe**, so the bend never passes `lens_px`: the reach and the secret rule count on that. A lens of 0 (the Blur material) bends nothing, where the plan's formula divides 0 by 0.
8. **The order over the tint:** glow, specular line, border, rim highlight. The specular line is a band of full strength weighted by the normal's dot with the light, so 0.71 of its alpha along the top and left edges and all of it at the top left corner. The glow falls with the square of the distance left.
9. **The lens reads inward**, by two lens widths at the edge (corrected in fix round 1; it read outward when this was first built, as the plan then said).
10. **The half-size footprint holds** (task 6's question): a glyph now reads the four texels around its point, one surface px to each side, so `HALF_TEXEL_FOOTPRINT_PX` stays 1. `half_size_draws_keep_their_footprint` checks it with the pass's own draws for a line's cap, a scaled glyph and a quad between pixels.

**The words that were recorded again.** `existing_spirv_words_are_unchanged` and `the_clamped_and_opaque_words_are_unchanged` pin the SPIR-V of 15 shaders, not an image. The grown block alone moves all 15 (checked with only that change on the old crate), as it did when it grew from 16 to 32. With it came `surface_px`, which naga writes into every module: the four position shaders and `line` call it once, the others never. The quads' two functions come from `rounded_rect.wgsl` with the same text. `screenshots/reference/scene-set.txt` is untouched.

**Failing first.** The tests on the old code failed to build: `could not compile framebind-render (lib test) due to 46 previous errors`, among them `unresolved import crate::testing::reference::glass::composite`, `unresolved import crate::testing::reference::shaders::SurfacePx`, `unresolved import crate::draw_plan::glass::SurfaceMap`, `unresolved import super::super::pass` and `can't compare [f32; 4] with [{float}; 5]`. With the code in, one new test failed on its own arithmetic (`lens_pulls_content_from_beyond_edge` expected red where the lens reads the colours' border), and the two word tables and the public list failed on the change.

**Recorded breaks** (in a scratch copy unless named, each undone at once; the first is the plan's).

- **`surface_px` scaled by 2 in the main pass.** In the replica: `138 passed; 66 failed`, every comparison of Metal with the reference among them (`darkened primitives: 2014 pixels differ by more than 4 levels, the largest difference is 186`). In the gallery, in the shared tree and undone at once: `81 passed; 6 failed`, `every_scene_frame_matches_its_golden_hash` with `168 differ from scene-set.txt` (of 172; the other four are the empty calibration frames, which only clear), the Poco's Metal bound with `84 frames are outside the bound`. In `common.wgsl` alone the build refuses it (`common.wgsl must hold this text exactly once and unchanged`); with the expected text changed too, `111 passed; 14 failed` (`nearest glyphs: 232 pixels differ by more than 4 levels`).
- **The backdrop draws not scissored**, and **the composite's read not clamped:** `glass_never_samples_outside_subrect`, `at 0`, `left: [20, 40, 220, 255]`, `right: [230, 20, 20, 255]` for both, each in its own arrangement of the two surfaces. The first version of the test passed the second break.
- **The blur's taps clamped to the level, not the place:** `a_packed_place_blurs_as_alone`, `left: [45, 3, 45, 74]`, `right: [6, 7, 2, 255]`.
- **A glyph read by the nearest sampler:** `a_glyph_under_glass_is_its_mean`, `at 20`, `left: 0`, `right: 188`.
- **The lens inward:** `lens_pulls_content_from_beyond_edge`, `nothing_past_the_reach_shows` and the fringe test. **Half as wide again:** `bend_stays_within_the_lens`, `left: 0.75`, `right: 0.5`. **The depth not held at 0:** `the_fringe_reads_within_the_lens`, `read at NaN`. **No guard for a lens of 0:** 8 tests, `left: NaN`, `right: 0.0`.
- **The highlight's axis turned round:** `highlight_strongest_at_top_left`. **A band measured from the pixel:** `light_and_border_draw_in_their_bands`, `half covered, and black`, `left: 173`, `right: 0`. **The light not darkened:** `darken_dims_the_light`, `243 and 243`.
- **The place's origin not written:** `backdrop_of_names_the_region`, `left: 0`, `right: 20054016`. **The map without the place:** `the_plans_map_places_the_region`, `left: [400.0, 612.0]`, `right: [0.0, 612.0]`.
- **The backdrop's map with a scale of 1**, and **its `to_clip` without the scale:** `backdrop_prelude_maps_subrect`. **A half-size sample 6 px off:** 7 tests, `half_size_draws_keep_their_footprint` and `nothing_past_the_reach_shows` among them. **Earlier glass left out of a backdrop:** `glass_shows_earlier_glass_as_its_fallback`, `left: [0, 0, 0, 255]`, `right: [230, 20, 20, 255]`, and two of the plan's own tests.
- **A corner's normal taken from one axis:** `normal_is_the_distance_gradient`, `[0.0, -1.0] against [-0.64593506, -0.7633743]`. **The saturation in linear light:** 6 tests, `neutral_filters_leave_the_colour` first. **The fifth stop not read:** `highlight_strongest_at_top_left`. **A NaN rim width kept:** `nan_glass_is_dropped`, `field 12 kept`.
- **The shader's text apart from the replica's:** `glass_replica_matches_the_shader_source`. **An interpolated output in a backdrop variant:** `a_backdrop_variant_draws_its_bases_instances`. **The vertex layout one attribute short**, and **the fragment entry point renamed:** `glass_pipelines_build_from_msl`, `the pipeline: Device(2)` for the first.
- **The pass never drawn**, **an edited map not refused**, **a main-pass fragment stage that reads the push block** and **two vertex inputs swapped** each fail their test.

**For task 8.**

- `render_glass` is `pub(crate)` and built for the tests only. The gallery draws the scenes from outside the crate, so task 8 makes it public and widens the gates to `any(test, feature = "glass")`: `testing/reference/glass/mod.rs` and its files, `SurfacePx::Backdrop`, `Target::draw_backdrop_of` and the re-export of `level_region`. The gallery's tests run with the feature off, so they turn it on or the function loses its gate.
- A scene's golden line can hold both images: `render` (the fallback) and `render_glass`.
- What is thinner than two pixels keeps its weight at every scroll position (fix round 1). What is left for "scrolled 1 px down" to show: a quad's edge moves by 0 or 2 px for each pixel of scroll, in turn.

**For task 9 (Metal).**

- A backdrop draw: the variant's pipeline on `RGBA8Unorm_sRGB`, the instance's own layout, `setVertexBytes` **and** `setFragmentBytes` of the same push block at `PUSH_BUFFER` (the variants' fragment stages read it), with `viewport` the target texture's size and `surface_origin` and `surface_scale` from `surface_map()`, and the scissor at `GlassSurface::region`.
- The glass draw: `GLASS_MSL` with `GLASS_LAYOUT`, `atlas_size` the size of the texture bound, not of `GlassLayer::target` (they differ when textures grow in steps), the target at texture slot 0 and the linear sampler at slot 1. Its vertex stage alone reads the push block.
- The blur's `region` on level `n` is `level_region(region, n)`, for the pass's source; the passes draw to the same of their target. A packed region blurs to the bytes it has alone (`a_packed_place_blurs_as_alone`).
- The composite reads level 0, and a surface of one level (no blur) has only its drawn backdrop there: the reference blurs level 0 in place. `metal/glass.rs`'s `BlurTargets` writes the last up pass to an output texture of its own with the load action "don't care", so for a packed target that pass writes the blurred regions back to level 0, or copies the one-level ones.
- The lens reads at any fraction of a texel, so the composite's weights are the GPU's 8-bit ones, not exact as the blur's are; and `pow` has its own last bits. Both are under the bound by reasoning, measured by no run: the first glass frame against `render_glass` is the check. No edge at a whole pixel lies on a sample (fix round 1).
- `instances::sequence_offset` for a placed `GlassInstance` is byte 200.

**For task 11 (Vulkan).** The backdrop pipelines' push range covers `VERTEX | FRAGMENT`; the main pipelines keep `VERTEX` (no main-pass fragment stage reads the block; a test checks each). The glass pipeline takes the atlas set's layout: the target at binding 0, the linear sampler at 2. The range is 48 bytes for every layout already.

**Pictures.** Light and dark, 1,200 x 700 px at 2x, the three materials over a photo-like picture, text and stripes, from `render_glass`: `.superpowers/sdd/scratch/glass-pictures/light.png` and `dark.png`. `source/` beside them holds the test that draws them, its inputs and how to run it; none of it is in the repository. The values they are drawn with are in fix round 1.

**What the pictures show, checked.**

- **The dark band at the top of the light Clear bar was the lens** reading the hills above the bar, outward. Fix round 1 turned it inward.
- **Blur has no rim because its values say so:** "the blur and the tint, no lens, no highlight band". The pictures also set its specular line and its glow to 0, which reads "highlight band" as all of the light at the edge; its border stays. The shader draws what the values hold.

**What linear blending does to the tints (GP9).** 8.7's alphas were read off a CSS mock-up, which blends encoded values. In linear light a light tint is stronger, most over dark content, and a dark tint weaker, most over light content. Levels of 255 drawn over a grey backdrop, the mock-up's level after "not", and in brackets the alpha that would give it:

| Tint | over 0 | over 128 | over 255 |
| --- | --- | --- | --- |
| light bar, 255 at 0.24 | 134 not 61 (0.05) | 170 not 158 (0.16) | the same |
| light sheet, 255 at 0.58 | 200 not 148 (0.30) | 214 not 202 (0.48) | the same |
| light panel, 226 at 0.50 | 166 not 113 (0.22) | 186 not 177 (0.41) | 241 not 240 (0.52) |
| dark bar, 40 at 0.16 | 11 not 6 (0.09) | 119 not 114 (0.25) | 237 not 221 (0.29) |
| dark sheet, 30 at 0.56 | 21 not 17 (0.43) | 90 not 73 (0.74) | 178 not 129 (0.79) |
| dark panel, 46 at 0.45 | 29 not 21 (0.27) | 101 not 91 (0.59) | 198 not 161 (0.66) |
| light glow, 255 at 0.45 | 179 not 115 (0.17) | 199 not 185 (0.35) | the same |
| dark glow, 255 at 0.12 | 97 not 31 (0.01) | 151 not 143 (0.08) | the same |

No one alpha gives the mock-up's level over every backdrop. So tasks 5 and 12 set each tint, and the light's alphas with them, from the drawn result and not from 8.7's number.

**Verify** (shared tree, through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`; HEAD c2accefd, then d5986673, with other sessions' uncommitted changes):

- `cargo test -p framebind-render`, with the feature off and on: `ok. 1272 passed; 0 failed; 5 ignored`, then `ok. 7 passed` (public API), `ok. 26 passed` (shader layout), `ok. 2 passed`, `ok. 1 passed`. One run between failed to build (`couldn't read .../out/glass.frag.spv: No such file or directory`): a scratch copy of the tree had built into the shared `target/` and overwritten its artifacts. After that copy was stopped and every crate's `lib.rs` touched, so that cargo built them again, render with the feature on, core, look-glass, the gallery, step 3b and the host clippy were run once more; the numbers here are those runs'.
- `cargo test -p framebind-core -p framebind-look-glass`: every line `ok` (core `1333 passed`).
- `cargo test -p framebind-gallery`: `FAILED. 529 passed; 1 failed; 2 ignored`. Every golden hash passed, and `screenshots/` is untouched. The failure is a pinned heap count, `retap_pop_costs_its_pinned_count` (`left: 7108`, `right: 7105`), the same in every run, the one after the clean rebuild too. Its cause is not known: by reading, this task adds no heap operation on the UI thread, and the tree holds other sessions' uncommitted widgets changes; a run on HEAD alone was tried and did not build, and the pin was left alone.
- Step 3a: `ok. 1 passed`. Step 3b: `ok. 1 passed`, 20.71 s.
- Clippy, exit 0 each: render alone with `--all-targets` on the host, `aarch64-apple-ios-macabi` and the NDK with the feature off and on, and on `aarch64-apple-ios` with it on; the lib alone, off and on; step 4's NDK line and step 4b's two Windows lines and its Linux line, as `AGENTS.md` gives them.
- Step 4a's two lines for the function limits, as `AGENTS.md` gives them, `cargo doc` for render (off and on), `rustfmt --check` on render and the two core files: exit 0. `check-size.sh`: `file sizes: ok`. `check-doc-facts.sh`: `268 rows, 335 constants agree`. `check-target-deps.sh`: exit 0.
- Not run: the workspace's clippy and tests, step 4b's function limits, steps 6 to 9. No GPU has drawn with the new shaders: a test makes their Metal pipelines, and no more.

#### Fix round 1 (2026-12-17)

The review's result was "needs fixes". HEAD d5986673, with other sessions' uncommitted changes. Not committed.

**I1. The lens reads inward and mirrors.** The maintainer's capture of macOS's glass at its clearest end (dark, 2x) was measured row by row: at depth `d` under a straight edge the glass shows what lies `d + 27 (1 - d / 13.5)^2` px in. So `bend = LENS_BEND * lens_px * (1 - d / lens_px)^2` along the inward normal, with `LENS_BEND` 2 and `lens_px` the 13.5. The constant is in `src/glass/mod.rs` with the table, and in `glass.wgsl`; `lens_bend_is_one_number` keeps them equal. Against the whole-row table the formula is off by 0.42 px rms and 0.7 px at most.

- `glass_lens_px` (`scene/glass.rs`) holds the lens to a quarter of the shorter side: at the edge the sample moves two lens widths, so no pixel reads past the middle. The instance and the reach both use it.
- **The reach** (the secret rule rests on it) is the visible part, grown by `LENS_BEND * glass_lens_px` and cut to the bounds, then grown by `reach_px(plan)`. A whole surface's reach no longer grows with the lens. Where a clip hides a part, the rim still reads under the hidden part, and the reach still covers it: `lens_reads_under_the_clip`, `rim_shows_what_the_clip_hides`, and in core `secret_under_hidden_glass_counts`, with a secret at the last px of the reach and one px past it.

**I2, I3. Odd sizes and odd edges.** A target pixel draws at the centre of the first of its four surface pixels (`2n + 0.5`, `SAMPLE_SHIFT_PX`), not at the corner between them, and the composite adds the quarter texel back. An opaque edge on a whole pixel is then never half covered, so shapes that meet leave no seam, and an odd surface's last column is drawn. Taken alone this loses a 1 px divider on every second row, so the backdrop variants keep what is thin: a quad or a line under 2 px is widened to 2 and faded by its share, and a glyph draws the mean of the four pixels.

**The reach's margins still hold** (`HALF_TEXEL_FOOTPRINT_PX` 1, `COMPOSITE_READ_PX` 2), though a thin shape is now drawn wider than it is. A read centred at `c` takes the target pixels whose corner lies within 2.5 px before it and 1.5 px after it, and a shape `w` px thick is drawn in the pixel that holds its middle, so a shape it shows begins less than `3.5 - w / 2` px past `c`; the last visible pixel's centre is half a pixel inside the edge, so less than 3 px past the edge. `thin_shapes_keep_the_footprint` draws quads of 0.25 to 1.75 px and lines at the reach on each side of the glass, at every quarter pixel, with no lens, with one, and with a clip: none shows.

What is left, in numbers:

- An edge is drawn up to half a px off its place. While content scrolls by 1 px a frame, an edge under glass moves 0 and 2 px in turn. A 3 px bar is one or two target pixels thick in turn.
- Two opaque shapes under 2 px thick that meet let a quarter of what is behind them through.
- Both show only where the blur is 0 or near it. Drawing the backdrop of an unblurred surface at full size would remove both; it is not planned.

**I4. A test for each of the seven guards,** in `testing/reference/glass/tests/pass.rs`.

**Failing first.** The new `pass.rs` on the code before this round: `16 passed; 9 failed`.

| Test | Printed |
| --- | --- |
| `lens_mirrors_what_lies_further_in` | `2.5 px in, the rim reads 33 px in`, `left: [0, 220, 0, 255]`, `right: [20, 40, 220, 255]` |
| `thin_surface_has_no_seam` | `... 89, 91, 107, 109 ...` where each row may step by 2 |
| `rim_shows_what_the_clip_hides` | `Rect { x: 25.0, y: 15.0, w: 36.0, h: 130.0 }` |
| `nothing_past_the_reach_shows` | `blur 0, lens 9: past 3` |
| `glass_never_samples_outside_subrect` | `the first place ends where the second starts`, `left: 65`, `right: 72` |
| `odd_surface_shows_no_clear_colour` | `blur 0 at (400, 250)`, `left: [137, 137, 137, 255]`, `right: [255, 255, 255, 255]` |
| `shapes_that_meet_leave_no_seam` | `meeting at 101`, `left: Some(99)`, `right: None` |
| `one_pixel_scroll_changes_glass_no_more` | `0 at 22: 81 for Some(0)` |
| `a_divider_keeps_its_weight` | `line false, across false, at 60: 0` |

**Recorded breaks,** each in a scratch copy, the `glass` tests of render:

| Break | Fails |
| --- | --- |
| The lens outward | `lens_mirrors_what_lies_further_in`, `rim_shows_what_the_clip_hides`, `the_fringe_reads_within_the_lens` (`read at 23.599998`) |
| `LENS_BEND` 1 | 8 tests, `lens_follows_the_measured_rows` among them |
| `LENS_BEND` 2.5 in the shader alone | `lens_bend_is_one_number` |
| The lens not held to a quarter | `thin_surface_has_no_seam` (`115, 114, 85, 84`), `instance_holds_the_lens_to_a_quarter` (`left: 36.0`, `right: 10.0`), `lens_reads_under_the_clip` |
| The reach without the lens | `lens_reads_under_the_clip` (`left: [.., 8.0, ..]`, `right: [.., 20.0, ..]`), `rim_shows_what_the_clip_hides`; in core `secret_under_hidden_glass_counts`, `the last px of the reach` |
| The lens's read not cut to the bounds | 9 tests |
| The sample at the corner between the pixels | 7 tests, the odd surface, the seam, the scroll and the divider among them |
| The quarter texel not added back | `the_fringe_reads_within_the_lens`, `read at 55.1` |
| A thin quad, then a thin line, drawn as it is | `a_divider_keeps_its_weight`, `at 61: 0` and `at 60: 0.49970204` |
| The shader's text of the thin line changed | `thin_shapes_match_their_replicas` |
| A thin quad one pixel off | `a_divider_keeps_its_weight`, `middle 62.499996` for a line at 61.5 |
| A line not moved back by its half pixel | `a_divider_keeps_its_weight`, `most 0.25015837` (one target pixel's 0.5 wanted) |
| A thin quad of negative size coloured | `a_quad_of_no_size_stays_invisible`, `left: [-2.0, ..]`, `right: [0.0, ..]` |
| A small glyph not held to its source | `a_small_glyph_keeps_to_its_source`, `at 20.75` |
| A glyph drawn over its own rectangle | `a_glyph_keeps_its_edge_columns`, `at 21: 7.008874` (8 px of light wanted). No test failed at first, so this one was added. |
| The glass's clip not tested | `glass_draws_inside_its_clip`, `left: 6000`, `right: 600` |
| A colour glyph by the nearest sampler | `a_colour_glyph_under_glass_is_its_mean`, `at 20: 255` |
| One radius for every corner | `each_corner_takes_its_own_radius`, `0: 3 for 0` |
| The glow, then the specular line, not darkened | `darken_dims_the_glow`, `154 and 154`; `darken_dims_the_specular_line`, `214 and 214` |
| The border over the rim | `border_draws_before_the_rim`, `left: 0`, `right: 255` |
| A shadow 8 px off its place in the backdrop | `a_shadow_under_glass_keeps_its_place`, `[243, ..] for [254, ..]` |
| The composite's read not clamped; the draws not scissored | `glass_never_samples_outside_subrect`, each |

**Minor.** M1 and M2: the doc of `PUSH_CONSTANT_BYTES` and the comment in `common.wgsl`. M3: `docs/architecture.md` and the CHANGELOG. M4 is in task 12's text. What the review found missing for tasks 9 and 11 is in their texts.

**The clear material,** measured 2026-12-17 from the maintainer's capture (dark, clearest end; design 8.7 has the same): blur 0.5 dp; tint (53, 52, 50) at 0.785 in linear light; lens 6.75 dp; one rim line of 1 dp at about 0.04; glow about 0.006 over 7 dp; no specular line; saturation and lift 1. A blur of 0.5 dp gives `LevelPlan::NONE`, at 2x and at 3x: no blur pass, the half-size copy alone. The lightest plan that blurs has a sigma of about 2.6 dp at 2x, so there is no step between.

**The pictures** are drawn again: `light.png`, `dark.png` and `clear-against-apple.png`, the capture's scene rebuilt with our glass above Apple's, 3 times its size. The text behind Clear can be read, and the mirrored pieces at the rims lie where Apple's do. The two differ at the rim. On the search capsule Apple's line is at level 77 to 81 at the top and the bottom and 52 to 55 at its right end, where the inside is 50; ours is at 76 all round. Apple's glow is there too at the top and the bottom only: 58, 56, 55, 54 going in, ours 51, 50. The rim's five stops run along one diagonal axis, so they cannot draw "top and bottom, not the sides". Task 12 decides whether that needs another axis. Values by eye, until captures come: light Clear is white at 0.30 with a rim of 0.25; Regular's tint is white at 0.16 in light, and its glow 0.07 in light and 0.03 in dark.

**Core.** `GLASS`'s reach numbers in `src/tests/glass.rs` follow the inward lens: one pixel inside the reach falls back, one outside keeps the glass. `glass_visual_pushes_one_glass` reads a lens of 20 px for 24, a quarter of its 80 px side. The rustdoc of `Visual::glass` and `GlassStyle::lens_dp` says what the lens reads.

**The second step: `Glass::opacity`** (from task 3's review: a bar that fades in showed its full blur in its first frame). The shader multiplies the finished premultiplied colour and the coverage by it, so the glass is drawn over the sharp content as one faded layer; the fallback quad's fill and border fade by it. It is held to 0..1, NaN drops the push, and so does 0, and then `Scene::glass_reach` gives `None`.

- **What it costs.** The 208-byte instance had no free float: it is 224 bytes (the size stays a multiple of 16, with 12 spare), and takes 15 of the 16 vertex attributes and one more flat output. The paint-order number stays at byte 200.
- **At 1.0 no bit changes:** the three pictures drawn before and after the field are the same bytes. `half_opaque_glass_is_half_of_each` holds each pixel at 0.5 to half the whole glass and half the stripes in linear light, within 1 level.
- Core passes the element's opacity in it and leaves the colours unfaded (task 3's part); a colour faded there as well would fade twice.
- **A surface thinner than its bend:** 20 px high with a bend of 27 px asked for. `glass_thinner_than_its_bend_reads_itself`: no red from past either edge, and each row shows the row the held lens says.

| Break | Fails |
| --- | --- |
| The opacity not read; the colour faded and not the coverage | `half_opaque_glass_is_half_of_each`, `(48, 40): 67`; `(45, 40): 25` |
| An opacity of 0 pushed | `glass_of_no_opacity_is_dropped` |
| The opacity not held to 1 | `hostile_glass_values_are_clamped`, `left: inf`, `right: 1.0` |
| The fallback not faded | `the_fallback_fades_by_the_opacity`, `left: Rgba(240, 240, 240, 255)`, `right: Rgba(240, 240, 240, 128)` |
| A thin surface with its whole lens | `glass_thinner_than_its_bend_reads_itself`, `row 0: no red`, `left: (230, 20)` |

**Verify** (shared tree, through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, debug info off; other sessions' uncommitted changes in it). The whole list ran after the first step with every command at exit 0, and again after the second:

- `cargo test -p framebind-render`, with the feature off and on: `ok. 1298 passed; 0 failed; 5 ignored`, then `ok. 7 passed` (public API), `ok. 26 passed` (shader layout), `ok. 2 passed`, `ok. 1 passed`. Run once more after the last edits, which were comments.
- `cargo test -p framebind-core`, off and on: `ok. 1326 passed` and `ok. 1354 passed`. `the_public_surface_is_recorded` fails in the second list: `added: ["glass_secrets.rs: BuildCx::mark_secret"]`, task 3's work in progress at the time, not recorded yet. It passed in the first list.
- `cargo test -p framebind-look-glass` and `glass_heap` (the feature on): `ok`. `cargo test -p framebind-gallery`: `ok. 529 passed; 0 failed; 2 ignored`; no golden changed. `retap_pop_costs_its_pinned_count`, which failed in this task's first verify, passes in both lists; nothing here was done for it.
- Step 3a: `ok. 1 passed`. Step 3b: `ok. 1 passed`, 20.78 s.
- Exit 0 each: clippy on render and core with `--all-targets` (off and on) and on render's lib alone (off and on); step 4's NDK line, and render on the NDK with the feature on; step 4b's two Windows lines and its Linux line; step 4a's two lines, and render's with the feature on; render on `aarch64-apple-ios-macabi` and `aarch64-apple-ios` with it on; `cargo doc` for render and core (off and on); `rustfmt --check` on render. `check-size.sh`: `file sizes: ok`. `check-doc-facts.sh`: `268 rows, 335 constants agree`. `check-target-deps.sh`: exit 0.
- Not run: the workspace's clippy and tests, step 4b's function limits, steps 6 to 9. No GPU has drawn with the new shaders: a test makes their Metal pipelines, and no more.

### Task 8 (2026-12-17)

**What is there.** Four scenes and two calibration scenes, each at both sizes in both themes: 14 frames, 56 images.

| Scene | Frames | What it covers |
| --- | --- | --- |
| S10 Glass bars | "scrolled", "scrolled 1 px down", "top", "spinner only" | S6's card feed under a full-width top bar behind the status bar, a floating tab bar and a 44 dp button: one layer of three surfaces; the spinner's step keeps the backdrop, a scroll does not |
| S11 Glass sheet | "half way", "settled" | a 480 dp sheet of the sheet tier over S3's page: the deepest level plan |
| S12 Glass materials | "regular", "clear", "blur", "reduce transparency" | one material on three bars, over a picture, a paragraph and stripes |
| S13 Glass fallback | "five layers", "over a secret" | a fifth layer, and a top bar over a password field: both are drawn solid |
| Calibration: glass | one | 200 x 120 dp, radius 24, over a checker |
| Calibration: glass lens | one | a 44 dp capsule over 1 px stripes and two lines of text |

They are in `scene_set/glass/` and built from core's `Visual::glass`. Every number of the glass is in one file, `scene_set/glass/material.rs`; a capture that replaces one changes that file and one golden run.

**The golden lines.** 196 new ones (56 `image`, 28 `cost`, 112 `modelled`) and no existing data line changed; one sentence of the header comment grew. An `image` line of a frame with glass has `hash`, the frame with each surface as its solid fallback (every renderer that does not run the pass), and after `hidden_writes` a field `glass_hash`, the frame with the pass run (`render_glass`). A `cost` line of such a frame has `glass.*` fields, and its `modelled` lines end in `glass=unweighted`.

**Which commands have the feature on.** `framebind-gallery` has `framebind-core` with `glass` as a dev-dependency, so every test and `--all-targets` build of the gallery runs with it, and so does a workspace build with it: `cargo test -p framebind-gallery` and `cargo test --workspace` both compare `glass_hash`. The gallery's library alone (`cargo build -p framebind-gallery`) has it off. In no run is a `glass_hash` missing: a frame with glass whose line has none fails.

**Against the plan's text.**

- The bars lie over S6's feed and not S2's, since the plan's own "spinner only" frame needs its spinner. "scrolled" comes first, because a spinner's pending step would be drawn by the next scroll.
- `fallback_frame_equals_solid_scene` compares every glass scene with the same scene built of solid boxes, not the bars scene in a Reduce Transparency style: the maintainer's G3 b keeps the pass running for Reduce Transparency, which has a frame of its own in S12.
- S12 is added (the coordinator, 2026-12-17): Clear is judged by whether the paragraph can be read through it. `text_is_read_through_clear_glass_only` holds the contrast under the bar to 40 levels or more through Clear and to under a third of that through the three others.
- S13's secret frame holds the bar to its fallback colour, pixel for pixel, with the pass run and without it.
- The checker is one ground and 442 squares, and the stripes are lines, so that neither trips the gate on the opaque path's draw runs.

**The values.** Dark Regular: 8.7's. Dark Clear: measured (8.7). Estimates until a capture: light Regular's tint 0.16 (bar) and 0.40 (sheet) with a glow of 0.07; light Clear, white at 0.30 with a rim of 0.25; Reduce Transparency, blur 28 dp under a tint of 0.80 (light) and 0.85 (dark), no lens and no light. Dark Regular's glow is 0.03 where 8.7 has 0.12, for the same reason as the light one: 8.7's numbers are from a mock-up that blends sRGB values.

**Public names** of `testing::reference`: `render_glass`, `GlassFrames` (the plans of frames that follow one another, with the keys kept as a backend keeps them) and `GlassFrame` (its counts). They exist in tests and with `glass`.

**Recorded breaks,** each in a scratch copy:

| Break | Fails |
| --- | --- |
| `MAX_GLASS_LAYERS` 5 | `the_fifth_layer_is_drawn_solid`, `left: (5, 5, 0)`, `right: (4, 4, 1)` |
| Core pushes no `fallback_only` | `nothing_shows_through_over_a_secret`, `left: (3, 0)`, `right: (2, 1)` |
| The button in reach of the tab bar | `spinner_frame_reuses_backdrop`, `(2, 0, 3, 0)` for `(1, 0, 3, 0)` |
| The fallback quad without its border | `fallback_frame_equals_solid_scene` |
| Clear with Regular's blur | `text_is_read_through_clear_glass_only`, `[4, 3, 4, 0]`; `each_material_has_values_of_its_own`; `a_frame_after_another_plans_the_same_glass` |
| Blur keeps the lens | `each_material_has_values_of_its_own` |
| The sheet falls as it is raised | `the_sheet_rises_to_its_height`; `fallback_frame_equals_solid_scene` |
| The calibration pane with corners of 20 | `calibration_scenes_hold_one_class_each` |
| `glass_hash` taken from the image without the pass | `every_scene_frame_matches_its_golden_hash`, `56 differ` |
| No `glass_hash` measured | the same test, and `every_scene_has_a_modelled_cost`, `112 differ` |
| `GlassFrames` keeps no keys; takes no note of an upload; counts a fallback as glass | `frames_tell_the_reused_layers` (both); `frames_count_the_fallback_surfaces` |

**For task 9.** `tests/scene_set/metal.rs`'s `reference_of` is the one place that says what Metal is compared with: `render` here, `render_glass` once Metal runs the pass. S13's fifth layer gives the warning `GlassLayersFull`, which `testing::metal::Renderer::draw` would return as an error.

**For task 12.** The two calibration scenes wait for the Poco; `weights.rs` gets the glass weight, and `UNWEIGHTED` in `golden/measured.rs` goes with it. The light values and dark Regular's glow wait for captures.

**Verify.** Shared tree, through `one-at-a-time.sh`, other sessions' uncommitted changes in it.

- `cargo test -p framebind-gallery`: `ok. 537 passed; 0 failed; 2 ignored`. The golden file against its state before: 196 data lines added, none changed or removed.
- `cargo test -p framebind-render`, off and on: `ok. 1300 passed; 0 failed; 5 ignored`; the public API list is regenerated (`ok. 7 passed`). `cargo test -p framebind-core --features glass`: `ok. 1421 passed`; its public API test fails on `App::menu_keys_wanted` and `BuildCx::on_menu_key`, another session's work in progress.
- Metal, which draws the fallbacks here: step 3b `ok. 1 passed`, 31.91 s; `metal_spread_by_scene`: `metal total | frames=228 frames_above=0`; the new frames differ by 1 or 2 levels at the most. `poco_frames_stay_within_the_metal_bound` alone: 18.16 s.
- Exit 0 each: clippy `--all-targets` on render, core and the gallery; on render and core with the feature on; on render's lib with it on; the NDK line, and render alone there with it off; both Windows targets and Linux for render and core, and render with it on; `aarch64-apple-ios` (render, host, apple, gallery-apple); render with the feature on for Mac Catalyst; the function limits on the host and the NDK; `cargo doc` off and on; `check-size.sh`; `check-doc-facts.sh` (`279 rows, 347 constants agree`); `check-target-deps.sh`.
- The Mac Catalyst line for `framebind-apple` fails on `accessibility/mapping/filter.rs:48`, `this lint expectation is unfulfilled`, another session's work in progress.

### Task 9 (2026-12-18)

**What is there.** Metal draws `Kind::Glass` as glass in a build with `framebind-render`'s `glass` feature. The whole scene set holds the bound against `render_glass`: 228 frames, none above 4 levels; the largest difference in a frame with glass is 3 levels (dark S10, S12 and S13), and 1 or 2 in the light ones, in S11 and in Clear.

| Part | Where |
| --- | --- |
| The form of a frame's glass, an input of the packer, the damage walk, the draw plan and the cost | `GlassForm` in `draw_plan/mod.rs`: `Fallback`, or `Pass(&GlassPlan)`. Vulkan gives `Fallback` at every call |
| The placed instances, in an array of their own in the ring | `PLACED_GLASS_ARRAY`, `ARRAYS` 9, `GlassForm::placed_instances`; the glass array still holds every surface's fallback quad, which a later surface's backdrop draws |
| The pass's state: plan, keys, targets, pipelines | `metal/glass/mod.rs`, `GlassPass` |
| A layer's target and its blur levels | `metal/glass/targets.rs`, `LayerTarget` |
| The backdrop and blur passes | `metal/glass/passes.rs` |
| A build without the feature | `metal/no_glass.rs` and `draw_plan/no_glass.rs`: the same names with nothing in them |

**Decisions.**

- **The atlas uploads of a frame that draws a backdrop go into the glass pass's command buffer,** because the backdrops sample the atlases and that buffer is committed first. Its time is then not reported as the glass pass's.
- **An event of its own** for that buffer: a slot is free when both its buffers are done, and an error of either is the frame's.
- **No ping and pong.** The plan's text asks for a half-size pair for each layer; one texture for each level is enough, since a pass reads one level and writes its neighbour. A pass clears the level it writes, but where a surface's blur turns round on that level: there it loads it (`Walk::turns_round`).
- **A secret:** in the frame where the set of `fallback_only` surfaces changes to another that is not empty, every target is zeroed and let go, not the layer's alone: what is still glass is blurred once more, and no case has to be told from another.
- **A target also goes when it is far too large:** a frame fills a target when it needs at least a quarter of it, and one that no frame fills for `GLASS_TARGET_IDLE_NS` goes. So a sheet's target does not stay for a bar.
- **The targets wait for no timer:** a screen at rest keeps them until a purge. This is the plan's own rule (no frame at rest).
- **The plan's bounds are no error of the test handle:** `testing::metal::Renderer::draw` returns the image of a frame with a fifth layer, as the reference draws it.
- **The cost of a surface drawn as glass** is one instance of 224 bytes in no class, with its areas in `FrameCost::glass`; a surface past a bound is priced as its fallback and not in `glass`.
- **The glass feature in the apps:** nothing to turn on. `framebind-gallery-apple`, `-android` and `-desktop` depend on `framebind-look-glass`, which turns it on; on Vulkan the form is `Fallback`, so nothing changes there. The pass adds 123,696 bytes to the release Mac app: its binary is 9,193,872 bytes, and 9,070,176 with the feature taken out of `framebind-look-glass`.

**Time on this Mac** (Apple M4, release, 1268 x 2756 px, `glass_gpu_time`, 12 rounds of 20 frames, run four times; the least of all runs, with the GPU at its highest clock, and in brackets the median, where it idles between frames at a lower one):

| Scene | Solid boxes | Glass, backdrop drawn again | Glass, backdrop kept |
| --- | --- | --- | --- |
| S10, three bars | 0.99 ms (3.9) | 1.25 ms, and 0.26 ms for the pass (5.5 and 0.8) | 1.22 ms (4.8) |
| S11, a sheet (replaced 2026-12-22, below) | — | — | — |

The frame's time holds the off-screen renderer's copy to its readback buffer in every column. A kept backdrop saves the pass; what is left is the surfaces in the main pass.

**Replaced 2026-12-22 (fix round, M2):** the first S11 row compared unlike frames ("drawn again" took the least of the half-raised and the settled sheet in turn, "kept" the settled one only). `glass_gpu_time` now draws every case on the settled frame, and "drawn again" forgets the backdrop keys before each frame (`testing::metal::Renderer::forget_glass_backdrops`). Measured twice on 2026-12-22 (least/median µs; the GPU stayed at a lower clock in both runs, other builds running, so every number is about four times the table's above and only the columns of one run compare): S10 solid 3839/3871, drawn again 5285/5461 (pass 785/801), kept 4792/4810; S11 solid 4759/4776, drawn again 8825/8982 (pass 1350/1364), kept 7774/7800; the second run within 0.2 %. **For task 12:** the settled sheet's steady composite costs kept − solid: 3.0 ms at that clock, about 0.6 ms scaled to the table's clock by the solid columns (0.96/4.76); the review's estimate was about 1 ms.

**The pictures,** drawn by the GPU (left or top) beside the reference: `.superpowers/sdd/scratch/glass-pictures/gpu-bars-0-{light,dark}.png`, `gpu-materials-{0,1}-{light,dark}.png` (Regular, Clear) and `gpu-clear-against-apple-{dark,light}.png`, the dark one with the maintainer's capture under both (GPU and reference differ by 1 level at the most). Light Regular over S6's white cards is nearly pure white: its brightness of 1.06 and its tint leave no mark there but the shadow and the edge line. Task 12 sets it from a capture.

**Recorded breaks,** each in a scratch copy, the tests of render:

| Break | Fails |
| --- | --- |
| The backdrop key ignored: every frame blurs | 8 tests, `unchanged_backdrop_encodes_no_pass` among them, `the same frame` |
| A key that never changes | 7 tests, `kept_backdrop_never_hides_a_moved_secret` and `glass_frames_match_the_reference` among them |
| A surface turned to its fallback keeps the targets | `a_fallback_for_a_secret_leaves_no_blur`, `texture 0 holds pixels` |
| Targets let go and not zeroed | the same test, `targets_released_after_idle`, `a_sheets_target_shrinks_to_a_bars` |
| The idle time never ends; a target far too large is kept; the keys outlive the idle targets | `targets_released_after_idle`, `a_sheets_target_shrinks_to_a_bars` |
| The purge keeps the targets | `purge_wipes_glass_targets`, `texture 0 holds pixels` |
| The drop does not zero them | `drop_clears_the_glass_targets` |
| A frame that failed trusts its keys | `a_failed_frame_trusts_no_target` |
| A slot does not wait for its glass buffer | `a_slot_waits_for_its_glass_buffer` |
| The uploads in the frame's own buffer | `every_kind_lies_under_glass`, `the largest 169` |
| The time of a frame with uploads reported | `glass_reports_its_gpu_time_and_reuse`, `Some(1052250)` |
| The level a blur turns round on is cleared | `surfaces_of_two_blurs_share_a_target`, `glass_frames_match_the_reference` |
| The backdrop's draws not scissored | `each_backdrop_stays_in_its_place`, `the largest 120`. No test failed at first, so this one was added. |
| The composite told another target size; the target cleared to nothing in place of the page | 3 and 11 tests |
| The pass ignores its switch | `glass_turned_off_draws_the_fallbacks`, `metal_report_cost_matches_vulkans` |
| The plan made anew each frame | `a_steady_frame_allocates_nothing_with_glass`, `left: (18, 18)` |
| A fifth layer is an error | `a_fifth_glass_layer_is_no_error` |

**For task 5 (widgets and the look).** A surface costs a share of the main pass at its full size each frame, kept backdrop or not. Content that changes under a bar each frame costs the pass too. Surfaces share a target, and so a key: one moving thing under any of them blurs all of that layer again.

**For task 10 (the budget, a weak GPU, the inactive window).** `GlassPass::set_on(false)` is the switch: every surface draws its fallback, the targets go after the idle time, and turning it on again trusts no kept backdrop. Nothing calls it outside the tests. `FrameReport::glass_gpu_ns` is measured only while the report is on (`Timing::take_glass_buffer`), so a budget needs the time taken without it. Metal's `GPUStartTime` depends on the GPU's clock: the same pass reads 0.26 ms and 0.8 ms (above), so a budget in time alone would switch glass off on an idle GPU.

**For task 11 (Vulkan).** The form, the array, the runs of a batch (`GlassForm::runs`) and `PipelineRef::Glass` are shared; Vulkan's `pipeline` returns a null handle for it, which no plan asks for while the form is `Fallback`. The damage walk hashes the placed instance when the form is `Pass` (`PLACED_GLASS_SEQUENCE`: byte 200 is not hashed), and `GlassPlan::grow_damage` has no caller but its tests. The depth frame draws every surface as its fallback quad.

**A full-size backdrop for an unblurred surface** (the maintainer saw jagged edges inside Clear, 2026-12-18: its blur of 0.5 dp has no pass, so what is under it is the half-size copy, one sample for four pixels, magnified). Metal's pass does not make it hard: it takes each surface's place, map and level plan from the glass plan, the map is bound for each surface, and no pass assumes a scale but the blur's, which an unblurred surface does not have. Half size is fixed in four other places, which change together: the plan (`BACKDROP_SCALE`, `surface_map`, `origin_half`, the packing and `MAX_BACKDROP_SIDE_PX`, which at full size would hold a surface of 4,096 px and not 8,192); the composite in `glass.wgsl` (`at * 0.5` and the quarter texel in `mapping`), which would read a scale from the instance (12 bytes are free); the backdrop variants (`shaders/backdrop.rs`), which widen what is thinner than two pixels and average a glyph's four pixels, both wrong at full size, so an unblurred surface would draw with the main pass's shaders moved by a map; and the reference's copies of all three. The cost is four times the backdrop's pixels and memory for that surface, with no blur. A surface that shows a sharp copy over a wide blur, as the captures of 2026-12-18 read, needs both of them: two places in the target, or a second texture for the composite.

**For task 12 (captures).** The maintainer calls this first glass a "cheap version of original" (2026-12-18). Captures of Apple's glass exist since that night (`.superpowers/sdd/2026-12-08-apple-look/apple-glass/README.md`). Light Regular (above), the rim (equal all round where Apple's is bright at the top and bottom), and the values marked as estimates in `material.rs`.

**Verify.** 2026-12-22, shared tree at `6b2e2d92`, then `e14cfd1a`, with uncommitted work, other sessions' changes in it.

- `cargo test -p framebind-render`, off and with `--features glass`: `ok. 1387 passed; 0 failed; 6 ignored` each; `--test public_api`: `ok. 7 passed`; `--release --features glass a_steady_`: `ok. 5 passed`.
- `cargo test -p framebind-gallery`: `FAILED. 568 passed; 1 failed`; the failure is `tab_form::retap_pop_costs_its_pinned_count`, `left: 5900`, `right: 7110`, another session's pinned count. Step 3b `every_frame_stays_within_the_metal_bound`: `ok. 1 passed`, 37.69 s; `metal_spread_by_scene`: `metal total | frames=228 frames_above=0 frames_above_off_tie=0`.
- Exit 0 each, clippy `--all-targets -- -D warnings`: render (with `glass`) and the gallery on the host; render and gallery-apple for `aarch64-apple-ios` and `aarch64-apple-ios-macabi`; render and gallery-android on the NDK line; on Linux, render, core and the gallery, and render with `glass` for `aarch64-unknown-linux-gnu`; both ways on render for `x86_64-pc-windows-msvc`.
- Exit 0 each: the function limits on render and the gallery, on render with `glass` and on the NDK line; `cargo doc` on render with `glass`; `cargo fmt --check` on render and the gallery; `check-size.sh` (`file sizes: ok`); `check-doc-facts.sh` (`322 rows, 404 constants agree`); `check-target-deps.sh`.
- `RUSTDOCFLAGS=-Dwarnings cargo doc -p framebind-render -p framebind-gallery --no-deps` fails on `unclosed HTML tag` `name` and `state` at `crates/framebind-gallery/src/images/hostile.rs:4`, not a file of this task. With `-Arustdoc::invalid_html_tags` added it exits 0.
- `scripts/build-apple.sh mac --check`: `ok check`, `bundle: target/apple/macos/Framebind Gallery.app`, exit 0.
- `scripts/build-apple.sh catalyst --check`: `ok check`, `bundle: target/apple/catalyst/Framebind Gallery.app`, exit 0.
- `glass_gpu_time` (release) measured again, least/median in µs. S10: solid 1009/1036; backdrop drawn again 1325/1349, pass 263/362; backdrop kept 1231/1260. S11: solid 969/1221; drawn again 1413/2036, pass 285/391; kept 1908/1943.

### Tasks 5 and 5b (2026-12-22)

- **The level does not go through the theme** (agreed with the coordinator, 2026-12-18). The theme carries the glass tokens; only bindings that paint glass read `Env::glass_level` (`ThemeSource::surface`), so a slider step reruns no binding without glass. `LookInput` gains `glass_material` (rare), not `glass_level` as the task proposed.
- **`GlassTokens` holds three whole styles**, not the seven-argument `new` with `with_*` copies: `clear`, `standard` and `tinted`, and `at(level)` mixes every number of the two neighbours (`GlassStyle::mix`), so the glass model can move the blur or the lens with the level without a new API. A breaking change of an unreleased crate, in `CHANGELOG.md`. Today's ends differ from the middle in the tint's alpha only; all values are estimates in `framebind-look-glass/src/tokens.rs`.
- **G3 b holds:** Reduce Transparency gives frosted glass at every level and material; Increase Contrast and power saving give opaque tokens, painted as a plain fill with no blur.
- **The control is on Home's Appearance card, not the Lab page** (the coordinator's brief of 2026-12-18): Regular / Clear / Blur, the Transparency slider (100 % the clearest) with its percentage, "Default" (two "Reset" buttons on one screen read alike), the line under Reduce Transparency, Increase Contrast or power saving, and a still sample. Task 5b's colourful page, floating bar and sheet button are not built: the sample stands for them.
- **Tests:** widgets `tests/surfaces.rs`, look-glass `tests/glass_surfaces.rs` (level and material on every glass role, the tinted end more opaque, Reduce Transparency still, a drawn bar following both without a rebuild, nothing at rest; on a Mac, a dialog over the glass bars draws every glass surface, so none passes a bound of the pass), gallery `tests/home_glass_control.rs` with the slider step's heap pin (307 operations). Recorded breaks: the level read as `DEFAULT` always fails `tinted_end_is_more_opaque_on_every_glass_surface` and `a_drawn_bar_follows_the_level_and_the_material`; the writes removed fail 3 of the 8 control tests.
- **Not done:** task 5a (content under the bars: the scroll inset, the floating tab bar that hugs its tabs), the gallery's snackbar and floating buttons in glass, and the break "level read inside the theme memo".
- **GP4 a, corrected (2026-12-22):** the captures in `.superpowers/sdd/2026-12-08-apple-look/apple-glass/` show Apple's slider moving the blur too (the edge blur's sigma 5.9, 12.1 and 15.2 dp at slider 0, 0.5 and 1, dark regular), not the tint alone. The three-style tokens can carry that; the values still move the tint only, until the glass model sets them.

### Fix round for the commit (2026-12-22)

The two reviews of the candidate (renderer: I1, I2, M1 to M6; core, widgets, look-glass and gallery: I-1 to I-3, M-1 to M-6), every item fixed in a copy of the candidate with a target folder of its own.

- **I1.** `a_grown_target_zeroes_the_old_one` (`metal/tests/glass_pass.rs`): a bar, then a sheet whose target replaces the bar's, and the bar's textures hold zeros. Break `self.retired.extend(held)` → `drop(held)`: `texture 0 holds pixels`.
- **I2.** `GlassPass::begin` (`metal/glass/mod.rs`) makes each layer's pipelines and target in `prepare_layer`; an error there calls `turn_off`: the warning `GlassPassFailed` (`WARN_GLASS_PASS_FAILED`) once, the pass off for the renderer's life (`set_on(true)` no longer turns it on), every target and the one being replaced to the retired ones (zeroed by that frame's command buffer), the pipelines and plan dropped, and the frame draws every surface as its fallback. A `cfg(test)` hook, `fail_next_target`, fails the next target as Metal would. Test `a_failed_target_turns_the_pass_off`: two frames match `render`'s fallbacks, the old target is zeroed, the warning is counted once, glass stays off after `set_on(true)`. Before the fix (the error returned through `begin` again): `the frame draws: Device(-2147483648)`.
- **M1.** `docs/architecture.md`: five structs carry `_pad`, `GlassInstance` among them.
- **M2.** `glass_gpu_time` draws every case on the settled frame; "drawn again" forgets the keys before each frame through `testing::metal::Renderer::forget_glass_backdrops` (public, test support; in the reference and the public API list). The S11 row is replaced above, with the composite's cost for task 12.
- **M3.** Measured first (release, this Mac, a scratch test since removed): the first frame with glass 2.50, 3.15 and 3.15 ms in three runs; the pipelines alone 0.75 to 1.35 ms; the next frame 0.08 to 0.23 ms. Under 8 ms, so the pipelines stay lazy; the time is in `metal/glass/mod.rs`'s module doc and the reference. Limit: the system's shader cache was warm; a first compile with a cold cache was not measured.
- **M4.** `cargo test -p framebind-render --test metal_without_glass` in `guides/testing.md` and in task 9's steps.
- **M5.** `CHANGELOG.md`: targets go in the first frame drawn 10 s or more after the last glass, a screen at rest keeps them until a purge; and the `GlassPassFailed` line.
- **M6.** `render_core.rs`: a frame whose ring dropped instances forgets the glass keys after its commit (`GlassPass::forget_backdrops`; a no-op in `no_glass.rs`). Test `a_frame_that_dropped_instances_keeps_no_blur`; before the fix: `a frame after one that dropped instances blurs again`.
- **I-1.** `measured_row_entry_frame_costs_its_pin` draws both lists with the reactive arena warmed (`warm_arena`: 4,096 signals made and freed before the first frame, so no measured frame pays for the arena's growth); pins 95 and 44 with reason lines. Breaks (a scratch hook made N extra start-up signals in `build_env_and_root`, then removed): warmed, N = 0, 1, 2, 3, 4, 5, 8, 16, 32, 64, 100, 200, 300, 500, 1,000, 2,000, 3,000 and 5,000 all pass; unwarmed, N = 200 fails `left: 140, right: 139`. Before the fix the candidate's test failed `left: 95, right: 96`.
- **I-2.** `Inks::of` (`snackbar.rs`): inverse inks for `Solid(ColorRole::OnSurface)` only. The case of a Surface-solid snackbar in `snackbar_is_its_material_with_words_that_read_on_it`; before the fix: the words drawn `[1.0, 1.0, 1.0, 1.0]` (Surface on Surface).
- **I-3.** `AGENTS.md`'s look-glass row, design spec 8.7 (369, 389, 410, and 17.6's Reduce Transparency row, frosted under G3 b), `docs/desktop-parity.md`. The recorded break "level through the theme": reading `Env::glass_level` in `app_input` alone fails nothing (the theme memo's result is equal, so nothing downstream reruns); making the app's theme memo mix every glass material at the level (the design the agreement rejected) fails `level_step_reruns_no_plain_binding`: `a binding that paints no glass`, `left: 2, right: 1`.
- **M-1.** `paint::may_show`: `!(w <= 0 || h <= 0)`, so a NaN side is noted. Test `a_secret_box_of_nan_size_counts`; before the fix it failed at its first assert (`tests/glass.rs:116`).
- **M-2.** Kept at `<= 1_728` (the coordinator, 2026-12-22): AR7's menu keys are committed (a1368f85); the comment says so.
- **M-3.** A second step, 0.42 to 0.424 (one level, the same 42 %): `GLASS_STEP_OPS` 25; the reason line splits 307 into 25 for the glass and 282 for the percentage's text. A first try at 0.421 cost 0 (the same level): the step is a whole level.
- **M-4.** The `ThemeSource::get` doc rewrapped under 100 columns.
- **M-5.** `dialog/island_view.rs`'s module doc: the card is solid while it moves and turns to glass when it settles.
- **M-6.** `cargo fmt` on core, gallery, look-glass, render and widgets in the copy.

**Verify** (the copy, its own `target`, each through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, debug info off): `cargo test -p framebind-render --features glass` `ok. 1333 passed; 6 ignored` and the integration tests ok; `--test metal_without_glass` `ok. 1 passed`; core, widgets, look-glass, gallery and test `--no-fail-fast`: exit 0 (core `1437 passed`, widgets `1473 passed; 1 ignored`, gallery `576 passed; 3 ignored`); `every_frame_stays_within_the_metal_bound` `ok. 1 passed`, 62.86 s; `--release --features glass a_steady_` `ok. 4 passed`; clippy `--all-targets -D warnings` exit 0 on render with and without `glass`, core, widgets, look-glass and the gallery, and render with `glass` for `aarch64-apple-ios`; `RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps` exit 0 for render, core, widgets and look-glass, and for render with `glass`; `cargo fmt --check` exit 0; `check-size.sh` `file sizes: ok`; `check-doc-facts.sh` `315 rows, 396 constants agree`. Not run here: the full workspace, NDK, Windows and Linux lines (the coordinator's).

### Task 5a (2026-12-22)

Content under the bars, in `framebind-widgets`, built as the task says, with these choices where it left them open:

- **The inset is padding on the content box.** `ContentInset { start, end }` (dp along the axis; not finite or negative: 0) pads the scroll view's content along its axis, so the first row rests `start` dp under the viewport's start, the last `end` dp above its end, and the content draws under both to the viewport's edges. The scroll range grows by the inset with no change to the physics; a handle's row call lands a row just under the top inset with no change either (the row's top in the rows' own coordinates is the offset). An inset change is a layout change (the keyboard up, the bar gone), never a per-frame one.
- **Two ways in.** `ScrollView::content_inset(Signal<ContentInset>)` and `VirtualList::content_inset` take a view's own; `bars_inset(inset, make)` provides one (core's `provide`) and `ScrollView::under_bars` / `VirtualList::under_bars` take the nearest, found when the view is built. The shell that floats the bars says once how much room they take, and the pages opt in, so a horizontal strip or a card's own scroller inside a page never takes the page's inset. A view with no inset keeps `None` and makes no signal (rule 11; the fling pins are unchanged).
- **The box between the bars.** `Scroll` holds `lead` and `trail`: a caret reveal keeps to `lead..viewport-trail` (top under the top bar, bottom above the bottom bar), and an accessibility page is that box less 48 dp. Insets that leave no room are ignored (the whole viewport). The scroll bar's track runs between the insets (`Thumb::place` takes them; a track with no room uses the whole viewport). A list builds its rows from the offset less `start`, so the rows under the top bar are built.
- **A tap on the bar never reaches the row under it** by core's hit rule (the bar paints on top and blocks). A tap beside the capsule reaches the page: `tab_bar`'s hideable slot now passes input through (its margin around a floating capsule was a box that blocked), and the gallery's dock does too.
- **The floating bar hugs its tabs:** 90 dp a tab (`FLOATING_TAB_DP`), within the window's width less the side insets and within 480 dp (`MAX_FLOATING_BAR_DP`), centred. On a phone four tabs fill the width between the margins as before; in a wide window the bar is 360 dp and centred. The width reads `Env::window_size`, so a bar inside a box narrower than the window is limited by the window, not the box (the gallery's bar spans the window). The hideable slot is a column so the bar centres in it.
- **Snackbars rest above a floating bar:** `snackbar_host` reads the nearest `bars_inset` and keeps its snackbars above its end (and above the safe area, whichever is more). `Scaffold::scroll` takes the bars' inset (`under_bars`).
- **Not done here (limits, recorded):** the keys' paging and "focus what came into view" in `App::key_event` read the whole viewport (core does not know the inset); a measured list's anchoring takes the rows under the top bar as above the view. Both are task 5c (2026-12-23). The gallery floats the tab bar only; its top bars stay attached above the pages (`fixed_bar_page`), so the "first row under a top bar" is checked in the widget's tests, not in the gallery. Shrinking the bar on scroll and the scroll edge effect are not built.
- **Tests:** widgets `scroll/tests/inset.rs` (12: the first row under a top bar, the last above the bar, rows under both bars built, an inherited inset, the inset following its signal, bad values, the scroll bar between the bars, insets that fill the viewport ignored, a reveal above the bar and under a top bar, a page of the box between the bars, and a fling frame under the bars making 0 heap operations); `tests/tab_bar.rs` `a_floating_bar_hugs_its_tabs_when_wide` (both with and without `hidden`); `tests/snackbar.rs` `a_snackbar_rests_above_a_floating_bar`; look-glass `tests/tab_shell.rs` rewritten for the new shape (6: the page runs under the capsule, its last row rests above it, a tap on the capsule stays on the bar, a tap beside it reaches the page, the keyboard takes the bar and its room, the page is read before the bar). Its old test said the page ends where the capsule starts, the behaviour this task replaces.
- **Order of work:** the widget code and its tests were written together, not test first; each test was then seen to fail by breaking the code it guards in a scratch copy (below). The first failing lines are those breaks'.
- **Recorded breaks** (scratch copy, each restored): the inset taken out of "bring into view" (`visible()` the whole viewport): `a_reveal_rests_above_the_bar` fails at `under the bar: it moves`, `a_reveal_rests_under_a_top_bar` at `under the top bar: it moves`, `a_page_is_the_box_between_the_bars` at `paged to 752`; the list's range from the offset alone: `rows_scroll_under_the_bars` at `a row under the top bar is built`; the track over the whole viewport: `the_scroll_bar_ends_at_the_bars` at `starts at 3`; the top padding taken out: `the_first_row_rests_under_a_top_bar` and `a_bars_inset_reaches_the_list` at `row 0 at 0`; the floating bar not centred: `a_floating_bar_hugs_its_tabs_when_wide` at `left: (21.0, 501.0)`; the slot blocking input: `a_tap_beside_the_capsule_reaches_the_page` at `the row's page opened`; the dock's inset written as 0: `the_keyboard_takes_the_bar_and_its_room` at `300 against 212` and `the_last_row_rests_above_the_capsule` at `the last row ends at 772, the capsule starts at 712`. `a_fling_under_the_bars_allocates_nothing` pins 0 and has no break that adds a heap operation per frame.
- **Heap pins** (gallery, measured, each part attributed by taking it out in a scratch copy; with all of this work's gallery parts out every pin read its old value): `TAB_SWITCH_OPS` 6,048 to 6,056 (6 the `bars_inset` around a tab, 2 the dock); `RETAP_POP_OPS` 5,900 to 5,902 (the dock); `KEYBOARD_SHOW_OPS` and `KEYBOARD_HIDE_OPS` 486 and 726 to 490 and 742 (the dock); `SLIDER_STEP_OPS` 307 to 325 (2 the sample's floating buttons, 16 Home's snackbar host); `GLASS_STEP_OPS` 25 to 27 (the floating buttons' glass bindings). The widgets' fling and scroll pins are unchanged.
- **Goldens:** no golden of a Glass page at either density exists outside the scene set, whose scenes build no `tab_form`; none was regenerated.

### The gallery's last glass steps (2026-12-22)

- **The `Touch` floating capsule tab bar over the page** (`tab_form::dock`): with a floating look (a `side_inset` above 0, the Glass look) the bar lies over the page at the bottom, in a dock that passes input through, and every tab is built inside `bars_inset`, so the pages scroll under the capsule to the window's edge and come to rest above it. The dock's effect writes the inset (its height with the capsule's margins; 0 while the keyboard hides the bar, and 0 with an attached bar, which keeps its place below the page). The pages' scrollers take it: each page's own scroll view opts in with `.under_bars()` (the Fields, Home, Lab, Lists and Pages pages, both trees of each where it has two), the Text, Gestures, Motion, Drawing and Plugins pages, both List trees, the Mixed heights list and every `scaffold(..).scroll()` page (Widgets, Desktop). The Images page (other work) and the HTTPS lab screen (no bar) are left as they are.
- **The snackbar in glass:** the List page's and the Widgets page's snackbars draw the look's `Snackbar` glass (task 5) and now rest above the floating bar. Home's Glass tree is in a snackbar host.
- **Floating buttons in glass:** the Appearance group's sample holds two floating icon buttons (`Floating` glass): "Count one more" (the counter; named apart from the Counter group's "Add one") and "Show a glass snackbar". Test `the_sample_has_two_floating_buttons`.
- **Pictures** (the gallery through `testing::metal::Renderer`, a scratch test in the build copy, 1179 x 2556 px at scale 3, safe area 59 and 34 dp, `Touch`, the clear colour the page's): `gallery-5a-home-light.png` (Home under the floating capsule, the sample's glass bar and two floating buttons), and the Widgets page's dialog at the slider's three positions, `gallery-5a-dialog-<light|dark>-<clear|default|tinted>.png`, in `.superpowers/sdd/scratch/glass-pictures/` (not in the repository). The scratch test that made them is not kept.

#### Fix round 1 (2026-12-23)

The review of task 5a and the gallery's last glass steps (Needs fixes: one Important, seven Minor, and the dialog scrim). Each item fixed in the shared tree and built in a copy with a target folder of its own; each test was seen to fail by breaking the code it guards in the copy (the first failing line below), then restored.

- **1. The fling pin could not fail.** `a_fling_under_the_bars_allocates_nothing` became `a_fling_under_the_bars_costs_no_more` (`scroll/tests/inset.rs`): a `virtual_list` with `ScrollBar::Always`, the two readers of the inset each frame (the list's range and the bar's thumb), rows a viewport tall so no row enters the measured frame. It pins a plain list's fling frame (`LIST_FLING_FRAME_OPS` 2: a list of fixed rows costs 2 a fling frame with and without the inset and the bar, measured all four ways) and asserts the list under the bars costs the same. Breaks: `black_box(Box::new(1u64))` at the top of `Inset::get`: `a fling frame with no bars`, `left: 4, right: 2`; the same inside the inset's own path only: `a fling frame under the bars, with a scroll bar`, `left: 6, right: 2`.
- **2. A pushed page under a tab.** `a_pushed_list_page_rests_above_the_capsule` (look-glass `tests/tab_shell.rs`): the Glass gallery opens the List page on Home, pages its list (role `List`, 10,000 rows) to the end, and its last row ends at or above the capsule's top. Break, `.under_bars()` taken off the Glass List tree (`list_glass.rs`): `the last row ends at 800, the capsule starts at 712`.
- **3. The two pins' mechanism.** Taking parts out one at a time (a scratch switch in the copy): the dock with no effect and no frame signal, or blocking input, still reads 490 and 742; the bar with no dock reads 486 and 726. The host kept and its two boxes taken out reads 308; its on-top strip, the strip itself and its read of the bars' inset taken out one at a time read the same as with them. So both are the extra box: each flex pass over a box with children copies its list of children and makes its list of items (`flow` in `framebind-layout`, 4 heap operations a pass); the keyboard's return lays the bar out through the dock four times (16), its going once (4), and the percentage's relayout goes through the host's column four times (16). Written in `KEYBOARD_HIDE_OPS` (`tests/tab_form.rs`) and `SLIDER_STEP_OPS` (`tests/home_glass_control.rs`, its broken line break reflowed).
- **4.** `lay_out_track`'s doc and `build_parts`' (`scroll/bar/mod.rs`): the track is as long as the box between the content inset's ends, the whole viewport when they leave it no room.
- **5.** `Scroll::reveal`'s doc (`scroll/physics.rs`) reflowed under 100 columns; also `snackbar_host`'s doc line of 120 columns (`snackbar.rs`).
- **6. The thumb's length.** `Thumb::place` (`scroll/bar/mod.rs`): `track * (viewport - lead - trail) / content`, the share of the content that shows between the insets (the content's length holds the insets). `the_scroll_bar_ends_at_the_bars` pins the length: 800 dp viewport, 4,000 dp content, insets 100 and 80, so 620 / 4,000 of the track. Break, `track * viewport / content` again: `the thumb is 122.8 long`. The start and end the test already checked do not change (the end is the track's end). The reference and the CHANGELOG say it.
- **7. The sample's floating buttons.** `floating_buttons` (`home_glass_control.rs`) sits at the sample's bottom end, and the sample's glass bar hugs its words (`align_items: Align::Start`), so the buttons lie over the colours, beside the second line and clear of the bar and of the first line. Test `floating_buttons_leave_bar_and_text_clear`. Break, the buttons at the top end again: `Count one more is below the bar's top: 739 against 777`. Picture 7 made again.
- **8. The floating bar and the text size.** `bind_root` (`tab_bar.rs`): each tab is `FLOATING_TAB_DP` times `Env::font_scale` (when above 1 and finite), within the window less the side insets and within 480 dp. Test `a_floating_bar_grows_with_the_text_size` (`tests/tab_bar.rs`): at 1.25 the 4 tabs are 450 dp, centred (275 to 725 in a 1,000 dp window); at 2.0 the cap (260 to 740); in a 400 dp window the margins (21 to 379). Break, the scale not read: `112.5 dp a tab, centred`, `left: (320.0, 680.0)`. The reference and the CHANGELOG say it.
- **The dialog scrim over the floating bar.** Traced first, in the Glass gallery with the Widgets page's dialog open: the scrim is a full-window quad drawn in a batch after the capsule's glass and its words (core paints the dialog's on-top overlay after the whole tree, and the dock is not on top), and a tap on the Home tab reaches the scrim, which closes the dialog; no tab switches. Through Metal (`gallery-5a-dialog-dark-default.png`, made again) the capsule's words read 167 in the darkest channel's maximum, as the page's text under the scrim does ("Not saved yet", "Empty state"), against 255 for the dialog's title, so the capsule is dimmed with the page. No code changed: the two tests guard it, `a_dialog_scrim_covers_the_capsule` (the scrim's batch after the capsule's glass) and `a_tap_under_a_dialog_switches_no_tab` (the dialog closed, the Widgets page and the Pages tab kept), both in look-glass `tests/tab_shell.rs`. Break, the dock set on top (`cx.set_on_top(dock, true)` in `tab_form::dock`): `the scrim (batch 10) over the capsule (14)` and `the scrim closed the dialog`. Not traced: which build made the first round's picture, whose capsule looked bright.
- **The open limits** (keys' paging, a measured list's anchoring): task 5c above.
- **Re-pinned:** `SLIDER_STEP_OPS` 325 to 324 and `GLASS_STEP_OPS` 27 to 26: the sample's bar hugs its words, 1 fewer in the glass part (the bar stretched again reads 325 and 27). `KEYBOARD_HIDE_OPS` and the others unchanged; their reasons above.
- **Pictures** (as in the first round: the gallery through `testing::metal::Renderer`, a scratch test in the copy, 1179 x 2556 px at scale 3, safe area 59 and 34 dp, `Touch`, reduce motion): `gallery-5a-home-light.png` and `gallery-5a-dialog-dark-default.png` in `.superpowers/sdd/scratch/glass-pictures/`. The scratch test is not kept.

**Verify** (the copy, refreshed from the shared tree before the last runs, its own `target`, each through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, debug info off): `cargo test -p framebind-widgets --no-fail-fast` exit 0 (`1531 passed; 0 failed; 1 ignored`); `-p framebind-gallery` `577 passed; 3 failed; 3 ignored`, the three the scene set's glass (`text_is_read_through_clear_glass_only`, `every_scene_frame_matches_its_golden_hash`, `poco_frames_stay_within_the_metal_bound`), which build no tab form and passed in this round's earlier run, before the refresh brought task 14's work in progress (`580` with the glass pin then the one failure, since re-pinned); `-p framebind-look-glass`: the lib tests, `glass_surfaces` and `tab_bar` do not compile on the shared tree today (`no field tint on type GlassInstance`: task 14's work in progress), every other target passes, `tab_shell` `9 passed`. Clippy `--all-targets -D warnings` exit 0 for widgets and the gallery, and for `framebind-gallery-apple` on `aarch64-apple-ios`; look-glass exit 0 on the targets that compile (the lib, `tab_shell`, `public_api`, `theme_override`), the other three as above. Function limits (`CLIPPY_CONF_DIR=lints`, widgets and gallery) exit 0; `RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps -p framebind-widgets` exit 0; `cargo fmt --check` on widgets, gallery and look-glass exit 0 (two of task 5a's `use` lines put in order); `check-size.sh` exit 0; `check-doc-facts.sh` `332 rows, 426 constants agree`; `build-apple.sh mac --check` `ok check`.

#### Follow-up (2026-12-23)

Six items after fix round 1's review, made in the commit candidate's copy (HEAD's code plus 5a), its own `target`, each build through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, debug info off. Each new or changed test was seen to fail by breaking the code it guards in the copy, then the code was restored.

- **1. The floating bar's docs (rule 62).** The **Floating** bullet of `docs/reference/framebind-widgets.md`, `tab_bar`'s rustdoc (`tab_bar.rs`) and `TabBarStyle::side_inset` (`control_styles.rs`) say it: the capsule is centred, 90 dp a tab (times the text scale above 1), at least the side inset from each side and at most 480 dp wide.
- **2. The bar half of the buttons' test could not fail (rule 65).** `floating_buttons_leave_bar_and_text_clear` (`tests/home_glass_control.rs`) compared with the bar's words, not its box. It now takes the surface under each control from the scene (the smallest glass or filled quad holding the node: the gallery's tests run the default look, which draws the bar and floating materials as fills) and asserts the bar's box meets neither button's box, in a phone's width (1,080 px, 392 dp) and a narrow window (880 px, 320 dp; `glass_pages::phone_sized`). Break, `align_items: Align::Start` taken out of the sample: `1080 px: the bar [132.0, 2103.75, 948.0, 2224.75] meets Count one more's [706.0, 2175.25, 827.0, 2296.25]`. The text half (no glyph of the sample's lines meets a button, the button's own icon left out) holds at 392 dp; at 320 dp it failed: `880 px: a glyph lies under Count one more: Some([484.0, 2210.0, 23.0, 34.0])` (the second line's last digit, 1 px into the button). So the claim is limited: the test checks the text at a phone's width only, and the sample's comment (`home_glass_control.rs`) says the buttons are clear of both lines at a phone's width and that the second line reaches under the first button in a 320 dp window.
- **3. A text scale below 1.** `a_floating_bar_grows_with_the_text_size` (`tests/tab_bar.rs`) sets 0.85 in the 1,000 dp window first and expects `(320.0, 680.0)`. Break, `.max(1.0)` taken out of `bind_root` (`tab_bar.rs`): `assertion left == right failed: no narrower below a scale of 1`, `left: (347.0, 653.0)`, `right: (320.0, 680.0)`.
- **4. Rule 88 names.** `a_tap_on_the_capsule_under_a_dialog_switches_no_tab` is `a_tap_under_a_dialog_switches_no_tab` (look-glass `tests/tab_shell.rs`); `the_floating_buttons_leave_the_bar_and_the_text_clear` is `floating_buttons_leave_bar_and_text_clear`; the notes above use the new names.
- **5. An order-dependent heap pin.** framebind-apple `a_changed_sync_counts_its_heap` (`accessibility/tests.rs`) read 416 alone and 412 in the crate's run. It now warms the app's reactive arena first (`glue.app.update(warm_arena)`: 4,096 signals made and freed in a root scope, as the widgets' measured-list tests do), and reads 416 alone, in `cargo test -p framebind-apple --lib` and in that run with `--test-threads=1`. Pinned `CHANGED_SYNC_OPS` 412 to 416 with a dated reason line. Before the re-pin, with the warm in place, the test failed with `left: 416`, `right: 412` both alone and in the crate's run.
- **6. This note.** The 5a section's sentence on the pages' scrollers said "the page frames of `layout.rs`"; in this tree each page's own scroll view opts in with `.under_bars()` (Fields, Home, Lab, Lists, Pages), and the sentence says so.

### Task 5c (2026-12-23)

Built in the shared tree; each recorded break made in a scratch copy (`.superpowers/sdd/scratch/glass-5c/`, its own `target`, through `one-at-a-time.sh`, `CARGO_INCREMENTAL=0`, debug info off), then restored and the copy deleted. Nothing committed.

- **The design: a value on the element, bound once.** `BuildCx::bind_content_inset(e, f)` (core, `view/mod.rs`) runs `f` in an effect and writes `(start, end)` to the scroller's `Element::content_inset` (not finite or negative: 0). The widgets' scroll view binds it on its viewport, the element with `on_scroll_page` and `on_reveal`, only when it has an inset (`Inset::is_set`; `scroll/view/mod.rs`, `follow_sizes`); a view with none makes no effect. Nothing reads it per frame: only a key that moves the focus does.
- **What core does with it** (`app/inset.rs`, new): `clear_behind(tree, hits, e, forward)` says whether a stop's painted box, with the reveal's 16 dp margin, is clear of the bar behind the move (going on: its start at or below the top inset's edge; going back: its end at or above the bottom inset's edge), or the scroller is already at that end, so its reveal scrolls nothing back. `App::move_focus` takes its first step from nothing focused through `step_into_view` (`app/mod.rs`): Tab starts on the first stop clear of the top bar, Shift+Tab on the last clear of the bottom bar, else as before. `accessibility::scroll_position` is `pub(crate)` for it.
- **What already held, found by the tests.** The plan's limit read that core pages by the whole viewport and that a measured list anchors from the viewport's start. Neither was so: the page is the widget's `Scroll::page`, which 5a made the box between the insets, and the reveal of the focused row is the widget's `Scroll::reveal`, which keeps to that box; and the measured list's anchor reads the offset, which in the rows' own coordinates is the top inset's edge (the content is padded by `start`), so its anchor was already the first row at or below that edge. The plan's four tests pass without core's inset; their breaks are the widget's box and the anchor's offset (below). What core lacked was the start of the focus: from nothing focused, Tab took the first painted row, one under the top bar, and its reveal scrolled the list back by 116 dp.
- **Not done:** the step after a page with no element to go on from (`finish_pending_step`, the focused row dropped) still takes the first row inside the scroller; tried with `clear_behind` and taken out, as no test could reach that case through a list (the rows under the top bar after a page come after the focused row, which is still built). Home and End do not page (no handler takes them off a field).
- **Tests** (widgets, written first except where said): `scroll/tests/inset_keys.rs` `page_down_lands_next_row_above_the_bar`, `page_up_lands_the_row_under_top_bar`, `tab_brings_a_row_above_the_bar`, `tab_starts_on_a_row_between_the_bars`, `shift_tab_starts_above_the_bar`; `list/tests/inset.rs` `a_row_under_the_top_bar_moves_nothing`. Order of work: an exploring test showed the jump (Tab from nothing after a scroll focused row 6, under the top bar, and the list moved by 116 dp); core's change and the tests were then written together, and each test was seen to fail by the breaks below. With the binding taken out, which is core before this change, the two start tests fail (first lines below); the other four do not fail there, as they hold through the widget.
- **Recorded breaks:** the binding taken out (`follow_sizes` binds no inset): `tab_starts_on_a_row_between_the_bars` `left: Some("Row 6")`, `right: Some("Row 9")`; `shift_tab_starts_above_the_bar` `left: Some("Row 15")`, `right: Some("Row 11")`. The next breaks are of 5a's behaviour, which the other four tests pin (they pass without 5c's change). The widget's box taken out (`Scroll::visible` the whole viewport): `page_down_lands_next_row_above_the_bar` at `row 26 ends at 625.2727, the bar starts at 752.7273`, `page_up_lands_the_row_under_top_bar` at `row 33 starts at 227.45459`, `tab_brings_a_row_above_the_bar` at `row 12 ends at 750, under the bar` (and 5a's three physics tests). The anchor from the viewport's start (`Anchoring::note` scrolls to `offset - 300`): `a_row_under_the_top_bar_moves_nothing` fails at `list/tests/inset.rs:65` (`the row is built`: the rows between the bars moved off the rows built).
- **Heap pins** (gallery, measured in the copy with and without the binding): `TAB_SWITCH_OPS` 6,056 to 6,062 and `RETAP_POP_OPS` 5,902 to 5,905, the effect of `bind_content_inset` on the `under_bars` pages built. A fling frame costs the same (`a_fling_under_the_bars_costs_no_more` passes); nothing runs at rest.

#### Fix round 1 (2026-12-24)

The review's five findings and its note on the tests, fixed in the shared tree; breaks made in the scratch copy `.superpowers/sdd/scratch/glass-5c-fix/` (its own `target`), restored after each, the copy deleted. Nothing committed.

- **1. The inset left the element.** `Element::content_inset` is gone. `Tree::content_insets` (`element/mod.rs`, an `FxHashMap` by element id) holds only the live scrollers with an inset that is not zero: `Tree::set_content_inset` writes it (a length not finite or negative is 0; (0, 0) takes the entry out; an id of a removed element gets none), `Tree::remove` takes the entry of a removed element out, `Tree::content_inset` reads it, (0, 0) without one. `size_of::<Element>()` in the shared tree, as `element_keeps_its_glass_apart` prints it on instabox: 1,752 before, 1,744 after, which is the review's size without 5c's field. The test still fails there (its bound is 1,728): the other 16 bytes are other sessions' uncommitted lines. This replaces "a value on the element" above.
- **2. Stops, not ids.** `FocusOrder::entries(forward)` (`accessibility/mod.rs`) gives the stops from the first on (from the last back): each element in no group, and one member of each group. It picks that member with `FocusOrder::entry`, the function `step` enters a group with; the search for a group's ends moved out of `entry` into `members`, which both use. `App::step_into_view` takes the first entry that is clear of the bars, else `step`'s. `inset::first_in_view` is gone.
- **3. The docs.** `bind_content_inset`'s doc and its row in `docs/reference/framebind-core.md` say that a stop reaching under the bar with its 16 dp margin, wholly or in part, is passed over, unless the scroller is at that end; that a group is judged by the member it is entered at; that every scroller around counts; and that the insets change no other move of the focus. The sentence on the step after a page is gone.
- **4. Compare first (rule 11).** `Tree::set_content_inset` returns before any write when the inset is the one it holds. No test can see this (the same value written again marks nothing dirty and takes no heap), so none is claimed.
- **5. Every scroller around.** `inset::clear_behind` walks from the stop's parent to the root and asks `clear_of_bar` for each element with an inset, so a row of an inner scroller without bars, under the outer one's bar, is not in view.
- **Which tests are 5c's.** `tab_starts_on_a_row_between_the_bars` and `shift_tab_starts_above_the_bar`, and this round's six. `page_down_lands_next_row_above_the_bar`, `page_up_lands_the_row_under_top_bar`, `tab_brings_a_row_above_the_bar` and `a_row_under_the_top_bar_moves_nothing` pass without 5c: they are pins of 5a's behaviour, and their breaks above are of 5a's code.
- **Tests, and their first failing lines before the fix.** Widgets, `scroll/tests/inset_keys.rs`: `tab_enters_a_clear_group_at_its_choice` `left: Some("B 0")`, `right: Some("B 2")`; `shift_tab_enters_a_group_at_its_choice` `left: Some("A 2")`, `right: Some("A 1")`; `tab_passes_nested_rows_under_the_bar` `left: Some("Row 0")`, `right: Some("Row 2")`. Core, `tests/content_inset.rs` (new): `a_removed_scroller_leaves_no_inset` and `an_inset_of_zero_is_not_kept`, `error[E0599]: no method named 'content_inset_count' found for struct 'app::App' in the current scope` at `tests/content_inset.rs:54:20` (there was no table to count). `a_gone_scroller_gets_no_inset` was written after the code, for the check on a removed id; its break is below.
- **Recorded breaks.** The entry not taken out in `Tree::remove`: `a_removed_scroller_leaves_no_inset` `left: 3`, `right: 1`, and `a_gone_scroller_gets_no_inset` `left: 2`, `right: 1`. (0, 0) kept as an entry: `an_inset_of_zero_is_not_kept` `left: 2`, `right: 1`. The check for a removed id out: `a_gone_scroller_gets_no_inset` `left: 2`, `right: 1`. The table never written: `tab_starts_on_a_row_between_the_bars` `left: Some("Row 6")`, `right: Some("Row 9")`, `shift_tab_starts_above_the_bar` `left: Some("Row 15")`, `right: Some("Row 11")`, and the three new widget tests. `entries` giving the member it reaches, not the group's `entry`: the two group tests, with the lines they had before the fix. The walk ended at the nearest scroller: `tab_passes_nested_rows_under_the_bar`, `left: Some("Row 0")`, `right: Some("Row 2")`.
- **Heap pins,** measured again: `TAB_SWITCH_OPS` 6,062 and `RETAP_POP_OPS` 5,905, both as before. With the binding out 6,056 and 5,902; with the binding but no entry written 6,062 and 5,905, so the entry adds none (the table keeps its room). The reason lines say so.
- **Results.** On instabox: the touched tests (core `content_inset` and `focus`, 99 passed and the size test failed; widgets `inset`, 24 passed; the two gallery pins passed), clippy `-D warnings --all-targets` for core, widgets, look-glass and the gallery, the function limits and `cargo doc -D warnings` for core and widgets, `cargo fmt --check`, `scripts/check-size.sh` and `scripts/check-doc-facts.sh` (333 rows, 426 constants agree): clean. The full tests did not link there (`No space left on device`, `/data` 100 % full), so they ran on the Mac in the scratch copy of the shared tree: core 1,484 passed and 1 failed, widgets 1,540 passed, look-glass 54 passed and 1 failed (its integration tests passed), the gallery 577 passed and 4 failed. The failures are not of this task: `element_keeps_its_glass_apart` (above); `glass_choice_tokens_match_the_tables` (`mark_role` of the checkbox, `OnPrimary` against `SwitchKnob`); and `every_scene_frame_has_its_exact_hidden_count`, `every_scene_frame_has_its_exact_cost`, `every_scene_has_a_modelled_cost` and `every_scene_frame_matches_its_golden_hash`, golden lines of glass scenes. The last five fail the same with the scroll view's binding taken out.
- **On the commit's base** (HEAD's gallery pages, without the other sessions' open work) `TAB_SWITCH_OPS` is 5,723, was 5,717: the same 6 operations. `RETAP_POP_OPS` is 5,905 on both.

### Task 14, steps 1 and 2 (2026-12-23)

Built in the copy `.superpowers/sdd/scratch/glass-14/` from the shared tree; nothing committed.

**Step 1, the layout.** `GlassInstance` (`instances/mod.rs`) is task 14's table at 224 bytes: `bounds` 0, `radii` 16, `border` 32, `clip` 48, `tone` 64, `lens_rim` 80, `rim_c` 96, `rim_mix` 112, `backdrop` 128, `sharp` 144, `border_width` 160, `color_factor` 164, `backdrop_origin` 168, `sharp_origin` 172, `opacity` 176, `fallback` 180, `sequence` 196 (`PLACED_GLASS_SEQUENCE`), `flags` 200, `spill` 204, 4 bytes of padding. The plan's count was off: the kept fields are 120 bytes, not 136, so 204 bytes of fields and 20 of padding. `STRIDES`, `MAX_STAMPED_BYTES` and `MAX_INSTANCE_BYTES` keep their values. `fallback` moved behind the attributes: no shader reads it, and `shader_layout` allows one gap, here `fallback`, `sequence` and `flags` (180, 24 bytes).

- **The old maths on the new fields.** It needs 24 numbers (the tint 4, B and L, two band widths, two band alphas, the saturation, contrast and brightness, ten stop values, the highlight's width); the five new vectors hold 20. The other 4 ride in `spill` (crate-private, bytes 204 to 219), read as a sixteenth attribute, the 16 every Vulkan device takes. **Step 3 must drop the `spill` attribute** (its bytes become padding) and the gap in `glass_attributes_match_rust_struct`. The mapping, in the struct's doc, the WGSL comment and the reference's `glass_vs_main`: `tone` = tint; `lens_rim` = B, L, specular width, glow width; `rim_c` = stop positions 0 to 3; `rim_mix` = position 4, alphas 0 to 2; `sharp` = alphas 3 and 4, specular alpha, glow alpha; `spill` = saturation, contrast, brightness, highlight width. The fragment stage is unchanged but for the lens, which reads B and L from a new flat varying `lens` (location 14): `lens_bend(depth, band, curve)` with B = 2 L computed on the CPU, the same bits as the old `LENS_BEND * lens_px * left * left`.
- **Failing line before the code** (`glass_instance_layout_matches_table`, written first): `error[E0609]: no field 'tone' on type 'instances::GlassInstance'` at `src/instances/tests.rs:51:36` (with `lens_rim`, `rim_c`, `rim_mix`, `sharp`, `sharp_origin`). `glass_attributes_match_rust_struct` (`tests/shader_layout.rs`) was rewritten in the same edit and not run on its own before the code; it fails to compile on the same missing fields.
- **Readers moved:** `pipelines.rs` (`GLASS_LAYOUT`, 16 attributes), `glass.wgsl`, the reference's `composite.rs` and its snapshot, the tests that read `tint`, `filter` or the stops (`scene/tests/darken.rs`, `scene/tests/glass.rs`, core's `tests/glass.rs`, the gallery's `tests/scene_set/metal.rs`), the recorded public API. `lens_bend_is_one_number` is gone: the shader holds no `LENS_BEND`.
- **Results after step 1:** `cargo test -p framebind-render --features glass` 1,389 passed, `shader_layout` 29, `public_api` 7; without the feature 1,389, `metal_without_glass` 1. `every_frame_stays_within_the_metal_bound` (gallery, ignored) passed. The scene-set golden lines did not move.

**Step 2, `scene::Glass`, `checked`, the reach and the guard.**

- **API** (`scene/glass.rs`): `Glass` loses `lens_px` and gains `sharp_px`, `tone: [f32; 4]`, `mix: [f32; 2]`, `lens: GlassLens { band_px, curve_px }` and `rim: GlassRim { line: [c, c_dark], glow: [c, c_dark], line_px, glow_px, side_power, floor }`; new `MAX_GLASS_SHARP_PX` (8) and `MAX_GLASS_TONE` (4). **The old fields** (`tint`, `saturation`, `lift`, `highlight`, `highlight_width_px`, `specular`, `glow`, with `GlassLift`, `GlassStop`, `GlassBand`, `MAX_GLASS_SATURATION`, `MAX_GLASS_LIFT`) **stay until step 3**, which removes them with the old maths: the shader still draws them.
- **`checked`:** a NaN in any of the 17 new numbers drops the surface. B and L within `0..=MAX_GLASS_BAND_PX`, then B within half the shorter side, and B = 0 where L is 0 (`checked_lens`). `line_px`, `glow_px` within `0..=MAX_GLASS_BAND_PX`; a width of 0 sets both levels of its term to 0 (`checked_rim`). Levels within `0..=255` (private `MAX_RIM_LEVEL`), `side_power` within `0..=16` (private `MAX_SIDE_POWER`), `floor` and `mix` within `0..=1`, q0, q1, q2 within `-4..=4`, s within `0..=4`, `sharp_px` within `0..=8`, infinities to the nearer end.
- **The reach:** `read = grown(visible, glass_lens_band_px(g)) ∩ bounds; reach = grown(read, reach_px(plan))`. `glass_lens_band_px` is B after the clamps (it re-runs `checked_lens`, so it is B even on a value not yet checked). `glass_lens_px` and `glass::LENS_BEND` are gone; the measured rows stay in `lens_follows_the_measured_rows` (B 27, L 13.5). The full-size layer's second grow is step 4's.
- **The guard,** in `glass.wgsl` and the reference: `lens_bend(depth, band, curve, half) = min(band * left^2, max(half - depth, 0))`, `half` the shorter half side. The old quarter rule is now the CPU's: core's `GlassStyle::in_px` writes the old lens as L = `lens_dp` px held to a quarter of the shorter side and B = 2 L (`old_lens`, private, until step 5), so the pixels and the reach of every core-made surface are as before, and the tone (identity, `[0, 1, 0, 1]`), the mix, the sharp read and the rim are written as zeros until step 5. With L ≤ h/4 the guard never bites (2L(1 - d/L)^2 ≤ 2L - 2d ≤ h/2 - d).
- **Failing lines before the code:** `hostile_glass_numbers_clamped` and `reach_grows_by_bend_not_lens_bend` (`scene/tests/glass.rs`): `error[E0432]: unresolved imports 'crate::scene::GlassLens', 'crate::scene::GlassRim', 'crate::scene::MAX_GLASS_SHARP_PX', 'crate::scene::MAX_GLASS_TONE'` at `src/scene/tests/glass.rs:9:20`, then `error[E0560]: struct 'scene::glass::Glass' has no field named 'tone'` at line 673. Core's `secret_inside_bend_reach_turns_surface_solid` (`framebind-core/src/tests/glass.rs`): `error[E0609]: no field 'lens' on type 'framebind_render::scene::Glass'` at `src/tests/glass.rs:393:57`. Added after the code, for the guard break: `guard_holds_the_bend_to_the_middle` (`testing/reference/glass/tests/composite.rs`; B half the side, L 10, 40 and 256 px).
- **Tests moved:** the `lens_px` sites take `test_support::lens_of(px)` (B = 2 px, L = px). `instance_holds_the_lens_to_a_quarter` is now `instance_holds_the_band_to_half` (a 72 px band on a 40 px bar is 20, the curve stays 36). `glass_thinner_than_its_bend_reads_itself` expects the held band and the guard (B 10, L 13.5 on a 20 px bar). The rest keep their numbers.
- **Recorded breaks** (in the copy, restored after each): the reach grown by `2 · L` → `reach_grows_by_bend_not_lens_bend` fails, `regular: left [175.79999, -101.0], right [168.35999, -101.0]`, and `lens_reads_under_the_clip` (15 against 14); the guard taken out of the shader and the reference → `guard_holds_the_bend_to_the_middle` (`curve 40 at 0.1: reads 10.050063`) and `thin_surface_has_no_seam` fail (and the snapshot when only one side changes); NaN in `q2` kept → `hostile_glass_numbers_clamped`, `field 1 kept`; the band left out of the reach (`read = visible`) → core's `secret_inside_bend_reach_turns_surface_solid`, `inside the band`.
- **Results after step 2:** `cargo test -p framebind-render --features glass` 1,392 passed, 6 ignored; `metal_without_glass` 0 (none run with the feature), `public_api` 7, `shader_layout` 29; without the feature 1,392, `metal_without_glass` 1. `--release --features glass a_steady_`: 5 passed (`a_steady_frame_allocates_nothing_with_glass` among them). `every_frame_stays_within_the_metal_bound`: passed (38.8 s). Gallery `scene_set`: 97 passed, the golden lines unchanged. `cargo test -p framebind-core --lib glass`: 17 passed and 1 failed without the feature, 46 passed and 1 failed with it; the failure is `element_keeps_its_glass_apart` (`size_of::<Element>()` 1,744 against at most 1,728), from another session's uncommitted `element/mod.rs` (image work), not this task. Clippy `-D warnings --all-targets` clean for render with and without `glass` on the host and with `glass` for `aarch64-apple-ios`, and for core with `glass`. `rustfmt --check` clean on the task's files. `scripts/check-doc-facts.sh`: 332 rows, 426 constants agree.
- **Docs:** `CHANGELOG.md` (an entry for steps 1 and 2), `docs/architecture.md` §14 (`MAX_GLASS_BAND_PX`'s row, `MAX_GLASS_SHARP_PX`, `MAX_GLASS_TONE`), `docs/reference/framebind-render.md` (`Glass`, the limits, `GlassInstance`'s table), `docs/public-api/framebind-render.txt`.

**What step 3 must know.**

- The new fields exist and are clamped; the shader and the reference still draw the old maths from the old fields through the mapping above. Step 3 writes the model's maths in the reference first, then WGSL (MSL follows through naga), fills `tone`, `lens_rim[2..4]` (line_w, glow_w), `rim_c`, `rim_mix` from the new fields in `glass_instance_of`, drops `spill` (attribute and field: back to `_pad: [f32; 5]`) and the old fields of `Glass` with their types and limits, and updates `glass_instance_layout_matches_table`, `glass_attributes_match_rust_struct` (no gap), the reference's snapshot, and the CHANGELOG entry into the task's full one.
- The lens and its guard are done (`lens_bend(depth, band, curve, half)`); step 3's `lens_bend_is_b_band_l_curve` and `lens_never_reads_past_the_middle` test them as they stand.
- Core's `GlassStyle::in_px` writes identity tone and zero rim and mix; after step 3, until step 5's `GlassModel`, core-made glass draws the tone curve's identity with no rim, and the golden lines move in step 3 anyway.
- `color_factor`'s doc still names the old light; step 3 rewrites it for the rim (and q0, per the shader's step 5).

### Task 14, step 3 (2026-12-23)

Built in the copy `.superpowers/sdd/scratch/glass-14/` from the shared tree; nothing committed.

**The maths** (the task's shader steps 1 to 6), first in the reference (`testing/reference/glass/composite.rs`), then `shaders/glass.wgsl` (MSL through naga): the lens as built in step 2; the read re-encoded to sRGB; `mixed(sharp, blurred, mix)` = `W + a_dark · min(S − W, 0) + a_light · max(S − W, 0)`; `toned(C, tone, factor)` = `q0 · factor + q1 Y + q2 Y² + s (C − Y)` with Y on Rec. 709 (`REC709`, 0.2126, 0.7152, 0.0722); `rim_light` = `side_share(|n.y|, side_power, floor) · ((c_line + c_line_dark · dark) · fall(depth, line_w) + (c_glow + c_glow_dark · dark) · fall(depth, glow_w)) / 255 · factor`, `dark = clamp(1 − mean(toned), 0, 1)`; `clamp(toned + rim, 0, 1)` decoded to linear; the border over it (`band_share` as before), premultiplied by the coverage and the opacity. `factor` is `color_factor`, the scene's darken: it multiplies q0 and the rim.

- **Departures, each with its reason.** `dark` is held to 0..1 (the hand-off's formula is not): a hostile tone within `MAX_GLASS_TONE` could make it negative and turn the dark terms into a subtraction. `side_share` returns 1 for a power of 0 and 0 for an upright of 0 with a power above 0, and `fall` returns 0 for a width of 0: no `pow(0, 0)`, no `pow` of 0 (undefined in MSL's fast maths) and no `-depth / 0`. The border is drawn over the rim (the task: "the border over it as today"); before, the rim highlight was drawn over the border, and `border_draws_before_the_rim` is now `border_draws_over_the_rim`.
- **The hand-off point for step 4.** `S` is the blurred read: `fs_main` reads the backdrop once and sets `let sharp = blurred;` (the shader and the reference, each with a comment). Step 4 replaces that line with the full-size layer's read (`sharp`, `sharp_origin` and the flag bits), and for M5's `blur_px < 4` sets `blurred = sharp`. `mixed` already takes both; with S = W it gives W back bit for bit, so the mix draws nothing yet and no picture of this step shows it.
- **The instance** (`glass_instance_of`): `tone` = `Glass::tone` (not darkened: the factor carries the darken to q0), `lens_rim` = [B, L, `rim.line_px`, `rim.glow_px`], `rim_c` = [`line[0]`, `glow[0]`, `line[1]`, `glow[1]`], `rim_mix` = [`side_power`, `floor`, `mix[0]`, `mix[1]`], `sharp` 0. The `spill` field and attribute are gone: `_pad: [f32; 5]` (bytes 204 to 223), 15 attributes, and `glass_attributes_match_rust_struct` checks them with no gap (the fallback, the number and the flags follow the last attribute). The varyings are the instance's vectors as they are (`tone`, `lens_rim`, `rim_c`, `rim_mix`, three flat scalars); locations 0 to 12.
- **Removed:** `Glass::{tint, saturation, lift, highlight, highlight_width_px, specular, glow}`, `GlassLift`, `GlassStop`, `GlassBand`, `MAX_GLASS_SATURATION`, `MAX_GLASS_LIFT` from render, with their clamps in `checked`; the shader's `LIGHT`, `LUMINANCE`, `processed`, `glow_fall`, `ramp`, `highlight_alpha` and `lit`. `GlassLift` and `GlassStop` are core's own now (`style/glass.rs`, the same fields and paths, `framebind_core::GlassLift`), as `GlassStyle`'s old knobs stay until step 5; `GlassStyle::in_px` writes none of them (identity tone, zero rim and mix, no tint: the tint reaches no pixel). Its doc and `docs/reference/framebind-core.md` say so.
- **The Metal bound, and a reference change (GP8 a).** After the shader change, `poco_frames_stay_within_the_metal_bound` failed on two frames: `S12 Glass materials | clear | Poco X8 Pro | light` and `| dark`, one pixel each at 6 levels (`above=1 largest=6`; at (103, 2285) blue 16 in the reference, 10 on Metal, an orange next to a light edge; a row at (599..1069, 1045) 3 to 4 levels off near black). Clear has a blur of 0.5 dp and, with core's identity tone, no tint left to flatten the error, so a sharp edge read by the lens at any fraction of a texel shows the sampler's weights. With the reference's bilinear fraction rounded to 1/256 (`Texels::sampled`, used by the composite's read only; the blur's reads lie on quarters, which it leaves), no pixel of the Poco frames was more than 2 levels off, and the whole scene set passes. The reference models the GPU's filter weights in steps of 1/256 from this step; `sampler_weighs_in_steps_of_1_256` pins it, and the module doc says it.
- **Tests first, their first failing lines** (`src/testing/reference/glass/tests/composite.rs`, written before the code, run in the copy): `tone_curve_reads_the_luma_in_srgb` at `composite.rs:484:13`, `darken 1: 0.34631014 not 0.15824963`; `rim_is_brightest_top_and_bottom` at `composite.rs:533:17`, `[48.5, 0.5] darken 1: [0.8815532, 0.9282502, 0.98426133, 1.0] not [0.43928126, 0.7379042, 1.0]`. `lens_bend_is_b_band_l_curve` and `lens_never_reads_past_the_middle` (a 200 by 48 px capsule under Clear's B 0.46 h and L 0.32 h) passed when written: they test step 2's lens and guard, whose break (the guard taken out) step 2 recorded. Written with the code: `sampler_weighs_in_steps_of_1_256`; in `pass.rs` `glass_over_flat_colour_is_toned_flat` (dark and light Regular at 0.5, large, and the identity, against the model in `f64`), `rim_strongest_at_top_and_bottom`, `border_draws_in_its_band`, `darken_dims_the_tone_lift`, `darken_dims_the_rim`, `border_draws_over_the_rim`; `glass_becomes_its_instance` checks the new fill; core's `glass_style_lights_reach_no_pixel` replaces `glass_lights_are_held_to_one`. `test_support::glass_at` is dark Regular at 0.5, large (tone, mix and rim from the hand-off's table, rim shape `line_w` 1, `glow_w` 6, power 8, floor 0.1). The tests of the removed fields went with them (`neutral_filters_leave_the_colour`, `highlight_strongest_at_top_left`, `darken_dims_the_glow`, `darken_dims_the_specular_line`, `darken_dims_the_light`, and the old fields' lines in `nan_glass_is_dropped`, `hostile_glass_values_are_clamped`, `glass_bounds_hold_past_and_at`, the wipe and damage tests).
- **Recorded breaks** (in the copy, restored after each): the tone and the mix on linear values (no re-encode, no decode) → `tone_curve_reads_the_luma_in_srgb` (`darken 1: 0.14115338 not 0.15824963`), `rim_is_brightest_top_and_bottom` and `glass_over_flat_colour_is_toned_flat` (`[193, 122, 97, 255] for [174, 89, 41, 255]`); q0 not darkened → `tone_curve_reads_the_luma_in_srgb` (`darken 0.5: 0.15824963 not 0.12896287`) and `darken_dims_the_tone_lift` (`128 and 128`); the side floor dropped (`side = |n.y|^p`) → `rim_is_brightest_top_and_bottom` (`[0.5, 24.5] ... not [0.2497577, 0.4733379, 0.6921962]`) and `rim_strongest_at_top_and_bottom` (`57 and 0`); the composite's read with exact weights → `poco_frames_stay_within_the_metal_bound`, the two S12 clear frames above. Not recordable in this step: "S and W mixed in linear" (S = W until step 4, so no pixel can tell): step 4 records it with the full-size layer.
- **The golden lines.** 56 lines moved, every one a `glass_hash` only (S10 to S13 and the two glass calibration scenes, every device and theme); no plain `hash` and no `hidden_writes` moved, so the fallback frames and Vulkan's pictures are the same bytes. Read in the reference's pictures (`S10 Glass bars | top | Poco X8 Pro | light`, `S11 Glass sheet | half way | Poco X8 Pro | dark`, written as PPM by the golden test against the old file): the bars and the sheet show the blurred content under them with the lens at the rim and the border, with no tint, highlight, specular line or glow: core's glass now draws the identity tone with no rim until step 5 gives `GlassStyle` the model, as the hand-off said. Nothing else moved.
- **Results** (the copy): `cargo test -p framebind-render --features glass` 1,395 passed, 6 ignored, `shader_layout` 29, `public_api` 7 (regenerated: the removed names); without the feature 1,395 passed, `metal_without_glass` 1. `--release --features glass a_steady_`: 5 passed. `every_frame_stays_within_the_metal_bound`: passed (36.4 s). Gallery `scene_set`: 97 passed, 3 ignored (with the new golden lines). Core `--lib glass`: 17 passed and 1 failed without the feature, 46 and 1 with it, the failure `element_keeps_its_glass_apart` (another session's `element/mod.rs`, as in step 2); core `public_api` 15 (regenerated: `GlassLift`, `GlassStop` from `style`). Clippy `-D warnings --all-targets` clean for render with and without `glass` on the host, render with `glass` for `aarch64-apple-ios`, core with `glass`. `cargo doc -p framebind-render --features glass --no-deps` with `-D warnings`: clean. `scripts/check-doc-facts.sh`: 331 rows, 424 constants agree. `rustfmt` on the step's files: clean.
- **Look-glass's tests** read `GlassInstance::tint`, which step 1 removed: `tests/glass_surfaces.rs`'s `a_drawn_bar_follows_the_level_and_the_material` is now `a_drawn_bar_follows_the_material` (the drawn bar's lens follows the material, Blur has none, the tone is the identity; the level reaches no drawn number until step 5, which brings the level's check back on the tone), `tests/tab_bar.rs` and `src/tests.rs` check the identity tone or the fallback in place of the tint.
- **Docs:** `CHANGELOG.md` (the step 1 and 2 entry is now steps 1 to 3, with how to move), `docs/architecture.md` (the shader's line; the `MAX_GLASS_SATURATION`, `MAX_GLASS_LIFT` row gone; `MAX_GLASS_BAND_PX`'s row), `docs/reference/framebind-render.md` (`Glass`, its limits, the shader, `GlassInstance`), `docs/reference/framebind-core.md` (`GlassStyle`), `docs/public-api/framebind-render.txt`, `docs/public-api/framebind-core.txt`.

**What step 4 must know.** The reach and the guard did not change in this step: every read is still the lens's, inside `grown(visible, B) ∩ bounds`. Step 4 adds the full-size layer, its second grow of the reach, the flag bits and `sharp`/`sharp_origin` in `vs_main`, and replaces `let sharp = blurred;` in both `fs_main`s; the composite's read of that layer goes through `Texels::sampled` too. Its own picture check needs Clear's real numbers (step 5) or a scene with S ≠ W; the "mixed in linear" break is its.

### Task 14, step 4 (2026-12-23)

Built in the copy `.superpowers/sdd/scratch/glass-14/`, then copied into the shared tree; nothing committed. The Linux-capable checks ran on instabox (`on-box.sh`) from the shared tree, the Metal ones on the Mac in the copy.

**The design (M6: no step).** `glass/sharp.rs` (new): `sharp_read(sharp_px, blur_px, mix)` gives a surface's full-size layer as a sigma and two shares. `w` = 1 − smoothstep over `BLUR_BAND_PX` [3, 5] (1 at or under 3 px of blur, 0 at or past 5); `ws` = 1 − smoothstep over `SHARP_BAND_PX` [1.5, 2.5], 0 where `mix` is all 0 (S shows nowhere); `s_share = w + (1 − w) ws`, `w_share = w`; sigma = `sharp + w (max(blur, sharp) − sharp)`. Then S = `s_share`·layer + (1 − `s_share`)·the half-size copy, W = `w_share`·layer + (1 − `w_share`)·the Kawase blur (blended in linear light, before the re-encode; `mixed` still works on encoded values). Each is continuous in both numbers and is the task's form outside the bands (M5 included: under 3 px of blur S = W = the layer at max(blur, sharp)). A surface has a layer where `s_share > 0`.

**Departures, each with its reason.**
- **The half-size S is a kept copy.** The task says "otherwise the half-size level 0", but the Kawase up pass writes level 0 over: after the blur it holds W, not the half-size copy, so S would be W for every surface with a sharp read of 2 px or more (all large rows of the table). Each layer whose live surfaces mix some of the half-size copy into S keeps it before the blur (`GlassStep::KeepHalf`, a whole-texture blit on Metal into a fifth half-size texture, `LayerTarget::kept`; a clone in the reference). The composite binds three textures (binding 0 the blurred level 0, 3 the full-size target, 4 the kept copy; Metal texture slots 0, 1, 2), not two.
- **The layer reaches past 2 px and 4 px**, to the bands' tops (2.5 and 5): M6's blend reads both forms in the band. So `sharp_layer_only_below_two_px` checks 2.0 (in the band) has a layer and 2.5 has none, blur 4 has one and 5 none.
- **The shares ride in a new attribute**, `sharp_mix` (`vec2`, byte 180, location 15), not in `flags` bits: a blend needs two numbers. `fallback` moves to 188, the number to 204 (`PLACED_GLASS_SEQUENCE`), `flags` to 208, 12 bytes of padding; the instance stays 224 bytes, the layout has 16 attributes (a new `VertexFormat::F32x2`). Vulkan does not build the glass pipeline.
- **The Gaussian is not paired into bilinear taps:** `sharp_blur.wgsl` reads `ceil(3σ)` whole texels a side (at most `MAX_SHARP_TAPS` 24), each at a texel centre, so the GPU's filter weighs one texel and the reference matches it exactly (largest Metal difference 1 level). Pairing halves the reads; it is open for the cost pass of step 6.
- **The full-size backdrop draws with the backdrop variants at scale 1**: each keep-thin change (`KEEP_THIN_QUAD`, `KEEP_THIN_LINE`, `GLYPH_MEAN`) now reads `pc.surface_scale > 1.0` and keeps the main pass's maths at scale 1, and the reference's `SurfacePx::is_backdrop` is true only above scale 1. The half-size draws are the same bytes as before (no golden line of a frame with no layer moved).
- **M5 skips Kawase** by planning `LevelPlan::NONE` for a surface whose W is all the layer's; the reach still counts the scene's level plan, the larger.
- **`test_support::glass_at` has `sharp_px` 4** (the table's dark Regular 0.5 large), so the bars of the tests read the kept half-size copy for S and make no layer. The reference tests' `bare` glass is now blur 8, sharp 4, `mix` 1: C is the kept, unblurred half-size copy, the old blur-0 picture, so the half-size footprint tests keep testing the half-size path (blur 0 is now M5's layer). Tests of unblurred glass that measure the plan's reach (`lens_reads_under_the_clip`, `negative_blur_is_none`, the shelf tests' `plain_glass`) set `sharp_px` 0, whose layer reaches 1 px, within the plan's 3.
- **The cost model** (`cost/glass.rs`, `GlassCost`) does not count the full-size layer or the kept copy yet: a new public field moves the golden cost lines and the public API; it is left for step 6, with the measured cost.

**The plan** (`draw_plan/glass/mod.rs`): `GlassSurface::sharp: Option<SharpPlace>` (the reach at full size, its surface corner, the read); `GlassLayer::sharp_target`; a second shelf at `MAX_SHARP_SIDE_PX` (2,048); a place that does not fit reads the half-size forms and notes `GlassSharpFull` (`WARN_GLASS_SHARP`); the key folds each full-size place, its corner and sigma, and whether the copy is kept. Steps per layer: `BackdropBegin`, draws, `KeepHalf` where kept, the blur, then `SharpBegin`, `SharpDraw`s, `SharpBlur { axis: 0 }` and regions, `SharpBlur { axis: 1 }` and regions, `BackdropEnd`. **Metal**: `LayerTarget::new(device, LayerNeed { half, sharp }, …)` makes the kept copy and, where needed, the full-size pair (stepped by 128 as the half-size target); `holds` checks both; `encode_clear` and `leak` cover every texture, so the replace, idle, secret (`retired`) and drop paths zero the new ones with the rest. **The reference** (`pass.rs`): `draw_runs` into either target, `sharp_places` and `gaussian_pass` (f32, each pass rounded as its 8-bit target stores it), and the composite reads `LayerReads { level, kept, sharp }`.

**Security.** The reach (`scene/glass.rs`): `glass_read_px(g) = max(reach_px(plan), ceil(3σ) + 1)` where `g` has a layer, the plan's alone otherwise; `glass_reach` grows the read by it, and `push_glass`, `Scene::glass_reach`, the draw plan and the damage keep sharing it. Inside a band both forms are read and both count. The secret rule in core reads `Scene::glass_reach` and is unchanged.

**Tests first, their first failing lines.** Written before the code and run (render, the copy): `reach_grows_for_the_sharp_layer` (`scene/tests/glass.rs`) at `glass.rs:878:9`, `blur 0, sharp 2 left: [37.0, 37.0] right: [33.0, 33.0]`; `reach_grows_by_bend_not_lens_bend`, updated to the new formula, at `glass.rs:831:9`, `no blur left: [261.0, -3.0] right: [260.0, -4.0]`; core's `secret_inside_sharp_layer_reach_turns_solid` failed first on the distances it was written with (a secret 4.5 px out fell back: the paint walk's box rule), rewritten to 3 px in and the layer's reach + 1 out. Written with the code, each seen to fail by a break below: `sharp_layer_only_below_two_px`, `sharp_layer_past_its_bound_reads_half_size` (draw plan); `sharp_layer_reads_inside_its_reach`, `sharp_and_blur_mix_in_srgb`, `slider_crosses_the_bands_with_no_step`, `bands_read_both_forms_in_their_middle` (`testing/reference/glass/tests/sharp.rs`, new); `full_size_layers_match_the_reference`, `a_fallback_for_a_secret_zeroes_the_layer` (`metal/tests/glass_pass.rs`; the heap test `a_steady_frame_allocates_nothing_with_glass` now draws `sharp_page`, both bars with full-size layers); `glass_msl_binds_its_three_targets` (`metal/tests/msl.rs`).

**The smoothness bound (M6).** Between two slider values 0.05 apart, no pixel of a bar over 3 px black and white stripes changes more inside a blend band than 1.5 times the largest change outside the bands of the same sweep, plus 2 levels (`MAX_BAND_CHANGE_RATIO`, `MAX_BAND_CHANGE_SLACK`). Sweeps from the table: dark Clear small, slider 0 to 0.25 (blur 1 to 6 px across 4 px; sharp 0.5 to 1; mix 0.35 to 0.75 and 0.85): largest change 27 levels inside the band, 32 outside; dark Regular small, 0.75 to 1 (sharp 1 to 4 px across 2 px under a blur of 36): 7 inside, 6 outside. With the blur band shrunk to 3.999..4 (a hard switch): 64 inside against 32, and the test fails. The 0.05-step pictures beside Apple's captures are step 6's (they need step 5's tables).

**Recorded breaks** (in the copy, restored after each): the layer's reach left out (`glass_read_px` = the plan's) → `reach_grows_for_the_sharp_layer` (`left: [37.0, 37.0] right: [33.0, 33.0]`), `reach_grows_by_bend_not_lens_bend`, `sharp_layer_reads_inside_its_reach` (`blur 0, sharp 2, sigma 2: 6 taps`), core's `secret_inside_sharp_layer_reach_turns_solid` (`left: 3.0 right: 4.0`); a layer for every surface (`sharp_read` never `None`) → `sharp_layer_only_below_two_px` (`sharp 2.5, blur 24, mix [0.3, 0.3] left: true right: false`); S and W mixed in linear (no re-encode in the reference) → `sharp_and_blur_mix_in_srgb` (`sharp.rs:131:5`); a hard switch at 4 px → `slider_crosses_the_bands_with_no_step` (`the blur band: (64, 32)`); the full-size pair left out of the textures a retire zeroes → `a_fallback_for_a_secret_zeroes_the_layer` (`left: 5 right: 7`).

**Results.** Mac (the copy): `cargo test -p framebind-render --features glass --lib` 1,405 passed, 6 ignored, with the Metal tests (`full-size layers d1=1467 d2=0 above=0 largest=1`, `inside the bands d1=1125 d2=0 above=0 largest=1`); `--release --features glass a_steady_` 5 passed; `every_frame_stays_within_the_metal_bound` passed (49 s), S12 Clear drawing its full-size layers; gallery `scene_set` 97 passed, 3 ignored after `UPDATE_SCENE_SET=1`: 6 lines moved, the four `glass_hash` of `S12 Glass materials | clear` and its two `cost` lines (the reach grew by the layer's), no `hash` and no `hidden_writes`. instabox: render with and without `glass` 1,249 passed each, `shader_layout` 29, `public_api` 7, `metal_without_glass` 1; core `--lib glass` 47 passed, 1 failed (`element_keeps_its_glass_apart`, another session's `element/mod.rs`, as in steps 2 and 3); clippy `-D warnings --all-targets` for render without `glass` and for render and core with it, clean; `cargo doc -p framebind-render --features glass --no-deps` with `-D warnings`, clean; `check-doc-facts.sh` 333 rows, 426 constants agree.

**The cost.** `glass_gpu_time` (release, the Mac, one run while other builds ran, so noisy): S10 backdrop drawn again least 1,303 µs (step 3's plan figure 1,325), kept 4,694 µs least (1,231 before: this run's kept figure is above its own drawn-again figure, so the machine was busy; not a reading of the change). S10's bars mix no S and blur past 5 px (core writes zeros until step 5), so they make no layer and keep no copy: their passes are step 3's. Target memory, `RGBA8` at 4 bytes a px, two textures for the layer: a full-width Clear tab bar of the Poco (about 1,268 by 250 px of reach, stepped to 1,280 by 256) 2.6 MB for the pair, plus the kept half-size copy (0.33 MB); a Clear sheet at 1,268 by 2,756 passes `MAX_SHARP_SIDE_PX` and reads the half-size forms. Step 6 measures S10 with Clear bars and the pairing of taps.

**What step 5 must know.** `GlassModel` fills `sharp_px` and `mix`: a surface then makes a layer where the table's sharp read is under 2.5 px and it mixes S (small rows: 1 px), and keeps the half-size copy where it mixes S from it (large rows: 4 px). Clear's blur of 1 px reads both from the layer at max(blur, sharp) (M5). The look's tests that check the drawn instance read `sharp_mix` through the placed instance, not `glass_instance_of` (which writes 0). The bars' cost rises by the layer where the table makes one; the cost model does not show it yet.

### Task 14, step 5 (2026-12-23)

Built in the shared tree; the checks ran in the copy `.superpowers/sdd/scratch/glass-14/` on the Mac and on instabox (its disk was full on 2026-12-23, so that day's runs were on the Mac; the runs recorded below are of 2026-12-24). Nothing committed.

**Light Regular's side line (M10, the coordinator's answer 2), before the code.** `fit_rim2.py`'s search (line_w 0.7 to 3, glow_w 3 to 12, power 2, 4, 8) for light Regular with the floor held at 0 and at 0.1, on the probe's flat greys (`probe/shots/fit/light-regular-*`), run from a scratch script that imports `fit_rim2` (the `raw/` folder its loader writes to was gone and was made again):

| Floor | line_w | glow_w | side_power | rms on the rim band (levels) | rms on the sides' first 2 px |
| --- | --- | --- | --- | --- | --- |
| 0 | 2 px | 12 px | 8 | 4.026 | 10.09 |
| 0.1 | 2 px | 12 px | 8 | 4.038 | 10.35 |

The same shape wins at both floors. **Kept: floor 0.1.** The free fit's error is lower by 0.012 levels, but floor 0 draws no light on a straight side, and Apple's captures do: read along the straight sides of the probe's 150, 230 and 100 dp shapes (`light_side_profile.py`), light Regular's first two pixels are 2 to 4 levels brighter than the inside at a quarter and three quarters of the side and equal to it in the middle, over black and mid grey, at sliders 0, 0.5 and 1 (over white at most 1 level). Dark Regular shows the same line in the same places, and its fit took floor 0.1. So the coordinator's condition for floor 0 (the pictures show Apple has none) does not hold. The model's floor is even along the side; Apple's fades to nothing in its middle, which no floor draws. A first reading of this run, a mean over every grey and side pixel, showed no line and kept floor 0; the profile replaced it. The table's light Regular rim levels are the floor 0.1 fit's (`light_side.json`), which differ from `PHASE2.md`'s by at most 3.2 levels. The scripts are `fit_light_side.py` and `light_side_profile.py`, beside `model.py`.

**Which end is clear.** The probe's README: in dark the slider's 1 is darker and in light lighter (the tint grows), and Clear's blur is 1 px at 0 and 30 to 32 px at 1: the probe's 0 is its clearest end, as `GlassLevel::CLEAR`'s fraction 0 is. No flip.

**Core** (`style/glass.rs`): `GlassModel` (M1: `tone`, `mix`, `blur_dp`, `sharp_dp`, `lens: [(fraction, cap_dp); 2]` for B and L, `rim: GlassRim`), `GlassRim` (levels, `line_dp`, `glow_dp`, `side_power`, `floor`), `GlassShadow` (`dy_dp`, `sigma_dp`, `alpha`), `GLASS_SMALL_DP` 62 and `GLASS_LARGE_DP` 105; each `#[non_exhaustive]`, `Copy`, with a `const fn new` and `GlassModel::IDENTITY`, `with_blur_dp`, `with_lens`, `with_rim`, `GlassRim::NONE`. `GlassStyle` keeps `tint`, `fallback`, `border` and gains `small`, `large`, `shadow`, `with_model`, `with_shadow`; the seven old `with_*`, their fields, `GlassLift` and `GlassStop` are gone, and so is `old_lens`. `GlassStyle::mix` mixes both models and the shadow (a shadow only one end has fades by its alpha).
- **The walk (M2):** `in_px` mixes the two models by `t = clamp((shorter dp - 62) / 43, 0, 1)` of the box as drawn (`size_share`, NaN gives 0) and writes every field of `scene::Glass`: `blur_px`, `sharp_px`, `rim.line_px`, `rim.glow_px` through `length` (not finite or negative is 0), B and L as `min(fraction · shorter px, cap)`, the tone, the mix and the rim's levels as they are, so a NaN there reaches `checked`, which drops the surface. About 30 multiply-adds a surface on a painted frame, no allocation.
- **The shadow (M3):** `paint_glass` pushes `shadow_in_px` before the glass: black at `alpha · t · opacity` in a byte (none under 1), `dy` and `sigma` in px, the element's top-left radius; in the build without `glass` too (the fallback is a surface as well). The renderer keeps a shadow pushed just before a glass out of its backdrop (`Scene::push_glass`'s rule). The cull of an element counts the glass shadow's reach as it counts `Visual::shadow`'s.
- **The secret rule** is unchanged: the walk asks `Scene::glass_reach` with the mixed model, so a large B (Clear's 0.46 h) reaches further and turns more surfaces solid.

**Look-glass** (`src/model.rs`, new): the hand-off's table (`PHASE2.md`, rows 17 to 56, each row's line in a comment) as `[anchor][size]` of `GlassModel` per mode and material, lengths halved once to dp; the rim shapes (dark Regular and Clear 0.5 and 3 dp, power 8, floor 0.1; light Regular 1 and 6 dp, floor 0.1); the lens (Regular (0.28, 33.5) and (0.20, 16.5), Clear (0.46, 43.5) and (0.32, 17.5)). `anchors(dark, material)` (Blur = Regular with B, L and the four levels at 0, M8) and the public `glass_model(dark, material, slider)`, linear between the two anchors around the slider. `tokens.rs`: `glass_tokens` gives `GlassTokens::from_anchors` of the five anchors with the material's tint (read, not drawn), fallback, border (Regular and Blur 0.5 dp; Clear none, as before) and, for bars and floating controls only, the shadow (8 dp, 16 dp, 0.12 light, 0.17 dark; Clear none). Reduce Transparency (M7): Regular's anchor 1 blurred by 28 dp with `mix` 0, the lens and the rim kept, at every level and material. Increase Contrast and power saving: the opaque tokens as before (`GlassModel::IDENTITY`, no shadow).
- **Departure: the shadow only on bars and floating controls.** A sheet, a menu and a dialog draw their level's measured shadow (`Visual::shadow`, 10 dp, 16.5 dp, alpha 51), and the snackbar its menu level's; the model's on top of it drew two (`glass_dialog_is_sheet_glass_with_todays_shadow`: `left: 2 right: 1`), and the sidebar, which has no shadow on the Mac, drew one past the content (`wide_home_draws_the_glass_sidebar`). A new `Tier::Snackbar` keeps the bar's glass without the shadow.
- **Not from the table:** light Clear's tone and rim are the dark ones in `PHASE2.md` and `tone.json` alike (`light-clear-any-*` equals `dark-clear-any-*`), while the probe's README gives Clear in light as 72 + 0.675 x against dark's 25 + 0.710 x. The table is used as it stands; step 6's light Clear picture shows it, and a refit of light Clear's tone is a question for the coordinator.

**Widgets** (`material.rs`): `GlassTokens { anchors: [GlassStyle; 5] }`, `new(style)`, `from_anchors`, `at(level)` mixes the two anchors around the level's fraction (0, 0.25, 0.5, 0.75, 1); `Material::solid` reads the middle anchor; `is_opaque` all five. `at` runs where `ThemeSource::surface` ran it: in the bindings that paint glass, when the level, the material or the theme changes.

**Gallery** (`scene_set/glass/material.rs`): the scenes hold the table's 0.5 rows (Regular per mode, Clear, Blur as Regular flat, Reduce Transparency as Regular's anchor 1 at 28 dp with mix 0) and the model's shadow on Regular, Blur and Reduce Transparency; 8.7's `Visual::shadow` is gone from the scenes. A solid twin draws the model's shadow at its pane's size (`solid_shadow`), so `fallback_frame_equals_solid_scene` compares like with like. The 44 dp lens calibration capsule casts none (`calibration_scenes_hold_one_class_each`).

**Tests.** Written with the code in this run, not run red on their own before it (the old API did not compile with them); so there is no first failing line from before the code; the breaks below stand in for it, and `glass_style_draws_its_model` and `slider_outside_its_range_is_the_nearer_end` have no break of their own. Core: `params_interpolate_between_anchors` (`GlassModel::mix` at 0.5 and `model_at(83.5)` are the means), `mix_moves_every_number`, `shadow_of_one_end_fades_by_its_alpha`, `mix_with_an_infinite_number_is_never_nan` (`tests/glass_mix.rs`); `glass_style_draws_its_model`, `lens_caps_hold_on_a_large_surface` (`style/tests.rs`); `walk_mixes_the_size_class`, `glass_shadow_follows_the_size_class`, `secret_under_model_glass_turns_solid`, `nan_glass_lengths_never_reach_scene`, `nan_model_number_drops_the_surface`, `glass_past_a_clip_shows_its_shadow` (`tests/glass.rs`). Look-glass `tests/glass_model.rs` (new): `params_interpolate_between_anchors` (slider 0.375 the mean of 0.25 and 0.5, every number, both sizes, all materials and modes), `anchors_are_the_fitted_rows_in_dp`, `blur_is_regular_without_lens_or_light`, `slider_outside_its_range_is_the_nearer_end`; `tests/glass_surfaces.rs`: `the_level_moves_every_glass_surface` (was `tinted_end_is_more_opaque_on_every_glass_surface`: the tint no longer follows the level) and `a_drawn_bar_follows_the_level_and_the_material` (step 3 dropped the level's check; it is back, on the drawn tone). Widgets: `level_mixes_five_anchors` (was `level_mixes_three_styles`). The tests that read the old knobs now build `GlassModel`s: the old `with_lens_dp(l)` is `with_lens((0.5, 2l), (0.25, l))`, the same B and L.

The themes test (`themes_change_the_image_not_the_geometry`) no longer compares the backdrop's instances and area and the blurred area of the two themes: the table blurs dark and light by different sigmas, so their reaches differ.

**Recorded breaks** (in the copy, restored after each; panics in core's `tests/glass.rs` unless named): the size class upside down → `walk_mixes_the_size_class` (`left: 0.2 right: 0.0`), `glass_shadow_follows_the_size_class`, `params_interpolate_between_anchors` (core); the shadow without `t` → `glass_shadow_follows_the_size_class` (`left: 1 right: 0`); a one-ended shadow that does not fade → `shadow_of_one_end_fades_by_its_alpha`; the lens left out of the mix → `mix_moves_every_number` (`number 8: 0.2 for 0.3`); the lens caps left out → `lens_caps_hold_on_a_large_surface`; a NaN tone replaced by the identity → `nan_model_number_drops_the_surface` (`model 0 is dropped`); the blur without `length` → `nan_glass_lengths_never_reach_scene` (`NaN: the surface is drawn`); the secrets not asked → `secret_under_model_glass_turns_solid` (`inside the reach`) and 24 other secret tests; the glass shadow left out of the cull → `glass_past_a_clip_shows_its_shadow` (`left: 0 right: 1`); the task's "anchors mixed in the wrong order" → look-glass's `params_interpolate_between_anchors` (`number 0: 0.496 for 0.571`) and `anchors_are_the_fitted_rows_in_dp`, and in `GlassTokens::at` → `level_mixes_five_anchors`; Blur keeping its line → `blur_is_regular_without_lens_or_light`; the level ignored → `the_level_moves_every_glass_surface`, `a_drawn_bar_follows_the_level_and_the_material`.

**Pins (rule 11).** The slider's heap pins hold as they are, 324 a step and 26 for a step within one percent (`a_slider_step_costs_its_pinned_count`): the models, the mixes and the shadow allocate nothing. `moving_glass_style_allocates_nothing_more` passes with a model and a shadow.

**The golden lines.** 196 lines for `aarch64-apple-darwin` moved, all of S10 to S13 and the two glass calibrations; no other scene. The plain `hash` moves too, unlike in steps 3 and 4: the fallback's shadow is the model's, and none under a surface of 62 dp or less. Read in the reference's pictures (S10, S11 settled, S12 Regular, Clear and Reduce Transparency, S13): the tone, the mirrored lens, the rim and the tall surfaces' shadow show, and the bar over the password field is solid. For the maintainer in step 6: in dark, Clear over white stripes leaves the white label hard to read, and the sheet shows readable text of the cards behind its own.

**Results** (2026-12-24, the final tree, with task 5c's lines in it). instabox: core 1,477 passed and 1 failed without `glass`, 1,512 and 1 with it (`element_keeps_its_glass_apart`); widgets, look-glass and framebind-test 1,890 passed, 5 failed (`glass_choice_tokens_match_the_tables`, and four of the recorded Linux-only heap pins, which pass on the Mac); render 1,292 with and without `glass`; the gallery 551 passed, 5 failed (the four golden tests, which have no Linux values, and the Linux-only pin `a_pick_tap_costs_its_pinned_count`); clippy with and without `glass`, the function limits, `cargo doc`, `cargo fmt --check`, `check-doc-facts.sh` (333 rows, 426 constants) and `check-size.sh` clean. Mac: the gallery 581 passed, 3 ignored; the Metal tests 157; `every_frame_stays_within_the_metal_bound` passed; `a_steady_` 5 in release; clippy for `aarch64-apple-ios` clean.

### Task 14, step 6 (2026-12-24)

Built in the shared tree; the checks ran in the copy `.superpowers/sdd/scratch/glass-14/` on the Mac and on instabox. Nothing committed. The scripts named here are in that copy's `scripts/`.

**Light Clear's tone: the table holds, no refit** (`light_clear.py`). In an active window Apple draws Clear the same in light and dark. Greys 0, 32, 64, 128, 192, 255 come out as 32, 62, 93, 154, 215, 255 in both modes, at all five sliders, under the 62 dp bar and the 200 dp card; the probe's captures of the two modes are equal byte for byte on four colours at three sliders, and `a-dark-clear` and `a-light-clear` are equal over their grey bar. The README's 72 + 0.675 x and 25 + 0.710 x are the inactive window's: the probe's inactive captures give 71, 93, 115, 158, 201, 244 in light and 25, 48, 70, 116, 162, 207 in dark. M9 (the inactive window) needs those.

**Two places where the renderer did not draw the fitted model.** The first pictures through Metal were far from Apple's at text and edges (dark Regular 0.5: text 18.2 levels off in the mean, the model 2.4). The fit was right; the pass was not what was fitted.

1. **The blurs ran in linear light.** The fit blurs encoded sRGB values (`model.py`); the targets were `RGBA8Unorm_sRGB`, so every read was decoded first, and the task's shader step 4 encoded only the result. Checked before any change (`linear_check.py`): the model with its blurs in linear light is 0.3 levels from our Metal picture, and with encoded blurs 2.8 from Apple's. Now the targets are `RGBA8Unorm` and hold encoded bytes; the backdrop's draws write through an `RGBA8Unorm_sRGB` view, so they still blend as the main pass does; the blurs, the Gaussian and the composite read the bytes as they are, and `srgb_encoded` left the shader. The reference follows (`Texels` holds encoded values). **Task 11 (Vulkan) needs the same pair of views.** Departure from the task's shader step 4 and its "RGBA8Unorm_sRGB" target.
2. **The half-size sharp read was not blurred.** The fit reads S at the row's `sharp_px` (4 px in the large rows); step 4 kept the half-size copy as its draws left it. The copy is now softened by the same Gaussian at half size, sigma `sharp_px / 2` texels: `GlassStep::KeepHalf { layer, axis }` and `KeepHalfRegion`, `GlassSurface::kept`, a second half-size texture (`kept_across`), and no blit.

**Security.** The paired taps never read past `ceil(3 sigma)`: the last texel of an odd count is read alone at its centre, so `sharp_reach_px` stays `taps + 1`. The kept copy's Gaussian grows the reach: `glass_read_px` takes the largest of the plan's reach, the layer's and `kept_reach_px` (3 px and 2 px a tap). Every tap is also clamped to the surface's own place, which is its reach. The backdrop key holds the kept copy's sigma, so a slider that moves the sharp read alone draws again. `kept_across` is zeroed, retired and leaked with the other textures.

**The cost.**
- *The model:* `GlassCost` gains `kept_area_px`, `sharp_instances`, `sharp_area_px`, `sharp_blur_area_px`; `blur_area_px` no longer counts a Kawase blur that M5 skips. `GlassForm::draws_sharp` asks the plan whether the layer has a place. The report line gains the four before `glass_reused`; the golden cost lines print them where they are not 0. `MAX_SHARP_SIDE_PX` moved to `glass/sharp.rs`, as the model reads it without the `glass` feature.
- *The time* (`glass_gpu_time`, release, no build running, two runs whose medians agree within 7 %; median in µs, the GPU at a low clock, so only the columns compare). The two marked rows are of a scratch build with a switch, removed:

| S10 | frame | glass pass |
| --- | --- | --- |
| solid boxes | 3,170 | |
| Regular, backdrop drawn again | 10,003 | 6,424 |
| Regular, taps not paired (scratch) | 10,899 | 7,322 |
| Regular, no full-size layer (scratch) | 6,183 | 2,486 |
| Regular, backdrop kept | 3,973 | |
| Clear, backdrop drawn again | 10,083 | 6,881 |
| Clear, taps not paired (scratch) | 12,077 | 8,901 |
| Clear, backdrop kept | 3,457 | |

  Pairing saves 12 % of the pass with Regular and 23 % with Clear. **The full-size layer is 61 % of Regular's pass.** Kept over solid is 1.25; in task 9's run it was 1.22 (1,231 over 1,009), so the task's limit of 10 % holds as far as two runs compare. Task 9's pass with the old maths was 263 µs beside a solid frame of 1,009; this pass is 2.0 times its solid frame, so a scroll under glass costs several times what it did. An earlier pair of runs today at a high clock, before the two corrections, had 842 solid, 1,983 Regular, 1,245 the pass.
- *Memory:* the second half-size texture adds as much as the kept copy: 0.33 MB for a full-width tab bar of the Poco, 3.5 MB for a full-screen sheet.
- S10's bars take `Controls::material`, so the test draws them of Clear.

**The pictures,** all through Metal (`testing::metal::Renderer`, `glass_model`'s numbers through core's `in_px`; each shape drawn over the capture without glass, as the pass's four layers do not hold fourteen): `task14-<mode>-<kind>[-<slider>].png` (Apple above, ours below), `task14-slider-*` (0.25 and 0.75 on the probe), `task14-band-*` (Apple, six steps of 0.05, Apple), `task14-gallery-{home,dialog}-{dark,light}.png`, `task14-option-band-dark-clear-0.png`, in `.superpowers/sdd/scratch/glass-pictures/`. The scratch tests are not in the tree.

Error in levels, mean / 95th percentile, phase 1's (`table.md`, an ideal model) in brackets; the last column is text and edge before the two corrections:

| Case | Scene | Flat | Text | Edge | Rim | Before |
| --- | --- | --- | --- | --- | --- | --- |
| dark-regular-0 | Bars | 2.2 / 5.5 (2.1 / 5.0) | 1.6 / 7.0 (1.5 / 6.5) | 2.9 / 6.4 (2.7 / 5.4) | 4.0 / 16.0 (4.6 / 15.1) | 6.1 / 27.0, 9.2 / 19.8 |
| dark-regular-0 | Small | 2.1 / 4.2 (2.2 / 4.1) | 3.7 / 14.1 (3.6 / 12.8) | 5.5 / 14.2 (5.9 / 16.0) | 5.0 / 19.0 (5.3 / 18.1) | 12.3 / 37.0, 5.4 / 13.7 |
| dark-regular-0.5 | Bars | 2.5 / 6.6 (2.2 / 5.6) | 3.0 / 10.0 (2.2 / 9.3) | 3.0 / 6.7 (2.8 / 6.0) | 3.5 / 8.9 (3.1 / 7.8) | 18.2 / 33.1, 16.7 / 34.0 |
| dark-regular-0.5 | Small | 2.3 / 4.8 (2.3 / 4.1) | 6.1 / 18.0 (5.3 / 16.2) | 6.0 / 16.5 (6.5 / 18.0) | 4.7 / 15.0 (4.5 / 14.0) | 26.1 / 46.4, 5.2 / 13.0 |
| dark-regular-1 | Bars | 1.9 / 5.2 (2.0 / 5.4) | 2.2 / 5.7 (1.7 / 4.8) | 2.2 / 4.5 (2.4 / 4.6) | 3.0 / 7.5 (2.8 / 6.4) | 13.0 / 20.0, 8.8 / 17.7 |
| dark-regular-1 | Small | 2.1 / 6.5 (2.0 / 6.6) | 3.2 / 9.0 (2.8 / 7.9) | 3.7 / 7.7 (3.8 / 8.0) | 3.7 / 10.0 (4.0 / 10.0) | 16.5 / 26.0, 3.0 / 5.4 |
| dark-clear | Bars | 2.6 / 7.0 (2.5 / 7.0) | 8.1 / 32.0 (4.2 / 16.4) | 7.0 / 20.0 (4.2 / 8.2) | 6.7 / 27.0 (5.9 / 24.7) | 21.2 / 60.0, 15.3 / 72.0 |
| dark-clear | Small | 0.5 / 1.0 (0.5 / 1.2) | 8.2 / 27.0 (4.0 / 14.0) | 6.8 / 23.0 (2.9 / 11.6) | 4.9 / 23.2 (4.5 / 19.9) | 25.0 / 60.0, 9.9 / 29.0 |
| light-regular-0 | Bars | 3.8 / 10.4 (4.0 / 10.2) | 1.8 / 4.0 (2.1 / 5.6) | 4.6 / 10.3 (4.8 / 10.7) | 4.5 / 16.0 (5.2 / 14.8) | 3.6 / 14.0, 11.1 / 29.0 |
| light-regular-0 | Small | 4.1 / 7.4 (4.2 / 7.5) | 2.9 / 9.0 (2.8 / 8.2) | 4.3 / 8.6 (3.6 / 8.3) | 5.7 / 16.0 (6.2 / 15.4) | 6.0 / 19.0, 12.5 / 25.7 |
| light-regular-0.5 | Bars | 2.9 / 8.4 (3.0 / 8.7) | 1.8 / 4.1 (1.4 / 3.2) | 6.0 / 12.7 (6.2 / 12.8) | 2.9 / 8.0 (3.1 / 8.4) | 4.0 / 7.8, 13.3 / 30.0 |
| light-regular-0.5 | Small | 3.4 / 6.1 (3.4 / 6.1) | 3.3 / 6.0 (2.3 / 4.7) | 3.8 / 8.7 (3.5 / 8.3) | 4.2 / 11.0 (4.4 / 10.6) | 6.3 / 11.0, 10.2 / 20.2 |
| light-regular-1 | Bars | 2.4 / 7.0 (1.9 / 5.6) | 1.6 / 3.9 (1.2 / 3.4) | 4.1 / 8.2 (3.8 / 7.6) | 2.4 / 6.3 (2.4 / 5.4) | 3.3 / 5.9, 10.9 / 21.0 |
| light-regular-1 | Small | 3.1 / 6.0 (3.0 / 6.0) | 3.2 / 6.0 (2.1 / 4.3) | 3.8 / 8.9 (3.7 / 8.9) | 3.4 / 9.0 (3.5 / 8.4) | 5.7 / 9.0, 8.2 / 16.4 |
| light-clear | Bars | 2.6 / 7.0 (2.5 / 7.0) | 8.5 / 38.0 (3.9 / 19.8) | 7.0 / 20.0 (4.3 / 8.4) | 5.8 / 25.0 (5.7 / 24.6) | 13.2 / 71.0, 15.3 / 72.0 |
| light-clear | Small | 0.3 / 1.0 (0.3 / 1.3) | 9.8 / 35.0 (4.4 / 16.8) | 6.7 / 23.0 (3.0 / 11.6) | 4.1 / 24.0 (3.5 / 19.4) | 13.4 / 66.0, 10.3 / 29.1 |

Regular draws the fitted model: at most 1.1 levels above phase 1 in the mean anywhere. Clear does not at text and edges (below).

**What still differs, by eye.**
- *Text and shapes under large glass:* Apple's large Regular hides them, ours shows a smear that can still be guessed (the dark dialog). The next section.
- *Corners:* Apple's capsules and cards have a continuous curve, longer than our arcs; it shows at every end and corner.
- *A thin dark line* around the sides and ends of Apple's shapes over light and coloured backdrops; in light Regular and Clear over white our shapes have no visible edge at all.
- *The rim on a circle in Clear:* Apple's 44 dp circle has a dark and a bright line all round; ours only at the top and bottom.
- *Light Regular's faint inner shadow* at the top (3 to 5 levels, finding 7 of phase 1; left out by plan).
- *Saturated colours* in light Regular 0 (yellow, green, magenta) are visibly less vivid than Apple's.
- *The lens in Regular* spreads the outside colour further in than Apple's at small sizes (the orange probe).

**M5 and M6: a question for the maintainer.** No step shows in the 0.05-step pictures, but Clear is not monotone. How dark a 2 dp black line stays through the 62 dp bar (0 black): Apple 32 at slider 0 and 92 at 0.25; ours 46, 113, 157, 151, 103, 92: the text blurs, then sharpens again. In M5's band the layer that gives S is blurred toward the larger sigma. With the band at 1.5 to 2.5 px in place of 3 to 5 (one constant, `BLUR_BAND_PX`): 46, 112, 127, 114, 103, 92, and Clear's text error 8.1 falls to 6.2 (dark, Bars) and 8.2 to 5.8 (Small), its edge error goes 7.0 to 8.0. Measured, not applied, as M5 is the maintainer's decision. Recommended: the lower band. Clear from 0.5 to 0.75 is not monotone at either band (Apple 141 to 202; ours 165, 185, 168, 154, 148, 139): that is in the table, whose sharp read there is 1 px while Apple's line fades.

**The two readings step 5 left.**
1. *A white label on dark Clear over white:* Apple's own look. Its Clear over white is white (255; ours 255), so a white label is lost there on Apple's too. Dark Regular 0.5 over white is 185 in both.
2. *Text through the dark sheet:* our error, in two parts. A 2 dp line of 255 on 30 (225 levels beside the glass) shows under Apple's 150 to 230 dp cards by 7, 5, 3, 2 and 1 levels at the five sliders. Ours showed 51, 49, 51, 22, 1 with the copy not softened, and 22, 22, 23, 9, 1 now. The rest is the table's.

**The large rows are not right yet: the evidence for the refit** (its own run). The Bars and Small scenes have no text under a shape over 62 dp; the probe's `line` scenes have fine detail under 100 to 230 dp, and `edge2.py` fitted only the steps. An edge between black and white under the 150 dp card (`large_evidence.py`): Apple keeps 13 of 90 levels within 4 px of it at 0.25 dark and 6 of 57 at 0.75; ours 23 of 103 and 10 of 71. Under the 62 dp bar both keep 91 and 94 of 152. So the large glass has no sharp share worth the name: a slope, not a step. A first fit with ideal Gaussians on lines and steps together (`large_fit.py`) prefers, in dark, a wide sigma of 64 px (the grid's end) with a second one of 12 to 16 px in place of 4, or no sharp read with nearly the same error; in light 30 to 40 px with 6 to 8. The share of text's spread left under Apple's cards (`cards-*`, 2026-12-24; `large_evidence.py`, luma, high-passed at 12 px), at 0, 0.5 and 1: dark 180 dp 5.5, 2.9, 0.6 %; 120 dp 10.0, 4.2, 0.5 %; 90 dp 17.1, 6.6, 0.7 %; light 180 dp 3.1, 1.3, 0.4 %; 120 dp 5.9, 2.1, 0.4 %; 90 dp 10.9, 3.4, 0.5 %. Clear keeps 45 to 50 % in dark and 37 to 43 % in light at every size. From 120 to 180 dp it still falls, so the size class's upper end may lie past 105 dp.

**Tests.** Written with the code, not run red on their own before it, but for the two security tests, which failed on their first bounds: `gaussian_reads_no_texel_past_its_reach` (every sigma from 0 to 8 by 0.05, both axes, a source of a million past the last tap), `gaussian_replica_matches_the_shader_source`, `paired_reads_are_the_gaussian`, `half_size_sharp_read_is_softened`, `kept_copy_reads_inside_its_reach` (`testing/reference/glass/tests/sharp.rs`); `blur_averages_encoded_values` (`tests/mod.rs`); `a_new_sharp_read_draws_the_layer_again` (`draw_plan/glass/tests.rs`); `cost_counts_the_layer_and_the_kept_copy`, `cost_of_a_layer_that_does_not_fit_is_half_size` (`cost/tests/glass.rs`). Moved, with the reason: the tests that read a sum of light through the pass read encoded values now (`a_divider_keeps_its_weight`, `a_glyph_keeps_its_edge_columns`: a half-lit pixel is byte 188 and is averaged as that); nine tests of the half-size draws use `render_glass_crisp`, the reference with the kept copy not softened, as no scene shows those draws any more; `sharp_layer_reads_inside_its_reach` checks one tap less (the last weighs under half a level in encoded values); S and W must differ by 120 levels, not 150, in `sharp_and_blur_mix_in_srgb`.

**Recorded breaks** (in the copy, restored after each): the pair past the last tap in the reference → `gaussian_reads_no_texel_past_its_reach` (`sigma 0.75: past 3`), in the shader → `gaussian_replica_matches_the_shader_source` (by its text; no picture can show it, the texel weighs 0.1 of a level); the reach at half the taps → `reach_grows_for_the_sharp_layer`, `gaussian_reads_no_texel_past_its_reach`, `sharp_layer_reads_inside_its_reach`; the kept copy left out of the reach → `kept_copy_reads_inside_its_reach`; the kept copy not softened → `half_size_sharp_read_is_softened` and two more; its sigma left out of the key → `a_new_sharp_read_draws_the_layer_again`; its second texture not zeroed → `a_fallback_for_a_secret_zeroes_the_layer`, `a_failed_drop_wait_leaks_the_glass_targets`; the reference blurring in linear light → `blur_averages_encoded_values` and others; the Metal targets in the sRGB format → `first_level_matches_reference_within_one` and others; the layer left out of the cost → `cost_counts_the_layer_and_the_kept_copy`; the fit test turned round → `cost_of_a_layer_that_does_not_fit_is_half_size`. The skipped Kawase blur counted again → `cost_counts_the_layer_and_the_kept_copy` (its first form, a blur of 1 px, missed it; it uses 3 px now). **Step 5's two gaps:** the sharp length read from the blur → `glass_style_draws_its_model` (`left: (30.0, 30.0)`); NaN taken as the tinted end → `slider_outside_its_range_is_the_nearer_end`. The clamp taken out of `glass_model` fails nothing: `GlassModel::mix` holds the share to 0..1 itself.

**The golden lines.** 82 for `aarch64-apple-darwin`: 56 `glass_hash` (S10 to S13 and the two glass calibrations) and 26 cost lines (the new fields). No plain `hash` moved, so the fallback frames are the same bytes.

**Results** (2026-12-24, the final tree). Mac: `cargo test -p framebind-render --features glass` 1,424 passed, `public_api` 7, `shader_layout` 29; the largest Metal difference in the blur and glass tests 2 levels; `--release a_steady_` 5; `every_frame_stays_within_the_metal_bound` passed (50 s); the gallery 583 passed, 3 ignored; widgets 1,540; core `--lib glass` 54 passed and 1 failed, look-glass's unit tests 54 passed and 1 failed; clippy for `aarch64-apple-ios` clean. instabox: `cargo check` of render and core without `glass`; render 1,267 with and without `glass`; core 1,462 and 1 failed without `glass`, 1,497 and 1 with it; the gallery 553 passed, 5 failed (four golden tests with no Linux values, the pin `a_pick_tap_costs_its_pinned_count`); widgets 1,539 and 1 failed (`measured_row_entry_frame_costs_its_pin`); framebind-test's font pins, and its `the_public_surface_is_recorded`, which passes on the Mac; clippy with and without `glass`, `cargo doc`, `cargo fmt --check`, `check-doc-facts.sh` (336 rows, 431 constants) clean. The two failures that are not Linux's are others': `element_keeps_its_glass_apart`, `glass_choice_tokens_match_the_tables`. `scripts/build-apple.sh mac --check` and `catalyst --check` pass, `check-size.sh` too. The gallery is not installed in `/Applications`: that waits for the refit of the large rows.

### Task 14, the large sizes and the cost (2026-12-24)

Built in the shared tree, nothing committed. The measuring and the pictures ran on Metal on the Mac until the maintainer asked for no more builds there (disk); every test since then ran on instabox. What still needs a Mac is listed at the end. Scripts, logs and the fit are in `.superpowers/sdd/scratch/glass-14/` (`fit/`, `scripts/`, `logs/`).

**What the fit found** (`fit/`; our own drawing's response, its 8-bit rounding and its reads in the loop; the 260 dp card held out):
- *Large glass has no sharp share.* Its sharper read is itself a blur, of 5.3 dp, over one of 34 dp in dark and 19 dp in light. The table had 2 dp over 20 (dark, slider 0.5).
- *Small glass reads the half-size backdrop as it is* (the mean of two by two pixels, encoded) better than a full-size copy blurred by 1 px: 8.9 against 11.2 at dark slider 0. So no full-size layer is needed.
- *The size class is 62 to 140 dp,* not 62 to 105, and both lengths move in a line with it (error by the upper end at 105, 125, 140, 160, 175 dp: 4.6, 4.1, 4.0, 4.9, 6.0; the text cards prefer 140, and Apple's shadow grows along the same line).
- *The lens bends the sharp read only.* A wide blur is read straight under the glass (`GlassLens::blur_share`, `GlassModel::blur_bend`); Clear's light blur is bent. That ends step 6's "outside colour spreads further in than Apple's".
- *Clear is one row for every size and both modes,* and falls steadily along the slider.

**The drawing.** A ladder of blurs (`glass/levels.rs`) in place of the Kawase plans, the full-size layer and the kept copy:
1. Each surface's backdrop is drawn on *the page*, a texture at the surface's own size, as the main pass draws it, and *shrunk* to half size on encoded values (`shaders/blur_shrink.wgsl`). Drawing at half size averaged text in linear light and sat half a pixel off.
2. Passes go down from it, and one pass up from each level the surface reads writes a rung: sigmas 2 (the half-size backdrop itself), 5.2, 10.6, 21.3, 42.6, 85.2 and 170.3 px. Nothing is brought back up to half size.
3. The composite reads any sigma between two rungs, by variance, so a slider makes no step at any length. The wide rungs are mip levels of one texture, so such a read is one trilinear sample.

*Departures from the task's design:* M5 and M6 (the full-size layer, its two bands, the question of `BLUR_BAND_PX`) fall away with the full-size layer. The half-size draw variants (thin quads and lines kept, a glyph's mean) fall away with the half-size draws. `MAX_GLASS_SHARP_PX`, four `GlassCost` fields and four report keys are gone again; they were never released.

**The error against Apple's captures** (mean and 95th percentile in levels, step 6 then now; Metal, `logs/table-step6.txt`, `logs/table-page.txt`):

| Mean of the means | Flat | Text | Edge | Rim |
| --- | --- | --- | --- | --- |
| Regular | 2.71, 1.89 | 2.87, 1.75 | 4.54, 3.61 | 3.92, 3.40 |
| Clear | 1.47, 0.90 | 8.64, 3.49 | 6.67, 3.42 | 5.39, 5.24 |

| Case | Scene | Flat | Text | Edge | Rim |
| --- | --- | --- | --- | --- | --- |
| dark regular 0 | Bars | 2.1 / 5.4, 2.0 / 4.9 | 1.6 / 7.0, 0.7 / 2.0 | 3.8 / 12.9, 3.7 / 13.8 | 4.0 / 16.0, 3.2 / 10.0 |
| dark regular 0 | Small | 2.1 / 4.2, 1.8 / 4.2 | 3.7 / 14.1, 2.1 / 8.4 | 5.5 / 14.2, 5.6 / 13.0 | 5.0 / 19.0, 3.3 / 10.4 |
| dark regular 0.5 | Bars | 2.5 / 6.5, 2.1 / 5.9 | 3.0 / 10.0, 1.2 / 3.1 | 3.8 / 9.4, 4.4 / 12.4 | 3.5 / 8.9, 4.1 / 11.9 |
| dark regular 0.5 | Small | 2.3 / 4.8, 2.0 / 6.8 | 6.1 / 18.0, 3.3 / 10.0 | 6.0 / 16.5, 6.8 / 14.0 | 4.7 / 15.0, 3.6 / 11.7 |
| dark regular 1 | Bars | 1.9 / 5.2, 1.8 / 5.1 | 2.2 / 5.7, 1.3 / 4.0 | 2.8 / 5.3, 2.9 / 5.2 | 3.0 / 7.5, 4.0 / 10.7 |
| dark regular 1 | Small | 2.1 / 6.5, 1.6 / 4.2 | 3.2 / 9.0, 2.3 / 6.0 | 3.7 / 7.7, 2.6 / 5.9 | 3.7 / 10.0, 2.8 / 8.0 |
| dark clear 0.5 | Bars | 2.5 / 7.0, 1.5 / 7.3 | 8.1 / 32.0, 4.1 / 19.0 | 6.6 / 17.0, 4.7 / 10.0 | 6.7 / 27.0, 6.4 / 27.5 |
| dark clear 0.5 | Small | 0.5 / 1.0, 0.3 / 1.4 | 8.2 / 27.0, 3.2 / 12.3 | 6.8 / 23.0, 2.1 / 6.0 | 4.9 / 23.2, 4.9 / 19.0 |
| light regular 0 | Bars | 3.7 / 10.2, 2.0 / 5.5 | 1.8 / 4.0, 1.3 / 3.6 | 6.2 / 14.4, 3.8 / 8.4 | 4.5 / 16.0, 3.6 / 11.0 |
| light regular 0 | Small | 4.1 / 7.4, 2.1 / 5.9 | 2.9 / 9.0, 2.2 / 6.0 | 4.3 / 8.6, 3.2 / 6.0 | 5.7 / 16.0, 3.7 / 10.3 |
| light regular 0.5 | Bars | 2.9 / 8.4, 2.0 / 6.0 | 1.8 / 4.1, 1.3 / 3.0 | 6.5 / 12.4, 4.6 / 9.1 | 2.9 / 8.0, 3.4 / 9.0 |
| light regular 0.5 | Small | 3.4 / 6.1, 1.8 / 5.4 | 3.3 / 6.0, 1.9 / 4.0 | 3.8 / 8.7, 1.3 / 3.0 | 4.2 / 11.0, 3.1 / 7.9 |
| light regular 1 | Bars | 2.4 / 7.0, 1.9 / 5.0 | 1.6 / 3.9, 1.5 / 4.0 | 4.2 / 7.9, 3.3 / 6.5 | 2.4 / 6.3, 3.3 / 8.0 |
| light regular 1 | Small | 3.1 / 6.0, 1.5 / 4.7 | 3.2 / 6.0, 1.9 / 4.0 | 3.8 / 8.9, 1.1 / 3.0 | 3.4 / 9.0, 2.7 / 6.9 |
| light clear 0.5 | Bars | 2.5 / 7.0, 1.5 / 7.3 | 8.5 / 38.0, 3.5 / 20.0 | 6.6 / 17.0, 4.7 / 10.0 | 5.8 / 25.0, 5.9 / 27.5 |
| light clear 0.5 | Small | 0.3 / 1.0, 0.3 / 1.4 | 9.8 / 35.0, 3.1 / 15.0 | 6.7 / 23.0, 2.1 / 6.0 | 4.1 / 24.0, 3.9 / 20.0 |

Small rises: dark 0.5 edge (Bars 3.8 to 4.4, Small 6.0 to 6.8, one card of saturated orange) and the rim on Bars at 0.5 and 1 (by 0.5 to 1.0); every small Regular text, flat and light edge value fell.

**Text under large glass** (the cards: mean error inside, then the percent of the text's contrast left, ours and Apple's):

| Case | 90 dp | 120 dp | 180 dp | 260 dp, held out | 300 dp |
| --- | --- | --- | --- | --- | --- |
| dark regular 0 | 7.7 to 3.1; 14.7 to 16.3 (17.1) | 5.8 to 3.3; 9.9 to 9.7 (10.0) | 5.9 to 2.7; 9.9 to 6.1 (5.5) | 6.2 to 2.5; 9.9 to 5.7 (5.9) | 6.1 to 2.7; 10.0 to 5.8 (6.4) |
| dark regular 0.5 | 4.3 to 1.5; 10.1 to 7.1 (6.6) | 5.6 to 2.2; 9.4 to 5.1 (4.2) | 5.9 to 1.8; 9.3 to 3.5 (2.9) | 6.9 to 1.8; 9.3 to 3.3 (3.0) | 6.4 to 1.9; 9.4 to 3.3 (3.3) |
| dark regular 1 | 1.4 to 1.2; 0.9 to 0.8 (0.7) | 1.4 to 1.3; 0.6 to 0.7 (0.5) | 1.3 to 1.1; 0.7 to 0.6 (0.6) | 1.5 to 1.2; 0.6 to 0.5 (0.5) | 1.5 to 1.2; 0.6 to 0.5 (0.5) |
| dark clear 0.5 | 5.8 to 4.7; 42.6 to 44.9 (45.7) | 11.4 to 6.6; 36.6 to 45.6 (44.9) | 10.0 to 5.3; 37.8 to 47.1 (47.5) | 11.7 to 5.6; 37.0 to 46.2 (48.5) | 10.1 to 4.8; 37.9 to 47.0 (49.8) |
| light regular 0 | 3.3 to 1.7; 7.2 to 10.0 (10.9) | 4.1 to 1.7; 3.9 to 5.4 (5.9) | 2.5 to 1.7; 4.4 to 3.4 (3.1) | 2.4 to 1.8; 4.0 to 3.1 (3.2) | 2.3 to 1.8; 4.1 to 3.2 (3.5) |
| light regular 0.5 | 1.9 to 1.2; 3.4 to 3.1 (3.4) | 2.0 to 1.1; 2.4 to 2.0 (2.1) | 2.0 to 1.4; 2.7 to 1.4 (1.3) | 1.8 to 1.5; 2.5 to 1.3 (1.3) | 1.9 to 1.5; 2.6 to 1.3 (1.5) |
| light regular 1 | 3.0 to 1.3; 1.4 to 0.5 (0.5) | 2.2 to 1.0; 1.5 to 0.4 (0.4) | 2.1 to 1.2; 1.7 to 0.4 (0.4) | 1.7 to 1.1; 1.6 to 0.3 (0.4) | 1.8 to 1.1; 1.6 to 0.3 (0.4) |
| light clear 0.5 | 5.6 to 2.8; 32.3 to 37.8 (37.0) | 12.0 to 5.2; 28.5 to 39.5 (37.6) | 10.7 to 3.8; 30.2 to 41.1 (40.5) | 12.8 to 4.5; 29.2 to 40.1 (41.3) | 10.9 to 3.4; 30.1 to 41.0 (42.8) |

**The cost** (`glass_gpu_time`, release, S10 with Regular bars, µs; "high" is the least frame, at the GPU's high clock, "low" the median of a run at its low clock with no other build running; `logs/time-variants.txt`):

| Drawing | Drawn again, high | Low | Glass pass, high | Kept, high | Text error, Regular and Clear |
| --- | --- | --- | --- | --- | --- |
| Step 6 (full-size layer, kept copy) | 2,018 of 845 (2.4) | 3.1 | 1,486 | 1,022 (1.2) | 2.9, 8.6 |
| Half-size draws, the ladder | 1,128 of 845 (1.33) | 1.46 | 272 | 1,110 (1.3) | 3.3, 8.2 |
| **The page and the shrink, the ladder** | 1,167 of 840 (1.39) | 1.63 | 455 | 1,108 (1.3) | 1.7, 3.5 |

*The choice: the page.* The half-size draws cost 0.05 of a frame less and miss Apple's text by 1.5 and 4.7 levels more, over the 0.5 the task allows. The aim of 1.4 times the solid frame is met at the high clock and missed at the low one (1.63). **How sure:** each number is from two runs in turn, and the high-clock ones agree within 2 %; the runs had 0 to 2 other builds beside them. **Not measured:** the composite as it is now. The runs above used six level textures and a switch in the shader, which made a *kept* frame dearer than step 6's (S11's sheet: 2,148 against 1,826 of 1,226); one mip chain and one trilinear read a sample replaced them, checked for the picture (within 1 level) and not for the time. The reach was three sigmas in these runs and is two and a half now, which draws 10 % less under a tab bar.

*Memory* (RGBA8, MB; 1,206 by 2,622 px at 3x):

| Surface | A layer now | The page, while it moves | Before |
| --- | --- | --- | --- |
| Tab bar, Regular | 0.9 | 2.6 | 7.4 |
| Tab bar, Clear | 1.5 | 2.0 | 6.1 |
| Full-screen sheet, Regular | 4.8 | 13.8 | 12.0 |
| Full-screen sheet, Clear | 8.4 | 13.8 | 39.5 |

One page serves every layer. It goes 10 s after the last frame that drew a backdrop, so a sheet at rest over an app that draws holds 4.8 MB; while what lies under a full-screen Regular sheet moves, it holds more than before (18.6 against 12.0). (Fix round 2, below, draws the page in strips: 9.4 MB.)

**The reach** is as far as the taps of the highest rung a surface reads, and at most 2.5 of the wider read's sigmas (`REACH_SIGMAS`). Every tap, the shrink's too, is held inside the reach, so its length is not what keeps a secret out: a pixel past it changes nothing at any length. At 2.5 the cut costs at most 4 levels at the glass's outermost pixel (white from the reach on, over black, at the worst sigma), at 3 at most 2; at 3 S10's spinner lay in its top bar's reach and every step drew the blur again. The pictures and tables above were drawn at 3. The widest rung was added for screens of 3 px a dp, where dark's 34 dp is 102 px: held to 85 px it raised the fit's error by 5 to 20 %.

**A defect the tests found** (after the pictures; no captured shape touches a surface's end): between two rungs the composite held its read inside the smaller level's last texel only, which can lie past the finer level's last one where a place ends at the surface's end. Glass at the right or bottom of a window then mixed in texels no pass had written, up to 14 levels darker; never another surface's, as places lie a multiple of the smallest level's texel apart. `inside_place` holds the read on both levels now. Tests: `glass_at_the_edge_reads_the_page_alone`, `odd_surface_shows_no_clear_colour`.

**What still differs, by eye** (`.superpowers/sdd/scratch/glass-pictures/task14-*.png`, Apple above and ours below: `task14-<mode>-<case>`, `task14-cards-<mode>-<case>`, `task14-slider-*`, `task14-band-*`; all looked at):
- Large Regular hides the words as Apple's does. Apple's shows its lens in a band along the edges, brighter and folded back at the corners; ours is flat there, since the wide blur is read straight.
- Blue text under dark glass comes out nearer to cyan than Apple's violet blue; saturated orange is less vivid.
- Light: Apple draws a thin grey line round the glass and a stronger shadow; over white our edge can hardly be seen.
- A circle in Clear: Apple's dark and bright line goes all round, ours shows at the top and bottom.
- Apple's corners are longer than our arcs.
- A 100 dp square is between the size classes in ours (lighter in dark) and nearly large in Apple's.
- A very fine pattern can shimmer as it scrolls under a light blur: lines 4 px wide, 8 px apart, keep 3 to 22 of 255 levels under Clear at 2x, by where they fall on the half-size texels. Not looked at in motion.
- On a screen of 1 px a dp the sharpest read is 2 px, coarser than Apple's 0.5 dp.

**Security.** The review's I2 and Minors 2 and 3 fall away with the full-size pair and the kept copy; the page and the light blur each have an idle time of their own and go zeroed, and the light blur is made only where a surface reads it. I3: the tests are below. The reach counts both reads (a sharp read wider than the blur too), bent by the lens or not. Hostile numbers: `blur_share` and `sharp_px` are clamped, and NaN drops the surface.

**Tests.** New: `reach_follows_both_reads` (hand-written numbers), `a_moved_length_never_reads_stale_rungs`, `key_changes_with_the_rungs_alone`, `blur_steps_write_only_rungs_read`, `page_holds_an_odd_reach`, `cost_counts_only_the_rungs_read`, `ladder_*` and `rung*` (`glass/tests/levels.rs`), `nothing_past_the_reach_shows`, `glass_at_the_edge_reads_the_page_alone`, `lens_bends_the_blur_by_its_share`, `a_length_crosses_a_rung_with_no_step`, `neighbouring_slider_values_differ_little` (the CPU reference), `blur_shaders_hold_every_read` (the shaders' text against it), `secret_inside_sharp_read_turns_solid` (core), `the_slider_runs_from_clear_to_tinted`, `large_glass_hides_text_as_apples_does` (180 dp, five anchors, Apple's share plus 0.5 points: dark 5.3, 4.1, 3.2, 1.5, 0.5 for 5.5, 4.2, 2.9, 1.8, 0.6; light 2.4, 1.9, 1.1, 0.8, 0.4 for 3.1, 2.2, 1.3, 0.9, 0.4), `the_slider_never_shows_more_text` (tenths of the slider, both modes, Regular and Clear, 44 and 180 dp). For Metal, written and compiled, *not run*: `every_rung_matches_the_reference`, `light_blurs_match_the_reference`, `a_fallback_for_a_secret_zeroes_every_texture`, `a_light_blur_is_made_where_read`, `the_page_goes_while_backdrops_stay`, `a_wider_page_zeroes_the_old_one`, `a_reach_keeps_out_what_lies_past_it` (it could not fail; fix round 2 wrote it anew), `a_failed_page_turns_the_pass_off`.

**Recorded breaks** (on instabox, one file at a time, put back after each; `scripts/box-breaks.sh`, `box-breaks2.sh`, `logs/box-breaks*.log`):

| Broken | Fails |
| --- | --- |
| the rungs left out of the backdrop key | `key_changes_with_the_rungs_alone`, `a_moved_length_never_reads_stale_rungs` |
| the reach at 1.5 sigmas | `region_covers_reach_at_half_size`, `page_holds_an_odd_reach` and more |
| the sharp read left out of the reach | `reach_follows_both_reads` |
| the shrink not held inside the reach: in the reference; in the shader | `nothing_past_the_reach_shows` and two more; `blur_shaders_hold_every_read` |
| the blur's taps not held: in the reference; in the shader | `glass_never_samples_outside_subrect` and three more; `blur_shaders_hold_every_read` |
| a read held on the smaller level alone | `glass_at_the_edge_reads_the_page_alone`, `odd_surface_shows_no_clear_colour` |
| a read snapped to its lower rung | `ladder_rises_with_no_step`, `ladder_holds_each_rung_at_its_sigma` and more |
| the blurred read bent with the sharp one | `lens_bends_the_blur_by_its_share` |
| the slider turned round | `the_slider_runs_from_clear_to_tinted` |
| dark's large row at 20 and 2 dp, light's at 19 and 1 dp | `large_glass_hides_text_as_apples_does` (16.5 for 5.5 percent; 13.9 for 3.1) |
| Clear sharper at 0.75 than at 0.5 | `the_slider_never_shows_more_text` |
| the size class back at 105 dp | `walk_mixes_the_size_class`, `params_interpolate_between_anchors` |
| the bend's share not mixed | `mix_moves_every_number` |

The shrink's hold in the shader was caught by no Linux test at first; `blur_shaders_hold_every_read` was written for it.

**Results** (2026-12-24, instabox, the tree as it is). `framebind-render` 1,257 passed with and without `glass`, `public_api` 7, `shader_layout` 29. Core 1,497 passed and 1 failed with `glass`, 1,462 and 1 without (`element_keeps_its_glass_apart`, another run's). Look-glass's unit tests 54 passed and 1 failed (`glass_choice_tokens_match_the_tables`, another run's), every integration test passed. Widgets 1,539 and 1 failed, the gallery 557 and 5 failed, framebind-test 2 font pins failed: the recorded Linux-only ones (the four golden tests have no Linux lines). `the_public_surface_is_recorded` of framebind-test passes: its failure in step 6's run was no Linux fault, but another session's edit of `src/plugin/` that the run copied before its list was written (14:18 and 14:28:57). Clippy with `-D warnings`, all targets: the host, `aarch64-apple-ios` (which type-checks the Metal code and its tests) and `x86_64-pc-windows-msvc`, with and without `glass`; the function limits; `cargo doc`: clean. `check-size.sh` passes; `check-doc-facts.sh` names one row of another session (`MAX_PASTE_BYTES`).

**Not run since the last changes to the drawing: anything on a Mac** (the maintainer's disk): the Metal tests, the bound over the scene set, the golden lines (`screenshots/reference/scene-set.txt` still holds step 6's, so the gallery's golden tests fail on the Mac until they are written again), the time, the pictures of the gallery's Home and dialog, `build-apple.sh --check`, the NDK's clippy. The hand-off lists each with its command and its disk.

### Task 14, fix round 1 (2026-12-24)

Built in the shared tree, nothing committed. Every build and test ran on instabox; the fits are small Python runs on the Mac. Scripts, tables and logs: `.superpowers/sdd/scratch/glass-14/fix1/`.

**I1, hover and press on glass.** `Surface::overlaid` (`framebind-widgets/src/material.rs`, in place of `recoloured`) lays `Hover` or `FillPressed` over both models' tone and over the fallback: `q0' = (1 - a) q0 + a c`, and `q1`, `q2` and `s` times `1 - a`.
- *One departure from the review's formula:* the renderer blends an overlay in linear light and the tone works on encoded values, so `a` is not the colour's own alpha. It is the encoded alpha that gives the linear blend's result over the glass's fallback, so a press is the same step on the glass and on the fallback, to one level for a grey.
- *A coloured overlay:* the curve holds one lift for all three channels, so the colour's own chroma is lost. A channel is off by at most the alpha times its distance from the colour's luma: 4 levels for the grey-blue (120, 120, 128) at 0.32 over the dark fallback, 28 for pure blue at 0.2. The Glass look's `Hover` and `FillPressed` are such grey-blues.
- The rim lies over the overlay, as light does. At rest the drawn instance has the bytes it had before.

**The edge.** Measured on the flat greys (probe, five anchors, 24 to 230 dp) and the captures:
- *Apple's line is one pixel at 2x, just outside the edge.* Nothing dark lies inside it. It does not move with the slider in light and in Clear. It darkens what is there, so on black it is not seen.

| The line's pixel at slider 0.5, for a page of 255; of 128 | Sides, 36 and 150 dp | Top, 36 and 150 dp | Bottom, 36 and 150 dp |
| --- | --- | --- | --- |
| Light Regular | 191, 173; 67, 59 | 235, 226; 108, 104 | 232, 214; 107, 99 |
| Dark Regular | 119, 52; 67, 50 | 255, 243 (no line); 128, 122 | 252, 226 (no line); 126, 114 |
| Clear, both modes | 194, 191; 67, 64 | 255 (none); 128 | 255 (none); 128 |

- *In dark the sides' line follows the glass's own colour:* 68, 51 and 27 at sliders 0, 0.5 and 1 on white (230 dp). Round a circle the line falls off evenly from the sides to the top.
- *The shadow* is the same at every slider value: 6 dp down, sigma 16 dp, and in linear light black at 0.26 to 0.29 (light) and 0.38 to 0.42 (dark) from 150 dp up, 0.10 and 0.14 at 100 dp, 0.05 and 0.07 at 80 dp, 0.02 to 0.03 at 62 dp and under. Clear has none. The look had 0.12 and 0.17: fitted on encoded values and drawn in linear light, so less than half as strong as Apple's.

**What draws them.** No shader changed.
- *The shadow:* `with_shadow(6, 16, 0.28 / 0.41)`. The faint shadow under small glass (2 to 3 levels on white) is not drawn: the size class takes the shadow to none at 62 dp.
- *The line:* neither `with_border` (it lies inside the edge, over the rim, and darkens the glass on a black page) nor the one `with_shadow` can be it. New: `GlassStyle::with_outline(sides_dp, ends_dp, alpha)` and `GlassOutline`, drawn with the shadow primitive that exists: one black rounded shape under the surface with a soft edge of 0.175 dp, 0.5 dp larger at the sides. Less growth at the top and bottom gives Apple's fall-off. Light Regular 0.5, 0.25 at 0.5; dark Regular 0.5, -0.25 at 0.9; Clear 0.5, -0.25 at 0.5.
- *The 0.5 dp border inside the edge is gone* but for the sidebar, which keeps it and gets no line: the table's last column shows it cost error in every case but one, where it is level. A canvas that draws the sheet's material as a solid (the island dialog) has no hairline now.
- *Sheets, dialogs, menus and the snackbar* get the line and keep the shadow of their level alone.
- *The scene took only the last shadow before a glass out of its backdrop* (the review's Minor 4). `Scene::push_glass` now takes every shadow pushed right before it, so an element's own shadow, the model's and the line are all under the glass and never read by it.
- *What it costs:* one more blended shape under each glass surface, its area shaded twice. Not timed (a Mac). Under a surface that fades, the shape would darken what shows through; its alpha falls with the square of the opacity, so at most 7 % of the light is lost in the middle of a fade in light, 13 % in dark.
- The gallery's glass scenes take the new shadow and keep their border and no line, since their solid twins cannot draw one. `outlines_match_the_reference` compares the shape on Metal.

**The error outside the glass** (mean, levels, over the greys 0, 64, 128 and 255; the line's 1.5 px, then the rest of 40 dp; before to now):

| Case | Slider | 36 dp: line, 40 px | 62 dp: line, 40 px | 150 dp: line, 40 px | 230 dp: line, 40 px |
| --- | --- | --- | --- | --- | --- |
| light regular | 0 | 13.9 to 8.2, 0.1 to 0.1 | 13.0 to 7.4, 0.1 to 0.2 | 21.5 to 8.1, 1.1 to 0.4 | 25.1 to 8.7, 1.7 to 0.4 |
| light regular | 0.25 | 14.1 to 8.5, 0.1 to 0.1 | 13.1 to 7.6, 0.1 to 0.2 | 21.6 to 8.2, 1.1 to 0.4 | 25.2 to 8.8, 1.7 to 0.4 |
| light regular | 0.5 | 14.3 to 8.9, 0.1 to 0.1 | 13.1 to 7.9, 0.1 to 0.2 | 21.6 to 8.3, 1.1 to 0.4 | 25.2 to 8.8, 1.7 to 0.4 |
| light regular | 0.75 | 14.6 to 9.3, 0.1 to 0.1 | 13.3 to 8.2, 0.1 to 0.2 | 21.7 to 8.5, 1.1 to 0.4 | 25.2 to 9.0, 1.7 to 0.4 |
| light regular | 1 | 14.9 to 9.9, 0.1 to 0.1 | 13.5 to 8.5, 0.1 to 0.2 | 21.8 to 8.7, 1.1 to 0.4 | 25.3 to 9.1, 1.7 to 0.4 |
| dark regular | 0 | 8.6 to 7.0, 0.1 to 0.1 | 8.6 to 5.7, 0.2 to 0.2 | 22.8 to 8.1, 1.7 to 0.6 | 29.1 to 7.7, 2.7 to 0.5 |
| dark regular | 0.25 | 8.6 to 7.0, 0.1 to 0.1 | 8.6 to 5.7, 0.2 to 0.2 | 23.7 to 8.4, 1.7 to 0.6 | 30.1 to 8.2, 2.7 to 0.5 |
| dark regular | 0.5 | 8.6 to 7.0, 0.1 to 0.1 | 8.6 to 5.7, 0.2 to 0.2 | 24.5 to 8.7, 1.7 to 0.6 | 31.1 to 8.7, 2.7 to 0.5 |
| dark regular | 0.75 | 11.0 to 6.0, 0.1 to 0.1 | 10.9 to 5.0, 0.2 to 0.2 | 26.9 to 9.8, 1.7 to 0.6 | 34.1 to 10.2, 2.7 to 0.5 |
| dark regular | 1 | 13.1 to 6.1, 0.1 to 0.1 | 12.9 to 5.2, 0.2 to 0.2 | 28.7 to 10.7, 1.7 to 0.6 | 36.2 to 11.6, 2.7 to 0.5 |
| Clear, light and dark | all | 5.3 to 5.0, 0.0 to 0.0 | 5.0 to 3.9, 0.0 to 0.0 | 11.2 to 5.6, 0.0 to 0.0 | 14.9 to 6.5, 0.0 to 0.0 |

**On the captures** (the CPU reference's pictures; before to now):

| Case | Scene | Edge band, 3 px each side | Outside, 40 px | With the old border too: edge band |
| --- | --- | --- | --- | --- |
| light regular 0 | Bars and small shapes | 8.9 to 5.5 | 1.74 to 0.79 | 6.2 |
| light regular 0 | Cards | 13.1 to 7.0 | 2.91 to 1.04 | 7.6 |
| light regular 0.5 | Bars and small shapes | 8.2 to 4.7 | 1.74 to 0.79 | 5.6 |
| light regular 0.5 | Cards | 12.1 to 6.0 | 2.89 to 1.03 | 6.7 |
| light regular 1 | Bars and small shapes | 8.0 to 4.5 | 1.74 to 0.80 | 5.4 |
| light regular 1 | Cards | 12.1 to 5.8 | 2.92 to 1.04 | 6.5 |
| light clear 0.5 | Bars and small shapes | 7.3 to 6.8 | 0.21 to 0.13 |  |
| light clear 0.5 | Cards | 8.5 to 7.0 | 0.24 to 0.12 |  |
| dark regular 0 | Bars and small shapes | 7.8 to 5.2 | 1.24 to 0.64 | 6.9 |
| dark regular 0 | Cards | 8.9 to 7.8 | 1.00 to 0.65 | 7.8 |
| dark regular 0.5 | Bars and small shapes | 7.5 to 4.6 | 1.26 to 0.64 | 6.6 |
| dark regular 0.5 | Cards | 7.6 to 6.3 | 1.00 to 0.65 | 6.5 |
| dark regular 1 | Bars and small shapes | 7.0 to 4.4 | 1.33 to 0.67 | 5.7 |
| dark regular 1 | Cards | 6.5 to 4.8 | 1.01 to 0.65 | 5.3 |
| dark clear 0.5 | Bars and small shapes | 9.0 to 8.7 | 0.20 to 0.15 |  |
| dark clear 0.5 | Cards | 14.7 to 14.3 | 0.24 to 0.21 |  |

The table's 40 px are counted in dp (80 px of the picture). Pictures, Apple above and ours below: `scratch/glass-pictures/fix1-{cards,bars}-*.png`; `fix1-zoom.png` shows Apple, before and now side by side, four times as large. *Still seen:* one black at one alpha is up to 30 levels too light at the sides over middle grey, as Apple's line grows stronger there; Apple's corners are longer than our arcs.

**The grey wedge where two capsules overlap** was the picture tool's fault, in the first `fix1-bars-*` pictures only. The tool drew each capsule's glass in a scene that held every outline and shadow but no other glass, and copied its whole box: in the corners of the second capsule's box the first one's glass was missing, and its outline's black shape showed. The fault was in the "before" pictures too, unseen, as there was no outline and white glass on a white page. `scratch_edges.rs` now pushes shapes in the app's order, with the glass of those that overlap; the pictures and the table above are of that tool. The app's own drawing has no such gap: a shadow that meets an earlier glass surface's reach starts a new layer, so each surface is drawn whole before the next one's outline. `look-glass/tests/glass_overlap.rs` holds it, on a light and a dark page, plain, with text and with a mark between: two buttons that overlap by 8 dp, the same with no line or shadow (one layer), a snackbar over a bar, and a sheet (a menu or a dialog) over a bar. Every pixel outside the upper shape equals the picture without it, but for its line and its shadow. It passed at once, as the code was right; three breaks fail it: glass written over its whole box, the lower glass's place not noted in the scene, and an outline with square corners. The island dialog is drawn on a canvas as a solid, not as glass.

**Blue text nearer to cyan.** Not the saturation, the luma weights or the blur's colour space. It is the mix: `a_dark` and `a_light` are applied to each channel by itself. Blue text on a dark page is darker than its surroundings in red and lighter in blue, so under small dark glass its red drop is shown by `a_dark` (1.0) and its blue rise by `a_light` (0.34). The large cards (150 dp and up) match Apple's hue already (red to blue chroma -0.75 for -0.75).

| 90 dp card, dark, slider 0 | Red to blue chroma (Apple -0.61) | Mean error |
| --- | --- | --- |
| As it is | -0.96 | 2.29 |
| `s` times 0.8 | -0.96 | 2.18 |
| Rec. 601 luma | -0.96 | 2.29 |
| Blurred in linear light | -0.97 | 16.0 |
| The mix chosen by the luma's sign, for all channels | -0.71 | 2.09 |

*Not fixed:* no change of the fitted numbers does it. `a_dark` lowered from 1.0 to 0.8 with the tone solved again moves the ratio to -0.90 only and raises the fit's error over every scene from 9.6 to 15.6; at 0.4 it is -0.76 and 36.0. The mix by the luma's sign needs the shader changed, and it is slightly worse at slider 0.5, the default (mean error 1.64 for 1.56), so it is not done. Closed.

**Docs (Minors 4 and 5).** `GlassStyle`'s doc and `framebind-core.md` say that an element's own shadow adds to the style's, what a NaN does, and that the tint reaches neither the glass nor the fallback.

**Tests, seen to fail first** (`fix1/logs/red.log`): `hover_and_press_change_the_drawn_glass` (`look-glass/tests/glass_touch.rs`: Regular and Clear, both slider ends and the middle, light and dark, a step of 3 levels or more, and the same instance after; "assertion `left != right` failed: dark false Regular GlassLevel { step: 0 }: hover"), `the_outline_is_near_apples` (`tests/glass_edge.rs`, the CPU reference against Apple's pixels, within 32 levels; "dark false Regular (127.0, 36.0, 18.0) over 255, left: 255 for 191"), `both_own_shadows_join_the_glass` (render; "left: 2, right: 1"). Written with the code: `a_colour_over_glass_steps_as_over_its_fallback` (widgets), `glass_outline_lies_just_outside_the_edge`, `glass_reads_neither_its_shadow_nor_its_outline`, `outline_fades_with_the_square_of_the_opacity`, `outline_mixes_and_fades_by_its_alpha` (core), `a_rewind_keeps_the_own_shadows`, `shadow_before_other_content_stays_out` (render), and for Metal, compiled for the iPhone target and *not run*, `outlines_match_the_reference`; and `outline_gpu_time` (`look-glass/tests/outline_time.rs`, Apple only, run by hand), which times the outline. Changed expectations: `materials_match_the_glass_table` (the shadow, the line for the border) and `glass_dialog_is_sheet_glass_with_todays_shadow` (the level's shadow and the line, two shapes for one).

**Recorded breaks** (`fix1/breaks.sh`, in a git tree of its own on instabox; `fix1/logs/breaks.log`):

| Broken | Fails |
| --- | --- |
| the overlay not in the tone; not in the large model's | `hover_and_press_change_the_drawn_glass`; `a_colour_over_glass_steps_as_over_its_fallback` |
| the overlay's own alpha in the tone | `a_colour_over_glass_steps_as_over_its_fallback` |
| no outline pushed | `glass_outline_lies_just_outside_the_edge` and three more in core, `glass_dialog_is_sheet_glass_with_todays_shadow` |
| the outline as thick at the top as at the sides | `the_outline_is_near_apples` |
| its fade by the opacity alone; round the wrong corner; left out of the cull; its alpha not mixed | `outline_fades_with_the_square_of_the_opacity`; `glass_outline_lies_just_outside_the_edge`; `glass_past_a_clip_shows_its_shadow`; `outline_mixes_and_fades_by_its_alpha` |
| one shadow taken into the glass's layer | `both_own_shadows_join_the_glass`, `a_rewind_keeps_the_own_shadows`, `glass_reads_neither_its_shadow_nor_its_outline` |
| a covered shadow taken; the run not ended by a quad; not put back by a rewind | `covered_shadow_stays_before_glass`; `shadow_before_other_content_stays_out`; `a_rewind_keeps_the_own_shadows` |
| the old shadow; the model's shadow on a sheet too | `materials_match_the_glass_table`; that and `glass_dialog_is_sheet_glass_with_todays_shadow` |

**Results** (instabox, `fix1/logs/final.log`, `doc.log`). Render 1,260 passed with and without `glass`, `public_api` 7, `shader_layout` 29. Core 1,501 and 1 failed with `glass`, 1,463 and 1 without; look-glass 54 and 1 failed, every integration test passed; widgets 1,540 and 1, the gallery 557 and 5, framebind-test 2 failed: the same failures as before this round (`element_keeps_its_glass_apart`, `glass_choice_tokens_match_the_tables`, the Linux-only pins, the golden tests with no Linux lines). Clippy with `-D warnings`, all targets, for the six crates, and for render on `aarch64-apple-ios` with and without `glass`; the function limits: clean. `cargo doc` is clean for render, core, widgets, look-glass and framebind-test; the gallery's fails on another session's `src/images/hostile.rs:4`. `check-size.sh` passes; `check-doc-facts.sh` names one row of another session (`MAX_CLOSE_MS`).

### Task 14, fix round 2: the renderer (2026-12-24)

The renderer and security review of the new drawing (`.superpowers/sdd/scratch/glass-14/REVIEW-2.md`) found no way for a secret's texel to reach a glass surface, five Important findings and six Minors. All are fixed; none was wrong. Built in the shared tree, nothing committed; every build and test ran on instabox, nothing ran on Metal. No public name, no golden line and no pixel of a shipped scene moves.

**I1, the reach in the backdrop key.** `header_key` folds each surface's reach and rungs. It folded the allocation, the region and the region's origin before; all three follow from the reaches, so they are gone, and the reach holds the pixel a region rounds away. The module doc and `framebind-render.md` say so.

**I2, I3, the Metal tests** (type-checked for `aarch64-apple-ios`, not run). The counts come from `DEEPEST_LEVEL`. `a_reach_keeps_out_what_lies_past_it` is the review's test B, `a_small_surface_on_a_larger_page_matches` its test C, and `a_page_cut_into_strips_matches` draws both kinds of cut below.

**I4.** `a_moved_surface_draws_its_backdrop_again`, as the review wrote it, with a check that the instances under the surface are the same. The key has no origin of its own any more, so it guards the reach.

**I5, the page.**
- *The pass is constrained* to the pixels it draws (`renderTargetWidth`, `renderTargetHeight`), with its viewport set to them, so the draws' maps rest on no rule about what Metal's own viewport is then. What lies past them is an earlier pass's, which no shrink reads. The zeroing when the page goes covers the whole texture, as before.
- *The page is cut into strips* (`draw_plan/glass/page.rs`), but not bands of a fixed height, one pass each, as the review proposed: that costs a sidebar of 1,744 rows 2 passes more with bands of 1,024 px and 6 with bands of 512. The strips of a page narrower than the target lie *side by side* on it and are drawn in one pass, and the target is only as high as that needs. Only a page higher than 1,024 px (`MAX_PAGE_HEIGHT_PX`) that is too wide to lie beside itself takes a pass for each row of strips.
- *Not chosen:* a page for each shape (one wide, one tall) gives the toolbar with a sidebar 7.7 MB and the sheet nothing. One pass over all pages packed apart saves passes, but its page is the sum of the surfaces, not the largest.

From the plan, over rows of cards and glyphs (blur 60 px for the bar, 32 px for the toolbar and the sidebar, 102 px for the sheet; "passes" are the page's, the shrink's and the blur's; "draws" are draw calls, then the instances in them):

| Frame | Page before | Page now | Passes before, now | Draws before, now | Cleared and stored a frame, before, now |
| --- | --- | --- | --- | --- | --- |
| One bar, 3x | 1280 x 512, 2.6 MB | the same | 1 + 1 + 7, the same | 3 of 136, the same | 2.6, 1.9 MB |
| Bar and button, 3x | 1280 x 512, 2.6 MB | the same | 2 + 2 + 7, the same | 8 of 179, the same | 5.2, 2.6 MB |
| Toolbar and sidebar, 3024 x 1964 | 3072 x 1792, 22.0 MB | 3072 x 384, 4.7 MB | 2 + 2 + 7, the same | 24 of 694, 33 of 804 | 44.0, 6.6 MB |
| Toolbar and sidebar, 5120 x 2880 | 5120 x 2688, 55.1 MB | 5120 x 384, 7.9 MB | 2 + 2 + 7, the same | 35 of 1,108, 48 of 1,322 | 110.1, 10.0 MB |
| Full-screen sheet, 3x | 1280 x 2688, 13.8 MB | 1280 x 896, 4.6 MB | 1 + 1 + 10, 3 + 3 + 10 | 2 of 721, 6 of 2,163 | 13.8, 12.6 MB |

A strip draws only the runs that meet it (each run keeps the rows it draws on), so the draws grow by those that cross a cut. *What the sheet pays:* 4 passes more in a frame that moves what lies under it, two of which load and store the half-size target again (3.6 MB each way). Its time is not measured (`page_gpu_time`, for a Mac). A window-high sidebar alone, with no toolbar, is over 1,024 px too: 5.9 MB in 1 + 1 passes before, 3.1 MB in 2 + 2 now. After a sheet a bar now keeps the sheet's page (4.6 MB for 2.6) as long as its own backdrop moves, since it fills more than a quarter of it.

**The secret rule in strips.** Each strip's shrink is held to the surface's reach inside that strip. The scissor of a strip's draws, which only saves work on a page in one piece, keeps a strip out of the one beside it. The CPU reference draws all strips of a frame on one image that starts in a colour no scene has and is cleared only as far as each pass goes, so every test of the pass sees a read of what an earlier pass or frame left.

**Minors.**
1. A surface whose place is no longer than half a texel of the smallest level it reads draws its fallback (`least_place_side`): only a window of 32 px or less on a side has one. No warning is noted.
2. The seven doc sentences are corrected; the comment in `glass.wgsl` too.
3. `MAX_PAGE_HEIGHT_PX` has its row in `architecture.md` section 14 (at most 8,192 by 1,024 px, 33.6 MB), with `MIN_STRIP_PX`.
4. The hand-off's item 4 names the case at rest.
5. `MarkedSurfaces` (`draw_plan/glass/marked/mod.rs`) takes the place of `fallback_set`: it hashes the marked surfaces' places and bounds and how many surfaces there are. *One addition:* while only the marked surfaces' bounds change, it lets nothing go, or a sheet over a secret that slides would make the bar's targets again in every frame. (As built in this round it asked for a change of the other surfaces in every case, and so missed three; corrected in fix round 3.) It sits in the plan's module, so its tests run on every system.
6. `encode_backdrops` refuses a frame with steps and no page; the assertion for a kept layer checks its light blur.

**Tests, seen to fail on the code before the fixes** (first failing line; in a tree with the old files):

| Test | First failing line |
| --- | --- |
| `key_changes_with_the_reach_alone` | "assertion `left != right` failed, left: 15647657404561605657, right: 15647657404561605657" |
| `a_kept_layer_is_the_fresh_one` (120 random pairs of frames, fixed seeds, the CPU reference: the frame drawn from the kept targets against the fresh one) | with the old key: "assertion `left == right` failed: (seed, levels) of 46 kept layers, left: [(4, 1), (31, 1), (32, 1), (56, 2), (81, 1), (89, 2)], right: []" |
| `a_page_is_no_larger_than_its_strips` | "left: (3024, 1744), right: (3024, 350)" (384 rows now, a step of the texture) |
| `a_place_too_small_falls_back` | "8 px on 2" |
| `a_tiny_window_shows_no_dark_edge` | "blur 8 on 1 px: Some(182)" |
| `a_surface_in_anothers_place_is_told` | "assertion failed: frame(&[(LOW, true)]).turned_since(before)" |

`a_moved_surface_draws_its_backdrop_again` passed before, as the review says; the breaks below fail it. Written with the code: `a_page_in_strips_shows_no_seam` (the CPU reference: strips side by side and one after another against whole pages, bit for bit), `strips_hold_the_whole_reach_once`, `a_strip_draws_only_what_meets_it`, `a_sheet_is_drawn_in_passes`, `a_narrow_page_has_few_strips`, `one_bar_and_a_button_take_no_cut`, `a_surface_that_turns_is_told`, `a_marked_surface_that_moves_turned_nothing`.

**Recorded breaks** (on instabox, in a git tree of its own, one at a time):

| Broken | Fails |
| --- | --- |
| the reach left out of the key | `key_changes_with_the_reach_alone`, `a_kept_layer_is_the_fresh_one`, `a_moved_surface_draws_its_backdrop_again`, `a_moved_length_never_reads_stale_rungs`, `key_changes_for_each_backdrop_change` |
| the region in its place | the first three |
| the region and its origin in its place, the key as it was | the first two |
| a tiny place stays glass; the least side one less | `a_place_too_small_falls_back`, `a_tiny_window_shows_no_dark_edge` |
| the page as wide as the widest and as high as the highest | `a_page_is_no_larger_than_its_strips`, `a_sheet_is_drawn_in_passes` and four more |
| the texture's rows not counted; no least strip | `one_bar_and_a_button_take_no_cut` and three more; `a_narrow_page_has_few_strips` and one more |
| strips not laid beside each other | `strips_hold_the_whole_reach_once`, `a_page_in_strips_shows_no_seam` |
| a strip drawn past its place; a run that keeps the rows of its first instance alone | `a_page_in_strips_shows_no_seam` |
| a pass that clears as far as its last strip; one strip wide | `strips_hold_the_whole_reach_once`, `a_page_in_strips_shows_no_seam` |
| the shrink held to the strip, not to the reach | `nothing_past_the_reach_shows`, `page_holds_an_odd_reach`, `glass_at_the_edge_reads_the_page_alone` and three more |
| each row of strips clears the level | `a_sheet_is_drawn_in_passes`, `a_page_in_strips_shows_no_seam` |
| every run drawn on every strip | `a_strip_draws_only_what_meets_it` |
| a marked surface's bounds, or how many surfaces there are, not hashed | `a_surface_in_anothers_place_is_told` |
| a marked surface that moves lets all go | `a_marked_surface_that_moves_turned_nothing` |

**The review's random checks, run again** (700 frames each, 2,100 for the kept layers; as shipped, and with strips of 6 to 34 rows): what lies past a reach changes 0 levels on 1,248 surfaces; no frame of 700 shows a texel no pass wrote (64 of 1,500 did); 1,109 kept layers, 0 not the fresh frame (125 of 2,956 were not); 3,387 strips past a page's first in 2,913 passes more, 0 levels from whole pages.

**Results.** (instabox, the shared tree as it was; one command, `glass-14/fix2/final.sh`.) Render 1,276 passed with and without `glass`, `public_api` 7, `shader_layout` 29. Core 1,501 and 1 failed with `glass`, 1,463 and 1 without; look-glass 54 and 1 failed, every integration test passed; widgets 1,540 and 1, the gallery 557 and 5, framebind-test 3 font pins: the known failures (`element_keeps_its_glass_apart`, `glass_choice_tokens_match_the_tables`, `measured_row_entry_frame_costs_its_pin`, `a_pick_tap_costs_its_pinned_count`, the font pins, the four golden tests with no Linux lines). Clippy with `-D warnings`, all targets, for the six crates, for render with no `glass`, on `aarch64-apple-ios` with and without `glass` (which type-checks the Metal code and its tests) and on `x86_64-pc-windows-msvc`; the function limits on the host and for the iPhone; `cargo doc`: clean. `check-size.sh` and `check-doc-facts.sh` pass. The MSL of the shrink and of the quad's backdrop variant was read beside the reference: the same clamp, the same maps.

**For a Mac** (`HANDOFF.md`, "Needs a Mac"): rows 1, 2 and 5a, and row 10, whose breaks are a script now (`glass-14/scripts/metal-breaks.sh`); each of its edits applies and type-checks for `aarch64-apple-ios`.

### Task 14, fix round 3 (2026-12-24)

The re-review of rounds 1 and 2 (`.superpowers/sdd/scratch/glass-14/REVIEW-3.md`) found one Important finding and four Minors, and noted that a press turned the glass into a flat fill. All were right; all are fixed. Built in the shared tree, nothing committed; every build and test ran on instabox, nothing on Metal.

**1, surfaces that turn into a secret's** (`draw_plan/glass/marked/mod.rs`). `turned_since` compared bounds with the last frame alone and missed three cases: a sheet that closes and opens again over a secret, a bar that fades out over one under its successor, two stacked surfaces that swap. `MarkedSurfaces` now keeps the number of surfaces and the marked places in a hash of their own: a change of either lets every target go, whatever the bounds. While both stay, the targets go when the marked surfaces and the others have both moved, as before; so a sheet over a secret that slides still remakes nothing.
- *Further ways looked at:* one of several marked surfaces goes and a glass one takes its place while a new one joins (told, by both bounds); a second surface turns while a third stays marked (told, by the places); a surface turns while the whole page scrolls (told, by the places). Tests hold them.
- *What cannot be told:* in one single frame a marked surface goes and another takes its place in the list, marked too, while the others stay, or takes its bounds as well. Nothing in the scene differs from a marked surface that moves, or from no change; only a name for each surface would tell it, and a scene has none. The targets then stay until they are idle or a purge. They are never shown.
- *What it costs:* where a marked and an unmarked surface move in the same frames (a page that slides with both on it), the targets are made again in each such frame, as in round 2.

**2, the shadow of an outline that starts a layer.** `Scene::place` moves the run of shadows pushed right before a shadow into the layer that shadow starts, by the same rule and code as `place_glass` (`new_layer_from`, `own_shadows`). A shadow meets nothing it moves past, so no pixel changes.

**3, a dropped surface.** `Glass::is_drawable` (new, public in `framebind-render`) says whether `push_glass` keeps a surface where the clip shows it. `paint_glass` asks it first in a build with the `glass` feature and then draws neither the shadow nor the outline. It does not ask for the reach, so a surface just outside its clip keeps its shadow. Without the feature the fallback is drawn whatever the model says, and its shadow with it. An element's own `Visual::shadow` is still drawn, as on any element with no fill.

**4 and 5, hover and press, as drawn.** `glass_touch.rs` reads pixels of the CPU reference (at `Touch` and `Compact`, both modes, both materials, five slider values) and holds a hover to 18 levels or more over the page of the mode, a press to 12 more than the hover, and what shows through a pressed button to 45 % or more of what shows at rest.
- *Hover on Clear over white* changed 6 levels, where a solid button changes 22 (255 to 233): Clear's curve gives white 1.076, and the overlay first used up the part past 1. The overlay now brings the curve to 1 for white as it comes in, by the square term, which leaves dark backdrops as they are. Clear changes 22 levels too. At rest nothing changes. Over a middle grey the hovered Clear is up to 4 levels darker than without it.
- *Press:* glass takes the look's `Hover` twice in place of `FillPressed` (`touched`, `framebind-widgets/src/hover.rs`). Not chosen: `Compact`'s press fill (0.20 and 0.36 of Apple's grey) is only 0.04 past the hover's 0.16 and 0.32, 5 levels over white; an alpha that gives the solid button's own pressed grey over the fallback is no step past the hover in dark, where the solid button's hover (57) and press (58) are one level apart. Twice the hover is a clear step past it for any look and keeps the square of what a hover keeps: 69 % of the glass in light, about half in dark. A look's `Hover` is laid over glass at an alpha of at most 0.4, so an opaque one does not flatten it either.
- *Solid buttons do not change:* they take `Hover` and `FillPressed` as before, and so do the opaque materials of Increase Contrast and power saving. The fallback drawn in place of see-through glass takes the glass's press.

Drawn at the middle of the button at `Touch`, over black, middle grey and white; the page of the mode is white in light and black in dark:

| Case | Slider | At rest | Hover, before | Hover, now | Press, before | Press, now |
| --- | --- | --- | --- | --- | --- | --- |
| light Regular | 0 | 102, 180, 252 | 105, 170, 231 | 105, 170, 231 | 209, 209, 209 | 107, 162, 212 |
| light Regular | 0.5 | 133, 195, 253 | 131, 183, 231 | 131, 183, 231 | 209, 209, 209 | 129, 172, 213 |
| light Regular | 1 | 178, 217, 253 | 168, 202, 232 | 168, 202, 232 | 209, 209, 209 | 160, 188, 213 |
| light Clear | all | 32, 154, 255 | 46, 148, 249 | 46, 144, 233 | 209, 209, 209 | 58, 140, 214 |
| dark Regular | 0 | 33, 132, 185 | 59, 129, 166 | 59, 129, 166 | 58, 58, 58 | 74, 127, 156 |
| dark Regular | 0.5 | 32, 132, 184 | 58, 129, 166 | 58, 129, 166 | 58, 58, 58 | 73, 127, 155 |
| dark Regular | 1 | 31, 84, 108 | 57, 95, 112 | 57, 95, 112 | 58, 58, 58 | 73, 101, 114 |
| dark Clear | all | 32, 154, 255 | 58, 145, 230 | 58, 141, 216 | 58, 58, 58 | 73, 137, 194 |

**6.** `GlassStyle`'s doc says that `ends_dp` may be negative. Round 2's Minor 6 has no test: the refusal (`BAD_STEP`, `encode_backdrops`) is in `metal/glass/mod.rs`, which is compiled for Apple targets only, takes a Metal command buffer, and is reached only by a pass whose own `begin` failed to make the page, which turns the pass off first.

**7, for the rented Mac.** `HANDOFF.md`, "Needs a Mac", is written for `on-mac.sh`, in groups that share a build, with what could change code first. `metal-breaks.sh` prints "NO TEST RESULT" with the exit code for a run that ends without a `test result` line. The NDK's clippy needs no Mac and no NDK: it ran on instabox for `aarch64-linux-android` and is clean. All ten edits of `metal-breaks.sh` apply and type-check for `aarch64-apple-ios`, and so do the picture tools.

**Tests, seen to fail on the code before the fixes** (first failing line; `fix3/logs/red.log`):

| Test | First failing line |
| --- | --- |
| `a_surface_back_over_a_secret_is_told` | "assertion failed: frame(&[(LOW, false), (TOP, true)]).turned_since(closed)" |
| `a_surface_under_its_successor_is_told` | "assertion failed: faded.turned_since(before)" |
| `stacked_surfaces_that_swap_are_told` | "assertion failed: frame(&[(TOP, false), (TOP, true)]).turned_since(before)" |
| `an_outline_that_starts_a_layer_takes_the_shadow_along` | "assertion `left == right` failed: both of the glass's, left: 2, right: 1" |
| `dropped_surface_draws_no_shadow_and_no_outline` | "assertion `left == right` failed: model 0, left: (0, 2), right: (0, 0)" |
| `hover_and_press_change_the_drawn_glass` | "Touch dark false Regular 0: 0 still shows" |
| `touched_glass_stays_see_through`, `a_hover_shows_where_glass_draws_white` (widgets) | panicked at `surfaces.rs:340` and `:362` |

`one_of_several_marked_is_told` passed before too; the breaks below fail it. Written with the code: `only_glass_with_a_nan_is_not_drawable`, `without_feature_a_nan_model_keeps_its_shadow`.

**Recorded breaks** (`fix3/breaks.sh`, on instabox in a git tree of its own, one at a time):

| Broken | Fails |
| --- | --- |
| the count and the marked places not asked | `a_surface_back_over_a_secret_is_told`, `a_surface_under_its_successor_is_told`, `stacked_surfaces_that_swap_are_told`, `a_surface_in_anothers_place_is_told` |
| the count, or the places, left out of their hash | `a_surface_in_anothers_place_is_told`; `stacked_surfaces_that_swap_are_told` |
| the bounds not asked | `one_of_several_marked_is_told`, `a_surface_in_anothers_place_is_told` |
| a marked surface that moves lets all go | `a_marked_surface_that_moves_turned_nothing` |
| a shadow that starts a layer leaves the ones before it; takes one that is not of its run | `an_outline_that_starts_a_layer_takes_the_shadow_along`; `a_shadow_that_starts_a_layer_leaves_one_with_a_quad_after_it` (added when the first run of this break failed nothing) |
| `is_drawable` with no look at the NaN | `only_glass_with_a_nan_is_not_drawable` |
| a dropped surface keeps its shadow; the reach asked in place of `is_drawable`; asked without the feature too | `dropped_surface_draws_no_shadow_and_no_outline`; `glass_past_a_clip_shows_its_shadow`; `without_feature_a_nan_model_keeps_its_shadow` |
| the press as the look's fill; as one hover | `hover_and_press_change_the_drawn_glass` (both), `touched_glass_stays_see_through` (the first) |
| no highest alpha on glass | `touched_glass_stays_see_through` |
| the part past white kept | `a_hover_shows_where_glass_draws_white`, `hover_and_press_change_the_drawn_glass` |

**Results** (instabox; `fix3/final.sh`, `last.sh`). Render 1,283 passed with and without `glass`, `public_api` 7, `shader_layout` 29. Core 1,502 and 1 failed with `glass`, 1,464 and 1 without; look-glass 54 and 1 failed, every integration test passed; widgets 1,542 and 1, the gallery 557 and 5, framebind-test 2 targets: the known failures (`element_keeps_its_glass_apart`, `glass_choice_tokens_match_the_tables`, `measured_row_entry_frame_costs_its_pin`, `a_pick_tap_costs_its_pinned_count`, the font pins, the four golden tests with no Linux lines). The golden lines written on Linux before and after this round are equal, so no hash, hidden count or cost of a scene moves. Clippy with `-D warnings`, all targets, for the six crates, for render with no `glass` and on `aarch64-apple-ios` with and without `glass`; the function limits on the host and for the iPhone; `cargo doc`: clean. `check-size.sh` and `check-doc-facts.sh` pass. instabox's `/data` was full, so the builds ran on its root disk (`fix3/on-box-root.sh`).

**For a Mac:** every row of `HANDOFF.md`, "Needs a Mac"; this round adds the turned surfaces' textures going on Metal (its rows 1 and 2) and the press by eye (row 14).

### Task 14 on Metal (2026-12-25)

Run on a rented Mac (macOS 26.6.2, Xcode 26.6), whose GPU is "Apple Paravirtual device": what it draws counts, its times do not.

- **Renderer:** `cargo test -p framebind-render --features glass`: 1,391 passed, 1 failed. Every glass frame lies within 2 levels of the CPU reference (4 allowed, `above=0` on every line), and Metal's validation (`MTL_DEBUG_LAYER=1`) refused nothing.
- **The failure was a race in a test:** `purge_wipes_glass_targets` read a target through a second command queue before the frame had ended. It waits now (`metal/tests/layer.rs`) and passed 10 of 10.
- **`metal_report_holds_render_and_gpu_time` fails there now and then** ("a completed buffer gives a GPU time"): that GPU often reports no time for a finished buffer. It is no finding of this task.
- **Breaks:** all nine of `metal-breaks.sh` fail the tests they name. Without `setViewport` every frame stays the same, so Metal's own viewport under a constrained target fits the target.
- **Scenes:** the Metal bound over the whole scene set passed; the look's tests passed, `a_dialog_over_glass_draws_every_surface` among them. The golden lines were written again: only S10 to S13 and the two glass calibrations moved, the plain hashes of S10, S11, S13 and "glass" with them, for the stronger shadow. The gallery's suite then passed, 578 of 578.
- **A steady frame allocates nothing** (`--release`, 4 passed).
- **Pictures:** the errors are those of the drawing before the strips, within 0.1 to 0.4 levels. The dialog hides the page's words in dark and light.
- **The Swift shell did not compile with Xcode 26.6** (Swift 6.3): a local value in `FontDiscovery.swift` had the name of the function it calls. It is renamed, in the template's copy too.
- **Times on a real M4** (the test programs built on the rented Mac and only run on the maintainer's, with other work on it, load 3 to 4; so the least of the runs counts, in µs of GPU time):

| Scene | Least | Beside |
| --- | --- | --- |
| Page, one bar at 3x | 249 | 251 in one piece over the whole texture |
| Page, a toolbar and a sidebar at 3024 x 1964 | 527 | 722 |
| Page, a full-screen sheet at 3x | 885 | 860: the four passes more cost 3 % |
| S10, glass bars, drawn again each frame | 1,090 | 844 for solid boxes: 1.29 times (the goal was 1.4); Clear 1,001, 1.19 times |
| S11, a glass sheet, drawn again each frame | 1,967 | 1,235 for solid boxes: 1.59 times |
| A bar, five buttons and a card at 1206 x 2622, with outlines | 1,145 | 943 without: 0.2 ms, because each outline is a filled shape under the whole surface. Kept: 2.4 % of a frame at 120 Hz. A ring in the glass shader would save it, at the price of a shader change on both backends; weigh it in task 11, with Vulkan's shader |

### Task 10, the rest (2026-12-25)

The fallbacks at run time: the weak GPU and the budget on Metal, and the two `Env` signals with what the Glass look draws for them. Built on `d2ecc1fca` in a copy, then merged into the shared tree by three-way merge; not committed. Scripts, trees and logs: `.superpowers/sdd/scratch/glass-10/`.

| Part | Where |
| --- | --- |
| The floor, the budget and the end of the session's glass, for every backend | `glass/session/mod.rs`: `GlassSession::start` and `note_frame`, `has_ended`, `MetalFamilies::draw_glass`; `GlassTime` (`glass/mod.rs`) |
| Metal keeps to it | `GlassPass::limit_on`, `limit`, `note_times`, `turn_off` (`metal/glass/mod.rs`); `MetalBackend::attach` calls the first, `SlotFrame::wait_slot` the third |
| The time, with the report off too | `Timing::take_glass_buffer` (`metal/report.rs`) |
| The signals | `Env::window_active`, `Env::backdrop_blur_available`, `App::set_window_active`, `App::set_backdrop_blur_available` (core); the `LookInput` fields and `with_*` of those names (widgets) |
| What the Glass look draws | `opaque` and `inactive_glass` (`look-glass/src/tokens.rs`), `inactive_anchors` (`model.rs`) |

**Where the plan no longer fits.**

- **An inactive window is not opaque.** The plan and design 17.6 quote the HIG as "inactive windows don't use materials". The page says that they "don't use **vibrancy** (an effect that can pull color into a window from the content underneath it), which makes them appear subdued" (read 2026-12-25). The captures of 2026-12-18 and 2026-12-22 (macOS 27.3) show what the system draws there: still glass, see-through and blurred, with no lens, no light at the rim, no sharp copy and no shadow, and a line of one pixel round it. "Whichever is closer to Apple's" decides, so the look draws that, and the plan's test `inactive_window_makes_look_opaque` is `inactive_window_draws_apples_inactive_glass`. Cost: a window behind another still runs the pass when what lies under its glass changes, under the same budget. To take the opaque surfaces instead, one condition moves in `glass_surface`.
- **`GlassPass::set_on` is not the switch.** It lets the targets go after the idle time and can turn the pass on again. The limits use `turn_off`, the path of a failed target: every texture zeroed and let go by that frame, for the renderer's life.
- **The time was read only with the report on.** It is read for a backend with a session too.

**Decisions.**

- **The session is the process.** A host drops its backend with a lost surface and makes another, which would bring glass back in the middle of a session (GP11 a). The end is a flag of the process; a later backend starts off and notes nothing.
- **Only `MetalBackend` has limits.** The off-screen renderer has none, so golden pictures do not depend on the machine's speed.
- **The floor** is `Apple6` or `Mac2` (GP6 a). It leaves out the A12 iPads that run iPadOS 26 (iPad 8, iPad mini 5, iPad Air 3; `Apple5`): they draw solid surfaces. To give them glass is the maintainer's decision. **A virtual Mac** answers `Apple5` and `Mac2`: `Mac2` lets it draw glass, and the budget judges it. On the rented one the pass over a 400 px page took 0.73 ms at the least and 0.79 ms in the median of 598 times, and the glass stayed on for 600 frames.
- **What counts neither way:** a frame that kept every backdrop (it has no such command buffer), one whose buffer carried an atlas upload, a buffer that reports no time or one under 1 µs, and a buffer replaced before it completed. A time that a frame report read first is kept for the count.
- **Only continuous drawing counts** (the review's I1). The run is 30 timed frames over the budget in a row that span at least 500 ms (`GLASS_BUDGET_SPAN`), and a timed frame drawn more than 100 ms after the one before (`GLASS_RUN_GAP`) starts it again. What the GPU took for the glass of the one before is added to the 100 ms: else a GPU so slow that its glass alone takes 200 ms would start the run again at every frame and never lose its glass. The time of the draw comes in with the GPU time (`GlassTime`), so the rule is tested with no clock.
- **Every backend of the process ends its glass** (M3): `GlassPass::begin` asks `has_ended()`, so a second window whose backdrops are all kept, and which therefore reads no time, turns to fallbacks at its next frame.
- **The switch falls before the frame is planned,** in the slot's wait, so the frame that finds the thirtieth time is itself drawn with fallbacks. With two frames in flight that is the 32nd. Metal draws in full, so every surface is redrawn; for a backend with partial redraw, `the_switch_to_fallbacks_damages_every_surface` holds the walk to it.
- **A skipped frame delays the zeroing.** When the frame that turns the pass off gets no drawable, the textures keep their pixels until the next drawn frame, a purge or the drop, as they do while nothing on the screen changes.
- **Secrets.** After the switch no surface reads a backdrop, a fallback's fill is opaque, and nothing turns the pass on again. The inactive glass is the same kind of instance: a surface over a secret still draws its fallback.
- **Which setting wins:** Increase Contrast, power saving and no blur (opaque), then Reduce Transparency (frosted), then the inactive window, then the material.
- **The renderer's command buffers go in the drop's pool:** the timing can keep one with the report off now, so the drop lets it go with the slots'.

**Is 2 ms a sensible limit?** It is 24 % of a frame at 120 Hz (8.33 ms) and 12 % at 60 Hz (16.67 ms). At 120 Hz it leaves 6.3 ms for the rest, so it is right there; at 60 Hz it is strict and errs to the solid side, which costs looks and not frames. One limit for both keeps the rule free of the display's rate. **On an M4 a full-screen sheet is close to it.** (This replaces the claim that an M4 cannot trip, which rested on a time of Task 9's first drawing.) The least time of the sheet is 0.89 ms at a high clock; at the clock the GPU keeps with one frame every 8 to 16 ms it takes about 2 ms (the table below), and in one of four runs all 50 frames drawn 16 ms apart were over. That is a run of 30 over 500 ms, so the glass can end on such a machine while a sheet lies over content that moves. The number is provisional; a higher one, or none on a Mac, is the maintainer's decision. **Not known:** a physical Mac's times, and an iPhone's. An A13 has far less GPU than an M4 and could pass 2 ms on a full-screen sheet over moving content; task 12's measure decides whether the number stays. A bar alone is a third of the sheet.

The current drawing by the pause between two frames (`glass_time_by_gap`, release, one sheet of 1206 x 2622, 50 frames for each pause, four runs on the rented Mac; its GPU is virtual, so its times are noisy):

| Pause | Median of each run, µs | Frames of 50 over 2 ms | The most in a row (runs 3 and 4) |
| --- | --- | --- | --- |
| 8 ms | 1,932; 2,054; 1,843; 1,880 | 7; 39; 1; 2 | 1; 2 |
| 16 ms | 2,130; 3,599; 1,953; 1,710 | 28; 50; 17; 2 | 4; 1 |
| 50 ms | 2,032; 1,910; 2,103; 1,760 | 26; 16; 34; 8 | 12; 2 |
| 100 ms | 3,626; 2,513; 2,158; 2,047 | 43; 50; 48; 28 | 25; 9 |
| 250 ms | 3,882; 2,503; 10,170; 2,237 | 50; 49; 50; 50 | 50; 50 |
| 500 ms | 4,218; 2,293; 2,203; 29,363 | 50; 50; 39; 48 | 30; 32 |
| 1,000 ms | 2,877; 2,751; 38,457; 2,223 | 50; 47; 46; 44 | 41; 30 |

So the rule without the pause would have ended the glass of this M4 at 250 ms and at every longer pause.

**What the time costs with the report off:** 7 to 8 ns a frame that did glass work, against 3 ns for the call that reads nothing (a million reads of a finished buffer, release). No heap operation (`a_steady_frame_allocates_nothing_within_budget`). A frame that kept its backdrops reads nothing.

**The inactive tables** are fitted as the active ones were, on the same probe's captures: the tone on every channel that the capture did not clip (`inactive3.py`), the blur as the Gaussian nearest to two steps (`inactive4.py`). Mean error 1 to 2 levels on up to 37 colours; at most 2 on a grey; up to 25 on a full green in dark and 18 on a full blue in light. The slider's 0.25 and 0.75 are halfway between captures. Clear's blur is captured at 0.5 alone. A sheet keeps its level's shadow, which the look does not take away with the window. No picture of the finished look in an inactive window was compared: no host sends the signal.

**For the Apple host** (the signal does nothing until it is built):

1. `framebind-host`, `HostCore`: `window_active: bool`, true at start, and `pub fn window_active(&mut self, active: bool) -> bool`, a copy of `increase_contrast` that calls `App::set_window_active`.
2. `framebind-apple`: `pub extern "C" fn framebind_host_set_window_active(host: i64, active: bool) -> bool` beside `framebind_host_set_display`, through `guarded("framebind_host_set_window_active", false, ..)` and `host_of`; in `host.rs` `set_window_active`: the core's call, then on a change `want_frame()` and the line `window_active=<true|false>`. True when it changed, and then a frame is wanted; false for no change and for a handle that names no host. It takes a `bool`, so there is no code to refuse. Header: `bool framebind_host_set_window_active(framebind_host_t host, bool active);`, in both copies (the template's too), `tests/header.rs`, and the `nm` fixtures of `build-apple.sh`.
3. Tests: `window_active_reaches_env_once` (start true, a repeat returns false and asks for no frame, a change returns true and a frame is wanted), `window_active_refuses_a_dead_handle`.
4. Swift: `HostSession.setWindowActive(_:)`. On the Mac, `HostApp.windowResignedKey()` sends false and `windowBecameKey()` true, each followed by the driver's frame as `setDisplay`'s callers do, and the app sends `window.isKeyWindow` once right after `window.makeKeyAndOrderFront(nil)` in `applicationDidFinishLaunching`, which also covers a launch in the background; until then the signal keeps its start, true. `makeHostView` must not send it: it runs before the window is ordered front, so the value there is false and every window would open with inactive glass. The system's own panels and sheets take the key from the window while it stays main; whether AppKit then keeps the active glass is to verify there (the captures' probe overrode key and main together), and if it does, the value is `isKeyWindow || isMainWindow`. The iPhone and iPad shell never calls it.

**For the Android host** (GP7 a). **Decided 2026-12-26: not sent.** Our glass does not follow Android's system blur setting. Phone makers switch it off on phones that can draw our glass, which does not use the system's blur at all; the battery saver already gives solid surfaces (`Env::power_saving`), and the framework has its own GPU floor and time budget. So b holds, and `Env::backdrop_blur_available` stays for a host that needs it. It was built and taken out before its commit. What it was:

1. `HostCore::backdrop_blur_available(&mut self, available: bool) -> bool`, true at start, as above, and `Host`'s one-line forward.
2. `RustBridge`: `@JvmStatic external fun nativeBackdropBlurAvailable(host: Long, available: Boolean): Boolean`, main thread; Rust `Java_dev_framebind_host_RustBridge_nativeBackdropBlurAvailable`, a copy of `nativePowerSaving` (`guarded(.., JNI_FALSE, ..)`, `app(host)`). A `jboolean` has no bad value; the check is the handle: a call before the app exists, or after it is destroyed, returns false and changes nothing, with a test.
3. Kotlin, API 31 and later only: an object `BackdropBlur` like `PowerSaving`: `read(context)` is `windowManager.isCrossWindowBlurEnabled`, `register` is `addCrossWindowBlurEnabledListener(mainExecutor, listener)` and `unregister` its twin. `HostActivity.syncBackdropBlur()` runs in `onCreate` before the first frame and in `onStart`; the listener lives from `onStart` to `onStop`. Below API 31 nothing is sent and the value stays true.
4. An app that installs the Glass look on a phone whose system blurs nothing then gets opaque surfaces, also where Vulkan could draw the glass.

**Built (2026-12-26).** The Apple host as above, with these answers and changes:

- **The value on the Mac is the key or the main window** (`HostWindow.looksActive`), so the window's main state is heard too (`windowDidBecomeMain`, `windowDidResignMain`): an app left while a panel has the key resigns main alone. Apple's pages say that `followsWindowActiveState` follows "the window" being active, that views in the key window should appear active and that some, a window's toolbar, stay active in the main one (`appearsActive`), and that inactive windows are those not in the foreground (HIG, Windows). Which one a material follows was measured on macOS 26.6.2 with a window of our own that holds an `NSVisualEffectView` in that state, one always active, one always inactive and an `NSGlassEffectView`:

| The window | Key, main | The materials |
| --- | --- | --- |
| In front | yes, yes | active |
| The font panel has the key | no, yes | active, no pixel changed; the default button and the switch lose their colour |
| A sheet has the key | no, yes | active under the sheet's dimming: equal to the view that is always active |
| Another window of the app in front | no, no | inactive |
| Another app in front, with the panel key or not | no, no | inactive |

- **Controls apart from the glass (2026-12-27).** AppKit's controls follow the key window alone, so the host sends that too (`Env::window_focused`, `framebind_host_set_window_focused`): behind a sheet or the About panel ours keep the glass and lose the accent, the caret and the focus border.
- **The first value** is right at a launch from the Finder: AppKit makes the window key and main inside `makeKeyAndOrderFront`. At a launch in the background it is false until the app comes to the front.
- **In the gallery** the About panel changes no pixel of the glass (its controls go grey since 2026-12-27, with one line `window_focused=false`); another app in front logs `window_active=false` once.
- **Android:** nothing is sent (above). The battery saver's path: `PowerSaving.read` (`PowerManager.isPowerSaveMode` or a low-RAM device), sent before the first frame, on each start and on each change, `nativePowerSaving`, `HostCore::power_saving`, `Env::power_saving`, the look's opaque surfaces. Tests: `PowerSavingTest` (Kotlin), `power_saving_change_redraws_readers_in_a_frame` (the Android host) and `power_saving_draws_solid_surfaces_until_it_ends` (the look). No phone was used.
- **Secrets and the end of the glass:** `no_window_or_blur_state_shows_a_secret_through_glass` (the look), `window_active_reaches_the_backend_only_as_a_scene` (the host) and `no_window_or_blur_state_brings_the_glass_back` (Metal).

**For task 11 (Vulkan).** At creation `GlassSession::start(<the device has the formats and timestamps>, &mut warnings)`, `None` being fallbacks from the first frame. For each frame whose fence has passed, `note_frame(<GlassTime: when the frame was drawn, and the glass passes' time; or None>, &mut warnings)`; false means: release and zero the glass images, and plan this frame with `GlassForm::Fallback`. Before each frame is planned, `has_ended()` with a session held means the same. `None` for a frame that kept every backdrop or carried an upload in the timed span. The module's `expect(dead_code)` stays right while `MetalFamilies` has no caller off Apple systems. A device that is too weak notes `GlassGpuTooWeak` through the same call.

**Failing first,** with the behaviour taken out and the names in place:

| Taken out | Tests that fail, with the first failing line |
| --- | --- |
| The floor and the budget | the five `glass::session` tests but the floor's own: `session/tests.rs:51`, `assertion failed: GlassSession::start(false, ..).is_none()`; `:68`, `the thirtieth` |
| Metal's limits | `weak_gpu_draws_every_glass_as_fallback`: `a weak GPU: every surface its fallback`, `left: 22401`, `right: 0`; `a_spent_budget_zeroes_and_draws_fallbacks`: `the switch: every surface its fallback`, the same numbers |
| The signals' writes | `window_and_blur_repaint_a_binding_once`: `the binding ran once more`, `left: 1`, `right: 2` |
| The look's input | `window_and_blur_reach_the_look`: `false`, `left: [[0.00303527, 0.5775805, 0.18782076, 1.0]]`, `right: [[1.0, 1.0, 1.0, 1.0]]` |
| The look's two conditions | `blur_unavailable_makes_look_opaque`: `dark false Touch reduce false`; `inactive_window_draws_apples_inactive_glass`: `dark true, grey 0, anchor 0: 12.6` (a first table; the fitted one is within 2); `inactive_glass_has_no_lens_light_or_shadow` |

And for the review's fixes:

| Taken out | Tests that fail, with the first failing line |
| --- | --- |
| The run's time and the least time (I1, M6) | `frames_far_apart_never_end_the_glass`: `session/tests.rs:111`, `left: Some(30)`, `right: None`; `a_run_lasts_half_a_second`: `:101`, `left: Some(30)`, `right: Some(64)`; `a_time_under_a_microsecond_is_none`: `:159`, `the run went on` |
| The same on Metal | `frames_far_apart_keep_the_glass`: `a caret's blinks: pixels over 4 levels, the largest 167`, `left: 22401`, `right: 0` |
| The second backend's question (M3) | `a_second_window_ends_its_glass_too`: `the other window: every surface its fallback`, `left: 22401`, `right: 0` |
| The textures kept over a skipped frame (M5) | `a_skipped_frame_leaves_the_zeroing_to_the_next`: `texture 0 holds pixels` |

**Recorded breaks** (`breaks.py linux` and `mac`; each alone, the file put back):

| Break | Fails |
| --- | --- |
| The run counted as a total | `budget_trips_after_thirty_frames` |
| A frame with no time ends the run; counts as over | `reused_frames_do_not_count` (each) |
| The end is not kept | `a_weak_gpu_starts_no_glass`, `glass_does_not_come_back_in_a_session`, `budget_warning_noted_once` (`61` for `1`) |
| A new backend starts anew | the first two of those |
| The floor at the A12; `Mac2` not read | `the_floor_is_the_a13_or_mac2` (each) |
| Placed glass hashed as its fallback | `the_switch_to_fallbacks_damages_every_surface`, `a_change_of_placed_glass_is_damage` |
| An equal value writes the signal | `equal_window_and_blur_want_no_frame` |
| The inactive window beats the settings | `display_settings_beat_an_inactive_window` |
| The active model in an inactive window | `inactive_glass_has_no_lens_light_or_shadow`, `inactive_window_draws_apples_inactive_glass` |
| The layer backend sets no limit | `the_layer_backend_keeps_to_the_budget`, `the glass went` |
| A weak GPU leaves the pass on | `weak_gpu_draws_every_glass_as_fallback` |
| The spent budget leaves the pass on; the targets are kept; they go unzeroed (`texture 0 holds pixels`); the switch turns it on again; no time read without a report | `a_spent_budget_zeroes_and_draws_fallbacks` (each) |
| Uploads are timed | `only_timed_glass_frames_count` |
| A report swallows a time | `a_time_a_report_read_still_counts` |
| A pause goes on with the run | `frames_far_apart_never_end_the_glass` |
| The run needs no length | `a_run_lasts_half_a_second` |
| The gap forgets the GPU's own time | `a_gpu_that_fills_the_gap_itself_ends_the_glass` |
| The gap counted from the run's first frame | eight of the ten `glass::session` tests |
| A time under 1 µs counts | `a_time_under_a_microsecond_is_none` |
| The second backend drops its session and stays on | `a_second_window_ends_its_glass_too` |
| A frame timed a second before its draw | `a_frame_is_timed_from_its_draw` |
| A kept time given the next frame's draw, or a report's time the moment it was read | `a_time_a_report_read_still_counts` (each) |

**Results** before the review, all on a tree of `d2ecc1fca` and this work alone. Those after its fixes follow the list.

- instabox: render 1,271 passed with and without `glass`; core 1,471, and 1,509 with `glass`; look-glass 111; host 613. Widgets 1,533 and 1 failed, the gallery 548 and 5, framebind-test 198 and 3: the same nine tests fail on `d2ecc1fca` itself (`measured_row_entry_frame_costs_its_pin`, `a_pick_tap_costs_its_pinned_count`, the four golden tests with no Linux lines, three font pins).
- The rented Mac, `MTL_DEBUG_LAYER=1`: render with `glass` 1,405 passed in the first run; later runs 1,404 and the known `metal_report_holds_render_and_gpu_time` (this GPU gives no time now and then: 7 of 12 runs fail on `d2ecc1fca`, 4 of 12 with this work). The gallery 578 of 578, no golden line moved; the Metal bound over the whole scene set passed; look-glass passed. `a_steady_`, release: 5 passed, twice.
- Clippy `-D warnings --all-targets`: the six crates on Linux, render with `glass` too; render for `aarch64-apple-ios` with and without `glass`; render and host for Android; render (both ways), core, widgets, the look and the gallery on the Mac. The function limits, `cargo doc`, `rustfmt --check`, `check-size.sh` (`file sizes: ok`) and `check-doc-facts.sh` (`328 rows, 421 constants agree`): exit 0. For `aarch64-apple-ios`, core, widgets and the look were linted without their tests.
- The shared tree after the merge, other sessions' work in it: render with `glass` on the Mac, 1,480 passed and the same one failed.
- Not run: a real iPhone or M4, and the app itself.

After the review's fixes, on a tree of `5c3c86563` and this work alone:

- The rented Mac, `MTL_DEBUG_LAYER=1`: render 1,451 passed with `glass` and 1,452 without, look-glass 112, core 1,483, widgets 1,534, none failed; `a_steady_`, release: 5 passed. Clippy `-D warnings --all-targets` for the Mac and `aarch64-apple-ios` (render with and without `glass`, core, widgets, the look), the function limits and `cargo doc`: exit 0.
- instabox: the whole workspace, 9,372 passed and 11 failed; the same 11 fail on `5c3c86563` itself (`only_dependencies_with_a_reason_are_exact`, the nine named above and `raster_corpus_hashes_are_pinned`). Render 1,277 with and without `glass`, core with `glass` 1,521. Clippy `-D warnings --all-targets` for the workspace, and render with `glass` for Linux, `aarch64-apple-ios` and Android; the limits, `cargo doc`, `cargo fmt --check`, `check-size.sh` and `check-doc-facts.sh` (`332 rows, 428 constants agree`): exit 0.

**Files.** New, whole: render `src/glass/session/{mod,tests}.rs`, `src/metal/tests/glass_limits.rs`. Mine alone: render `src/glass/mod.rs`, `src/metal/{device,mod,no_glass,report}.rs`, `src/metal/tests/{glass_pass,layer,mod}.rs`; look-glass `src/model.rs`, `README.md`; core `src/app/{env_and_root,host_settings}.rs`, `src/tests/density.rs`. Shared, my hunks:

| File | Hunks |
| --- | --- |
| render `src/metal/glass/mod.rs` | the "limits" paragraph, `ended`, `session`, `limit_on`, `limit`, `is_timed`, `note_times`, `turn_off` and its callers (task 11 moved the constants out) |
| render `src/metal/backend.rs` | `limit_on` in `attach`, `gpu_family` through `apple_family`, the test's `core` |
| render `src/metal/render_core.rs` | `wait_slot`'s glass times |
| render `src/damage/tests/mod.rs` | `the_switch_to_fallbacks_damages_every_surface` |
| core `src/view/mod.rs` | the two `Env` fields |
| widgets `src/look.rs`, `src/tests/look.rs` | the two fields, their `with_*`, `app_input`; `window_and_blur_reach_the_look` and `test_theme`'s `solid` |
| look-glass `src/{lib,tokens,tests}.rs` | the module doc's fallback lines; `with_inactive_edge`, `inactive_glass`, `opaque`'s doc, `glass_surface`; the five tests from `blur_unavailable_makes_look_opaque` to `display_settings_beat_an_inactive_window` |
| `CHANGELOG.md` | one entry, "glass ends for the session on a weak GPU or over its time budget" |
| `docs/architecture.md` | the rows `window_active`, `backdrop_blur_available`, `GLASS_BUDGET_NS` (with `GLASS_BUDGET_SPAN` and `GLASS_RUN_GAP`), `MIN_APPLE_FAMILY` |
| `docs/reference/framebind-{core,render,widgets}.md`, `docs/public-api/framebind-{core,widgets}.txt`, the design's 17.6 (one row) | the lines with these names |

**2 ms stays for now.** The times above are the virtual GPU's. On a real M4 the same day the glass work of a full-screen sheet over moving content took 0.40 ms at least and 0.46 ms in the median, and that of the glass bars 0.40 and 1.20 ms, on a busy Mac ("Task 14 on Metal").

**Open:** an iPhone's glass time against the 2 ms (task 12); whether the A12 iPads get glass; the two hosts' exports above; the key and main question on the Mac.

### Task 11 (2026-12-25)

Vulkan draws the glass: Android now, and Linux and Windows with the same code. Built in the shared tree beside the pictures and task 10, which were committed first (93e00e268, 610ca53ef); not committed. Scripts and logs: `.superpowers/sdd/scratch/glass-11/`.

| Part | Where |
| --- | --- |
| The pass: when it runs, its command buffer, its time, its end | `vulkan/glass/mod.rs` (`GlassPass`); `no_glass.rs` in a build without the feature |
| Render passes, their dependencies, the steps carried out | `vulkan/glass/passes.rs` |
| An image, its views and its memory; a layer's images and the page; how one goes | `vulkan/glass/image.rs`, `targets.rs`, `kept.rs` |
| Pipelines, sampler, sets; what a device must have | `vulkan/glass/pipelines.rs`, `support.rs` |
| Pass B's glass shader | `shaders/glass_depth.wgsl` |
| Moved out of Metal, now shared | `draw_plan/glass/sizes/` (sizes, idle time), `draw_plan/glass/blur_params.rs`, `PushBlock` (`pipelines.rs`), the test scenes (`glass_scenes.rs`) |
| Whole quads for the backdrops | `pack/mod.rs` (`Packed::whole_quads`), `pack/opaque/mod.rs` (`Splitter`), `GlassPlan::backdrop_quads` |
| Partial redraw | `DamageTracker::grow_pending`, `PartialRedraw::grow`, the reach in `placed_glass`'s hash |
| Vulkan with no window, for tests | `vulkan/headless/mod.rs` |

**Where the task's text no longer fits.**

- **The page and the shrink.** The task was written for a backdrop drawn at half size. Vulkan carries out the shared plan as Metal does: a page at full size in strips, the shrink, the ladder, a light blur of its own.
- **A command buffer of its own, not the frame's.** It goes first in the same submission, with the atlas uploads. The frame's buffer waits for the swapchain's image; the glass does not, so it can start early and its time holds no wait for the display.
- **No barrier but the passes' own.** Every image rests in one layout; two external dependencies order each pass after every earlier use and before every later read.
- **The number at byte 200 is no attribute.** The glass instance feeds 16 attributes, all that every device takes. Each run of surfaces pushes a base, and the shader adds the slot (`Step::GlassBase`). The number is still stamped, and a test holds the two equal.
- **The damage grows in the history, not on the frame alone.** An image that missed the frame then gets the glass's pixels too, and the bound of half the surface is checked on the grown region.
- **Nothing is transient.** Each image is sampled at other pixels than the one being drawn, so none can live in tile memory alone. What saves bandwidth: levels start from a clear with no load, and a pass that keeps what lies beside it covers whole tiles of its own place.
- **Images are zeroed by a pass, not by a transfer,** so they need no transfer usage and a driver can keep them compressed. A driver that does can also carry the zeroing out in its compression data alone and leave the old bytes in memory: every texel then reads 0, and the next owner of the memory may not (D-SEC-11, "Cost", names one).
- **`release_now` zeroes on the idle device** at a purge, in a step of its own (the fix round), and at the drop; a frame's own releases wait for that frame's fence.

**Found by the device tests: a backdrop needs whole quads.** The opaque path, on by default on Vulkan and unknown to Metal, cuts opaque quads into pieces, so the scene's index found the wrong bytes and every page showed the clear colour alone. The packer writes the quads that the frame's backdrops draw once more, whole, after its arrays; a frame they do not fit in is packed uncut. A bar costs 27 quads, 2.6 kB of the ring, in a frame that draws a backdrop.

**Decisions.**

- **The floor:** there is none by the GPU's name. A device that lacks a format feature, the page's size, the mip levels or timestamps notes `GlassGpuTooWeak` and draws fallbacks for the session; any other is judged by the budget.
- **Lab checks that draw a frame before its backdrops** (replay, readback, opaque, retention) hold every surface to its fallback.
- **The outline as a ring in the glass shader** (task 14's note asks to weigh it here): not now. It saves 0.2 ms on an M4 for seven surfaces and changes the shader of both backends; a phone's time decides whether it is worth it. (Decided on 2026-12-26: not built. The phone took 0.61 to 1.74 ms of glass, 0.91 ms on average, with photos under it, and the limit is 2 ms.)
- **Pictures** are in no backdrop, on either backend: the shared plan leaves them out, from the time no backend drew them. Glass over a photo would show what the photo hides, so it draws its solid fallback (the fix round below). What it takes to end that is under "Open". (Ended on 2026-12-26, see "Pictures behind glass (2026-12-26)" below.)

**Memory and passes** at 1268 x 2756 px, blur 60 px for the bar and the button and 102 px for the sheet, over 14 cards of 8 words (from the images the backend made; "passes" are the page's, the shrink's and the blur's):

| Frame | Half-size backdrop and light blur | Smaller levels | Page | While it moves | At rest, after 10 s | Passes |
| --- | --- | --- | --- | --- | --- | --- |
| A bar | 2 x 0.66 MB (640 x 256) | 0.22 MB | 2.62 MB (1280 x 512) | 4.15 MB | 1.53 MB | 1 + 1 + 8 |
| A bar and a button | those and 2 x 0.26 MB (256 x 256) | 0.31 MB | 2.62 MB | 4.76 MB | 2.14 MB | 2 + 2 + 16 |
| A full-screen sheet | 2 x 3.60 MB (640 x 1408) | 1.20 MB | 5.24 MB (1280 x 1024) | 13.65 MB | 8.41 MB | 3 + 3 + 9 |

The button's reach meets the bar, so it is in a glass layer of its own. "At rest" is after a frame drawn 10 s later: nothing wakes for it.

**The APK.** `framebind-look-glass` turns the feature on, for the Android gallery as for Apple's, so no build file changes. It adds 192,512 bytes to `libframebind_gallery_android.so` (8,330,000 to 8,522,512, arm64, release, stripped) and 72,059 compressed. Linked on Linux with no NDK, its own static parts left out of both numbers.

**What the tests are.** lavapipe (Mesa 25.0.7) through the backend itself, over a surface with no window: 51 tests, among them each of Metal's glass tests that means something here (not ported: the wait for a second command buffer, which one fence covers; the leak after a failed wait at the drop, which is the backend's; the on and off switch, which Vulkan does not have). The largest difference from the reference is 2 levels on every scene, 4 allowed, as on Metal, and 0 for content that crosses the reach. The device is told to fill new image memory with one byte, so a texel no pass wrote shows. Vulkan's validation layer (1.4.309), with the check of every barrier and of what shaders read, reports nothing of the pass; the one message left is the harness's own (testing guide, section 19).

**Every read, and what bounds it:**

| Read | Bounded by | Fails without it |
| --- | --- | --- |
| Backdrop draws read the ring | the arrays the packer kept, and for quads its whole copies | `a_split_frame_keeps_backdrop_quads_whole`, `glass_frames_match_the_reference` |
| Backdrop glyphs sample the atlases | the frame's own uploads run before them in the same buffer; no draw with no atlas | `every_kind_lies_under_glass`, and the layer |
| Each draw's pixels on the page | the scissor of its strip, the render area | `a_page_cut_into_strips_matches`, `glass_frames_match_the_reference` |
| The shrink samples the page | every tap held to the surface's reach inside its strip | `a_reach_keeps_out_what_lies_past_it` |
| A blur pass samples a level | every tap held to the surface's place on that level | `each_backdrop_stays_in_its_place` |
| Their pixels in the target | the scissor of the place, the render area of a pass that keeps | `each_backdrop_stays_in_its_place`, `a_page_cut_into_strips_matches` |
| The main pass samples the backdrops | each read held half a texel inside the surface's place (`inside_place`) | `a_page_cut_into_strips_matches` |
| Any of them after an earlier write | the two dependencies of each pass | the layer: `SYNC-HAZARD-READ-AFTER-WRITE`, `-WRITE-AFTER-READ`, `-WRITE-AFTER-WRITE` |
| Memory no pass wrote | each new image zeroed whole first | `a_new_image_shows_nothing_of_its_memory` |
| A backdrop of an older frame | its key; forgotten after a failed frame, dropped instances, an upload, a new swapchain, a release | `a_frame_that_failed_trusts_no_target`, `a_frame_that_dropped_instances_keeps_no_blur`, `an_atlas_upload_blurs_again`, `a_new_swapchain_blurs_again`, `targets_released_after_idle` |

**Failing first.** The code and its tests were written together, so the first failing line of each test is the one its break gives. Two tests failed for real first: every device frame (`two bars: ImageDifference { differing_pixels: 22404, max_channel_delta: 74 }`, the pieces above), and `a_reach_that_grows_alone_is_damage`, which passed with its guard out until it took a reach that grows inside one half-size texel.

**Recorded breaks** (`breaks.py`, 64, each alone, the file put back): each fails the test it names; one, going on without an image the device refused, crashes the run instead. They take out: the clamps (4), the scissors (3), the render areas (4), the dependencies and the order of the submission (4), the zeroing (7), the freeing (2), the idle times (4), the keys (5), the damage's growth, its bound and the reach in the hash (5), the depth numbers and test (3), the whole quads (3), the lab checks' hold (1), what a device must have (2), the session's limits (3), a refused image (1), the page's format and clear (2), the rungs (2), and nine more, one for each test the others left: a layout, an image's use, the sampler, a set's bindings, a time read twice, damage that grows by every surface, the fallback hashed for every surface, a kept backdrop's quads, the format list.

**Results.** On the shared tree, other sessions' work in it; the last point is this work alone on 93e00e268.

- Linux (lavapipe): render 1,401 passed with `glass` and 1,401 without (the unit tests build the pass in both). Core 1,510, and 1,548 with `glass`; widgets, look-glass, the gallery, framebind-test, framebind-android, the Android gallery and host: 3,504 passed. Ten tests fail that this work does not touch: `measured_row_entry_frame_costs_its_pin`, `a_pick_tap_costs_its_pinned_count`, the four golden tests with no Linux lines, three font pins, and `a_link_into_proc_or_sys_is_refused` (Daytona alone); and two that other uncommitted work moved, core's `element_keeps_its_glass_apart` and look-glass's `glass_choice_tokens_match_the_tables`.
- The rented Mac, `MTL_DEBUG_LAYER=1`: render with `glass` 1,549 passed; the frames as before, at most 2 levels, `above=0` on all 64 lines. Without the feature 1,549 and the known `metal_report_holds_render_and_gpu_time`.
- Clippy `-D warnings --all-targets` with and without `glass`: Linux, Android, Windows, macOS and `aarch64-apple-ios`. The function limits on Linux and Android, `cargo doc` with and without `glass`, `rustfmt --check` on every file of this work, `check-size.sh` (`file sizes: ok`), `check-doc-facts.sh` (`379 rows, 479 constants agree`): exit 0.
- This work alone on 93e00e268: render 1,401 passed with and without `glass`, core's unit tests with `glass` 1,516 and look-glass's 58, clippy, the function limits, `cargo fmt --check`, `cargo doc` and the two scripts: exit 0. On the rented Mac 1,532 passed and the known GPU-time test failed; clippy for Android, Windows, iOS and macOS: exit 0.
- **A run with no result.** One of the first 100 runs of the render tests on the 48-core machine at Daytona ended without naming a test; its exit signal was not kept. 96 runs after it, up to four at once, passed. Mesa's headless surface crashes when a failed frame gives its image back, and 48 devices of 48 threads ran at once; the harness now does neither (at most four devices, and no such call), and 56 more runs passed. The cause was found on 2026-12-26 ("Second review" below).
- Not run: a phone, an Android build with Gradle (no build on the maintainer's Mac), Windows.

**Fix round (2026-12-26),** after the security review of this work alone (`.superpowers/sdd/scratch/glass-11/REVIEW.md`; three findings of weight, nine small ones; the secrets rule held):

- **A failed release is told.** Freeing the glass images at a purge is a step of its own (`PurgeOps::free_glass_images`), after the pictures, each only when the one before it succeeded, and the purge returns its error. It sat inside the wipe, which dropped the error, and the drop ran it a second time on a command buffer the GPU could still be using. After a clear that failed the drop now wipes the mappings, submits nothing (`wipe_mappings`) and leaks every object. The lab's rotation images were cleared a second time there too; that is gone with it, and no test holds it, since the harness's surface never needs those images.
- **Metal, looked at and not changed in this round:** since a2958fd22 its purge frees no target it could not clear, clears it again with the pictures and returns that error; only a failure in the last `forget_damage` was not told, which "On the pictures of Metal" below ends. No memory is used after it is freed: a Metal command buffer keeps its textures and is never reset.
- **Glass over a picture is solid** (decided on 2026-12-26, after the review), on every backend, in the shared plan: `draw_plan/glass/pictures.rs`. The plan and `MarkedSurfaces`, which lets the images go, ask the same functions. It looks at the scene, not at the slots, so on a backend that draws no pictures the glass over one is solid as well. (Ended on 2026-12-26, see "Pictures behind glass (2026-12-26)" below.)
- **Guards with no test** now have one, but the stage of the first timestamp: a software device gives one time for both, and the comment at `SPAN_START` says what stands in for it. What decides whether a device draws glass is a function of its answers and its clock (`Support::draws_glass`), and two tests change a real device's answers and see the pass end.
- **Small:** a device with no timestamp pool draws no glass (`GlassPassFailed`); an image is held to the framebuffer's limits too; the tests' frames are drawn at a moment the test moves, not at the clock's; the allocation test compares with the pass off.
- **From the review's random tests** two are kept, small and with fixed seeds (`vulkan/glass/tests/random.rs`): 160 frames (320 since the second review), pictures among them, equal a full redraw on a device that keeps nothing, and in 180 frames with secrets no image of the pass holds a secret's colour.
- **Breaks:** 27 more, each alone, each failing the test it names.

**On the pictures of Metal (2026-12-26, a2958fd22).** That commit went first and Metal draws pictures since. What changed here:

- **The purge has one step for the glass on both backends.** Metal frees a texture only after a clear that ended without an error, and its purge returned the error of a clear for what waited from before the presents, but not for targets that a present drew: those went in the second `forget_damage`, which returns nothing. Metal now implements `PurgeOps::free_glass_images`, so that error is the purge's too, and the trait has no default for the step (`metal/tests/glass_photo.rs`).
- **Glass over a photo is solid on Metal,** where the photo now shows: the test of Vulkan with the same scenes, in the same file. (Ended on 2026-12-26, see "Pictures behind glass (2026-12-26)" below.)

**Second review (2026-12-26,** `REVIEW-2.md` in the scratch folder**):** ready, six small findings, all fixed:

- **The ring and staging are wiped right after the purge's wait,** before the steps that submit, so a clear that fails no longer leaves glyph pixels in them. No clear reads them, on either backend. The lab's images have a step of their own at the end (`PurgeOps::clear_lab_images`), only after clears that succeeded.
- **After a failed clear the drop submits nothing, in the lab too:** `clear_atlases_now` ends at the first error, and so does `clear_check_images_now` between the lab and a stranded one. A test makes the check draw into its own images on a device.
- **Tests** hold that the page is made with its formats listed, and the stage of the first timestamp. The random partial frames are 320, and their count of partial ones varies from run to run.
- **The run with no result was a crash in the Vulkan loader,** and it came back: 16 of 225 runs of the device tests ended in a segmentation fault. Two core files show it: `recreate_swapchain` calls into `libvulkan.so.1.4.309`, and in one of them another thread unloads a library (`dlclose`) meanwhile. By its source, a loader before 1.4.345 walks its list of all devices under a different lock than the one that changes it, so the walk can read freed memory (Vulkan-Loader issue 1863). That this is what the core files show is inferred, not proven. The harness now lets no thread make a swapchain while another makes or destroys a device (`LoaderHold`): 120 of 120 runs of `vulkan::glass` and the partial check's device tests passed with it on instabox, where 3 to 6 of 60 crashed without it.

| Break (`scripts/breaks-review2.py`) | First failing line |
| --- | --- |
| The wipe comes after the clears, and only when they succeeded | `a_failed_step_is_returned_and_ends_the_gpu_steps`: left `[Queue(0), WaitIdle, WipeScenes(false)]`, right `[Queue(0), WaitIdle, WipeMemory, WipeScenes(false)]` |
| The lab's step runs after a clear that failed | the same test: left `[0]`, right `[]` |
| The drop clears the check's images after a failed atlas clear | `a_drop_submits_nothing_after_a_failed_atlas_clear`: left `Some(1)`, right `Some(0)` |
| A stranded lab is cleared after the lab's clear failed | `a_stranded_lab_waits_when_the_labs_clear_failed`: left `Some(1)`, right `Some(0)` |
| The page's image is made with no list of formats | `a_page_is_made_with_its_formats_listed`: left `Some(false)`, right `Some(true)` |
| The time starts at `TOP_OF_PIPE` | `the_glass_time_starts_after_the_frame_before`: left `TOP_OF_PIPE`, right `BOTTOM_OF_PIPE` |

**Files.** `HANDOFF.md` in the scratch folder lists the new files and the hunks in shared ones; `tree-mine` there names a git tree with this work alone.

**Only a phone can show:** the pass's time on a phone's GPU against the 2 ms (without it the budget may turn the glass off after half a second), tile memory and bandwidth, the driver's rounding against the 4 levels, whether its compression takes the second view format, the time of the first frame with glass (10 pipelines are made in it), and battery. The steps, with a build made by `scripts/build-android.sh release --allow-screenshots`:

1. Battery saver off (with it on every surface is solid by design). Lab tab, Look: "Glass". The bars show what lies under them, blurred, and not one solid colour.
2. Home, Appearance, "Glass": "Regular", "Clear" and "Blur" in turn, and the Transparency slider from 100 % to 0 %. The sample's bar and its two buttons change in every step, with no jump.
3. Pages, List: fling it under the bars for ten seconds, then `adb logcat -d -s Framebind`: `glass_gpu_ns` in the `report` lines under 2,000,000, and no `GlassOverBudget`, `GlassGpuTooWeak` or `GlassPassFailed`. If one is there, the numbers of `glass_gpu_ns` decide what comes next.
4. Fields: type a password and scroll its row under the bar: the bar turns solid while the row is under it.
5. Lock the phone and unlock it, then go to the home screen and come back: the glass is right in the first frame.
6. With `adb shell setprop debug.framebind.renderer partial=1,depth=0,identity=partial` and the app started again: use the counter on Home. The check logs no difference and no `IdentityUnavailable`. Clear the property after it. This shows that the region held every pixel the frame changed. It cannot show a stale backdrop: both pictures are drawn from the same kept backdrops. For that, look: a change under a bar (the list scrolled by one row, then at rest) must show in the bar at once. On Linux `random_partial_frames_equal_whole_ones` compares with a device that keeps none.

**Open:**

- Pictures under glass: built, see "Pictures behind glass (2026-12-26)" below.
- The phone.
- The gallery's own scenes S10 to S13 were not drawn through Vulkan: its test device is private to the renderer's crate.
- **Two backends in one process, on Linux and Windows.** No app meets it today (one window per process); the lock a second window needs is in the [hosts' design](../specs/2026-12-11-windows-linux-hosts-design.md), section 7.5.

### Pictures behind glass (2026-12-26)

Closes the open point of Task 11: a glass surface shows, blurred, the pictures that lie under it, on Metal, on Vulkan and in the CPU reference. The rule that made glass over a picture solid is gone on every backend, with `draw_plan/glass/pictures.rs` and its half of `MarkedSurfaces`.

**What draws them.** A picture is in a backdrop as any instance is (`draw_plan/glass/mod.rs`, "Pictures"): in draw order, a run for each slot, drawn on the page at the surface's own size with the position picture shader's backdrop variant (`shaders/backdrop.rs`, `BACKDROP_PICTURES`: form U and form S, so the lab's sRGB textures work too). No picture is cut by the opaque path today, so each is whole in the ring; the backdrop would need them whole if one were. Both backends bind a slot's texture and push its size only where the slot changes.

**Decisions:**

1. **The renderer numbers what a slot holds** (`picture_plan/stamps/`), and the key holds that number beside the picture's instance and its slot. The scene's `generation` would do for our own image cache, which raises it with every upload; the number makes "never an older picture of the same slot" a rule of the renderer that no caller can break. A create the device refuses takes a number as well: the frame was planned with it, and the next picture must not get it.
2. **The plan asks what the slots hold after the frame's picture steps,** before a backend carries them out (`PictureRecord::stamps_after`), since the steps go into the command buffer that exists only when the plan has backdrops to draw. A create that is then refused is drawn by neither pass, and its backdrop is drawn again in the next frame.
3. **A picture with no texture is in no backdrop.** The screen draws nothing for it, so what lies under it shows in both.
4. **`MAX_BACKDROP_PICTURES` = 256 a layer,** twice the slots; past it the layer's surfaces are solid with `GlassBackdropFull`, as past `MAX_BACKDROP_INSTANCES`.
5. **On Vulkan the picture steps moved** in front of the glass, into the buffer that runs first. Both buffers go to the queue in one submission under one fence, so a texture is still freed only after every frame that samples it.
6. **A secret is held twice.** The paint walk stays the first line: `mark_secret` on a picture, on its canvas or on a box it lies in turns the glass solid. Since the closing round the renderer is the second, for pictures: `scene::Picture::secret`, set by the two calls of `framebind-core` that push one, and `GlassPlan::turn_solid`, which draws every surface solid whose backdrop would hold such a picture, on every backend, whatever the walk said; the other surfaces of its layer stay glass. It costs a spare byte and one branch for each picture in a backdrop, and no allocation. The targets that may show the picture are let go as for the walk's mark. Each is tested with the other taken away. A mark the app left out is caught by neither. A picture on a canvas that is a secret only through its sensitive text has the first line alone, the walk's box of the whole canvas, as the text itself has. One case keeps the old target until it is idle, or a purge: a surface over a secret picture in a layer past its bounds, which the walk missed too; nothing shows that target, as the layer is solid and its key is gone.

**Partial redraw** goes by the picture's `generation`, as it does for the picture itself; the glass over it is redrawn with it (`grow_damage`).

**Golden lines:** none moved. The scene set has no picture under glass and gets none: Task 8 asks for a scene of each form of the glass, not of what lies under it, the set's scenes hold no picture so far (E5-8 adds them), and the scenes of `glass_photos.rs` are held to the reference on both backends.

**First failing lines,** before the code: `glass_over_a_photo_shows_the_photo` on the reference, Metal and Vulkan, each `left: [240, 240, 240, 255] right: [0, 172, 0, 255]`.

**What the tests hold.** The largest difference from the reference, in levels (4 allowed): Metal 1 or 2 in every scene; Vulkan 4 in "between surfaces", 3 in "scaled up", "cut, round and faded" and the two cut pages, 1 or 2 in the rest. The hidden boxes: random frames in which each photo covers, to the pixel, a box of a colour nothing else has and that is not marked. No pixel of a frame and no texel of the pass's images had it, and the glass over a photo had the photo's own colour:

| | Boxes | Glass surfaces | Showed their photo | Images read |
| --- | --- | --- | --- | --- |
| Reference | 987 | not counted | 85 | none |
| Metal | 1,091 | 974 | 71 | 9,601 |
| Vulkan (as it is, depth, partial) | 1,949 | 1,798 | 119 | 6,398 |

30 of the Vulkan frames redrew a part alone. The validation layer with its barrier checks, over the glass and picture tests: `imageFormat-01273` alone, which is expected.

**Cost.** A tab bar of 1,080 x 186 px with a blur of 34 dp at 3x over a grid of photos, 512 px a side, that scrolls on a phone's surface of 1,206 x 2,622 px, beside the same grid of plain boxes. Both take 11 passes on a page of 1,206 x 504 px and 5.3 MB of targets on Metal; the photos take 6 texture binds and 17 draws in place of 12, and no memory of their own (a run of the plan is 16 bytes, as before, with the slot in a spare byte). The least GPU time of 120 frames:

| | Photos | Plain boxes |
| --- | --- | --- |
| Metal, the rented Mac (M4, virtual), two runs | 1,012 and 1,007 µs | 953 and 985 µs |
| lavapipe, two runs | 4,403 and 4,514 µs | 3,575 and 3,524 µs |

The new shaders are 27,804 bytes of SPIR-V in the library, 12,920 of them the lab form of the textures, and 8,259 bytes of MSL on Apple systems.

No heap operation in a steady frame: Metal none in a release build, Vulkan as many as with the pass off.

**Breaks:** 27, each alone, each failing a test that names it (`breaks.py` in the scratch folder). The first run found one guard with no test, a picture drawn between two surfaces that share a layer; `a_picture_between_splits_glass_layers` and the hidden boxes hold it now. A comparison with the reference cannot see such a fault, since both sides draw the same plan.

**Known:** `metal_report_holds_render_and_gpu_time` fails in about every second run on the rented Mac, also without this change (5 of 10 runs of the tree before it): it reads the GPU time of a buffer that may not have ended.

**On a phone (2026-12-26),** the reviewed tree 06822afc, before the closing round: a Poco with a Mali-G720 MC8, Android 17, Vulkan 1.3, 1,268 x 2,756 px, the Glass look at Regular. Beside it, the List page, which has no photos:

| | Glass, GPU | Whole frame, GPU |
| --- | --- | --- |
| 32 flings over the Images page: least, mean, most | 0.48, 0.80, 1.46 ms | 1.65, 2.04, 3.23 ms |
| Flings over the List page | 0.64 ms | 1.18 ms |

120 frames in each measured second and no `GlassOverBudget`. The photos show blurred under the bar, looked at by eye. Not done in this run: lock and unlock (done later that day, see "Task 13, the documents"), battery over a long run, any other phone.

**Closing round (2026-12-26),** after the review (ready, seven small findings):

- **The clear of a released photo** has its barrier's stages in `clear_scopes` and a plain test of them: no other test failed without the wait, and the validation layer says nothing of two frames in flight (the testing guide says so now).
- **Frames nobody waits for:** `photos_go_while_frames_blur_them` frees and fills three in four of 110 slots in each frame, with fixed seeds, and compares one frame in five with the reference, not the last alone. On Metal it does not see the hazard tracking of the photos' textures go (11 runs with it off, ten of them with larger photos): the hidden boxes do, in three runs of five, and so did the review's 24,000 random frames. On Vulkan it does not see a photo freed a frame early, and the validation layer is silent there too: three tests of the picture slots do, whatever the timing (`a_release_clears_then_frees_after_the_fence` is one).
- **A run is 16 bytes again,** held by an assertion. With an `Option<TextureSlot>` it was 24, 64 KiB more for each app that draws glass.
- **A clear still open** keeps its command buffer, held by the test of the purge on Metal.
- The second line for secret pictures (decision 6). The backends plan first and compare the marked surfaces after it, and plan again in the frame that lets the targets go.
- Comments and references that still had the uploads in the frame's own buffer, and the old rule in this plan.
- `LoaderHold` ("Second review" of Task 11): it ends the crash of the device tests.

**Second review (2026-12-26):** no frame in which anything marked, or hidden under a picture, shows through glass; one important finding and five small ones, all fixed:

- **On Vulkan with depth, live glass vanished when the first glass layer had no target.** The step that pushes a run's paint-order number (`Step::GlassBase`) took the pipeline layout from layer 0's target, and pushed nothing where there was none, so the glass of a later layer fell behind the opaque card it lay on. The line came with Task 11 (c9fc1d47f): a first layer past `MAX_BACKDROP_INSTANCES` was enough. The check for secret pictures added a second way to it. The layout is now asked of the pass (`GlassPass::surface_layout`), as it is one for every layer. `glass_beside_a_layer_turned_solid_keeps_its_order` and `glass_beside_a_full_layer_keeps_its_order` hold it, each on a new backend: a target the first layer had before hides the fault. Metal has no such step. The fix has run on the phone, but the gallery has no screen with this case ("Task 13, the documents").
- **Metal's hazard tracking** has a plain test, `metal_tracks_a_sampled_textures_hazards`. It has not run: there was no Mac, and clippy for macOS checked its types on Linux.
- The kept target and the canvas in decision 6, and comments that named the paint walk alone.

### Task 13, the documents (2026-12-26)

Documents and one script; "Verify a change" in full has not run for this task.

- **Limits:** `architecture.md` §14 had every row but the rim's (`MAX_RIM_LEVEL`, `MAX_SIDE_POWER`), added.
- **The recount:** a line of the recorded list is `path: signature` since eb1656c9d, `impl` and `pub use` lines among them, so the old figures do not compare. 1,418 items, 35 of them not on the page (34 of a plugin's Rust half, and `SENSITIVE_CLIP_MS`). The section holds the rule and the script that counts; `scripts/check-doc-facts.sh` compares the total with the list.
- **The design's section 17** has a table, "As built", of where the pass departs from it.
- **Decisions:** D-RENDER-28, D-RENDER-29, D-VIEW-18, D-VIEW-19 and D-SEC-25. No record says that M1 to M10 replace GP9 a; D-VIEW-18 says what the code does. D-VIEW-16 was approved later that day.
- **On the phone** (18:33, tree e970830c, which is 3ffad9a7c): the photos and the glass were back right after an unlock, by eye, and scrolling ran at 120 frames a second. In 20 flings the glass took 0.61 to 1.74 ms, 0.91 ms in the mean. The case the last fix is for was not shown: the gallery has no such screen.

### Task 12, the Android half: measured (2026-12-26)

The Compose twin's Glass page and the scenarios `page:glass` and `page:glass-gpu` of `compare.sh` are written, and ran on the Poco the same evening ([result](../../benchmarks/results/android/2026-12-26-compose-glass.md)). The twin was built and its 394 unit tests passed on `work-2`.

- **The measure,** ten flings in 40 s, release against release, the median of five rounds: 4.49 ms of processor time a frame against Compose's 9.62, 35 against 48 % of a core, 84 against 96 MB of memory (PSS), GPU memory level, no stall on either side. Late frames: 1 against 12, with no verdict, since Compose's list rests longer. GPU time has no verdict either.
- **Behind:** at the start of a fling Framebind had 13 late frames in 50 flings and Compose 2. That is the open defect "one slow frame at a fling burst start" in [`status.md`](../status.md); whether the glass adds to it is not measured. The native heap is 6.4 MB larger.

- **The twin** (`GlassScreen.kt`, `GlassModel.kt`, `--es open glass`): the List page's rows in the Glass look's groups under a capsule of the gallery's size, with a `RenderEffect` blur of the gallery's sigma, 16 dp. What it leaves out is in the twin's README: the sharp read, the lens, the tone curve, the glow, and the page past the bar's edge.
- **The gallery's side needs no launch argument.** The script changes the look as a user does: the Lab tab, "Glass", Home, List. It stops when the page is not the Glass List, and when the log holds a `warning=Glass...` line, since a solid bar is then what was measured.
- **GPU time** has a scenario of its own, since the frame report costs the gallery time: the gallery's figure is `gpu_ns` and `glass_gpu_ns` together. HWUI's holds the wait before the GPU too, so there is no verdict.
- **`Calibration::Glass` gives no weight by task 8's method** (it does since the same day, "The glass weight can be measured" below), so the marker `glass=unweighted` stays. By the source: under replay every surface is drawn as its solid fallback (`GlassPass::begin`, `solid`); without replay the scene stands still, so its backdrop is drawn once and then reused; and it draws 20 frames, about 0.2 s, where the report writes a line for each second of drawing. Missing is a lab switch that forgets the backdrop keys before each frame and keeps the scene drawing, as `glass_time.rs` does on Metal (`forget_glass_backdrops`). That gives one time for the page, the shrink and the blur together. The composite runs in the frame's own pass and needs a second figure: glass with its backdrop kept, less the solid box.

**Open:** the late frames at the start of a fling, the glass weight, and the energy arm (GP12, the maintainer's word).

### Task 12, the glass weight can be measured (2026-12-26)

`scripts/glass-weight.sh`, on the phone with the release gallery of this change, gives the glass weight in about three minutes. **It has not run on the phone,** which was in use, so `POCO_WEIGHTS.glass` is `None` and the marker `glass=unweighted` stays.

**Run on 2026-12-27:** pass 0.41461 and composite 0.28129 ns a pixel, the median of five rounds. They are in `POCO_WEIGHTS`, the marker is gone from the golden lines, and only modelled times changed. The script had waited for 28 lines; the phone gives 17, so it waits for 10.

| Part | Where |
| --- | --- |
| The switch: `glass=again`, `RendererConfig::with_glass_drawn_again` | `renderer_config/lab.rs`, `vulkan/lab/app_frame.rs` (`lab_before_glass`, `replay_drawn_frame`), `lab_property/mod.rs` |
| The figures: the replay line's `glass_median_ns`, `glass_p10_ns`, `glass_p90_ns` | `vulkan/lab/replay.rs` (`GlassTimes`) |
| The run: `open=glass_weight`, 600 frames of `Calibration::Glass` | `framebind-gallery/src/lab/mod.rs` (`GLASS_WEIGHT_FRAMES`) |
| From the figures to the weights | `scripts/glass-weight.ts` (`glassWeights`) |
| The model they go into | `tests/scene_set/weights.rs` (`GlassWeights`) |

- **Replay, not live frames.** The note above asked for the composite as the frame's own time with the backdrop kept, less the solid box. That time comes once a second, holds the wait for the display, and is of a GPU at a low clock, while the other weights are from replay's 32 passes. So with the switch the passes run after the frame was submitted, when its backdrops are drawn, and draw its glass. One run then gives both figures: the glass pass has its own command buffer and timestamps, and a replay pass with glass less one with the solid fallback is the composite. A kept backdrop needs no run of its own.
- **Two weights.** `pass` is per pixel the glass pass writes, over the page (four times the half-size backdrop), the backdrop and the blur: the pass has one time for the three. It holds the calibration scene's own checker on the page, so a page with more layers costs more than the model says. `composite` is per pixel of the surface past its solid fallback, since the model's classes hold each surface as that quad.
- **Stages 1 and 2 are off in both runs,** as for the other weights. With the opaque path the solid box would hide the checker under it, and the difference would hold that too.
- **Secrets.** The keys are forgotten before the frame is planned, the images stay, and the replay goes by the same plan as the frame, so a surface over a secret is its fallback in both: the test counts how often a pass binds a backdrop. A readback check still holds all glass back.
- **Metal** has no replay and does not read the switch; `glass_time.rs` stays its measure.
- **Found on the way: a build with `glass` and without `lab` did not compile** since 88c3841e9 (`shaders/glass.rs` named `PictureForm::Srgb`, which only the lab has), so no app with the Glass look did. Step 2a of "Verify a change" built the crates with their default features, where the pass is off, and a workspace build has the lab on. The two lines have their `cfg` since 49384089f, and step 2a checks `framebind-look-glass`.
- **The log of one start alone.** The script reads the lines of the process it started. The phone's clock is read to the second, so by time alone a run began with the last lines of the run before it, which is of the other arm.

**Tests.** `vulkan/glass/tests/again.rs` (lavapipe, each frame against the reference, also with depth; the validation layer reports nothing of it), `a_line_holds_the_glass_times_of_its_own_frames`, `glass_is_drawn_again_only_with_the_override`, `glass_again_parses_and_bad_values_are_ignored`, `the_glass_weight_start_draws_long_enough_then_rests` (600 frames, no heap operation in a steady one, then rest), `a_glass_weight_adds_to_the_fallbacks`, `scripts/glass-weight.test.ts` and `scripts/glass-weight-test.sh` (a stub phone).

| Break | Fails |
| --- | --- |
| No key is forgotten | `a_scene_that_stands_still_blurs_in_every_frame`, `frame 1` |
| Replay counts as ahead of the frame | `replay_after_the_frame_draws_glass_and_times_both`; `a_secret_stays_solid_when_every_backdrop_is_drawn_again` |
| Replay runs before the frame too | the same two, `no backdrop is drawn yet` |
| No replay after the frame | `replay_after_the_frame_draws_glass_and_times_both`, `left: 0`, `right: 2` |
| A readback beside the switch holds no glass | `a_readback_beside_the_switch_still_holds_glass_back` |
| A turn to a secret keeps the images | `a_secret_stays_solid_when_every_backdrop_is_drawn_again`, `image 0 waits for its fence` |
| A line with fewer than 20 times | `a_line_holds_the_glass_times_of_its_own_frames`, `glass_median_ns=7 glass_p10_ns=0` |
| The override not asked for | `glass_is_drawn_again_only_with_the_override` |
| Any value of the key | `glass_again_parses_and_bad_values_are_ignored`, `glass=1` |
| A run of 20 frames | `the_glass_weight_start_draws_long_enough_then_rests`, `frame 110: the scene keeps drawing` |
| The page not counted | `a_glass_weight_adds_to_the_fallbacks` |

**Open:** the run on the phone.
