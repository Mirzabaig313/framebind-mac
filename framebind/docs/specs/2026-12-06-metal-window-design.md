# Metal in a real window on the Mac, through Mac Catalyst (design)

**Date:** 2026-12-06 (written; revised twice the same day: the moves first and no test window, then the maintainer's answers on scrolling, rule 17, the font and the approvals)
**Status:** approved by the maintainer on 2026-12-06, with the approvals of rules 3 and 4 ("Approved by the maintainer (2026-12-06)" and "Approved later the same day"). The plan is `docs/plans/2026-12-06-metal-window.md`. Names (the maintainer, 2026-12-07): what the iOS host and the later macOS host share is named `apple`, not `ios`: the Swift folder `apple/`, the crates `framebind-apple` and `framebind-gallery-apple`, the scripts `build-apple.sh` and `compare-apple.sh`, and the twin `benchmarks/apple-swiftui`; `framebind-host` (shared with Android) keeps its name, and the decision ids D-IOS-* stay.
**Surfaces:** a pure move out of `crates/framebind-android` into a new `crates/framebind-host`; a pure move out of `crates/framebind-render/src/vulkan/` into neutral modules of `framebind-render`; the Metal layer backend in `crates/framebind-render/src/metal.rs` and `src/metal/`; new crates `crates/framebind-apple` and `crates/framebind-gallery-apple`; a new folder `apple/`; a new script `scripts/build-apple.sh` with its test; a scroll input event in `framebind-core` with its handling in `framebind-widgets`' scroll views, and the iOS fling curve; a SwiftUI twin in `benchmarks/apple-swiftui` and a recorded comparison; the root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`. Android behaviour unchanged.
**Decision label (proposed):** D-IOS-18 for the slice and its order; D-RENDER-25 for the layer backend. `docs/decisions.md` ends at D-RENDER-23 and D-IOS-17, and the scene-set design of the same day ([`2026-12-06-metal-scene-set-design.md`](2026-12-06-metal-scene-set-design.md)) proposes D-RENDER-24.
**Read first:** [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) (all of it, with the correction block at the head of its §3); [`2026-12-05-metal-backend-slice-1-design.md`](2026-12-05-metal-backend-slice-1-design.md) (§4.2, §8 item 9, the amendment) and its plan's "Execution notes"; D-RENDER-23, D-IOS-01 to D-IOS-16 and D-SCOPE-11 in `docs/decisions.md`; [`../host-contract.md`](../host-contract.md).

Paths are relative to `framebind/`. "iOS design §n" is the iOS host design, "slice 1" the first Metal slice's design. **(to verify)** marks a fact the builder checks on this Mac before code relies on it; section 11 lists them all.

## 1. Intent and the why

The maintainer (2026-12-06) asked for slice B of the Metal work: Metal in a real window on the Mac, through Mac Catalyst, with the gallery running and scrollable. That is the iOS design's milestones I2 (the gallery's home screen in a Catalyst window), I3 (frame driver, deadlines, resize, an animation stepping) and I4 (mouse and trackpad stand in for touch: the List scrolls, pages open and close), on the Mac only.

The first draft put a throwaway test window before the moves, because the other Claude session (`claude2`) was editing the files the moves touch. claude2 has finished and committed its work, so the maintainer chose the iOS design's own order (2026-12-06):

1. the shared host code out of `framebind-android` into `framebind-host` (I0), a pure-move commit;
2. the neutral move of the shared renderer pieces out of `vulkan/`, a pure-move commit;
3. the `CAMetalLayer` backend;
4. the iOS host crates, the C ABI and the Catalyst shell, with the real gallery home screen (I2);
5. frames, deadlines and resize (I3);
6. mouse scrolling and pages (I4), with wheel and two-finger trackpad scrolling and the iOS fling curve (the maintainer, 2026-12-06);
7. a SwiftUI twin of the gallery's Home and List pages;
8. a measured comparison of the gallery against the twin on Catalyst, release against release (rule 17 in full, the maintainer, 2026-12-06).

No test window and no throwaway frame driver are built.

## 2. Constraints

1. **The moves run on quiet files.** claude2 stays out of `crates/framebind-android/` and `crates/framebind-render/src/vulkan/` while steps 1 and 2 run; the maintainer arranges it when the plan reaches them. The shared docs are free: each step updates the docs it changes in the same change (guidelines 36 and 42).
2. **Order with the scene-set slice (the coordinator's call, 2026-12-06).** The scene-set slice lands first in the Metal code, since both slices edit `src/metal.rs` and `src/metal/tests.rs`. Step 1 touches no Metal file, so it runs beside the scene-set slice. Step 2 (it rewrites Metal's imports from `vulkan/`) and every later step that touches `src/metal*` start after the scene-set slice is committed.
3. **Android does not change.** Every Android check of "Verify a change" passes unchanged after each step; the SPIR-V words stay (slice 1 constraint 1); `scripts/check-target-deps.sh` keeps passing.
4. **A move is a pure move** (guideline 61): its own commit, no behaviour change, rename or reformat inside it beyond paths and the names section 5 lists, checked by diff. A merge of two copies after a move is a commit of its own.
5. **New crates, targets, tools and build steps need the maintainer's yes** (rules 3 and 4). "Approved by the maintainer (2026-12-06)" lists those given, "Approved later the same day" the rest.
6. **`unsafe` only where rule 9 allows it.** `framebind-host` receives `unsafe` that moves with its code (`mmap` in `MappedFile`); `framebind-apple` has the C exports; the layer backend is in `framebind-render`. Rule 9's list changes with them.
7. **Catalyst proves only some things** (iOS design §14, D-IOS-14): the UIKit scene and view, the layer and present path, the C boundary, Metal on the Mac's GPU. Touch hardware, the iPhone GPU, display rates and memory accounting wait for a device (D-IOS-16). A Catalyst number is recorded only in step 8's comparison, with the Mac's limits stated beside it.
8. **Xcode only per command.** Every tool call that needs Xcode sets `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer` itself; nothing runs `xcode-select`.
9. **Rules 18 to 21 and 79 to 96** bind new and changed code: source files aiming at 1,500 lines, functions under 100 lines and 4 levels of nesting, tests in their own files, short full-word names, no new `mod.rs`.

## 3. Goals, non-goals, anti-goals

**Goals**

- `framebind-host`: the platform-neutral host code, moved, with Android's behaviour, tests and logs unchanged (D-IOS-07).
- Neutral renderer modules: the pieces both backends use, moved out of `vulkan/`, so `ash` leaves every iOS build (D-SCOPE-11).
- `framebind_render::metal::MetalBackend`: Metal's `Backend` and `RenderBackend` for a `CAMetalLayer`, with a drawable, a present, resize, stale redraws and `purge`.
- `framebind-apple` and `framebind-gallery-apple`, the C ABI of iOS design §2.5 as far as I2 to I4 need it, the Swift shell, `scripts/build-apple.sh catalyst`.
- I2, I3 and I4 through Mac Catalyst, I4 with the mouse wheel and two-finger trackpad scrolling.
- A scroll input event in the framework for wheels and trackpads, handled by the scroll views, and UIKit's fling deceleration as a host-chosen curve (D-IOS-10).
- A SwiftUI twin of Home and List and a recorded comparison on Catalyst, with the Mac's limits stated.

