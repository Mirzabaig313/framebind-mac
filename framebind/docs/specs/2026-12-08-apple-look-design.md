# Glass and Soft: how Framebind apps look on each platform (design)

**Status:** design; its phase 1 decisions are made (section 15: the maintainer, 2026-12-08), the three contrast rows found in its second revision, L26 to L28, included (Apple's exact colours, recorded as exceptions); later phases' rows stay open. Written 2026-12-08 from the maintainer's direction of the same day, and revised the same day for three later decisions (section 1): Liquid Glass on Apple devices, direction B (Soft) for the own design, and both looks available to every app on every platform. Revised again on 2026-12-08 after its first review (`.superpowers/sdd/2026-12-08-apple-look/review-1.md`): every finding is fixed here or in the plan, and the maintainer's answers of that day are written into section 15. No code is changed by it. The plan of its first phase is [`../plans/2026-12-08-apple-look.md`](../plans/2026-12-08-apple-look.md); later phases stay outlines here. The glass pass has its own design section (section 17) and no tasks. Section 18, added the same day for the maintainer's decisions on Apple's component set and the classic look, maps every component of Apple's HIG to the Glass look, lists the behaviours the HIG asks for beyond looks, and designs the classic option; its new work is outlined there and in section 14, with no tasks. Revised again on 2026-12-08 for the maintainer's "Drawn sidebar next" (decision L29): the sidebar Framebind draws itself, for `Compact` windows on every platform, moves from phase 3 to phase 1 (1g, section 10.7, plan task 5b); the native Mac sidebar stays in phase 4.

**Read at:** commit `2ce69bd2` (`redesign`), with the text-input slice's tasks 2, 4 and 11, the M2.5 K slice's tasks 8, 9 and 11 and the live-update work uncommitted in the tree. Checked again at `689d2802`, where the text-input slice's tasks 2, 4 and 11 are committed.

**Mock-ups:** section 13 holds ASCII mock-ups. A self-contained HTML page, `look-directions.html` (static HTML and CSS, system fonts, no script, nothing loaded from outside), holds, in its second pass of 2026-12-08: the four defaults side by side at full size (Glass on iPhone and the Mac, Soft on an Android phone and a Windows or Linux window); Glass as Liquid Glass over real content on iPhone (Home, List, a sheet) and the Mac, light and dark, with the Apple references it follows and a capture of SwiftUI's `glassEffect` on this Mac; Soft on zinc with the three accent options, the neutral map and the type scale, on the Android phone and the window, light and dark, Home and List; and every Soft control in every state at `Touch` and `Compact`. Collapsed at the bottom: the first pass (Glass on Android and desktop, Soft on Apple, the warm Soft with teal), today's look and directions A, B and C as first proposed. The token tables in this design (8.7, 9.6) hold the same values; where the two differ, this design holds.

## 1. Why

On 2026-12-08 the maintainer looked at the gallery in a Mac Catalyst window and said: "this ui looking cheap, for ios and macos user its feel very bad". What the window shows:

- **Size.** Phone scale on a Mac: pill buttons 48 dp tall (`MIN_TOUCH_DP`), body text 16 and titles 22 (`theme.rs`: `TYPE_SCALE`), card radii of 16. A Mac app uses 13-point body text and controls 20 to 28 points tall (section 4).
- **Style.** Material-leaning tonal lavender pills (`ButtonVariant::Tonal` is `surface_pressed` 232, 232, 240 with `primary` text) and a filled pill +1 button.
- **Chrome.** The content sits under the traffic lights (the text-input slice's task 1 fixes the inset), with no toolbar, no sidebar, no hover feedback, no overlay scroll indicators. Keyboard focus rings exist (`Visual::focus_ring`, shown after key input only).
- **Type.** No Apple text styles, weights or tracking: every role is weight 400 and `framebind-text` sets only `wght`.
- **Debug line.** The frame-time footer sits below every page, Home included (`crates/framebind-gallery/src/lib.rs`: `shell`, `footer`).

The maintainer's directions, all of 2026-12-08, in the order given; each later one refines the earlier:

1. "for apple apps we go with apple native feel, android to window + linux we going better design".
2. "apple devices want liquid glass". On iPhone and the Mac the look is Liquid Glass, Apple's design language of iOS 26 and macOS 26. The glass is no longer D-IOS-17's "only if needed" step 3: it is part of the look (section 17, decision G1, decided by this direction).
3. "Direction B: Soft, but need more improvement and refinement". Decision L2 is B. Section 9.6 refines it into a finished design language; A and C stay in section 9 as the options not taken.
4. "also give developer to use soft or glass ui for all devices". Both looks are available on every platform and the app's developer picks one for all platforms or one per platform.

Two looks follow, each installable on any platform:

1. **Glass** (Liquid Glass style): Apple's text styles, system colours and control shapes (section 8), with a glass material on floating bars, buttons, cards over content, dialogs and sheets. The default on iPhone and the Mac. On Apple with iOS 26 and macOS 26 the system's bars carry real Liquid Glass (native chrome, section 10); Framebind's own floating surfaces use its glass pass (section 17). On Android, Windows and Linux Framebind draws every glass surface itself, bars included.
2. **Soft** (direction B, refined): Framebind's own design, neither Material nor an Apple copy. The default on Android, Windows and Linux. Each platform adapts in density and behaviour (compact desktop density, hover, focus, cursors, touch targets, the system font, the platform's scroll feel, Back and keyboard), not in style.

## 2. Scope

**In:** how a look and a density are chosen without a platform branch in widgets (rule 23), and how an app picks Glass or Soft per platform or for all; the Glass look's tokens, control styles and glass material for iPhone and the Mac; the three directions for the own design and Soft refined into a design language; compact density and pointer behaviour (hover, focus rings, cursors) for every pointer platform; native chrome on Apple and the own bars elsewhere; the glass pass on Metal and Vulkan, at design level (section 17); the automatic fallbacks of the glass; icons; the gallery; rule 17; Apple's component set and its behaviours from the HIG, and the classic (pre-26) option of the Glass look (section 18); phases and sizes; the decisions.

**Out:** code. Tasks for the glass pass (its phases are outlined in section 14). Windows and Linux hosts (none exists; their density and pointer needs are designed in, D-DESKTOP-02). iPad layouts (a non-goal of the iOS host). The text field's caret, selection handles and edit menu, which the text-input slice and the system edit menu decision own (iOS design R8).

## 3. What exists

- **Theme.** `crates/framebind-widgets/src/theme.rs` (358 lines): fixed `LIGHT` and `DARK` `Colors` (11 roles), one `TYPE_SCALE` (title 22, headline 18, body 16, label 14, caption 12; no weight, no tracking), `SPACE`, `RADIUS`; `theme(dark: bool) -> Theme`. The `Theme` doc says "there is no way to install a custom theme yet". Widgets resolve roles inside bindings that read `Env.dark` (component contract rule 1).
- **Touch target.** `MIN_TOUCH_DP = 48.0` (`button.rs`), required by contract rule 4 and `AGENTS.md` rule 13.
- **Button variants.** `ButtonVariant::{Filled, Tonal, Plain}`, all pills (`RADIUS.full`). No switch, segmented control, checkbox, stepper, slider or grouped list row widget exists.
- **Env** (`crates/framebind-core/src/view/mod.rs`): `dark`, `system_dark`, `dark_override`, `safe_area`, `color_emoji`, `power_saving`, `reduce_motion`, `fling`, `frame_stats`, `frame_report`, `show_frame_stats`, `scale`, `font_scale`, `focus`, `foreground`, `press`. No density, no hover, no look.
- **Pointer input** (`input.rs`): `PointerKind::{Touch, Mouse, Pen}`, `PointerPhase::{Down, Move, Up, Cancel}` (both `#[non_exhaustive]`); no hover. `ScrollInput` came with slice B task 13. Hover, cursors and mouse buttons are backlog O-M26 and roadmap R-DESK-1.
- **The Apple host.** `framebind-apple` (C ABI) and the Swift shell under `apple/`; the gallery's `Info.plist` has `UIDeviceFamily` `[2, 6]`, so Catalyst runs the Mac idiom ("Optimize for Mac"). The text-input slice adds the safe area, Back, keys, text input, the clipboard and the font chain, one export task at a time.
- **Who pins today's theme by its text.** `benchmarks/apple-swiftui/Tests/ThemeTests.swift` parses `theme.rs` by constant name (`const LIGHT: `, `TYPE_SCALE` and so on); `crates/framebind-apple/tests/page_colors.rs` ties `Background` to `pageColor` in `apple/FramebindHost/Sources/FramebindHost/iOS/HostView.swift`; `benchmarks/android-compose/app/build.gradle.kts` and `benchmarks/android-views/app/build.gradle.kts` declare `theme.rs` as a test input (the Compose twin's `Tokens.kt` copies the values); the scene-set golden hashes (`screenshots/reference/scene-set.txt`) are pictures of the default look; the gallery tests pin 48 dp rows and the Back button's height (`crates/framebind-gallery/src/tests/mod.rs`). So `theme.rs` keeps its file name and its constant names, and the default look keeps its values until the own-design task (section 14).
- **What the renderer draws** (`crates/framebind-render/src/scene/mod.rs`): five instance kinds, `Shadow`, `Quad`, `Line`, `Glyph`, `ColorGlyph`. A `Quad` is a rounded rectangle with four circular corner radii, one solid fill and one border of one width and colour on every side; there is no gradient, no continuous (superellipse) corner and no border on one side only. A `Shadow` is a rounded rectangle blurred by a Gaussian (one radius, a sigma, a colour). An element's `Visual` (`crates/framebind-core/src/style/mod.rs`) holds one `shadow: Option<ShadowStyle>`, and `ShadowStyle` is `dy`, `blur` and `color` (no x offset, no spread). `Visual` also has `opacity`; a uniform scale of a subtree is a `Transform` bound with `BuildCx::bind_transform`, which the paint walk applies to boxes, radii, shadows and text (`style/mod.rs`).
- **What the Metal backend does per frame** (`src/metal/`): one render pass on the drawable, cleared, then the scene's draws in the plain layout with the position shaders; the layer is `framebufferOnly` with `BGRA8Unorm_sRGB` and two drawables (`backend.rs`); it keeps no damage state and draws every frame in full (`forget_damage`); it has no off-screen target beyond the tests' `Offscreen`. It makes a `FrameReport` when the config asks for one (plan task 6d): `MetalBackend`'s `RenderBackend::frame_report` gives `render_ns`, the scene's cost and `gpu_ns` from the command buffer's `GPUStartTime` and `GPUEndTime`, read where the next draw of the same slot waits for it. The host passes it on only for an app whose config turns the report on (`RendererConfig::with_frame_report`).
- **The focus ring** (`crates/framebind-core/src/paint.rs`): drawn as one `Quad` border `RING_WIDTH_DP` (2) wide and `RING_OFFSET_DP` (2) outside the element's box, both private constants; `Visual::focus_ring` sets only its colour (`None`: black, white in the dark theme). No element can change its width or offset or draw a gap under it.
- **What the Vulkan backend does** (`src/vulkan/`): Vulkan 1.1, one render pass, five instanced pipelines, two frames in flight; the swapchain images are `COLOR_ATTACHMENT` only, and `TRANSFER_SRC` is added only when the lab's retention check asks for it (`select/mod.rs`: `choose_image_usage`); partial redraw (`partial/mod.rs`) loads the image and redraws only the damage, and the `Runs` and `Depth` layouts split instances into an opaque and a blended pass (`draw_plan/mod.rs`). Android is the only target that builds it today.
- **What text can do** (`crates/framebind-text/src/wrap/mod.rs`, `TextStyle`): size, line height, line limit, weight (a `wght` axis or emboldening), editable, sensitive. No letter spacing and no OpenType features (so no tabular figures).
- **Icons:** the Lucide set is generated stroked 2 wide on a 24 x 24 box (`scripts/gen-icons.ts`); there is no stroke weight per size.
- **Widgets that exist** (`crates/framebind-widgets/src`): `button`, `card`, `row`, `column`, `spacer`, `divider`, `dialog` (with the island form), `icon`, `icon_button`, `navigator`, `progress_bar`, `spinner`, `scaffold`, `scroll_view`, `virtual_list`, `swipe_row`, `snackbar`, `text`, `text_field`, `secret_field`, `top_bar`, `show_when`; and, built by the M2.5 K slice and uncommitted at `2ce69bd2`, `caption`, `labelled`, `empty_state`, `Text::live`, `Text::name` and `Spinner::text`. That slice's plan adds `notice` (with the theme roles `DangerContainer` and `OnDangerContainer`) and `list_tile` next. No sheet widget, tabs or bottom bar, switch, checkbox, radio or segmented control (the gallery's sheet page builds its sheet from containers).
- **Behaviours that exist** (section 18.3 uses them): the navigator pushes with a spring slide while the screen below shifts by a quarter of the width and dims (`navigator/mod.rs`: `UNDER_SHIFT` 0.25, `DIM` 0.3), and follows a predictive back (`BackEvent::{Started, Progress, Cancelled, Invoked}`, `BACK_SHIFT` 0.08); the text-input slice feeds it from the left-edge pan and the trackpad swipe on Apple; the scroll view stretches past an edge and springs back (`scroll/physics.rs`) and follows the host's fling; `swipe_row` reveals actions. There is no haptics port, no image, no arc, path or gradient (`roadmap.md`: R-CORE-12, R-CORE-13), no locale in `Env` (R-CORE-26) and no second window.

## 4. Facts, with their sources

**What was run.** A throwaway Swift program in the session's scratchpad, built with the gallery's `swiftc` line (`-target arm64-apple-ios16.0-macabi`, the macOS 27.0 SDK of `Xcode-beta.app`, the `iOSSupport` paths), bundled twice: with `UIDeviceFamily` `[2, 6]` (Mac idiom) and with `[2]` (the iPad idiom scaled inside Catalyst). It printed UIKit's values and exited; it was deleted after. The HIG pages were read through Apple's documentation JSON (`developer.apple.com/tutorials/data/design/human-interface-guidelines/<page>.json`), on 2026-12-08.

### 4.1 The two Catalyst idioms (checked)

| Item | Mac idiom (`UIDeviceFamily` 6) | iPad idiom (2 only) |
| --- | --- | --- |
| `userInterfaceIdiom` | 5 (`.mac`) | 1 (`.pad`) |
| Window bounds at start | 1,024 x 768 pt | 1,330 x 998 pt: the iPad idiom is drawn at 77 % (1,024 / 1,330) |
| Safe area top (no toolbar) | 32 pt | 41 pt |
| Body text style | 13 pt | 17 pt |

The gallery keeps the Mac idiom: it gives 1:1 points and Mac metrics. The iPad-idiom numbers below stand in for the iPhone where marked; they are not phone measurements.

### 4.2 Text styles

| Style | iPhone: size / leading, weight (HIG, Typography, iOS table at Large) | Mac: size / line height, weight (HIG, Typography, macOS table) | Mac, `UIFont.preferredFont` (checked) |
| --- | --- | --- | --- |
| Large Title | 34 / 41, Regular | 26 / 32, Regular | 26 |
| Title 1 | 28 / 34, Regular | 22 / 26, Regular | 22 |
| Title 2 | 22 / 28, Regular | 17 / 22, Regular | 17 |
| Title 3 | 20 / 25, Regular | 15 / 20, Regular | 15 |
| Headline | 17 / 22, Semibold | 13 / 16, Bold | 13, `.SFNS-Bold` |
| Body | 17 / 22, Regular | 13 / 16, Regular | 13 |
| Callout | 16 / 21, Regular | 12 / 15, Regular | 12 |
| Subheadline | 15 / 20, Regular | 11 / 14, Regular | 11 |
| Footnote | 13 / 18, Regular | 10 / 13, Regular | 10 |
| Caption 1 | 12 / 16, Regular | 10 / 13, Regular | 10 |
| Caption 2 | 11 / 13, Regular | 10 / 13, Medium | 10, `.SFNS-Medium` |

The iPad idiom on Catalyst printed the iPhone column's sizes (Headline `.SFNS-Semibold`). The iPhone itself is **to verify** on a device.

### 4.3 Tracking and optical size of SF (checked, and the HIG)

The system font on this Mac (`CTFontCreateUIFontForLanguage(.system, ...)`) has a `trak` table (256 bytes) and four variation axes: width 30 to 150, optical size (`opsz`) 17 to 96, `GRAD` 400 to 1,000 and weight 1 to 1,000. `UIFont.systemFont(ofSize:)` printed `opsz` 17 for every size from 10 to 17, and `opsz` equal to the size at 20, 22, 26 and 34; the 28-point font printed no variation dictionary, so its `opsz` is **to verify**. CoreText's advances already hold the tracking.

The probe measured the tracking as the advance of `H` at each size minus the advance at 12 pt scaled to the size, with `opsz` pinned to the size's own value; so the numbers are relative to 12 pt, where the HIG's tracking is 0.

| Size (pt) | 10 | 11 | 12 | 13 | 15 | 17 | 20 | 22 | 26 | 28 | 34 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Measured (pt) | +0.117 | +0.064 | 0 | -0.076 | -0.234 | -0.432 | -0.449 | -0.258 | +0.216 | +0.383 | +0.382 |
| HIG (pt) | +0.12 | +0.06 | 0.0 | -0.08 | -0.23 | -0.43 | -0.45 | -0.26 | +0.22 | +0.38 | +0.40 |

Source of the HIG row: HIG, Typography, "Tracking values" (the iOS, iPadOS and visionOS table and the macOS table give the same values for these sizes). All sizes agree within 0.01 pt except 34 (0.02). `framebind-text` sets only `wght` (`weight/`), so every SF size draws at `opsz` default and without `trak` (iOS design §8.3, R10); whether rustybuzz applies `trak` stays **to verify**.

### 4.4 System colours (checked on Catalyst; the HIG)

Resolved with `resolvedColor(with:)` for a light and a dark trait collection, as 8-bit sRGB and alpha. Both idioms printed the same values: Catalyst resolves system colours through macOS, so these are the **Mac's** colours. iPhone values are **to verify** (a device, or the iOS Simulator, which is not installed).

| Colour | Light | Dark |
| --- | --- | --- |
| `systemBackground` | 255, 255, 255 | 30, 30, 30 |
| `secondarySystemBackground` | 236, 236, 236 | 50, 50, 50 |
| `systemGroupedBackground` | 236, 236, 236 | 30, 30, 30 |
| `secondarySystemGroupedBackground` | 255, 255, 255 | 50, 50, 50 |
| `label` | 0, 0, 0 at 0.847 | 255, 255, 255 at 0.847 |
| `secondaryLabel` | 0, 0, 0 at 0.498 | 255, 255, 255 at 0.549 |
| `tertiaryLabel`, `placeholderText` | 0, 0, 0 at 0.259 | 255, 255, 255 at 0.247 |
| `separator` | 0, 0, 0 at 0.100 | 255, 255, 255 at 0.120 |
| `opaqueSeparator` | 231, 231, 232 | 42, 42, 44 |
| `systemFill` | 120, 120, 128 at 0.20 | 120, 120, 128 at 0.36 |
| `secondarySystemFill` | 120, 120, 128 at 0.16 | 120, 120, 128 at 0.32 |
| `tertiarySystemFill` | 118, 118, 128 at 0.12 | 118, 118, 128 at 0.24 |
| `systemBlue`, `tintColor` | 0, 136, 255 | 0, 145, 255 |
| `link` | 0, 122, 255 | 9, 132, 255 |
| `systemRed` | 255, 56, 60 | 255, 66, 69 |
| `systemGreen` | 52, 199, 89 | 48, 209, 88 |
| `systemGray` | 142, 142, 147 | 152, 152, 157 |
| `systemGray4`, `5`, `6` | 209, 209, 214; 229, 229, 234; 242, 242, 247 | 58, 58, 60; 44, 44, 46; 28, 28, 30 |

The HIG (Color, "System colors") gives the same blue, red and green, light and dark, and no values for the greys, backgrounds or labels; it says not to hard-code system colour values, which "may change between releases". `tintColor` follows the user's accent setting: the HIG (Color, macOS) says the system applies the app's accent colour only when the user's Accent colour is "multicolor", and the user's chosen colour otherwise; AppKit's `controlAccentColor` is "The accent color people select in System Settings". This Mac printed blue.

### 4.5 Control sizes

| Control | Mac idiom (checked: `systemLayoutSizeFitting`, `intrinsicContentSize`) | iPad idiom on Catalyst (checked; an iPhone stand-in) |
| --- | --- | --- |
| HIG default and minimum control size (Accessibility, "Offer sufficiently sized controls") | macOS 28 x 28 pt, minimum 20 x 20 | iOS, iPadOS 44 x 44 pt, minimum 28 x 28 |
| `UIButton.Configuration` `.filled`, `.gray`, `.bordered`, `.borderedProminent` | 24 pt tall | 34.5 pt |
| `.plain`, `.tinted` | 16 pt | 34.5 pt |
| `UISwitch` | style `.checkbox`, 16 x 16; with `preferredStyle = .sliding`, 68 x 30 | `.sliding`, 61 x 28 (63 frame) |
| `UISegmentedControl` (3 items) | 165 x 32 | 168 x 32 |
| `UISlider` height | 16 | 34 |
| `UIStepper` | 20 x 24 | 93 x 32 |
| `UITextField`, `.roundedRect` | 20 tall | 34 tall |
| `UIProgressView` height | 20 | 4 |
| `UITableViewCell`, default content, 320 wide | 25 | 51.5 |
| `UITableView(.insetGrouped)` separator inset | left 20 | left 20 |
| `UINavigationBar` height | 46 | 54 |

A Mac-idiom `UISwitch` is a checkbox unless asked otherwise. A grouped form is not: SwiftUI's `Toggle` in a `.grouped` `Form` on macOS 27.3 is a mini `NSSwitch`, 36 x 16 (measured 2026-12-14), and the HIG asks for a mini switch in a grouped form's row, so the Glass look's `Compact` switch is that mini switch (L33). The iPhone's own sizes (a 51 x 31 switch, 44-point rows and bars) are **to verify** on a device.

### 4.6 Pointer, menus and window chrome (checked)

