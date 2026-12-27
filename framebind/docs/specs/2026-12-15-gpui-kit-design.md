# Framebind under gpui-kit on the desktop: design

**Revised 2026-12-15** after the first draft's review (C1 to C4, I1 to I9, minor findings) and the maintainer's answers in [D-SCOPE-30](../decisions.md#d-scope-30): gpui-kit on the desktop only, over Framebind's hosts, renderer and text.

- **Date:** 2026-12-15.
- **Status:** Draft for the maintainer, revised once, with the results of spike G1 (section 11.1). No code, no dependency. The decision is recorded ([D-SCOPE-30](../decisions.md#d-scope-30)); the questions in section 10 decide the remaining shape.
- **Decision it serves:** [D-SCOPE-30](../decisions.md#d-scope-30), which amends [D-SCOPE-01](../decisions.md#d-scope-01).
- **Amended 2026-12-18:** [D-SCOPE-31](../decisions.md#d-scope-31): Framebind builds its own desktop widgets too, so gpui-kit is the option for a desktop app until they cover its needs, not the desktop widget set. Section 1's reason (no widget set of this project's own on the desktop) no longer holds; the bridge's design is unchanged.
- **Reads with:** [`AGENTS.md`](../../AGENTS.md) (the four pillars, rules 3, 4, 7 to 9, 11, 17, guidelines 22 to 26 and 32), [`decisions.md`](../decisions.md) (D-SCOPE-01, D-SCOPE-13, D-SCOPE-29, D-SCOPE-30, D-DESKTOP-04 to 06, D-RENDER-27, D-OSS-17, D-OSS-20), [`architecture.md`](../architecture.md), [`host-contract.md`](../host-contract.md), [the Windows and Linux host spec](2026-12-11-windows-linux-hosts-design.md), and the earlier `gpui` notes in `.superpowers/sdd/2026-12-11-desktop-win-linux/gpui-reference.md` (read from `gpui`'s `main` on 2026-12-11, not from a release).

Every fact below is marked: "checked" with its source and commit (section 12), or "not checked". "gpui" here means Zed's `gpui` crate on crates.io.

## 1. The decision and why

**What the maintainer chose (D-SCOPE-30).** On the desktop (Mac, Windows, Linux), apps use gpui-kit's components (Longbridge's kit, Apache-2.0) through Zed's `gpui`, both as pinned crates.io dependencies. Under them run Framebind's desktop hosts, Framebind's renderer and `framebind-text`, which serve `gpui`'s platform seam (`Application::with_platform`). On Android and iOS, apps use Framebind's own components, which this project builds and maintains. gpui-kit is not used on phones.

**Why, on the desktop.** The maintainer's goal is ready-made desktop components, so that this project does not build and maintain a desktop widget set of its own ("i want to use readymade Gpui kit comptontes so in future we dont have to create and maintine new comptontes"). gpui-kit's README counts "75+ documented components and primitives"; the description of its styled crate, `gpui-component`, says "60+ desktop UI components" (checked, kit `1f65511c`). They include shadcn/ui-style forms, a dock layout, virtual tables, a code editor with Tree-sitter and LSP, Markdown and HTML views, charts, and AccessKit roles on the controls. What Framebind keeps under them:
- **Its security duties.** The host contract's duties on the desktop (D-DESKTOP-06 and its spec): the `ZeroOnFree` allocator, the logger that writes no message text, the panic hook, the timed clear of a sensitive clip inside `ClipPolicy`, the background rules (minimised, hidden, suspended or locked), keys to a TPM through CNG on Windows and to the Secret Service on Linux.
- **Its measured renderer.** One renderer (Vulkan, Metal, Direct3D 11) with rule 17's measures and the wipe rules of rule 8, instead of `gpui`'s three renderers.
- **One host stack.** The Mac, Windows and Linux hosts that Framebind builds anyway serve both front ends: Framebind's own (`framebind-core`) and `gpui`'s.

**What this spec does not argue any more.** The first draft argued for Android reach; that reason is gone (gpui-kit is not used on phones). The first draft's question 1 (whether "as GPUI Fast does" means option A) is answered: GPUI Fast is a fork of `gpui`, not a re-implementation (section 5), and D-SCOPE-30 rejects re-implementing `gpui`'s API.

**The option the maintainer rejected (decision 3 of D-SCOPE-30).** Shipping the desktop app first on `gpui`'s own desktop platforms, with Framebind adding only what it can without being the platform, was offered and declined ("No: wait for Framebind underneath"). Section 6.3 states its costs and gains as option D, compared with A1.

## 2. What gpui-kit needs from `gpui`

### 2.1 The kit and the `gpui` it pins

Read at gpui-kit commit `1f65511c` (2026-12-15), checked. The workspace pins `gpui = { version = "=0.3.0" }` with its default features on, `gpui_platform = "=0.3.0"` (default features off; features `font-kit`, `wayland`, `runtime_shaders`), `gpui_platform_apple`, `gpui_platform_web` and `gpui_sum_tree` at `=0.3.0`, and its own macro snapshot `gpui-pre-macros = "=0.3.16"`. GPUI Fast is the optional second engine: `gpui-fast = "0.1.23"`. Every kit crate selects one engine through a feature, `gpui-pre` (Zed's `gpui`, the default) or `gpui-fast`; `crates/base/src/lib.rs` aliases the chosen crate as `gpui`.

The workspace publishes eight crates, all `Apache-2.0` (checked):

| Crate | Package | What it is | Rust files | Lines |
| --- | --- | --- | ---: | ---: |
| `crates/kit` | `gpui-kit` 1.0.0 | The facade: `pub use ::gpui::*`, the layers by name, `init`, `open_window`, and `application` on desktop and web (section 2.3) | 70 | 30,967 |
| `crates/base` | `gpui-base` 1.0.0 | Behaviour without a visual language: inputs and the editor, popups, virtual lists, tables, calendars, panels, toasts | 289 | 185,039 |
| `crates/component` | `gpui-component` 1.0.0 | The styled library ("60+ desktop UI components") on base | 270 | 144,346 |
| `crates/component-macros` | `gpui-component-macros` 1.0.0 | Its procedural macros | 4 | 349 |
| `crates/assets` | `gpui-kit-assets` 1.0.0 | The default icons, embedded with `rust-embed` | 9 | 570 |
| `crates/fps` | `gpui-fps` 1.0.0 | A frame time, CPU, GPU and memory overlay | 16 | 3,551 |
| `crates/webview` | `gpui-webview` 1.0.0 | A web view through `wry` (the system's web engine) | 5 | 1,685 |
| `crates/shell` | `gpui-shell` 1.0.0 | "A scriptable application runtime for GPUI": JavaScript on QuickJS (the `quickjs-jit` package, `=0.14.1`, and `quickjs-jit-runtime`), a web view through `wry`; experimental | 218 | 120,197 |

D-SCOPE-30 takes every kit crate but `gpui-shell`, so `gpui-webview` and `gpui-fps` are in scope. `gpui-webview` shows web content through `wry` (the system's web engine, which runs JavaScript); its manifest depends on the `gpui-kit` facade, and on Linux on `gtk` 0.18, `gdkx11` and `x11` (checked). What its source does with the window handle is not checked (section 3.4, G2). D-SCOPE-01's reason includes "no TypeScript or JavaScript in the native clients"; question 3 asks the maintainer to confirm `gpui-webview` in scope given these facts.

**The kit's branches by operating system.** `gpui_base::is_mobile()` is `cfg!(any(target_os = "ios", target_os = "android"))`, false on every desktop target. The kit's desktop code branches by `target_os`, not by platform: on a Mac it takes its `macos` branches whatever platform runs under `gpui`, and some of them reach for the AppKit view behind the window (section 3.4). Checked.

### 2.2 The counts

Two counts, made for the first draft over four kit crates: `gpui-kit`, `gpui-base`, `gpui-component` and `gpui-shell` (480,549 lines). They include `gpui-shell`, now out of scope, and leave out `gpui-component-macros`, `gpui-kit-assets`, `gpui-fps` and `gpui-webview` (6,155 lines together). They are not recounted; they size the surface, as before.

**Names.** Every `gpui` name the kit imports (`use gpui::{...}`, nested groups flattened) or writes as a path (`gpui::X`, `gpui_kit::X`), placed by the `gpui` source file that declares it. 285 distinct names. "Files" is the number of kit files that use at least one name of the row.

| Area | Names | Files | Most used |
| --- | ---: | ---: | --- |
| `Styled` and style types | 42 | 386 | `Styled`, `Hsla`, `HighlightStyle`, `Background`, `TextAlign`, `hsla` |
| `App`, `Context`, `Entity`, `Window` | 39 | 595 | `Window`, `App`, `Context`, `TestAppContext`, `SharedString`, `Entity`, `AppContext` |
| Elements and `Render` | 39 | 517 | `IntoElement`, `div`, `AnyElement`, `ParentElement`, `Render`, `InteractiveElement`, `RenderOnce`, `Element` |
| Text system and text input | 32 | 70 | `FontWeight`, `Font`, `TextRun`, `ShapedLine`, `EntityInputHandler`, `LineLayout`, `FontId` |
| Platform types | 28 | 68 | `ClipboardItem`, `WindowOptions`, `WindowBounds`, `Image`, `CursorStyle`, `WindowAppearance` |
| Geometry | 25 | 444 | `px`, `Pixels`, `point`, `Bounds`, `size`, `Axis`, `rems` |
| Input events | 24 | 174 | `MouseButton`, `ClickEvent`, `MouseDownEvent`, `KeyDownEvent`, `ScrollDelta`, `TouchPhase` |
| Assets and images | 16 | 31 | `ImageSource`, `img`, `AssetSource`, `SharedUri`, `svg` |
| Actions and the keymap | 10 | 162 | `Modifiers`, `Keystroke`, `KeyBinding`, `Action`, `actions`, `KeyContext` |
| Animation | 8 | 13 | `AnimationExt`, `Animation`, `SpringConfig`, `SpringState` |
| Accessibility | 5 | 99 | `Role`, `A11ySubtreeBuilder`, `Toggled`, `AccessibleAction` |
| `Scene` and paint | 5 | 24 | `PathBuilder`, `Path`, `BorderStyle`, `TransformationMatrix` |
| Focus | 3 | 118 | `FocusHandle`, `Focusable`, `WeakFocusHandle` |
| Executors and async | 3 | 5 | `ForegroundExecutor`, `BackgroundExecutor`, `TaskExt` |
| Other (inspector, profiler, bench) | 6 | 51 | `InspectorElementId`, `WindowProfiler` |

**Methods.** Counted by grep over the same files:

| What | `gpui` has | The kit calls |
| --- | ---: | ---: |
| `Window` public methods (`window.rs`, `window/`) | 286 | 109 distinct, through `window.` |
| `App` and `Context` public methods (`app.rs`, `app/`) | 368 | 111 distinct, through `cx.` |
| Element builder methods in `elements/div.rs` | 151 | 87 distinct |
| `Styled` methods written out in `styled.rs` | 116 | 76 distinct |
| All `Styled` methods, written out and macro-made (`gpui_macros/src/styles.rs`) | not counted exactly | about 350 distinct names, 11,852 calls (an upper bound) |

| Use | Count |
| --- | ---: |
| `impl Render for` / `impl RenderOnce for` / `impl Element for` | 838 / 258 / 46 |
| `KeyBinding::new` / `.on_action(` / `key_context(` | 220 / 192 / 42 |
| `track_focus` | 290 |
| `TouchPhase`, `TouchEvent`, `PinchEvent`, `GestureEvent` | 474 |
| `EntityInputHandler` / `ElementInputHandler` | 15 / 17 |
| `cx.spawn` and `spawn_in` / `background_spawn` and `background_executor()` / `Timer` | 115 / 97 / 51 |
| `window.paint_*` calls | 93 |
| `canvas(` / `list(` and `uniform_list(` | 86 / 88 |
| `with_animation` and `AnimationExt` | 22 |
| `read_from_clipboard` and `write_to_clipboard` | 100 |
| `accesskit::` and `Role::` / `.role(` / `.aria_*(` | 518 / 205 / 230 |
| `SharedString` | 2,012 |

**Limits.** Names are placed by where `gpui` declares them; a kit item with a `gpui` item's name counts as `gpui`'s. Re-exports from other crates (`Task`, `Refineable`, `Result`) are not placed. A kit method with a `gpui` method's name counts. The macro row overlaps the row above it. The scripts were throwaway and are deleted.

### 2.3 The facade and what an app depends on

Checked (C1). The facade `gpui-kit` has default features `gpui-pre`, `component`, `assets`, `x11` and `web-threads`, and `gpui-pre` turns on `dep:gpui_platform`, which `crates/kit/Cargo.toml` declares for `cfg(not(any(target_os = "ios", target_os = "android")))`. So an app that depends on the facade with its defaults links `gpui_platform` on the Mac, Windows and Linux: `gpui`'s own macOS, Windows and Linux platforms, their renderers and their AccessKit adapters (`accesskit_macos` 0.26, `accesskit_windows` 0.34, `accesskit_unix` 0.22), beside Framebind's hosts. That is two windowing stacks in one binary. `gpui-base` and `gpui-component` name `gpui_platform` only as a dev-dependency.

Not every duplicate comes from the facade. `gpui` itself depends on `accesskit` 0.24 on every target, while Framebind pins `accesskit = "=0.25.2"`, so two AccessKit versions are in the graph with or without the facade. `gpui-base` depends on `ashpd` 0.13 on Linux (the desktop portal, over `zbus`), with or without the facade; Framebind's approved Linux adapter `accesskit_unix` also runs on `zbus` (D-DESKTOP-06). Whether the two `zbus` uses resolve to one version is not checked (G1). Framebind's `accesskit_windows` and `accesskit_unix` are approved (D-DESKTOP-06) and are in no manifest today (checked: `framebind/Cargo.toml` and `crates/*/Cargo.toml`).

**Recommendation.** A Framebind desktop app depends on `gpui`, `gpui-base`, `gpui-component` and `gpui-kit-assets` directly, not on the facade, and replaces what the facade gives:
- `gpui_kit::init` is `gpui_component::init` (the facade's body, with `component` on);
- `gpui_kit::open_window` wraps the view in `gpui_base::Root`: the app calls `cx.open_window` and builds the `Root` itself;
- `gpui_kit::application` is `gpui_platform::application`: the app calls `Application::with_platform` and `run_embedded` instead (section 3.2);
- `gpui_kit::assets::Assets` is `gpui_kit_assets::Assets`, passed to `with_assets`.

Beside it, ask Longbridge for a facade feature that leaves `gpui_platform` out (G24). G1 records `cargo tree` for each desktop target with and without the facade.

**Crates that bring the facade back.** `gpui-webview` depends on `gpui-kit` with default features off, and its own default feature `gpui-pre` turns on `gpui-kit/gpui-pre`, which enables `gpui_platform` (checked, `crates/webview/Cargo.toml`). So an app with `gpui-webview` links `gpui`'s desktop platforms again, whatever it does with the facade; avoiding that needs the facade feature asked of Longbridge, or leaving `gpui-webview` out (question 3). Whether `gpui-fps` depends on the facade is not checked (G1).

**Default features.** The kit's workspace names `gpui = "=0.3.0"` with default features on, so `gpui`'s defaults (`font-kit`, `wayland`, `x11`, `windows-manifest`) are on whenever a kit crate is in the graph, whatever `framebind-gpui` asks for. In the `gpui` crate itself, `font-kit`, `wayland` and `x11` are flags with no dependency of their own (`x11` enables an optional `scap` feature only), and `windows-manifest` adds the build dependency `embed-resource` (checked, `crates/gpui/Cargo.toml` at `v0.3.0`). That build script needs `llvm-rc` (or a Windows resource compiler) on the build machine, and fails without one (G1). The manifest it embeds sets per-monitor DPI awareness, the segment heap and Common Controls 6 in every app that links `gpui`; whether it clashes with an app's own manifest is not checked (G14).

## 3. `gpui`'s seams

Read at tag `v0.3.0` (commit `531fd5df`, 2026-12-09), the release gpui-kit pins. Checked unless marked.

### 3.1 Structure

| Crate | Rust files | Lines | What |
| --- | ---: | ---: | --- |
| `gpui` | 152 | 116,156 | The framework: app, entities, windows, elements, `Styled`, layout through `taffy` `=0.16.1`, text layout over a platform text system, scene, input dispatch, keymap, executors, AccessKit tree |
| `gpui_platform` | 9 | 5,359 | `current_platform()` per target |
| `gpui_platform_macos` | 13 | 12,392 | AppKit |
| `gpui_platform_windows` | 18 | 11,219 | Win32 |
| `gpui_platform_linux` | 28 | 17,729 | Wayland and X11 |
| `gpui_platform_apple` | 10 | 5,688 | What macOS and iOS share: the Metal renderer, the Metal atlas, Core Text, the keychain, the display link |
| `gpui_renderer_wgpu` | 6 | 7,279 | The `wgpu` 31 renderer and the `cosmic-text` text system |
| `gpui_renderer_d3d11` | 5 | 2,835 | Direct3D 11 |
| `gpui_scheduler` | 5 | 3,276 | Task scheduling |

The phone and web crates (`gpui_platform_ios`, `gpui_platform_web`) are out of scope. `gpui`'s `main` (commit `1d0324f0`, 2026-12-14) adds one crate, `gpui_visual_tests`. `gpui` depends on every target on `resvg` and `usvg` (SVG), `image` 0.25 with 15 formats (`bmp`, `dds`, `exr`, `ff`, `gif`, `hdr`, `ico`, `jpeg`, `png`, `pnm`, `qoi`, `tga`, `tiff`, `webp`, and `rayon`), `taffy`, `accesskit` 0.24, its own HTTP client crate and `log`.

`gpui` is pre-1.0 and says releases "can include breaking API changes" (README). Releases: 0.2.0 (2025-10-09), 0.2.1 (2025-10-14), 0.2.2 (2025-10-22), 0.3.0 (2026-12-09). Its `rust-toolchain.toml` pins Rust 1.100.0 and its README says it "tracks the latest stable release"; Framebind pins 1.100.1. A `gpui` upgrade can need a newer toolchain, a build change under rule 4.

### 3.2 The platform seam

An app hands `gpui` its platform with `Application::with_platform(platform: Rc<dyn Platform>)` (`app.rs` line 247); with it, `gpui`'s HTTP client is a null client until the app sets one with `Application::with_http_client` (`app.rs` lines 251 and 287).

**The run loop stays the host's (I3, checked).** `Application::run_embedded` (`app.rs` lines 336 to 357) is documented for "an embedder that drives the run loop itself": `Platform::run` calls the launch callback and returns, and `run_embedded` returns an `ApplicationHandle`, which keeps the app alive and lets the embedder re-enter it with `update` and `to_async`. `gpui_platform_web`'s `run` has this shape. So a Framebind host keeps its own loop (the Linux host's `poll` loop, the Win32 message loop, AppKit's run loop). A developer's code changes in two places: `with_platform` with Framebind's platform, and `run_embedded` instead of `run`, with the handle held by the host. Not one line, as the first draft said.

**The traits.** In `gpui/src/platform.rs` (4,351 lines). Counted by a script that walks each trait's braces and counts every `fn` item at its top level, `cfg`-gated ones included; "without a body" is what a platform has to write.

| Trait | Methods | With a default body | Without | What a Framebind platform implements |
| --- | ---: | ---: | ---: | --- |
| `Platform` | 83 | 28 | 55 | Executors, `run` and `quit`, displays, `open_window`, appearance, URLs, file prompts, menus, lifecycle, cursor, clipboard, credentials, keyboard layout |
| `PlatformWindow` | 110 | 67 | 43 | Bounds, scale, input callbacks, `on_request_frame`, `draw(&Scene)`, `schedule_frame` and `frame_waker` (default bodies), `sprite_atlas`, text input, AccessKit (`a11y_init`, `a11y_tree_update`), title, minimise, zoom, full screen; `HasWindowHandle` and `HasDisplayHandle` are supertraits. Its phone parts (`insets`, `set_back_handler`, `show_soft_keyboard`) have default bodies and stay at them on the desktop |
| `PlatformDisplay` | 6 | 2 | 4 | Id, bounds, visible bounds |
| `PlatformDispatcher` (`Send + Sync`) | 12 | 7 | 5 | `is_main_thread`, background `dispatch`, `dispatch_on_main_thread`, `dispatch_after`, `now` |
| `PlatformTextSystem` (`Send + Sync`) | 14 | 3 | 11 | Fonts, metrics, glyph for a char, advance, `layout_line`, raster bounds, `rasterize_glyph` |
| `PlatformAtlas` | 6 | 1 | 5 | `get_or_insert_with(key, build)`, `remove`, `remove_where`, `texture_bytes`, `take_glyphs_invalidated` |
| `InputHandler` | 18 | 10 | 8 | `gpui`'s side of text input, in UTF-16 ranges |

The first six traits leave 123 methods without a body (55 + 43 + 4 + 5 + 11 + 5); the first draft's "about 130" and its per-trait default counts did not reconcile and are replaced. `InputHandler` is implemented by `gpui`, not the platform. Two `#[doc(hidden)]` items help an atlas: `AtlasBackend` (3 methods: `insert`, `remove`, `texture_bytes`) and `AtlasState<Backend>`, which keeps the key-to-tile map and calls the backend; a platform can build its `PlatformAtlas` on them, but hidden items carry no promise between releases.

### 3.3 The renderer seam

A platform window draws a whole frame in `PlatformWindow::draw(&Scene)`. `Scene` (`scene.rs`, 1,475 lines) holds nine primitive kinds in a draw order, grouped into `PrimitiveBatch`es. Against Framebind's scene (`framebind-render/src/scene/mod.rs`: `Shadow`, `Quad`, `Picture`, `Line`, `Glyph`, `ColorGlyph`):

| `gpui` primitive | Its fields | Framebind today | Gap |
| --- | --- | --- | --- |
| `Quad` | bounds, `content_mask`, `background: Background`, `border_color`, per-corner `corner_radii`, per-side `border_widths`, `border_style` | `Quad`: bounds, per-corner radii, one fill, one border width and colour, a clip | Per-side border widths; dashed borders; non-solid backgrounds |
| `Shadow` | bounds, per-corner radii, blur, colour, `shape_bounds`, `shape_corner_radii`, `inset` | `Shadow`: bounds, one radius, blur, colour | Per-corner radii; inset shadows |
| `Underline` | bounds, colour, thickness, `wavy` | `Line` | Wavy underlines |
| `MonochromeSprite` | tile, bounds, colour, `transformation` | `Glyph` | Tiles from `gpui`'s atlas; transformed sprites |
| `SubpixelSprite` | as above | none | A Framebind platform answers no to `is_subpixel_rendering_supported` |
| `PolychromeSprite` | tile, bounds, opacity, `grayscale`, per-corner radii | `ColorGlyph`, `Picture` | Grayscale; radii on a sprite |
| `PaintedPath` | path tiles and curves, a `PathPaint`, even-odd fill | none; paths are in 0.1.0's drawing lane as atlas masks (D-SCOPE-29) | Paths |
| `PaintSurface` | a `CVPixelBuffer` | none | Video frames on Apple targets; out of scope |
| `PaintNativeView` | a native view's place | none | Native views; out of scope |

**How a platform reads the scene.** `Scene` has public vectors per kind and `Scene::batches()`, the iterator `gpui_renderer_wgpu` walks. A `PaintedPath`'s fields are private: a platform sees a path only through `tile_count` and `append_to`, which writes the path's `PathPaint`, curves and tiles, binned for `gpui`'s tile shader. So Framebind's path support starts from tiles and curves.

**A platform cannot read a non-solid paint in safe Rust (C3, checked).** `Background` (`color.rs` lines 779 to 787) is `#[repr(C)]` with `pub(crate)` fields (`tag`, `color_space`, `solid`, `gradient_angle_or_pattern_height`, `colors`) and a private `pad`, and its tag type `BackgroundTag` (`Solid`, `LinearGradient`, `PatternSlash`, `Checkerboard`; line 745) is `pub(crate)`. Its public reads are `as_solid()`, `is_transparent()` and `opacity()`. A quad's gradient or pattern, and a path's paint (`PathPaint.color` is a `Background`), are therefore opaque to a platform crate. `gpui`'s own renderers copy the `repr(C)` instance bytes to the GPU with `unsafe` (`wgpu_renderer.rs`, `instance_bytes`, line 1770). Routes:
- **A third upstream pull request** (recommendation 5): public read accessors on `Background` (kind, colour space, angle or pattern height, the two stops). G16 and G17 depend on it.
- **The fallback: serde.** `Background` derives `Serialize`, so a platform can serialise it into a small serializer of its own and read the fields by name. It needs no `unsafe` and no new dependency (`serde` is in the graph), and it costs: a serializer to write and test; field names that are private to `gpui` and can change in any release without notice (G22's upgrade task checks them); and per-quad work on the frame path. G1 built it: the tag, the colour space, the angle and both stops are read correctly, and one read costs 9 heap allocations and 299 ns in a release build, because `gpui` writes each colour as `"#rrggbbaa"` text, 8 bits a channel. The allocations are `gpui`'s, inside its `Serialize`, so kept buffers do not remove them. The bridge reads a gradient this way only until the accessors exist, and only when the quad's background changed since the last frame, so a steady frame reads none.
- Reading the bytes through `repr(C)` takes `unsafe` in `framebind-gpui` (rule 9 forbids it there) and is not proposed.

The clip matches: `gpui`'s `ContentMask` is an axis-aligned rectangle, as Framebind's clip is. Draw order: `gpui` sorts its primitives by `DrawOrder` across kinds, and Framebind's `Scene::place` keeps painter's order, so translating in `gpui`'s order gives the same picture.

**Who owns the atlas.** In `gpui` the platform owns the textures: `gpui` rasterises a glyph through `PlatformTextSystem::rasterize_glyph` (or an SVG through `resvg`, or decodes an image) and hands the bytes to `PlatformAtlas`. A Framebind platform keeps them in an atlas of its own, uploaded through the renderer's texture slots ([images spec](2026-12-12-images-design.md), section 3.1), and wipes a tile's pixels on removal and on drop (rule 8).

**Shaders.** `gpui`'s WGSL, Metal and HLSL are Apache-2.0. Copying them into a Framebind crate is copying source, which section 7.5 rules out.

### 3.4 Raw window handles (C2)

`PlatformWindow` has `HasWindowHandle` and `HasDisplayHandle` as supertraits, and `gpui::Window` implements `HasWindowHandle` (`window.rs` line 8607). Building a raw handle takes `unsafe`; answering `Err(HandleError::Unavailable)` takes none.

Checked, by `grep` for `as_raw()`, `raw_window_handle`, `HasWindowHandle` and `RawWindowHandle` over the in-scope crates: four files of `gpui-base` and `gpui-component` match a raw handle, plus `gpui-webview` and the facade's debug `driver`. The review's list also named `title_bar.rs`, `notification.rs`, `root.rs`, `scroll_bounce.rs` and `text_selection.rs`; the lines of theirs that matched call `gpui`'s `Window::window_handle()`, which returns `gpui`'s own `AnyWindowHandle` (`window.rs` line 3026), not a raw handle. Which kit code calls the four raw-handle functions below is not checked (G2).

| Site | What it does with the handle | Without one |
| --- | --- | --- |
| `base/src/input/base/native.rs` (macOS) | Takes the AppKit `NSView`, then once per process adds the protocol `NSTextContent` and the methods `contentType` and `setContentType:` to the view's class (`class_addProtocol`, `class_addMethod`), and sets the focused input's content type (`password`, `new-password`, `username`, `one-time-code`, `email` and the like, from `InputContentType`) so the system's autofill can offer a value | Returns early: no autofill hints |
| `base/src/macos_accessibility.rs` (macOS) | Takes the view's `NSWindow` and adds a method to the window's class that forwards `accessibilityHitTest:` to the content view | Returns early |
| `component/src/native_menu/macos.rs` | Takes the `NSView` to place an `NSMenu` popup | Returns `None`; what the menu then does is not checked |
| `component/src/native_menu/windows.rs` | Takes the `HWND` to show a Win32 popup menu; draws SVG icons into `HBITMAP`s with `resvg` | Returns `None`; not checked |
| `gpui-webview` (`linux.rs` matched `as_raw()`; `macos.rs` and `wry` not read) | Not checked: the source was grepped, not read. Its manifest says that with `gpui-fast` it hosts the native view in GPUI Fast's composition | Not checked |
| `kit/src/driver/` | The `driver` feature (debug builds, `GPUI_KIT_DRIVER` set): screenshots and recordings | Out of an app's release build |

Adding methods to the view's class changes every instance of that class: under real handles, the kit's code would change the Framebind host's own `NSView` class and `NSWindow` class at run time. Question 10 asks the maintainer to choose; G2 reads each use in full.

## 4. Framebind's side of the seam

**The desktop hosts today (I2, checked in the working tree on 2026-12-15).** `framebind-linux` and `framebind-windows` start through `framebind_host::app_config::start_declared_app` with an empty event loop: no window is drawn (`crates/framebind-linux/src/lib.rs`). The AppKit part of the Swift shell (`apple/FramebindHost/Sources/FramebindHost/macOS/`) exists uncommitted, with `HostApp`, `HostWindow`, `HostView` (a `CAMetalLayer`), `FrameDriver` and `DisplaySettings`, and `AGENTS.md` states that `scripts/build-apple.sh mac --check` presents frames of the gallery (not run here); pointer, scroll, keys, text input, the menu bar and accessibility are not handled there. Mac Catalyst is no stand-in: it is not a shipped platform (D-OSS-20), and it builds as `target_os = "ios"`, so the kit's `is_mobile()` is true there and it takes its phone branches.

**The hosts own a `framebind_core::App`.** `framebind-host`'s `HostCore` holds `pub app: App` (`framebind-host/src/host/mod.rs`, line 174). Under option A, `gpui`'s `App` drives the window and `framebind-core` is not used. A grep of `framebind-host/src` for `framebind_core` per module, outside tests: no use of core in `boundary`, `handles`, `mapped_file`, `page_lock`, `panic_hook`, `statistics`, `surface`, `thread_name`, `vsync_arm`, `zero_on_free`; core's types but not `App` in `utf16`, `clip_policy`, `accessibility_pacing`, `lab_property`, `plugin_native`, `render_thread` (a doc link only); tied to `App` in `host` (`HostCore`) and `app_config`. Whether each module of the first two groups serves a `gpui` front end as it is, is not checked beyond that grep. A `gpui` app needs a host core of its own, or a seam that lets one host drive either front end (G3, question 1).

**Two element trees, not one.** A kit app has `gpui`'s element tree; a Framebind app has core's. A window shows one or the other. Embedding one in the other needs its own spec.

**What a kit app gets from Framebind that `gpui`'s own desktop platforms do not give it.**

| | `gpui` 0.3.0's own platform | `gpui` on a Framebind host |
| --- | --- | --- |
| Mac | `gpui_platform_macos` (AppKit, Metal, Core Text, `accesskit_macos` 0.26) | The AppKit host (in progress), Framebind's Metal backend, `framebind-text`, the desktop duties |
| Windows | `gpui_platform_windows` (Win32, Direct3D 11, `accesskit_windows` 0.34) | The Windows host (paused, loop empty): TSF from the start, Vulkan and Direct3D 11, keys through CNG, the desktop duties |
| Linux | `gpui_platform_linux` (Wayland and X11, `wgpu`, `cosmic-text`, `accesskit_unix` 0.22) | The Linux host (paused, loop empty): text-input-v3 and Framebind's own XIM client, Vulkan, the Secret Service, the desktop duties |

What Framebind adds on the desktop is its security duties, its measured renderer and one host stack, not reach: `gpui`'s three desktop platforms are mature and Longbridge tests the kit on them.

## 5. GPUI Fast

Read at `longbridge/gpui-fast` commit `fc526503` (2026-12-14), checked.

- **What it is.** "GPUI with gpui-fast rendering and layout optimizations" (crates.io). A fork of `gpui`: every upstream directory is copied, and the fork's own code is in `crates/<crate>/src/fast/` (229 files, about 94,500 lines). It makes frames incremental: a view whose inputs did not change is not rendered, laid out, prepainted or painted again, and scrolled content is kept as cached GPU tiles (`docs/architecture.md`).
- **Licence.** Apache-2.0. No `NOTICE` file in `gpui`, GPUI Fast or gpui-kit.
- **How it follows `gpui`.** An upstream file it does not need to change stays byte for byte upstream's; the files it hooks carry small hooks that name `fast` (`docs/upstream-sync.md`, rule 2). The first draft's "copies byte for byte" was wrong for the hooked files. `UPSTREAM` records the upstream commit (`b0c463b3`) and the compatible release (`0.3.0`); `script/check-upstream` limits a hunk to 8 lines and a file to 40. 23 releases from 2026-10-06 to 2026-12-14 (0.1.23).
- **Its public additions (I4).** Its rule is "No new public API", with these listed exceptions (`docs/upstream-sync.md`, "Where our API differs from upstream's" and rule 5): `fast::dynamic_textures`; `WebPlatform::wgpu_context()` and `gpui_wgpu::wgpu_context()`; `Window::surface_clip`; `ShapedLine::paint_transformed`; `app_is_borrowed` (hidden); opaque `ViewElement` states; **`Scene.layers`** (`SceneLayers`) with the exports `LayerKey`, `TileCoord`, `LayerFrame`, `LayerContent`, `LAYER_TILE_TEXTURE_BASE`, `layer_tile_texture_id`, `layer_tile_id` and `decode_layer_tile`; **polychrome sprites whose texture index is at or above `LAYER_TILE_TEXTURE_BASE`**, which are references to the renderer's layer tiles, not atlas textures; **reserved ids from `0xF100_0000`** for rounded overflow groups, with a private wire format the renderers evaluate as a clip stack; **window composition**, where `PlatformWindow` gains `draw_composed`, `enable_window_composition`, `create_native_surface` and `set_composition_order` (with defaults), `Scene` gains `is_empty` and `replay_balanced`, and nine composition types are exported; and **`Background::is_opaque`**. The first draft listed five.
- **What it means here.** A Framebind platform under GPUI Fast has to draw layer tiles (the reserved polychrome sprites), evaluate the rounded-clip wire format, and answer the composition methods, on top of `gpui`'s seam. That is renderer work beyond A1's, so question 6 (GPUI Fast as a second engine) depends on it. GPUI Fast's speed claims are its own and are not measured here.

## 6. The options

### 6.1 Option A: Framebind as a `gpui` platform (decided)

`gpui` and gpui-kit stay unchanged, as crates.io dependencies. A new crate implements `gpui`'s platform traits over Framebind's desktop hosts, renderer and text, and an app hands it to `Application::with_platform` and starts with `run_embedded`. **A1**, decided by D-SCOPE-30: `gpui`'s `Scene` translated into Framebind's scene and drawn by Framebind's backends, with `framebind-text` as the text system; the gaps of section 3.3 become general primitives in `framebind-render`. **A2**: `gpui`'s `wgpu` renderer and `cosmic-text` on Framebind's hosts. D-SCOPE-30's Rejected line does not name A2; its Decision names Framebind's renderer and text as what serves `gpui`, which settles A1.

### 6.2 Option B: re-implement `gpui`'s public API (rejected by D-SCOPE-30)

Types and functions with `gpui`'s names and behaviour over `framebind-core`. The subset is large (section 2.2), behaviour has to match (`taffy` 0.16.1's layout, the three-phase element protocol, the dispatch tree, `TestAppContext`), and the kit names `gpui` only as the packages `gpui` and `gpui-fast`, so a re-implementation needs `[patch.crates-io]` under the name `gpui` (against rule 10) or a third engine feature in every kit crate.

### 6.3 Options C and D: other routes considered

- **(C1) A2 alone:** Framebind's hosts with `gpui`'s `wgpu` renderer and `cosmic-text`; a column of its own in section 6.4 because its costs differ. Not chosen (section 6.1).
- **(C3) gpui-kit as a reference for Framebind's own widgets** (behaviour and API studied, no code copied). It does not run kit apps; D-SCOPE-30 rejects it ("gpui-kit as a design reference only").
- **(D) gpui-kit on `gpui`'s own desktop platforms**, rejected by the maintainer (decision 3), below.

The first draft's C2 (a `gpui` Android platform with no Framebind in it) is out of scope with phones.

**Option D in detail.** The app ships on `gpui_platform`, as gpui-kit's examples do, and Framebind adds what it can without being the platform:
- **Can add:** the `ZeroOnFree` global allocator (an app sets `#[global_allocator]`; it zeroes every block Rust frees, `gpui`'s and the kit's included); a `log` logger that writes no message text; a panic hook that writes file and line only; key storage through Framebind's desktop key code (TPM through CNG, the Secret Service); a `gpui` `HttpClient` over the HTTPS plugin's desktop stack (`with_http_client`).
- **Cannot add without being the platform:** the host's window duties (the background rules, the timed clip clear inside `ClipPolicy` driven by a host timer, TSF and Framebind's XIM client, Framebind's checks of input from the OS), the wipe of atlas tiles on eviction (`gpui`'s atlases do not wipe; not checked line by line), Framebind's renderer and its rule 17 record, and one host stack: `gpui`'s platform is a second, unmeasured stack beside the hosts that Framebind's own apps use. Window protections reachable through a raw handle from `gpui`'s platform (for example screen-capture exclusion) take app-side `unsafe`; which ones are reachable is not checked.

### 6.4 Compared

| | A1: Framebind platform, renderer and text (decided) | D: `gpui`'s own desktop platforms (rejected) | B: API re-implemented (rejected) | C1: Framebind hosts, `gpui`'s renderer (not chosen) |
| --- | --- | --- | --- | --- |
| **What runs** | gpui-kit and `gpui` 0.3 apps, unchanged but for the start lines (section 3.2) | The same, unchanged | The re-implemented subset | As A1 |
| **Platforms** | The Mac, Windows and Linux as each Framebind host ships, first host per question 2 | The Mac, Windows and Linux at once | Wherever Framebind runs | As A1 |
| **Work** | About 28 to 30 tasks to the first desktop host (G0 to G24, section 8, with G6a and with G8 in three), then 7 for each further desktop OS; the hosts' own lanes not counted. An estimate from the task list, raised from 26 after G1 | About 5 tasks (allocator, logger, panic hook, keys, HTTP client); an estimate, not checked | About 90 to 120 tasks; an estimate from the first draft, not checked by a task list | About 18 to the first host (A1's 26 without G6, G7, G8a, G8b and G15 to G18); an estimate, not checked |
| **Time to first window** | After the first host draws windows with input (the Linux host's loop is empty; the AppKit host presents frames without input) and G4 to G14 | Days: the kit's examples run on `gpui`'s macOS platform today (not run here) | Long | After the first host and G4, G5, G9 to G14 |
| **Security** | The desktop duties of the host contract; atlas tiles wiped; `ZeroOnFree`; the logger; `gpui`'s limits stay (section 6.5) | `ZeroOnFree`, logger, panic hook and keys only; `gpui`'s platform owns windows, input, clipboard, atlases | Full control, at the cost of writing it | As A1, but `gpui`'s atlas holds glyph pixels and does not wipe on eviction (not checked line by line) |
| **Binary size** | `gpui` (no platform crates if the facade is left out), the kit, Framebind's host, renderer and text; two AccessKit versions. Measured on a Mac (G1, release, stripped): 17.8 MB for a stub with one kit page, 7.5 MB for the stub with `gpui` and no kit | `gpui` with `gpui_platform`: its three platforms' code for the target, its renderer and text stack; Framebind's allocator only. Measured on a Mac (G1): 16.7 MB for the same page | Framebind only | `gpui`'s `wgpu` stack and `cosmic-text` beside Framebind's host; larger than A1 by that stack. Not measured |
| **Efficiency** | One element tree per window; `gpui` rebuilds views each frame unless cached, so rule 11 binds the bridge only (question 4); no frame at rest is in reach (section 6.5). With the facade, `gpui_platform` adds a second windowing stack and its adapters (section 2.3) | `gpui`'s own pacing; the macOS display link pauses when idle | Rule 11 in full | As A1 |
| **Native feel** | Framebind's host behaviour (TSF, text-input-v3, XIM, physical key codes); the kit's look is shadcn-style | `gpui`'s platforms' behaviour, which Zed ships | As A1 | As A1 |
| **Developer-friendly** | `with_platform` and `run_embedded` instead of `application().run`; the kit's docs and tests work | No change at all | Every difference is a trap | As A1 |
| **Rule 17** | Kit pages on Framebind's platform, on `gpui`'s own platform, and against the native twin | `gpui`'s platform against the twin; nothing of Framebind's to measure | Against the twin | As A1 |
| **D-SCOPE-01** | Amended (D-SCOPE-30) | Amended further: the desktop leaves Framebind's hosts | Reversed in substance | As A1 |

D was rejected by the maintainer: it reaches a first window fastest and costs least, and it gives up the host duties, the measured renderer and one host stack that are the reason Framebind sits under the kit at all.

### 6.5 The pillars in more detail

**Security (pillar 1).**
- *Secret text.* `gpui`'s `TextInputConfiguration` has `autocorrect`, `autocapitalize`, `suggestions` and `input_action` and no secret field, so the platform cannot tell a password field from another through it. The kit's input defaults `autocorrect` and `suggestions` to false (`state.rs`, `text_input_configuration`, line 1686: "Keep assistance opt-in"), so assistance is off unless a field turns it on; the gap is that the platform cannot ask the OS for secure entry (macOS Secure Event Input, a TSF password scope, text-input-v3's `sensitive_data` hint). The masked input answers the IME with bullets (`state.rs` line 5539), keeps its value out of the clipboard (`state.rs` line 966), and withholds its accessibility text runs when masked (`a11y_text.rs` line 51). Two leads, not checked as a full answer: the kit's `InputContentType::Password` and `NewPassword` give the accessibility role `PasswordInput` and hide the value (`component/src/input/input.rs`, lines 50 to 120), so the bridge can read the role from the AccessKit tree; and on the Mac the kit sets the view's `contentType` to `password` (section 3.4).
- *Zeroize.* No manifest of `gpui` 0.3.0, GPUI Fast or gpui-kit names `zeroize`; it is in all three lock files as a transitive dependency. Framebind's `ZeroOnFree` allocator zeroes every block Rust frees, so the kit's freed strings are wiped; this holds only while it stays on: the desktop `app!`'s `zero_on_free = off` form turns it off (with a reason in `framebind-app.toml`). Live copies (the input's `Rope`, its undo history, shaped-line caches) stay until freed.
- *Logs and printed output.* `gpui` and the kit log through `log`. No crate of this repository sets a `log` logger today, so their lines go nowhere; the bridge sets one that writes no message text (rule 7), as G13's part. `println!`, `eprintln!` and the default panic hook bypass `log` (I7, counted by grep, checked): over the `src/` folders of `gpui-kit`, `gpui-base` and `gpui-component`, 46 grep matches of `println!(` and `eprintln!(` (comments, doc examples and string literals included) and none of `dbg!(`; nearly all are in test modules, comments or doc examples, and `highlighter.rs` line 4010 was not placed as test or not. Outside tests: `table/state.rs` line 3325 prints a table's cell count and render times from a measuring path; `input/base/element.rs` has an unused debug function that prints caret points; the facade's `driver` prints in its debug-only runtime. Over `gpui`, `gpui_util` and `gpui_scheduler`, 41 matches counted the same way and none of `dbg!(`; outside tests and benches: thread-borrow tracking when built with `TRACK_THREAD_BORROWS`, `gpui_util::measure` when `GPUI_MEASUREMENTS` is set, the inspector's "This element was created at" path on a click (`div.rs` line 2835), and a dead debug function in `taffy.rs`. None found prints user text; each was not read to its end. Neither tree installs a panic hook, so the host's hook decides what a panic prints.
- *Clipboard.* `ClipboardItem` has no sensitivity marker; the host's `ClipPolicy` cannot know a secret clip unless `gpui` gains one (G24).
- *Keys.* `Platform::write_credentials` and `read_credentials` are key handling under rule 4: on the Mac the Keychain, on Windows CNG with a TPM (DPAPI as the fallback), on Linux the Secret Service (D-DESKTOP-06, lane E7).
- *Network.* An app's own HTTP client, and `img` URIs fetched through `gpui`'s `HttpClient`, do not go through the HTTPS plugin. With `with_platform`, `gpui`'s client is a null client until the app sets one; a Framebind app sets one over the plugin's desktop stack or none.
- *Parsers of untrusted input inside the app.* `resvg` and `usvg` (a dependency of `gpui` on every target, and of `gpui-component` on Windows for its menu icons), `image` with its 15 formats, the kit's Markdown and HTML parsers, and Tree-sitter grammars written in C (optional `tree-sitter-*` features). Their input is what the app shows; none of them is fuzzed by Framebind.

**Efficiency (pillar 2).** A kit app has one element tree (`gpui`'s) and Framebind's renderer under it. `gpui`'s frame does layout with `taffy`, text layout and a repaint of the views it rebuilds; rule 11's first half (no UI-thread heap operations per steady frame) binds the bridge's own per-frame paths, not `gpui`'s (question 4). Rule 11's second half, no frame requested at rest (guideline 32), is in reach (I8, checked): `PlatformWindow::schedule_frame()` and `frame_waker()` let `gpui` ask the platform for a frame and wake an idle frame source (`window.rs` lines 2302, 2435 and 3371), and `gpui`'s macOS display link "pauses after any tick in which GPUI neither presented nor asked for another frame, so an idle window receives no callbacks" (`gpui_platform_apple/src/display_link.rs`). So a Framebind window arms its frame source (`vsync_arm`) only on `schedule_frame` or the waker, and a no-frame-at-rest test covers it. Binary size and memory are not measured: G1 measures a stub binary, G21 the kit pages.

**Native feel (pillar 3).** The desktop host's behaviour carries over: TSF on Windows, text-input-v3 on Wayland and Framebind's own XIM client on X11, physical key codes as USB HID usages, and "background" meaning minimised, hidden, suspended or a locked session, not focus loss (D-DESKTOP-06). The kit's look is its own (shadcn/ui style) on every OS.

**Developer-friendly (pillar 4).** A `gpui` developer keeps their code and changes the start lines; `framebind-desktop`'s `app!`, which writes `fn main`, gains a `gpui` form that does it (G14).

### 6.6 Rule 17

For a `gpui` app on Framebind, the feature is "a kit page on this desktop OS". The proposal (question 5):
1. Kit pages in a Framebind `gpui` demo app: a form page (inputs, select, checkbox, switch, buttons), a virtual table of 10,000 rows, and a Markdown view.
2. Measured three ways: on Framebind's platform; on `gpui`'s own platform for the same OS; against the native twin of the same pages: SwiftUI on the Mac (`twin-mac` exists), WinUI 3 in C# on Windows and GTK 4 with libadwaita on Linux (D-DESKTOP-05).
3. A "behind" whose trace places the cost in the bridge or Framebind's renderer is an open defect. A "behind" inside `gpui`'s or the kit's own code is recorded with its trace as an exception the maintainer accepts or rejects.
4. Each new renderer primitive (G15 to G18) gets its own twin page and measure, as every Framebind feature does, beside the kit pages.

## 7. The recommendation

1. **Option A1 on the desktop** (decided): Framebind is a `gpui` platform. `gpui` and the kit run unchanged as exact-pinned crates.io dependencies of one new crate, `framebind-gpui`; Framebind's renderer draws `gpui`'s scene; `framebind-text` is `gpui`'s text system; Framebind's desktop hosts run the window, input, text input, accessibility and the duties.
2. **The first host.** The rule is D-DESKTOP-06's: the Linux host first, unless the Mac host comes first under D-OSS-20. The Mac is the better first host for this work if the AppKit host stays in 0.1.0: it already presents frames, the development machine is a Mac, its twin (`twin-mac`) exists, and `gpui`'s macOS platform is the rule 17 baseline on the same machine. If the AppKit host leaves 0.1.0, Linux comes first (question 2). Windows comes last: its work waits for the Windows PC (D-DESKTOP-06).
3. **Timing** (decided): the spike (G0 to G3) now in its own session; the rest after 0.1.0. The Windows and Linux host lane resumes after G3.
4. **The renderer gaps become general primitives** in `framebind-render` (per-side and dashed borders, inset shadows, wavy underlines, transformed sprites, patterns), on top of D-SCOPE-28's arcs and linear gradients and D-SCOPE-29's paths and radial gradients. Framebind's own widgets can use them.
5. **Upstream requests.** Three pull requests to `zed-industries/gpui`: a secret flag in `TextInputConfiguration`, a sensitive marker on `ClipboardItem`, and public read accessors on `Background` (section 3.3). One request to Longbridge: a gpui-kit facade feature without `gpui_platform` (section 2.3). Until the `gpui` ones land, the limits are documented.
6. **Depend on the kit's crates directly**, not on the facade (section 2.3).
7. **No raw window handle in the spike and the first slice** (question 10).

### 7.1 Decisions to amend (I6)

Proposed wording; `decisions.md` is not edited by this spec.
- **D-SCOPE-01**, the Status line: "In force for Android and iOS and for Framebind's own API: Framebind is its own framework, not a fork of Zed's `gpui`. On the desktop only (the Mac, Windows and Linux), it also runs apps written for `gpui` and gpui-kit, as a `gpui` platform ([D-SCOPE-30](#d-scope-30))."
- **D-SCOPE-13**, the sentence "The aim on desktop is a batteries-included widget kit: a complete built-in widget set, since desktop apps expect one" becomes: "On the desktop the complete widget set is gpui-kit's (Longbridge's, third-party, Apache-2.0), on Zed's `gpui` with Framebind's hosts underneath ([D-SCOPE-30](#d-scope-30)); Framebind builds no desktop widget set of its own. The desktop parity map rates the kit on Framebind's platform."
- **D-OSS-20**, a new Status sentence: "Two widget sets reach the Mac: Framebind's own, which 0.1.0's AppKit host ships with the gallery, and gpui-kit's, through `framebind-gpui` after 0.1.0. The first-party desktop client uses gpui-kit's ([D-SCOPE-30](#d-scope-30)); whether 0.1.0 still ships the AppKit host is decided after the desktop spike."

### 7.2 Version policy

One `gpui` version and one gpui-kit version at a time, pinned exactly, in `framebind-gpui` and the demo app only. An upgrade is a task per `gpui` release (G22), never automatic; a toolchain bump it needs is asked for under rule 4. **AccessKit (I5, checked):** `gpui` 0.3.0 uses `accesskit` 0.24 with `accesskit_macos` 0.26, `accesskit_windows` 0.34 and `accesskit_unix` 0.22; `gpui`'s `main` (commit `bcf01c85`, 2026-12-14) uses 0.25.2 with 0.27.3, 0.35 and 0.24; Framebind pins `accesskit = "=0.25.2"` and adds its own desktop adapters (D-DESKTOP-06, not in a manifest today). `gpui` moves first: Framebind does not move off 0.25.2 for `gpui`; the bridge's accessibility (G12) uses the first `gpui` release on 0.25.2. Until then two `accesskit` versions build into an app (0.24 inside `gpui`, unused by the bridge) and the spike runs without accessibility (question 7).

### 7.3 Threads (I9)

`PlatformTextSystem` and `PlatformDispatcher` are `Send + Sync` (`platform.rs` lines 1624 and 1671, checked), while guideline 26 keeps the text painter on the UI thread, and `framebind-text`'s `TextPainter` and its shaper hold mutable state (caches, an atlas, scratch buffers; `layout/mod.rs` line 62). `framebind-gpui` does not share the painter: a kit app runs no `framebind-core`, so no painter of core's exists to share. The bridge owns its own shaping and rasterising instance (G8a's new API) behind a `Mutex`. Cost: a lock taken per `layout_line` and per `rasterize_glyph`, uncontended when `gpui` calls from the UI thread only, and a second set of shaping caches if any other `framebind-text` user runs in the same process. `FontData` holds its bytes in an `Arc<... + Send + Sync>` (`font/mod.rs` line 55, checked); the shaping and rasterising state is `Send` too (checked by the compiler in G1). The alternative, one shaper per calling thread, costs more memory and is not proposed.

### 7.4 Questions already answered

The first draft's questions 1 to 6 are answered by D-SCOPE-30: option A (1); every kit crate but `gpui-shell` (2); desktop only, phones keep Framebind's components (3); a spike now and the rest after 0.1.0 (4); Framebind's renderer, A1 (5); `framebind-text` (6).

The second round of questions (section 10, numbered as there) is answered too. **By the maintainer, 2026-12-15:**
- **(3) `gpui-webview` stays in scope** ("Keep it"). It needs the OS window behind the `gpui` window and, through its default feature, `gpui`'s own desktop platforms (section 2.3), so it is out of the first slice while answer (10) gives no window handle. It joins when a handle service and a build without `gpui_platform` exist, and after a security review of the pages and JavaScript it runs; the review is a task of its own after G2.
- **(4) An exception to rule 11 for `gpui`'s own per-frame work.** The bridge's own code allocates nothing on a steady frame; `gpui`'s and the kit's per-frame work is measured and reported. "No frame at rest" holds in full, with a test.
- **(8) The upstream requests** (three pull requests to `zed-industries/gpui`, one request to Longbridge) are allowed, from the maintainer's account, and the maintainer reads the exact text and code of each one before it is posted.
- **(10) No raw window handle for the spike and the first slice.** The features that need one do nothing until each is served by a host service.

**By the coordinator, on this spec's recommendations, 2026-12-15:** (1) one shared core or a second one is G3's design; (2) Linux first while its host is being built, the Mac first if 0.1.0 keeps its native Mac host (decided after the spike); (5) the three-way comparison; (6) GPUI Fast not now; (7) AccessKit 0.25.2, the spike may run without it, no kit app ships without it; (9) the decision wording of section 7.1; (11) the crate `framebind-gpui`, `MIT OR Apache-2.0`, a host-level crate; (13) one pinned version of `gpui` and gpui-kit at a time, an upgrade task per release.

**(12) and (14), the dependencies, by the maintainer after G1's report, 2026-12-15:** "i we not ship in your project folder , i dont want to downlaod 370 packges and not include in sdk". No `gpui` or gpui-kit package enters this repository, its lock files, `deny.toml` or the published crates. This repository gets the host seam alone (G3), which names no `gpui` type and adds no dependency. The bridge (G4 to G24) does not start here. The proposal for it is a repository of its own after 0.1.0, with its own lock file and licence list; an app that chooses gpui-kit downloads the packages when it builds, and no other app does. Asked about it, the maintainer: "we support gpui kit don's mean we not bundle them": gpui-kit is supported and not bundled, so the app that uses it adds it itself, and the bridge is kept apart from the SDK.

### 7.5 Licence, in detail

- `gpui`, GPUI Fast and gpui-kit are Apache-2.0. A dependency is allowed; copied code is not. `framebind-gpui` holds Framebind's own code only, under `MIT OR Apache-2.0`.
- No `NOTICE` file exists in the three trees at the commits read; G22 checks again each release.
- `gpui`'s shaders, its Scene-to-GPU code and its text system are not copied. Where Framebind needs the same result, it writes its own from the primitive's definition (D-RENDER-27).
- `deny.toml` does not change: the tree stays out of this repository (section 7.4, (12)). The bridge's own repository needs a list that allows the licences of section 11.1, and a desktop app that links the kit ships their notices.

## 8. A first task list

Each task gets its own short design or plan where it says so, under the usual rules (tests first, rules 3 and 4 asks). G-numbers are this spec's and replace the first draft's.

**Phase 0: spike and decisions (now, own session).**
- **G0.** Record the maintainer's answers to section 10, the amended wording of section 7.1, and the rule 3 answer for `gpui` and the kit crates (recorded: none of them enters this repository).
- **G1.** An off-screen spike in a scratch crate outside the workspace. Nothing enters the workspace.
  - Build and type-check `gpui` 0.3.0 with `gpui-base` and `gpui-component`, once with the facade and once without, against a stub `Platform` handed to `Application::with_platform` and started with `run_embedded`: built for `aarch64-apple-darwin`; for `x86_64-unknown-linux-gnu`, type-checked on the Mac and linked only on a Linux machine (no Linux linker is set up on the Mac); type-checked only for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` (no Windows build runs on the Mac; `embed-resource` under `windows-manifest` is noted if it fails).
  - Record `cargo tree` per target with and without the facade (two windowing stacks, the AccessKit versions, the `zbus` versions on Linux), `cargo deny check` against today's `deny.toml`, and the stub binary's release size.
  - An off-screen kit page: the stub's `PlatformWindow::draw(&Scene)` translates the scene (G6's first set, spike quality) into Framebind's scene, drawn by the CPU reference (`framebind-render`'s `testing::reference`) and, on the Mac, by the off-screen Metal renderer (`testing::metal`); the same page on `gpui`'s own macOS platform is rule 17's baseline picture and time.
  - Try the serde route of section 3.3 on one gradient quad.
  - A windowed spike waits for the first host to take input: the Linux host's loop, or the AppKit host's input.
- **G2.** Read each raw-handle use of section 3.4 to its end (and `gpui`'s own uses of `HasWindowHandle`, not checked): what it calls, which `unsafe`, which class or window it changes, and what the feature does with no handle. Input to question 10.
- **G3.** The host-seam design: how `framebind-host`, `framebind-linux`, `framebind-windows` and `framebind-apple`'s AppKit part run a front end that is not `framebind_core::App` (a trait the host core drives, or a second host core over the shared parts), with no change to Framebind's own apps, proved by the existing host tests. The Windows and Linux host lane resumes after it.

**Phase 1: the first desktop host, one kit page** (the host per question 2).
- **G4.** `framebind-gpui`: `Platform`, `PlatformDisplay`, `PlatformDispatcher` (main-thread work through the host's wake hook; background work on a named pool with a stated bound and an end, guideline 29; timers), the executors, `run` that returns for `run_embedded`.
- **G5.** `PlatformWindow` over the host: surface, scale, frames only on `schedule_frame` or the frame waker (no frame at rest, with its test), resize, visibility, appearance, title, minimise, zoom, full screen, decorations, and background as D-DESKTOP-06 defines it.
- **G6.** Scene translation, first set: quads (solid, per-corner radii, one border width), outer shadows, monochrome and polychrome sprites without transforms, the content mask as the clip, `gpui`'s draw order. Tests through the CPU reference.
- **G6a.** Blending and text weight. Framebind blends in linear light and `gpui` blends in sRGB space, so the same page shows lighter text (about 75% of `gpui`'s ink in G1) and small colour steps under translucent quads. Find the part the two rasterisers add, then choose with pictures: the proposal is sRGB-space blending for kit windows only, since the kit's themes are tuned for it. The maintainer picks the look.
- **G7.** `PlatformAtlas` over the renderer's texture slots, with pixels wiped on removal and on drop, and a test that counts it.
- **G8a.** In two tasks. New public API in `framebind-text` (rule 12): first, shaping a line with font runs, lookup by family, weight and style, and the metrics (the font's bounding box, which `gpui` culls text by; the advance by glyph id; raster bounds with no rasterising); second, rasterising one glyph to bytes outside `TextPainter`'s atlas with wipe rules, and a `Send` shaping instance (section 7.3).
- **G8b.** `PlatformTextSystem` over G8a behind one lock: fonts from the host's font collection, metrics, `layout_line`, raster bounds, `rasterize_glyph`, colour emoji.
- **G9.** Input: pointer and buttons, wheel and trackpad with phases, keys and modifiers as `Keystroke`s from physical key codes and the layout, the keyboard layout calls.
- **G10.** Text input: `gpui`'s `InputHandler` against the host's text input (NSTextInputClient on the Mac, TSF on Windows, text-input-v3 and the XIM client on Linux); `TextInputConfiguration`; the `PasswordInput` role as the secret signal where G2 and G23 confirm it; every copied string wiped.
- **G11.** Clipboard through the host, under `ClipPolicy` and its host timer.
- **G12.** Accessibility: `a11y_init` and `a11y_tree_update` into the host's AccessKit adapter, once `gpui` is on `accesskit` 0.25.2 (section 7.2).
- **G13.** Lifecycle and system state: hidden, minimised, suspended and locked; reduce motion; the wipe on background; the logger of section 6.5.
- **G14.** Packaging: a `gpui` form of `framebind-desktop`'s `app!` that writes `fn main` with `with_platform` and `run_embedded`; a demo app crate with the first kit page.

**Phase 2: renderer primitives** (in `framebind-render`, for every front end; each with its own rule 17 twin page and measure).
- **G15.** Per-side border widths and dashed borders; inset shadows and per-corner shadow radii.
- **G16.** Linear gradients through D-SCOPE-28's, and the two patterns; needs the `Background` accessors (section 3.3) or the serde fallback, which allocates on each read (G1).
- **G17.** Paths: from `append_to`'s tiles and curves to a coverage mask for D-SCOPE-29's path masks, nonzero and even-odd, with the path's paint (same dependency as G16).
- **G18.** Wavy underlines; transformed monochrome sprites; grayscale and corner radii on polychrome sprites.

**Phase 3: the kit on the first host.**
- **G19.** The kit's story pages: run each, list what draws wrong or fails, fix in the bridge or record it.
- **G20.** The desktop platform services: menus (the app menu and the kit's native menus, per question 10), file and folder prompts, open URL, reveal path, cursor styles, credentials (rule 4), notifications.

**Phase 4: the other desktop OSes.** For each: G5, G9, G10, G12, G14 and G20 for that host, and its G21 measure: 7 tasks each (the first draft said "about 8" and listed 6).

**Phase 5: measures, security checks, tracking.**
- **G21.** Rule 17 as section 6.6, per OS.
- **G22.** `scripts/check-gpui.sh`: build and test `framebind-gpui` against the pinned `gpui` and kit; one upgrade task per `gpui` release (trait diff, release notes, `Background`'s field names while the serde route is used, `NOTICE` and licences). No CI job: Framebind has no workflow files until the repository split.
- **G23.** Security tests: `free_spy` over a kit masked input; a no-log test over the bridge; a panic in a `gpui` callback caught at the boundary with no message printed; the masked input's accessibility node carries no value.
- **G24.** The upstream requests of recommendation 5.

## 9. Threat model

**What data the layer touches.**
- Everything a user types into a kit field: in the text input traffic the bridge relays, in the kit's `InputState` (a `ropey` `Rope` and its undo history), in `gpui`'s shaped-line caches, and in the clipboard.
- Glyph, SVG and image pixels in the bridge's atlas, secrets included where a field is revealed.
- The AccessKit tree: labels and values of every control. A masked input withholds its accessibility text runs (`a11y_text.rs` line 51, checked), and an input of content type `Password` or `NewPassword` exposes no value (`input.rs`, checked); whether every masked field sets one of them is not checked (G23).
- File paths, URLs and errors that `gpui`'s and the kit's `log` calls format; the printed output of section 6.5.
- Keys: `write_credentials` and `read_credentials` go to the OS's key store (Keychain, CNG with a TPM, the Secret Service) under rule 4, or answer an error.

**What stays wiped.**
- Every block Rust frees, `gpui`'s and the kit's included, through `ZeroOnFree`, while the app keeps it on (`zero_on_free = off` turns it off).
- The bridge's own copies: text input strings, clipboard strings, accessibility strings it builds (`zeroize`, rule 8).
- Atlas tiles on removal and when the atlas is dropped.
- *Not* wiped, and stated as limits: live text in the kit's `Rope` and undo history until freed; `gpui`'s caches until evicted and freed; strings in the OS's own text input and accessibility services.

**Trust boundaries.** Input from the OS is checked by the host (duty 6) before it reaches `gpui`. `gpui` and the kit are trusted code inside the app. Third-party `unsafe` runs in the app: the kit's run-time changes to AppKit classes and its Win32 menu calls when it gets a raw handle (section 3.4, question 10), and `wry`'s web engine under `gpui-webview` (question 3). Parsers of untrusted input run in the app's process: `resvg` and `usvg`, `image` with 15 formats, the kit's Markdown and HTML parsers, and Tree-sitter grammars in C. An app's own HTTP client and `img` URIs bypass the HTTPS plugin unless the app routes `gpui`'s client through it.

**How it fails.**
- A panic inside `gpui` or the kit on the UI thread is caught at the host's boundary (duty 7), prints file and line only through the host's hook, and ends the app: `gpui`'s state after an unwind is not trusted.
- A primitive the translation does not support draws its nearest supported form and counts one warning kind, never a panic; G19 lists each.
- A `Platform` method the host does not offer answers an error or does nothing, documented per method.
- A `gpui` release that changes a platform trait fails `framebind-gpui`'s build, not an app's run.
- The upstream gaps fail partly open: with no secret flag, the platform cannot ask the OS for secure entry for a kit field, though the kit turns text assistance off by default; a copied secret is not cleared on a timer.

## 10. Questions for the maintainer

Each has a recommended answer. "Was" gives the first draft's number. All are answered (section 7.4); the answer to (12) and (14) overrides the recommendation of (14) below.

1. **(was 7) How do Framebind's desktop hosts run Zed's `gpui` library beside Framebind's own apps?** The part of each host that runs an app's screens today knows only Framebind's own app type. The choice: one shared core that can run either kind of app, or a second core for `gpui` apps that reuses the shared parts. Recommended: decide in G3's design after reading both against the host tests. The Windows and Linux host lane resumes after it.
2. **(new) Which desktop host comes first for gpui-kit?** The rule is D-DESKTOP-06's (Linux first) unless the Mac host comes first under D-OSS-20. Recommended: the Mac first if 0.1.0 keeps the native Mac host, since that host already shows frames, the work machine is a Mac and the Mac twin exists; Linux first if it does not.
3. **(new) Do you confirm the kit's web view crate, `gpui-webview`, in scope?** Your decision took every kit crate but `gpui-shell`, which includes it. Facts found since: it shows web pages through the system's web engine (`wry`), which runs JavaScript; it brings back `gpui`'s own desktop platforms through the kit's facade (section 2.3); on Linux it adds GTK 3 libraries; and a web view needs the OS window behind the `gpui` window (question 10). D-SCOPE-01 keeps JavaScript out of the native clients. Recommended: take it out of scope with `gpui-shell` until an app needs a web view and a spec weighs it; until you answer, this spec treats it as in scope.
4. **(was 8) The speed rule (rule 11) for `gpui`'s own frame work.** Rule 11 asks for no memory allocation on a steady frame and no frame at rest. Recommended: a recorded exception for the first half: it binds the bridge's code, and `gpui`'s per-frame work is measured and reported, not refused. The second half holds in full: no frame at rest, through `schedule_frame` and the frame waker, with a test.
5. **(was 9) How kit pages are compared with native apps (rule 17).** Recommended: three ways per OS: Framebind under the kit, `gpui`'s own platform under the kit, and the native twin (SwiftUI on the Mac, WinUI 3 on Windows, GTK 4 on Linux). A slower result caused by Framebind's code is a defect to fix; one inside `gpui` or the kit is an exception the maintainer accepts or rejects, with its trace. Each new drawing primitive gets its own twin page.
6. **(was 13) Longbridge's faster fork, GPUI Fast, as a second engine.** It needs more drawing work from Framebind (layer tiles, a rounded-clip format, window composition). Recommended: not now; reconsider after Zed's `gpui` runs on the first host, with its own task list. Its speed claims are its own and not measured here.
7. **(was 11) Accessibility versions.** Zed's `gpui` 0.3.0 uses AccessKit 0.24; Framebind uses 0.25.2, which `gpui`'s development branch already uses. Recommended: Framebind stays on 0.25.2 and waits for the `gpui` release that carries it; the spike and the first slice may run without screen-reader support, and no kit app ships to users without it.
8. **(was 10) The security gaps in Zed's `gpui` library.** Recommended: open three pull requests to `zed-industries/gpui` (a secret flag for text input, a sensitive marker for the clipboard, public reads of a background's gradient and pattern), and ask Longbridge for a gpui-kit option without `gpui`'s own desktop platforms. Until they land: document the limits; use the kit's password role as the secret signal where G23 proves it; read gradients through the serde fallback only if G16 cannot wait; the host's logger writes no message text, `gpui`'s included.
9. **(was 14) The new wording of three decisions.** Recommended: the wording of section 7.1 for D-SCOPE-01 (desktop only), D-SCOPE-13 (the desktop widget set is gpui-kit's) and D-OSS-20 (two widget sets on the Mac; the first-party desktop client uses gpui-kit's).
10. **(was 18) Raw window handles.** Some kit features take the OS window behind a `gpui` window: on the Mac they change the host view's and window's classes at run time (autofill hints, an accessibility hit test, popup menus); on Windows they drive the window for popup menus. Choice: (a) give real handles, which puts `unsafe` in the host crates and lets third-party `unsafe` change Framebind's own view class and drive its window, listed in the threat model; or (b) give no handle, and those features do nothing. Recommended: (b) for the spike and the first slice, with `framebind-gpui` free of `unsafe`; then decide feature by feature after G2, preferring a host service (the host's own menus, its own autofill hint) over handing the raw view to the kit.
11. **(was 12) Where the connecting code lives, and under which licence.** The code that connects Zed's `gpui` library to Framebind is one new Rust package (crate). Recommended: `framebind-gpui`, `MIT OR Apache-2.0`, no copied code, outside the framework crates' graph (a host-level crate that uses host, render and text, and `gpui`; no framework crate depends on it); guideline 22 gains this one edge.
12. **(was 15) May the project take on these outside libraries?** Rule 3 asks for your yes before any new dependency. Recommended: `gpui = "=0.3.0"`, `gpui-base`, `gpui-component` and `gpui-kit-assets` at `=1.0.0`, in `framebind-gpui` and the demo app only, not the `gpui-kit` facade; `gpui`'s default features stay on, since the kit turns them on; yes after G1's licence and size report.
13. **(was 16) Version policy.** Recommended: section 7.2: one `gpui` and one gpui-kit version at a time, pinned exactly; an upgrade is a task per release, never automatic; a Rust toolchain bump it needs is asked for under rule 4.
14. **(was 17) Does the `gpui` code build with the framework's code, or apart from it?** Building it together makes every framework check also build Zed's `gpui` library and its 700 or more dependencies. In detail: a workspace member puts `gpui`'s tree into the root, `fuzz/` and `mobile/` locks, into `cargo deny`, and into every `--workspace` step of "Verify a change". Recommended: a workspace of its own (`framebind/gpui/`, as `fuzz/` is), with path dependencies on the host crates and its own lock and `deny.toml` run, until the maintainer decides otherwise after G1.

## 11. What was checked, and what was not

**Checked**, by reading source at the commits of section 12: gpui-kit's manifests, its eight published crates, the facade's features and its `gpui_platform` dependency, `init`, `open_window` and `application`; the kit's raw-handle sites and its `AnyWindowHandle` sites; `native.rs`'s class changes and the content types; the masked input towards the IME, the clipboard and accessibility (`state.rs` lines 966, 1686, 5539; `a11y_text.rs` line 51; `input.rs`); print macros in the kit and `gpui` (counted, sites listed); no panic hook in either tree; `zeroize` in the three locks and no manifest; `gpui` 0.3.0's crates and sizes, its manifest and default features, its platform traits (method counts by script), `AtlasBackend` and `AtlasState`, `with_platform`, `with_http_client`, `run_embedded` and `ApplicationHandle`, `Scene` and its fields, `Background`'s visibility, `PathPaint`, `schedule_frame` and `frame_waker`, the macOS display link's pause, `TextInputConfiguration`, `ClipboardItem`, AccessKit versions; `gpui` `main`'s AccessKit versions; GPUI Fast's README, `UPSTREAM`, licence, `docs/architecture.md` and `docs/upstream-sync.md`; Framebind's `HostCore`, its desktop hosts' state in the working tree, `framebind-text`'s `TextPainter` fields and `FontData`, its scene types, `deny.toml`, and the absence of desktop AccessKit adapters in its manifests.

**Not checked:** linking on Linux or Windows; memory of any `gpui` app (G21); whether the manifest `gpui` embeds clashes with an app's own (G14); what the kit's native menus and `gpui-webview` do with no handle (G2); whether every masked kit field carries the password role; each print site read to its end; `gpui`'s own `log` calls one by one; whether `gpui`'s atlases wipe on eviction; the exact set of style methods `gpui`'s macros make; gpui-kit's tests and examples. Apart from spike G1, nothing from the three repositories was built or run.

### 11.1 What spike G1 found (2026-12-15)

A scratch crate of about 1,500 lines, deleted after; its two pictures and notes are kept outside the repository. Base `f3fa961d`, `gpui` 0.3.0, kit crates 1.0.0.

- **It works off-screen.** An unmodified kit page (title, text input, checkbox, switch, two buttons, a table) runs on a platform written outside `gpui`'s repository, started with `with_platform` and `run_embedded`. No `pub(crate)` item was in the way. The traits have 124 required methods on a Mac.
- **Framebind draws the page.** 78 quads and 197 glyph and icon sprites. The CPU reference and the off-screen Metal renderer differ in 93 pixels by one step. Translating a warm scene allocates nothing. Against `gpui`'s own renderer the layout is the same; 8,000 of 1,147,999 pixels outside the text differ, 316 of them by more than 8 levels; the text is lighter (G6a).
- **The baseline picture** is `gpui`'s headless Metal renderer and Core Text under its test platform, not its Mac window.
- **Missing in Framebind for other kit pages,** by call sites in the kit: per-side borders with radii (58 for any per-side border), paths (34), linear gradients (24), transformed sprites (5), dashed borders (4), wavy underlines (4). Inset shadows and the two patterns have none.
- **Builds:** `aarch64-apple-darwin` built; both Linux targets type-check with no system library; `x86_64-pc-windows-msvc` type-checks only with a stand-in for `llvm-rc`; `aarch64-pc-windows-msvc` was not tried.
- **Packages:** 369 to 375 without the facade, with no C or C++ library; 380 to 518 with it. The facade brings `gpui_platform` on every target, `wgpu` on Linux and Direct3D 11 on Windows.
- **Licences:** `cargo deny check` refuses 11 crates of the tree without the facade: BSD-3-Clause (`encoding_rs`, `exr`, `lebe`, `tiny-skia`, `tiny-skia-path`), BSD-2-Clause (`arrayref`), 0BSD (`enum-iterator`, `enum-iterator-derive`), CC0-1.0 (`notify`), BSL-1.0 (`xxhash-rust`) and MPL-2.0 (`option-ext`, under a proc macro, so it is not in the app). The facade adds five more.
- **On Windows `PlatformWindow::get_raw_handle` is required** and returns an `HWND`. A null one type-checks, and nothing else in `gpui`, `gpui-base` or `gpui-component` calls it, so answer (10) holds.
- **`PlatformDispatcher` is `#[doc(hidden)]`** and described as not public API, though every platform implements it: the upgrade task (G22) reads it each release.
- **Not shown:** a window, real input, an input method, accessibility, or no frame at rest (the last was watched for about 100 ms only).

## 12. Sources

| Fact | Source | Commit or release read |
| --- | --- | --- |
| gpui-kit's crates, pins, features, facade, `is_mobile`, raw-handle sites, content types, masked input, print macros, `gpui-shell`'s QuickJS, `gpui-webview`'s manifest | https://github.com/longbridge/gpui-kit (`Cargo.toml`, `crates/*/Cargo.toml`, `crates/kit/src/lib.rs`, `crates/base/src/lib.rs`, `crates/base/src/macos_accessibility.rs`, `crates/base/src/input/base/native.rs`, `state.rs`, `a11y_text.rs`, `crates/component/src/native_menu/`, `crates/component/src/input/`, `README.md`) | `1f65511cbd03ed30a2345f102ba95f5f766e4e23` (2026-12-15) |
| `gpui`'s crates, sizes, manifest and features, traits, `with_platform`, `run_embedded`, `Scene`, `Background`, atlas, frame scheduling, display link, `TextInputConfiguration`, `ClipboardItem`, `accesskit` 0.24 and adapters, toolchain, print macros | https://github.com/zed-industries/gpui (`Cargo.toml`, `crates/gpui/Cargo.toml`, `crates/gpui/src/platform.rs`, `app.rs`, `scene.rs`, `color.rs`, `window.rs`, `crates/gpui_platform_apple/src/display_link.rs`, `crates/gpui_renderer_wgpu/src/wgpu_renderer.rs`, `README.md`, `RELEASE_NOTES.md`) | tag `v0.3.0`, `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` (2026-12-09) |
| `gpui` `main`: crate list | https://github.com/zed-industries/gpui (`Cargo.toml`) | `1d0324f0ad2f57579df13f097c7cf337ffb16bc5` (2026-12-14) |
| `gpui` `main`: `accesskit` 0.25.2, `accesskit_macos` 0.27.3, `accesskit_windows` 0.35, `accesskit_unix` 0.24 | https://github.com/zed-industries/gpui (`Cargo.toml`) | `bcf01c850af39599443207298e9d4623d6863056` (2026-12-14) |
| GPUI Fast: fork, rules, public additions, `UPSTREAM`, licence, retained frames, `fast/` size | https://github.com/longbridge/gpui-fast (`README.md`, `UPSTREAM`, `LICENSE`, `AGENTS.md`, `docs/architecture.md`, `docs/upstream-sync.md`) | `fc5265039ef17394ece7d34c9d9917cb9f531c87` (2026-12-14) |
| Release histories of `gpui`, `gpui-fast`, `gpui-pre`, `gpui-kit` | https://crates.io/api/v1/crates/gpui/versions, `.../gpui-fast/versions`, `.../gpui-pre/versions`, `.../gpui-kit` | read 2026-12-15 (first draft) |
| Framebind's `HostCore`, desktop hosts, AppKit shell, `TextPainter`, `FontData`, scene, `deny.toml`, lock, manifests | this repository: `crates/framebind-host/src/host/mod.rs`, `crates/framebind-linux/src/lib.rs`, `apple/FramebindHost/Sources/FramebindHost/macOS/`, `crates/framebind-text/src/layout/mod.rs`, `crates/framebind-text/src/font/mod.rs`, `crates/framebind-render/src/scene/mod.rs`, `deny.toml`, `Cargo.toml`, `Cargo.lock`, `AGENTS.md` | the working tree on 2026-12-15 |