**Non-goals (this slice):** iPhone builds that run (the `aarch64-apple-ios` build only links); touch hardware and gestures; hover and mouse buttons other than the primary click (backlog O-M26 keeps them); wheel input on Android; the edge-swipe back; text input and the keyboard (I6); host state beyond scale and dark mode (I5); fonts beyond the primary one (I7); plugins (I8); VoiceOver (I9); the privacy cover and capture detection (I10); a `.metallib` (slice 1 §8 item 8); the clamped set, the opaque path and partial redraw on Metal (slice 1 §8 items 2 to 7); the Memento app; desktop macOS (AppKit).

**Anti-goals**

- A move that also changes behaviour, or a feature change hidden in a move.
- A second copy of host or renderer logic (rule 20): the moves exist so that Metal and iOS reuse what Android has.
- Starting a step that touches `src/metal*` before the scene-set slice is committed.

## 4. Approaches

### 4.1 Order

| | A: window early, host later | B: the moves first, then the backend and the host |
| --- | --- | --- |
| Start | Beside claude2 | Now that claude2 is done |
| Cost | A throwaway frame driver, a rule 22 exception, `ash` in the Catalyst build until the moves | None of those; the window shows after the moves and the backend |

**B is chosen (the maintainer, 2026-12-06),** after claude2 finished. A was the first draft's order.

### 4.2 Choices

**Choice 1: the one font in I2.** `MappedFile` moves to `framebind-host` in step 1, so the primary font can be mapped as on Android.

| Option | Trade-off |
| --- | --- |
| a. The bundled `MPLUS1p-Latin.ttf` compiled into the gallery's iOS library | No CoreText code in I2; Latin only; not what I2's done-when names ("macOS's fonts through CoreText") |
| b. CoreText's primary font: `FontDiscovery.swift` (primary half, iOS design §8.1) passes its path in `FramebindFontEntry`; Rust maps it with `MappedFile`, only under an allowed folder (on Catalyst `/System/Library/Fonts/`; the iOS list needs a device) | I2 as the iOS design writes it; one Swift file and one allowlist |

**Decided: b** (the maintainer, 2026-12-06). On this Mac the file is `/System/Library/Fonts/SFNS.ttf`, 7,872,432 bytes. If CoreText's path on Catalyst is not under the allowed folder, the builder stops and reports to the maintainer; the allowlist is not widened on the builder's own call.

**Choice 2: who sets the layer's properties.** The iOS design §3.2 has Swift set all of them, and omits `device`.

| Option | Trade-off |
| --- | --- |
| a. Swift sets all, Rust trusts them | A wrong pixel format reaches the pipelines unseen |
| b. Rust sets what the renderer depends on, in `MetalBackend::new` on the main thread (`device`, `pixelFormat = BGRA8Unorm_sRGB`, `framebufferOnly = true`, `maximumDrawableCount = 2`, `allowsNextDrawableTimeout = true`, `presentsWithTransaction = false`) and reads each back; Swift sets what the view depends on (`contentsScale`, `drawableSize`, `colorspace` sRGB, `isOpaque`, `backgroundColor`) | One owner per property; Rust needs no `objc2-core-foundation` (`drawableSize` is a `CGSize`) or `objc2-core-graphics` (`colorspace`) |

**Recommended: b.**

**Choice 3: the presented count.**

| Option | Trade-off |
| --- | --- |
| a. A frame counts as presented when its command buffer, with `presentDrawable:` encoded, is committed | The twin of Vulkan's count (a present handed to the queue, not a picture on screen); no new crate |
| b. `addPresentedHandler` with a `block2` block | One more crate and a block per frame; on Catalyst `presentedTime` read 0.0 for every drawable (bindings experiment), so it cannot tell a shown frame from a dropped one there |

**Recommended: a.** `block2` is then not asked for.

**Choice 4: how the Swift shell is built.**

| Option | Trade-off |
| --- | --- |
| a. `swiftc` with the `System/iOSSupport` search paths, an app bundle laid out by the script, `codesign --force --sign -` | Proven by the bindings experiment; no new tool |
| b. XcodeGen (D-IOS-09) and `xcodebuild` | Needed later for device builds and XCUITest; a tool use and a `project.yml` for a handful of Swift files now |

**Recommended: a for this slice.** XcodeGen 2.49.0 is installed here through Homebrew (`/opt/homebrew/bin/xcodegen`), not pinned by the repository; it is asked for with the device-farm slice (section 12).

**Choice 5: the colour format.** Metal's pipelines are built for `RGBA8Unorm_sRGB` (`TARGET_FORMAT` in `metal/pipelines.rs`). `CAMetalLayer.h` in the macOS 27.0 SDK says of `pixelFormat`: "The two supported values are MTLPixelFormatBGRA8Unorm and MTLPixelFormatBGRA8Unorm_sRGB". **Settled:** `Pipelines::new` takes the target format; the off-screen tests keep `RGBA8Unorm_sRGB`, the layer uses `BGRA8Unorm_sRGB`.

## 5. The steps

Each step has its plan section, follows "Verify a change", and updates its docs in the same change. Steps 4 to 8 are outlined here and designed again in detail in the plan, once steps 1 to 3 are built.

### 5.1 Step 1: `framebind-host` (I0)

Runs beside the scene-set slice; touches no Metal file.

