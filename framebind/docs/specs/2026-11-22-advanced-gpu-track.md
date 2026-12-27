# The advanced GPU track: optional GPU abilities for niche apps and games (design)

**Date:** 2026-11-22
**Status:** design, not approved, not built, not scheduled. Nothing in this track is planned before the core efficiency stages (stages 0 to 5 of [`2026-11-22-renderer-efficiency-design.md`](2026-11-22-renderer-efficiency-design.md), §7) and Android v1 (roadmap §5, phase 3) unless the maintainer says so. Only the public-API shape of §4.6 is something to decide before 0.1.0.
**Surfaces:** proposed new crates `framebind-gpu`, `framebind-gpu-build`, `framebind-game` and `framebind-gpu-raw`; small additive ports in `framebind-render`, `framebind-core` and the hosts, behind a Cargo feature that is off by default. iOS (Metal) and desktop in outline.
**Read first:** [`../../AGENTS.md`](../../AGENTS.md) (rules 7 to 9, 11, 17, 22 to 41, 53); [`../architecture.md`](../architecture.md) §2, §7, §8, §14; [`../decisions.md`](../decisions.md) D-SCOPE-23, D-RENDER-01 to D-RENDER-11, D-PLUGIN-15, D-IOS-17, D-SEC-07, D-SEC-08; [`../roadmap.md`](../roadmap.md) R-CORE-1, R-CORE-6, R-CORE-12, R-CORE-13, R-CORE-27, R-PKG-8, R-OFF-22, R-IOS-2, R-IOS-12; [`2026-11-19-security-hardening.md`](2026-11-19-security-hardening.md) §7 (the proposed `wipe_sensitive` and `Backend::purge`); [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) §3 (the Metal backend). Two specs of the same date are written beside this one and own their subjects: [`2026-11-22-renderer-efficiency-design.md`](2026-11-22-renderer-efficiency-design.md) (the core renderer's efficiency; its §10.1 proposes `RendererOptions` and `AppConfig::renderer`, and its §12 keeps room for three hooks this spec uses: a custom draw node, a render-target handle and a frame clock) and [`2026-11-22-gpu-feature-support.md`](2026-11-22-gpu-feature-support.md) (which Vulkan and Metal features the framework supports, and on which devices; not in the tree when this spec was written). This spec does not survey GPU features; where it needs one, it names the feature and leaves its support to that spec.

Paths are relative to `framebind/`. Every code name without a mark was read on 2026-11-22. **(proposed)** marks a name or behaviour that does not exist. **(to verify)** marks a platform fact this design relies on that no primary source read for this spec confirms. **Not confirmed** in a comparison cell means the claim was not checked against a primary source. Sources are listed in §13.

## Summary

1. **The principle.** Nothing in this track is in the default build of a core crate. An app that does not ask for it pays no app size, no memory and no attack surface. The ports the track needs in `framebind-render` and `framebind-core` sit behind one Cargo feature, `gpu-ext` (proposed), which no default build enables (§3).
2. **The packaging.** Four optional crates: `framebind-gpu` (app shaders, sprite and instance batches, app textures, render targets; safe Rust), `framebind-gpu-build` (a build-time helper that compiles an app's WGSL with naga), `framebind-game` (a fixed-step loop, an input queue and frame pacing), and `framebind-gpu-raw` (raw Vulkan and Metal handles for apps that bring their own renderer; the only crate of the track with `unsafe`) (§4).
3. **Four ports cover every item:** a custom draw node in the scene, a render-target handle, an external-image handle, and a frame clock; plus a device request for the raw path (§4.3, §4.4).
4. **Ranked verdicts** (§7): design now only the public-API shape that 0.1.0 freezes and the power rule; roadmap the custom draw node with app shaders, the custom GPU surface with raw device access, effects, the 2D game kit, data visualisation, video, 3D content and a protected-rendering probe; reject GPU text beyond the atlas and general GPU compute.
5. **The wrong tool** (§8): a full 3D game, an open-world or physics-heavy game, and anything that needs an editor and asset pipeline belong to a game engine. The realistic niche is apps whose UI is most of the app and whose GPU part is one region or one layer: charts, audio and data visualisers, photo filters, casual 2D games, and games that bring their own renderer and want Framebind's UI, text and accessibility on top.

## 1. Why a separate track

The maintainer (2026-11-22): keep these extras separate; they are advanced GPU things the framework can achieve for some niche app types and for games. Later the same day: niche apps and games want access to any GPU feature, for example ray tracing and DLSS on Windows.

Two facts set the frame:

- The framework's pillars, in order, are security, efficiency (memory, app size, CPU and battery over hours), and native feel (D-SCOPE-23). Its first user is a zero-knowledge vault app. That app needs none of this track.
- The renderer today is small on purpose. One render pass with one colour attachment, one sample and no depth (`vulkan/pipelines.rs`); five instanced pipelines (`Kind::Shadow`, `Quad`, `Line`, `Glyph`, `ColorGlyph`); a swapchain with `COLOR_ATTACHMENT` usage only and `FIFO` present (`vulkan/swapchain.rs`); one device extension, `VK_KHR_swapchain`, and one queue (`vulkan/device.rs`); a 4 MiB instance ring (`RING_BYTES`); no shader compiler in the app (D-RENDER-02). Every ability in this track adds something to that list. Adding it for every app would spend the pillars of apps that never use it.

So the track is opt-in by construction, and each part is judged on what it costs the apps that do not use it (it must be nothing) and what it costs the apps that do (it must be bounded, wiped and measured).

## 2. Goals and non-goals

### 2.1 Goals

1. An app that does not depend on a crate of this track builds to the same binary size and the same public API as today (§3.3 says how this is checked).
2. An app that opts in gets: its own fragment shaders on a widget; its own GPU content in a region or under the whole UI, with Framebind's UI composed on top; the pieces a 2D game needs; and, through the raw path, any Vulkan or Metal feature its device has, with its own `unsafe` code.
3. Every ability keeps the binding rules: no logging of content (rule 7), wiping (rule 8, guideline 37, part S), bounds with a named constant and a §14 row (guideline 36), hostile input checked (guideline 38), no frame at rest and no UI-thread heap operation per steady frame (rule 11), bounded GPU waits (D-RENDER-07).
4. Every ability has a native twin and a recorded comparison before it is done (rule 17).
5. The ports are backend-neutral, so the Metal backend (R-IOS-2) and the desktop hosts implement the same ports.

### 2.2 Non-goals

- A game engine: no scene graph, physics, audio, asset pipeline, editor or animation system (§8).
- Runtime shader compilation, and loading a shader from a file, the network or a plugin message. A shader is compiled when the app is built.
- A survey of GPU features and device support: [`2026-11-22-gpu-feature-support.md`](2026-11-22-gpu-feature-support.md).
- The core renderer's efficiency: [`2026-11-22-renderer-efficiency-design.md`](2026-11-22-renderer-efficiency-design.md).
- Changing the roadmap or the decisions. Where this spec proposes a change to an existing item (R-CORE-27, R-OFF-22), it is an open question in §11.

## 3. The principle: nothing in the default build

### 3.1 Statement

No code of this track is compiled into an app that did not ask for it. "Asked for it" means the app crate lists one of the track's crates as a dependency. That dependency turns on the `gpu-ext` feature (proposed) of `framebind-render` and `framebind-core`; nothing else does.

### 3.2 Why, pillar by pillar

- **Security.** Every port is a new way to put bytes on the GPU or read them back. A vault app gains nothing from them and would carry them as attack surface: more `unsafe` in `framebind-render`, more Vulkan entry points, more driver paths. Code that is not compiled cannot be reached.
- **Efficiency.** The size budget has about 0.16 MB left before SQLite and the crypto crates (roadmap S2). Pipelines, descriptor layouts and extensions are made at device creation; each costs memory and start-up time even when unused. A port that is compiled out costs nothing.
- **Native feel.** Unaffected for apps that do not opt in. For apps that do, the power rule (§6.9) keeps a costly effect from draining the battery, which a native app on the same phone would not do.

### 3.3 How "pays nothing" is checked

- The default build has no `gpu-ext` code: the scene, the backend and the core compile the same items as today. `docs/public-api/*.txt` for the default feature set is unchanged by the track; a second list per crate records the `gpu-ext` surface (proposed: `framebind-render.gpu-ext.txt`).
- The gallery's release APK size per phone (the figure `scripts/compare.sh` reads from `unzip -lv`) is recorded before and after the track lands and must not change (S2). (`scripts/check-size.sh` is the file-length limit, not a binary-size check.)
- `cargo test --workspace` runs twice in the verify list once the track exists: default features, and `--features gpu-ext` on the two crates.
- **Feature unification.** Cargo turns a feature on for every user of a crate in one build graph. An app's build graph is that app's own, so the feature reaches only apps that depend on a track crate. In this workspace, `cargo test --workspace` unifies features across members; the default-feature check runs per crate (`cargo test -p framebind-render`) so the workspace run cannot hide a leak.

### 3.4 What the ports cost when they are on

Turned on, the ports still create nothing until first use: no pipeline, descriptor set, target or extension exists until an app makes one. The one exception is the raw path's device request (§5.5), which acts at device creation because Vulkan offers no other moment.

## 4. Packaging and ports

### 4.1 The crates

| Crate (proposed) | Holds | Uses | `unsafe` |
| --- | --- | --- | --- |
| `framebind-gpu` | App fragment shaders on a widget; app pipelines from prebuilt shader packages; sprite and instance batches; app textures and atlases; render targets with depth and MSAA; app GPU buffers for large static data | `framebind-core` (with `gpu-ext`) | none: `#![forbid(unsafe_code)]` |
| `framebind-gpu-build` | A build-dependency helper: compiles an app's WGSL to SPIR-V (and later MSL), checks the interface contract, writes a `ShaderPackage` the app embeds | `naga` (already a build dependency of `framebind-render`) | none |
| `framebind-game` | A fixed-step loop beside the reactive UI, an input queue with timestamps, frame pacing and a high-refresh request | `framebind-core`, `framebind-gpu` | none |
| `framebind-gpu-raw` | The raw path: a device request at device creation; raw Vulkan handles (Vulkan targets) or Metal handles (Apple targets) handed to an app's renderer on the render thread | `framebind-render` (with `gpu-ext`); `ash` for Vulkan targets; `objc2-metal` for Apple targets (both already planned or present) | yes, as the boundary type layer; the app's own code also holds `unsafe` |

Names follow rule 10. A later crate for video (external images, §6.5) would be `framebind-video` (proposed); it is not part of the first set.

### 4.2 Crate edges and the rules

- Rule 22 says widget and plugin crates use core only. `framebind-gpu` and `framebind-game` keep that: they use `framebind-core`, which re-exports the port types it needs from `framebind-render` under `gpu-ext`.
- `framebind-gpu-raw` needs `framebind-render` directly, because it hands out backend objects. That is a new edge kind (a non-host crate using `framebind-render`) and a new entry in rule 9's list of crates with `unsafe`. Both are open questions (§11, Q3).
- Rule 23: the neutral ports name no platform type. `ash` and Metal types appear only in `framebind-gpu-raw`, per target (D-SCOPE-11).
- Rule 24: the core reaches the GPU only through `Backend`. Every port is a `Backend` extension with a default method, so a backend outside this crate still compiles.

### 4.3 The four ports

| Port (proposed) | In | What it is | Default-build cost |
| --- | --- | --- | --- |
| Custom draw node | `framebind-render` `Scene`, `framebind-core` `Painter` and `BuildCx` | A scene item that names an app pipeline, its bounds and clip, a bounded uniform block, up to a fixed count of app textures, and an optional instance range. It sits in painter's order like any other item and starts a layer by the same overlap rule as today (D-RENDER-04) | none (compiled out) |
| Render target | `framebind-render` | A handle to an offscreen colour image (optional depth, optional MSAA with resolve), drawn into before the main pass and sampled as a textured quad. Also the base of blur, masks and group effects (§6.7) | none |
| External image | `framebind-render` | A handle to an image the platform made (an Android `AHardwareBuffer`, an Apple `CVPixelBuffer`), sampled with a YCbCr conversion when needed (§6.5) | none |
| Frame clock | `framebind-core` | The frame's target present time and interval, and the last present's real time, read without allocating; the base of fixed-step loops and pacing (§6.3) | none |

The raw path adds one more port, the device request (§5.5), used only by `framebind-gpu-raw`.

The first three are the hooks the efficiency spec keeps room for (its §12), with the same meaning: the draw node is drawn at its place in paint order, takes a reserved sequence number when that spec's stage 3 (depth culling) is on, and counts as damaged every frame under its stage 4 (partial redraw) unless its painter reports otherwise. An app pipeline is therefore built for the main render pass as it is then (with or without stage 3's depth attachment), with depth writes off. This spec adds the uniform block, the textures, the instance input and the external image to those hooks.

### 4.4 Which item uses which port

| Item | Draw node | Render target | External image | Frame clock | Raw path |
| --- | --- | --- | --- | --- | --- |
| App fragment shaders (§6.1) | yes | for layer effects | | for time | |
| Custom GPU surface (§5) | mode 1 | mode 2 | | yes | mode 3 and raw |
| 2D game needs (§6.3) | sprites | | | yes | |
| 3D content (§6.4) | | yes (depth, MSAA) | | | or raw |
| Images and video (§6.5) | | | yes | for video timing | |
| Data visualisation (§6.6) | instances | | | | |
| Effects: blur, masks, blend (§6.7) | | yes | | | |
| Protected rendering (§6.8) | | | | | device features |
| Power rule (§6.9) | applies | applies | applies | applies | reported only |

Four ports and one device request cover all of it. That is the argument for building the ports once, in this order: draw node, frame clock, render target, external image.

### 4.5 The Metal backend

Each port has a Metal twin with no new idea in it: a custom pipeline is an `MTLRenderPipelineState` from the package's MSL; a render target is an `MTLTexture` with an optional depth texture (`MTLStorageModeMemoryless` for a transient depth or MSAA attachment on Apple GPUs, not confirmed for every iOS 16 device); an external image is a `CVPixelBuffer` through `CVMetalTextureCache`; the frame clock comes from `CADisplayLink`. The shader package carries MSL beside SPIR-V, which needs naga's `msl-out` feature (§11, Q4); the Metal backend itself needs it too (D-RENDER-02).

### 4.6 What 0.1.0 freezes, and so is designed now

The first public release (D-OSS-09) freezes public types that the ports touch. Changing them after 0.1.0 is a breaking change (D-API-12). These are the only parts of the track to decide before 0.1.0, and each is small:

1. **`Kind` is exhaustive** (`scene.rs`, listed in `docs/public-api/framebind-render.txt`). A new variant (`Custom`) breaks every outside `match`, including a backend outside the crate that matches on `Batch::kind`. Recommendation: mark it `#[non_exhaustive]` before 0.1.0. D-API-02 keeps seven host-facing enums exhaustive so a host must handle a new case; `Kind` is not on that list. The cost to an outside backend: it needs a wildcard arm, and a kind it does not know falls into it, so it skips (or refuses) a primitive it cannot draw instead of failing to compile.
2. **`FramePacket` has public fields and no constructor** (`backend.rs`). A new field (app uniform bytes, target work) breaks every literal. Recommendation: `#[non_exhaustive]` with a `const fn new` (D-API-03, D-API-10), in the same pre-1.0 change the efficiency spec proposes for `FrameStats` (its §16, question 4).
3. **`Backend` is a trait with two required methods.** New ports arrive as provided methods with defaults that refuse (`Unsupported`), so an outside backend still compiles.
4. **Backend creation takes no options.** `VulkanBackend::new_android` takes the window and its size and nothing else. The efficiency spec proposes `RendererOptions` (`#[non_exhaustive]`, `const fn new`), set through `AppConfig::renderer` (`AppConfig` is `#[non_exhaustive]` and built with `AppConfig::new`) and handed to the backend's constructor. Recommendation: the raw path's device request (§5.5) is one more optional field of that same struct (`RendererOptions::device_request`, proposed, present only with `gpu-ext`), not a second options type; it is empty in every app that does not opt in.

## 5. A custom GPU surface inside the UI

An app or a game draws its own GPU content into a region of the screen or under the whole screen, and Framebind's UI (a HUD, menus, dialogs, text, accessibility) is drawn on top.

### 5.1 Three ways to place it, and one rejected

| Mode (proposed) | How | Extra memory (14 MB per full-screen RGBA8 image on the test phone: architecture §7, `select.rs`) | Fits |
| --- | --- | --- | --- |
| 1. Node | The app's pipeline draws inside the framework's render pass, at the node's place in painter's order, through the custom draw node | none | 2D content with no depth: shader effects, sprites, plots |
| 2. Target | The app renders into a render target (its own passes, depth, MSAA), before the main pass; the framework draws the target as a textured quad in the region, clipped and in painter's order | one image of the region's size (a full-screen RGBA8 image is about 14 MB on the test phone, the figure `select.rs` gives for one swapchain image) plus depth and MSAA if asked | 3D in a card, a model viewer, a map view, a mini-game in a page |
| 3. Underlay | The app records its passes into the swapchain image first; the framework's UI pass then loads that image (load op `LOAD` instead of `CLEAR`) and draws the UI over it | none beyond what the app allocates | full-screen games with a Framebind HUD and menus |
| Rejected: a second layer | A separate `SurfaceView` or layer under a transparent UI window | a second set of swapchain images | breaks the one-surface design (`HostActivity` draws into the window's own surface to save graphics memory, architecture §7, "Surface handling"); two presents to keep in step |

Mode 3 is cheaper than mode 2 for full-screen content and is the mode a game uses. Modes 1 and 2 are elements in the tree: both scroll and clip with the UI and draw under later widgets; mode 3 cannot, because it draws before the whole UI. Mode 2 is the one of those that can use depth, MSAA and several passes. Mode 1 is the cheapest of all and the only mode that needs no backend objects in the app.

Mode 3 changes two things in the framework's frame while it is on, and only then: the UI pass loads the image instead of clearing it, and the root has no background, so the scene is not told a clear colour (`Scene::set_clear_color` is not called) and the rule that drops a quad in the clear colour over nothing stays off. Under the efficiency spec's stage 4 (partial redraw), a frame with an underlay is all damage.

Compose offers the same split: `AndroidExternalSurface` (a separate layer, which Android recommends for power) and `AndroidEmbeddedExternalSurface` (a child in the tree, which costs more bandwidth) (§13, [C3]). Framebind's mode 3 gets the separate layer's saving without a separate layer, because the app and the UI share one swapchain image.

### 5.2 Threads

- The app's GPU code runs on the render thread (`framebind-render`), inside the backend's frame, because that thread owns the device, the queue and the swapchain (architecture §2). The app hands a renderer object over once; it is `Send` (rule 26) and lives on the render thread until the backend drops.
- Each frame, the UI thread passes the renderer a small block of app bytes in the `FramePacket` (camera, time, game state digest), bounded by `MAX_APP_FRAME_BYTES` (proposed, 4 KiB). Larger data goes in app GPU buffers uploaded through the staging path, under their own bound (§6.6).
- The app's code on the render thread runs inside `catch_unwind` (guideline 53). A panic skips the app's part of that frame, reports one warning, and the UI still draws; a second panic in a row disables the app's renderer until the next surface.
- Game logic runs on the UI thread as a ticker (`framebind-game`), or on an app thread that sends results with `ui_channel` (rule 27). It never runs on the render thread.

### 5.3 Input

Input stays where it is today: the host delivers touches to the UI thread (`App::pointer`). A region in mode 1 or 2 is an element; it gets gestures like any element. A game in mode 3 places one full-screen element under the UI that takes the pointers the UI does not take, and `framebind-game` copies them, with their timestamps and the historical samples the host already passes, into a bounded input queue (`MAX_GAME_INPUT_EVENTS`, proposed, 256, oldest dropped at the bound). The game reads the queue at each fixed step.

### 5.4 Frame pacing and the render thread

- The frame clock (§6.3) gives the game the target present time; the game steps its simulation to it and interpolates.
- The surface asks for frames only while the game runs and the app is in the foreground. A paused game asks for none (rule 11, guideline 32). A test proves no frame at rest after `stop`, and no UI-thread heap operation per steady frame with a running loop (guideline 31).
- Present mode stays `FIFO`. A game that asks for lower latency may name `MAILBOX` as a preference in the device request's `present_mode` field (§5.5); the framework uses it only where the surface offers it (to verify on Android) and keeps `FIFO` otherwise. It is never a default.

### 5.5 The raw path: any GPU feature, in the app's own `unsafe` code

This answers the maintainer's request that niche apps and games reach any GPU feature, such as ray tracing or an upscaler like DLSS on Windows. Which features exist on which devices is the subject of [`2026-11-22-gpu-feature-support.md`](2026-11-22-gpu-feature-support.md); this section designs the mechanism.

**The safety boundary.** The raw path means `unsafe` code in the app's crate, outside the framework's guarantees. Framebind does not check what the app records, does not wipe what the app allocates, and cannot keep its own promises (no logging, wiping, bounded waits, no frame at rest) for the app's part. It keeps them for its own part. The path is never on for an app that did not opt in: it needs the `framebind-gpu-raw` dependency, its Cargo feature for the backend (`vulkan` or `metal`, proposed), and an explicit device request in the app's `app!` options. An app with none of these has none of this code (§3).

**Asking for device features and extensions.** The request (proposed `DeviceRequest`) is read before the instance and the device are made:

| Field (proposed) | Meaning |
| --- | --- |
| `min_api_version` | The Vulkan version the app's renderer needs (for example 1.2 for buffer device address); the framework asks for the newest the device has, as today (D-RENDER-08) |
| `instance_extensions`, `device_extensions` | Each name with `Required` or `Optional` |
| `features` | A callback that receives the physical device's supported feature chain and returns the features to enable, as a `pNext` chain the callback builds; the framework merges its own needs |
| `queues` | Extra queues the app wants (an async-compute queue), each `Required` or `Optional` |
| `swapchain_usage` | Extra swapchain image usage (`STORAGE`, `TRANSFER_DST`) for an upscaler or compute that writes the final image |
| `present_mode` | A preferred present mode (`MAILBOX`), used only where the surface offers it; `FIFO` otherwise |
| `query` | A callback that runs after the physical device is chosen and before the device is made, and may add names to the request. Upscaler SDKs need this: they report the extensions they need for a given instance and physical device |

The rules, in order:

1. **Validated.** Names are checked against `vkEnumerateInstanceExtensionProperties` and `vkEnumerateDeviceExtensionProperties`; features against `vkGetPhysicalDeviceFeatures2`. A name longer than `VK_MAX_EXTENSION_NAME_SIZE`, a duplicate, or more than `MAX_REQUESTED_EXTENSIONS` (proposed, 64) is refused with an error before any Vulkan call.
2. **Additive.** The framework's own needs are always enabled. A request can add, never remove or replace: extensions, features, queues and usage flags are added; the present mode is a preference the framework may decline; the surface format and colour space stay the framework's (`choose_format`).
3. **Fail-safe when absent.** A missing `Optional` item is left out and reported in the grant (proposed `DeviceGrant`). A missing `Required` item never fails the framework's device: the framework makes its own device without the request, the UI runs, and the app's renderer receives `Unavailable` with the list of what was missing, so the app shows its own fallback. Physical-device choice prefers a device that meets the request among those that meet the framework's own needs (today: Vulkan 1.1 with a queue that draws and presents), and never picks a device that fails the framework's needs.
4. **Recorded.** The grant is logged as names only, once, on the `Framebind` tag (no content, rule 7).

**What the app's renderer receives.** On Vulkan, on the render thread, once: `ash::Instance`, `ash::Device`, the `vk::PhysicalDevice`, the queue family index and the queue the framework uses, any extra queues granted, and the grant. Per frame: a primary command buffer in the recording state and outside any render pass, the target image (the swapchain image in mode 3, the render target in mode 2), its view, format, extent, current layout and the layout the app must leave it in, and the frame-in-flight index. On Metal: the `MTLDevice`, the `MTLCommandQueue`, the frame's `MTLCommandBuffer` and the drawable's or target's `MTLTexture` with its pixel format and size.

**Sharing the device with the framework's renderer.**

- *Threading.* Every call happens on the render thread, inside the framework's frame. The framework owns the queue; Vulkan requires queue submission to be externally synchronised, and one thread gives that. An app that runs its own thread on an extra queue it was granted owns that queue alone, and never touches the framework's queue from that thread.
- *Submission order.* By default the app records into the framework's command buffer, and the framework submits once: the app's work, then the UI pass. The app may submit separate command buffers on the shared queue only inside its per-frame call. Work on an extra queue joins the frame through a semaphore the app hands back; the framework adds it to its submit's wait list (bounded: `MAX_APP_WAIT_SEMAPHORES`, proposed, 4).
- *Synchronisation.* The app leaves the target in the stated layout with a barrier that makes its writes visible to the UI pass's colour attachment load. Fence waits stay bounded by `WAIT_TIMEOUT_NS` (D-RENDER-07); a frame whose app work does not finish in time is skipped like any other.
- *Device loss.* `VK_ERROR_DEVICE_LOST` from any submit ends the backend as today (`RenderError::Device`); the render thread stops and the host recreates. The app's renderer gets a lost call, then is dropped before the device; on the next device it is made again from the app's factory. Destruction order: `device_wait_idle`, the app renderer's drop, then the framework's own objects.
- *Purge and wipe.* The proposed `Backend::purge` (part S, G5) calls the app renderer's `wipe` before it presents the masked frame. The app decides what to wipe; the framework documents that it cannot check it.

**Third-party SDKs (upscalers and the like).** DLSS, FSR, XeSS and MetalFX plug in on the app's side. The framework links none of them and knows none of their names. The app adds the SDK to its own crate, uses `query` to add the extensions the SDK reports, asks for `STORAGE` swapchain usage if the SDK writes the final image, renders at a lower size into its render target, and records the SDK's evaluate call into the frame's command buffer with the target as input and the swapchain image as output. The SDK's licence and store terms are the app's to meet. MetalFX is a system framework on iOS 16 and later and macOS 13 and later ([M3]); DLSS is NVIDIA hardware on Windows and Linux (not confirmed for Linux).

**Desktop.** Windows and Linux use the same Vulkan path; the host differs, the raw path does not. macOS uses the Metal path. Desktop is planned after iOS (D-DESKTOP-01); nothing here changes that order.

## 6. The other items, one format each

Each item: what it is; who needs it; what others offer (sources in §13); what it needs in Vulkan and Metal; cost; risk; security effect; verdict.

### 6.1 Developer fragment shaders on a widget

- **What.** An app writes a fragment shader and applies it to a widget's area: a fill, a filter over the widget's own content, or a distortion.
- **Who.** Apps with a branded look, photo and video filters, loading and celebration effects, games' menus.
- **Others.**
  - *Flutter*: `FragmentProgram`, GLSL compiled when the app is built, listed in `pubspec.yaml`; float uniforms and `sampler2D`; no vertex shaders, no UBOs or SSBOs; an image-filter shader gets the input image and its size ([F1]).
  - *SwiftUI*: `colorEffect`, `distortionEffect`, `layerEffect` on iOS 17 and later, Metal `[[stitchable]]` functions through `ShaderLibrary`; `layerEffect` samples the view's own layer ([S1], [S2]).
  - *Android*: `RuntimeShader` in AGSL, API 33 and later, applied with `RenderEffect.createRuntimeShaderEffect` or as a paint shader; compiled at run time from a string ([A1], [A2]). Compose reaches it through `graphicsLayer { renderEffect }`.
  - *Game engines*: every engine has full shader authoring (Unity, Godot, Bevy; not confirmed per engine in this spec).
- **Shader language and compile path.** WGSL, compiled by naga in `framebind-gpu-build` when the app is built, to SPIR-V and later MSL, as the framework's own shaders are (D-RENDER-02). No compiler ships. Nothing compiles shader text at run time, and nothing loads a shader from a file, the network or a plugin message.
- **What a shader may read.** The fragment position in the node's own dp space and its size; the frame clock's time; a uniform block of at most `MAX_SHADER_UNIFORM_BYTES` (proposed, 256); at most `MAX_SHADER_TEXTURES` (proposed, 4) app textures; and, for a layer effect, the widget's own subtree rendered into a target (like SwiftUI's `layerEffect`). Never the backdrop behind the widget, and never another element's pixels.
- **Limits.** Fragment stage only; one entry point `fs_main`; a fixed vertex stage the framework provides; a maximum sample offset for distortion (like SwiftUI's `maxSampleOffset`); at most `MAX_APP_PIPELINES` (proposed, 32) per app. The package's interface (uniform size, texture count, entry point) is checked at build time by the helper and again at pipeline creation against a header the helper writes.
- **Vulkan.** One pipeline per app shader on the existing render pass (one sample, one colour attachment); push constants or a small uniform buffer per node from the ring. **Metal.** One `MTLRenderPipelineState` per shader; `setFragmentBytes` for uniforms.
- **Cost.** Per shader: one pipeline (tens of KB of driver memory, not measured). Per node: one draw and its uniforms. Layer effects add a target per effected widget, sized to the widget.
- **Risk.** A heavy shader on a large area costs fill rate on mobile GPUs; the power rule (§6.9) steps it down. Driver bugs per vendor. A shader that never ends hangs the GPU: the fence timeout skips frames and a device loss recreates the backend.
- **Security.** A shader is app-trusted code, like the app's Rust: the framework ships no compiler, and an API cannot stop an app that builds SPIR-V words by other means. What the framework guarantees is that a shader can read only what the app bound and the widget's own content. A layer effect over a subtree that holds a secret field draws that subtree without the effect (one rule: `InputKind::holds_secret`, rule 8), so no third-party shader reads secret pixels.
- **Native twin.** A Compose page with `RuntimeShader` (API 33; the test phone runs Android 16).
- **Verdict: roadmap**, first item of the track after Android v1. Its port shape (`Kind`, `FramePacket`) is part of §4.6, decided now.

### 6.2 The custom GPU surface

- **What.** An app or game draws its own GPU content in a region or under the whole screen, with Framebind's UI on top; designed in §5, with the raw path in §5.5.
- **Who.** Games with a HUD and menus, model and map viewers, visualisers, apps that bring a renderer from another project.
- **Others.**
  - *Compose*: `AndroidExternalSurface` (a separate layer behind the window, the lower-power choice) and `AndroidEmbeddedExternalSurface` (a child in the tree, more bandwidth) ([C3]); the app draws into the `Surface` with its own GL or Vulkan code.
  - *Flutter*: the `Texture` widget over a platform `SurfaceProducer` ([F2]); Flutter GPU, a preview low-level API for custom renderers in Dart and GLSL ([F3]).
  - *SwiftUI*: a `UIViewRepresentable` around an `MTKView` or a `CAMetalLayer` (not confirmed as Apple's recommended path).
  - *Game engines*: the reverse arrangement: the engine owns the surface, and UI is the engine's own (Unity UI Toolkit, Godot's Control nodes; not confirmed).
- **Vulkan and Metal.** §5.1 and §5.5: no new object for mode 1; a render target for mode 2; a `LOAD` UI pass for mode 3; raw handles for the raw path.
- **Cost.** Mode 1 and 3: none beyond what the app draws. Mode 2: one image the region's size (14 MB for a full screen on the test phone), plus depth and MSAA if asked. The UI on top costs what it costs today.
- **Risk.** Shared-device bugs in the raw path (wrong layout, missing barrier) show up as corrupt frames or device loss, which the framework recovers from but cannot prevent. Pacing differs per vendor.
- **Security.** Modes 1 and 2 keep every guarantee (bounded, wiped, purged). Mode 3 and the raw path are outside the framework's guarantees for the app's part (§5.5).
- **Native twin.** A Compose page with `AndroidExternalSurface` drawing the same content.
- **Verdict: roadmap**, after §6.1, because mode 1 is §6.1's node and modes 2 and 3 reuse its pipeline code. The raw path is the last part of it.

### 6.3 2D game needs

- **What.** Sprite batching from app-owned texture atlases, a fixed-step game loop beside the reactive UI, low-latency input, high refresh rates and frame pacing.
- **Who.** Casual 2D games (puzzle, card, arcade), game-like apps, interactive visualisations.
- **Others.**
  - *Android*: the Frame Pacing library (Swappy) in the Android Game Development Kit, for OpenGL and Vulkan, using `VK_GOOGLE_display_timing` where present ([A5], [A6]); `ANativeWindow_setFrameRate` (API 30) for the refresh rate (not confirmed in this spec; the frame-rate hint spec covers it). Compose has no game loop; `withFrameNanos` gives frame times (not confirmed).
  - *Flutter*: no built-in game loop; the Flame package (community) is used for 2D games (not confirmed). Flutter GPU is a low-level preview API with no stability promise ([F3]).
  - *SwiftUI*: SpriteKit, Apple's 2D engine, embedded with `SpriteView` (not confirmed).
  - *Game engines*: all of this, and more.
- **Sprite batching.** One pipeline like `glyph.wgsl`, sampling an app atlas instead of the glyph atlas: each sprite is one instance (position, size, atlas rectangle, tint, rotation). Batched by atlas, one draw per batch, as today's glyphs.
- **App atlases.** An app texture made from decoded pixels the app supplies (R-CORE-12's decoding interface, or raw RGBA from the app). Bounded: `MAX_APP_TEXTURES` (proposed, 64) and `MAX_APP_TEXTURE_BYTES` (proposed, 64 MiB, all app textures together), refused with the bytes handed back past the bound. Uploaded through the staging path, so the staging wipe (D-SEC-08) covers them.
- **The fixed-step loop.** `framebind-game` runs a ticker that steps the simulation at a fixed interval (default 1/60 s) with an accumulator, at most `MAX_STEPS_PER_FRAME` (proposed, 5) steps a frame so a stall does not spiral. Game state lives in plain Rust structs owned by the game, not in signals: a signal write costs about a dozen heap operations (architecture §3, "Cost facts"). The HUD reads a few signals the game updates at a low rate (score, lives), so the reactive UI does only HUD work.
- **Low-latency input.** The bounded input queue of §5.3, with the samples the host already batches. Android's unbuffered input dispatch is a Java `View` call (`requestUnbufferedDispatch`), so a game that wants it asks the host through a `PlatformRequest` (to verify that it helps on the test phone).
- **High refresh and pacing.** The frame-rate hint (R-CORE-1, [`2026-11-16-frame-rate-hint.md`](2026-11-16-frame-rate-hint.md)) asks for the panel's rate. Pacing follows Swappy's ideas without its code: present at a steady interval chosen from the display's modes, never faster than the GPU can sustain, and measure the real present time (`VK_GOOGLE_display_timing` where present, the Choreographer's frame time otherwise). Whether Swappy itself is worth its dependency is §11, Q5.
- **Vulkan and Metal.** Nothing beyond §6.1's node and app textures. **Cost.** One pipeline, the atlas images the game makes, and frames at the game's rate while it runs.
- **Risk.** Pacing on Android differs per vendor; measuring needs the phone. Battery: a game draws every frame; the power rule caps it.
- **Security.** Atlases are app content, wiped on eviction and by the purge, like glyph pixels.
- **Native twin.** A Compose page with a `Canvas` drawing the same sprites from `withFrameNanos`.
- **Verdict: roadmap**, after §6.1 and §6.2. It is mostly the frame clock plus a sprite pipeline.

### 6.4 3D content in a UI (model viewer, maps)

- **What.** A 3D model, a globe or a tilted map in a card or a page.
- **Who.** Shopping apps (product viewers), maps, education, a game's menu scene.
- **Others.** *Android*: SceneView and Filament (community and Google libraries; not confirmed in this spec). *SwiftUI*: `Model3D` and RealityKit (not confirmed for iOS outside visionOS). *Flutter*: Flutter Scene on Flutter GPU, a preview ([F3]). *Game engines*: their core job.
- **Vulkan.** A render target (mode 2) with a depth attachment and optional 4× MSAA with a resolve. On tile-based mobile GPUs, depth and MSAA attachments that are not stored can use lazily allocated memory (`VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT`), which costs little or no real memory (to verify on the test phone). Instancing is the framework's normal path. **Metal.** Memoryless depth and MSAA textures on Apple GPUs (not confirmed for every device of the iOS 16 floor).
- **Cost.** One colour image the region's size, plus depth and MSAA if they are not lazily allocated; the vertex and index buffers the app uploads, bounded like app textures.
- **Risk.** Everything above the GPU part (model loading, materials, lighting, camera control) is a 3D engine's work, and is out of scope (§8).
- **Security.** Model data is app data; buffers are wiped by the purge.
- **Verdict: roadmap**, low: render targets with depth and MSAA belong in `framebind-gpu`; the rest is an app's or a library's, through the target or the raw path.

### 6.5 Images and video

- **What.** Texture upload of decoded images; hardware buffers; YUV frames from a video decoder or the camera; external surfaces.
- **Who.** Every app with pictures (images are R-CORE-12, tier 1, and not part of this track); video players, camera previews and scanners (this track).
- **Others.** *Flutter*: the `Texture` widget shows a texture the platform side fills; on Android a plugin draws into a `SurfaceProducer`'s `Surface` ([F2]). *Compose*: `AndroidExternalSurface` with Media3's `PlayerSurface` ([C3]). *SwiftUI*: `VideoPlayer` and AVKit layers (not confirmed).
- **What is in the track.** Only the external-image port: an `AHardwareBuffer` imported with `VK_ANDROID_external_memory_android_hardware_buffer`, sampled through a `VkSamplerYcbcrConversion`; a buffer with no Vulkan equivalent format is used through an external format, and one conversion object serves every buffer of the same external format ([V3]). Frames come from the NDK's `AMediaCodec` and `AImageReader`, straight from Rust (D-PLUGIN-15). On Apple targets: a `CVPixelBuffer` through `CVMetalTextureCache` (not confirmed).
- **Cost.** One extension and a YCbCr sampler, made on first use. A pool of decoder images, bounded by `MAX_EXTERNAL_IMAGES` (proposed, 8).
- **Risk.** YCbCr conversion is an optional Vulkan 1.1 feature (`samplerYcbcrConversion`); support belongs to the feature spec. The roadmap places video on embedded native views (R-OFF-22 on R-PKG-8). The activity runs with hardware acceleration off (D-MEM-01), which R-PKG-8 already flags as a constraint for native views; the texture path avoids it. Which path wins is R-PKG-8's spike (§11, Q7).
- **Security.** The decoder is the platform's (D-RENDER-11). Hardware buffers belong to the platform's allocator and cannot be wiped by the app reliably; a secret video is out of scope, and the pool is released on purge.
- **Verdict: roadmap**, after R-CORE-12, decided together with R-PKG-8's spike.

### 6.6 Heavy data visualisation

- **What.** Plots of 100,000 points or more, live signals, heat maps.
- **Who.** Finance, health and fitness, audio, science and monitoring apps.
- **Others.** Compose and Flutter draw charts on their canvases (community libraries; not confirmed); SwiftUI has Swift Charts (not confirmed for very large series). Game engines are not used for this.
- **Vulkan.** Instanced points and line segments from an app GPU buffer, not from the per-frame ring: 100,000 points at 16 bytes is 1.6 MB, close to the 2 MiB per frame the ring has (`RING_BYTES` split over two frames), so large series live in app buffers uploaded once and changed by ranges. Optional compute pass (decimation to one point per pixel column) before the render pass. **Metal.** The same with `MTLBuffer` and a compute encoder.
- **Cost.** The buffer (bounded by `MAX_APP_BUFFER_BYTES`, proposed, 64 MiB); one draw per series.
- **Risk.** Low; it is the draw node with a bigger input.
- **Security.** App data; wiped by the purge.
- **Native twin.** A Compose `Canvas` drawing the same series.
- **Verdict: roadmap**, with §6.1 (same node, instance input). A chart package (roadmap §7, "Charts", on the canvas) uses it when it needs more than the canvas.

### 6.7 Effects: blur and glass, gradients, masks, blend modes

- **What.** Backdrop blur (frosted glass), blur of a widget's own content, richer gradients, masks (alpha or shape), blend modes.
- **Who.** iOS-style apps (D-IOS-17 step 3), media apps, polished brand screens.
- **Others.** *Compose*: `Modifier.blur`, API 31 and later, a no-op below ([C1], [C2]). *Flutter*: `BackdropFilter` and `ImageFilter.blur` (not confirmed in this spec). *SwiftUI*: materials, and `glassEffect` on iOS 26 and later ([S3], [S4]).
- **Gradients.** Linear and radial gradient fills are R-CORE-13 (core, in the quad primitive); they need no render target and are not part of this track.
- **Blur, masks and blend modes.** These need a render target: the subtree or the backdrop rendered to an image, then a blur (two separable passes at reduced size), then composited. That is R-CORE-27 (core, proposed, tier 3).
- **Does blur belong in core because of D-IOS-17?** In core code, yes; in the default build, no. Blur needs render targets inside the renderer, which no package can add (roadmap §2.2's test), so the code belongs to `framebind-render`. But D-IOS-17 step 3 is conditional ("only if steps 1 and 2 are not enough"), step 1 uses the system's own glass, and the first user's Android screens use no blur. So the blur code sits behind a Cargo feature (`effects`, proposed) of `framebind-render`, off by default, turned on by the iOS theme package if step 3 is ever taken, or by a core widget the day one needs it (§11, Q6).
- **Vulkan.** A target per effected region, sized down for blur; two pipelines. **Metal.** The same; Metal Performance Shaders' blur is an option (not confirmed for cost).
- **Cost.** One target per blurred region per frame in flight; a backdrop blur of a full-screen bar is about a quarter of a screen at half size, a few MB (to measure, R-CORE-27's done-when).
- **Risk.** Fill rate and bandwidth on mobile; a moving backdrop blurs every frame.
- **Security.** A backdrop blur reads pixels behind the widget, which may be secret. Rule: a backdrop sample excludes nothing by itself, so a backdrop effect is drawn only where no element holding a secret is under it; otherwise the effect falls back to a solid tint. The target is wiped by the purge and destroyed on lock.
- **Native twin.** Compose `Modifier.blur` (API 31).
- **Verdict: roadmap (core, R-CORE-27, behind `effects`).**

### 6.8 Protected rendering for secret screens

- **What.** Vulkan protected memory: images and a swapchain that unprotected GPU work and the CPU cannot read, shown through a protected display path. It is built for paid video (DRM).
- **Who.** In theory, a vault app's secret screens.
- **Others.** No UI framework uses it for UI (not confirmed). Android uses protected buffers for DRM video through `MediaCodec` and secure surfaces (not confirmed in this spec).
- **Vulkan.** `protectedMemory` is an optional Vulkan 1.1 feature; a protected swapchain needs `VK_KHR_surface_protected_capabilities` to know whether the surface allows `VK_SWAPCHAIN_CREATE_PROTECTED_BIT_KHR`, and not every window system has a protected display path ([V1], [V2]). Android support per device is not known (to verify); [V4] lists the extension's support in the Android GPU Inspector's table, which names no device and is not evidence of device support. **Metal.** No app-facing protected memory (not confirmed).
- **What it adds beside `FLAG_SECURE`.** `FLAG_SECURE`, which the host sets on the whole app (D-SEC-07), already keeps the window out of screenshots, screen recording and the app-switcher preview. Protected memory adds protection of the final images against a reader of GPU memory. It does not protect the path there: glyph pixels are made on the CPU, kept in the CPU atlas copy and pass through unprotected staging (D-SEC-08), because the CPU cannot write protected memory and the bytes reach it only through GPU copies from unprotected memory (to verify against the Vulkan specification's protected-memory rules). Part S's threat (c), a memory image of the process, still finds the CPU copies.
- **Cost.** A second swapchain kind, protected command buffers and a protected queue; the whole frame recorded twice in two modes, or every frame protected; unknown driver cost.
- **Risk.** High: rare in UI use, driver bugs, emulator and test gaps, no Metal twin.
- **Security.** Small gain, as above.
- **Verdict: roadmap as a probe only.** One read-only query on the test phone (with the maintainer's go-ahead, rule 16) of `protectedMemory` and the surface's protected capability, recorded in the feature spec. No design until a threat that `FLAG_SECURE` and part S do not cover needs it.

### 6.9 Power-aware rendering

- **What.** Costly effects step down under battery saver or thermal pressure, by a written rule; an app can opt out per effect.
- **Who.** Every app that uses this track.
- **Others.** Android's thermal API: `AThermal_getCurrentThermalStatus` (API 30) and `AThermal_getThermalHeadroom` (API 31), with a call at most once a second (one Google page says once every 10 s) ([A3], [A4]). Compose and Flutter do not step down effects by themselves (not confirmed). Games use ADPF to lower quality ([A4]).
- **Inputs.** `Env::power_saving` (exists); thermal status and the display rate (R-CORE-6, planned in core, read straight from the NDK, D-PLUGIN-15). This track adds no input; it adds the rule.
- **The rule (proposed), one table:**

| Effect | Power saving on, or thermal status "moderate" or higher | Thermal "severe" or higher |
| --- | --- | --- |
| Backdrop blur | half the blur size, updated at most 30 times a second | solid tint |
| App shader with time | time advances at 30 steps a second | time frozen |
| Game loop and custom surface | frame rate capped at 60 Hz | capped at 30 Hz |
| MSAA in a target | 4× becomes 2× | off |
| Layer effects | kept | drawn without the effect |

- **Opt-out.** Per effect, with a reason string in the app's code (`.power_exempt("...")`, proposed); the raw path's content is reported to the app (`Env` values) and not stepped by the framework, because the framework cannot change it.
- **Cost.** One memo per effect reading two `Env` values; no frame at rest.
- **Risk.** A wrong threshold makes effects flicker between levels; the rule holds a level for at least 10 s (hysteresis, like the frame-rate hint's).
- **Security.** None.
- **Verdict: design now** (the rule, in this spec); built with the first costly effect, in core with R-CORE-6.

### 6.10 GPU text beyond an atlas

- **What.** Glyphs drawn from signed or multi-channel distance fields, or straight from outlines on the GPU, so text scales and rotates without re-rasterising.
- **Who.** Maps (rotating labels), games, zooming canvases.
- **Others.** Compose, Flutter and SwiftUI draw UI text from rasterised glyphs (not confirmed per engine; Flutter's Impeller uses a glyph atlas, not confirmed). Game engines use distance-field text for in-world text (TextMeshPro in Unity, not confirmed).
- **Vulkan and Metal.** A distance-field atlas and one more glyph pipeline; or, for outlines, curve data in a storage buffer and a heavier fragment shader. Nothing beyond core 1.1 or base Metal.
- **Honest cost on mobile GPUs.** A distance field costs per-pixel math in every glyph's fragment shader where a coverage atlas costs one texture read; it blurs fine detail and hinting at small UI sizes, so UI text looks worse at 12 to 16 sp (inference from how fields store shape, not measured); a good field needs a generator (a dependency) and a larger texture per glyph at the sizes that matter. Outline rendering on the GPU (curve coverage per pixel) is heavier still in fragment work. The current atlas re-rasterises only on a new size, which UI text rarely asks for.
- **Risk.** Worse small text for every app if it replaced the atlas; a second text path to keep in step with shaping, colour emoji and secret handling.
- **Security.** A field atlas holds glyph shapes of shown text, a revealed secret among them, so it needs the same wipe as the grey atlas.
- **Verdict: reject for UI text.** For in-world text in a map or game, an app renders it through the draw node or the raw path with its own field generator.

### 6.11 GPU compute outside drawing

- **What.** General computation on the GPU (filters, simulation, machine learning) not tied to a frame.
- **Who.** Simulation, image processing and machine-learning apps.
- **Others.** Android offers Vulkan compute from the NDK; Apple offers Metal compute and Core ML (not confirmed for scope). Compose, Flutter and SwiftUI have no compute API of their own (not confirmed). Game engines expose compute shaders (not confirmed per engine).
- **Vulkan and Metal.** A compute pipeline and storage buffers; core in Vulkan 1.1 and in Metal.
- **Cost.** Pipelines and buffers per use; readback stalls when the CPU needs the result.
- **Risk.** Readback latency, thermal load, and driver differences in compute precision.
- **Security.** Data on the GPU cannot be wiped as reliably as CPU memory the framework owns; secrets never go there.
- **Where the GPU helps.** Large, parallel, regular work whose result stays on the GPU: particle steps, plot decimation (§6.6), image filters before display.
- **Where it does not.** Cryptography: the vault's key derivation (Argon2id) is memory-hard by design for CPUs, and moving secrets to GPU memory adds copies that cannot be wiped reliably and new side channels; nothing secret goes to the GPU for compute. Small or branchy work: JSON, layout, text shaping, search, a database. Anything whose result the CPU needs this frame: the readback waits a frame or more. Background work while the app is closed: the GPU belongs to the foreground app.
- **Verdict: reject** as a general API. Compute exists only inside drawing (a pass before the frame's render pass, through the draw node or the raw path). General compute is an app's choice through the raw path or another library.

## 7. The ranked track

Ranked by value to the realistic niche (§8) over cost, with the pillars as the tie-breaker. Nothing is scheduled before the core efficiency stages and Android v1.

| Rank | Item | Where | Verdict |
| --- | --- | --- | --- |
| 1 | The public-API shape 0.1.0 freezes: `Kind` non-exhaustive, a `FramePacket` constructor, provided `Backend` methods, a backend options struct (§4.6) | `framebind-render`, hosts | **Design now** (decide before 0.1.0; a few lines) |
| 2 | The power rule (§6.9) | core, with R-CORE-6 | **Design now**; built with the first costly effect |
| 3 | Custom draw node and app fragment shaders (§6.1), with `framebind-gpu-build` | `framebind-gpu` | Roadmap, first after Android v1 |
| 4 | Custom GPU surface, modes 1 to 3, frame clock (§5) | `framebind-gpu`, core | Roadmap |
| 5 | Raw device access (§5.5) | `framebind-gpu-raw` | Roadmap |
| 6 | Effects: render targets, blur, masks, blend modes (§6.7) | core, R-CORE-27, behind `effects` | Roadmap |
| 7 | 2D game kit: sprites, app atlases, fixed step, input queue, pacing (§6.3) | `framebind-game` | Roadmap |
| 8 | Data visualisation with instances and app buffers (§6.6) | `framebind-gpu` | Roadmap |
| 9 | External images and video (§6.5) | `framebind-video`, with R-PKG-8 | Roadmap, after R-CORE-12 |
| 10 | 3D content: depth and MSAA in targets (§6.4) | `framebind-gpu` | Roadmap, low |
| 11 | Protected rendering (§6.8) | feature spec | Roadmap as a read-only probe only |
| 12 | GPU text beyond the atlas (§6.10) | none | **Reject** for UI text |
| 13 | General GPU compute (§6.11) | none | **Reject** |

Why the raw path is not first: it gives the most power to the fewest apps, holds `unsafe` in the app, and rests on the backend options of rank 1 and the frame structure of rank 4. Why effects rank below the surface: R-CORE-27 already plans them as core work, and no screen of the first user needs them.

## 8. Where the framework is the wrong tool

- **A full 3D game.** It needs a scene graph, materials, lighting, skeletal animation, physics, audio, asset import and streaming, an editor and console ports. Unity, Unreal, Godot and Bevy do this; Framebind does not and does not plan to. The raw path lets such a game keep its renderer and use Framebind for menus, but a game made in an engine has the engine's UI already.
- **A physics- or simulation-heavy 2D game** with hundreds of moving bodies and a level editor: a 2D engine is the right tool.
- **GPU computing for its own sake** (§6.11).
- **Apps that need many embedded platform views** (web, maps from a vendor SDK, ads): R-PKG-8 decides how well those work; the GPU track does not help.

The realistic niche:

- Apps whose UI is most of the app and whose GPU part is one region or one layer: charts and dashboards, audio and data visualisers, photo and video filters, drawing apps, branded effects.
- Casual 2D games where menus, text, settings and accessibility are half the work: puzzle, card, word and arcade games.
- Games and tools that bring their own renderer and want Framebind's text, input, accessibility and native feel for the UI on top (mode 3 and the raw path).
- Security-minded apps that want an effect or a chart without giving up the framework's guarantees for the rest of the screen.

## 9. Security rules for every design in this track

1. **No content in logs** (rules 7, 37): shader names, uniform values, atlas pixels, game input and the raw path's data never reach a log; `Debug` of a holder prints lengths.
2. **Wiping** (rule 8, D-SEC-08, part S G1 and G5): anything that holds rendered pixels or app images (render targets, app atlases, layer-effect targets, staging bytes of app uploads) is bounded, wiped or destroyed by `Backend::purge` on background and lock, and wiped when evicted. External images are released on purge (§6.5). The raw path's resources get the app's `wipe` call, which the framework cannot check (§5.5).
3. **Bounds** (rules 36, 41): every new limit in this spec is a named constant with a stated behaviour at the bound and a row in architecture §14 when built: `MAX_SHADER_UNIFORM_BYTES`, `MAX_SHADER_TEXTURES`, `MAX_APP_PIPELINES`, `MAX_APP_TEXTURES`, `MAX_APP_TEXTURE_BYTES`, `MAX_APP_BUFFER_BYTES`, `MAX_APP_FRAME_BYTES`, `MAX_GAME_INPUT_EVENTS`, `MAX_STEPS_PER_FRAME`, `MAX_EXTERNAL_IMAGES`, `MAX_REQUESTED_EXTENSIONS`, `MAX_APP_WAIT_SEMAPHORES` (all proposed; values are first guesses, set by measurement).
4. **Hostile input** (rule 38, guideline 45): sizes, counts, texture dimensions and extension names from the app or the platform are checked before a Vulkan or Metal call; an image whose bytes are not `w × h × bytes_per_pixel` is refused and wiped, as the glyph atlas does.
5. **Secrets stay out of effects** (§6.1, §6.7): a layer effect or a backdrop sample never reads a region where an element holding a secret (`InputKind::holds_secret`) is drawn.
6. **Unsafe stays confined** (rule 9): only `framebind-gpu-raw` among the new crates, and the app's own crate when it uses the raw path.
7. **No compiler and no remote code:** shaders are compiled at the app's build; no shader text or SPIR-V comes from a file, the network or a plugin message.

## 10. How "done" is proven, when built

- Default-build checks of §3.3 pass (public-API lists unchanged, release `.so` size unchanged).
- Each port: a scene test, a heap-count test of a steady frame using it (rule 11, guideline 48), and a no-frame-at-rest test.
- Each bound: a negative test at the bound (guideline 69).
- Each item: its native twin page and a recorded comparison, release against release (rule 17), with the phone only when the maintainer says it is free.
- Metal: the same tests through the Metal backend, and golden images against Vulkan (R-DX-2).

## 11. Open questions, each with a recommendation

1. **Feature-gate the ports, or always compile them?** Recommendation: gate them behind `gpu-ext`, off by default; the default build then compiles none of the track, which is the principle. Cost: a second public-API list per crate and a second test run.
2. **Make `Kind` non-exhaustive, give `FramePacket` a constructor, and add a backend options struct before 0.1.0?** Recommendation: yes, all three; they cost a few lines now and save a breaking change later (§4.6).
3. **The crates `framebind-gpu`, `framebind-gpu-build`, `framebind-game`, `framebind-gpu-raw`, the edge from `framebind-gpu-raw` to `framebind-render`, and adding `framebind-gpu-raw` to rule 9's list of crates with `unsafe`?** Recommendation: yes for the names and the edge, recorded as a decision when the track starts; no crate is created before then.
4. **naga's `msl-out` feature on the existing workspace dependency.** Recommendation: yes, with the Metal backend (R-IOS-2), which needs it anyway; the track adds no second use.
5. **The Android Frame Pacing library (Swappy) as a dependency.** Recommendation: no for now. Build pacing on the Choreographer's frame time and `VK_GOOGLE_display_timing` first, measure against a Compose twin, and ask again only if the measurement reads behind.
6. **Blur in core, behind an `effects` feature, rather than in the default build (a change to how R-CORE-27 reads).** Recommendation: yes; turn it on only when D-IOS-17 step 3 is taken or a core widget needs blur.
7. **Video through the external-image port, or through embedded native views (R-OFF-22 on R-PKG-8)?** Recommendation: let R-PKG-8's spike measure both; this spec leans to the texture path because the activity runs with hardware acceleration off (D-MEM-01).
8. **The protected-memory probe on the test phone.** Recommendation: one read-only query, recorded in the feature spec, when the maintainer says the phone is free; no design work until a threat needs it.
9. **May an app that holds secrets use the raw path?** Recommendation: yes, it is the app's choice, documented as outside the framework's guarantees; the first-party app does not use it, and the framework's own part (its UI, `FLAG_SECURE`, its wipes) works the same with or without it.
10. **Backdrop and layer effects over secret fields.** Recommendation: the rule of §9 item 5 (fall back to no effect or a solid tint), decided by `InputKind::holds_secret` only.
11. **Schedule.** Recommendation: nothing in this track before the core efficiency stages (stages 0 to 5 of the efficiency spec) and Android v1, except the two "design now" items, which are decisions, not builds.
12. **Native twins where Compose has no equal** (the raw path, a game loop). Recommendation: a Compose `Canvas` and `withFrameNanos` twin for the 2D game kit; for the raw path, a recorded exception (the twin would be the same Vulkan code), with the frame cost of the UI layer on top measured against the same game without it.
13. **Dependencies.** None is added by this spec. Those a later stage may want, each to be asked first (rule 3): naga `msl-out` (Q4), Swappy (Q5), a distance-field glyph generator (not recommended, §6.10). Upscaler SDKs are the app's, never the framework's.

## 12. What this spec does not change

No code, no roadmap entry and no decision. The two sibling specs of 2026-11-22 own the renderer's efficiency and the GPU feature survey. R-CORE-12 (images), R-CORE-13 (gradients, paths), R-CORE-27 (offscreen layers and effects), R-CORE-6 (power inputs) and R-PKG-8 (embedded native views) keep their places; Q6 and Q7 propose how two of them read.

## 13. Sources

Searched on 2026-11-22. Each source below was read through a web search's summary of the official page named, not fetched in full; each claim in this spec is limited to what that summary states, and a claim with no row below says "not confirmed". The plan's first task fetches the pages that a verdict rests on ([V1], [V2], [V3], [A1], [C3]) before code relies on them.

- [A1] Android `RuntimeShader`, added in API 33: https://developer.android.com/reference/android/graphics/RuntimeShader
- [A2] Using AGSL in an Android app (`RenderEffect.createRuntimeShaderEffect`): https://developer.android.com/develop/ui/views/graphics/agsl/using-agsl
- [A3] NDK thermal reference (`AThermal_getCurrentThermalStatus` API 30, `AThermal_getThermalHeadroom` API 31): https://developer.android.com/ndk/reference/group/thermal
- [A4] ADPF Thermal API guide (polling interval): https://developer.android.com/games/optimize/adpf/thermal
- [A5] Android Frame Pacing library (Swappy): https://developer.android.com/games/sdk/frame-pacing
- [A6] Swappy for Vulkan reference (`VK_GOOGLE_display_timing`): https://developer.android.com/games/sdk/reference/frame-pacing/group/swappy-vk
- [C1] Compose `Modifier.blur` (API 31 and later): https://developer.android.com/reference/kotlin/androidx/compose/ui/draw/blur.modifier
- [C2] Compose `RenderEffect`: https://developer.android.com/reference/kotlin/androidx/compose/ui/graphics/RenderEffect
- [C3] Compose `AndroidExternalSurface` and `AndroidEmbeddedExternalSurface`: https://developer.android.com/reference/kotlin/androidx/compose/foundation/AndroidExternalSurface.composable and https://developer.android.com/reference/kotlin/androidx/compose/foundation/AndroidEmbeddedExternalSurface.composable
- [F1] Flutter, writing and using fragment shaders: https://docs.flutter.dev/ui/design/graphics/fragment-shaders
- [F2] Flutter, new APIs for Android plugins that render to a Surface (`SurfaceProducer`, `Texture`): https://docs.flutter.dev/release/breaking-changes/android-surface-plugins
- [F3] Getting started with Flutter GPU (a preview): https://flutter.dev/blog/getting-started-with-flutter-gpu
- [S1] SwiftUI `Shader` (iOS 17 and later): https://developer.apple.com/documentation/swiftui/shader
- [S2] SwiftUI `layerEffect(_:maxSampleOffset:isEnabled:)` and `ShaderLibrary`: https://developer.apple.com/documentation/swiftui/view/layereffect(_:maxsampleoffset:isenabled:) and https://developer.apple.com/documentation/swiftui/shaderlibrary
- [S3] SwiftUI `glassEffect(_:in:)`: https://developer.apple.com/documentation/swiftui/view/glasseffect(_:in:)
- [S4] Adopting Liquid Glass: https://developer.apple.com/documentation/technologyoverviews/adopting-liquid-glass
- [M3] MetalFX (iOS 16, macOS 13): https://developer.apple.com/documentation/metalfx
- [V1] Vulkan Guide, protected memory: https://docs.vulkan.org/guide/latest/protected.html
- [V2] `VK_KHR_surface_protected_capabilities`: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_surface_protected_capabilities.html
- [V3] `VK_ANDROID_external_memory_android_hardware_buffer`: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_ANDROID_external_memory_android_hardware_buffer.html
- [V4] Android GPU Inspector, Vulkan extensions table: https://developer.android.com/agi/vulkan-extensions