- Present at run time on the Mac idiom: `UIPointerInteraction`, `UIPointerStyle`, `UIHoverGestureRecognizer`, `UIContextMenuInteraction`, `UIFocusEffect`, `UIFocusHaloEffect`, `UITitlebar`, `NSToolbar`, `NSUIViewToolbarItem`. A `UIPointerInteraction` is enabled when made; a `UIHoverGestureRecognizer` is made in state `.possible`. Each of them, `UISplitViewController(style: .doubleColumn)`, `NSToolbarItem(itemIdentifier:barButtonItem:)` and `NSUIViewToolbarItem(itemIdentifier:uiView:)` links with the gallery's `swiftc` line. What the pointer styles do on the Mac idiom (cursor shapes, hover effects) is **to verify** by eye.
- **`UIWindowScene.titlebar`.** The text-input planner saw `_OBJC_CLASS_$_UITitlebar` undefined. Reproduced and narrowed:
  - `scene.titlebar?.titleVisibility = .hidden`, `.toolbar = NSToolbar(...)`, `.toolbarStyle = .unified` and `print(scene.titlebar as Any)` compile and link: they send messages and never name the class object.
  - `x is UITitlebar` (a reference to the class object) fails to link: `Undefined symbols ... "_OBJC_CLASS_$_UITitlebar"`.
  - The cause: `NSToolbar+UIKitAdditions.h` in the SDK's `System/iOSSupport` UIKit declares `@interface UITitlebar`, but the link stub does not export the class. `System/iOSSupport/System/Library/Frameworks/UIKit.framework/Versions/A/UIKit.tbd` carries UIKitCore's exports too (its documents include `UIKitCore.framework`'s install name) and lists `NSUIViewToolbarItem`, declared in the same header, but no `UITitlebar`; no other `.tbd` file in the SDK lists it. `nm -u` of an object that uses `NSUIViewToolbarItem` shows `_OBJC_CLASS_$_NSUIViewToolbarItem`, and it links. The class exists at run time (`NSClassFromString("UITitlebar")`, and `scene.value(forKey: "titlebar")` returns one).
  - So the Mac chrome reaches the title bar through the `titlebar` property only, never by naming the class (no cast, no `UITitlebar.self`, no subclass). Whether a later SDK exports it is **to verify** at each Xcode update.
- **Other APIs the chrome uses** (compile checks with the same line): `UIViewController.setContentScrollView(_:for:)` and `sheetPresentationController` need Mac Catalyst 15.0 (the compiler's availability errors at a 14.0 target); `UIResponder.buildMenu(with:)` with a `UIKeyCommand` compiles at 14.0. All three are inside the gallery's 16.0 floor.
- **Insets on the Mac idiom** (the root view's `safeAreaInsets`, a 1,024 x 768 window): no toolbar, title shown: top 32; title hidden (`titleVisibility = .hidden`): still 32; an empty `NSToolbar` with `.unified`: 66; with `.expanded`: 48. With items the expanded toolbar is taller (**to verify**).

### 4.7 SF Symbols (the HIG; the licence itself not read)

- HIG, SF Symbols: "Be sure to understand the terms and conditions for using SF Symbols, including the prohibition against using symbols (or images that are confusingly similar) in app icons, logos, or any other trademarked use." Symbols that depict Apple products: "You can display these symbols in your app, but you can't customize them."
- The licence agreement that ships with the SF Symbols app is not installed here and was not read. Whether a symbol may ship as a file in an app bundle, and whether it may be drawn on another platform, are **to verify** in that licence; the brief's premise (no files in a bundle) is taken as given until then.
- Checked: `UIImage(systemName:withConfiguration:)` returns `plus`, `chevron.left`, `gearshape`, `trash` and `square.and.arrow.up` on the Mac idiom, sized by the text style (body: `plus` 13.5 x 12.5 pt; iPad idiom 18 x 17), and `UIGraphicsImageRenderer` draws each into a 2x bitmap. So a host can draw a symbol at run time from the system, with no file in the bundle.

### 4.8 Still to verify

1. Every iPhone value: system colours, the switch, row and bar heights, the large title's collapse (section 10.3), on a device or the iOS Simulator.
2. Whether rustybuzz applies SF's `trak` table (iOS design R10).
3. The cursor shapes and hover effects of `UIPointerStyle` on the Mac idiom.
4. The SF Symbols licence terms (4.7).
5. iOS 26 and later control shapes (capsule buttons, corner radii of grouped lists, the glass bars): read from the SwiftUI twin's native controls side by side (section 12), not copied from memory.
6. Whether a later SDK exports `UITitlebar`.
7. The Liquid Glass items of 4.9 marked to verify: the iPhone, the tab bar and sheets, Reduce Transparency, Increase Contrast and Low Power Mode on the system's glass, and the look before iOS 26 (whose shapes and sizes the classic option of 18.4 needs, from a device or simulator below 26: the compatibility key is ignored by a 27 SDK build).

### 4.9 Liquid Glass on this Mac (checked)

**What was run.** A throwaway Mac Catalyst program in the session's scratchpad (Mac idiom, `UIDeviceFamily` `[2, 6]`, bundle id `dev.framebind.scratch.glass`), built with the gallery's `swiftc` flags but `-target arm64-apple-ios26.0-macabi`, run on macOS 27.3 with the macOS 27.0 SDK of `Xcode-beta.app`. Its window held a `UINavigationController` whose root view's backing layer was a `CAMetalLayer` set as `MetalBackend` sets it (`framebufferOnly` on, `BGRA8Unorm_sRGB`), drawn with a render pass and a fragment shader that writes a coloured checker. Above it: a `UIVisualEffectView` with `UIGlassEffect(style: .regular)` and `cornerConfiguration = .capsule()`, two `UIButton`s with `UIButton.Configuration.glass()` and `.prominentGlass()`, a SwiftUI `Text` with `.glassEffect(.regular, in: .capsule)` in a `UIHostingController`, a `UISegmentedControl`, and a bar button item. Pictures were taken with `screencapture -l` of the window. The program, its pictures and the `~/Library` entries it made (its preferences and saved state) were deleted after.

| Question | Result | Source |
| --- | --- | --- |
| Does the SDK give `UIGlassEffect` on Catalyst? | Yes: `UIGlassEffect` (styles `.regular`, `.clear`; `tintColor`, `isInteractive`) and `UIGlassContainerEffect` (`spacing`), `API_AVAILABLE(ios(26.0))`; both classes are in the `iOSSupport` `UIKit.tbd`, and both exist at run time (`NSClassFromString`). At the gallery's 16.0 target the compiler refuses them without `if #available` ("only available in Mac Catalyst 26.0 or newer"). | `UIGlassEffect.h` in the SDK; the check |
| Does SwiftUI's `glassEffect` exist on Catalyst? | Yes: `glassEffect(_:in:)`, `glassEffectID`, `glassEffectUnion`, `glassEffectTransition`, `@available(iOS 26.0, macOS 26.0, ...)`, in `SwiftUICore`'s `arm64e-apple-ios-macabi.swiftinterface`; it compiled, linked and drew. | the interface file; the check |
| Glass button configurations | `UIButton.Configuration` `glass()`, `prominentGlass()`, `clearGlass()`, `API_AVAILABLE(ios(26.0))`; `glass()` and `prominentGlass()` drew as glass capsules. | `UIButtonConfiguration.h`; the check |
| Can a glass view sit above our `CAMetalLayer` and sample it? | Yes. Every glass surface showed the Metal checker blurred and bent at its rim, with a light rim along the edge, over a framebuffer-only sRGB layer drawn by a render pass. A second frame drawn 30 px shifted moved the blurred pattern under the glass: the glass follows a re-presented Metal frame. | the check (two pictures) |
| How is it drawn? | The effect view's layer tree holds a `_UIMultiLayer` with one filter; each glass button's tree ends in a `CALayerHost`. So part of the system's glass may be drawn outside the app's own process (by the render server); the check did not prove where. | the check (layer dump) |
| The system bars over a Metal layer (Mac idiom) | `navigationBar.frame.height` read 0 and the view's top safe area 52: the Mac idiom shows no navigation bar. The title ("Glass probe") and the traffic lights sit in the window's title bar, drawn over the Metal content with no bar background, and the bar button item showed as a round glass button at the title bar's right end. | the check |
| Scroll edge effect | `UIScrollView.topEdgeEffect` (`UIScrollEdgeEffect`, iOS 26) exists in the SDK; not run. | `UIScrollView.h` |
| Accessibility and power flags | `UIAccessibility.isReduceTransparencyEnabled`, `isDarkerSystemColorsEnabled` (Increase Contrast) and their change notifications exist and read false here; `ProcessInfo.isLowPowerModeEnabled` read false. What the system's glass does when each is on was not checked (the settings were not changed). | `UIAccessibility.h`; the check |
| Tab bar, sheets, the iPhone | Not checked. To verify on a device or the iOS Simulator (not installed). | |
| The look before iOS 26 | Not checked (this Mac runs macOS 27). The SDK headers do not name an opt-out of the new design. Apple documents one Info.plist key, `UIDesignRequiresCompatibility` (iOS, iPadOS, macOS and tvOS 26.0): with YES "the system runs the app using a compatibility mode for UI elements", which "displays the app as it looks when built against previous versions of the SDKs"; Apple says to use it "temporarily", and "the system ignores this key when you build for iOS 27 or later, iPadOS 27 or later, Mac Catalyst 27 or later, macOS 27 or later". The gallery builds with the macOS 27.0 SDK, so the key gives it nothing (section 18.4). | Apple's documentation page for the key, read on 2026-12-08 through its documentation JSON |

Two facts follow for this design: native chrome on Apple gets real Liquid Glass over Framebind's Metal content at no renderer cost (D-IOS-17 step 1 holds), and SwiftUI's `glassEffect` is available for the twin of rule 17 (section 12).

## 5. How a look and a density are chosen

### 5.1 The constraint

Rule 23 forbids a platform type, name or `target_os` branch in the API or logic of core, widgets, layout or text, and rule 25 lets a host decide nothing an app sees beyond `Env` values. A widget therefore cannot ask "am I on a Mac". Two separate questions remain:

- **Density** (how big controls and text are, and whether hover matters) is a property of the input device and the window, not of a brand. It is a neutral `Env` value the host sets.
- **Look** (colours, shapes, type, control styles) is the app's choice. The app crate that carries the `app!` line for a platform is already per platform (`framebind-gallery-android`, `framebind-gallery-apple`), so the look is chosen there, with no `cfg` anywhere.

### 5.2 Density in `framebind-core`

- `Density`, a `#[non_exhaustive]` enum: `Touch` (the default: phones, tablets) and `Compact` (a pointer-first window: the Mac idiom, Windows, Linux).
- `Env::density: Signal<Density>`, `Touch` at start; the host sets it with `App::set_density(Density)`. An app may write the signal to force one. The names are decision L6 (decided: as listed in 15.1, with no override signal of its own, unlike `dark_override`).
- The Apple host sets `Compact` when the scene's idiom is `.mac`, and `Touch` on an iPhone. Android sets nothing (stays `Touch`). A future Windows or Linux host sets `Compact`; a desktop host on a touch screen may switch on the last pointer kind (a later decision).
- **Two display settings join it**, so the glass falls back without an app's help (section 17.6): `Env::reduce_transparency: Signal<bool>` and `Env::increase_contrast: Signal<bool>`, both false at start, set by `App::set_reduce_transparency` and `App::set_increase_contrast` (names: decision L6, decided), beside the existing `Env::power_saving`. The Apple host feeds them from `UIAccessibility.isReduceTransparencyEnabled` and `isDarkerSystemColorsEnabled` and their notifications, and power saving from `ProcessInfo.isLowPowerModeEnabled` (all in the SDK, 4.9), through new `HostCore` methods in `framebind-host` so a later Android source reuses them (plan task 8). The Android host feeds power saving today; its sources for the other two are to verify (section 17.6).
- **The roadmap.** `Env::increase_contrast` is the "high contrast" value of R-CORE-26 ("More host values in `Env`"); phase 1a builds that part of R-CORE-26 and leaves its window size, lifecycle states and locale to it. The roadmap row records this in plan task 1.

### 5.3 Looks in `framebind-widgets`

- **`Theme` grows** (all `Copy`, so resolving a theme allocates nothing, rule 11): `TypeStyle` gains `weight` (Apple's Headline is Semibold on iPhone, Bold on the Mac); `Colors` gains roles `Separator`, `Fill` (the fill of a bordered button, a segmented track, an off switch), `Hover` and `Focus`; a new `Controls` struct holds the metrics a look and a density set: the minimum target, the control height, the list row height, border and separator widths, the focus ring's width, offset and whether it has a gap (drawn through core's focus-ring API, 6 and decision L24), and neutral shape choices (`ButtonShape::{Capsule, Rounded}` with its radius, `ToggleShape::{Track, Checkbox}`). Every new enum is `#[non_exhaustive]`; every new struct keeps public fields with a `const fn new` (guideline 40). `Colors` also gains `PrimaryFill`, the filled button's colour (decision L17 b: a darker blue than `Primary` in the Glass look; equal to `Primary` in Soft and today's look).
- **Materials.** `Theme` gains `materials: Materials`: for each material role (`Bar`, `Floating`, `Sheet`, `Card`; `#[non_exhaustive]`) a `Material` value (`#[non_exhaustive]`): either `Solid(ColorRole)` or `Glass(GlassTokens)` (tint, clear tint, blur and lens in dp, highlight, border, fallback; a widgets type with a `const fn new`), which a widget resolves into core's `GlassStyle` when it paints (section 17.1). Soft's materials are all solid; Glass's are glass. A widget asks for a material role (a top bar asks for `Bar`) and never for "glass", so a widget has one code path for both looks.
- **`Look`**: a `Copy` value that turns a `LookInput` into a `Theme`. `LookInput` (`Copy`, `#[non_exhaustive]`) carries `dark`, `density`, `reduce_transparency`, `increase_contrast`, `power_saving` and `accent` (an `Option<Accent>`, `None` for the look's own accent), so a look resolves its fallbacks and its accent roles itself. `Look::new(fn(LookInput) -> Theme)` makes a whole look (Soft and Glass are made so). `framebind_widgets::DEFAULT_LOOK` is Soft (`SOFT` is the same value under its own name); `theme(dark)` stays and returns the default look's `Touch` theme, so code that calls it keeps working.
- **Customising a look** (decision L23, decided). An app changes a look without writing one, in two ways that keep `Look` a `Copy` value:
  - `Look::with_accent(self, accent: Accent) -> Look`: a copy whose `LookInput::accent` is `Some(accent)`. `Accent` (its shape is proposed: `Copy`, `#[non_exhaustive]`, `const fn new(light: Rgba, dark: Rgba)`) is the app's brand colour per theme; the look's own function derives every accent role from it (Soft: the button fill, hover and pressed, the accent on controls, accent text, the tints and the focus ring; Glass: `Primary`, `PrimaryFill` and `Focus`). White labels on the app's accent are the app's to check: the look's tests check only its own accent.
  - A look function that receives the base theme: a copy whose `theme` runs the base look and then the app's `fn(LookInput, Theme) -> Theme` on its result (proposed name: `Look::with_adjust`), for any other token. A plain `fn`, not a closure, so the look stays `Copy` and allocates nothing; its values are the app's constants.
  - Order: the base look with the accent in its input, then the adjust function. A later host-fed accent (decision L11's later step, `Env::accent`) fills `LookInput::accent` when the app gave none.
- **Installing:** `set_look(look)` (no `BuildCx`: decision L4, decided) writes a `Signal<Look>` that `app_local` keeps under a private key (rule 92: no thread-local); the key type's `Default` makes the signal with `DEFAULT_LOOK` and no owner, so the first call from a handler, which has no `BuildCx`, makes it as well as a build does. It is per `App`, so two `App`s on one thread keep their own looks. It panics outside `Runtime::enter`, as `app_local` does. A handler may call it at any time: the gallery's look switch does (section 11).
- **Reading:** `theme_source(cx) -> ThemeSource`, a `Copy` handle of one `Memo<Theme>` per app over the look signal and the five `Env` signals a `LookInput` holds (the look, `dark`, `density`, `reduce_transparency`, `increase_contrast`, `power_saving`), made once outside any subtree (plan task 2, fix round 1); `ThemeSource::get()` reads that memo, tracked, inside a binding: one source where a binding read one (`dark`) before, and an `Env` change that leaves the theme equal reruns no binding. Every widget replaces `theme(dark.get())` with it; component contract rule 1 changes to say so. A look, density or display-setting change repaints without a rebuild (contract rule 5).
- **Control styles that differ by more than tokens** (a Mac checkbox against a track switch; a capsule against a rounded rectangle; a grouped inset list against a flat one) are expressed as `Controls` shape choices that every widget implements, never as a look name inside a widget.

### 5.4 Where the two looks live (decision L3)

Decided (L3 a, the maintainer, 2026-12-08): **Soft is the default look inside `framebind-widgets`** (`DEFAULT_LOOK`, also named `SOFT`), so every app gets it with no extra crate, in line with the roadmap's "One look in the core". **Glass is a package crate, `framebind-look-glass`**, using `framebind-core` and `framebind-widgets` only, exporting `GLASS: Look`. It replaces the first draft's `framebind-look-apple`: the Glass look runs on every platform, so the name says what it is, not where. It is the roadmap's R-OFF-16 ("Cupertino look package") brought forward and widened. The roadmap gives R-OFF-16 three dependencies, R-CORE-24 (accessibility roles for standard controls), R-CORE-25 (scroll phase events) and R-CORE-13 (arcs, paths, gradients); phase 1's package is tokens and materials and needs none of them, so it comes first and the three stay with the phases that need them (3 for the roles, 6d for the scroll events of the collapsing title, 3n and later for arcs). Plan task 7 notes this on the roadmap row. The crate graph rule (guideline 22) gains one line: "a look package uses core and widgets".

Why a package for Glass: depending on it is what turns the glass pass on (from phase 6a; in phase 1 the package enables no feature). `framebind-look-glass` enables a `glass` feature of `framebind-core`, which enables the same feature of `framebind-render` (the `effects` feature of the advanced GPU track, §6.7, narrowed to the glass pass; section 17.8). An app that never names Glass compiles no glass code (pillar 2: app size), and an app that names it cannot get a Glass look without the pass by mistake. A Glass look in a build without the pass would draw every glass surface as its solid fallback.

**Feature unification.** Both gallery crates depend on `framebind-look-glass` (5.5), so from phase 6a the Android gallery's library and every `cargo test --workspace` build `framebind-core` and `framebind-render` with the `glass` feature on: Cargo unifies a package's features across the packages one build selects. The gallery carries the pass by choice, as the demo of both looks; an app that names only Soft does not. The no-feature path is then tested by a build that selects no package that enables it: `cargo test -p framebind-core -p framebind-render -p framebind-widgets` (17.8).

The Glass look's tokens are Apple's (section 8): on Android, Windows and Linux they are drawn with that platform's system font and at its density, and the look holds no platform branch (rule 23): its values are neutral numbers, and the words "Apple", "iOS" and "Mac" appear only in its docs and comments.

### 5.5 Who picks: per platform, or one for all (decision L4)

Decided (L4 a and L16 a, the maintainer, 2026-12-08).

- **The rule.** The look is the app's choice, made in the app's platform crates, which are per platform already (`framebind-gallery-apple`, `framebind-gallery-android`, and later a Windows and a Linux crate). Each passes the look it wants to its shared root; none passes means Soft. No `cfg` and no host decision is involved (rules 23, 25).
- **One for all platforms.** Pass the same look from every platform crate: `GLASS` everywhere for Glass on every device, or nothing anywhere for Soft everywhere.
- **Per platform.** Pass `GLASS` from the Apple crate and nothing from the others: this is the default wiring the templates and `docs/guides/building-an-app.md` show (Glass on iPhone and the Mac, Soft on Android, Windows and Linux; pillar 4: sensible defaults with opt-in choices).
- **At run time.** `set_look(look)` from a handler switches the look of a running app without a rebuild (5.3), for an app that offers its users the choice.
- **The gallery.** `gallery_with_looks(start: Look, glass: Look)` is its root: it starts with `start`, and the Lab page's "Look" switch installs `glass` for "Glass" and `SOFT` for "Soft" with `set_look`, so a developer sees both looks on any device (section 11). `framebind-gallery` takes the Glass look as an argument because it does not depend on the package; `gallery()` stays and calls `gallery_with_looks(DEFAULT_LOOK, DEFAULT_LOOK)`. `framebind-gallery-apple` passes `(GLASS, GLASS)`, `framebind-gallery-android` passes `(SOFT, GLASS)`; both gallery crates therefore depend on `framebind-look-glass`. Host tests, the scene set and the Android goldens build `gallery()`, the default look.

### 5.6 Rejected

- **Both looks inside `framebind-widgets` (L3 c).** Two constants `SOFT` and `GLASS` with nothing else to add. Simpler for a developer by one line, but the glass pass's feature would have to be on for every app (or a `GLASS` without the feature silently draws solid surfaces), and widgets would carry Apple's metrics as its second default.
- **Two packages, `framebind-look-soft` and `framebind-look-glass`, with today's look kept as the neutral default (L3 b).** Every app that wants the chosen Android look then needs a package; the default would stay the look the maintainer rejected.
- **A look value set by the host.** The host would decide a look, which rule 25 gives to the app.
- **A `cfg(target_vendor = "apple")` in the gallery crate.** Host tests run on macOS, where it is true: the gallery's tests and the scene-set goldens would switch looks on this Mac and not on Linux CI.
- **System colours fed by the host for every role, with no tokens.** No density, type or shapes come from it, and the tests need fixed values. A host-fed accent comes later (decision L11 a, decided).

## 6. Pointer behaviour (every pointer platform)

The Mac and the future Windows and Linux hosts need the same core pieces (D-DESKTOP-02, R-DESK-1). The names of hover, cursors and the focus ring are decision L6 (decided, 15.1); the mouse-button names below are proposals for phase 5. The roadmap puts R-DESK-1 after R-DESK-5, the desktop parity map; phase 1b builds R-DESK-1's hover and cursors ahead of the map because the Mac window needs them now, and leaves mouse buttons to phase 5 (the wheel exists: `ScrollInput`). Plan task 4 notes this on the roadmap row.

- **Hover.** `App::hover(x_px, y_px, time_ns)` and `App::hover_end()` from the host (a mouse or trackpad pointer that is not pressed); the core hit-tests as for a `Down` and keeps one hovered element: the nearest on the hit path with a hover handler. `BuildCx::on_hover_change(e, f: FnMut(bool))` runs on entry and exit. A hover never enters the gesture arena, never taps, and changes neither focus nor `Env::press`. Rule 11: a hover move allocates nothing, and wants a frame only when a handler writes a signal.
- **Hover states in widgets.** Buttons, icon buttons, list rows, swipe rows, the snackbar's button and the dialog's buttons show the `Hover` role while hovered and the pressed fill while pressed; hover changes no meaning.
- **Cursors.** `BuildCx::set_cursor(e, Cursor)` with `Cursor` `#[non_exhaustive]` (`Default`, `Text`, `Pointer`, `ResizeHorizontal`, `ResizeVertical`, `NotAllowed`). The host reads `App::cursor() -> Cursor` after each hover (a pull, as `App::wants_frame`), so no `PlatformRequest` variant is added: `PlatformRequest` is exhaustive (guideline 40), lives in `text_input/mod.rs` (a text-input file) and would make Android's host change. On the Mac idiom the shell answers its `UIPointerInteraction` delegate's `styleFor:region:` from it (a text field: `UIPointerStyle(shape: .verticalBeam(length:))`), **to verify** on Catalyst. macOS keeps the arrow over buttons; the own design on Windows and Linux uses the platform's convention too.
- **Focus rings.** They exist (shown after key input only, `focus_ring_only_after_key_input`), with a fixed width and offset (section 3). A core API sets them per element (decision L24, decided; plan task 4b): `Visual` gains `focus_ring_width` and `focus_ring_offset` (dp, defaults the public constants `FOCUS_RING_WIDTH_DP` 2 and `FOCUS_RING_OFFSET_DP` 2, so an element that sets neither draws today's ring) and `focus_ring_gap: Option<Rgba>` (`None` by default: no gap), each with a `Visual` builder of the same name; `MAX_FOCUS_RING_DP` (8) bounds the width and the offset (a larger value is clamped to it, a negative or non-finite one takes the default). The gap fills the band between the box and the ring with its colour, as a second `Quad` border drawn under the ring; where the ring does not fit its clip and is drawn over the box's own edge (`push_ring`'s inset path), the gap is drawn just inside the ring. `paint.rs` reads the three from the element's `Visual` where it notes the ring (`note_ring`), so `App`'s ring state keeps only the colour. The look sets the colour (`Focus`) and the three values through `Controls`: Glass a 3-point ring of the accent at about half alpha outside the control, no gap (to verify against the twin); Soft a 2 dp ring of the focus colour outside a 2 dp gap in the surface colour (9.6.6).
- **Right-click.** The core's context menus exist (`MenuAction`, the field menu). A secondary click opens them on a pointer platform (`UIEvent.ButtonMask.secondary` on Catalyst, to verify). That needs the button in the event, which `PointerEvent` does not carry (`id`, `kind`, `phase`, `x`, `y`, `time_ns`). Proposed for phase 5: `PointerButton` (`#[non_exhaustive]`: `Primary`, `Secondary`, `Middle`), the field `PointerEvent::button` (`Primary` for touch and pen) and `PointerEvent::with_button`, beside the existing `with_kind`. Native `UIContextMenuInteraction` menus are a chrome item (section 10), later.
- **Overlay scroll indicators.** None exist. The scroll view draws an indicator while it moves and, on `Compact`, while hovered; thin (Apple about 3 pt on iPhone, the Mac's overlay scroller wider on hover: to verify; the own design 4 dp), fading after 1 s at rest with no frame requested at rest. Phase 5.
- **The Mac idiom against the iPad idiom.** Keep the Mac idiom (`UIDeviceFamily` 6): section 4.1 shows the iPad idiom drawn at 77 % with iOS sizes, which is the "phone-scale" look the maintainer objected to.

## 7. Touch targets per density (a contract change)

Rule 13 and contract rule 4 require 48 dp targets everywhere. Apple's HIG gives 44 x 44 pt by default and 28 x 28 minimum on iOS, and 28 x 28 by default and 20 x 20 minimum on macOS (4.5). WCAG 2.2's success criterion 2.5.8 (Target Size, Minimum, level AA) asks for 24 by 24 CSS pixels (**to verify**: the WCAG page was not read in this session).

Decided (L5 a, the maintainer, 2026-12-08): the minimum target is a `Controls` token with floors the contract fixes: in `Touch` density at least 44 dp (Glass uses 44; Soft keeps 48); in `Compact` density at least 24 dp, with Apple's 20-point minimum controls given a 24 dp hit area around them. `MIN_TOUCH_DP` stays as Soft's touch value. Tests check the target against `theme_source(cx).get().controls.min_target` instead of the constant.

## 8. The Glass look (Apple's tokens and Liquid Glass; D-IOS-17 steps 2 and 3)

The Glass look is Apple's look: the colour, type, shape and control tokens of 8.1 to 8.4, and the glass material of 8.7. On iPhone and the Mac it is the default. On Android, Windows and Linux an app may install it (section 5.5); it is then drawn with that platform's system font and density, and every glass surface, the bars included, is Framebind's own (section 10.5).

### 8.1 Colour roles

Values: Mac from section 4.4 (checked); iPhone from the HIG where it gives them (blue, red, green) and from UIKit's long-published defaults otherwise, **to verify** on a device. Alpha is written as a fraction.

| Role | iPhone light | iPhone dark | Mac light | Mac dark | UIKit name |
| --- | --- | --- | --- | --- | --- |
| Background | 242, 242, 247 | 0, 0, 0 | 236, 236, 236 | 30, 30, 30 | `systemGroupedBackground` |
| Surface | 255, 255, 255 | 28, 28, 30 | 255, 255, 255 | 50, 50, 50 | `secondarySystemGroupedBackground` |
| SurfacePressed | 209, 209, 214 | 58, 58, 60 | 120, 120, 128 at 0.20 | 120, 120, 128 at 0.36 | `systemGray4` (cell highlight); Mac `systemFill` |
| OnSurface | 0, 0, 0 | 255, 255, 255 | 0, 0, 0 at 0.847 | 255, 255, 255 at 0.847 | `label` |
| OnSurfaceMuted | 60, 60, 67 at 0.6 | 235, 235, 245 at 0.6 | 0, 0, 0 at 0.498 | 255, 255, 255 at 0.549 | `secondaryLabel` |
| Primary | 0, 136, 255 | 0, 145, 255 | 0, 136, 255 | 0, 145, 255 | `systemBlue` (`tintColor`) |
| PrimaryFill (new: filled buttons) | 0, 113, 227 | 0, 113, 227 | 0, 113, 227 | 0, 113, 227 | none: decision L17 b, white on it 4.70:1 |
| OnPrimary | 255, 255, 255 | 255, 255, 255 | 255, 255, 255 | 255, 255, 255 | |
| PrimaryPressed | Primary at 0.7 (to verify) | Primary at 0.7 (to verify) | same | same | |
| Outline | 198, 198, 200 | 56, 56, 58 | 231, 231, 232 | 42, 42, 44 | `opaqueSeparator` |
| Separator (new) | 60, 60, 67 at 0.29 | 84, 84, 88 at 0.65 | 0, 0, 0 at 0.10 | 255, 255, 255 at 0.12 | `separator` |
| Fill (new) | 118, 118, 128 at 0.12 | 118, 118, 128 at 0.24 | 118, 118, 128 at 0.12 | 118, 118, 128 at 0.24 | `tertiarySystemFill` |
| Hover (new) | (no hover) | (no hover) | 120, 120, 128 at 0.16 | 120, 120, 128 at 0.32 | `secondarySystemFill` |
| Focus (new) | Primary | Primary | Primary | Primary | the accent, opaque (decided 2026-12-17): at 0.5 the ring was about 1.5:1 in light. 3:1 or more on the surface, the page and the glass fallbacks, but for the Mac's light page (2.97:1, recorded) |
| Danger | 255, 56, 60 | 255, 66, 69 | 255, 56, 60 | 255, 66, 69 | `systemRed` |
| Scrim | 0, 0, 0 at 0.20 | 0, 0, 0 at 0.48 | same | same | to verify |

The Mac's `Primary` is the user's accent (4.4); a fixed blue is phase 1, a host-fed accent later (decision L11 a, decided). White on Apple's blue is 3.52:1 (0, 136, 255) and 3.23:1 (0, 145, 255): below AA's 4.5:1 for normal text, though it is what UIKit's `systemBlue` gives (4.4). Decision L17 (decided: b) gives filled buttons a darker blue, `PrimaryFill` 0, 113, 227 (4.70:1), and keeps Apple's blue for every other accent use. Text on alpha colours blends over its surface, as UIKit's does.

Three more pairs fall below AA with Apple's values, computed by script after alpha blending:

- **Secondary text.** `OnSurfaceMuted` (`secondaryLabel`) in light: 3.44:1 on the iPhone's `Surface` and 3.30:1 on its `Background`; 3.95:1 and 3.82:1 on the Mac's; 3.34:1 (iPhone) and 3.89:1 (Mac) on the glass `fallback` (8.7). Dark passes (5.06 to 6.36). Decision L26 a (the maintainer, 2026-12-08): Apple's values, each light pair recorded as an exception to AA by name in the Glass look's tests. The darker option (the Mac's black at 0.56: 4.73:1 on `Background`, 4.84:1 on the fallback; the iPhone's 60, 60, 67 at 0.75: 4.85:1 and 4.94:1) was not taken.
- **Accent text.** `Primary` as text (a `Plain` or `Tonal` button's label, a link) in light: 3.52:1 on white `Surface`, 3.15:1 on the iPhone's `Background`, 2.98:1 on the Mac's, 3.04:1 on the `Tonal` button's `Fill` over `Surface` and 2.75:1 (iPhone) and 2.61:1 (Mac) over `Background`; in dark 3.96:1 on the Mac's `Surface` (50, 50, 50), 3.95:1 (iPhone) and 3.09:1 (Mac) on the `Fill` over `Surface`, 3.89:1 on the Mac's `Fill` over `Background`, and 5.16:1 and up on the other pairs. `PrimaryFill` as text does not cure it (3.98:1 on the Mac's `Background`). Decision L28 a (the maintainer, 2026-12-08): Apple's blue as text, each pair below AA recorded as an exception; no accent text role is added.
- **The danger button.** White on `systemRed` is 3.57:1 (255, 56, 60) and 3.43:1 (255, 66, 69), the filled-button case of L17 for `ButtonVariant::Danger` (decision L25). Decision L27 a (the maintainer, 2026-12-08): Apple's `systemRed`, with white on it recorded as an exception for danger labels.

### 8.2 Type roles

Each role maps to one Apple text style; tracking follows section 4.3 (phase 2 makes `framebind-text` apply it, section 8.6).

| Role | iPhone (`Touch`) | Mac (`Compact`) |
| --- | --- | --- |
| Title (a screen's title in content, before native chrome) | Large Title 34 / 41, Bold (HIG Typography: Large Title 34 / 41 at the default size, weight Regular, emphasized weight Bold; this design uses the emphasized weight, and which one UIKit's large title draws is to verify on the twin) | Title 2 17 / 22, Bold |
| Headline | Headline 17 / 22, Semibold | Headline 13 / 16, Bold |
| Body | Body 17 / 22, Regular | Body 13 / 16, Regular |
| Label (buttons, tabs) | Body 17 / 22, Regular (to verify against `UIButton.Configuration`) | Body 13 / 16, Regular |
| Caption | Footnote 13 / 18, Regular | Subheadline 11 / 14, Regular |

`TypeStyle` sizes stay in dp before the user's font scale, so Dynamic Type keeps working through `Env::font_scale`.

### 8.3 Shapes, separators, materials, controls

| Token | iPhone (`Touch`) | Mac (`Compact`) | Source |
| --- | --- | --- | --- |
| Minimum target | 44 | 24 (controls 20 to 28) | HIG, Accessibility; section 7 |
| Control height | 34.5 (button; a Glass button draws 44 dp tall at `Touch` until the widget draws at the control height and takes the target as its hit area, plan task 7b), 32 (segmented) | 24 (button), 22 (field, to verify against 20 measured), 20 (segmented inner) | 4.5 |
| List row | 44 | 28 (25 measured for a plain cell; System Settings-style forms are taller, to verify) | 4.5 |
| Group (card) radius | 26 (the mock-up's reading of iOS 26's inset groups; to verify) | 12 (to verify) | twin |
| Button shape | capsule for prominent and bordered (to verify for iOS 26 and later) | rounded, radius 6 (to verify) | twin |
| Separator | 0.5 pt hairline, inset 20 from the leading edge (4.5 measured 20 on the iPad idiom, the iPhone's stand-in; the iPhone's own inset is to verify) | 0.5 pt, inset 20 (measured left inset) | 4.5 |
| Toggle | track 51 x 31 (to verify) | in a grouped form a mini switch, track 36 x 16, knob 21 x 13 at an inset of 1.5 (measured, L33); a `UISwitch`'s default style is a checkbox 16 x 16 (measured) | 4.5 |
| Materials | glass (8.7) on bars, floating buttons, cards over content, the dialog and island, Framebind's sheets; grouped lists and their rows stay solid (`Surface`) | same | 4.9; the HIG's Materials page (to read) |
| Focus ring | 3 pt, the accent, opaque, outside the control, no gap, shown only after key input (core's focus-ring API, L24) | the same | 6 |

### 8.4 Widget variants

| Widget | Glass look |
| --- | --- |
| `button` | `Filled` draws as prominent (`PrimaryFill`, white text), `Tonal` as bordered (`Fill` background, accent text), `Plain` as plain (accent text, no fill), `Danger` (new, decision L25) as Apple's destructive prominent button (a red fill, white text; its red is Apple's `systemRed`, decision L27 a). The variant names stay (decision L14 a, decided). On `Compact` the bordered button is a white (light) or grey (dark) push button with a hairline, as AppKit's. |
| `icon_button` | plain accent symbol, 44 target on `Touch`; on `Compact` a 28 x 24 toolbar-style button with a `Hover` fill |
| `card` | a grouped inset group: `Surface`, the group radius, no shadow, no border |
| `divider` | the `Separator` hairline, inset |
| `text_field` | a rounded rectangle on `Fill` (iPhone) or a bordered white field (Mac); the caret, handles and menu wait for the text-input slice (R8) |
| `progress_bar`, `spinner` | a 4 pt track in `Fill` with the accent; the spinner as Apple's activity indicator (12 spokes, to verify) |
| `dialog` | Apple's alert proportions (a narrow centred alert, about 270 points wide: to verify against the twin; centred title; stacked or side-by-side buttons with separators), drawn by Framebind on the `Floating` glass material (8.7), over the scrim; a native `UIAlertController` is a chrome item, later |
| `snackbar` | no Apple counterpart: a capsule banner on the `Floating` glass material |
| `top_bar`, `scaffold` | until native chrome (phase 4) replaces them on Apple: the `Bar` material, glass, over content that scrolls under it; on Android, Windows and Linux they stay Framebind's own glass bars (10.5) |
| New (phase 3): switch, segmented control, grouped list section and row (title, value, chevron), checkbox, radio, stepper, slider, chip, menu (with pull-down and pop-up buttons), tabs (a floating glass capsule bar on `Touch`; on `Compact` the drawn sidebar of phase 1g, 10.7), sheet (`Sheet` glass material); and the rest of Apple's set in section 18.2 (context menu, search field, popover, action sheet, picker, page control, disclosure, gauge) | Apple shapes from `Controls`; each is a new widget for every look; Apple has no chip, so a chip in the Glass look is a capsule on `Fill` (Soft's chip is 9.6.6) |
| A floating action (an `icon_button` with the floating style, new) | a glass circle, 48 pt on `Touch`, on the `Floating` material |

### 8.5 Icons

Recommended (decision L9): Lucide stays the icon set inside Framebind's content on every platform in phases 1 to 3. Native chrome on Apple (phase 4) names SF Symbols for its bar, toolbar, tab and sidebar items, which UIKit draws: no file ships and nothing is drawn on another platform. A later option draws a named SF Symbol inside content through the host (4.7 shows it works on Catalyst): it needs a host-drawn image path into the colour atlas, and the licence read first.

### 8.6 Text rendering

The system font is already the platform's (CoreText's primary font, the text-input slice's chain). Native-looking text also needs SF's optical size and tracking (4.3). Recommended (decision L13): `framebind-text` sets `opsz` to the size in points, clamped to the font's axis, for every variable font with that axis, and applies a font's own `trak` table by size when it has one, so every size of SF matches CoreText without a per-style token; a `TextStyle::letter_spacing` stays possible for fonts without `trak`. This sits in `framebind-text`'s `font/` and `weight/`, which the text-input slice's tasks 11 and 12 edit, so it runs after them (phase 2).

### 8.7 The glass material

**Sources.** The source for every Glass-look decision is Apple's Human Interface Guidelines for iOS 26 and macOS 26 and WWDC25's two design sessions (the maintainer, 2026-12-08: "we should use official Apple UI guidelines"); Flutter's Cupertino widgets are not a reference, as they follow the older iOS design. Read on 2026-12-08, the HIG pages through their documentation JSON (`developer.apple.com/tutorials/data/design/human-interface-guidelines/<page>.json`) and the sessions through their transcripts on `developer.apple.com/videos`:

- HIG pages: Materials, Color, Layout, Typography, Tab bars, Toolbars, Sidebars, Sheets, Buttons, Scroll views, Search fields. Toggles, Segmented controls, Sliders, Pickers, Menus, and Lists and tables were read too and say nothing about glass beyond Materials (which notes that sliders and toggles take on glass when a person activates them). The Navigation bars page has no JSON at that path; navigation bars are covered by Toolbars ("a top toolbar, also called a navigation bar", Search fields).
- WWDC25: "Meet Liquid Glass" and "Get to know the new design system".

The HIG and the sessions describe the material and the shapes and give no glass numbers. Where they give none, the value is **measured** on this Mac (macOS 27.3) by one of two throwaway probes, both deleted after: a SwiftUI program with `.glassEffect()` over colourful cards (the capture is in the mock-up page), read by eye; and a SwiftUI window with the system's own sidebar (`NavigationSplitView`) and toolbar, read pixel by pixel. iPhone sizes are neither in the HIG nor measured here (no iPhone or Simulator), so they are marked **estimate** and wait for the twin on a device. The source column below says which applies.

**What Liquid Glass is** (HIG Materials; WWDC25 "Meet Liquid Glass"). A functional layer for controls and navigation, such as tab bars and sidebars, that floats above the content layer and lets content "peek through". It "has no inherent color" and takes its colour from the content behind it (HIG Color). Lensing is "the primary way Liquid Glass visually defines itself"; a highlights layer lit by light sources responds to the element's geometry; shadows ground the element and grow stronger over text and lighter over a plain light background (WWDC25). The regular variant "blurs and adjusts the luminosity of background content" and is the one for parts with much text (alerts, sidebars, popovers); the clear variant is "highly translucent", for parts over photos and video, with "a dark dimming layer of 35% opacity" when the content under it is bright (HIG Materials). Glass is more opaque in larger elements such as sidebars (HIG Color), and larger shapes read thicker: deeper shadows, more lensing (WWDC25). Small elements (tab bars, toolbars) switch between a light and a dark look by the content under them, and their symbols and text go darker over light content and lighter over dark (HIG Color); larger elements adapt but do not flip (WWDC25).

Where the capture and the first brief differ: the capture's light glass is paler and less saturated than a saturation of 1.8, so light uses 1.6 with a 0.24 white tint; the capture's dark glass lifts a dark backdrop toward grey and leaves colours almost as they are, so dark uses a faint 0.16 tint with a contrast and brightness lift instead of a dark tint.

A CSS `blur()` radius is the Gaussian's standard deviation, so `blur_dp` is the mock-up's value in dp. The "Draws" column says what draws each token: **render** is the glass pass (section 17) or other renderer work; **core** is a small change in `framebind-core`; **ok** draws today. Since the glass pass (2026-12-22) Metal draws the glass of every glass surface; Vulkan, and a build without core's `glass` feature, paint its `fallback`.

| Token | Light | Dark | What it sets | Source | Draws |
| --- | --- | --- | --- | --- | --- |
| `tint` (bars, controls, floating buttons) | 255, 255, 255 at 0.24 | 40, 40, 44 at 0.16 | mixed over the processed backdrop | HIG Color (no colour of its own); value measured by eye on the `.glassEffect()` probe | render |
| `tint_panel` (a panel of text rows: the Mac sidebar) | 226, 226, 229 at 0.50 | 46, 47, 50 at 0.45 | the same, more opaque | HIG Color (more opaque in larger elements like sidebars); value measured: the system sidebar draws 238, 238, 239 over a white window and 37, 38, 40 over 30, 30, 31 | render |
| `tint_sheet` (a sheet over dimmed content) | 255, 255, 255 at 0.58 | 30, 30, 32 at 0.56 | the same, thickest | WWDC25 "Get to know the new design system" (glass grows more opaque as a sheet is dragged up); value: estimate | render |
| `blur_dp` | 12 (panel 22, sheet 28) | 12 (panel 22, sheet 28) | how soft the backdrop is; larger surfaces read thicker | HIG Materials (the regular variant blurs); WWDC25 "Meet Liquid Glass" (thicker at larger sizes); values measured by eye (12) and estimate (22, 28) | render |
| `saturation` (new) | 1.6 (panel and sheet 1.6) | 1.8 (panel and sheet 1.7) | how strongly colours behind glow through | measured by eye | render |
| `lift` (new: contrast, then brightness) | brightness 1.06 (panel 1.04, sheet 1.05) | contrast 0.86, brightness 1.1 (panel and sheet 0.9, 1.06) | dark: pulls a black backdrop toward grey and leaves bright colours as they are | HIG Materials ("adjusts the luminosity"); values measured by eye | render |
| `highlight` (the rim) | a 1 dp border, a gradient at 135 degrees: white 0.95 at the top-left, 0.30 at 22%, clear from 45% to 78%, 0.30 at the bottom-right | the same with white 0.42 and 0.07 | the light caught by the edge, strongest at the top-left, fading to nothing on the sides | WWDC25 "Meet Liquid Glass" (a highlights layer lit by light sources); values measured by eye; Apple's highlight can follow device motion, which this does not | render: a `Quad` has one solid border colour |
| `specular` (new) | a 1.5 dp line inside the top and left edges, white 0.95 | white 0.42 | the bright inner edge under the rim | as `highlight` | render: `ShadowStyle` has no inset |
| `border` (the edge line) | 0.5 dp, black 0.07 | 0.5 dp, black 0.28 | keeps the edge on white without an outline | measured by eye | ok (a `Quad` border), render when it shares the edge with `highlight` |
| `glow` (new) | a 14 dp inner glow, white 0.45 (sheet 24 dp) | white 0.12 | the brighter band near the edge | measured by eye | render |
| `lens_dp` | 12 | 12 | in the pass, the band where the sample bends along the inward normal (17.2 step 4): at the edge it moves two lens widths in, so the rim shows a mirrored copy of what lies further in (measured 2026-12-17 on the system's glass at its clearest end, where the lens is 6.75 dp; `LENS_BEND` in `framebind-render/src/glass/mod.rs` has the rows) | WWDC25 "Meet Liquid Glass" (lensing); measured: the system toolbar's capsules show a dark crescent at each end where the lens draws in the content beyond them; the width is an estimate | render |
| The lens as the mock-up draws it | a 3 dp edge band (2 dp on controls under 44 dp) where the backdrop is blurred again by 1.5 and lifted: brightness 1.06, saturation 1.15 | the same | stands in for the bend, which CSS draws only in Chromium (an SVG displacement over the backdrop; not seen in this check, no Chromium browser is installed here) | as `lens_dp` | render |
| `shadow` | `dy` 10, blur 28, spread -6, black 0.16; and `dy` 2, blur 6, spread -1, black 0.07 (CSS blur radii: the sigma is half) | `dy` 12, blur 32, spread -6, black 0.55; and `dy` 2, blur 6, black 0.30 | the lift of a floating surface; bars float too | WWDC25 "Meet Liquid Glass" (shadows ground the element; stronger over text, lighter over a plain light background); values measured by eye; the adaptive opacity is not drawn | ok for one shadow with no spread (`ShadowStyle` is `dy`, blur, colour); the spread and the second shadow are core; the adaptive opacity is render |
| `selected` (new: the selected tab, a toggled toolbar item) | white 0.62, a 1 dp inner top line white 0.55, a 0.5 dp edge black 0.04, a shadow `dy` 2, blur 8, black 0.06; the symbol and label in the accent | white 0.16, an inner top line white 0.14, a shadow `dy` 2, blur 8, black 0.2 | a lighter glass lozenge inside the bar | HIG Color (a selected tab bar item may have colour); the lozenge's values: estimate (iPhone, not measured) | ok for the fill and the shadow; the inner line is render |
| `prominent` (a tinted glass button: Done, the primary action) | the accent at full strength with the `highlight` and `specular` on top | the same | the one tinted control of a bar | HIG Color (the system applies the accent to the background of prominent buttons, "colored or stained glass"); WWDC25 "Meet Liquid Glass" (tinting maps a range of tones to the brightness of the content under the element; a solid fill "breaks the visual character"); the mock-up draws a solid accent, not the mapped tones | render (the mapped tones); ok as a solid fill |
| `edge_effect` (new: the scroll edge effect) | where controls overlap content: a blur of 6 that fades from the page colour at 0.72 to clear, 118 dp under the top and 130 dp above the bottom | the same from black at 0.6 | separates floating controls from busy content without a divider | HIG Scroll views (only where a scroll view is behind floating elements; one per view; automatic, soft and hard styles); WWDC25 both sessions (replaces hard dividers; over dark content it dims instead); values: estimate | render (a glass layer without a lens) |
| `fallback` (Increase Contrast, power saving, a weak GPU; Reduce Transparency gives frosted glass, G3 b) | 246, 246, 248 | 38, 38, 40 | the solid fill drawn instead of glass (17.6) | HIG Materials (Reduce Transparency and Increase Contrast change the glass); values: the first design's, unchanged | ok |
| `fallback` with Increase Contrast | the `fallback`, and `border` at 0, 0, 0 at 0.45, 1 dp | the `fallback`, and `border` at 255, 255, 255 at 0.45, 1 dp | an opaque surface with a visible edge | as `fallback` | ok |

**The light numbers are milky in linear light** (2026-12-17). The table's alphas were read off a CSS mock-up, which blends encoded values; the renderer blends linear light, where the light `tint` of 0.24 and `glow` of 0.45 come out much whiter (the glass pass's plan, Task 7, has the levels). Until a capture of the system's light regular glass is measured, the scene set draws light regular glass with a bar tint of 0.16, a sheet tint of 0.40 and a glow of 0.07, and dark glass with a glow of 0.03, all set by eye (`crates/framebind-gallery/src/scene_set/glass/material.rs`).

**The clear material, measured** (2026-12-17, from the maintainer's capture of macOS's Liquid Glass setting at its clearest end: dark, 2x). Alphas are for blending in linear light, as the renderer blends. Light mode and the regular material stay as above until more captures come.

| Token | Dark, clearest end |
| --- | --- |
| tint | 53, 52, 50 at 0.785 |
| `blur_dp` | 0.5 (so no blur pass: the half-size copy alone) |
| `lens_dp` | 6.75, bending 13.5 dp at the edge, mirrored |
| `saturation`, `lift` | 1.0; 1.0 and 1.0 |
| `highlight` | one line of 1 dp, white at about 0.04, at the top and the bottom; nearly none at a capsule's end (our stops draw it even all round) |
| `specular` | none |
| `glow` | white at about 0.006 over 7 dp |

`GlassStyle` (17.1) gains the new fields (saturation, lift, the highlight's gradient stops, the specular line, the glow, the selected lozenge's values) in phase 6a; the tint tiers are three values of the same field. The mock-up's `tint` stands for Apple's regular variant over colourful content; the clear variant is more translucent still and needs the dimming layer (HIG Materials). The panel and sheet blurs (22 and 28 dp: a sigma of 44 and 56 px on a 2x Mac, 66 and 84 px at 3x) need one level more than the bars' 12 dp: by 17.2's rule each level doubles the reach, so three levels (half, quarter, eighth) reach about 36 px and a fourth (a sixteenth) about 72 px. So `MAX_BLUR_LEVELS` is 4 (17.2): the panel takes four levels at either scale, and the 3x sheet takes four with the last level's tap offset widened to reach 84 px, which phase 6a checks against the CPU reference's Gaussian. The fourth level holds a sixty-fourth of the half-size pixels, so the cost is two more small passes and almost no memory (17.3 to 17.5).

**Text on glass.** Text and icons on glass use `OnSurface`. At these tints the fixed content colour does not hold AA over every backdrop, computed with the light theme's black label and the dark theme's white label over the processed backdrop: light glass reaches 4.5:1 only over backdrops of grey 69 and lighter (1.93:1 over black, 21:1 over white); dark glass reaches 4.5:1 only over backdrops of grey 120 and darker (17.92:1 over black, 1.36:1 over white). The first tints (0.60 light, 0.70 dark) held AA over any backdrop, and drew the frosted, nearly opaque look that the maintainer rejected on 2026-12-08 ("its not looking like apple glass"). Apple's glass holds its legibility in three ways the HIG and WWDC25 name: small elements switch their symbols and text between dark and light by the content under them (HIG Color; the first probe's label drew white over a dark checker in the light theme, 4.9), the regular variant adjusts the luminosity of what is behind it and its tint and dynamic range shift with the content (HIG Materials; WWDC25 "Meet Liquid Glass"), and the scroll edge effect softens content under bars (HIG Scroll views). The mock-ups pick backdrops where the fixed colour holds (a light sky under light glass; white glyphs over dark images). In Framebind the adaptive content colour (17.9) and the edge effect (above) are new renderer work. Decision G12 (open) chooses how phase 6 holds legibility.

**What phase 1 tests.** Before phase 6 every glass surface drew its opaque `fallback` (5.3; since the glass pass of 2026-12-22 Metal draws the glass), so phase 1 tested text on what it draws: `OnSurface` and `OnSurfaceMuted` on each glass material's `fallback`, light and dark, with and without Increase Contrast, at least 4.5:1 (plan task 7), except the light `OnSurfaceMuted`, which is Apple's and is a recorded exception (decision L26 a). The test of text over the clear `tint` mixed over a black and a white backdrop is phase 6's, tied to G12: with G12 a it tests the adaptive content colour against both extremes; with b, c or d it tests what that option draws.

**Shapes.** The navigation layer floats with space around it (HIG Materials, Tab bars, Sidebars), and shapes nest concentrically: WWDC25 "Get to know the new design system" names three shape types, fixed (a constant radius), capsule (half the height) and concentric (the parent's radius less the padding), and the HIG's Toolbars page asks that a custom item's corner radius be concentric with the bar's. The HIG's Buttons page prefers circular or capsule buttons, capsules in a horizontal row and rounded rectangles in a vertical stack.

- **`Touch` (iPhone).** On phones, use a capsule with extra margin near the screen edge (WWDC25). The tab bar floats above content at the bottom of the screen, with a dedicated search tab at its trailing end and filled symbols (HIG Tab bars); the Done action stays separate and tinted, a blue checkmark on iOS (WWDC25); a sheet's Cancel sits at the leading edge and Done at the trailing edge, with a grabber on a resizable sheet (HIG Sheets); a sheet that interrupts the flow pairs glass with a dimming layer (WWDC25). The sizes are the mock-up's **estimates**, not in the HIG and not measured: top controls are glass circles of 44 dp for one action and capsules for a group (each item 40 dp wide), 16 dp from the screen's edges, with the title as plain text between them; the tab bar is a capsule 62 dp tall, inset 21 dp from the sides and 26 dp from the bottom, with the search tab a 62 dp circle beside it; the selected tab is a lozenge concentric with the bar (bar radius 31, inset 4, lozenge radius 27); a sheet floats 8 dp from the sides and the bottom with a radius concentric with the screen's corner (55 less 8, 47, on the mocked iPhone).
- **`Compact` (the Mac).** WWDC25 says sidebars are now inset and built with Liquid Glass so content flows behind them, glass controls "nest perfectly into the rounded corners of windows", and on iPad and Mac a control near the window's edge uses a concentric shape aligned with it; macOS's mini, small and medium controls stay rounded rectangles and large and extra-large controls are capsules. The HIG's Sidebars page asks for visually rich content extended beneath the sidebar (the background extension effect). **Measured** on macOS 27.3 (a unified-toolbar window): the window's corner radius is 16 pt; the toolbar's items are glass capsule groups about 35 pt tall, 8.5 pt from the window's top, each item about 37 pt wide, and the sidebar toggle is a 36 pt circle; the search field is a capsule of the same height; over white the toolbar glass is nearly invisible (luminance 248 to 253 of 255); the selected sidebar row is the accent fill with white text, inset 10 pt, radius 8 pt. The probe's default sidebar ran flush with the window's top, left and bottom edges, not inset; WWDC25 says inset, and the mock-up follows WWDC25 (a sidebar inset 8 dp with the concentric radius 16 less 8, 8), to verify against Apple's own apps. The probe's 40 pt sidebar rows and 15 pt labels follow this Mac's "Large" sidebar size setting (`NSTableViewDefaultSizeMode` 3), so they are not the default and are not used. Framebind draws no glass title bar of its own on the Mac (the title bar is the system's, 4.9).
- Glass surfaces have no outline: the shadow lifts them. "Remove background colors from custom toolbars and tab bars" (WWDC25): bars are glass only.

**Where glass is not used.** "Don't use Liquid Glass in the content layer" (HIG Materials): lists, rows, cards, text, fields and the page background stay solid; sliders and toggles in content take on glass only when a person activates them (HIG Materials). "Use Liquid Glass effects sparingly" (HIG Materials). A glass surface never sits on another glass surface ("always avoid glass on glass", WWDC25): the buttons inside a glass sheet are `Fill` circles and a prominent circle, not glass, and a menu over a glass bar is the bar's own content. Colour on glass is for emphasis only, such as the primary action and a selected tab item (HIG Color); over bright, colourful content bars keep the monochromatic look (HIG Tab bars, Toolbars, Buttons). Bigger surfaces read thicker: a panel and a sheet use `tint_panel` and `tint_sheet` with a larger blur.

### 8.8 Before iOS 26 and macOS 26

The gallery's floor is iOS 16. Native chrome follows the system: before 26 the system's bars draw the system's own earlier material, and Framebind does nothing for it. Framebind's own glass does not depend on the OS release (it is Framebind's renderer), so three choices remain for its own surfaces before 26 (decision G2, open):

- a. **Plain material** (recommended): the blurred, tinted backdrop with no lens and no rim light, which matches the earlier system bars around it. The host reports which one fits through a neutral `Env` value (`Env::material_style: MaterialStyle::{Lensed, Frosted}`, proposed; the Apple host sets `Frosted` below 26, every other host `Lensed`), which joins `LookInput` in phase 6a, so the Glass look reads it as it reads the other settings.
- b. Full Liquid Glass on every release: one look, but Framebind's surfaces then look newer than the system's bars beside them.
- c. Solid surfaces before 26: cheapest, and the earlier look loses its translucency.

The developer's own choice of the earlier look on 26 and later (the classic option, the maintainer's decision of 2026-12-08: the classic look as a Glass option on iOS and macOS 26) uses the same `Frosted` material and is designed in section 18.4 (decisions G13 and G14). That devices before 26 show the classic look by themselves is G2 a, recommended and open, not the maintainer's decision.

## 9. The own design: Soft (Android, Windows and Linux by default; any platform by choice)

### 9.1 What "better than Material" means here

Today's look borrows Material's tonal containers and pills without Material's system behind them. All three directions below drop tonal pills, use the platform's system font (on Android the face the Android host's system font list names; which face that is on the test phone, a Poco with HyperOS, is to verify on the device, and Roboto on stock Android is to verify too; Segoe UI Variable on Windows, the desktop's UI font on Linux), keep one accent, set a real type hierarchy with weights and tracking, and adapt density: the same tokens at `Touch` on phones and `Compact` in desktop windows, with hover and focus rings on pointer platforms.

### 9.2 Direction A: Calm (not taken)

Neutral surfaces, 1 dp borders instead of shadows, one blue accent kept for the main action, selection and focus, compact radii. Hierarchy comes from weight, size and spacing.

| Token | Light | Dark |
| --- | --- | --- |
| Background | 250, 250, 250 | 17, 17, 19 |
| Surface | 255, 255, 255 | 24, 24, 27 |
| SurfacePressed / Hover | 228, 228, 231 / 244, 244, 245 | 39, 39, 44 / 36, 36, 40 |
| OnSurface / OnSurfaceMuted | 24, 24, 27 / 103, 103, 112 | 237, 237, 240 / 161, 161, 170 |
| Primary / OnPrimary / PrimaryPressed | 37, 99, 235 / 255 / 29, 78, 216 | 96, 140, 255 / 10, 10, 20 / 129, 160, 255 |
| Outline (borders) / Separator | 228, 228, 231 / 236, 236, 239 | 46, 46, 52 / 38, 38, 42 |
| Danger / Focus | 220, 38, 38 / Primary at 0.35 | 248, 113, 113 / Primary at 0.4 |
| Fill (segmented track, off switch) / Scrim | 244, 244, 245 / 0, 0, 0 at 0.40 | 36, 36, 40 / 0, 0, 0 at 0.60 |

| Type (system font) | `Touch` | `Compact` |
| --- | --- | --- |
| Title | 24 / 1.2, 600, tracking -0.4 | 18, 600, -0.2 |
| Headline | 16, 600 | 13, 600 |
| Body | 15 / 1.45, 400 | 13, 400 |
| Label | 14, 500 | 13, 500 |
| Caption | 12, 400 | 11, 400 |

Radii: controls 8 (`Compact` 6), cards 12 (8), fields 8. Borders 1 dp; no elevation except overlays (menus, dialogs: one soft shadow). Buttons: primary filled accent; secondary `Surface` with a 1 dp `Outline` border; plain accent text; 44 dp tall in `Touch` (48 dp target), 28 in `Compact`. List rows: flat rows with inset separators, 56 dp two-line in `Touch`, 32 in `Compact`, `Hover` fill on pointer platforms. Segmented choice: a `Fill` track with the selected segment raised in `Surface`. Switch: a 44 x 26 track, accent when on, white knob. Text field: 1 dp border, focus ring 3 dp of `Focus`. Cards: `Surface`, 1 dp border, no shadow. Motion: 150 to 200 ms ease-out, no overshoot, press feedback by fill only.

- **Better than Material because:** it reads as precise and calm rather than playful; borders separate surfaces in both themes at no GPU cost; one accent keeps actions obvious; the same tokens scale cleanly to a dense desktop window. It is the cheapest of the three to draw (no blurred shadows on resting surfaces), which serves pillar 2.
- **Risks:** it can look generic if spacing and type are not exact; borders everywhere can look busy on dense screens (separators inside cards stay lighter than card borders to avoid that); it has less personality than B or C, so the accent and the type carry the brand.

### 9.3 Direction B: Soft (chosen; as first proposed, kept for comparison)

Warm neutral background, white cards lifted by soft layered shadows, larger radii, a teal accent, a slight scale on press.

| Token | Light | Dark |
| --- | --- | --- |
| Background / Surface | 245, 244, 241 / 255, 255, 255 | 20, 20, 22 / 32, 32, 36 |
| SurfacePressed / Hover / Fill | 238, 236, 232 (all three) | 44, 44, 50 (all three) |
| OnSurface / OnSurfaceMuted | 31, 30, 28 / 110, 106, 100 | 240, 238, 234 / 168, 164, 158 |
| Primary / OnPrimary / PrimaryPressed | 13, 148, 136 / 255 / 15, 118, 110 | 45, 212, 191 / 6, 40, 36 / 20, 184, 166 |
| Outline / Separator | none on cards (shadows instead) / 238, 236, 232 | 255, 255, 255 at 0.06 (a top highlight on cards) / 44, 44, 50 |
| Danger / Focus / Scrim | 214, 51, 43 / Primary at 0.35 / 0, 0, 0 at 0.32 | 248, 113, 113 / Primary at 0.4 / 0, 0, 0 at 0.60 |
| Card shadow | 0 1 2 at 0.05 and 0 6 18 at 0.07 (offset y, blur, alpha of a warm black) | 0 1 2 at 0.4 and 0 8 24 at 0.35 |

Type: title 26 / 700 / -0.3, headline 17 / 600, body 16, label 15, caption 12 (`Compact`: 19, 13, 13, 13, 11). Radii: cards 20 (14), controls and fields 14 (10). Buttons 48 dp (30 `Compact`): primary filled with a soft coloured shadow, secondary on `Fill` with no border, plain in the accent. List rows: rows inside a card with `Separator` lines, 60 dp two-line (34 `Compact`). Segmented choice: a `Fill` track, radius 14, the selected segment in `Surface` with a small shadow. Switch: a 52 x 32 track, `Primary` when on, a white knob with a shadow. Text field: `Fill` background, no border, radius 14, a 3 dp `Focus` ring. Cards: `Surface`, radius 20, the card shadow, no border (dark: the top highlight). Motion: springs with slight overshoot (damping about 0.85), press scale 0.97.

- **Better than Material because:** depth and generous radii feel tactile and friendly without tonal colour blocks.
- **Risks:** blurred shadows on every card cost GPU time and energy on every frame they are drawn (pillar 2; `raised_shadow_style` is the costly primitive); depth is weak in dark mode; large radii waste space in `Compact`; it sits close to Material 3's newer "expressive" style and to iOS, so it is the least distinct.

### 9.4 Direction C: Editorial (not taken)

High contrast: white and near-black, large tight titles, small spaced section labels, hairline rules, 4 dp corners, black (dark: white) main buttons, a red accent for selection and links only.

| Token | Light | Dark |
| --- | --- | --- |
| Background, Surface | 255, 255, 255 | 10, 10, 10 |
| SurfacePressed / Hover / Fill | 245, 245, 245 (all three) | 28, 28, 28 (all three) |
| OnSurface / OnSurfaceMuted | 10, 10, 10 / 95, 95, 95 | 245, 245, 245 / 160, 160, 160 |
| Primary ("ink": main buttons, the selected segment, an on switch) / OnPrimary / PrimaryPressed | 10, 10, 10 / 255 / 50, 50, 50 | 245, 245, 245 / 10, 10, 10 / 210, 210, 210 |
| Accent (links, the selected row's marker; a new role in this direction only) | 220, 38, 38 | 248, 113, 113 |
| Outline (rules, secondary button borders) / Separator | 10, 10, 10 / 229, 229, 229 | 245, 245, 245 / 40, 40, 40 |
| Danger / Focus / Scrim | 185, 28, 28 with an icon / the accent, a 2 dp solid ring / 0, 0, 0 at 0.40 | 252, 165, 165 with an icon / the accent / 0, 0, 0 at 0.70 |

Type: title 32 / 750 / -0.9, section label 11 / 650 / +1.2 upper case, body 16 / 1.5, label 14, caption 12 (`Compact`: 22, 10, 13, 13, 11). Radii 4 (3). Buttons 44 dp (28 `Compact`): primary in ink, secondary with a 1 dp `Outline` border and no fill, plain as underlined accent text. List rows: flat rows under a section rule, 1 dp separators, 56 dp (32 `Compact`); the selected row has a 3 dp accent bar at its leading edge. Segmented choice: a 1 dp `Outline` box with square corners, the selected segment filled in ink. Switch: a 1.5 dp outlined track, ink when on, the knob in `Background`. Text field: a 1.5 dp underline, no box. Cards are sections under a 1 dp rule, not boxes. Motion: 120 ms fades, no overshoot.

- **Better than Material because:** a strong, confident identity; content-first; very legible.
- **Risks:** it can feel cold; upper-case section labels do not exist in many scripts and need another treatment there; heavy black buttons dominate small screens; large titles cost density on phones; red as the accent collides with `Danger`.

### 9.5 Decision

The maintainer chose direction B on 2026-12-08: "Direction B: Soft, but need more improvement and refinement" (decision L2: B). A and C stay above as the options not taken. Section 9.6 is the refined Soft that the default look becomes in task 10 of the plan. B's first-proposal risks are answered there: the cost of shadows (9.6.4), weak depth in dark mode (9.6.5), radii that waste space in `Compact` (9.6.3), and the closeness to Material 3's expressive style and to iOS (9.6.11).

### 9.6 Soft, refined: the design language

Soft is neutral and precise: Tailwind's zinc scale for every surface, line and text colour; one indigo accent, used only for the main action, selection, focus and on states; 1 dp hairlines instead of card shadows, with one soft shadow only on raised surfaces; concentric, size-tied radii; a tight type hierarchy with slightly negative tracking on large sizes and tabular figures for numbers; and brief motion. The bar is the craft of apps such as Linear, Raycast, Vercel's Geist and Things. It differs from Material by having no tonal colour blocks, no elevation tint and one accent instead of a generated palette; it differs from Apple by its hairline cards instead of grouped inset lists, its indigo, its sunken segmented track and its window chrome with an inset content panel.

This section was redone on 2026-12-08 after the maintainer's review of the first refinement ("use Neutral (zinc) and soft not looking refined"): the warm stone ramp and the teal accent of that refinement are replaced, and decision S1 is decided (zinc). The HTML mock-up's second pass draws every value below: the Android phone (`Touch`) and a Windows or Linux window (`Compact`), light and dark, Home, List and every control in every state.

Each token below is marked by what draws it today: **ok** (the renderer and widgets draw it now), **core** (a small change in `framebind-core` or `framebind-widgets`), **text** (a `framebind-text` change), **render** (a renderer change in both backends and the CPU reference), **new widget** (a widget that does not exist, phase 3).

#### 9.6.1 Type

The platform's system font (on Android the system font list's face, to verify on the Poco with HyperOS (9.1); Segoe UI Variable on Windows, the desktop's UI font on Linux; SF when Soft runs on Apple). Weights 400, 500 and 600 only, which a variable system font draws through `wght` and a static family through its faces or emboldening (**ok**, `TextStyle::weight`; the faces each Android release ships are to verify). Titles are 600, not 700: the hierarchy comes from size and tracking, and 600 reads more precise.

| Role | `Touch`: size / line height, weight, tracking | `Compact` | Use |
| --- | --- | --- | --- |
| Display | 28 / 34, 600, -0.6 | 22 / 28, 600, -0.45 | a page's large title |
| Title | 20 / 26, 600, -0.3 | 15 / 20, 600, -0.2 | a top bar's title, a dialog's title |
| Headline | 16 / 22, 600, -0.15 | 13 / 18, 600, -0.08 | a card's title |
| Body | 16 / 24, 400, -0.1 | 13 / 20, 400, -0.04 | text, row titles (row titles at 500) |
| Label | 15 / 20, 500, -0.05 | 13 / 18, 500, -0.05 | buttons, tabs, segments, chips |
| Caption | 13 / 18, 400, 0, secondary text | 12 / 16, 400, 0, secondary text | row subtitles, hints, table headers |
| Section label | 13 / 18, 500, 0, secondary text, sentence case | 12 / 16, 500, 0 | a group's label above it; never upper case |
| Number | 32 / 36, 600, -0.8 (a counter) | 22 / 28, 600, -0.4 (a stat) | large figures; every number in a list, a table or a stat uses tabular figures |

- **Tabular figures** (`tnum`) for every number that sits in a column or changes in place (counts, times, sizes, stats). **text**: `TextStyle` has no OpenType features; a `features` field (a small fixed set, `tnum` first) joins `ShapeKey`. Until then numbers use the font's default figures.
- **Tracking.** **text**: `TextStyle` has no letter spacing; decision L13's `letter_spacing` is the field for fonts without a `trak` table (whether the Android face and Segoe UI Variable carry one is to verify). Until then every role draws at 0 tracking, which reads slightly loose on Display and Title.
- Units with numbers are smaller and secondary (`0.38` at Number, `ms` at Label in secondary text).

#### 9.6.2 Spacing

One rhythm on a 4 dp base: 4, 8, 12, 16, 20, 24, 32, 40, 48 (`space.1` to `space.12`). **ok** (`SPACE` gains steps).

| Where | `Touch` | `Compact` |
| --- | --- | --- |
| Page margin (cards and lists) | 16 | 28 inside the content panel |
| Text outside a card (the title, a section label) | 20 from the screen edge | 28 |
| Between a section label and the group above it | 24 | 16 |
| Between cards | 12 | 12 |
| Inside a card | 16 | 12 |
| A row's horizontal padding | 16 (20 for a full-width list) | 10 to 12 |
| A control's horizontal padding | 16 | 12 |
| Icon to label | 8 | 6 |
| A row's leading slot: icon tile; avatar | 32; 40 | 22 |
| Window: title bar; sidebar width; content panel inset; panel header | | 36; 236; 6 from the window's edges (0 at the sidebar side); 48 |

#### 9.6.3 Shape

Radii are consistent per kind and concentric: an inner radius is the outer less the inset (a segmented thumb inset 3 in a track of 12 is 9). **ok**: `Quad` has four circular radii.

| Element | `Touch` | `Compact` |
| --- | --- | --- |
| Checkbox | 6 | 4 |
| Badge | 6 | 6 |
| Button, field, segmented track, icon button | 12 | 8 |
| Segmented thumb (inset 3; `Compact` 2) | 9 | 6 |
| Icon tile | 9 | 6 |
| Menu (items 8 and 6, at inset 4) | 12 | 10 |
| Snackbar | 12 | 10 |
| Card, list, stat | 16 | 12 |
| Dialog | 20 | 14 |
| Sheet (top corners) | 24 | (a dialog on `Compact`) |
| Window; its content panel | | 12; 8 |
| Switch, radio, chip, avatar, nav pill | full | full |

The `Compact` radii are smaller than B's first 14 and 20, which answers its "large radii waste space" risk. **Continuous corners** (a superellipse, as Apple draws) are not possible today: the quad and shadow shaders compute a circular corner's distance. A smoother corner is **render** work in both backends and the CPU reference (decision S3); circular corners at these radii are the plan.

#### 9.6.4 Depth

Edges come from hairlines, not shadows. Cards and lists have a 1 dp line and no shadow; only surfaces that float over others get a shadow, and each has exactly one.

| Level | Used by | Light: line; shadow | Dark: surface; line; shadow |
| --- | --- | --- | --- |
| E0 flat | the page, rows on the page, the top bar, fields | none | `Page` (950); none; none |
| E1 card | cards, lists, stats, the content panel | 1 dp zinc 200; none | `Surface` (900); 1 dp zinc 800; none |
| Control lift | the secondary button, the segmented thumb, the selected sidebar row | 1 dp zinc 200 to 300; `dy` 1, blur 2, 9, 9, 11 at 0.06 | 1 dp zinc 700; `dy` 1, blur 2, black at 0.40 |
| E2 raised | menus, the snackbar, a floating action | 1 dp zinc 200; `dy` 6, blur 20, 9, 9, 11 at 0.10 | `Raised` (800); 1 dp zinc 700; `dy` 6, blur 20, black at 0.50 |
| E3 overlay | dialogs, sheets | 1 dp zinc 200; `dy` 20, blur 48, 9, 9, 11 at 0.20; scrim 9, 9, 11 at 0.40 | `Raised` (800); 1 dp zinc 700; `dy` 20, blur 48, black at 0.60; scrim black at 0.60 |

- Blur values are CSS blur radii, as the mock-up draws them; the Gaussian's sigma is half (E2: sigma 10, E3: sigma 24).
- **What draws it: ok.** Every level is one `Visual::shadow` (`dy`, blur, colour; no spread, no x offset) and a `Quad` border. No second shadow is needed (decision S4 a, decided, section 15.3).
- **Cost, B's own risk.** Cards draw no shadow at all, so a page of cards draws fewer shadow instances than today's look (`raised_shadow_style` on every card). Wide shadows sit only on the few E2 and E3 surfaces on screen at once. The check stays as plan task 10 states it: the gallery's Home scene cost against today's, and the List fling's `ui_avg_us` and GPU time on the phone (rule 17).

#### 9.6.5 Colour

**Neutrals: zinc** (decided: the maintainer, 2026-12-08, "use Neutral (zinc)"; decision S1). Zinc is a neutral grey with a faint blue lean; it reads precise rather than warm, and it carries a cool accent well.

| Step | 50 | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900 | 950 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Hex | #fafafa | #f4f4f5 | #e4e4e7 | #d4d4d8 | #a1a1aa | #71717a | #52525b | #3f3f46 | #27272a | #18181b | #09090b |
| sRGB | 250, 250, 250 | 244, 244, 245 | 228, 228, 231 | 212, 212, 216 | 161, 161, 170 | 113, 113, 122 | 82, 82, 91 | 63, 63, 70 | 39, 39, 42 | 24, 24, 27 | 9, 9, 11 |

**Accent: indigo** (decided: the maintainer, 2026-12-08; decision S2). Blue and violet are the options not taken; the mock-up's strip shows all three on a button, a switch, a checkbox, a radio, a focused field and accent text, light and dark.

| Option | Light fill; hover; pressed | Dark: button fill; on controls; accent text | White on the light fill | Dark accent text on 900 | Dark control on 900 |
| --- | --- | --- | --- | --- | --- |
| **Indigo (chosen)** | #4f46e5; #4338ca; #3730a3 | #4f46e5; #6366f1; #818cf8 | 6.29 | 5.94 | 3.97 |
| Blue | #2563eb; #1d4ed8; #1e40af | #2563eb; #3b82f6; #60a5fa | 5.17 | 6.97 | 4.82 |
| Violet | #7c3aed; #6d28d9; #5b21b6 | #7c3aed; #8b5cf6; #a78bfa | 5.70 | 6.51 | 4.18 |

Why indigo, the maintainer's choice: it sits between blue and violet, so it reads cool and calm on zinc; it stays clear of the Glass look's system blue (an app's two looks stay distinct), of Material's default purple and of the danger red; and it has the most contrast for white labels of the three.

| Role | Light | Dark | Note |
| --- | --- | --- | --- |
| Page | 50 | 950 | not pure black |
| Surface (cards, lists, the content panel) | white | 900 | dark lifts by lightness, not by an inverted ramp |
| Raised (menus, dialogs, sheets, the segmented thumb in dark) | white | 800 | |
| Window chrome, the desktop sidebar | 100 | 950 | |
| Fill (icon tile, hover, quiet pressed) | 100 | 800 | |
| Fill pressed | 200 | 700 | |
| Sunken track (segmented) | 100 | 950 | the track sits below the card; the thumb above it |
| Line (cards, lists, separators) | 200 | 800 (700 on raised surfaces) | decorative, no contrast need |
| Field border (text field, search field) | 500 | 500 | 3:1 for controls (decision S6 b, decided) |
| Field border on hover | 600 | 400 | one step stronger than rest in each theme |
| Button border (secondary button, chip) | 300 | 700 | a hairline (kept: the maintainer, 2026-12-08); S6 covers the field and the off track only, and the button's label marks it |
| Button border on hover | 400 | 600 | |
| Checkbox and radio border | 500 | 500 | 3:1 for controls |
| Switch track off | 500 | 500 | 3:1 for controls (decision S6 b, decided) |
| Switch track off on hover | 600 | 400 | |
| Text | 900 | 50 | |
| Secondary text (captions, subtitles, counts, times, units) | 500 | 400 | |
| Secondary text on the 100 fill or chrome (unselected segment labels; the desktop sidebar's labels, counts and headers) | 600 | 400 | 500 on 100 is 4.40:1 |
| Faint (placeholder, disabled text, chevrons) | 400 | 500 | not used for information |
| Icons | 700 | 300 | |
| Primary (button fill) | indigo 600, #4f46e5 | #4f46e5 | white label |
| Primary hover; pressed | #4338ca; #3730a3 | #5b54ea; #4338ca | |
| Accent on controls (on switch, checked box, selected radio) | #4f46e5 | indigo 500, #6366f1 | the dark button fill is 2.82:1 against 900, so dark controls use 500 |
| Accent text, focus ring | #4f46e5 text; ring indigo 500, #6366f1 | indigo 400, #818cf8 | |
| Accent tint (selected row, the nav pill, a quiet badge); strong tint (pressed, the field's focus halo) | accent at 0.08; at 0.14 | indigo 400 at 0.12; at 0.20 | |
| Chip, on | 900 fill, 50 label | 50 fill, 950 label | neutral, so the accent stays rare |
| Danger fill; hover; pressed | red 600 #dc2626; 700 #b91c1c; 800 #991b1b | the same | white label |
| Danger text | #dc2626 | red 400, #f87171 | with an icon, never colour alone |
| Success (a status dot) | green 700, #15803d | green 400, #4ade80 | |
| Snackbar: surface; text; action | 900; 50; indigo 300 #a5b4fc | 800 with a 700 line; 50; #818cf8 | |
| Scrim | 9, 9, 11 at 0.40 | 0, 0, 0 at 0.60 | |

**Contrast** (WCAG 2.x ratios, computed by script from these sRGB values; text needs 4.5:1, controls and focus 3:1):

| Pair | Light | Dark |
| --- | --- | --- |
| Text on Surface; on Page | 17.72; 16.97 | 16.97; 19.06 (14.27 on Raised) |
| Secondary text on Surface; on Page | 4.83; 4.63 | 6.91; 7.76 (5.81 on Raised) |
| Secondary text on the 100 fill or chrome (segments, sidebar) | 7.03 (600 on 100) | 7.76 (400 on 950) |
| Faint text on Surface (placeholders, disabled) | 2.56 | 3.67 |
| Accent text on Surface; on Page | 6.29; 6.02 | 5.94; 6.67 |
| Accent text on its tint | 5.58 | 5.00 |
| White on Primary; hover; pressed | 6.29; 7.90; 9.93 | 6.29; 5.38; 7.90 |
| Accent on controls against Surface | 6.29 | 3.97 |
| Focus ring against Surface | 4.47 | 5.94 |
| Danger text on Surface; white on Danger | 4.83; 4.83 | 6.40; 4.83 |
| Checkbox and radio border on Surface | 4.83 | 3.67 |
| Field border on Surface; on Page; on hover (on Surface) | 4.83; 4.63; 7.73 | 3.67; 4.12; 6.91 |
| Field border on Raised (a field in a dialog) | 4.83 (Raised is white) | 3.08 |
| Switch track off on Surface; on hover | 4.83; 7.73 | 3.67; 6.91 |
| The white knob on the off track; on hover | 4.83; 7.73 | 4.83; 2.56 |
| Button border on Surface (a hairline, no contrast need) | 1.48 | 1.70 |
| Snackbar text; action | 16.97; 8.89 | 14.27; 4.99 |
| Success dot on Surface | 5.02 | 10.17 |
| Disabled text on its fill | 2.33 | 3.08 (WCAG exempts inactive controls) |

**The field border and the off track at 3:1** (decision S6 b, decided: the maintainer, 2026-12-08, "raise the field border and the off switch's track to 3:1", WCAG 1.4.11). Both use zinc 500 in both themes. The option as first written said zinc 600 in dark; the script gives 600 only 2.29:1 on the dark `Surface` (900), so it does not meet the decision, and 500 does: 3.67:1 on 900, 4.12:1 on the dark `Page` (950) and 3.08:1 on `Raised` (800). Their hover steps stay one step stronger than rest in each theme (light 600, dark 400). One pair falls below 3:1: the white knob on the dark off track while hovered (2.56:1). It is a pointer state of a moment on `Compact`; at rest the knob reads 4.83:1 on the track, and the knob keeps its own shadow. The secondary button and the chip keep the 300 and 700 hairline (the "Button border" role): S6 named the field and the off track only.

**Dark is not inverted.** Surfaces get lighter as they rise (950, 900, 800), lines stay one step above their surface, shadows get deeper, the accent text and controls move to lighter indigos while button fills keep indigo 600 for their white labels, and the page is zinc 950, not black.

#### 9.6.6 Controls and their states

Every state is a token of the look; sizes in 9.6.9. "Hover" applies on pointer platforms only. The focus ring is 2 dp of the focus colour outside a 2 dp gap in the surface colour (two rings, so it reads on any background), drawn by core's focus-ring API (decision L24, plan task 4b); a field shows focus with its border in the focus colour and a 3 dp halo of the strong tint instead.

| Control | Rest | Hover | Pressed | Focus (after key input) | Disabled | What draws it |
| --- | --- | --- | --- | --- | --- | --- |
| Primary button | Primary fill, a 1 dp line in Primary pressed, white label | Primary hover | Primary pressed, scale 0.98 | the focus ring | Fill, faint label, no line | **ok** (`button` `Filled`); the ring's gap through `Visual::focus_ring_gap` (**core**, plan task 4b) |
| Secondary button | Surface (dark: Fill), 1 dp button border, the control lift shadow, Text label | Fill (dark: Fill pressed) | Fill pressed, scale 0.98, no shadow | ring | Fill, faint label | **ok** (`Tonal`) |
| Ghost button | no fill, Text label | Fill | Fill pressed, scale 0.98 | ring | faint label | **ok** (`Plain`) |
| Danger button | Danger fill, a 1 dp line in Danger pressed, white label | Danger hover | Danger pressed, scale 0.98 | ring | Fill, faint label | **core**: `ButtonVariant::Danger` (decision L25, decided; plan task 10) |
| Text field | Surface, 1 dp field border, a Lucide icon and placeholder in Faint | field border on hover | (none) | border in the focus colour, a 3 dp halo of the strong tint, the caret in accent text | Fill, Line border, faint text | **ok** for fill, border and radius; the halo is a shadow with spread (**render**), drawn as a second `Quad` (**core**) |
| Field error | border Danger, a 3 dp halo of Danger at 0.14, the message in Danger text below | the same | | the same, with the caret | | **ok** (`TextField::error`); the halo as above |
| Text field, read-only | the text field's rest look (Surface, 1 dp field border, the text in Text, not dimmed), no caret and no caret handle | the same | | border in the focus colour at 2 dp (the field's only focus indicator), no caret | | **ok** (`TextField::read_only`, 2026-12-10). **To confirm:** no design draws this state, so it is the plain field with the caret and the handle left out; the focus halo and a distinct fill (Fill, as the disabled field) are the options not taken |
| Segmented choice | sunken track with a 1 dp line; the selected segment a thumb (white; dark 800) with a 1 dp line and the control lift; labels in Text (selected) and secondary text on the fill (unselected) | an unselected segment gets Fill and Text | the thumb slides (spring) | ring around the segment | the whole control at 0.5 | **new widget** |
| Switch | track off (500, both themes), on the accent on controls; a white knob with a `dy` 1, blur 2 shadow | track one step stronger (600; dark 400; on: Primary hover) | the knob widens 4 dp | ring around the track | at 0.45 | **new widget** |
| Checkbox | 1.5 dp checkbox border, Surface; checked: accent on controls, a white Lucide `check` at stroke 3; mixed: a `minus` | border in Text, Fill | Fill pressed; checked: Primary pressed | ring | at 0.45 | **new widget** |
| Radio | 1.5 dp border circle; selected: accent on controls with a white centre | border in Text, Fill | Fill pressed | ring | at 0.45 | **new widget** |
| List row | E0, a 1 dp Line separator inset to the text | Fill | Fill pressed | a 2 dp inset ring in the focus colour | faint text | **ok** (`virtual_list`, `swipe_row`, `divider`); the inset ring is a `Quad` border |
| Selected row | the accent tint, a `check` in accent text (or a filled avatar) | the strong tint | the strong tint | inset ring | | **ok** |
| Tabs | labels in secondary text; the selected one in Text with a 2 dp Text underline (no accent) | Fill behind the label, Text | Fill pressed | ring | faint | **new widget** (tabs, phase 3) |
| Chip | Surface, 1 dp button border; on: the chip-on colours | Fill | Fill pressed | ring | faint | **new widget** |
| Card | Surface, E1, padding 16 (12) | when the card is a button: Fill | Fill pressed | ring | | **ok** (`card`) |
| Top bar | E0 on Page; Display or Title; icon buttons 40 dp visual in a 48 target, radius 12, icons in the Icons colour | icon button Fill | Fill pressed | ring | | **ok** (`top_bar`) |
| Bottom bar (tabs) | Surface, a 1 dp Line on top, 80 dp; Lucide icons 22 and Label at 12; the selected tab's icon in accent text inside a 56 x 30 accent-tint pill, its label in Text | Fill | pill pressed | ring | | **new widget** (tabs, phase 3) |
| Sidebar (`Compact`) | rows 30 dp, radius 7, labels, counts and headers at 500 in 600 (dark 400), icons in Faint; the selected row Surface with a 1 dp Line and the control lift (dark: Fill), label in Text, icon in accent text | Fill pressed at 0.55 | Fill pressed | ring | | **new widget** (`sidebar`, phase 1g, 10.7; plan task 5b) |
| Menu | E2 raised, padding 4, items 36 (28) with an icon and a shortcut in secondary text | the item gets Fill (dark: Fill pressed) | Fill pressed | ring | | **new widget** (a menu) |
| Dialog | E3, Title, Body in secondary text, padding 24 (20); actions right-aligned: secondary then primary or danger | | | ring on the buttons | | **ok** (`dialog`) |
| Sheet | E3, top radius 24, a 36 x 4 grabber in 300 | | | | | **new widget** (a sheet widget, phase 3) |
| Snackbar | the snackbar colours, E2, radius 12, Body, the action in Label | | | ring | | **ok** (`snackbar`) |
| Badge | radius 6, Fill with a 1 dp Line and secondary text; a status badge has a 6 dp dot in the status colour; the accent badge uses the accent tint and accent text | | | | | **ok** |
| Progress, spinner | a 4 dp track in Fill, the bar in the accent on controls, radius full | | | | | **ok** |

#### 9.6.7 Motion

All motion is short and settles without a visible bounce except where a spring carries a physical object (a knob, a sheet).

| Event | Motion | With reduced motion (`Env::reduce_motion`) |
| --- | --- | --- |
| Press | fill at once; scale to 0.98 over 90 ms, ease-out (0.2, 0, 0, 1) | fill only |
| Release | scale back with a spring, damping 0.9, about 180 ms | fill only |
| Hover | fill over 120 ms, ease-out | the same (a colour change) |
| Focus ring | shown at once, hidden over 120 ms | the same |
| Switch, segmented thumb | spring, damping 0.85, about 220 ms | 120 ms, no overshoot |
| Page push; pop | 300 ms; 250 ms: the new page slides in 24 dp and fades in, the old one dims (the navigator's dim) | a 150 ms crossfade |
| Sheet open; close | spring, damping 0.86, about 350 ms; 200 ms ease-in (0.3, 0, 1, 1) | 150 ms fade |
| Dialog open; close | scale 0.96 to 1 and fade, 200 ms; fade 150 ms | fade 150 ms |
| Snackbar | 16 dp rise and fade, 200 ms | fade |

**ok**: the core has tweens, springs and the navigator's transition; the press scale is a `Transform` through `BuildCx::bind_transform`. The only new piece is each widget reading these tokens from the look.

#### 9.6.8 Icons

Lucide, outline icons only, sized to the text beside them, in the Icons colour (accent text only for a selected item); the stroke is 1.75 so icons sit as lightly as the 500 and 600 weights beside them.

| Beside | `Touch` size, stroke | `Compact` size, stroke |
| --- | --- | --- |
| Display, Title, top bar, tabs | 22, 1.75 | 16, 1.75 |
| Headline, Body, Label, buttons, icon tiles | 18, 2 | 15, 2 (icon tiles 13) |
| Caption | 16, 2 | 13, 2 |

The sizes are **ok** (`icon` takes a size). The 1.75 stroke is **core**: the generated set is stroked 2 wide (`scripts/gen-icons.ts`); a stroke per size needs the generator to write a second set or the icon rasteriser to take a stroke width (decision S5). Until then every icon draws at stroke 2.

#### 9.6.9 Density: every control at `Touch` and `Compact`

`Compact` serves Windows and Linux windows (and a Mac window when an app chooses Soft there).

| Control | `Touch` (visual / target) | `Compact` (visual / target) |
| --- | --- | --- |
| Button | 44 / 48 | 32 / 32 |
| Icon button | 40 / 48 | 28 / 28 |
| Text field | 44 / 48 | 32 / 32 |
| Segmented choice | 42 track, 34 thumb / 48 | 30 track, 24 thumb / 32 |
| Switch | 44 x 26 / 48 | 32 x 18 / 24 |
| Checkbox, radio | 20 / 48 | 16 / 24 |
| Chip | 32 / 48 | 24 / 24 |
| List row, one line; two lines | 56; 68 | 32; 44 |
| Table row | | 36 |
| Top bar | 64 | 48 (the panel header, below the window's title bar of 36) |
| Tabs | a bottom bar of 80 | a sidebar 236 wide with rows of 30 |
| Snackbar | 48 | 40 |
| Dialog width | 320, at most the screen less 48 | 380 |
| Menu item | 36 | 28 |

Soft keeps 48 dp touch targets (decision L5 a: the floor is 44, Soft uses 48) and 24 dp in `Compact`.

#### 9.6.10 Glass inside Soft

None: every Soft material is solid (5.3). Its bars are E0, its menus and snackbars E2, its sheets and dialogs E3. So Soft never runs the glass pass, and an app that uses only Soft compiles none of it (5.4).

#### 9.6.11 Why people prefer it to Material

- **One accent, used sparingly**, against Material's generated tonal palette: actions are obvious and the screen is calm. Selected chips and tab underlines are neutral (zinc 900), so the accent marks only the main action, selection, focus and on states.
- **Edges from hairlines, depth only where something floats**: Material 3 lifts surfaces with a tinted elevation colour; Soft keeps surfaces neutral, draws a 1 dp line around cards, and saves shadows for menus, dialogs and sheets.
- **A precise type hierarchy**: 600 titles with negative tracking, muted secondary text and tabular figures, against Material's mostly regular-weight roles.
- **Neutral greys and a cool accent** read crafted and current, in the way Linear, Raycast, Geist and Things do, where Material's tinted surfaces and purple read default.
- **Brief motion**: no long emphasised curves; presses answer in 90 ms.
- The first proposal's risk, "close to Material 3 expressive and to iOS", is answered by the hairline cards, the sunken segmented track, the neutral selected states and the window with an inset content panel.

#### 9.6.12 What needs new work

| Item | Kind | Phase |
| --- | --- | --- |
| Theme roles for the states (hover and pressed per fill, disabled, the field and button borders, switch off, the accent on controls, the accent tints, the chip-on and snackbar colours) | widgets | 1a and 1f |
| The focus ring's width, offset and gap per element (decision L24) | core (`Visual`, the paint walk) | 1a (plan task 4b) |
| `ButtonVariant::Danger` with its fill, hover and pressed roles (decision L25); the field's focus border and halo | widgets (the halo as a second `Quad`) | 1f |
| Letter spacing and tabular figures in `TextStyle` | text | 2 |
| The sidebar (10.7) | new widget | 1g (plan task 5b) |
| Segmented choice, switch, checkbox, radio, chip, grouped list section and row, tabs (the bottom bar; on `Compact` the sidebar of 1g), menu, sheet | new widgets | 3 |
| Icon stroke per size | icons generator or rasteriser | 7 (optional) |
| Continuous corners | render, both backends and the CPU reference | 7 (optional) |

## 10. Native chrome (Apple only; D-IOS-17 step 1) and the own bars

### 10.1 The declaration

An app declares its chrome once, through `framebind-widgets`' `scaffold` (and a new `tabs` container): a title (and whether it is large), leading and trailing bar items (id, label, icon by name: an SF Symbol name and a Lucide icon, enabled), tabs (items, selected), commands for a menu bar (title, key equivalent), and later a sheet's detents. The scaffold then does one of two things, chosen by an `Env` value the host sets:

- **The host shows native chrome** (`Env::native_chrome`, proposed: a `Copy` struct of flags: bars, tabs, toolbar, sidebar, menu bar; all off at start): the scaffold publishes the declaration to a new core port and draws no bar of its own.
- **Otherwise** (Android, a future Windows or Linux host, or an Apple app that turns native chrome off, 10.6): the scaffold draws its own bars in the app's look, on the look's `Bar` material: glass in the Glass look, solid in Soft.

### 10.2 The port

Recommended (decision L7): a new port in `framebind-core` (guideline 24), shaped as the accessibility tree is: the core keeps the latest declaration, the host takes changes with `App::take_chrome_update() -> Option<ChromeUpdate>` after a frame, and reports a tap or a command with `App::chrome_action(ChromeActionId)`. Text in it is UI text, never secret; its `Debug` prints counts and lengths (rule 7). It adds no `PlatformRequest` variant, so Android's host does not change, and it does not touch `text_input/mod.rs`. Rejected: `PlatformRequest` variants (exhaustive: every host must handle them; a declaration that changes by parts fits a diff better than a queue of whole bars; the file is the text-input slice's).

### 10.3 iPhone

- **Navigation bar with large titles.** The shell wraps `HostView` in a `UINavigationController`-style container (one root view controller; the app's own navigator keeps the stack, and the shell shows its title, back item and bar items). Back goes to the app (`framebind_host_back`, the text-input slice). The large title collapses as content scrolls only when UIKit sees a scroll view: Framebind's scroll view is not one, so the shell gives the bar a hidden proxy `UIScrollView` whose offset follows the app's main scroll position (`setContentScrollView(_:for:)`, Mac Catalyst 15.0 and later by the compile check of 4.6; the iOS version is the same in UIKit's documentation, to verify). Whether the glass bar's scroll-edge effect and the collapse follow a proxy is **to verify**; it is the main risk of step 1.
- **Content under the bars.** For the glass to show content behind it, scroll views draw under the bars and pad their content by the inset, instead of the root padding the whole screen by the safe area (`Flex::safe_area`). The scroll view's option for that is the glass pass plan's task 5a (moved forward from phase 4 on 2026-12-17, the maintainer).
- **Tab bar.** A native `UITabBar` from the declared tabs; the selected tab goes to the app.
- **Sheets.** A native sheet presents a second view controller, which would need a second Framebind surface: deferred. Framebind's own sheets and dialogs in the app's look serve until then: in the Glass look on the `Sheet` and `Floating` glass materials (section 17).

### 10.4 Mac

- **Title and toolbar.** `UIWindowScene.title` from the declared title; `scene.titlebar?.toolbar` set to an `NSToolbar` whose items come from bar items (`NSToolbarItem(itemIdentifier:barButtonItem:)` with an SF Symbol image), `toolbarStyle = .unified`; never naming the `UITitlebar` class (4.6). The content then starts below 66 points (4.6) through `Env::safe_area`, which the text-input slice's task 1 feeds.
- **Sidebar.** Declared tabs become a native sidebar: `UISplitViewController(style: .doubleColumn)` with a sidebar list in the primary column and `HostView` in the secondary. The sidebar's material and selection are the system's. Until phase 4d, and wherever native chrome is off, the Mac shows the sidebar Framebind draws (10.7, phase 1g).
- **Menu bar.** Declared commands become `UIKeyCommand`s in the app delegate's `buildMenu(with:)`.
- **Right-click menus.** `UIContextMenuInteraction` for declared menus, later.

### 10.5 Android, Windows and Linux

There is no native chrome to borrow: the scaffold draws its own top bar (title, back, actions), bottom tabs on phones and a sidebar in `Compact` windows, in the app's look (decision L8 a, decided by the maintainer's direction 1, which turns away from the Material look). With Soft they are the bars of 9.6.6. With Glass they are Framebind's own glass bars: a floating capsule top bar and tab bar over content that scrolls under them, drawn by the glass pass (section 17), with the solid fallback where the pass is off (17.6). Android's predictive Back and edge insets keep working as today. Rejected: Material's bars on Android (the maintainer's direction is away from the Material look). The sidebar is built first, in phase 1g, as a widget an app places itself (10.7); the scaffold's declaration (10.1) uses it from phase 4a.

### 10.6 Native chrome by look on Apple

| Look on Apple | Bars, tabs, toolbar | Mac title bar and menu bar | What is possible |
| --- | --- | --- | --- |
| Glass (default) | native: on iOS 26 and macOS 26 the system draws them in real Liquid Glass over Framebind's content (4.9); before 26 in the system's earlier material | the system's | everything in 10.3 and 10.4 |
| Soft | Framebind's own Soft bars (the scaffold draws them; `Env::native_chrome` off for bars and tabs) | the system's: the window frame, traffic lights, title and menu bar are always the system's, and the Mac idiom draws the title over the content with no bar background (4.9) | native bars without glass: on 26 the system's bars draw Liquid Glass when an app is built with the 26 SDK (the probe's bar item did); an opt-out of the new design is not named in the SDK's headers; Apple's one documented opt-out, the `UIDesignRequiresCompatibility` key, is temporary and ignored when an app builds for 27 or later (4.9), so it gives a build with the 27 SDK nothing. So Soft on Apple uses its own bars (decision G9, open), as the classic Glass option does on 26 and later (18.4) |

**Which wins on the Mac: the look's `system_bars`.** The window's frame, traffic lights, title and menu bar belong to the window and stay the system's in every look. The toolbar follows the look: with `system_bars` false (Soft, and `GLASS_CLASSIC` on 26 and later, G14 a) the scaffold draws the declared bar items in its own top bar under the title bar and the host shows no `NSToolbar`, so a Soft app shows no glass; with `system_bars` true (Glass) the items go to the system's toolbar (4c), which draws them as glass capsules on 26 (4.9). The field is phase 4a's (G14); until then no look shows a native toolbar. This holds if G9 and G14 keep their recommended a; with G9 b the Soft toolbar is the system's.

### 10.7 The drawn sidebar (phase 1g; plan task 5b)

Decided by the maintainer on 2026-12-08 ("Drawn sidebar next", L29): the sidebar Framebind draws itself, for `Compact` windows on every platform, is phase 1. The native Mac sidebar (10.4) stays phase 4. The maintainer answered the eleven questions of plan open point 12 on 2026-12-09, and this section names the answer beside each choice: Q1 c, Q2 b, Q3 a, Q4 a, Q5 a, Q6 (L30 a, and a toggle that hides and shows the pane), Q7 a, Q8 a, Q9 b, Q10 b and Q11 a. Names marked "proposed" are settled in plan task 5b's first step.

**The widget.** `sidebar(title, selected, pane, button, content)` in `framebind-widgets`, a new file `sidebar.rs`: a pane of rows at the leading side and a content panel beside it.

- `title: impl Into<TextValue>`: the header above the rows. It is hidden from accessibility, since it is the list's name.
- `selected: Signal<usize>`: the index of the selected row; the app owns it. An index past the last row selects no row.
- `content: impl View + 'static`: what the panel shows. The app decides what it shows for `selected`; the sidebar does not build or drop pages.
- Rows. Decided (the maintainer, 2026-12-09): Q1 c, a per-row sub-builder: `sidebar(title, selected, content).row("Home", |r| r.icon(HOME))`. `Sidebar::row(label, f)` calls `f` once, at the call, with a new `SidebarRow`, the row builder, and keeps what it returns. `SidebarRow` has no public constructor and one option, `icon(IconData)`, with the name and argument type of `EmptyState::icon`. A row with no icon passes `|r| r`. The shape keeps rules 79 to 82: `row` is a noun named for what it adds; a row is a list item, not a button, and takes no callback, since opening goes through `selected` and `on_open`; the closure runs at the call, so it is no callback and takes no `on_`. No exception to rule 82 and no D-API-23.
- `Sidebar::on_open(f: impl FnMut(usize) + 'static)` runs with a row's index after the row is opened and `selected` is written, also when the row was already the selected one.
- `pane: SidebarPane` and `button: impl Into<TextValue>`, arguments of `sidebar` after `selected` (Q6; the form decided 2026-12-17 with the narrow window below): the handle holds what the person wants (the app's signal, so the choice lasts while the app runs; nothing keeps it across launches), whether the window has the room, and whether the pane lies over the content. `button` names the button in the pane's header, which closes a pane that lies over the content. The sidebar binds Control-Command-S on its root to `SidebarPane::toggle`.
- `sidebar_button(label, pane: SidebarPane) -> IconButton`: an icon button with the app's own name for it, with Lucide's `panel-left` icon (a new asset: the maintainer's yes first, rule 3), whose tap calls `SidebarPane::toggle`. Its pressed state for accessibility (`Semantics::toggled`, through a new `IconButton::toggled` option, proposed) is true while the pane shows. The app places it in its page's top bar.

It is not `tabs`. The gallery's pages are a list with a detail beside it, as SwiftUI's `NavigationSplitView` shows them, not tabs: Home and nine pages, where the HIG's tab bar holds five. A `tabs` widget now fixes the `Touch` half of its API before phase 3 designs it. Phase 3d's `tabs` uses this widget for its `Compact` form and adds the bottom bar for `Touch`. Phase 4a's declaration (10.1) carries the sidebar's rows, so a native sidebar (4d) replaces the drawn one. The HIG's split view with a draggable divider is a different component and stays in phase 8 (L18).

**When it shows.** The rule `sidebar_fits` is true while `Env::density` is `Compact` and the width is at least `MIN_WIDTH_WITH_SIDEBAR_DP`, 640 dp (Q3 a, decided 2026-12-09: the pane's 236 and a content panel of about 400, checked against the twin's `NavigationSplitView` and the Catalyst window in plan task 9). Both inputs are needed:

- Density alone cannot collapse a narrow window.
- Width alone shows a sidebar on a phone in landscape at `Touch` (the Poco: 2756 px / 3.25 = 848 dp), which phase 1 does not change.

No platform name decides it (rule 23). Where the width comes from: decided (the maintainer, 2026-12-09), Q2 b, a window size in `Env`, `Env::window_size` (the window part of R-CORE-26), written by `App::set_viewport`, which every host calls already. Plan task 5b's part 0 builds it. `sidebar_fits(cx) -> Memo<bool>` takes no element. The first build reads 0, since `App::new` builds the root before any host call, so Home is built twice at a `Compact` start. There is no extra layout round, no dependence on the 3 layout rounds of the first frame (`effects_capped`) and no feedback from a box's width into its own form. Its cost is a core part (S) in the core lane after plan task 4: `view/mod.rs` (`Env`), `app/host_settings.rs` (`set_viewport`), `app/env_and_root.rs`, a core test, the public-API list, the reference, a row in `docs/host-contract.md` §9 (no host changes), and R-CORE-26's row in `docs/roadmap.md` (its window part built). Not taken: a, the root box's layout frame (`BuildCx::frame_signal`), which needs a layout round and must settle within the first frame's 3 rounds.

**A narrow window hides the pane and keeps the page** (decided 2026-12-17; it replaces an app's own narrow form with a tab bar). The widget does it by the width alone, so every app has it, and `sidebar_fits` is for what else depends on the room. The content is the same elements at every width: typed text, the focus, the scroll position, pushed pages and an open dialog stay, and one frame follows the resize. The button and the key then show the pane over the content, as Apple's own apps do: in its material, at the look's overlay level, with the content neither moved nor laid out again. The focus is in the pane while it lies there, and a row, a click outside, Back (Escape), the key and the button in its header close it and give the focus back. A window that gets its room back shows the pane beside the content if the person had it there.

**Tokens.** All come from the look through `ThemeSource`.

- **Sizes.** A `SidebarStyle` struct (`#[non_exhaustive]`, `const fn new` with 7 arguments, rule 96) holds the pane width, the row height, the row radius, the row inset, the pane inset, the content inset and the content radius. `Controls` gains a `sidebar` field and `Controls::with_sidebar`, a copy with one field changed (rule 80), because `Controls::new` already takes 7 arguments. `Controls::new` sets `DEFAULT_SIDEBAR_STYLE` (236, 30, 7, 8, 0, 6, 8: Soft's `Compact` sizes), so `TOUCH_CONTROLS` carries it.
- **Colours.** Decided (the maintainer, 2026-12-09): Q8 a, five roles, with `OnChrome` the fifth: `Chrome`, the window chrome and the pane's solid fill; `OnChrome`, row labels; `OnChromeMuted`, headers and counts; `SidebarSelected`, the selected row's fill; `OnSidebarSelected`, its label. Not taken: b, four roles with row labels in `OnSurface`, which would draw Soft's sidebar labels in zinc 900, not 9.6.6's zinc 600.
  
  Each new role is a `Colors` field set in `LIGHT` and `DARK` to a named constant defined outside the two tables, as plan task 2 named its five roles, so the count of `Rgba(` literals in `LIGHT` and `DARK`, which the Compose and platform-views twins' theme tests count, does not change. Its value is the default look's equivalent at plan task 5b's HEAD: today's (`background`, `on_surface`, `on_surface_muted`, `surface_pressed`, `on_surface`) before plan task 10b, Soft's once task 10b has made Soft the default look.
- **Material.** `Materials` gains the field `sidebar: Material` for `MaterialRole::Sidebar`. `Materials::new` keeps its 4 arguments and sets `sidebar` to `Solid(Chrome)`; `Materials::with_sidebar(Material)` is a copy with that field changed (rule 80). The docs of `Materials::SOLID` and its `Default` change from "every role `Surface`" to "every role `Surface` but `Sidebar`, which is `Chrome`".
- **One source for the pane.** The pane draws the `Sidebar` material only. `Chrome` is the colour that a solid sidebar material names. In the Glass look, `Chrome` is the glass's opaque fallback colour (Q7 a), so the strip behind the Mac title bar matches the pane. Text on the pane is tested on what the pane draws: `Chrome` when the material is solid, the fallback when it is glass.

| Token | Default look (until plan task 10b makes Soft the default) | Soft (9.6) | Glass, `Compact` |
| --- | --- | --- | --- |
| Pane | `Solid(Chrome)`, with `Chrome` today's `Background` | `Solid(Chrome)`: zinc 100, dark 950 | `Glass` with `tint_panel` and a blur of 22 (8.7), drawn as glass by Metal (the glass pass, 2026-12-22) and as its opaque fallback by the other renderers. Q7 a (decided 2026-12-09) took the measured Mac grey, 238, 238, 239 and 37, 38, 40, the system sidebar's colour over a plain window; since 2026-12-17 the light one is 231, 231, 232, `tint_panel` over the page, so that the pane stands out from 236. `Chrome` is the same |
| Pane width; row height; row radius | 236; 30; 7 (`DEFAULT_SIDEBAR_STYLE`) | 236; 30; 7 (9.6.2, 9.6.6) | 236 until plan task 9 measures the twin; 28 (8.3's `Compact` list row); 8 (measured) |
| Row inset; pane inset | 8 (the mock-up page's reading, to verify); 0 | the same | 10 (measured); 8 (WWDC25: inset sidebars; to verify against Apple's own apps) |
| Content panel | inset 6 from the window's edges, 0 at the sidebar side, radius 8, at the level `card` draws (plan task 7b); with the pane hidden, inset 6 at both sides | the same, at E1: a 1 dp line and no shadow (9.6.4) | no inset and no radius: the content fills the window beside the pane, or the whole window with the pane hidden. Its level and fill are open (plan task 5b, open decision 1 of its review answers): Glass's `Compact` `Surface` is white on a `Background` of 236, so a panel at a card's white would hide Home's white groups |
| Labels; headers and counts | `Label` in `OnChrome`, today's `OnSurface`; `Caption` in `OnChromeMuted`, today's `OnSurfaceMuted` | `Label` (500) in `OnChrome`; `OnChromeMuted`; both zinc 600, dark 400 (9.6.5) | `Label` (Body 13) in `OnChrome` (`label`); `Caption` in `OnChromeMuted`, Apple's exact `secondaryLabel` (Q11 a, decided 2026-12-09: L26 a extended to it; light about 3.8:1 on the pane, a recorded exception by name; dark about 5.6:1) |
| Selected row | `SidebarSelected`, today's `SurfacePressed`; `OnSidebarSelected`, today's `OnSurface` | `Surface` with a 1 dp line and the control lift (dark: `Fill`), the label in Text (9.6.6) | Q10 b (decided 2026-12-09): Apple's exact blue, `Primary`'s 0, 136, 255 (dark 0, 145, 255), with a white label: 3.52:1 (dark 3.23:1), a recorded exception to AA named in plan task 7's tests |
| Hover; pressed | today's `SurfacePressed` for both, as for the selected row | `Fill pressed` at 0.55; `Fill pressed` (9.6.6) | `Hover`; `SurfacePressed` |

- **Hover, press and selection.** A hovered row that is not selected shows the hover fill; a pressed row shows the pressed fill; the selected row keeps its own fill under hover and press. In the default look before plan task 10b all three are today's `SurfacePressed`, so a pressed row looks selected until it opens. Soft and Glass tell them apart.
- **Levels and radii** (plan task 7b's levels). The pane is flat (E0): its material's fill, no line, no shadow. The content panel draws a card's level, with the sidebar's own `content_radius` in place of the theme's card radius. Rows are flat, with the sidebar's `row_radius`. Soft's selected row adds a 1 dp line and the control lift (9.6.4); task 7b's levels are E0 to E3, and whether phase 1g draws the lift's shadow is open (plan task 5b, open decision 2). A row's drawn height is its hit height: rows sit edge to edge, so plan task 7c's hit outset does not apply to them.
- **Icons.** On the selected row an icon takes its label's role, `OnSidebarSelected`. Soft's Faint icons and accent icon on the selected row (9.6.6), and Glass's accent icons (HIG Sidebars), need icon roles that no plan task adds (plan task 5b, open decision 3 of its review answers). Decided 2026-12-17: one role, `SidebarIcon`, for a row that is not selected: the accent in Glass, the label's colour in Soft. The gallery's rows have icons.
- **Values.** Plan task 5b gives the sidebar's Soft values (`SOFT`, and the default look once Soft is the default): plan task 10b was moved forward on 2026-12-09 and does not wait for task 5b, and the sidebar's Soft values come with task 5b. Plan task 7 (the Glass look) runs before plan task 5b, in the maintainer's order of 2026-12-08 (3, 6c, 7, 5, 5b), so task 5b itself gives the Glass values: it edits `framebind-look-glass/src/tokens.rs` once task 7 has made it.

**Behaviour.**

- **Pointer.** A hovered row shows the look's hover fill through plan task 5's 120 ms fill (Q4 a, decided 2026-12-09: plan task 5b starts after task 5). A hover never opens a row. A click or tap opens a row.
- **Keyboard.** Return and Space open the focused row.
  - Decided (the maintainer, 2026-12-09): Q5 a. The arrow keys move the focus only, and the content does not follow them. Not taken: b, the content following the focus at once, so every arrow press builds a page.
  - Decided (the maintainer, 2026-12-09): L30 a. A core focus group makes the sidebar one Tab stop, entered at the selected row and left in one step, and keeps the arrow keys inside it, stopping at its ends.
- **Hiding the sidebar.** Decided (the maintainer, 2026-12-09, Q6: "an option to hide the sidebar"). The sidebar button in the page's top bar, and Control-Command-S, hide or show the pane, as Mac apps do. The choice is remembered while the app runs (the app owns `shown`). While hidden, the pane is not drawn, its rows leave the accessibility tree and the focus order, and the content panel takes the full width. The pane shows and hides at once, with no slide. Proposed: it stays built while hidden, so a toggle builds nothing; core has no switch for a built element to leave paint, the accessibility tree and the focus order today (`show_when` disposes its child), so plan task 5b's first step checks how, and otherwise the pane is built again on each show. The button is labelled "Sidebar", and its pressed state is true while the pane shows.
  - The key path is new work. Today no key with a modifier reaches an app outside a field: core's `route_key` returns `Unhandled` for it, and Apple's key table passes Command with Control on to UIKit. So core gains a shortcut binding (`BuildCx::on_shortcut`, proposed) on a neutral key with no platform name (rule 23), and Apple's key table gains one row that gives Control-Command-S as that key (plan task 5b's parts 0 and 3).
  - The twin's half is `NavigationSplitView`'s column visibility (plan task 9).
- **Rule 17's Android half.** Decided (the maintainer, 2026-12-09): Q9 b, wait. There is no rule 17 exception, so the sidebar is not done until an Android comparison exists: an Android host that sets `Compact` (a large screen or a desktop window) and a Compose twin of the sidebar. It is work with no plan task (plan open point 14).
- **Focus ring.** A focused row draws the look's ring (`Controls`' ring tokens, plan task 5). Inside the pane's clip the outset ring does not fit, so core's inset path draws it inside the row.
- **Accessibility.** The pane is a `Role::List` named by the title, with `Semantics::set_size` the row count; the visible title is hidden, so it is read once. Each row is a `Role::ListItem` named by its label, with `Semantics::position` its place and `Semantics::selected` true on one row; the icon is hidden. No new role is needed, so R-CORE-24's tab roles stay with phase 3. The content's own title is its heading: `text` in the `Title` and `Headline` styles is a `Role::Heading` (`text.rs`), and the gallery's page titles are `Headline`.
- **Text.** A row is at least the style's row height and the look's `min_target`, and grows with its label at a larger font scale or bold text, through its bindings (contract rule 5). Its drawn height is its hit height.
- **Rule 11.**
  - At rest the sidebar asks for no frame.
  - A pointer move inside one row costs 0 heap operations.
  - Entering a row starts plan task 5's 120 ms hover fill, whose steps write signals (the animation step returns its writes in a `Vec`). The whole fill costs exactly what task 5's button hover-enter costs over its own fill, measured in the same app as the control. Once it settles: 0, and no frame wanted.
  - Each row reads a `memo` of `selected == index`, so opening a row reruns two rows' bindings, not every row's. Its count is pinned at the exact number measured, with its parts written in the plan's Execution note. The frame after it costs 0.
  - A toggle of the pane, by the button or the shortcut, costs a counted number of heap operations, pinned at the exact number measured. The frame after it costs 0, and at rest nothing happens.

**Window chrome.** The pane and the content panel sit inside the app's safe area. On the Mac the safe area's top is the title bar (the text-input slice's task 1). The app paints the box behind it in the pane's fill, so the strip under the title bar reads as window chrome. The title bar is the system's on the Mac; 9.6.2's 36 dp title bar is for a Windows or Linux host, which does not exist. The content's header is the app's own top bar: 9.6.9's 48 dp panel header is the top bar's `Compact` size, set with Soft's sizes (plan task 10) or phase 4a's scaffold, not by the sidebar.

**The gallery** uses it in a wide `Compact` window (section 11).

## 11. The gallery

- **Look parameter and switch.** `framebind-gallery` takes the looks from its platform crate through `gallery_with_looks(start, glass)` (5.5): Glass first on Apple, Soft first on Android. The Lab page gains a "Look" choice (Glass, Soft) that calls `set_look`, so a developer sees both looks on any device without a rebuild; the choice is not kept across launches.
- **The frame line.** It leaves every page and moves to the Lab page, which already shows the frame report's numbers (decision L12 a, decided). Scene S1 is the whole gallery (`scene_set/mod.rs`: `SceneId::List` builds `crate::gallery()`), footer included, so this move changes S1's 42 lines of `screenshots/reference/scene-set.txt` (12 image, 6 cost and 24 modelled lines, all `aarch64-apple-darwin`): plan task 6a re-records them and runs the Metal bound check. On the Mac the line shows the UI time only, and the Lab page's report numbers (render time, GPU time, scene cost) stay empty until the Metal backend makes a `FrameReport` (section 3; plan task 6d) and the app's config turns the report on. The Mac gallery turns it on (`framebind-gallery-apple`). The twins' footers (`benchmarks/android-compose` `Footer.kt`, `benchmarks/apple-swiftui`) go in the same change, so rule 17's comparisons stay like for like; the next recorded comparison notes that earlier results were measured with the footer.
- **Home's structure.** Phase 1 keeps Home's cards; Glass draws them as grouped inset groups, Soft as E1 cards. Phase 3 turns Pages into list rows with chevrons and Theme into a segmented control, for both looks (section 13).
- **Mac window.** With the safe area (text-input task 1) and `Compact` density, the Home content starts below the title bar at Mac sizes; the drawn sidebar comes with phase 1g (below), and the native toolbar and sidebar with phase 4.
- **The sidebar (phase 1g, plan task 5b).** Changed on 2026-12-17: the gallery has the sidebar in every `Compact` window and the tab form in every other, and a resize changes no form (10.7, "A narrow window hides the pane and keeps the page"). So the parts below on a narrow `Compact` window, on resizing and on what a form change loses no longer hold. As first designed: the form follows the sidebar rule of 10.7. On `Touch`, and in a `Compact` window narrower than `MIN_WIDTH_WITH_SIDEBAR_DP`, the gallery is what it is today: Home with its Pages card, each page pushed over it (the narrow form). In a wider `Compact` window it is the wide form: Home's page list becomes the sidebar ("Gallery": Home, then the nine pages, Lab last), and the selected page shows in the content panel beside it. The parts below follow the maintainer's answers to plan open point 12 (2026-12-09).
  - **State.** `Gallery` gains three values: `selected: Signal<usize>`, the selection the sidebar takes (0 for Home, then a page's place in `Page::ALL` plus 1); `wide: Memo<bool>`, the rule, made once; and `sidebar_shown: Signal<bool>`, true at start, which the sidebar's `shown` takes (Q6). All three are made where the gallery is built (`gallery_starting`, beside `count`), so they outlive each build of the shell, and the toggle's choice lasts while the app runs.
  - **Building.** The root's `bind_children` reads only `lab.shown()`, as today, and the `returning` flag goes: it means "this binding ran before", not "a lab frame was shown". Its shell branch is a box whose own `bind_children` reads `wide`. So a form change builds the other form only, and never rebuilds a lab frame on the surface (which would restart its run and its steps).
  - **The narrow form.** Home is the root, and when `selected` (read untracked) is not Home, the selected page is pushed over it during the root's build, as today's return to Lab is. `Page::open` pushes and writes `selected`. An effect writes Home when `nav.can_pop()` changes from true to false: not on its first run, and not when the navigator goes with its form.
  - **The wide form.** The panel holds one navigator per selection: opening a row builds a new navigator whose root is that page, and the old navigator goes with everything pushed on it. So one navigator, and one back handler, is alive at a time (nested navigators are not supported). Home's Pages card writes `selected` in the wide form and does not push. Opening the selected row again pops what is pushed above it.
  - **Back buttons and Back.** A page's top bar shows Back when its navigator can pop at the page's build: the wide form's root page has none, and every pushed page has one, at `Touch` too (to verify that a push writes `can_pop` before the pushed page builds; if not, the wide form passes a flag to the root page). A page pushed from inside a page (the Lab page's S1 frame pushes the List page) goes on the panel's navigator; its Back button, system Back and the text-input slice's trackpad Back pop it. At the root, `App::can_go_back` is false and a back is the platform's: the sidebar keeps no history.
  - **The Lab page.** A lab frame is opened from the Lab page, so `selected` is Lab already. Its frames fill the whole surface, sidebar included, as they replace the shell today, and Back from a frame shows the Lab page: in the wide form as the selected page, in the narrow form pushed over Home, as today. The `gallery_on_*` starts, which take the start look from plan task 7b on, set `selected` to Lab, so Back from their first frame opens the Lab page, as today. A `Compact` start, and a resize across the width, never open Lab by themselves.
  - **Deep links.** `open=` starts a lab frame on Android, which is `Touch`: nothing changes.
  - **The scene set.** It runs at `Touch` on the phone configurations, so S1 builds the narrow form and its 42 lines do not change.
  - **Resizing.** Narrowing builds the narrow form with the selected page pushed over Home; widening shows the selected page. A resize on a lab frame keeps the frame running.
  - **Limits.** A form change loses the pages pushed above the selected one, page state kept outside `Gallery`'s signals (a scroll offset, a field's text), and the keyboard focus. In the wide form, Home's Pages card swaps the content, and the focus on its button goes with it. At a `Compact` start Home is built twice (10.7: the first build reads a window size of 0); the first frame shows the wide form.

## 12. Rule 17: the native twin and the measures

- **The visual reference.** The SwiftUI twin (`benchmarks/apple-swiftui`) today copies the gallery's tokens (`Theme.swift`, checked by `ThemeTests.swift` against `theme.rs`). For the Glass look it switches to native SwiftUI styles (`.buttonStyle(.borderedProminent)`, `.bordered`, `.borderless`, an inset-grouped `List` or `Form`, `Toggle`, a segmented `Picker`), so it shows what Apple draws on this OS release. Decided by the maintainer on 2026-12-09: the twin uses system glass only, the glass the system draws by itself on its bars, sidebar and controls. It uses no `.glass` or `.glassProminent` button style and no `glassEffect` capsule, because Apple's guidelines keep glass for the navigation layer. Screenshots of the twin and the gallery, side by side, light and dark, Mac idiom (and iPhone when a device is there), are the check of section 8's "to verify" shapes and sizes. `ThemeTests.swift` then checks the twin's Android-parity tokens no more; it is reduced to the list model and the `--open` parsing, or compares against the look package's tokens (plan task 9).
- **What is measured** (release against release, `scripts/compare-apple.sh` from slice B task 16): memory (`phys_footprint`), frame time on the List page's scroll (`frames=` lines), CPU time at rest (`ps -o time=` over 20 s, no frame at rest), and the Home frame's scene cost for today's look against the Glass look (glass surfaces drawn as their solid fallback until phase 6). The scene cost comes from a gallery test, not from the app (the Metal backend's report prices the kept scene the same way, section 3), and the app's own report is off for these runs: Apple comparisons need the report off; the Apple host gains a switch (an environment variable through `apply_lab_property`) in the first comparison task, text-input task 14 or look task 9, whichever runs first. The report costs each frame a `Scene::cost_routed` walk, a lock and two message sends. The measure: Home built in a `TestApp` with each look at `Compact`, its scene's instance counts and `Scene::cost` at the Mac window's pixel size. The Glass look draws no shadows on its groups and no pills; plan task 9 checks that its scene cost is at or below today's, and a measure that reads behind is an open defect (rule 17). The twin's system glass (its sidebar, title bar and controls on 26 and later) may be drawn partly in the render server (4.9), outside the twin's process: the twin's own numbers leave that work out, while the gallery's hold all of its own (it draws no glass in phase 1).
- **Energy on the Mac, phase 1.** No direct measure without `sudo powermetrics` (not used). Two stand-ins, both without `sudo`: CPU time, and the energy-impact column of `top` (`top -l N -s 1 -stats pid,command,power`, a unitless number of the system's own model; the first sample of a run reads 0 for every process, so a run takes at least two samples and drops the first). Phase 1 draws no glass, so the GPU's share is today's renderer's and these stand-ins are honest for phase 1. For the glass pass (17.7) they are not enough: the Metal GPU time joins them there.
- **Soft** is measured on Android against the Compose twin in its own task (section 14), as every other Android change: settled PSS, GPU memory, `ui_avg_us` on List flings, the scene cost of Home (9.6.4), and the energy probes where the maintainer wants them.
- **The glass pass** has twins of its own on both platforms (section 17.7): on Apple a SwiftUI page with `glassEffect` (iOS 26; it exists on Catalyst, 4.9), on Android a Compose page whose bar blurs the content behind it with `RenderEffect` (Android 12 and later). Its measures are GPU time per frame, memory, and energy (Android: the GPU rails of the lab-energy probes; the Mac: CPU time, `top`'s energy impact and the Metal GPU time, with the limits of 17.7).
- **The drawn sidebar** (10.7) is compared on the Mac in plan task 9, the first task after a host sets `Compact` (task 8). The twin's `Root` shows a `NavigationSplitView` in the Mac idiom: its sidebar lists the gallery's ten rows, and a row whose page the twin lacks shows a page with its title only, so the two sidebars are like for like. `--open list` (and `fields`, `text`) selects that row. Its measures are those of `compare-apple.sh` with the sidebar shown: memory, CPU at rest over 20 s, `top`'s energy impact, and the wide Home's scene cost from a `TestApp` at `Compact`. Android has no `Compact` host, so the sidebar shows on no Android device and has no Compose twin; a host test at `Compact` (heap counts, frames at rest, scene cost) runs on any machine. Rule 17's Android half: decided (the maintainer, 2026-12-09), Q9 b, wait. There is no rule 17 exception, so the sidebar is not done until an Android comparison exists: an Android host that sets `Compact` and a Compose twin of the sidebar (plan open point 14).

## 13. Mock-ups

### 13.1 iPhone, Home

```
 Before (today)                         After (phases 1 to 4: Glass look, native bar)
+----------------------------------+   +----------------------------------+
| 9:41                       ... # |   | 9:41                       ... # |
| Widget gallery                   |   | Gallery              (native bar)|
| Scrolling, gestures, motion, ... |   |                                  |
| +------------------------------+ |   | COUNTER (footnote, muted)        |
| | Pages      each has a Back   | |   | +------------------------------+ |
| | (List) (Gestures) (Motion)   | |   | | Count                      3 | |
| | (Text) (Fields) (Plugins)    | |   | |------------------------------| |
| | (Drawing) (Widgets) (Lab)    | |   | | [ +1 ]  Reset                | |
| +------------------------------+ |   | +------------------------------+ |
| +------------------------------+ |   | Buttons                          |
| | Counter   a signal, no rebuild | |   | +------------------------------+ |
| | 3                (+1) (Reset)| |   | | [Prominent] [Bordered] Plain | |
| +------------------------------+ |   | +------------------------------+ |
| +------------------------------+ |   | Appearance                       |
| | Buttons          tapped: ... | |   | +------------------------------+ |
| | (Filled) (Tonal)  Text       | |   | | [System | Light | Dark ]     | |
| +------------------------------+ |   | | Reduce motion          (o==) | |
| | Theme   system light, ...    | |   | +------------------------------+ |
| | (Follow system)(Light)(Dark) | |   | Pages                            |
| +------------------------------+ |   | +------------------------------+ |
| ui 0.41 ms . render 0.62 ms ...  |   | | List                       > | |
+----------------------------------+   | | Gestures                   > | |
 ( ) = 48 dp lavender pill              +----------------------------------+
                                         [ ] = capsule button, | = 0.5 pt separator
```

After phase 1 alone, the right side keeps today's cards and content title, drawn with the Glass look's tokens: grouped background, white groups with radius 26 (8.3's iPhone group radius, to verify) and no shadow, 17-point type, prominent, bordered and plain buttons; the segmented control, the switch and the chevron rows come with phase 3 and the native bar with phase 4.

### 13.2 Mac window, Home

```
 Before (today: phone scale under the traffic lights)
+------------------------------------------------------------------+
| o o o Widget gallery                                              |
| Scrolling, gestures, motion, text, fields, plugins and drawing    |
| +--------------------------------------------------------------+ |
| | Pages                                     each has a Back    | |
| | (  List  ) ( Gestures ) ( Motion ) (  Text  ) ( Fields ) ... | |
| +--------------------------------------------------------------+ |
| | Counter                                                      | |
| | 3                                           ( +1 ) ( Reset ) | |
| ...                                                               |
| ui 0.41 ms . render 0.62 ms . gpu 1.10 ms                         |
+------------------------------------------------------------------+

 After (phases 1 to 4: Compact density, toolbar; the sidebar drawn in 1g, native in 4d)
+------------------------------------------------------------------+
| o o o              Home                                  [+] [^]  |  <- native toolbar, 66 pt
|-------------------+----------------------------------------------|
| Gallery           |  Counter                                     |
| > Home            |  +----------------------------------------+  |
|   List            |  | Count                3  [Reset] [ +1 ] |  |  <- 24 pt push buttons,
|   Gestures        |  +----------------------------------------+  |     focus ring on +1
|   Motion  (hover) |  Buttons                                     |
|   Text            |  +----------------------------------------+  |
|   Fields          |  | [Prominent] [Bordered]  Plain          |  |
|   Plugins         |  +----------------------------------------+  |
|   Drawing         |  Appearance                                  |
|   Widgets         |  +----------------------------------------+  |
|   Lab             |  | Theme             [System|Light|Dark]  |  |
| (1g drawn, 4d)    |  | Reduce motion                   (o-)   |  |  <- mini switch (L33)
+-------------------+----------------------------------------------+
  13-point body, 28-point rows, no frame line. From phase 1g the sidebar is the one
  Framebind draws (10.7); from phase 4d the system's, where native chrome is on.
  The picture leaves out Home's Pages card: in phase 1g Home keeps it, and in the
  wide form its buttons select a sidebar row (11). Whether Home drops the card
  beside a sidebar is part of phase 3's Home design.
```

### 13.3 Android, Home, direction A (as first proposed; Soft, refined, is in the HTML page)

```
+----------------------------------+
| Gallery                      (*) |   own top bar, 24 / 600 title
| Counter                          |
| +------------------------------+ |
| | 3            [Reset] [ +1 ]  | |   8 dp corners, 1 dp borders, 44 dp buttons
| +------------------------------+ |
| Appearance                       |
| +------------------------------+ |
| | [System|Light|Dark]          | |
| | Reduce motion          (o==) | |
| | | Search pages             | | |
| +------------------------------+ |
| Pages                            |
| | List                       > | |
+----------------------------------+
```

## 14. Phases and sizes

Sizes as in the slice plans: S (a day or less of agent work), M (a task with tests and docs), L (several files across crates), XL (a slice of its own). Native chrome comes before Framebind's own glass: the real glass where users see it most (bars, tabs, toolbars) first, then the glass on Framebind's own surfaces.

| Phase | What | Size | Depends on |
| --- | --- | --- | --- |
| 1a | Look and density plumbing: `Density`, `Env::density`, `Env::reduce_transparency`, `Env::increase_contrast`, and the focus ring's width, offset and gap per element (L24, plan task 4b, S) in core; `Look` (with `Look::with_accent` and the adjust function, L23), `LookInput`, `set_look`, `ThemeSource`, `Controls`, `Materials`, the new roles and `TypeStyle::weight` in widgets; every widget reads through `ThemeSource`; the default look keeps today's colours and sizes | L | the M2.5 K slice's widget files committed (plan, "Order and parallel work") |
| 1b | Pointer behaviour: hover and cursor in core; hover states and focus-ring tokens in widgets; `TestApp` hover helper | M | 1a |
| 1c | Gallery: the frame line to the Lab page, with S1's goldens re-recorded (twins follow); the look parameter; the Lab page's Glass and Soft switch | S | the frame line: none; the look parameter: 1a |
| 1d | The Glass look package `framebind-look-glass`: Apple's tokens for `Touch` and `Compact`, the variant mapping, the glass materials (drawn as their solid fallback until phase 6); both gallery crates depend on it, the Apple one installs it | M | 1a, 1b, 1c's look parameter |
| 1e | The Apple host: density from the idiom, hover and cursor exports, the page colour from the look, Reduce Transparency, Increase Contrast and Low Power Mode into `Env`, through new `HostCore` methods in `framebind-host` that Android can reuse | L | 1b, 1d; one slot in the text-input slice's export queue |
| 1f | Soft as the default look: 9.6's tokens; `ButtonVariant::Danger` (L25), the field's focus border and halo, and the focus ring's gap (through 1a's core API); the twins' token copies; the scene-set goldens re-recorded; Android measured (9.6.4) | L | 1a, 1b (and 1e, or its `HostView` colour edit; plan task 10) |
| 1g | The drawn sidebar (10.7, decision L29; its shape decided by the answers to plan open point 12, 2026-12-09): `sidebar` with per-row sub-builders, the sidebar rule and the hide and show toggle (`SidebarPane`, `sidebar_button`) in widgets, its tokens (`SidebarStyle` in `Controls`, six colour roles, the `Sidebar` material) with the default look's values, Soft's values (plan task 10b does not wait for task 5b) and the Glass values; the gallery's sidebar form in every `Compact` window (decided 2026-12-17); in core, the focus group (L30 a), a window size in `Env` (Q2 b) and a shortcut binding; one row in Apple's key table for Control-Command-S | M (S more for the core part, S for the key row) | 1a and 1b (Q4 a: after plan task 5); after 1c and 1d, in the maintainer's order of 2026-12-08 (plan tasks 3, 6c, 7, 5, 5b); the core part after plan task 4; the Mac sees it once 1e sets `Compact`; its Android half has no task (plan open point 14) (plan task 5b) |
| 2 | Text: `opsz` by size and SF's `trak` (2a, M); `letter_spacing` and tabular figures in `TextStyle` (2b, M) | L | text-input tasks 11 and 12 |
| 3 | New controls for both looks (section 18.2 maps each to its HIG page; each widget's home, `framebind-widgets` or a package, follows D-SCOPE-17 and the roadmap items 18.5 names): 3a switch, checkbox, radio (M); 3b segmented control, which is also the search scope bar (M); 3c grouped list section and row (title, value, chevron, swipe actions) (M); 3d tabs with a bottom bar, and the sidebar of 1g as their `Compact` form (M; the sidebar half moved to 1g on 2026-12-08, L29); 3e a sheet widget with detents, a grabber and swipe to dismiss (L); 3f stepper, slider (M); 3g chip (S) and menu, with pull-down and pop-up buttons, submenus and the small and medium layouts (M); 3h context menu with a preview and a lift, on long press and secondary click (M, after 3g); 3i search field with clear and cancel, and its button-to-field form (M); 3j popover and action sheet; the dialog's text field and Escape (M, after 3e); 3k pull-to-refresh on the scroll view (M); 3l wheel picker with a haptic tick (L, after 3m); 3m haptics port (M: a core pull, the Apple and Android hosts; decision L19); 3n disclosure group, page control, linear gauge, rating indicator (S each); 3o the navigator's transition and back gesture as look tokens (S); 3p a button's loading state and destructive role (S). Home and Fields use them; the text field's look after the text-input slice | XL | 1a to 1d, 1f; R-CORE-24's roles for 3a, 3b, 3d, 3g |
| 4 | Native chrome on Apple (the Glass look's real Liquid Glass): 4a the declaration port and the scaffold (own bars elsewhere, in Soft or in Glass's solid fallback until 6d; the look's `system_bars` choice, G14); 4b iPhone navigation bar and tab bar with the proxy scroll view and the large title's collapse, plus the tab bar's minimize behaviour and the search tab (S each); 4c Mac title and toolbar, with its search field; 4d Mac sidebar; 4e menu bar commands | XL (4a L, 4b L and 2 S, 4c M, 4d M, 4e S) | 1a; the text-input slice's Back and safe area |
| 5 | Overlay scroll indicators; native context menus on Apple (the Mac's secondary click); tooltips on the Mac (HIG Buttons) | M | 1b |
| 6 | Framebind's glass (section 17): 6a the `Glass` instance, the shared plan (layers, backdrop redraw, bounds, damage growth), the CPU reference, the automatic fallbacks (an inactive Mac window among them, 17.6), `Env::material_style`, with `MetalBackend::frame_report` (render time, scene cost and GPU time, 17.7) already in place from phase 1's plan task 6d, so the pass is measured on Apple from its first frame (L); 6b the Metal part (L); 6c the Vulkan part, with partial redraw and the depth layouts (L); 6d widgets on glass materials (a switch's knob and a slider's thumb on glass while held, HIG Materials) and Framebind's own glass bars and tabs for Android, Windows and Linux (M), with the large title's collapse, the tab bar's minimize and search in the bar (M more); 6e the twins (SwiftUI `glassEffect`, Compose `RenderEffect`), the calibration of 8.7's tokens and the measures (M); 6f the classic option `GLASS_CLASSIC`: its pre-26 shape tokens and its own frosted bars on 26 and later (M, 18.4) | XL | 1d, 3, 4a; 6b and 6c run in parallel after 6a; 6f after 6a and 4a |
| 7 | Optional refinements: continuous corners (render, M); icon stroke per size (S) | M | the maintainer's call (S3, S5) |
| 8 | Mac-only and desktop components (18.2): table with sortable and resizable columns, outline view, column view, split view with a draggable divider, tab view, path control, combo box, token field, color well, level indicator; panels and image wells wait for a second window and for images (R-CORE-12) | XL | decision L18; R-DESK-5's desktop parity map |

**What waits for the text-input slice:** the text field's look (caret, selection handles, edit menu; R8 and the system edit menu decision); the safe area under the Mac title bar and the toolbar (its task 1); system Back for the native navigation bar (its task 2); `opsz`, `trak`, letter spacing and features (after its tasks 11 and 12, which edit `framebind-text`'s `fallback/` and `font/`); every Apple host export of phase 1e and phase 4 (its export queue edits `ffi/`, `codes.rs`, `host.rs`, the header, `HostSession.swift`, `HostSceneDelegate.swift`, `HostView.swift` and `framebind-host/src/host/mod.rs` one task at a time).

## 15. Decisions for the maintainer

### 15.1 Looks, selection and the platform defaults

| # | Decision | Options | Recommendation | Cost |
| --- | --- | --- | --- | --- |
| L1 | **Update D-IOS-17** (the text below) | a. Glass (Liquid Glass) is the Apple look in the order native chrome, Apple tokens, Framebind's glass; Soft is the default elsewhere; both looks on every platform. b. Keep D-IOS-17 as written. | **Decided (the maintainer, 2026-12-08): a**, with the update text below as proposed | Two looks to keep in step: every new widget has a shape for both (`Controls` and material choices) |
| L2 | **Own design direction** | A Calm; B Soft; C Editorial | **Decided: B**, refined as 9.6 (the maintainer, 2026-12-08) | 9.6's tokens replace today's default in phase 1f: goldens re-recorded, the twins' token copies follow, an Android measure |
| L3 | **Where the two looks live** | a. Soft in `framebind-widgets` as the default; Glass in a package `framebind-look-glass` that turns the pass's feature on. b. Two packages, today's look kept as the default. c. Both in `framebind-widgets`. | **Decided (the maintainer, 2026-12-08): a** (5.4) | One new workspace crate (no outside dependency); guideline 22 gains "a look package uses core and widgets"; R-OFF-16 moves from tier 3 to now and is renamed; the first draft's `framebind-look-apple` is dropped |
| L4 | **How an app picks** | a. Each platform crate passes a `Look` (none is Soft); the same look from every crate is one look for all; `set_look` switches at run time. b. The host sets a look value. c. `cfg` in the app's shared crate. | **Decided (the maintainer, 2026-12-08): a**, and `set_look(look)` takes no `BuildCx`, so a handler can call it (5.3) | Each app's platform crates carry one look line; templates and the app guide show Glass on Apple and Soft elsewhere |
| L5 | **Touch targets per density** (contract rule 4, `AGENTS.md` rule 13) | a. A `Controls` minimum with floors: `Touch` 44 dp (Soft 48), `Compact` 24 dp. b. 48 dp everywhere. c. 44 dp everywhere. | **Decided (the maintainer, 2026-12-08): a** (section 7) | A contract change; tests read the token; Mac controls of 20 points get a 24 dp hit area |
| L6 | **Density, display-setting and pointer names** | `Density::{Touch, Compact}`, `Env::density`, `App::set_density`; `Env::reduce_transparency`, `App::set_reduce_transparency`, `Env::increase_contrast`, `App::set_increase_contrast`; `App::hover`, `App::hover_end`, `BuildCx::on_hover_change`; `Cursor`, `BuildCx::set_cursor`, `App::cursor` (a pull, no `PlatformRequest`); later phases: `Env::window_active`, `App::set_window_active` (17.6, phase 6a), and the haptics port of L19 (`Haptic`, `App::take_haptic`, phase 3m); the focus ring (L24): `Visual::focus_ring_width`, `Visual::focus_ring_offset`, `Visual::focus_ring_gap` and their `Visual` builders, `FOCUS_RING_WIDTH_DP`, `FOCUS_RING_OFFSET_DP`, `MAX_FOCUS_RING_DP` | **Decided (the maintainer, 2026-12-08): as listed**, with the focus-ring names of L24. The `HostCore` methods (plan task 8), the adjust function's name (L23) and the mouse-button names (section 6, phase 5) are not part of it and stay proposals | Public names in core (rule 12 lists); `framebind-test` gains a hover helper |
| L7 | **Chrome API shape** | a. A new core port of declarations with `take_chrome_update` and `chrome_action`, used through `scaffold`, enabled by `Env::native_chrome`. b. `PlatformRequest` variants. | a: Android's host does not change | A new port and its tests; a declaration type with a hand-written `Debug` |
| L8 | **Bars where there is no native chrome** | a. Framebind's own bars in the app's look (Soft, or Glass through the pass). b. Material's bars on Android. | **Decided (the maintainer, 2026-12-08): a**, by direction 1 ("android to window + linux we going better design": away from the Material look) | The scaffold's own bars are built for both looks |
| L9 | **Icons** | a. Lucide in content everywhere; SF Symbols only in native chrome, drawn by UIKit. b. SF Symbols in content too, through a host-drawn image. c. Lucide everywhere, chrome included. | a, and read the SF Symbols licence before b | b needs a host image path into the atlas; c makes the native bars look foreign |
| L10 | **Android's look until 1f** | a. Android keeps today's look until phase 1f. b. Change it in phase 1a. | **Decided (the maintainer, 2026-12-08): a** | Android keeps the look the maintainer dislikes for one more task |
| L11 | **Accent and system colours on Apple** | a. Fixed values in the package now; a host-fed `Env::accent` (the Mac user's accent, Android's dynamic colour) later. b. Host-fed now. | **Decided (the maintainer, 2026-12-08): a** | The Mac ignores the user's accent until the host lane adds it |
| L12 | **The frame line** | a. Only on the Lab page, in every build; twins drop their footers. b. Only in debug builds. c. Keep it. | **Decided (the maintainer, 2026-12-08): a** (section 11) | Twin edits; earlier comparison results were measured with the footer |
| L13 | **SF tracking and optical size; letter spacing** | a. `framebind-text` applies `opsz` and a font's `trak` by size, and `TextStyle` gains `letter_spacing` for fonts without `trak` (Soft's tracking). b. A tracking value per `TypeStyle` only. | a | A `framebind-text` change after the text-input font tasks |
| L14 | **Button variant names** | a. Keep `Filled`, `Tonal`, `Plain` and map them per look. b. Rename to `Prominent`, `Bordered`, `Plain` (a breaking change with a `CHANGELOG.md` entry). | **Decided (the maintainer, 2026-12-08): a** | "Tonal" stays a Material word in the API |
| L15 | **Decision ids** | Record L1 as an update of D-IOS-17, the others as D-LOOK-01 onward, the glass items as D-GLASS-01 onward | as listed | Two new id prefixes in `decisions.md` |
| L16 | **The defaults per platform** | a. Glass on iPhone and the Mac, Soft on Android, Windows and Linux (the templates' wiring). b. Soft everywhere, Glass opt-in. c. Glass everywhere. | **Decided (the maintainer, 2026-12-08): a** (direction 4; 5.5) | Android and desktop templates carry no glass code by default; the gallery carries both for its switch |
| L17 | **White on the Glass look's accent** | a. Apple's `systemBlue` as measured (white on it 3.52:1 light, 3.23:1 dark), recorded as an exception to AA for button labels. b. A darker blue for filled buttons only (0, 113, 227: 4.70:1), Apple's blue elsewhere. | **Decided (the maintainer, 2026-12-08): b**: `PrimaryFill` 0, 113, 227 for filled buttons, Apple's blue elsewhere (8.1) | A token beside `Primary` (`PrimaryFill`); a visible step from the system's own prominent buttons |
| L18 | **Mac-only components** (18.2: table columns, outline view, column view, split view, tab view, path control, combo box, token field, color well, level indicator, panels, image wells) | a. Phase 8, after R-DESK-5's desktop parity map, each one when an app asks for it. b. In phase 3 with the rest. c. None: a Mac app on Framebind uses the iPhone set at `Compact` density. | a: phase 3 is XL already, and these serve desktop apps that the parity map ranks | Until phase 8 a Mac app has no sortable table, outline or token field; panels and image wells also wait for a second window and for images (R-CORE-12) |
| L19 | **The haptics port** (HIG Playing haptics: switches, sliders and pickers play haptics on iPhone) | a. A pull in core, as `App::cursor`: `App::take_haptic() -> Option<Haptic>` (`Haptic` `#[non_exhaustive]`: selection, light, medium and heavy impact, success, warning, error), the latest one kept per frame (replace, guideline 36); widgets ask through `BuildCx`; the Apple shell plays it with UIKit's feedback generators, Android's host with its view's `performHapticFeedback` (Java only, so in the Kotlin host, guideline 25). b. A `PlatformRequest` variant. c. The R-OFF-10 haptics package (a plugin). | a: core widgets need it and cannot depend on a plugin; R-OFF-10 then wraps the same port for app code; b makes every host change (`PlatformRequest` is exhaustive) and edits the text-input slice's file | A core port with its bound and tests, and a change in both hosts (phase 3m, M) |
| L20 | **Pickers** (HIG Pickers: wheels, compact and inline date pickers) | a. Framebind's own wheel picker in both looks (3l); the date and time pickers stay R-OFF-6, a package after the locale (R-CORE-26). b. On Apple, a native `UIDatePicker` the host shows above the Metal layer (it holds no Framebind content, so no second surface), own pickers elsewhere. | a: one widget on every platform and in both looks; b stays open for the date picker on Apple as a later chrome item | a: the wheel's curve drawn as rows scaled and faded by their distance from the centre (`Transform` is a uniform scale; no perspective), a haptic tick per row; b: a host export per picker kind and a second accessibility tree |
| L21 | **Context menus on iPhone** (HIG Context menus: a preview that emerges from the content, the screen dimmed behind it) | a. Framebind's own menu with a preview and a lift (3h) on long press; the Mac's secondary click uses `UIContextMenuInteraction` (phase 5). b. `UIContextMenuInteraction` on iPhone too, with a preview image of Framebind's content. | a: b needs a copy of a region of the frame, which a `framebufferOnly` layer does not give (17.2), so a host-drawn snapshot path | a: the preview's animation and dim are Framebind's, and differ from the system's in detail (checked against the twin) |
| L22 | **Interactive back on iPhone** | a. The navigator follows the text-input slice's left-edge pan with the Glass look's tokens: the top screen follows the finger across the whole width, the screen below starts shifted and dimmed and settles as it is uncovered (3o). b. A native `UINavigationController` with one view controller per page. | a: b needs a Framebind surface per page (10.3) | a: the transition's tokens join `Controls`; whether iOS 26 also starts a back swipe from inside the content, not only the edge, is not in the HIG pages read and is to verify on a device |
| L23 | **Look customisation** (5.3) | a. A look function that receives the base look's theme, plus `Look::with_accent`. b. `Look::new` only: an app that wants another accent writes a whole look. | **Decided (the maintainer, 2026-12-08): a**. `Look::with_accent` is decided; `Accent`'s shape and the adjust function's name (`Look::with_adjust`) are proposed | `LookInput` gains `accent`; each look derives its accent roles from it; both stay `Copy` and allocate nothing |
| L24 | **The core focus-ring API** (6) | a. Per element: `Visual::focus_ring_width`, `focus_ring_offset` (dp, defaults 2 and 2, bounded by `MAX_FOCUS_RING_DP` 8) and `focus_ring_gap: Option<Rgba>`. b. Keep the private constants: every look draws today's ring. | **Decided (the maintainer, 2026-12-08): a**, with the names in L6 | A core task before the widgets' ring tokens (plan task 4b, S): `style/mod.rs` and `paint.rs`; additive (`Visual` is `#[non_exhaustive]`) |
| L25 | **A danger button** (9.6.6, 8.4) | a. `ButtonVariant::Danger`, with its fill, hover and pressed roles in every look. b. A role option on `button`. c. None. | **Decided (the maintainer, 2026-12-08): a**. Not breaking: `ButtonVariant` is `#[non_exhaustive]` | New roles and a variant (plan task 10); the Glass look's red is L27 |
| L26 | **Secondary text in the Glass look** (8.1) | a. Apple's `secondaryLabel` as measured, recorded as an AA exception (light: 3.30:1 to 3.95:1 on `Surface`, `Background` and the glass fallback). b. A darker secondary text in light only (the Mac's black at 0.56, the iPhone's 60, 60, 67 at 0.75: 4.73:1 to 4.94:1), Apple's values in dark (5.06:1 and up). | b: AA holds for every text pair, as L17 b chose for the filled button, and the step from Apple's grey is small; the twin's screenshots show it | **Decided (the maintainer, 2026-12-08): a**. Apple's exact secondary text; each light pair below 4.5:1 is named in plan task 7's tests with its measured ratio |
| L27 | **White on the Glass look's danger fill** (8.1) | a. Apple's `systemRed` as measured (white on it 3.57:1 light, 3.43:1 dark), recorded as an exception for danger labels. b. A darker red for the danger fill only, picked by contrast (at least 4.5:1) and checked against the twin; `Danger` text stays Apple's red. | b, as L17 b for the filled button | **Decided (the maintainer, 2026-12-08): a**. Apple's `systemRed`; white on it is named in plan task 10's test with its measured ratio |
| L28 | **Accent text in the Glass look** (8.1) | a. Apple's `systemBlue` as text, recorded as an AA exception (light 2.98:1 to 3.52:1; the Mac's dark `Surface` 3.96:1). b. A role for accent text (proposed: `PrimaryText`), darker in light and lighter on the Mac's dark `Surface`, picked by contrast at 4.5:1 on `Surface`, `Background` and `Fill`, checked against the twin; `Primary` stays Apple's blue for fills, rings and symbols. | b, as L17 b and L26 b: AA for every text pair | **Decided (the maintainer, 2026-12-08): a**. Apple's blue as text, no `PrimaryText` role; each pair below 4.5:1 is named in plan task 7's tests with its measured ratio |
| L29 | **The drawn sidebar** (10.7, phase 1g) | Its shape and the rest are eleven questions, Q1 to Q11, in plan open point 12: how rows are added (Q1), where the width comes from (Q2), the width (Q3), the order (Q4), the arrow keys (Q5), the Tab stop (Q6, which is L30), the Glass pane's colour (Q7), the colour roles (Q8), rule 17's Android half (Q9), the Glass selected-row fill (Q10), and L26 a extended to the sidebar (Q11). The shape weighed against `tabs`: a. `sidebar(title, selected, content)` and the sidebar rule; phase 3d's `tabs` uses it on `Compact`. b. `tabs` now, its sidebar form only, its bottom bar in phase 3. | **Decided (the maintainer, 2026-12-08: "Drawn sidebar next")**: the sidebar Framebind draws itself, for `Compact` windows on every platform, is phase 1 (1g, plan task 5b); the native Mac sidebar (`UISplitViewController`, 10.4) stays phase 4. a against `tabs` (the gallery's pages are a list with a detail, not tabs: Home and nine pages, where the HIG's tab bar holds five; b fixes the `Touch` half of an API before phase 3 designs it). **Decided (the maintainer, 2026-12-09)**, the eleven questions: Q1 c, a per-row sub-builder (`.row("Home", |r| r.icon(HOME))`, row builder `SidebarRow`; no rule 82 exception, no D-API-23); Q2 b, `Env::window_size`; Q3 a, 640 dp; Q4 a, after plan task 5; Q5 a, the arrows move the focus and Return, Space or a click opens; Q6, L30 a and a hide and show toggle (a sidebar button in the page's top bar and Control-Command-S, remembered while the app runs); Q7 a, the measured Mac grey; Q8 a, five roles with `OnChrome`; Q9 b, wait: no rule 17 exception, so the sidebar is not done until an Android comparison exists (plan open point 14); Q10 b, Apple's exact blue with white, 3.52:1, a recorded exception; Q11 a, Apple's exact `secondaryLabel`, each pair below 4.5:1 a recorded exception | Five colour roles, `SidebarStyle`, the `Sidebar` material and the widget's names (rule 12 lists), with `SidebarRow`, `Sidebar::shown`, `sidebar_button` and `IconButton::toggled`; a core shortcut binding and one Apple key-table row; the gallery's second form and its tests; the Mac shows it only once plan task 8 sets `Compact`; the twin's `NavigationSplitView`, with its column visibility, joins plan task 9; plan task 7 runs before task 5b (the maintainer's order, 2026-12-08), so task 5b gives the Glass values; the Android half (an Android host that sets `Compact`, a Compose twin) has no task |
| L30 | **The sidebar as one Tab stop** (10.7; plan open point 12, Q6) | a. A core focus group, `BuildCx::set_focus_group(e, on)` (proposed): Tab and Shift+Tab pass a group in one step and enter it at its member with `Semantics::selected` true, or at its first (last) member; the arrow keys stay inside the group and stop at its ends; Enter and a screen reader's order do not change. b. No core change: Tab walks every row, then the content; Down on the last row enters the content, Up on the first leaves the pane, and Left and Right move as Up and Down do (today's `route_key`). | a: the Mac's own sidebars are one Tab stop, and phase 3's segmented control, tabs and radio groups need the same. **Decided (the maintainer, 2026-12-09): a**, with a toggle that hides and shows the sidebar (plan open point 12, Q6) | a: a core part (S) in the core lane after plan task 4 (`view/mod.rs`, `element/mod.rs`, the focus order, `app/mod.rs` by added lines; public names, rule 12); b: up to ten Tab presses to leave the gallery's sidebar of ten rows, and arrows that leave the pane at its ends |
| L31 | **Tonal buttons and the pairs below AA that Apple's colours make** (8.1, 8.4) | a. Match Apple: a Tonal button draws on the lighter `Fill` grey, as Apple's bordered button does; Apple's red and blue stay as text; each pair below 4.5:1 is recorded as an accepted exception in plan task 7's tests with its measured ratio. b. Darker accent text and a darker red, so every pair passes. c. Keep the Tonal button on `SurfacePressed`. | b, as L17 b, L26 b and L28 b | **Decided (the maintainer, 2026-12-09): a**, "match Apple, record the rest". Accepted: red as text on `Surface` and `Background` (3.57:1 to 3.02:1), the accent on `Fill` over `Surface` (3.03:1 light, 3.95:1 and 3.09:1 dark) and over `Background` (2.61 to 2.75:1 light, 3.89:1 dark on the Mac), and white on a pressed filled button (2.91:1 light). The Tonal button reads `SurfacePressed` until a widgets change lets a look choose its fill (plan task 7b); the accent on `SurfacePressed` is 2.31:1 and 3.51:1 on the iPhone, 2.77:1 and 2.69:1 on the Mac, a known gap and not an exception |
| L32 | **Which Apple release the Glass look follows** (section 1, 8) | a. macOS 27 and iOS 27, the releases on the development Mac (macOS 27.3, Xcode-beta 27.0). b. macOS 26 and iOS 26, the first Liquid Glass releases, which the design's text names. | a | **Decided (the maintainer, 2026-12-09): a**, "we will use as base for glass ui macOS 27". The Glass values measured on 2026-12-09 (menus, alerts and sheets, the text field: `.superpowers/sdd/2026-12-08-apple-look/glass-held-values.md`) are macOS 27.3's, and the maintainer chose to use them for the Mac and for iPhone until an iPhone on iOS 27 is measured. Where this design says iOS 26 or macOS 26 for a value, the reference is the 27 release; the deployment targets (iOS 16, macOS 13) do not change. |
| L33 | **The Mac's switch in a grouped form, and the edge of the Mac's checkbox and radio** (4.5, 13.2, 18.2) | a. A mini switch: SwiftUI's `Toggle` in a `.grouped` `Form` on macOS 27.3 is an `NSSwitch` of control size mini, 36 x 16, and the HIG (Toggles, macOS) asks for a mini switch in a grouped form's row. b. The checkbox that a Mac-idiom `UISwitch` draws by default (4.5). | a | **Decided (the maintainer, 2026-12-14): a**, "Small switch, like Apple": Glass `Compact` draws a mini switch in grouped forms (macOS 27.3 measured), and the empty checkbox's and radio's edge takes `OnSurfaceMuted` (5.06:1 on the card in dark, 3.95:1 in light), not the text field's hairline (1.11:1 and 1.19:1), which left the box unseen. The mini switch's tracks follow the Mac (measured): the accent (`ControlAccent`) when on, and `systemFill` when off, black at alpha 25 in light and white at alpha 25 in dark; `Touch` keeps `systemGreen` and the iPhone's `systemFill`. The Mac's blue on its light page is 2.97:1 and the off track 1.24:1 (light) and 1.35:1 (dark) on the card, recorded as Apple's own colours. |

### 15.2 Glass

| # | Decision | Options | Recommendation | Cost |
| --- | --- | --- | --- | --- |
| G1 | **The glass's place and order** | a. Part of the Glass look: native chrome first (phase 4), Framebind's own glass next (phase 6). b. Own glass first. c. Native chrome only. | **Decided (the maintainer, 2026-12-08): a**, by directions 2 and 4 (section 1) | Phase 6 (XL) is scheduled work, no longer "only if needed" |
| G2 | **Framebind's glass before iOS 26 and macOS 26** | a. Plain material (blur and tint, no lens or rim), via `Env::material_style`. b. Full Liquid Glass on every release. c. Solid before 26. | a (8.8) | One neutral `Env` value; one shader branch (lens and rim off) |
| G3 | **Reduce Transparency** | a. Opaque fallback, automatic. b. A lighter blur. | a (decided b, 2026-12-14; see 17.6). On Android no host sends a value, and `isCrossWindowBlurEnabled` is no stand-in: our glass does not follow that setting (2026-12-26) | A host input on each platform |
| G4 | **Increase Contrast** | a. The opaque fallback with a 1 dp border at 0.45 alpha. b. A border only, glass kept. | a | Token values; an Android source to verify (`UiModeManager.getContrast`) |
| G5 | **Power saving (Low Power Mode, battery saver)** | a. Opaque fallback, automatic. b. The advanced GPU track's rule: half the blur size, at most 30 updates a second. c. Glass kept. | a: simpler and the largest saving; it differs from the advanced GPU track §6.9, which this design does not edit | Framebind's surfaces may differ from native bars in Low Power Mode if the system keeps its glass (to verify) |
| G6 | **How the backdrop is made** | a. Redraw the instances under the glass into a half-size target before the main pass (no pass split, no readable drawable). b. Split the main pass and copy from a readable target (`framebufferOnly` off; `TRANSFER_SRC`). c. A full-size off-screen frame copied to the drawable every frame. | a (17.2) | Each instance under glass is drawn twice (at a quarter of the pixels); a bound on how many |
| G7 | **Glass on Vulkan (Android, later Windows and Linux)** | a. Built with the Glass look, as Metal's; the Compose `RenderEffect` twin as the cost reference. b. Apple only; Glass on other platforms draws solid surfaces. | **Decided (the maintainer, 2026-12-08): a**, by direction 4 ("also give developer to use soft or glass ui for all devices") | Phase 6c (L); an energy arm on the Pixel |
| G8 | **A weak GPU, a pass over budget** | a. Automatic fallback: a GPU list at creation and `GLASS_BUDGET_NS` at run time. b. Glass always. | a | A list to keep; one warning name |
| G9 | **Native chrome with Soft on Apple** | a. Soft's own bars; the system's title bar and menu bar only. b. Native bars (which draw Liquid Glass on 26). c. A system opt-out of the new design: Apple documents one, `UIDesignRequiresCompatibility`, temporary and ignored when an app builds for 27 or later (4.9), so c is not open to a build with the 27 SDK. | a (10.6) | Soft on Apple looks the same as on Android; with the look's `system_bars` false the declared bar items go to Soft's own top bar, so no toolbar glass shows (10.6) |
| G10 | **Secrets under glass** | a. The advanced GPU track's rule: fallback fill where a secret element meets the reach. b. Blur over secrets. | a | One intersection test per glass layer in the paint walk |
| G11 | **The blur** | a. Dual Kawase at half and quarter size. b. A separable Gaussian at half size. | a | Calibrated against the twin in 6e |
| G12 | **Text on clear glass** (8.7) | a. The clear tints of 8.7, with the content colour that adapts to the backdrop's brightness and the scroll edge effect brought into phase 6 (from 17.9). b. The clear tints for surfaces with no text, and a stronger tint (the first 0.60 light, 0.70 dark) for surfaces with text, until a. c. The clear tints with a fixed content colour, and the HIG's dark dimming layer (35%) behind glass over bright content. d. The clear tints with a fixed content colour, and the app keeps busy content away from its bars. | a: it is how Apple's glass stays legible, and the look the maintainer asked for depends on the clear tint | a: one glyph flag the pass resolves from the backdrop's mean brightness, and the edge effect as a glass layer without a lens, in phase 6 (M more); b brings back the frosted look on every bar with text |
| G13 | **How a developer chooses the classic look** (18.4; the maintainer's decision of 2026-12-08 that it exists) | a. A second constant, `GLASS_CLASSIC`, in `framebind-look-glass`, chosen in the app's platform crate like any look (5.5) and switchable with `set_look`; `GLASS` itself follows `Env::material_style`, so it is classic below 26 by itself (G2 a). b. The app writes `Env::material_style` (as it writes `dark_override`). c. A look built from options (`glass_look(GlassOptions { classic: true })`). | a: the choice stays an app value (rule 25) and `Env::material_style` stays a fact the host reports; one more constant, no new API shape | A second set of shape tokens in `tokens.rs` with its tests, read from a device or simulator below 26 (the compatibility key does nothing for a 27 SDK build, 4.9) |
| G14 | **The classic look on 26 and later, and the system's bars** | a. Framebind's own frosted bars: the look says it wants no system bars (a neutral `Theme` field, `system_bars: bool`, false for Soft and for `GLASS_CLASSIC` on 26 and later), so the scaffold draws its own; the system's title bar and menu bar stay. b. Native bars, which draw Liquid Glass on 26 and later, around classic content: a mixed look. c. `UIDesignRequiresCompatibility`: ignored when building for 27 or later, and temporary (4.9). | a: the same path as Soft on Apple (G9 a), so it adds no new mechanism | Classic on 26 and later loses the system's own large-title collapse, edge effect and tab bar; Framebind's own bars carry them (6d, G15); the declared Mac toolbar items go to the own bars too, as with Soft (10.6); below 26 classic keeps native chrome, which is classic there |
| G15 | **The behaviours of Framebind's own bars** (Glass on Android, Windows and Linux; classic on Apple; 18.3) | a. Framebind's own bars do what the HIG asks of the system's: the large title's collapse, the tab bar's minimize, search in the tab bar or toolbar, the scroll edge effect (6d, M more). b. Static bars. | a: the Glass look on Android is otherwise a picture of Liquid Glass without its behaviour (pillar 3) | M in 6d; each behaviour gets a test and the twin's comparison (rule 17) |

### 15.3 Soft

| # | Decision | Options | Recommendation | Cost |
| --- | --- | --- | --- | --- |
| S1 | **Neutral temperature** | a. Warm (stone). b. Neutral (zinc). c. Cool (slate). | **Decided: b, zinc** (the maintainer, 2026-12-08: "use Neutral (zinc)"; 9.6.5) | The first refinement's warm ramp is replaced; the twins' token copies take the zinc values in phase 1f |
| S2 | **Accent** | a. Indigo (#4f46e5; dark text #818cf8, dark controls #6366f1). b. Blue (#2563eb). c. Violet (#7c3aed). | **Decided: indigo** (the maintainer, 2026-12-08): cool and calm on zinc, distinct from the Glass look's system blue, Material's purple and the danger red; white on it 6.29:1 (9.6.5) | Blue (5.17:1) reads like Apple's blue; violet (5.70:1) sits close to Material's purple. The mock-up's strip shows all three, light and dark |
| S3 | **Continuous corners** | a. Circular corners (what the renderer draws). b. A superellipse corner in the quad and shadow shaders. | a now; b as phase 7 if the maintainer sees the difference | b: both backends and the CPU reference, goldens re-recorded |
| S4 | **Shadows** | a. Hairlines on cards, one shadow on raised and overlay surfaces only (9.6.4). b. E1 one tight shadow on every card, E2 and E3 an ambient and a key (a second `Visual` shadow; the first refinement). | **Decided (the maintainer, 2026-12-08): a** (9.6.4) | None for a; b needs a second `ShadowStyle` on `Visual` |
| S5 | **Icon stroke per size** | a. 1.75 at 20 and 24 dp, 2 at 16 dp (a second generated set or a rasteriser stroke width). b. Stroke 2 everywhere. | b now, a in phase 7 | a: a generator or rasteriser change |
| S6 | **Field and switch borders** (9.6.5) | a. Hairlines as mocked: the field border at zinc 300 (1.48:1; dark 700, 1.70:1) and the off switch's track at 300 (dark 700). b. 3:1 borders: zinc 500 in light, 600 in dark, for the field and the off track. | **Decided (the maintainer, 2026-12-08): b, raise to 3:1**: zinc 500 for the field border and the off track in both themes. The option's dark value, zinc 600, is 2.29:1 on the dark `Surface` and does not meet 3:1; 500 is 3.67:1 (9.6.5) | a falls below WCAG 1.4.11's 3:1 for those two boundaries; b reads heavier |

**The D-IOS-17 update (L1, approved as proposed by the maintainer on 2026-12-08):** "Updated 2026-12-08 (the maintainer: 'for apple apps we go with apple native feel, android to window + linux we going better design'; 'apple devices want liquid glass'; 'also give developer to use soft or glass ui for all devices'). On iPhone and the Mac the look is Liquid Glass, Apple's design language of iOS 26 and macOS 26, reached in this order: (1) native chrome, whose bars, tab bars, sheets, menus and toolbars carry the system's real glass over Framebind's content; (2) Apple's tokens for Framebind's own widgets; (3) Framebind's own glass material for its floating surfaces, drawn by a glass pass in the renderer, no longer only if needed. The glass falls back to solid surfaces by itself with Reduce Transparency, Increase Contrast, power saving and on weak GPUs. This look, 'Glass', is a package any app may install on any platform; Android, Windows and Linux default to Framebind's own design, 'Soft'. Detail: `specs/2026-12-08-apple-look-design.md`."

## 16. Risks

| # | Risk | Answer |
| --- | --- | --- |
| R1 | The iPhone's colours, sizes and shapes differ from the published values used here | Every such value is marked; the twin's screenshots on a device decide; the package's values change in one file |
| R2 | The large title does not collapse, or the glass edge effect ignores a proxy scroll view | Measure in phase 4b first; fallback: the standard (small) title only |
| R3 | `UITitlebar` is named by mistake and the build stops linking | A `build-apple-test.sh` case or a source check that no Swift file names `UITitlebar` outside a property chain |
| R4 | Two looks double the widget work | Shapes and materials are `Controls` and material choices in one widget each, not two widgets; the gallery's tests run both looks |
| R5 | Apple changes Liquid Glass with each release | Native chrome follows by itself; Framebind's glass tokens are in one file and calibrated against the twin per release (17.7) |
| R6 | Moving the footer changes recorded comparisons | The twins drop theirs in the same change; the next results file says so |
| R7 | A look change reaches pixels that goldens pin | The default look's colours and sizes are unchanged until phase 1f; the one golden change before it is S1's 42 lines in phase 1c, for the footer's move only (11), re-recorded and checked line by line; the Glass look is never built by the scene set before phase 6a adds the `Glass` kind to it |
| R8 | Soft's shadows cost GPU time and energy on Android (B's own risk) | Cards draw no shadow (a 1 dp line instead); one shadow each only on E2 and E3 surfaces; Home's scene cost and the List fling measured against today's in phase 1f (9.6.4) |
| R9 | The glass pass costs more energy than the system's glass or Compose's blur | The twins of 17.7 measure it; a "behind" is an open defect (rule 17); power saving turns the glass off by itself |
| R10 | The system's glass is drawn partly outside the app's process, so the Apple comparison is not like for like | Stated in 17.7; the whole frame's GPU time in Instruments is the measure left, to verify in 6e |
| R11 | Text on glass loses contrast over a busy backdrop | At 8.7's clear tints the fixed content colour holds AA only over light backdrops (light) or dark ones (dark); decision G12 recommends the adaptive content colour and the scroll edge effect in phase 6 |

## 17. The glass pass (Framebind's own glass, on Metal and Vulkan)

The glass pass draws the Glass look's material (8.7) for surfaces Framebind draws itself: floating buttons, cards over content, the dialog and the island, Framebind's sheets, the snackbar, and on Android, Windows and Linux the bars and tabs too. It is designed once at the scene and instance level, shared by both backends, with a part for each backend. This section is design only; phase 6 (section 14) builds it.

**As built (note of 2026-12-26).** The pass is built on Metal and Vulkan ([plan](../plans/2026-12-14-glass-pass.md)). The text below is the design of 2026-12-08; where the two differ, the code is as this table says. The limits are in [`architecture.md`](../architecture.md) section 14.

| Subject | The design | Built |
| --- | --- | --- |
| The kept backdrop (17.3, 17.5) | each drawn frame with glass draws its backdrops and blurs again on Metal | each layer has a 64-bit key over the surface's size, the clear colour, each glass surface's reach and blur rungs, and every instance in its backdrops, a picture with the number of what its slot holds. A layer whose key is that of the last frame keeps its blur and has no pass, on both backends. A frame with an atlas upload, a frame that failed, a purge and a new drawing surface forget the keys (`draw_plan/glass/mod.rs`, "The backdrop key") |
| The command buffer (17.3, 17.4) | the blur's passes are in the frame's own command buffer | they are in a command buffer of their own. Metal commits it before the drawable's; Vulkan puts it first in the same submission, with the atlas uploads and the picture steps. Its GPU time is what the budget reads, and on Vulkan it does not wait for the swapchain's image |
| The layer rule (17.2 step 1) | a surface joins a layer when nothing between meets any of their reaches | it joins when nothing drawn between the layer's first surface and it, but the shadows of its own scene layer, meets its own reach |
| The reach (17.2 step 1) | three sigmas and the lens | as far as the blur's taps carry, at most 2.5 sigmas, from each place the surface reads |
| The backdrop (17.2 step 2) | drawn at half size | drawn at full size on a page, then shrunk to half size as sRGB-encoded values |
| The blur (17.2 step 3) | up to `MAX_BLUR_LEVELS` = 4 levels, with widened taps | a ladder of seven fixed rungs, six levels under the half-size one (`DEEPEST_LEVEL`); a read mixes the two rungs beside its sigma. `MAX_BLUR_LEVELS` does not exist |
| The surface (17.1, 17.2 step 4) | tint, blur, lens, highlight and a light from the top left | the model fitted to Apple's captures: a tone curve over a mix of a sharp and a blurred read, a lens, and a rim of a line and a glow (`GlassModel`, `GlassRim`) |
| Release (17.3) | all targets go 10 s after the last frame with glass | each target, the page and each light blur has 10 s of its own; the check runs on drawn frames, as designed |
| The GPU floor and the budget (17.6) | `Apple7`; 30 frames in a row over 2 ms | `Apple6` or `Mac2`; 30 frames in a row over 2 ms that span at least 500 ms with no pause over 100 ms. Vulkan has no floor by name: a device without the formats, sizes, mip levels or timestamps draws no glass |
| Secrets (17.6) | the paint walk | the paint walk, and for a picture marked as a secret the renderer's plan as well |

### 17.1 What a glass surface is

- **In the element tree** (`framebind-core`): `Visual` gains `glass: Option<GlassStyle>`, a core type (`#[non_exhaustive]`, `const fn new`: tint, blur and lens in dp, highlight, border, fallback), which the paint walk turns into pixels. Core cannot name a widgets type (guideline 22), so the two sides are: widgets' `GlassTokens` (5.3, phase 1) hold a look's values, and a widget resolves `Material::Glass(tokens)` into a core `GlassStyle` when it paints (phase 6a adds the type and the resolution; until then a widget paints the tokens' `fallback` as a plain fill). With Soft, or with no `glass` feature compiled, the paint walk turns a `GlassStyle` into its `fallback` fill as a plain `Quad`, so nothing downstream changes.
- **In the scene** (`framebind-render`): a sixth instance kind, `Kind::Glass`, with `GlassInstance { bounds, radii: [f32; 4], tint, fallback, blur_px, lens_px, highlight, border_width, border, flags }`, clipped like a `Quad`. Its shape is the same rounded rectangle as a `Quad` (four circular radii; a capsule is a radius of half the height), so both share the corner distance code.
- **What it samples.** A glass instance shows the frame drawn before it in draw order (its backdrop), never what is drawn after it, and never pixels outside the app's own surface. Its own content (a label, an icon) is drawn after it, as children paint after their parent.

### 17.2 How a frame with glass is drawn (shared, in the draw plan)

The plan is pure code beside `draw_plan/mod.rs`, tested without a device, and both backends carry it out.

1. **Glass layers.** The packer groups the frame's glass instances into layers: consecutive glass instances join one layer when nothing drawn between them overlaps any of their reach rectangles (bounds grown by three blur sigmas and the lens), so a top bar, a tab bar and a floating button usually form one layer. (Decided by the review of the glass pass's task 6, 2026-12-15: a later surface joins when nothing drawn between the layer's first surface and it, other than the shadows of its own scene layer, meets *its own* reach, the plan's `reach_px` plus the lens; read as "any of their reaches", a top bar's own title would split the bars. A glass surface's own shadow is never in its backdrop: the scene starts the glass's layer at its last shadow when nothing later in the layer covers it, and every shadow of a glass layer's first scene layer is out of that layer's backdrops. The code is `framebind-render/src/draw_plan/glass/mod.rs`.) At most `MAX_GLASS_LAYERS` (proposed 4) layers a frame; a layer past the bound draws its instances as their fallback fill and counts a warning once (guideline 36; a row in `architecture.md` §14).
2. **The backdrop pass, before the main pass** (recommended, decision G6 a). For each layer, the instances drawn before the layer whose bounds meet the layer's reach are drawn again, at half size, into a small off-screen target. The target holds **one sub-rectangle per glass instance's reach**, packed side by side, each drawn with its own viewport offset and scale; so a top bar and a tab bar that share a layer cost their two bands, not the screen between them. The blur runs over each sub-rectangle and clamps its taps to it, so no band samples another. Glass instances among them draw as their fallback (glass is never sampled through glass). This needs no read of the drawable or swapchain image and no split of the main render pass, so the main pass stays one pass with one clear and one store on tile-based GPUs. At most `MAX_BACKDROP_INSTANCES` (proposed 2,048) instances a layer are redrawn; a layer over more draws its fallback and counts a warning.
3. **The blur.** A dual Kawase blur on the half-size target: each level halves the size on the way down and doubles it on the way up, with a few bilinear taps per pass, and the number of levels follows the blur's sigma. Each level roughly doubles the reach: one level below half size reaches only a few pixels, so `blur_dp` 12 at 3x scale (a sigma of 36 px) takes two levels below half size (to a quarter, then an eighth, and back up: four passes). The panel and sheet tiers (8.7: 22 and 28 dp, a sigma of 66 and 84 px at 3x) take a fourth level, a sixteenth (six passes), the sheet with the last level's tap offset widened to reach 84 px; `MAX_BLUR_LEVELS`, proposed 4, bounds it. Phase 6a sets the level count and the offsets per sigma against the CPU reference's Gaussian. Rejected: a separable Gaussian at half size (two passes of about 2 x sigma taps each, 30 or more at this sigma), and a Gaussian at full size (four times the pixels).
4. **The main pass** draws the scene as today; a `Glass` instance's fragment shader reads the blurred target: inside the lens band it offsets the sample along the inward normal of the rounded rectangle's distance field (more near the edge, none `lens_px` in), mixes in the tint, adds the rim light from the normal and a fixed light from the top left, and draws the border; its content follows.

Rejected (decision G6 b): **end the main pass at each layer, copy the region from the target, blur, and resume with a load.** It needs a readable target: on Metal `framebufferOnly` off (the SDK's `CAMetalLayer.h`: on "allows CAMetalLayer to allocate the MTLTexture objects in ways that are optimized for display purposes"), on Vulkan `TRANSFER_SRC` on the swapchain images (today only the lab asks for it, `choose_image_usage`). On a tile-based GPU each split stores the whole attachment and loads it back: for the test phone's screen (1,268 x 2,756 px, `screenshots/reference/scene-set.txt`; 1,268 x 2,756 x 4 bytes = 13.98 MB) about 14 MB out and 14 MB in per split, 28 MB a frame, about 3.4 GB a second at 120 Hz, before any blur. Rejected (G6 c): **draw every frame into a full-size off-screen texture and copy it to the drawable**: 14 MB of memory more and a full-screen copy each frame, glass on screen or not.

### 17.3 Metal

- The backdrop targets are private `RGBA8Unorm_sRGB` textures (`MTLStorageMode.private`), made on the first frame with glass: two at half size (ping and pong) and one per lower level, sized up in steps (rounded up to 128 px) and kept; the blur's passes are render passes on them in the same command buffer, before the drawable's pass. The drawable's pass then binds the half-size result as a fragment texture.
- The layer stays `framebufferOnly` and keeps its pixel format: the backdrop pass never reads it. The probe (4.9) used the same layer settings, and the system's glass sampled it, so native chrome and Framebind's glass work together.
- Metal draws every frame in full (no damage state): each frame drawn while glass is on screen redraws its backdrops and blurs. A frame is drawn only when the app wants one, so a still screen with glass costs nothing (no frame at rest).
- Memory: a full-width top bar and tab bar, reach included, are two bands about 900 px tall together; on the test phone's 1,268 px width at half size that is 634 x 450 x 4 bytes = 1.14 MB, twice for the ping-pong, plus the quarter and eighth levels (a quarter and a sixteenth of it): 1.14 x (2 + 0.25 + 0.0625) = 2.64 MB. A full-screen sheet of glass, which takes the fourth level (a sixty-fourth more, 8.7): 634 x 1,378 x 4 bytes = 3.49 MB at half size, x (2 + 0.25 + 0.0625 + 0.0156) = 8.14 MB. An iPhone's numbers follow its own pixel size.
- **Kept targets and their release.** The textures are kept between frames with glass, so a scroll under a bar makes none. They are wiped and released by the purge (as the atlases, `encode_clear`), on lock and background, and when a frame is drawn with no glass on screen `GLASS_TARGET_IDLE_NS` (proposed: 10 s) after the last frame that had glass: the check runs on frames the app draws anyway, so it needs no timer and no frame at rest. A bound row in `architecture.md` §14 (guideline 36).

### 17.4 Vulkan

- The backdrop targets are `VkImage`s with `COLOR_ATTACHMENT | SAMPLED` usage, device-local, in the same size classes, each with a render pass of its own that clears, draws and stores (the first pass's load operation is `CLEAR`, so no old pixels are read), and one descriptor set that the `Glass` pipeline samples. The swapchain's usage does not change. The blur's passes sit in the frame's command buffer before the main render pass, with an image barrier from attachment write to shader read.
- **Partial redraw** (`partial/mod.rs`): a glass layer's pixels depend on what is under its reach. So the damage of a frame that meets a surface's reach grows by that surface's own pixels (the layer's backdrop pass runs again, and that surface is redrawn; decided by the review of the glass pass's task 6, 2026-12-15, in place of the whole layer's bounds, since a change under a top bar would otherwise redraw the tab bar too, and the two bars' bounding box passes `MAX_DAMAGE_PERCENT` on a phone), and a frame whose damage meets no reach leaves the glass as the loaded image holds it, with no backdrop pass. A static bar over static content costs nothing even on a frame that changes elsewhere. With partial redraw off, every frame with glass redraws every layer.
- **`Runs` and `Depth` layouts.** A `Glass` instance is never opaque: it joins no opaque array and occludes nothing, so the depth pass's early culling never removes content under glass. The backdrop pass draws its instances in the plain layout (they are few). The main pass keeps its layout.
- Memory: the same sizes as Metal at the device's pixel size; on the test phone (1,268 x 2,756 px) 2.64 MB for bars and 8.14 MB for a full-screen sheet (17.3), released by the same rule.
- The backdrop images hold drawn pixels, as the swapchain images do: they are cleared by the purge (a clear pass, as the atlases' upload path clears), and released on lock, on background and when the backend is dropped, with the frames in flight finished first, so no command buffer reads a freed image.
- Windows and Linux use the same Vulkan backend when their hosts exist; on a discrete GPU bandwidth is not the limit, on an integrated one the phone's numbers apply.

### 17.5 What it costs (estimates; phase 6e measures)

| Case | Per frame while it runs | At rest |
| --- | --- | --- |
| A still screen with glass bars | nothing: no frame is drawn | nothing |
| Content scrolling under a static glass bar (the common case) | the backdrop pass for the bars' reach: the instances under them (a few rows: tens of instances) at quarter the pixels, four blur passes (down to an eighth and back) starting from about 0.29 MP at half size (634 x 450) on the test phone, and the glass fragment work over the bars; estimate 0.1 to 0.3 ms of GPU time on a recent phone, to measure | nothing |
| The same, memory traffic | with H = 1.14 MB (the half-size target), each pass reading its source and writing its target: the backdrop draw writes H; down to a quarter reads H and writes H/4; down to an eighth reads H/4 and writes H/16; up reads H/16 and writes H/4; up reads H/4 and writes H; the main pass reads H over the bars: 5.13 H = 5.85 MB a frame, 0.70 GB a second at 120 Hz. The full-screen sheet with its fourth level: 5.28 x 3.49 MB = 18.5 MB a frame, 2.2 GB a second at 120 Hz. Estimates from texture sizes; tile memory and caches change the real traffic, which phase 6e measures | nothing |
| A moving glass element (a floating button dragged, a sheet sliding) | the same work each frame of the motion, sized by the element's reach; a sheet covering the screen is the largest case, about three times the bar case (17.3: 8.14 MB against 2.64 MB of targets), with the sheet tier's fourth blur level adding two passes over a sixty-fourth of the half-size pixels (8.7, 17.2) | nothing |
| Vulkan with partial redraw, damage away from the glass | nothing for the glass | nothing |
| SwiftUI's own `glassEffect` | drawn by the system; part of it may run outside the app's process (4.9: `CALayerHost`), so the app's own numbers do not hold all of it | to measure |

Against the system's own glass the work is of the same kind (a copy, a blur, a composite), but the system can draw its glass in the render server once for all layers, while Framebind's pass runs inside the app; Framebind's advantage is that it skips the glass on frames that do not change it (Vulkan partial redraw) and draws no frame at rest.

### 17.6 Fallbacks, all automatic

No app code is involved: the look turns its glass into a solid surface from the `LookInput` (5.3), and the renderer turns a glass instance into its fallback fill when it cannot run the pass or a bound says not to.

| Condition | What is drawn | Decided by | Source of the condition |
| --- | --- | --- | --- |
| Reduce Transparency on | frosted glass (G3 b; the opaque `fallback` fill was option a) | the look (`LookInput::reduce_transparency`) | Apple: `UIAccessibility.isReduceTransparencyEnabled` (SDK, 4.9). Android: no setting of that name, and no host sends a value. The glass does not follow `WindowManager.isCrossWindowBlurEnabled` (Android 12; decided 2026-12-26, GP7 in the glass plan): it blurs in the app's own frame, and phone makers switch that setting off on phones that can draw it |
| Increase Contrast on | the opaque fallback with a 1 dp border at 0.45 alpha (8.7) | the look (`LookInput::increase_contrast`) | Apple: `isDarkerSystemColorsEnabled` (SDK, 4.9). Android: `UiModeManager.getContrast()` (Android 14) is the candidate, to verify (G4) |
| Power saving on (Low Power Mode, Android's battery saver) | the opaque fallback (recommended, G5) | the look (`LookInput::power_saving`, from the existing `Env::power_saving`) | Apple: `ProcessInfo.isLowPowerModeEnabled` (4.9); Android: the host's power-saving input that exists |
| Before iOS 26 on Apple | the plain material (8.8, G2) | the look (`Env::material_style`) | the host's OS version |
| The classic option chosen by the app (18.4) | the plain material, with the pre-26 shapes | the look (`GLASS_CLASSIC`, G13) | the app's platform crate |
| A Mac window that is not key | macOS's own inactive glass: no lens, no light, no shadow, one wider blur (changed 2026-12-25 from the opaque `fallback`: the HIG's words are that inactive windows "don't use vibrancy", and captures of macOS 27.3 show glass there; plan, "Task 10, the rest") | the look (`LookInput::window_active`, from `Env::window_active`, decision L6's names) | Mac Catalyst: the scene's key-window state (to verify which UIKit notification carries it); `true` on every other host |
| A weak GPU, or the pass over its time budget | the fallback fill | the renderer: at creation (Metal GPU family below `Apple7`, or a Vulkan device without the needed formats and limits; the list is set by measuring in phase 6), and at run time when the glass work of one frame passes `GLASS_BUDGET_NS` (proposed 2 ms) on 30 frames in a row, for the rest of the session, with one warning | the backend |
| Too many layers or instances | the fallback fill for that layer, one warning | the plan (17.2) | |
| A secret under the glass | the fallback fill | the paint walk: an element whose `InputKind::holds_secret` is true meets the reach | the advanced GPU track's rule (§6.7), kept |
| A build without the `glass` feature (Soft only) | the fallback fill | the paint walk | |

**How the budget is measured.** `GLASS_BUDGET_NS` needs the GPU time of the glass work alone, not the frame's. On Metal the backdrop and blur passes go in a command buffer of their own, committed before the drawable's, so that buffer's `GPUStartTime` to `GPUEndTime` is the glass work's time; the glass fragments of the main pass are not in it, which the budget's value allows for. Counter sampling (`MTLCounterSampleBuffer` at stage boundaries) is the other way and depends on the GPU (`supportsCounterSampling`); phase 6a picks one. On Vulkan, timestamp queries around the backdrop passes, as `VulkanBackend::last_gpu_ns` brackets the frame.

**Low Power Mode, the recommendation.** Opaque (Reduce Transparency gives frosted glass, G3 b): the glass work is the one cost of the look that a solid surface removes entirely, and the look stays legible. What the system's own glass does in Low Power Mode is to verify on a device; if it keeps its glass, Framebind's surfaces beside native bars differ for the duration. This differs from the advanced GPU track's power table (§6.9: "half the blur size, updated at most 30 times a second" under power saving): this design proposes the opaque surface instead, which is simpler and saves more; that file is not edited here, so the difference is decision G5.

### 17.7 Rule 17: the twins and the measures

- **Apple:** a "Glass" page in the SwiftUI twin: the List page's rows scrolling under a `glassEffect` capsule bar and a glass floating button (iOS 26 and macOS 26 Catalyst; 4.9 shows the API there), against the gallery's same page with Framebind's glass. Measures, release against release: frame time (`frames=` lines) and GPU time per frame, memory (`phys_footprint`), CPU time while scrolling and at rest, and `top`'s energy impact (12: at least two samples, the first dropped). **GPU time on Metal.** `MetalBackend::frame_report` (section 3) gives `render_ns`, the scene's cost, and `gpu_ns` from the command buffer's `GPUStartTime` and `GPUEndTime` (seconds on the host clock), read once the buffer's status is `Completed`: the frame flow waits for a slot's event, which can signal before the status is `Completed` (the end time reads 0 until the CPU has the completion notification), so a buffer that is not yet `Completed` is kept and read at a later report, with no completion handler, no `block2` and no `waitUntilCompleted`; the value belongs to a draw two or three before the latest. `objc2-metal` 0.3.2 declares the two methods only with its `objc2-core-foundation` feature (their `CFTimeInterval` type), which brings in the `objc2-core-foundation` crate, not in `Cargo.lock` at `689d2802`: a new dependency, approved by the maintainer on 2026-12-08 (rule 3). It is built in phase 1, as plan task 6d, ahead of phase 6a. The Mac gallery turns the report on and the Apple host has no switch to turn it off, as Android's `report=0` does. Apple comparisons need the report off; the Apple host gains a switch (an environment variable through `apply_lab_property`) in the first comparison task, text-input task 14 or look task 9, whichever runs first. In the twin, Instruments' Metal trace or the same two properties, to choose in phase 6e. Energy has no direct measure here without `sudo powermetrics`; CPU time, `top`'s energy impact and the GPU time stand in together. **What cannot be like for like:** the system may draw part of its glass in the render server (4.9), whose GPU and CPU time and energy the twin's own numbers do not hold, so the twin's numbers leave out work that Framebind's include; the fair measure left is the whole frame's GPU time as Instruments shows it for both processes, to verify in phase 6e.
- **Android:** a "Glass" page in the Compose twin: the same list under a bar whose background is the content behind it drawn again in a graphics layer with `RenderEffect.createBlurEffect` (Android 12 and later), the common Compose pattern with no outside library (Compose is the twin's dependency only, rule 17). Measures: `gfxinfo` GPU percentiles against the frame report's `gpu_ns` (measured differently, as `page:list-gpu` notes), settled PSS and GPU memory, and energy through a lab-energy arm of the GPU rails on the Pixel (probe 3's method), release against release.
- **What cannot be matched exactly.** Apple's material changes between releases (the HIG warns that system values change, 4.4), so 8.7's tokens are calibrated per release against the twin; the system's glass can show content outside the app's own layer (other windows, the wallpaper behind a Mac window) where Framebind's sees only its own frame; the system's glass adapts its content's colour to the backdrop (8.7), which Framebind's glass does in phase 6 only with G12 a (open); and Apple's merging of nearby glass shapes (`UIGlassContainerEffect`, `glassEffectUnion`) is not part of the first phase.

### 17.8 Builds, targets and rule 23

- The pass is built for every backend when the `glass` feature is on, and for none when it is off. Android, Windows and Linux get it when an app installs the Glass look (5.4); an app with Soft only builds none of it.
- **Rule 23.** The instance, the plan and the look's material are neutral (`Glass`, `Material`, `MaterialStyle`); no platform name or `target_os` branch enters core, widgets, layout or text. The platform parts are the backends (`metal/`, `vulkan/`), which already are per target.
- **Per-target dependencies** (`scripts/check-target-deps.sh`, "Verify a change" step 7a): no new crate for the pass itself. The Metal part uses `objc2-metal`, already declared for Apple targets only; the Vulkan part uses `ash`, already declared off iOS. The Metal GPU time (17.7) adds `objc2-core-foundation` on Apple targets only (approved by the maintainer on 2026-12-08, and built in phase 1 as plan task 6d); the check refuses `objc2` crates on Android targets only, so it passes unchanged.
- **The feature.** The advanced GPU track (§6.7) puts blur behind an `effects` feature of `framebind-render`, off by default, turned on "by the iOS theme package if step 3 is ever taken". This design narrows it to the glass pass and turns it on through the Glass look package on any platform; it agrees with §6.7 otherwise (the secret rule, the purge).
- **Feature unification** (5.4). `cargo test --workspace` builds the gallery crates, which depend on the Glass package, so it always builds the `glass` feature. The no-feature path has its own line: `cargo test -p framebind-core -p framebind-render -p framebind-widgets`, a build that selects no package that turns the feature on, joins "Verify a change" with phase 6a.
- **Text on the tint.** The contrast test of text over the clear `tint` mixed over a black and a white backdrop is phase 6's, tied to G12 (8.7); phase 1 tests text on the `fallback` only.
- **Tests.** The CPU reference renderer (`src/testing/reference/`) draws the `Glass` kind (the backdrop redraw, the blur, the lens), so the scene set's golden hashes and the Metal bound check of "Verify a change" step 3b cover it; the plan's pure parts (layers, reach, bounds, damage growth) have unit tests; a heap test pins 0 UI-thread heap operations on a steady frame with glass, and a no-frame-at-rest test covers a still glass screen (rule 11). The render thread's backdrop targets are made once and reused.

### 17.9 Later, not in phase 6

- Content that adapts to the backdrop's brightness (8.7): in phase 6 if G12 (open) takes its recommended a, which brings it and the scroll edge effect forward; later, as listed here, if G12 takes b, c or d.
- Merging nearby glass shapes into one (Apple's container effect).
- Interactive glass (`UIGlassEffect.isInteractive`): a press that brightens and flexes the surface.

## 18. Apple components in the Glass look

The maintainer's decisions of 2026-12-08: the Glass look is Framebind's Cupertino and covers Apple's full component set; its source is Apple's official Human Interface Guidelines for iOS 26 and macOS 26, never Flutter's Cupertino widgets, which follow the design before Liquid Glass (Flutter's list is at most a cross-check that nothing is forgotten, 18.6); and a developer can choose the classic (pre-26, frosted) look on iOS and macOS 26, as a Glass option. That devices before 26 show it by themselves is decision G2 a, recommended and open (8.8), not part of the maintainer's decision. This section maps every HIG component an iPhone or Mac app uses to the Glass look (18.2), lists the behaviours the HIG asks for beyond looks (18.3), designs the classic option (18.4) and sizes the new work (18.5). It changes no code and adds no plan task: the plan's phase 1 holds nothing of it (18.5).

### 18.1 How the HIG was read

- **Read on 2026-12-08** through Apple's documentation JSON (`developer.apple.com/tutorials/data/design/human-interface-guidelines/<page>.json`), the text pulled out with a throwaway script in the session's scratchpad, deleted after. Each row of 18.2 links its page at `developer.apple.com/design/human-interface-guidelines/<page>`. The pages that 8.7 already cites (Materials, Color, Layout, Typography, Tab bars, Toolbars, Sidebars, Sheets, Buttons, Scroll views, Search fields, Toggles, Segmented controls, Sliders, Pickers, Menus, Lists and tables) are the same pages; this section reads them for components and behaviours, not for glass values.
- **Also read for this section:** Charts, Image views, Text views, Web views, Boxes, Collections, Column views, Disclosure controls, Labels, Outline views, Split views, Tab views, Activity views, Context menus, Dock menus, Edit menus, Home Screen quick actions, Pop-up buttons, Pull-down buttons, The menu bar, Path controls, Token fields, Action sheets, Alerts, Page controls, Panels, Popovers, Windows, Color wells, Combo boxes, Digit entry views, Image wells, Steppers, Text fields, Virtual keyboards, Activity rings, Gauges, Progress indicators, Rating indicators, Motion, Playing haptics, Gestures, Designing for iOS, Designing for macOS; and Apple's documentation page for the `UIDesignRequiresCompatibility` key (4.9).
- **Not fetched:** `navigation-bars` and `refresh-content-controls` answer 404 at that path. Toolbars covers the first ("In iOS, a navigation-specific toolbar is sometimes called a navigation bar"); Progress indicators covers the second (its part "Refresh content controls"). Nothing here rests on the two missing pages.
- **Which release.** The pages name no OS release. Their change logs carry "Updated guidance for Liquid Glass" and run to 2026-10-28 (Designing for macOS: "Added guidance for touch input"), so they are the current HIG of the Liquid Glass design that began with iOS 26 and macOS 26.
- **Sizes.** The component pages give almost no numbers: a button's hit region of at least 44 x 44 pt (Buttons), a split view's thin divider of one point (Split views), the clear variant's 35% dimming layer (Materials). Every other size in this section comes from 4.5's measurements or 8.3 and 8.7, or is marked to verify against the twin.
- **Left out:** Digit entry views is tvOS only ("Not supported in iOS, iPadOS, macOS, visionOS, or watchOS"). Lockups, ornaments and the other tvOS, visionOS and watchOS components are not read.

### 18.2 The components

**Framebind today:** *covered*, a widget does the component's job today (its Glass shape may still change); *partial*, a widget does part of it; *new*, nothing does; *host*, a system feature the host shows, not a widget; *not planned*, blocked on a roadmap item named in the row. **Native chrome:** where the HIG puts the component in system chrome that the host shows, the phase-4 step that shows it; *none* for content. **Mac only** and **iOS only** follow each page's "Not supported in" line.

**Content**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Charts](https://developer.apple.com/design/human-interface-guidelines/charts) | data organized for clarity; no iOS or macOS notes | not planned: a package on the canvas after arcs and paths (R-CORE-13) | the look's colour roles; content layer, no glass | none | after R-CORE-13 |
| [Image views](https://developer.apple.com/design/human-interface-guidelines/image-views) | one image on a clear or opaque background; on macOS an editable image is an image well, a clickable one an image button | not planned: images are R-CORE-12 | none (content) | none | after R-CORE-12 |
| [Text views](https://developer.apple.com/design/human-interface-guidelines/text-views) | multiline, styled, optionally editable; on iOS the keyboard fits the content | covered: `text`, `text_field` with `multiline` (styled text: not possible) | 8.2's type roles | none | 1d |
| [Web views](https://developer.apple.com/design/human-interface-guidelines/web-views) | rich web content in the app | not planned: R-OFF-22 | none | none | R-OFF-22 |

**Layout and organization**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Boxes](https://developer.apple.com/design/human-interface-guidelines/boxes) | a visibly grouped set; iOS uses the secondary and tertiary background colours; macOS puts the box's title above it | covered: `card` | a grouped inset group on `Surface`, no shadow (8.4); the Mac's title above | none | 1d |
| [Collections](https://developer.apple.com/design/human-interface-guidelines/collections) | a row or grid, mostly images; tap selects, touch and hold edits; animated insert, delete and reorder | partial: `virtual_list` (one column, fixed rows); a grid is R-CORE-14 | selection and hover fills; no glass | none | 1b, R-CORE-14 |
| [Column views](https://developer.apple.com/design/human-interface-guidelines/column-views) (Mac only) | a browser of columns, one per level; resizable columns | new | the Mac's row and selection tokens | none | 8 |
| [Disclosure controls](https://developer.apple.com/design/human-interface-guidelines/disclosure-controls) | a triangle that points inward when closed and down when open; a disclosure button that points down when closed and up when open; one disclosure button per view | new | a rotating chevron in the accent; the group's height animated | none | 3n |
| [Labels](https://developer.apple.com/design/human-interface-guidelines/labels) | static text in the four system label colours (label, secondary, tertiary, quaternary); useful text selectable | covered: `text`, `caption` (no selection, no third and fourth label colour) | two more label roles (tertiary, quaternary) in the Glass tokens | none | 1d |
| [Lists and tables](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables) | iOS's grouped style with headers, footers and space between groups; an info button only for more information, a disclosure indicator to drill in; on macOS sortable, resizable columns and alternating rows | partial: `virtual_list`, `swipe_row`, `divider`; no section, row with value and chevron, or columns | inset grouped sections, rows of 44 and 28 (8.3), inset hairlines, swipe actions | none | 3c; columns 8 |
| [Outline views](https://developer.apple.com/design/human-interface-guidelines/outline-views) (Mac only) | hierarchy in the first column, disclosure triangles, sortable and resizable columns | new | the Mac's row tokens | none | 8 |
| [Scroll views](https://developer.apple.com/design/human-interface-guidelines/scroll-views) | elastic scrolling; an indicator that shows where the view is; the scroll edge effect between floating controls and content (automatic style preferred, one per view, only behind floating elements); paging where it fits; on macOS scroll bars | covered: `scroll_view` (elastic edge, the host's fling); no indicator, edge effect or paging | overlay indicators; content under the bars; the edge effect (8.7 `edge_effect`) | 4b: the system draws the edge effect under its bars only over a `UIScrollView` it sees (the proxy, R2) | 5, 6 (G12), 4b |
| [Split views](https://developer.apple.com/design/human-interface-guidelines/split-views) | panes side by side, in a regular width on iOS; on macOS draggable dividers, the thin one-point divider preferred, ways to show hidden panes | new; the drawn sidebar and its content panel (1g, 10.7) are a fixed split with no divider | the Mac's sidebar and content split | 4d: `UISplitViewController` with the sidebar | 1g (fixed); 4d; own split view with a divider 8 |
| [Tab views](https://developer.apple.com/design/human-interface-guidelines/tab-views) (Mac only; iOS uses a segmented control) | a tabbed control on the top edge of a pane, at most six tabs | new | a segmented control over a box | none | 8 |

**Menus and actions**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Activity views](https://developer.apple.com/design/human-interface-guidelines/activity-views) (iOS only) | the share sheet | host: a plugin, not in this design | none | the system's sheet | none |
| [Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons) | a hit region of at least 44 x 44 pt; a press state always; one or two prominent buttons a view; roles normal, primary (the accent; Return activates it), cancel and destructive (red); on iOS an activity indicator inside the button for a slow action; on macOS push, square, help and image buttons, and a tooltip after a hover; prominent buttons tint the glass's background (Color) | covered: `button` (`Filled`, `Tonal`, `Plain`), `icon_button` | the variant mapping of 8.4 and the `prominent` token (8.7); the destructive role on `Danger`; a loading state; Return activates the primary button of a dialog or sheet | toolbar items in 4b and 4c | 1d, 3p; tooltips 5 |
| [Context menus](https://developer.apple.com/design/human-interface-guidelines/context-menus) | commands about one item; on iOS a preview beside the commands that emerges from the content with the screen dimmed behind it, its clipping matched to its shape; a context menu or an edit menu for an item, not both; on macOS a secondary click | new (core has `MenuAction` and the field menu only) | the menu on the `Floating` glass material (the regular variant), the preview lifted over the scrim | the Mac's secondary click through `UIContextMenuInteraction` (phase 5; L21) | 3h, 5 |
| [Dock menus](https://developer.apple.com/design/human-interface-guidelines/dock-menus) (Mac only) | app commands in the Dock icon's menu | host: not in this design | none | the system's | none |
| [Edit menus](https://developer.apple.com/design/human-interface-guidelines/edit-menus) | the compact horizontal style for touch and the vertical style for a keyboard or pointer, above or below the selection; macOS's Edit menu order | covered by the text-input slice (the system edit menu decision, R8) | none: the system's | the system's | text-input slice |
| [Home Screen quick actions](https://developer.apple.com/design/human-interface-guidelines/home-screen-quick-actions) (iOS only) | actions on the app icon | host: not in this design | none | the system's | none |
| [Menus](https://developer.apple.com/design/human-interface-guidelines/menus) | labels, icons, submenus, toggled items; on iOS three layouts: small (a top row of four symbols), medium (three with labels), large (a list, the default) | new (R-CORE-11) | the `Floating` glass material; a menu over a glass bar is the bar's own content (8.7) | menus of native bar items (4b, 4c) | 3g |
| [Pop-up buttons](https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons) | a menu of mutually exclusive options; the button shows the choice | new | a button with the menu of 3g | in a native toolbar (4c) | 3g |
| [Pull-down buttons](https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons) | a menu of actions about the button's purpose; on iOS a touch and hold can open it; a More button | new | a button with the menu of 3g | in a native toolbar (4b, 4c) | 3g |
| [The menu bar](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar) (Mac and iPad) | every command, toolbar items included, in the menu bar | host | none | 4e: declared commands as `UIKeyCommand`s | 4e |
| [Toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars) (navigation bars included) | the title, navigation (the standard Back and Close symbols, no text label "Back"), actions; leading, centre and trailing groups, at most three; one `.prominent` key action (Done) on the trailing side; standard items concentric with the bar; few backgrounds or tints, the scroll edge effect to set the bar off; on iOS a large title that turns into a standard one as people scroll and back at the top, a More menu; on macOS the toolbar in the window's frame, items without a bezel, every item also a menu bar command, an overflow menu by the system | partial: `top_bar`, `scaffold` (a title, Back, icon buttons) | glass circles and capsule groups floating 16 dp from the edges, the title as plain text between them, one tinted trailing action (8.7, shapes); Back as a chevron with no text; the large title's collapse | 4b iPhone navigation bar; 4c Mac toolbar | 4a, 4b, 4c, 6d |

**Navigation and search**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Path controls](https://developer.apple.com/design/human-interface-guidelines/path-controls) (Mac only) | a file system path, standard or pop-up style, in the window body | new | the Mac's tokens | none | 8 |
| [Search fields](https://developer.apple.com/design/human-interface-guidelines/search-fields) | a search icon, a Clear button, placeholder text; scope bars and tokens; on iOS search as a tab (a standard tab, or a button that focuses the field and shows the keyboard), in a toolbar at the bottom (a field, or a button that grows into a field above the keyboard) or at the top (a button that grows into a field), or inline above its list; on iPad and the Mac at the trailing side of the toolbar or the top of the sidebar | new (R-OFF-7) | a capsule field on glass in a bar, on `Fill` inline; the button-to-field growth; the scope bar is the segmented control | 4b: the search tab and a toolbar search; 4c: the Mac toolbar's field | 3i, 4b, 4c, 6d |
| [Sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars) | the leading side; on iOS, iPadOS and macOS it floats above content in the Liquid Glass layer, content extends beneath it (the background extension effect); people can hide it; at most two levels; icons in the accent; on macOS row height, text and symbol size follow the sidebar size setting; nothing critical at the bottom | new: the drawn `sidebar` (10.7) | an inset glass panel on `tint_panel`, concentric with the window (8.7), drawn as its opaque fallback until phase 6; the selected row in the accent | 4d | 1g, 3d (tabs on `Compact`), 4d, 6d |
| [Tab bars](https://developer.apple.com/design/human-interface-guidelines/tab-bars) | navigation, not actions; always shown except under a modal; labels; filled symbols; a red badge for what matters; no disabled tabs; monochrome over colourful content; on iOS it floats above content at the bottom on Liquid Glass, can minimize as people scroll down (worded for a bar with an accessory such as Music's MiniPlayer) and return on a tab tap or a scroll to the top, and can hold a search tab at its trailing end | new | a floating capsule, a selected lozenge and a search circle (8.7, shapes) | 4b `UITabBar` | 3d, 4b, 6d |
| [Token fields](https://developer.apple.com/design/human-interface-guidelines/token-fields) (Mac only) | text turned into tokens (a comma by default), suggestions, a context menu per token | new | the Mac's tokens | none | 8 |

**Presentation**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Action sheets](https://developer.apple.com/design/human-interface-guidelines/action-sheets) | choices about an action people started (an action sheet, not a menu or an alert); no scrolling; the confirmation of a sheet swiped away with unsaved changes (Sheets) | new | buttons on the `Floating` glass material with Cancel apart; where it appears on iOS 26 is to verify against the twin | none (a native one is a chrome item, as the alert's) | 3j |
| [Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts) | a title, optional text and up to three buttons, an optional text field (iOS, macOS); the default button trailing or on top; "Cancel" for cancel, the destructive style only for a destructive action people did not choose; Escape or Command-period cancels; on macOS the app icon, a suppression checkbox, a help button; alerts use the regular variant (Materials) | covered: `dialog` (up to three actions) | Apple's proportions on the `Floating` glass material (8.4); a text field; Escape | a native `UIAlertController`, a chrome item, later (8.4) | 1d, 3j, 6d |
| [Page controls](https://developer.apple.com/design/human-interface-guidelines/page-controls) (iOS only) | a row of dots, tap and scrub; background automatic, prominent or minimal; no page animation while scrubbing | new | a translucent rounded-rectangle background while touched | none | 3n |
| [Panels](https://developer.apple.com/design/human-interface-guidelines/panels) (Mac only) | a floating window of controls for the active window, a HUD style | host: needs a second window | none | the system's window | 8 (after a second window) |
| [Popovers](https://developer.apple.com/design/human-interface-guidelines/popovers) | a small transient view anchored with an arrow; one at a time; not in compact widths on iOS (a sheet there); detachable into a panel on macOS; the regular variant (Materials) | new (overlays: R-CORE-4) | the `Floating` glass material with its arrow; a sheet on `Touch` | none | 3j |
| [Sheets](https://developer.apple.com/design/human-interface-guidelines/sheets) | on iOS modal or not; Cancel leading and Done trailing; detents (large; medium about half; custom), a grabber that a tap cycles through the detents and that VoiceOver can use; swipe down to dismiss, with an action sheet for unsaved changes; on macOS a card with rounded corners over the dimmed parent window | new (the gallery builds one from containers) | the `Sheet` glass material, floating 8 dp from the sides and bottom (8.7, an estimate), the grabber, the detents | deferred: a native sheet needs a second surface (10.3) | 3e, 6d |
| [Windows](https://developer.apple.com/design/human-interface-guidelines/windows) (Mac and iPad) | main, key and inactive windows look different; inactive windows use no materials; nothing critical in a bottom bar | host: one window | the glass falls back to solid in a window that is not key (17.6) | the system's frame and title bar | 6a |

**Selection and input**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Color wells](https://developer.apple.com/design/human-interface-guidelines/color-wells) (iOS and macOS) | opens a colour picker, the system's or a custom one; on macOS a highlight while active, drag and drop | new | a circle of the colour; the system's picker through the host | the system's colour picker | 8 |
| [Combo boxes](https://developer.apple.com/design/human-interface-guidelines/combo-boxes) (Mac only) | a text field with a pull-down list | new | the field and the menu of 3g | none | 8 |
| [Image wells](https://developer.apple.com/design/human-interface-guidelines/image-wells) (Mac only) | an editable image view: copy, paste, drag, Delete | not planned: images (R-CORE-12) | none | none | 8 (after R-CORE-12) |
| [Pickers](https://developer.apple.com/design/human-interface-guidelines/pickers) | scrollable lists of values; on iOS date pickers in compact, inline and wheels styles, modes date, time, both and countdown, values by the device's region; on macOS textual and graphical date pickers; pickers play haptics on iPhone (Playing haptics) | new (date and time: R-OFF-6, a package) | a wheel with a selection lozenge and a haptic tick per row on `Touch` | none (L20) | 3l, R-OFF-6 |
| [Segmented controls](https://developer.apple.com/design/human-interface-guidelines/segmented-controls) | segments that act as buttons; on iOS to switch closely related subviews; on macOS tooltips, a label, a tab view instead in the window body, a fit for toolbars | new (R-OFF-7) | a capsule track on `Fill` with a raised thumb (4.9's probe drew one; to verify against the twin), 32 and 20 tall (8.3) | in a native toolbar (4c) | 3b |
| [Sliders](https://developer.apple.com/design/human-interface-guidelines/sliders) | a track filled up to the thumb, optional icons at the ends; not for volume on iOS; tick marks and circular sliders on macOS; glass while a person moves it (Materials); haptics (Playing haptics) | new (R-CORE-22) | the thumb on glass while held (6d), solid before | none | 3f, 6d |
| [Steppers](https://developer.apple.com/design/human-interface-guidelines/steppers) | two segments beside a field that shows the value; Shift-click for larger steps on macOS | new | a two-segment capsule on `Fill` | none | 3f |
| [Text fields](https://developer.apple.com/design/human-interface-guidelines/text-fields) | on iOS a Clear button at the trailing end, images and buttons at either end; on macOS a combo box for text with choices | covered: `text_field`, `secret_field` | a rounded rectangle on `Fill` (iPhone) or a bordered field (Mac) (8.4); a Clear button | none | 1d, 3i; the caret and menu: text-input slice |
| [Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles) | on iOS a switch only in a list row, green by default (the accent if needed), and a button that toggles outside a list; on macOS switches, checkboxes (on, off, mixed) and radio buttons in the window body, never in a toolbar; on macOS, "Within a grouped form, consider using a mini switch to control the setting in a single row. The height of a mini switch is similar to the height of buttons and other controls, resulting in rows that have a consistent height."; glass while a person moves the knob (Materials); haptics on switches (Playing haptics) | new (`Button::selected` covers the toggle button) | a 51 x 31 track in `systemGreen` on `Touch` (8.3, to verify); on `Compact` the 36 x 16 mini switch of a grouped form (L33), and the checkbox widget for a checkbox; the knob on glass while held (6d) | none | 3a, 6d |
| [Virtual keyboards](https://developer.apple.com/design/human-interface-guidelines/virtual-keyboards) (iOS only) | the keyboard type that fits the content; the layout follows the keyboard; controls above the keyboard with care | covered: the host's keyboard and `InputKind` (the text-input slice) | none: the system's | the system's | text-input slice |

**Status**

| Component | What the HIG asks (iOS 26, macOS 26) | Framebind today | What the Glass look changes | Native chrome | Phase |
| --- | --- | --- | --- | --- | --- |
| [Activity rings](https://developer.apple.com/design/human-interface-guidelines/activity-rings) (iOS only) | HealthKit's `HKActivityRingView`, which changes with a paired Apple Watch | not planned: HealthKit's own view | none | none | none |
| [Gauges](https://developer.apple.com/design/human-interface-guidelines/gauges) | a value on a circular or linear path, standard or capacity style, a gradient fill where it helps; on macOS level indicators (capacity, rating, relevance) | new: linear now; circular after arcs (R-CORE-13), gradients too | a 4 pt track in `Fill` with the accent | none | 3n; level indicator 8 |
| [Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators) | determinate where possible, a bar or a circle; an indeterminate spinner; on macOS an indeterminate bar too; on iOS a refresh control hidden until people drag the content down, with an optional title, beside automatic updates | covered: `progress_bar`, `spinner`; no circle (R-CORE-13), no refresh control | a 4 pt track (8.4); the spinner as Apple's activity indicator | none | 1d, 3k |
| [Rating indicators](https://developer.apple.com/design/human-interface-guidelines/rating-indicators) (Mac only) | whole stars, evenly spaced | new | Lucide's star in the accent | none | 3n |

**Counts.** 51 components: 10 covered (Text views, Boxes, Labels, Scroll views, Buttons, Edit menus, Alerts, Text fields, Virtual keyboards, Progress indicators), 3 partial (Collections, Lists and tables, Toolbars), 27 new, 6 host (Activity views, Dock menus, Home Screen quick actions, The menu bar, Panels, Windows) and 5 not planned (Charts, Image views, Web views, Image wells, Activity rings). Mac only: 10 (Column views, Outline views, Tab views, Dock menus, Path controls, Token fields, Panels, Combo boxes, Image wells, Rating indicators), with The menu bar and Windows on the Mac and iPad. iOS only: 5 (Activity views, Home Screen quick actions, Page controls, Virtual keyboards, Activity rings). Color wells are on iOS and macOS both.

### 18.3 Behaviours beyond looks

Each behaviour names the HIG page that asks for it, where Framebind stands, its phase and its size. Native chrome gives the first four for free on Apple wherever the system's bars are shown (Glass on Apple); Framebind's own bars carry them elsewhere (G15).

| Behaviour | The HIG | Framebind today | What is new | Phase, size |
| --- | --- | --- | --- | --- |
| The push transition | Motion asks for brief, precise motion and gives no transition values; the push itself is the system's and not described | the navigator's spring slide, the screen below shifted by 0.25 of the width and dimmed by 0.3 | the shift, dim and spring as look tokens, read off the twin (to verify) | 3o, S |
| The interactive swipe back | Designing for iOS: "let people swipe to navigate back"; Sheets: swipe down to dismiss | the text-input slice feeds the left-edge pan into the navigator's predictive back, which moves the top screen by 0.08 of the width | in the Glass look the top screen follows the finger across the whole width and the screen below settles as it is uncovered (L22); a start from inside the content on iOS 26 is to verify | 3o, S (with the push) |
| The large title collapsing into the bar | Toolbars, iOS: a large title turns into a standard title as people scroll and back at the top | none | native: the proxy scroll view (4b, R2); own bars: the title moves into the bar by the scroll offset (6d) | 4b (in L); 6d, M with the rest of G15 |
| The scroll edge effect under bars | Scroll views: only behind floating elements, one per view, the automatic style preferred | none | native: the system's over the proxy (4b); own: 8.7's `edge_effect` as a glass layer without a lens (G12 a) | 4b; 6, M (G12) |
| The tab bar minimizing on scroll | Tab bars, iOS: a bar with an accessory can minimize as people scroll down and return on a tab tap or a scroll to the top | none | native: the tab bar's minimize behaviour (4b); own: the bar minimizes and the accessory moves inline with it, as the HIG says; the minimized bar's shape is not in the HIG and is read off the twin on a device (6d) | 4b, S; 6d (G15) |
| Search in the tab bar or the toolbar | Search fields, iOS: a search tab at the trailing end (standard or button form), a toolbar button that grows into a field above the keyboard | none | the search field (3i); native search tab and toolbar search (4b); own bars' search circle (6d) | 3i, M; 4b, S; 6d (G15) |
| Pull-to-refresh | Progress indicators: a refresh control hidden until people drag the content down; automatic updates as well | the scroll view's elastic edge | a `scroll_view` option that shows a spinner in the stretched space past a pull distance and calls the app's handler; a native `UIRefreshControl` needs a `UIScrollView`, so it is Framebind's own on every platform | 3k, M |
| Context menus with a preview and a lift | Context menus, iOS: the preview emerges from the content, the screen dims behind it and the menu | none | the long press lifts a copy of the element (a `Transform` scale on its subtree), dims the rest, opens the menu of 3g beside it (L21) | 3h, M |
| Picker wheels with haptics on iPhone | Pickers; Playing haptics: switches, sliders and pickers play haptics on iPhone | no wheel, no haptics port | the wheel (3l) and the port (L19), which switches and sliders use too | 3l, L; 3m, M |
| Sheet detents | Sheets, iOS: large and medium detents, custom ones, a grabber that cycles them, swipe to dismiss, nonmodal sheets | no sheet widget | detents as fractions of the screen with a spring between them; the grabber; the swipe down with its velocity; a nonmodal sheet leaves the content under it live | 3e, L |
| Glass on a control while held | Materials: sliders and toggles in content take on glass while a person activates them | none | the knob and the thumb switch from solid to the `Floating` glass while held | 6d (in M) |
| Hover and tooltips on the Mac | Buttons, macOS: a tooltip after a hover; Toolbars: hover and selection appearances | none (hover is phase 1b) | hover fills (1b); a tooltip after a short hover (5) | 1b; 5, S |
| Materials off in an inactive window | Windows, macOS: inactive windows use no materials | none | the fallback fill while the window is not key (17.6) | 6a, S |
| Accents off in an inactive window | Color, macOS: the unemphasized colours "in a non-key window"; SwiftUI's `appearsActive`: the accent "removed or replaced with a desaturated style", a destructive button "should appear disabled", a sidebar "dimmer" | built 2026-12-26, measured on macOS 26.6 and corrected 2026-12-27 | `without_accents` in `tokens.rs`: every button on the plain bezel, selections at 220 and 70, a sidebar's icons dimmer; the accent as text or an icon stays, as AppKit's does. AppKit's switch, box and slider are 1.3:1 to 2.2:1 on what is under them; ours keep 3:1. The controls follow the key window (`Env::window_focused`), the glass the key or the main one | S |

### 18.4 The classic option

**What it is.** The look of iOS and macOS before 26: frosted materials (a blur and a tint, no lens, no rim, no specular line, no glow), bars attached to the screen's edges with a hairline instead of floating capsules, and the earlier control shapes. The maintainer decided on 2026-12-08 that a developer can choose it on 26 and later as a Glass option. Devices before 26 show it by themselves under G2 a (recommended, open, 8.8).

**How the developer chooses it** (decision G13, recommended a). `framebind-look-glass` exports two looks: `GLASS`, which follows the system (Liquid Glass on 26 and later, classic before, through `Env::material_style`, 8.8 and G2 a), and `GLASS_CLASSIC`, classic on every release. The app passes one from its platform crate like any look (5.5) and may switch at run time with `set_look`. So the choice is an app value (rule 25), and `Env::material_style` stays a fact the host reports, never something an app writes.

**What it changes.**

| Part | `GLASS` on 26 and later | `GLASS_CLASSIC`, and `GLASS` before 26 |
| --- | --- | --- |
| Material | 8.7: tint, blur, lens, highlight, specular, glow, shadow | `MaterialStyle::Frosted`: the blur, the tint and the saturation only; no lens, highlight, specular or glow; no shadow on bars; the solid fallbacks of 17.6 unchanged |
| Bars | floating glass capsules and circles 16 dp from the edges; a floating tab bar (8.7, shapes) | full-width bars attached to the top and bottom edges, frosted, with a hairline (`Separator`) on their content side; a full-width tab bar |
| Shapes | capsules for buttons in a row, concentric radii | the earlier radii and button shapes, read from a device or simulator below 26 (to verify; 4.8 item 7) |
| Sheets and alerts | floating glass, inset from the screen's edges | attached to the bottom edge with rounded top corners; alerts frosted |
| Native chrome | the system's bars (G1) | below 26 the system's bars, which are classic there; on 26 and later Framebind's own frosted bars (G14 a), because the system's bars draw Liquid Glass and Apple's opt-out, `UIDesignRequiresCompatibility`, is temporary and ignored when an app builds for 27 or later (4.9) |
| Colours, type, density, targets | 8.1 to 8.3 | the same tokens (the system colours and text styles carry over); differences found on the reference device are corrected in `tokens.rs` |

**Where it lands.** The frosted material is phase 6a's `MaterialStyle::Frosted`, which G2 needs anyway; `GLASS_CLASSIC`, its shape tokens and the own frosted bars on 26 and later are phase 6f (M), after 4a gives the scaffold its own bars and the look its `system_bars` field (G14). Phase 1 holds nothing of it: before phase 6 every glass surface draws its opaque fallback, so the two looks differ in phase 1 only in shapes that no device has measured (4.8 item 7).

**Decision rows:** G13 (how the developer chooses it) and G14 (the system's bars on 26 and later), in 15.2.

### 18.5 The new work, sized

| Item | Kind | Roadmap item it serves | Phase, size |
| --- | --- | --- | --- |
| Switch, checkbox, radio | widgets | R-CORE-11; roles R-CORE-24 | 3a, M |
| Segmented control (also the search scope bar) | widget | R-OFF-7 | 3b, M |
| Grouped list section and row, swipe actions in the Glass look | widgets | R-CORE-11, R-CORE-31 | 3c, M |
| The drawn sidebar | widget | R-CORE-11 | 1g, M (plan task 5b) |
| Tabs: the bottom bar, and the sidebar of 1g on `Compact` | widgets | R-CORE-11 | 3d, M |
| Sheet with detents, grabber, swipe to dismiss, nonmodal form | widget | R-CORE-11, R-CORE-4 | 3e, L |
| Stepper, slider | widgets | R-CORE-22 (slider) | 3f, M |
| Chip; menu with pull-down and pop-up buttons, submenus, small and medium layouts | widgets | R-OFF-7 (chip); R-CORE-11 (menus) | 3g, S and M |
| Context menu with a preview and a lift | widget | R-CORE-31 | 3h, M |
| Search field with clear, cancel and the button-to-field form | widget | R-OFF-7 | 3i, M |
| Popover, action sheet; the dialog's text field and Escape | widgets | R-CORE-4 | 3j, M |
| Pull-to-refresh | scroll view option | R-CORE-11 | 3k, M |
| Wheel picker with a haptic tick | widget | R-OFF-6 (the date and time pickers build on it) | 3l, L |
| Haptics port | core port, both hosts | R-OFF-10 (wraps it) | 3m, M |
| Disclosure group, page control, linear gauge, rating indicator | widgets | R-CORE-11 | 3n, S each |
| The navigator's push and back as look tokens | widgets | none | 3o, S |
| A button's loading state and destructive role | widget option | none | 3p, S |
| Tab bar minimize and search tab, native | host | R-IOS-10 | 4b, S each |
| Tooltips on the Mac | widgets, Apple host | R-DESK-1 | 5, S |
| Materials off in an inactive Mac window | core value, Apple host | none | 6a, S |
| Own bars' collapse, minimize and search; glass knob and thumb while held | widgets | R-IOS-11 | 6d, M |
| `GLASS_CLASSIC` and its own frosted bars | look package | R-OFF-16 | 6f, M |
| Mac-only components | widgets, one second-window host change for panels | R-DESK-5 | 8, XL |

Where each new widget lives follows D-SCOPE-17: pure composition of public items (chip, search field, segmented control, the pickers) goes in the team's opt-in packages (R-OFF-7, R-OFF-6); the controls that need core (switch, checkbox, radio, tabs, menus, sheet, pull-to-refresh) are R-CORE-11's core part. Every one of them meets the component contract in both looks, takes its shapes from `Controls`, and has its native twin (rule 17).

### 18.6 Cross-check against Flutter's Cupertino list

`docs/flutter-parity.md` has 11 rows of Cupertino widgets in its "Widgets: Material and Cupertino" group, and 6 more rows elsewhere name a Cupertino class beside others (the app widget, the scrollbar, context menus, the icon set, the adaptive constructors, page transitions). Three of those six are not components: the app widget is the `app!` line, the icon set is decision L9 (SF Symbols in native chrome), and the adaptive constructors are the per-platform look (5.5). Every other one maps to a row of 18.2 or 18.3, so the HIG list misses none of them: `CupertinoPageScaffold` and the navigation bars to Toolbars; `CupertinoTabScaffold` and `CupertinoTabBar` to Tab bars; `CupertinoButton` to Buttons; `CupertinoSwitch`, `CupertinoCheckbox`, `CupertinoRadio` to Toggles; `CupertinoSlider` and `CupertinoSlidingSegmentedControl` to Sliders and Segmented controls; `CupertinoTextField` and `CupertinoSearchTextField` to Text fields and Search fields; `CupertinoAlertDialog` and `CupertinoActionSheet` to Alerts and Action sheets; `CupertinoDatePicker`, `CupertinoPicker`, `CupertinoTimerPicker` to Pickers; `CupertinoActivityIndicator` to Progress indicators; `CupertinoListSection`, `CupertinoListTile`, `CupertinoFormSection` to Lists and tables; `CupertinoSliverRefreshControl` to pull-to-refresh (18.3); and, outside that group, `CupertinoContextMenu` to Context menus, `CupertinoScrollbar` to Scroll views, `CupertinoPageRoute` to the push transition (18.3). The HIG asks for more than Flutter's list holds: menus, pop-up and pull-down buttons, popovers, sheets with detents, sidebars, page controls, disclosure controls, steppers, gauges, the scroll edge effect, the tab bar's minimize and search, glass while a control is held, and the Mac-only set.