- **What moves** (iOS design §15.1): `AppConfig`; the platform-neutral core of `Host` (Android's `Host` becomes a wrapper that holds it, its accessibility adapter and the dead-key state); `touch_time`, `back_event`, `color_emoji`, `is_dark`, `stats_text`, `init_guarded`, `Log`; `RenderThread`, `FrameProgress`, `LogSink` and the `RenderBackend` trait as they stand (the trait moves on in step 3); `StatsWindow`; `SurfaceSlot`, `SurfaceWindow`; the plugin queue with its wire helpers and bounds; `MappedFile` and `map_font`; `decode_utf16`. The plan reads the code first and lists each item with its source file; the list of §15.1 is from 2026-11-15 and is checked against today's code.
- **What stays** in `framebind-android`: JNI (`lib.rs`), the accessibility adapter, the IME's Android codes and dead keys, `system_fonts.rs`, `logcat.rs`, the panic hook, the page lock and `ZeroOnFree` (each is moved later only if the iOS host needs it, decided in step 4).
- **Renames inside the move:** only those §15.1 names (`AndroidNative` to a neutral name, `MAX_JNI_UNITS` to `MAX_TEXT_UNITS`), each listed in the commit message.
- **Done when:** every Android check of "Verify a change" passes unchanged; the diff shows moved code, paths and the listed names only; tests move with their code and keep their names; the phone check of D-IOS-07 runs when the maintainer says the phone is free. Docs in the change: the `AGENTS.md` map and rule 9, `docs/architecture.md` §2 and §15 (and §14 rows whose file moves, which `scripts/check-doc-facts.sh` checks), `host-contract.md` §20, the reference pages, D-IOS-07's status, `docs/status.md`.

### 5.2 Step 2: the neutral renderer move

Starts after the scene-set slice is committed.

- **What moves** out of `vulkan/` into neutral modules of `framebind-render` (slice 1 §8 item 9's list): `upload_plan`, `warnings`, `draw_plan`, the layout tables with neutral formats (slice 1 choice 3a; the neutral table covers `U16X4`, `U32` and `color_factor`), `RING_BYTES`, `FRAMES_IN_FLIGHT`, `PUSH_CONSTANT_BYTES`, `PipelineSet`, `AtlasUse`, the `WARN_*` names, `Staging` with `StagingBuffer`, and `Kept`. The plan also checks which parts of `vulkan/purge.rs` (`run_purge`, `presents_due`, `PurgeOps`) use no `ash` type; those move too, so Metal's purge runs the same decisions.
- **Commits:** the pure move; then a merge commit of the copies Metal keeps (`ensure_shared`'s size rule against `ensure_staging`); then the `ash` gate.
- **The `ash` gate:** `ash` becomes `cfg(not(target_os = "ios"))` in `framebind-render/Cargo.toml` and the `vulkan` module follows it (D-SCOPE-11); `aarch64-apple-ios-macabi` is `target_os = "ios"`, so Catalyst builds lose `ash` too. `scripts/check-target-deps.sh` gains its iOS half: no `ash` in the tree of `aarch64-apple-ios` or `aarch64-apple-ios-macabi`.
- **Checks inside the step:** `cargo tree --target` for both Apple targets shows no `ash`; `cargo check -p framebind-render` for both targets compiles (a local target install, approved item 1); the macOS host build still compiles and tests the Vulkan logic.
- **Done when:** SPIR-V words unchanged; Android checks unchanged; the metal and scene-set tests pass; the iOS trees hold no `ash`. Docs in the change: §14 rows whose file moved, D-SCOPE-11's status, D-RENDER-23's cost line, the render reference.

### 5.3 Step 3: the layer backend (D-RENDER-25)

**3a, the split (pure, own commit).** `metal.rs`'s `Renderer` draws into an off-screen `Target` and copies it to a readback buffer. The layer backend needs the same device, pipelines, ring, staging, atlases, slots, event and `MetalLoop`, so these move into one core type, and `Renderer` becomes the core plus the off-screen output. Slice 1's tests and the scene-set slice's tests pass unchanged; the release heap test reads 0. The output is a small internal trait: `begin` gives the texture to draw into, or "late"; `finish` encodes what follows the pass (the readback copy off-screen, `presentDrawable:` for the layer).

**3b, `MetalBackend`.** `src/lib.rs`: `mod metal` becomes `pub mod metal` under `#[cfg(target_vendor = "apple")]`. Public, each with a doc comment (rule 12) and listed in `docs/public-api/framebind-render.txt`, whose scanner reads `cfg` items on every platform:

- `pub struct MetalBackend`; `impl Backend` and `impl RenderBackend for MetalBackend`.
- `pub unsafe fn new(layer: NonNull<c_void>, size: Size, config: &RendererConfig) -> Result<MetalBackend, RenderError>`, the twin of `VulkanBackend::with_config`. `# Safety`: `layer` points to a live object for the call, and the call runs on the main thread. Rust checks the object is a `CAMetalLayer` (`isKindOfClass`) and returns `SurfaceLost` when it is not, as for a null window on Android. It retains the layer for the backend's life. Metal honours none of the config's stage choices beyond the position set; the plan names how a choice Metal lacks is reported.
- `gpu_family(&self) -> u32`: the highest `MTLGPUFamily::AppleN`, for the host's `metal=apple<n>` line (contract §15).

**`RenderBackend` moves** from `framebind-host` to `framebind-render/src/backend.rs` (iOS design §3.1); `VulkanBackend`'s implementation moves into `vulkan/`. `RenderError::Device`'s `Display` becomes `device error <code>` and its doc "the backend's own error code" (approved by the maintainer, 2026-12-06): Android logs `Debug`, so no log line changes; slice 1's test that quotes the text and the render reference change with it, and `CHANGELOG.md` records it.

**Layer ownership and threads.**

- The view owns the layer; `MetalBackend` holds one more reference. The Swift shell destroys the host before it releases the view, so Rust's release is never the last one: a stated duty of the shell, written in the header's comment on `framebind_host_destroy`, not tested by retain count (slice 1's one retain-count test flaked and was replaced).
- `new` runs on the main thread and sets choice 2's properties. After that Rust only calls `nextDrawable` and reads the drawable's texture, on the render thread.
- `RenderBackend: Send`. `MTLDevice` and `MTLCommandQueue` are `Send + Sync` in `objc2-metal` 0.3.2; `CAMetalLayer` has no `Send` in `objc2-quartz-core` 0.3.2 (read in the crates' sources). Where a held type is not `Send`, `unsafe impl Send` carries a `// SAFETY:` comment naming the duty: the backend is used from one thread at a time, and off the main thread it calls only `nextDrawable`, encoding and present, which Metal allows from any thread (to verify, in this step, before step 4 draws on the render thread). A compile-time test asserts `MetalBackend: Send`.

**One frame,** inside one autorelease pool (iOS design §3.4 adapted to the slice 1 loop):

1. `MetalLoop` queues the packet's uploads.
2. It waits for the slot's shared-event value, at most `WAIT_TIMEOUT_MS` (1 s). Late: skip, `FenceTimeout`, uploads kept.
3. `begin`: `layer.nextDrawable()`. Nil after the layer's timeout (`CAMetalLayer.h`: "the 1 second timeout", with `allowsNextDrawableTimeout`): skip, `AcquireTimeout` (the warning Vulkan uses, where the iOS design proposed `DrawableTimeout`), uploads kept, nothing staged. A size with no area skips before `nextDrawable`, with no warning (the `Backend::resize` contract).
4. Stale check: the drawable texture's size against the size `resize` last gave. A mismatch still draws and presents, and `stale()` turns true, so the render thread redraws. As in `vulkan/flow.rs`'s `stale`, a frame skipped in step 2 or 3 while the size has an area also leaves `stale()` true.
5. Staging, the blit encoder for the atlases, the instance ring, the render pass on the drawable's texture, as slice 1 §5.5 steps 3 to 6.
6. `finish`: `presentDrawable:`, the event signal, `commit`; the presented count goes up by one.
7. The scene is kept for `redraw` (the moved `Kept`), and the one before becomes the spare.

No drawable is held past its frame's pool; the command buffer retains it until it completes. `redraw` runs steps 2 to 6 with the kept scene and no uploads; with no kept scene, or when `stale()` is false, it draws nothing (Vulkan's `redraw` also does nothing when drawing again would show the same thing). The decisions of steps 2 to 4 live in `MetalLoop` behind `MetalOps` (one new method, `begin`), tested with the fake.

**Resize.** `Backend::resize(size)` records the wanted size; a side above `MAX_TEXTURE_SIDE_PX` is `Device(METAL_ALLOCATION_FAILED)`. Swift sets `drawableSize` on the main thread before it calls resize (to verify: the next `nextDrawable` returns that size).

**Purge** (no default in `Backend`). The moved `run_purge` and `presents_due` over Metal's `PurgeOps`: queue the purge's uploads; present the kept scene `min(presents, MAX_DRAWABLES − 1, MAX_PURGE_PRESENTS)` times, or once when that is 0 while uploads wait and the size has an area, so the atlas clear reaches the GPU; stop at the first error or late drawable; wait for every slot (bounded); wipe the ring and every slot's staging only if the wait succeeded; wipe the spare, and the last scene unless `keep_last`. `MAX_DRAWABLES` is a new crate-private constant, 2, the value set on the layer, with its row in `docs/architecture.md` §14.

**Errors.**

| Metal result | `RenderError` |
| --- | --- |
| No device | `Unsupported("metal")` |
| Null layer, or an object that is not a `CAMetalLayer` | `SurfaceLost` |
| A layer property reads back other than set | `Unsupported("metal layer")` |
| A side above `MAX_TEXTURE_SIDE_PX` | `Device(METAL_ALLOCATION_FAILED)` |
| Slot wait times out | no error: skipped, `FenceTimeout` |
| `nextDrawable` returns nil | no error: skipped, `AcquireTimeout` |
| Command buffer error `MTLCommandBufferError::NotPermitted` (7 in `objc2-metal` 0.3.2; that it is iOS's refusal of GPU work in the background, iOS design §3.1: to verify on a device) | `SurfaceLost`, loop poisoned |
| Any other command buffer error | `Device(code)`, or `Device(METAL_COMMAND_FAILED)` with no `NSError`; loop poisoned |
| Library or pipeline failure | `Device(code)`, never the compiler's text |

**Wipes (rule 8).**

- Atlases, ring, staging, and the drop's bounded wait and leak paths: as slice 1 (D-RENDER-23, "The drop").
- Drawables are the layer's memory, and `framebufferOnly` makes them render targets only: no CPU read and no CPU wipe. The purge's presents overwrite up to `MAX_DRAWABLES − 1` of them with the kept (masked) scene; the drawable on screen shows that scene. A drawable beyond the cap, and the pool the system frees when the layer goes, are not wiped by Framebind, as Vulkan's swapchain images are not.
- What macOS keeps of the window's picture outside the app is beyond the app's reach (to verify what it keeps).

**Tests** (`cargo test` on `aarch64-apple-darwin`):

- `MetalLoop` with the fake: a late drawable skips and keeps uploads; a size with no area skips with no warning; a stale drawable still presents; `redraw` with no kept scene draws nothing; the purge cap; `NotPermitted` maps to `SurfaceLost`; every error poisons.
- Device, no window: pipelines for `BGRA8Unorm_sRGB`; a scene drawn off-screen in BGRA equals the RGBA image with red and blue swapped, byte for byte; `MetalBackend: Send`; a null pointer and a non-layer object are `SurfaceLost`.
- Device with a `CAMetalLayer` in no window, if such a layer hands out drawables (to verify): the first draw presents; a `drawableSize` unlike the wanted size makes `stale()` true and `redraw` clears it; purge presents and wipes (`wiped_by`); a steady layer frame allocates nothing (release only, as "Verify a change" step 3a); `framebind-host`'s `RenderThread` drives `MetalBackend` on its own thread and presents. If such a layer gives no drawable, these tests are left out and step 4's Catalyst check covers the path.

**Done when:** the tests above pass; slice 1's and the scene-set slice's tests pass unchanged; the debug layer (`MTL_DEBUG_LAYER=1`) prints no validation message; `cargo clippy --target aarch64-apple-ios-macabi -p framebind-render --all-targets -- -D warnings` and the same for `aarch64-apple-ios` pass. Docs in the change: D-RENDER-25, the `MAX_DRAWABLES` row, the render reference, the testing guide, `CHANGELOG.md` ("Added, not breaking"), the public-API list, `docs/status.md`.

### 5.4 Step 4: I2, the gallery's home screen in a Catalyst window

- **`framebind-apple`** (rlib): the C ABI of iOS design §2.5 for I2: `framebind_host_abi_version`, `_create(fonts, n, locale, log)`, `_destroy`, `_attach_layer`, `_resize`, `_detach_layer`, `_submitted_frames`, `_presented_frames`, `_page_dark`, `_frame`, `_config`; every export inside `guarded`; the hand-written header with its test (iOS design §2.5, "Keeping both sides in step"); the log sink; the `app!` macro. It builds on `framebind-host` as Android does, with `MetalBackend` through `SurfaceSlot`.
- **The contract §14 duties at start:** the panic hook that prints file and line only, `ZeroOnFree` through `app!`, and the page lock where the platform allows. The plan decides for each whether its code moves from `framebind-android` to `framebind-host` (a pure move of its own) or gets an iOS twin.
- **`framebind-gallery-apple`** (staticlib): one `framebind_apple::app!` line, as on Android.
- **The primary font** (choice 1): mapped with `MappedFile`; `MappedFile`'s `cfg_select!` gains `target_os = "ios"` and takes the size with `lseek`, not `stat` (iOS design §8.1).
- **The Swift shell** (built by `swiftc` into one executable; the Swift package layout of iOS design §2.3 is kept for the files, so the move to a package later moves nothing). The package `apple/FramebindHost` has parts, as Flutter's engine keeps `darwin/common`, `ios` and `macos` and Kotlin Multiplatform keeps `appleMain` (the maintainer, 2026-12-07): what UIKit and AppKit share exists once, and each platform's code sits in its own part.

| Part | Path | Holds | Built in this slice |
| --- | --- | --- | --- |
| C module | `apple/FramebindHost/Sources/FramebindHostFFI/` | the header and module map, shared by every part | yes |
| Common | `apple/FramebindHost/Sources/FramebindHost/Common/` | what UIKit and AppKit share: the log sink, CoreText font discovery, the host session (the handle, the ABI check, the calls into Rust, the `--check` logic); no file imports UIKit or AppKit | yes |
| iOS | `apple/FramebindHost/Sources/FramebindHost/iOS/` | UIKit code, used on iPhone and through Mac Catalyst: the `UIView` host view with its `CAMetalLayer`, the scene delegate, the `CADisplayLink` frame driver, touch and scroll input; each file inside `#if os(iOS)` | yes |
| macOS | `apple/FramebindHost/Sources/FramebindHost/macOS/` | the later AppKit host | no: not created in this slice |

The folders follow SwiftPM's layout, but no `Package.swift` is written: `swift build` and `swift test` are not an approved route. `swiftc` builds the parts from the file lists `scripts/build-apple.sh` passes (the C module, `Common/` and `iOS/` for Catalyst). The `#if os(iOS)` guards let one SwiftPM target hold both platform parts if a `Package.swift` is approved later. The Rust crate `framebind-apple` stays one crate for both platforms.


| File | Role |
| --- | --- |
| `apple/FramebindHost/Sources/FramebindHostFFI/include/framebind_host.h`, `module.modulemap` | the C declarations |
| `apple/FramebindHost/Sources/FramebindHost/iOS/HostView.swift` | `layerClass` is `CAMetalLayer`; sets choice 2's view properties; `layoutSubviews` sets `drawableSize = bounds × contentsScale` and calls attach or resize; never overrides `draw(_:)` |
| `.../Common/FontDiscovery.swift` | the primary font from CoreText |
| `.../Common/HostLog.swift` | the C log callback, written with `Logger(subsystem: "dev.framebind.host")` as public text |
| `.../Common/HostSession.swift` | owns the host handle: creates the host, checks the ABI version, wraps the calls into Rust, destroys the host |
| `.../iOS/HostSceneDelegate.swift` | makes the window, the view and the session, sends the config; destroys the host before it releases the view |
| `apple/Gallery/Gallery/AppDelegate.swift`, `SceneDelegate.swift`, `apple/Gallery/Info.plist` | the gallery app: one scene, `dev.framebind.gallery`, "Framebind Gallery" |

- **`scripts/build-apple.sh catalyst [--check]`** (`set -euo pipefail`):
  1. `DEVELOPER_DIR` from the environment, else `/Applications/Xcode-beta.app/Contents/Developer`, passed to every `xcrun`, `swiftc` and `cargo` call; the SDK path from `xcrun --sdk macosx --show-sdk-path`.
  2. `IPHONEOS_DEPLOYMENT_TARGET=16.0 cargo build -p framebind-gallery-apple --target aarch64-apple-ios-macabi` (D-IOS-02; whether rustc reads that variable for `macabi`: to verify).
  3. `nm -gU` on the archive: each name the header declares is defined (iOS design §2.4, §2.5).
  4. `swiftc -target arm64-apple-ios16.0-macabi` (the triple's form: to verify) with `-Fsystem $SDK/System/iOSSupport/System/Library/Frameworks`, `-I` and `-L $SDK/System/iOSSupport/usr/lib/swift`, `-I` the FFI folder, the archive, `-framework Metal -framework QuartzCore -framework UIKit`.
  5. The bundle under `target/apple/catalyst/Framebind Gallery.app` (inside the ignored `target/`): the executable, `Info.plist` (the keys a scene-based Catalyst app needs outside Xcode: to verify), then `codesign --force --sign -` (D-IOS-14).
  6. `otool -l`: platform 6 (Mac Catalyst) and minimum 16.0.
  7. With `--check`: runs the executable with `--check` under a 20 s timeout; the scene delegate exits 0 once `presented_frames` reaches `submitted_frames` (at least 1), 1 after 10 s or on a failed attach; the script also requires the `fonts=` and `metal=apple` lines.
  8. `cargo build -p framebind-gallery-apple --target aarch64-apple-ios` with `DEVELOPER_DIR` set: the iPhone link check (iOS design §14).
  `scripts/build-apple-test.sh` runs the argument handling and step 7's decisions on stub commands and fixture output (guideline 77).
- **What `--check` proves, and what not (rule 65):** the layer was accepted, drawables came, and command buffers with presents were committed with no error reported by then. It does not prove the picture is right; that is checked by eye.
- **Done when** (iOS design I2's line on Catalyst): the home screen shows with the system font, upright and in the right colours, light and dark; `--check` passes; the log shows `fonts=` and `metal=`; the `nm` checks pass; the `aarch64-apple-ios` build links; a crate with no `app!` fails the link; the header test passes; the same run with `MTL_DEBUG_LAYER=1` prints no validation message (to verify that the variable reaches a Catalyst app started from the shell). Docs in the change: D-IOS-18, the `AGENTS.md` map (the two crates, `apple/`, the scripts), rule 9's list, Commands rows (the Catalyst build, the Apple clippy lines), "Verify a change", `host-contract.md`'s iOS lines of §1, §2, §4 and §15, `docs/architecture.md` §2 and §15, `docs/status.md`.

### 5.5 Step 5: I3, frames, deadlines and resize

`FrameDriver` (one `CADisplayLink` on the main run loop in `.common` mode, paused at rest, and a one-shot deadline timer, iOS design §4.2); `framebind_host_next_deadline_ns` and `_foreground`; stale redraws on a live window resize; the layer's background colour before the first frame (iOS design §3.2).

**Done when** (iOS design I3's line on Catalyst): at rest no `frames=` line and flat process CPU for 20 s (`ps -o time`); a spinner page steps 8 times a second; a window resize redraws at the new size (whether a stretched frame shows during a live resize with `presentsWithTransaction = false`: to verify); the deadline tests pass on the Mac. Docs in the change: contract §3's iOS line, `docs/status.md`.

### 5.6 Step 6: I4, mouse, wheel and trackpad

**6a, clicks as touch.** `touchesBegan`, `touchesMoved` with coalesced touches, `touchesEnded`, `touchesCancelled` on `HostView` (iOS design §5.1); `framebind_host_touch` and `_cancel_touches`; a click and drag of the mouse or trackpad is a touch drag (`.indirectPointer` with `UIApplicationSupportsIndirectInputEvents`: to verify on Catalyst); pages open by a click and close through the page's own back button.

**6b, wheel and two-finger trackpad scrolling** (in this slice: the maintainer, 2026-12-06). The framework has no such input today: `framebind-core`'s input is `PointerEvent` with `Down`, `Move`, `Up` and `Cancel` only (`input.rs`), the gesture arena reads only those, and the scroll view (`framebind-widgets/src/scroll.rs`) moves by pan and fling. Android sends no wheel event: `android/host` has no `onGenericMotionEvent`, `ACTION_SCROLL` or `AXIS_VSCROLL` (searched), so a mouse wheel on Android does nothing today and stays so.

- **A scroll input event in `framebind-core`** (approved as a kind, "a scroll input event", by the maintainer, 2026-12-06; the exact names are this design's proposal, left for review). Proposed: a struct `ScrollInput` (`#[non_exhaustive]`, a `const fn` constructor) with the pointer's position in px, the delta in px on both axes, the time in ns on the frame clock, and a phase: `Step` (a wheel notch, applied at once), or `Begin`, `Update` and `End { velocity }` for a trackpad's continuous scroll; `App::scroll_input(ScrollInput) -> bool` ("wanted", as every input method); and `BuildCx::on_scroll_input(e, axis, f)`, a handler that returns whether it moved. It is not a `PointerEvent`: it has no down and no up, so it never enters the gesture arena, never taps, and leaves the focus mode as it is.
- **Routing:** the hit path at the position, innermost first; the first element with a handler on the delta's larger axis that moves takes the event, and an element at its edge passes it outwards (scroll chaining). A trackpad scroll keeps the element that took its `Begin` until its `End`.
- **The scroll view:** `Begin` stops a running fling (as a touch does); `Update` moves the content by the delta, with the drag's rubber band past an edge; `End` flings with its velocity on `Env::fling`'s curve, or springs back from past an edge; `Step` moves by the delta, clamped to the range, with no rubber band and no fling.
- **The iOS fling curve** (D-IOS-10, in this slice: the maintainer, 2026-12-06): `FlingCurve` (`#[non_exhaustive]`) gains a variant for UIKit's deceleration, velocity × 0.998 per ms (iOS design §5.6: distance about 0.4995 × the release speed); the scroll view gains the decay beside the spline. The Catalyst host sets it at start with `App::set_fling_config`, so touch flings (6a) and trackpad flings use it. Android's default and its tests do not change.
- **`framebind-test`:** a `TestApp` helper that sends scroll input in dp (name left for review), so widget and app crates test it.
- **Host contract:** §5 gains "Scroll input": the host sends wheel and trackpad scrolling as scroll input, never as pointer events, in px with times on the frame clock; Android: none; iOS: below.
- **The Catalyst host:** a `UIPanGestureRecognizer` on `HostView` with `allowedScrollTypesMask = .all` and no allowed touch types, so it sees only scroll events (to verify on Catalyst); `.began`, `.changed` and `.ended` with `translation` and `velocity` in points × the layer's scale map to `Begin`, `Update` and `End`; a wheel notch maps to `Step` (how UIKit reports a notch, and whether trackpad momentum after the lift reaches the recognizer: to verify; the framework flings from `End`'s velocity, so momentum events are not used). The C ABI gains `framebind_host_scroll(phase, x_px, y_px, dx_px, dy_px, vx, vy, time_ns)`, its values checked in Rust (finite, a known phase code, the time as a touch time).
- **Public API (rule 12):** the new names go in `docs/public-api/framebind-core.txt` and `framebind-test.txt` with `CHANGELOG.md` ("Added, not breaking"); `docs/reference/framebind-core.md` and the component contract gain the input.
- **Tested without a device:** core tests through `App` with fake times (routing to the scroll view under the position, nested views and chaining, the axis choice, `Begin` stopping a fling, `End` flinging, `Step` clamped, no frame wanted at rest after `End`, and the heap count of a steady `Update` at its exact number, rules 31 and 48); widget tests through the new `TestApp` helper (the List moves by wheel steps; a trackpad `End` flings the decay's distance); the decay's distance and duration against the formula; `framebind-apple` tests that refuse non-finite values and unknown phases; then by hand on Catalyst, and through step 8's driver.

**Dated note (2026-12-08): a trackpad `Begin` at an edge.** The routing above passes a wheel step at an edge outwards, and a `Begin` had no way to: `AxisScroll::Begin` carried no delta. The maintainer chose "pass to the page": `AxisScroll::Begin { delta_dp }` carries the first move along the handler's axis, and a view at its edge refuses a move towards it. A second pass keeps a list with nothing around it stretching at its edge: a `Begin` no handler took with its delta is offered once more, with a `delta_dp` of 0 ("no direction"), to the handlers on the path along the axis, outermost first and moving inwards until one takes it; a view takes it when it has anything to scroll. A list and its page both at the top make the page stretch; a list inside a page whose content fits stretches the list; a view whose content fits takes nothing.

**Done when:** on Catalyst the List scrolls by click and drag, with the mouse wheel and with two-finger trackpad scroll, and pages open and close; flings follow the iOS curve; contract §17 item 7's touch tests and 6b's tests pass on the Mac; Android's checks are unchanged. Docs in the change: contract §5 (its iOS line and "Scroll input"), the core and widgets references, the public-API lists, `CHANGELOG.md`, D-IOS-10's status, `docs/status.md`.

### 5.7 Step 7: the SwiftUI twin (rule 17)

It can start beside steps 4 to 6; it shares no file with them.

- `benchmarks/apple-swiftui`, laid out as `benchmarks/android-compose`: a `README.md` (pages, parity table, build, how a page opens), the app's Swift sources, `Info.plist`. Bundle id `dev.framebind.swiftuitwin`, "Framebind SwiftUI Twin", never published.
- The pages: **Home** (the header and the gallery's Home cards in a `ScrollView`; only "List" opens a page) and **List** (the top bar with Back and the title, the header line, and 10,000 rows of 72 points in a SwiftUI `List` keyed by item id, a tap names the row, a swipe deletes it with `.swipeActions`). A `List` is what a SwiftUI developer writes for 10,000 rows (this design's call, as the Compose twin uses `LazyColumn`). An argument `--open list` opens List first.
- Built by `scripts/build-apple.sh twin` with the same `swiftc`, bundle and ad-hoc signing steps as the gallery, release with `-O`, for `aarch64-apple-ios-macabi`. SwiftUI is a dependency of the twin only.
- **Done when:** the twin builds and runs on Catalyst; Home and List match the gallery's pages by the parity table in its README; its plain parts (the list model, the theme values against `theme.rs`) have tests if a Swift package's `swift test` runs them on the Mac without a new install (the plan checks; otherwise the README says what is untested).

### 5.8 Step 8: the measured comparison on Catalyst

After steps 6 and 7. Release against release: the gallery from `cargo build --release` and `swiftc -O`, the twin from `swiftc -O`.

- **The same input to both:** a small Swift command-line tool, `benchmarks/apple-swiftui/tools/scroll-driver.swift`, built with `swiftc`, posts `CGEvent` scroll-wheel events (a continuous, trackpad-like sequence, then wheel steps) into the app's window: the same sequence, at the same times, for each app. Posting events needs macOS's Accessibility permission for the process that runs it (a one-time setting the maintainer grants; see "Approved later the same day").
- **What is measured, per app, each run three times in turns (gallery, twin, gallery, twin, ...):**
  - Frames during the scripted scroll: hitches and frame times from `xctrace` with the "Animation Hitches" template (Xcode-beta, through `DEVELOPER_DIR`; whether it records a Catalyst app's `CAMetalLayer` and SwiftUI frames: to verify).
  - CPU: the process's CPU time over the scroll window and over 20 s at rest (`ps -o time`), and where it goes from `xctrace`'s "Time Profiler".
  - Memory: `footprint` (`phys_footprint`) on Home after launch, on List after the scroll, and back on Home (the "settled" state of "Verify a change" step 11).
  - At rest: no frames and flat CPU for 20 s on Home.
  - Size: the stripped release executable on disk.
- Energy is not measured on the Mac: `powermetrics` needs `sudo`. The gallery's own `frames=` line is recorded beside, not compared, since the twin has none.
- `scripts/compare-apple.sh` runs the arms and writes the numbers; `scripts/compare-apple-test.sh` checks its parsing on recorded fixture output (guideline 77).
- **The results file:** `benchmarks/results/apple/<date>-catalyst.md`, with the Mac's limits at its head: a Mac is not an iPhone (no touch hardware, the M4 not an A-series GPU, macOS memory accounting not iOS's, the Mac's display rates, no jetsam), so the numbers are a measured comparison on Catalyst, not iPhone results; the iPhone comparison follows on the device farms (D-IOS-16). A measure that reads behind the twin is an open defect (rule 17), optimised or accepted by the maintainer as a recorded exception.
- **Done when:** the results file holds the three runs of each measure for both apps with the tools' versions and the commands; `docs/status.md` and `benchmarks/README.md` point to it.

## 6. Rule 17: the native twin

The full rule applies in this slice (the maintainer, 2026-12-06): the slice builds the SwiftUI twin of Home and List (step 7) and records a measured comparison on Catalyst now, release against release, with the Mac's limits stated in the results file (step 8). The steps without a screen, the two moves and the backend (steps 1 to 3), are excepted. The comparison on real iPhones follows through the device farms of D-IOS-16 (section 12).

## 7. Security

- **The C ABI** (step 4): every value is checked in Rust before it reaches the app (contract §14 duty 6): null and destroyed handles, sizes of 0 or above `MAX_TEXTURE_SIDE_PX`, non-finite or non-positive scales, font entries that are not UTF-8 or lie outside the allowed folder, text decoded strictly as UTF-16 (`decode_utf16`). Every export runs in `guarded` (duty 7).
- **Logging:** Rust logs fixed words and numbers only (duty 5, contract §15); Swift forwards them as public `Logger` text and logs nothing of its own (iOS design §12.5).
- **Panics, memory:** the panic hook prints file and line only; `ZeroOnFree` and the page lock per step 4's decision (duties 7, 10, 12).
- **The layer:** drawables are `framebufferOnly`; what is not wiped is listed in section 5.3.
- **On screen:** the gallery shows no secret field on Catalyst before I6, and no text input exists before then.
- **The build:** ad-hoc signed, no entitlement, unsandboxed on the Mac, never uploaded. The privacy cover, capture detection and the third-party keyboard switch stay in I10 (iOS design §12); the backend is dropped before the app is told it is in the background (iOS design §11.1) when lifecycle work lands.

## 8. Where this slice differs from the iOS host design

| iOS design | This slice | Why |
| --- | --- | --- |
| §3.2: Swift sets every layer property; no `device` | Rust sets the renderer's, Swift the view's (choice 2) | One owner per property; no `CGSize` or `CGColorSpace` crate |
| §3.1: `addPresentedHandler` with `block2` | Presents counted at commit (choice 3) | Vulkan's meaning; `presentedTime` reads 0.0 on Catalyst |
| §3.1: `DrawableTimeout` | `AcquireTimeout` | One warning name across backends |
| §3.1: completion handler with `block2` | Slice 1's shared-event wait | Already built (D-RENDER-23) |
| §2.3: XcodeGen project and a Swift package | `swiftc` and a script; the package's file layout kept, in Common and iOS parts (section 5.4) | A handful of files; no tool use now |
| §2.1: build output in `ios/build/` | `target/apple/` | Already ignored; no `.gitignore` edit |
| §2.2: one XCFramework with both slices | A plain archive per target | `swiftc` links the archive; the XCFramework comes with an Xcode project |
| §13.2: `build-ios.sh debug --catalyst` | `build-apple.sh catalyst [--check]` | One mode in this slice |
| §1.2, D-IOS-14: Catalyst with the Command Line Tools alone | Xcode's toolchain through `DEVELOPER_DIR` by default | One toolchain for the Catalyst build and the iPhone link check; the Command Line Tools also work (bindings experiment) and stay a fallback |
| §16: I1 bundled the `.metallib` and the neutral layouts | Neutral layouts in step 2; no `.metallib` | The Metal Toolchain is not installed; MSL is compiled at run time (slice 1) |
| §1.4, §5.3: wheel and trackpad scrolling out of scope | In scope: a scroll input event and its Catalyst delivery (step 6b) | The maintainer, 2026-12-06 |
| §14.2, D-IOS-16: no Catalyst number recorded as a result; the twin comparison from iPhones | A measured comparison on Catalyst recorded now, with the Mac's limits stated; the iPhone comparison later | The maintainer, 2026-12-06 (rule 17 in full) |

## 9. Facts checked on this Mac (2026-12-06)

macOS 27.3. `xcode-select -p` prints `/Applications/Xcode-beta.app/Contents/Developer` (slice 1 recorded the Command Line Tools on 2026-12-05; nothing here relies on either). Xcode 27.0 (27A5218g). Installed Rust targets: `aarch64-apple-darwin`, `aarch64-linux-android`, `x86_64-linux-android`; no Apple mobile target. The macOS SDK has `System/iOSSupport` with UIKit. XcodeGen 2.49.0 at `/opt/homebrew/bin`. About 13 GiB free. `objc2-quartz-core` 0.3.2 and `block2` 0.6.2: licences `Zlib OR Apache-2.0 OR MIT` and `MIT`, both allowed by `deny.toml`. Android logs `RenderError` with `Debug` (`render_error={e:?}`), not `Display`. `CAMetalLayer.h` (macOS 27.0 SDK): `pixelFormat` supports `BGRA8Unorm` and `BGRA8Unorm_sRGB`; `nextDrawable` returns nil after "the 1 second timeout" unless `allowsNextDrawableTimeout` is off. `MTLCommandBufferError::NotPermitted` is 7 in `objc2-metal` 0.3.2. `/System/Library/Fonts/SFNS.ttf` is 7,872,432 bytes.

## 10. What is left to the builder

- The neutral modules' names and places (step 2) and the split's file names (step 3), within rules 81 and 84.
- The exact C types of the functions and of `FramebindFontEntry`, written once in the header.
- The `Info.plist` keys (to-verify item 8).
- How the tests make a windowless layer, and which layer tests drop out if item 1 fails.
- Whether `unsafe impl Send` sits on `MetalBackend` or on a small wrapper of the layer (item 2).
- How a stage choice Metal lacks is reported (step 3).
- The scroll driver's sequence (deltas, timing, length) and the number of runs beyond three, the same for both apps (step 8).
- The twin's parity table, as the Compose twin's README keeps one (step 7).

No builder check (the brainstorming skill's review by a fresh reader) has run on this revision.

## 11. Facts to verify

1. A `CAMetalLayer` in no window hands out drawables on macOS (step 3).
2. Which retained Metal types are `Send`; whether `unsafe impl Send` is needed (step 3).
3. `nextDrawable`, encoding and present off the main thread (step 3, before step 4).
4. A main-thread `drawableSize` change is seen by the next `nextDrawable` (step 3).
5. `objc2-quartz-core` with these features adds only itself to the lock (step 3).
6. `objc2::available!` picks the iOS arm on Catalyst, so the `mathMode` fallback applies there (step 4).
7. rustc reads `IPHONEOS_DEPLOYMENT_TARGET` for `macabi`; the binary's minimum is 16.0; the `swiftc` triple's form (step 4).
8. The `Info.plist` keys a scene-based Catalyst app needs outside Xcode (step 4).
9. CoreText's primary font URL on Catalyst lies under `/System/Library/Fonts/`, and `framebind-text` opens it. If not, the builder stops and reports (step 4).
10. `MappedFile` with `lseek` maps on Catalyst (step 4).
11. `MTL_DEBUG_LAYER=1` reaches a Catalyst app started from the shell (step 4).
12. A stretched frame during a live resize (step 5).
13. Mouse clicks arrive as `.indirectPointer` touches on Catalyst (step 6).
14. rustup installs the targets `rust-toolchain.toml` lists on the next `cargo` call in `framebind/`, in every session on this machine, and their download size (why the pin waits for step 4).
15. `NotPermitted` is what an iOS app gets for GPU work in the background (a device check, later).
16. What macOS keeps of a window's picture outside the app.
17. A `UIPanGestureRecognizer` with `allowedScrollTypesMask = .all` and no touch types receives wheel and trackpad scrolling on Catalyst, and no touch drags (step 6).
18. How UIKit reports a wheel notch on Catalyst, and whether trackpad momentum after the lift reaches the recognizer (step 6).
19. `xctrace`'s "Animation Hitches" records a Catalyst app's frames, for a `CAMetalLayer` app and a SwiftUI app (step 8).
20. `CGEvent` scroll events posted by the driver reach a Catalyst window, once the Accessibility permission is granted (step 8).

That `ash` builds for the Apple targets is no longer a risk to verify: step 2 removes it from their builds, and checks that removal.

## 12. Later slices

In order; each names what it waits for.

1. **I5 to I11 on Catalyst** (iOS design §16): host state, text input and the clipboard, fonts complete, plugins, VoiceOver, lifecycle and security, the checklist. After this slice.
2. **The other Metal slices** (slice 1 §8 items 2 to 7): the clamped set, the opaque path in runs and with depth, darken and scale in those shaders, partial redraw and the stage switches.
3. **A `.metallib` and the offline compile** (slice 1 §8 item 8). Needs the Metal Toolchain download (a yes). Before any iPhone build that ships.
4. **Real iPhones** through the device farms of D-IOS-16 (I12, the rule 17 comparison, the "waits for a device" items). Needs a build the farms accept (to verify there) and an Xcode project (XcodeGen, D-IOS-09).
5. **The macOS host** (AppKit) on the same `MetalBackend`, with `ash` left out of its build (D-SCOPE-11).

## Open questions

None left. The maintainer answered the earlier five on 2026-12-06: scrolling (wheel and trackpad scrolling and the iOS fling curve are in this slice, step 6b), rule 17 (the full rule, steps 7 and 8, with steps 1 to 3 excepted), the font (CoreText's primary font, choice 1), the `RenderError::Device` text (changed in step 3), and the targets (installed locally first, pinned in step 4). What remained was approved later the same day ("Approved later the same day").

## Approved by the maintainer (2026-12-06)

All seven, as listed here (rules 3 and 4):

1. Rust targets `aarch64-apple-ios-macabi` (to run) and `aarch64-apple-ios` (the link check): a local `rustup target add` first, then the pin in `rust-toolchain.toml` and `deny.toml`'s `targets` in step 4, so no other session downloads them in the middle of its work (to-verify item 14) and the pin lands with the first committed build that needs them.
2. `objc2-quartz-core = "=0.3.2"` (`Zlib OR Apache-2.0 OR MIT`), default features off, features `CALayer`, `CAMetalLayer`, `objc2-metal`, Apple targets only; and the `MTLDrawable` feature of `objc2-metal`. Not used: `block2` (choice 3), `objc2-ui-kit` (Swift does UIKit), `objc2-core-foundation` and `objc2-core-graphics` (choice 2).
3. The three new crates: `framebind-host` (D-IOS-07), `framebind-apple` (rlib) and `framebind-gallery-apple` (staticlib); rule 9's list gains `framebind-host` (moved `mmap`) and `framebind-apple` (the C exports).
4. The public names of step 3 (`framebind_render::metal`, `MetalBackend`, `new`, `gpu_family`) and `RenderBackend` moved into `framebind_render::backend`.
5. `scripts/build-apple.sh` and `scripts/build-apple-test.sh`: `swiftc` with the `iOSSupport` paths, ad-hoc `codesign`, `IPHONEOS_DEPLOYMENT_TARGET=16.0`, `DEVELOPER_DIR` per command.
6. The `ash` gate of step 2 (`cfg(not(target_os = "ios"))`) and the iOS half of `scripts/check-target-deps.sh`, as D-SCOPE-11 plans them.
7. `RenderError::Device`'s `Display` text becomes `device error <code>` (step 3).

Not needed: XcodeGen (asked with the device-farm slice), the Metal Toolchain download (MSL is compiled at run time, as in slice 1).

## Approved later the same day

The maintainer approved items 2, 3 (the `scripts/build-apple.sh twin` route) and 4 on 2026-12-06, and the maintainer grants the Accessibility permission of item 2 when step 8 reaches it. Item 1 stays open until its public-API diff is reviewed; item 5 is not proposed.

1. **The scroll input's exact public names** (step 6b): the kind is approved; the proposed `ScrollInput` with its phases, `App::scroll_input`, `BuildCx::on_scroll_input`, the new `FlingCurve` variant and the `TestApp` helper go to review with their public-API diff (rule 12).
2. **The scroll driver and its permission** (step 8): `scroll-driver.swift` is our code, built with `swiftc` (no install), but posting `CGEvent`s needs macOS's Accessibility permission for the process that runs it, a system setting the maintainer grants once and can remove after the runs.
3. **The twin's build route** (step 7): `scripts/build-apple.sh twin`, the same `swiftc` route as the gallery, with no Xcode project (recommended); the alternative is an XcodeGen project for the twin.
4. **`scripts/compare-apple.sh`** and its test (step 8): a new script that runs `xctrace`, `footprint` and `ps` (all present on this Mac, `xctrace` through `DEVELOPER_DIR`).
5. **Energy on the Mac** (optional): `sudo powermetrics` run by the maintainer. Not proposed: the comparison leaves energy to the device farms.

## Docs owed

Each step updates its own docs in the same change (section 5). What is left for later:

- At approval: this design's plan in `docs/plans/` with "Execution notes" (rule 42), its line in `docs/README.md`, a dated line in the iOS design's correction block (section 8's differences), and slice 1 §8 item 9's note that `block2` is not needed.
- With I11: `docs/reference/framebind-apple.md`, the contract §18 checklist with its evidence, and the plugin guide's Swift half (iOS design §16).
- With the device-farm slice: the "waits for a device" items in `docs/status.md`.
