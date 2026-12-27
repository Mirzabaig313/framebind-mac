# GPU feature support: what the renderer uses, what is new, and a policy (research and design)

**Date:** 2026-11-22
**Status:** research and design, not approved, not built. No code changes. Answers the maintainer's question "Can the framework support the latest GPU features?"
**Surfaces:** `framebind-render` (the Vulkan backend's device setup), `framebind-android` (frame-rate and performance hints), the planned Metal backend (iOS, then macOS), the planned desktop backends.
**Read first:** [`../architecture.md`](../architecture.md) §7 ("The Vulkan frame", "The Vulkan backend's private helpers"), D-RENDER-01, D-RENDER-02, D-RENDER-05, D-RENDER-07, D-RENDER-08, D-SCOPE-02 and D-SEC-08 in [`../decisions.md`](../decisions.md), [`2026-11-16-frame-rate-hint.md`](2026-11-16-frame-rate-hint.md), [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) §3.
**Siblings written the same day by others:** `2026-11-22-renderer-efficiency-design.md` (partial redraw, load and store operations, GPU energy) and `2026-11-22-advanced-gpu-track.md` (custom GPU surfaces for games and niche apps). This file does not design either; it points to them where they overlap (the efficiency spec's §4.5 for partial redraw, the advanced track's §5.5 for the raw path).

Paths are relative to `framebind/`. Names marked **(proposed)** do not exist. Code facts were read on 2026-11-22 with file and line. **(not confirmed)** marks a statement no source checked today confirms. **(to verify)** marks a fact a probe or the plan checks before code relies on it. Share figures carry their source and date; the sources are listed at the end. Two kinds of share figure appear and are not the same thing:

- **Dashboard:** Google Play's share of active devices (Android distribution dashboard, 28 days ending 2025-11-24, API 23 and later, handheld). It counts phones in use. It is a year old and covers phones below the framework's API 30 floor.
- **gpuinfo:** the share of the 1,462 Android reports in the public Vulkan hardware database (vulkan.gpuinfo.org, read 2026-11-22). It counts submitted device and driver reports, not phones in use, and leans to newer and enthusiast hardware. An extension promoted to core can still be listed by a driver, or not.

## 0. The answer in short

Yes, with a rule. The renderer runs on Vulkan 1.1 today and already asks the phone for the newest version up to 1.4, but it turns on no feature beyond 1.1 and passes no feature list at device creation. Newer features fit as optional paths: detected at start, used when present, with a tested fallback that gives the same pixels. Only about a quarter of active Android phones had Vulkan 1.3 or newer in November 2025, so no 1.3 or 1.4 feature can be required by the core. A small set of newer features pays off for the three pillars (timestamps to measure, damage hints, present fences and timing, uploads without a staging copy); many headline features (ray tracing, mesh shaders, upscalers, shader objects) give a UI nothing, and belong to an app's own custom GPU surface, which the framework must not block.

## 1. What the renderer requires and uses today

All in `crates/framebind-render/src/vulkan/` unless a path says otherwise.

### 1.1 Required (start fails without it)

| Requirement | Where | Failure |
| --- | --- | --- |
| A Vulkan loader | `device.rs:53-54` | `Unsupported("vulkan loader")` |
| Instance version 1.1 or newer | `device.rs:56-59`, `select.rs:53-61` | `Unsupported("vulkan 1.1")` |
| Instance extensions `VK_KHR_surface` and `VK_KHR_android_surface` | `device.rs:142`, `mod.rs:144-156` | `Unsupported("surface extension")` (`device.rs:154`); `ERROR_INCOMPATIBLE_DRIVER` maps to `Unsupported("vulkan 1.1")` (`device.rs:155`) |
| A physical device of 1.1 or newer with `VK_KHR_swapchain` and one queue family that can both draw and present | `device.rs:184-217` | `Unsupported("no vulkan 1.1 device that can present")` |
| Device extension `VK_KHR_swapchain`, nothing else | `device.rs:222-225` | Vulkan error (`vk_err`) |
| A surface format `R8G8B8A8_SRGB` or `B8G8R8A8_SRGB` in `SRGB_NONLINEAR` | `select.rs:43-51`, `swapchain.rs:19-36` | `Unsupported("srgb swapchain format")` |
| A composite alpha mode (`INHERIT`, then `OPAQUE`, then any) | `select.rs:101-110`, `swapchain.rs:80-81` | `Unsupported("composite alpha")` |
| Host-visible, host-coherent memory that maps | `device.rs:267-284` | `Unsupported("host-visible coherent memory")`, `Unsupported("memory mapping")` |
| The manifest's `android.hardware.vulkan.version` 0x401000 (1.1), required | `android/gallery/src/main/AndroidManifest.xml:7-10` | Play hides the app from phones without it |

Every `Unsupported` and `Device` error stops the render thread (`crates/framebind-android/src/render_thread.rs:404`); Kotlin's `rendererFailed` (`android/host/src/main/java/dev/framebind/host/HostActivity.kt:581`) recreates the activity to show a message. There is no second backend (D-RENDER-05 is not scheduled).

### 1.2 Used

| Area | What | Where |
| --- | --- | --- |
| API version asked for | The lower of the loader's (or device's) version and 1.4 (`NEWEST_API_VERSION`) | `select.rs:63-76`, `device.rs:96`, `device.rs:141` |
| Device features | **None enabled.** `DeviceCreateInfo` has no `pEnabledFeatures` and no `pNext` chain | `device.rs:223-225` |
| Device choice | Newest version wins, the first on a tie | `device.rs:206-213` |
| Queues | One queue of one family, priority 1.0 | `device.rs:218-221` |
| Validation layer | In debug builds when installed | `device.rs:143-147` |
| Swapchain | `FIFO` only, `COLOR_ATTACHMENT` usage, `EXCLUSIVE`, `IDENTITY` pre-transform when supported, the surface's minimum image count (at least 2), `clipped` | `swapchain.rs:82-105`, `select.rs:96-122` |
| Render pass | One subpass, one colour attachment, `CLEAR` on load, `STORE`, `UNDEFINED` to `PRESENT_SRC_KHR` every frame; one framebuffer per swapchain image | `pipelines.rs:335-372`, `swapchain.rs:148-157`, `frame.rs:263-268` |
| Pipelines | Five instanced triangle-strip pipelines, dynamic viewport and scissor, premultiplied blending, 1 sample, no pipeline cache (`PipelineCache::null()`) | `pipelines.rs:379-445` (cache at `pipelines.rs:438`) |
| Descriptors | A separate `SAMPLED_IMAGE` and `SAMPLER` (WGSL has no combined sampler, D-RENDER-02); one pool, two sets, one per atlas | `pipelines.rs:156-188`, `pipelines.rs:227-267` |
| Push constants | 16 bytes, vertex stage (correction 2026-11-25: 32 bytes since renderer stage 2; the survey's line numbers are as of 2026-11-22) | `pipelines.rs:17`, `pipelines.rs:177-183`, `frame.rs:366` |
| Formats | Atlases `R8_UNORM` (grey) and `R8G8B8A8_SRGB` (colour), optimal tiling, device-local memory; instance attributes `R32G32B32A32_SFLOAT` and `R32_SFLOAT` | `atlas_texture.rs:19-21`, `atlas_texture.rs:58-71`, `pipelines.rs:19-20` |
| Sampler | Nearest, clamp to edge, no mipmaps | `pipelines.rs:231-241` |
| Synchronisation | Vulkan 1.0 style: `vkCmdPipelineBarrier`, `vkQueueSubmit` with one binary semaphore wait at `COLOR_ATTACHMENT_OUTPUT`, one fence per frame in flight (2), one "render finished" semaphore per swapchain image | `atlas_texture.rs:207-221`, `frame.rs:88-104`, `mod.rs:197-219`, `swapchain.rs:159-162` |
| Waits | Fence and acquire bounded at 1 s (`WAIT_TIMEOUT_NS`); `device_wait_idle` on swapchain recreation and drop, with no bound | `mod.rs:61-68`, `frame.rs:45-54`, `mod.rs:268-279`, `mod.rs:393` |
| Memory | Host-visible coherent buffers for the 4 MiB instance ring and per-frame staging; the device limit `maxImageDimension2D` for atlas sizes | `device.rs:254-305`, `mod.rs:43`, `mod.rs:325` |
| Shaders | WGSL compiled by naga at build time to SPIR-V 1.3 | `crates/framebind-render/build.rs:27-29` |

### 1.3 Not used today

Every Vulkan 1.2, 1.3 and 1.4 feature; every optional 1.0 and 1.1 feature (no `VkPhysicalDeviceFeatures` is passed); every extension except the three above; present modes other than FIFO; colour spaces other than `SRGB_NONLINEAR`; pipeline caches; queries of any kind; MSAA; compute. D-RENDER-08 records it: "No 1.2+ feature is used." Asking for 1.4 changes nothing by itself: it only makes newer features possible to turn on.

### 1.4 Bindings and shader compiler limits

- `ash` is 0.38.0, generated from Vulkan headers 1.3.281 (`Cargo.lock`). It carries Vulkan 1.3 core and most extensions this survey names (checked in the crate's `src/extensions/`: `khr/dynamic_rendering_local_read`, `khr/push_descriptor`, `khr/present_wait`, `khr/maintenance5`, `khr/maintenance6`, `ext/host_image_copy`, `ext/swapchain_maintenance1`, `ext/calibrated_timestamps`, `ext/image_compression_control`, `google/display_timing`, `android/external_memory_android_hardware_buffer`). It does not carry the Vulkan 1.4 core structs (`VkPhysicalDeviceVulkan14Features`) or extensions newer than its headers, such as `VK_KHR_present_id2`, `VK_KHR_present_wait2`, `VK_KHR_pipeline_binary`, `VK_EXT_present_timing` and `VK_KHR_maintenance7` and later. Every 1.4 core feature that matters here is also reachable through its older extension name, which `ash` 0.38 has. A newer `ash`, if one exists, is a dependency change (rule 3; §8 question 7).
- naga writes SPIR-V from WGSL. WGSL has no input attachments, framebuffer fetch or tile image reads, so features that need those in a shader (§3.6) need naga support or another shader path (not confirmed whether naga offers one). Features with no shader change (presentation, uploads, queries, descriptors on the host side) are not limited by naga.

### 1.5 The two phones the renderer has run on

| Phone | GPU | Vulkan the renderer used | Source |
| --- | --- | --- | --- |
| Poco X8 Pro (2511FPC34I), Android 16, HyperOS 3.0 | Mali-G720 MC8 in the Dimensity 8500-Ultra (manufacturer's spec page; not recorded in this repository) | `vulkan=1.3` | [`../status.md`](../status.md) line 124 (2026-11-16) |
| Pixel 6, Android 17 | Google Tensor, Mali-G78, driver r54p3 | `vulkan=1.4` | [`../../benchmarks/results/android/2026-11-21-pixel-6.md`](../../benchmarks/results/android/2026-11-21-pixel-6.md) |

The log line reports only the version. Neither phone's extension and feature list is recorded. Both are Arm Mali: no Qualcomm Adreno, Imagination PowerVR, Samsung Xclipse or other family has run the renderer. The Pixel 6's chipset predates the Android 15 to 17 requirement profiles (§2), so its 1.4 says nothing about extensions such as `VK_KHR_present_id2`.

## 2. What Android requires, by release and by year

| Source | What it requires | Who it binds |
| --- | --- | --- |
| Android "Implement Vulkan" page | 1.1 for devices launching through Android 10; 1.3 for devices launching with Android 13 and later; 1.4 for devices launching with Android 16 and later; from Android 14, every Vulkan-capable device has a 1.1 driver and meets Android Baseline 2021 | "Devices that launch" with that release |
| Android Vulkan Profile (AVP) 2021, 2022, 2025 (formerly Android Baseline Profiles) | 2021: Vulkan 1.0 (not confirmed: only the profile's highlights were read) plus ASTC and ETC2, `VK_EXT_swapchain_colorspace`, `sampleRateShading`. 2022: full 1.1, `shaderInt16`, AHardwareBuffer interop, `VK_KHR_driver_properties`, `VK_KHR_create_renderpass2`. 2025: API 1.1 plus 46 instance and device extensions including `VK_KHR_incremental_present`, `VK_GOOGLE_display_timing`, `VK_KHR_sampler_ycbcr_conversion`, `VK_EXT_host_query_reset`, `VK_KHR_external_memory_fd`; no `synchronization2`, dynamic rendering, push descriptors, descriptor indexing or timeline semaphores | A target for app developers, not a device mandate. Share of Vulkan devices (Oct 2025): 2021 95.5%, 2022 86.5%, 2025 80.1% |
| `VP_ANDROID_15_requirements` | API 1.3, inherits AVP 2022, adds `VK_KHR_maintenance5`, `VK_EXT_swapchain_maintenance1`, `VK_EXT_surface_maintenance1`, `VK_EXT_load_store_op_none`, `VK_EXT_device_memory_report`, `shaderFloat16` and more | "chipsets that launch (or renew Google Requirements Freeze) on Android 15" |
| `VP_ANDROID_16_requirements` | API 1.3, inherits 15, adds `VK_EXT_host_image_copy`, `VK_EXT_pipeline_protected_access`, `VK_EXT_pipeline_robustness`, `protectedMemory`, `VK_KHR_load_store_op_none`, `VK_EXT_multisampled_render_to_single_sampled` (a capability group) and more | chipsets on Android 16, same wording |
| `VP_ANDROID_17_requirements` | API 1.4, inherits AVP 2025, adds `VK_KHR_present_id2`, `VK_KHR_present_wait2`, `VK_EXT_present_timing`, `VK_EXT_present_mode_fifo_latest_ready`, `VK_KHR_pipeline_binary`, `VK_EXT_graphics_pipeline_library`, `VK_EXT_hdr_metadata`, `VK_EXT_image_compression_control_swapchain`, `VK_EXT_calibrated_timestamps`, `hostImageCopy`, `protectedMemory` and more | chipsets on Android 17 |
| `VP_ANDROID_18_requirements` | API 1.4, inherits 17, adds `VK_KHR_maintenance10`, `VK_KHR_maintenance11`, `VK_KHR_device_fault`, extended dynamic state, `VK_EXT_pipeline_creation_cache_control` and more | chipsets on Android 18 |

A feature absent from a profile file is not absent from the phones it binds: a profile at API 1.3 or 1.4 requires every feature that version makes mandatory without listing it. Mandatory in 1.3 core: dynamic rendering, `synchronization2`, `maintenance4` and the other promoted 1.3 items (the release coverage of Vulkan 1.3; the specification's "Feature Requirements" chapter was not re-read today). Mandatory in 1.4 core (the Khronos Vulkan 1.4 proposal page): push descriptors, dynamic rendering local read for single-sampled colour attachments and storage resources (the rest is gated by properties), scalar block layout, and the maintenance extensions up to `maintenance6`. Host image copy is in 1.4 but optional: a 1.4 device with a graphics queue has either `hostImageCopy` or a separate transfer queue. Android 17 chipsets require `hostImageCopy`.

The sources disagree on Android 16: the Android page says devices launching with Android 16 support Vulkan 1.4, while `VP_ANDROID_16_requirements` sets API 1.3 (its own 1.4 step comes with Android 17). The two wordings differ too: "devices that launch" on the Android page, "chipsets that launch or renew the Google Requirements Freeze" in the profiles. A phone launched on Android 16 with a chipset frozen on an older release may meet only the older profile (not confirmed how often this happens).

**What phones are in use (dashboard, handheld, 2025-11-24, API 23 and later):** no Vulkan 7.37%, 1.0 3.86%, 1.1 62.09%, 1.3 26.01%, 1.4 0.67%. Phones on 1.1 only are the largest group. The share on API 30 and later only is not published there (not confirmed; Play Console's "Reach and devices" has it).

## 3. Survey of current GPU features for a UI renderer

Each row gives: what it gives this renderer and on which pillar (1 security, 2 efficiency, 3 native feel); Android support; the Metal equivalent for the planned iOS backend (iOS 16 minimum, [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md)); a verdict. "Fallback" means what the renderer does without it; every fallback named here is the current behaviour or gives the same pixels.

### 3.1 How a frame is structured

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Dynamic rendering (`VK_KHR_dynamic_rendering`, 1.3 core) | Drops the `VkRenderPass` and the per-image `VkFramebuffer` objects (`swapchain.rs:148-157`). Simpler code; a few objects less. No measurable frame gain for one pass (not measured) | Mandatory with 1.3; gpuinfo 59.3% list the extension; not in AVP 2025 | Render pass descriptors are per frame already; nothing to adopt | Skip while 1.1 is the floor: the render-pass path stays, so this is a second path for no gain. Adopt when the floor reaches 1.3 |
| Dynamic rendering local read (`VK_KHR_dynamic_rendering_local_read`, 1.4 core) | Reads of the same pixel between draws inside one pass on tile memory. Only useful for multi-step effects that read the frame (custom blending, deferred passes) | Mandatory with 1.4; gpuinfo 28.25% | Programmable blending (`[[color(n)]]` inputs), tile shaders and imageblocks | Skip: no current effect needs it; WGSL cannot express it (§1.4) |
| `synchronization2` (1.3 core) | Clearer barrier and submit structs (`vkCmdPipelineBarrier2`, `vkQueueSubmit2`); same work on the GPU | Mandatory with 1.3; gpuinfo 70.66%; not in AVP 2025 | Metal tracks hazards itself, or `MTLFence` and `MTLEvent` | Skip while 1.1 is the floor: a second barrier path for code clarity only |
| Load and store op NONE (`VK_EXT_load_store_op_none`, `VK_KHR_load_store_op_none`) and the current `CLEAR`/`STORE` choice | Lets a pass keep or skip attachment contents without a read or write to main memory; on tilers that is bandwidth, so battery | Android 15 chipsets (EXT) and 16 (KHR); gpuinfo 58.69% (EXT), 28.52% (KHR). `DONT_CARE` and `LOAD` are core 1.0 | `MTLLoadActionDontCare`, `MTLStoreActionDontCare`, memoryless textures | Owned by the efficiency spec (partial redraw changes the load op). Named here so the two documents agree |

### 3.2 Binding and pipelines

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Push descriptors (`VK_KHR_push_descriptor`, 1.4 core) | Writes the atlas binding into the command buffer instead of two pre-made sets in a pool (`pipelines.rs:227-267`). Nothing to gain at two sets. With images (roadmap item 1) each image needs a binding; push descriptors avoid a growing pool | Mandatory with 1.4; gpuinfo 66.21% | `setFragmentTexture` per draw is already the Metal model | Not now; look again with the images work |
| Descriptor indexing (`VK_EXT_descriptor_indexing`, 1.2 core, optional parts) | One array of many textures, indexed per instance: images and both atlases in one batch, fewer draws and fewer layer splits (D-RENDER-04) | gpuinfo 77.98%; not in AVP 2025; the variable-count feature is required on Android 17 chipsets | Argument buffers (tier 2 on A13 and later; not confirmed for every iOS 16 GPU) | Candidate for the images work, with the per-texture draw as the fallback; measure draw counts first |
| Pipeline cache (`VkPipelineCache`, 1.0 core) | Faster pipeline creation on later starts. Five small pipelines today; cold start is low priority (D-SCOPE-23). A cache file on disk is input the driver parses: a security surface. Some Android drivers keep their own shader cache (not confirmed which) | Core everywhere | `MTLBinaryArchive` (iOS 14) | Skip until a measured start cost; if adopted, tie the file to the device's `pipelineCacheUUID`, keep it in app-private storage, and drop it on any mismatch |
| Graphics pipeline library (`VK_EXT_graphics_pipeline_library`), `VK_KHR_pipeline_binary` | Split or stored pipeline compilation, for engines with thousands of pipelines | GPL gpuinfo 18.95%; pipeline binary 12.72%; both required on Android 17 chipsets | `MTLBinaryArchive`, function stitching | Skip: five pipelines |
| Shader objects (`VK_EXT_shader_object`) | No pipelines at all, state set per draw | gpuinfo 0.48% | Not applicable | Skip |

### 3.3 Presentation, pacing and hints to Android

| Feature | Gives this renderer | Android support | Metal / iOS | Verdict |
| --- | --- | --- | --- | --- |
| Incremental present (`VK_KHR_incremental_present`) | Tells the compositor which rectangles changed (`VkPresentRegionsKHR`). A hint only: what it saves depends on the device's compositor and display (partial composition, panel self-refresh; not measured on either phone). The renderer still draws the whole frame unless partial redraw is built (efficiency spec) | In AVP 2025; gpuinfo 99.86% | No direct equivalent; Core Animation composites the layer (not confirmed whether `CAMetalLayer` takes damage) | **Adopt** (rank 2, §6), paired with partial redraw. Fallback: no hint, same pixels |
| Swapchain maintenance (`VK_EXT_swapchain_maintenance1` with `VK_EXT_surface_maintenance1`) | A fence that signals when a present is done (`VkSwapchainPresentFenceInfoEXT`): the renderer knows when a "render finished" semaphore and an image are free, which today it only knows by acquiring the image again (the header of `swapchain.rs`) or by `device_wait_idle`, which has no bound (D-RENDER-07). Also: release acquired images without presenting, change present mode without a new swapchain, choose how a mismatched image is scaled during rotation (the stale-frame case, `mod.rs:334-343`) | Android 15 chipsets and later; gpuinfo 76.13% | `addCompletedHandler` on the command buffer; `presentedHandler` on the drawable (iOS 10.3) | **Adopt** (rank 3). Fallback: today's per-image semaphores and idle waits |
| Present ID and present wait (`VK_KHR_present_id`, `_wait`; the newer `_id2`, `_wait2`) | Wait until a given frame is on screen. Would make `presented_frames` and the `surfaceRedrawNeededAsync` report exact (architecture §7 "Surface handling") | id 9.92%, wait 0.48%, id2 9.85%, wait2 9.71% (gpuinfo); `_id2` and `_wait2` required on Android 17 chipsets; `ash` 0.38 lacks `_id2` and `_wait2` (§1.4) | `presentedHandler`, `MTLDrawable.presentedTime` | Not now: low share. `VK_GOOGLE_display_timing` covers the need on Android |
| `VK_GOOGLE_display_timing` | Past frames' actual present times and a desired present time per frame. In-app frame timing for benchmarks that does not depend on `dumpsys SurfaceFlinger`, whose layer names and `--latency` output changed on Android 17 (Pixel 6 results). Also lets a fling's frame name its target vsync (pacing). Android's own frame-pacing library uses it | In AVP 2025; gpuinfo 97.4% | `presentDrawable:atTime:`, `presentDrawable:afterMinimumDuration:`, `presentedTime` | **Adopt for timing first** (rank 4); pacing after measurement. Fallback: none needed for pixels; timing is then unavailable |
| `VK_EXT_present_timing`, FIFO latest ready (`VK_EXT_present_mode_fifo_latest_ready`) | The cross-vendor successor of display timing; a lower-latency FIFO | 6.5% and 9.44% (gpuinfo); both required on Android 17 chipsets; not in `ash` 0.38 (present timing) | as above | Not now: low share. Display timing first |
| `ANativeWindow_setFrameRate` (NDK, API 30) and the change-strategy form (API 31) | Tells the display the content's rate so the panel can slow down: battery. Designed in [`2026-11-16-frame-rate-hint.md`](2026-11-16-frame-rate-hint.md) (R-CORE-1, phase 3), with the phone probes there | API 30 is the floor, so every supported phone has it; what the phone does with it varies (that spec, §5) | `CADisplayLink.preferredFrameRateRange` (iOS 15) | Not a Vulkan feature; already designed. Listed so the ranking (§6) counts it |
| ADPF performance hints (`APerformanceHint`, NDK API 33, not confirmed from the reference page, which shows no levels; per-component work durations with GPU time, `reportActualWorkDuration2`, API 35; surface binding `setNativeSurfaces`, API 36) | The UI and render threads report each frame's work against a target; the system sets CPU (and from API 35 can use GPU) clocks to just meet it: battery and fewer missed frames. Needs a GPU time per frame for the API 35 form, which timestamps (§3.7) give | By API level; a phone may report the session as unsupported (the API has `isFeatureSupported`, not confirmed from which level) | No public equivalent (not confirmed) | Candidate after timestamps (§6 next tier). Fallback: no session, today's behaviour |
| Thermal headroom (`AThermal_getThermalHeadroom`, NDK; API level not re-checked today) | A signal to step animations down before the phone throttles, like the existing power-saving rule (architecture §8, `SLOW_SWEEP_FPS`) | By API level | `ProcessInfo.thermalState` | Later, with R-CORE-6 |

### 3.4 Security-related features

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Protected memory and protected swapchains (`protectedMemory`, 1.1 core optional; `VK_SWAPCHAIN_CREATE_PROTECTED_BIT_KHR`; `VK_EXT_pipeline_protected_access`) | Images and swapchains that unprotected work (another process, a screen recorder, a readback) cannot read; meant for DRM video. A secret field already gets `FLAG_SECURE` on the window (rule 8, the host). Protected submissions forbid writes to unprotected memory and limit queries, so the whole frame path would change (staging copies into protected images are allowed). Mode switches can cost time and power on some GPUs (not confirmed) | `protectedMemory` required on Android 16 and 17 chipsets; pipeline protected access gpuinfo 37.07% | No app-level equivalent (not confirmed) | Experiment only, behind a question (§8 question 5). No adoption without a threat it stops that `FLAG_SECURE` does not |
| Robust buffer access (`robustBufferAccess`, 1.0 optional; `VK_EXT_pipeline_robustness`; `robustness2`) | Out-of-range shader reads return zero instead of undefined data. The renderer's own shaders read only instance attributes it wrote; robustness matters for code it does not write (an app's shaders in a custom surface) | `VK_EXT_pipeline_robustness` required on Android 16 chipsets | Metal bounds behaviour differs (not confirmed) | Not for the core; for the advanced track to offer per pipeline |
| Device fault (`VK_EXT_device_fault`, `VK_KHR_device_fault`) | After a device loss, a vendor fault report: crash diagnosis without user data | Required on Android 18 chipsets (KHR) | `MTLCommandBufferError` codes | Later, as a debug-build diagnostic; the report goes through rule 7 (kinds only) |
| Host image copy (§3.5) | One fewer copy of glyph pixels (a shown password among them) in memory | §3.5 | §3.5 | Adopt (rank 5) |

### 3.5 Memory and bandwidth

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Host image copy (`VK_EXT_host_image_copy`, 1.4 core optional) | Atlas uploads copied by the CPU straight into the image, with no staging buffer: the staging bytes D-SEC-08 wipes do not exist (pillar 1), and the per-frame staging buffers (64 KiB each, up to about 1 MiB after a full upload; architecture §7) go away (pillar 2). Some drivers swizzle on the CPU for optimal tiling, so the copy can cost more CPU than a GPU copy (not measured); the property `identicalMemoryLayout` tells. The copy runs on the render thread outside the frame's command buffer, so the ordering against frames in flight changes (to verify in the plan) | Required on Android 16 chipsets (extension) and 17 (feature); gpuinfo 19.9% | `MTLTexture.replaceRegion` on shared or managed storage: always available on Apple GPUs | **Adopt** (rank 5) with the staging path as the fallback |
| Memory budget and priority (`VK_EXT_memory_budget`, `VK_EXT_memory_priority`, `VK_EXT_pageable_device_local_memory`) | Read how much GPU memory the process may use; mark allocations for eviction | gpuinfo 8.55%, 0.48%, 0.14% | `MTLDevice.recommendedMaxWorkingSetSize`, purgeable state | Skip on Android; a desktop question |
| Device memory report (`VK_EXT_device_memory_report`) | Callbacks for every driver allocation: shows where the 82 MiB of "GPU memory" goes and which part is the swapchain (the settled and launch gaps in the release baselines) | Required on Android 15 chipsets; share not read today (not confirmed) | Xcode GPU tools only | **Use as a debug-build measuring tool**, not shipped behaviour (§6 next tier) |
| Image compression control (`VK_EXT_image_compression_control`, `_swapchain`) | Query whether the swapchain and atlases use the GPU's lossless framebuffer compression (AFBC on Mali, UBWC on Adreno), and ask for fixed-rate compression, which is lossy and so changes pixels | gpuinfo 41.59%; the swapchain form required on Android 17 chipsets | Lossless compression is automatic on Apple GPUs (not confirmed) | Query only, as a measuring tool. No fixed-rate (lossy) compression: it breaks "same pixels" |
| Lazily allocated (transient) memory | Attachments that live only in tile memory | Core 1.0 memory type, where the GPU has it | `MTLStorageModeMemoryless` | Only matters with MSAA or extra attachments; none today |

### 3.6 Picture quality

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Multisampled render to single sampled (`VK_EXT_multisampled_render_to_single_sampled`) | MSAA whose samples never leave tile memory. The renderer anti-aliases with signed distances (D-RENDER-03), not MSAA. Matters only if paths or arcs (D-RENDER-10) are drawn with MSAA | Android 16 chipsets (capability group); gpuinfo 48.7%. The 1.0 fallback (a transient MSAA attachment resolved in the pass) works on tilers too | Memoryless MSAA texture with a resolve | Skip unless the path design picks MSAA |
| Fragment shading rate (`VK_KHR_fragment_shading_rate`) | Fewer fragment shader runs in chosen areas. Text and thin borders need every pixel; a UI has no area where lower rate is invisible | gpuinfo 44.19% | Rasterization rate maps (A13 and later) | Skip for the UI; game content only (§4) |
| Framebuffer fetch style (`VK_EXT_rasterization_order_attachment_access`, `VK_ARM_…`, `VK_EXT_shader_tile_image`) | Read the current pixel in the fragment shader: custom blend modes without a copy. Backdrop blur needs neighbouring pixels, so it does not help blur | gpuinfo 33.17% (EXT), 31.12% (ARM), 23.05% (tile image); Impeller blocks Adreno 650 and older partly because it lacks this ([Impeller's list](#7-risks)) | Programmable blending, every Apple GPU | Skip until a blend mode is in the design; WGSL cannot express it (§1.4) |
| ASTC and ETC2 compressed textures | Smaller GPU memory and upload bandwidth for bundled images (icons are rasterised from vectors, glyphs are R8, so neither benefits). Not smaller on disk than PNG or WebP in general (not measured), so no app-size gain | ASTC LDR and ETC2 in AVP 2021 (mandatory on Android 14 and later Vulkan devices); ASTC HDR gpuinfo 83.04% | ASTC on every iOS 16 GPU (A8 and later) | Later, with images, for bundled assets only. Platform-decoded images arrive as RGBA (D-RENDER-11) |
| HDR and wide colour (`VK_EXT_swapchain_colorspace`, `VK_EXT_hdr_metadata`) | Display P3 swapchains so wide-gamut photos are not clipped; extended-range content. The theme's colours are sRGB, so the UI looks the same. On Android the window's colour mode must match (not confirmed how a raw Vulkan window sets it) | Colorspace in AVP 2021; hdr_metadata gpuinfo 54.86%, required on Android 17 chipsets | `CAMetalLayer.colorspace` (Display P3), `wantsExtendedDynamicRangeContent` (iOS 16) | Later, with images; sRGB stays the default. Fallback: today's sRGB swapchain |
| YCbCr conversion (`VK_KHR_sampler_ycbcr_conversion`, 1.1 core optional) and AHardwareBuffer import (`VK_ANDROID_external_memory_android_hardware_buffer`) | Camera and video frames, and images the platform decoded into a `HardwareBuffer`, sampled with no copy and no CPU colour conversion: memory and CPU for the images, camera and video work (D-RENDER-11) | ycbcr gpuinfo 99.45%, AHB 98.77%; AHB in AVP 2022 | `CVMetalTextureCache` with `CVPixelBuffer` and `IOSurface` | **Adopt with the images work**, as its main path; the fallback is a CPU copy into an RGBA texture. The imported buffer is hostile input: format, size and usage checked before use (rule 38) |

### 3.7 Measuring

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Timestamp queries (`vkCmdWriteTimestamp`, 1.0 core; valid when the queue's `timestampValidBits` is non-zero; host reset with `VK_EXT_host_query_reset` in AVP 2025) | GPU time per frame, split by step (upload, draw). The Pixel 6 results show the gallery's GPU energy at four to six times Compose's and Flutter's for the same input, with only leads for the cause; GPU time per frame is the first number needed to test each lead, and the input ADPF's GPU form wants | Core; the queue's support is per device (share not confirmed) | `MTLCounterSampleBuffer` (Apple GPUs sample at stage boundaries only; not confirmed for every iOS 16 GPU), `GPUStartTime` and `GPUEndTime` on the command buffer (iOS 10.3) | **Adopt first** (rank 1), in measure builds; a number in the frame-stats line beside `render_avg_us`. Fallback: no number |
| Calibrated timestamps (`VK_EXT_calibrated_timestamps`) | Line GPU times up with the CPU clock, for one timeline | gpuinfo 56.16%; required on Android 17 chipsets | as above | With timestamps, when present |
| Performance queries (`VK_KHR_performance_query`) and vendor counters | Hardware counters in the app | Rare on phones (not confirmed); vendor tools (Android GPU Inspector, Arm Performance Studio, Snapdragon Profiler) read counters from outside | Xcode GPU counters | Skip in the app; use the outside tools on the bench (each is a new tool: §8 question 6) |

### 3.8 Compute, mesh shaders, ray tracing

| Feature | Gives this renderer | Android support | Metal | Verdict |
| --- | --- | --- | --- | --- |
| Compute shaders (1.0 core, every Android Vulkan device) | Blur regions and path rasterisation (a compute-based 2D renderer works this way); neither is designed (D-RENDER-03 lists blur as not built) | Core | Compute kernels | Keep available; adopt only when blur or paths are designed, and measure against a fragment-shader version |
| Mesh shaders (`VK_EXT_mesh_shader`) | Geometry generated on the GPU. A UI draws instanced quads; nothing to gain | gpuinfo 5.88% | Mesh shaders (Metal 3, A13 and later; not confirmed for all) | Skip for the UI; game content only (§4) |
| Ray tracing (`VK_KHR_ray_query`, `_ray_tracing_pipeline`, `_acceleration_structure`) | **Nothing for a UI.** No UI effect needs rays: shadows are analytic (signed distances), blur is a filter. Said plainly: it has no use in the core | ray query 26.33%, pipeline 8.34%, acceleration structure 26.61% (gpuinfo) | Metal ray tracing (hardware on A17 Pro and later; not confirmed) | Skip for the UI; game content only (§4) |

## 4. Desktop and game-class features

The maintainer asked about features such as ray tracing and DLSS on Windows, "and any feature". Desktop (macOS on the Metal backend, then Windows and Linux) follows iOS ([`../roadmap.md`](../roadmap.md); [`../desktop-capabilities.md`](../desktop-capabilities.md)). Most of these features give the UI itself nothing; they serve an app's own 3D or game content.

### 4.1 Feature by feature

| Feature | Does the UI gain? | For an app's own GPU content |
| --- | --- | --- |
| Hardware ray tracing: Vulkan `VK_KHR_ray_tracing_pipeline`, `VK_KHR_ray_query`; Metal ray tracing; DirectX Raytracing | **No.** See §3.8 | Yes: reflections, global illumination, shadows in a 3D scene. On phones: ray query on recent Adreno, Immortalis-class Mali (a Mali-G720 without the Immortalis name has no ray units: not confirmed) and Apple A17 Pro and later; 26.33% of gpuinfo Android reports list ray query |
| NVIDIA DLSS (upscaling, frame generation) | **No.** Upscaling a UI blurs text; the UI renders at native size | Closed SDK, NVIDIA GPUs only. Licence "NVIDIA RTX SDKs LICENSE" with an RTX supplement: use "only for their use in systems with NVIDIA GPUs", object code only, no reverse engineering, NVIDIA credited in splash screen or about box, NVIDIA notified before commercial release. Vulkan support not confirmed: the SDK's page ties Vulkan, Direct3D 11 and 12 only to the NVIDIA Image Scaling SDK bundled with it. A new dependency the maintainer must approve; incompatible with an open-source framework's own build, so only an app may bring it |
| AMD FSR (FidelityFX SDK 2.4.0: FSR 2, FSR 3.1 upscaler and frame generation, FSR 4 machine-learning upscaler) | **No** | The SDK's samples are MIT (its page); the licence of the FSR 4 parts was not confirmed today. For "DirectX 12 or Vulkan applications". A new dependency to approve |
| Intel XeSS (super resolution, frame generation, XeSS 3 SDK) | **No** | Closed binaries under the "Intel Simplified Software License (Version October 2022)": binary only, no modification, no reverse engineering. Super resolution runs on any GPU with shader model 6.4 (DP4a). Vulkan support not confirmed from its page today. A new dependency to approve |
| Apple MetalFX (spatial and temporal upscaling) | **No** | A system framework (iOS 16 and macOS 13): no code ships in the app, no licence beyond the platform's. Reachable from Rust through the planned `objc2` bindings (D-IOS decisions) |
| Arm Accuracy Super Resolution (ASR) | **No** | MIT, a mobile-tuned temporal upscaler derived from AMD FSR 2.2.2; a generic library for custom engines. Which graphics APIs it supports is not stated on its page (not confirmed). A new dependency to approve |
| Qualcomm Snapdragon Game Super Resolution (SGSR 1 spatial, SGSR 2 temporal) | **No** | BSD-3-Clause, tuned for Adreno. Shader code an app copies in; which graphics APIs it targets is not stated on its page (not confirmed). A new dependency to approve |
| Variable refresh rate and tearing control (present modes `MAILBOX`, `IMMEDIATE`, `FIFO_RELAXED`; FreeSync, G-SYNC; ProMotion) | Partly: on desktop a VRR display at the content's rate saves power, like the Android frame-rate hint. Tearing never suits a UI: the UI stays on FIFO | Games use `MAILBOX` or `IMMEDIATE` for latency. A custom surface with its own swapchain chooses its own mode |
| HDR output (Vulkan HDR10 and scRGB colour spaces with `VK_EXT_hdr_metadata`; DXGI on Windows; EDR on macOS) | A little: HDR photos and video, not the UI's own colours (§3.6) | Yes, for games and media apps |
| Mesh shaders (`VK_EXT_mesh_shader`, Direct3D 12 mesh shaders, Metal 3) | **No** | Yes, for dense 3D geometry |
| Variable rate shading (`VK_KHR_fragment_shading_rate`, Direct3D 12 VRS, Metal rasterization rate maps) | **No** (§3.6) | Yes, for 3D scenes and VR |
| Bindless resources (descriptor indexing, `VK_EXT_descriptor_buffer`, Metal argument buffers) | A little: fewer batches once images exist (§3.2) | Yes: the base of modern engines |
| GPU-driven rendering (indirect draws, `multiDrawIndirect`, GPU culling) | **No.** A UI scene is a few thousand instances that the CPU batches in well under a millisecond (`render_p99_us` 661 in the release baselines) | Yes, for large 3D scenes |
| Multi-GPU and adapter choice (integrated against discrete) | **Yes, for battery.** Today the backend takes the device with the newest Vulkan version, the first on a tie (`device.rs:206-213`). On a laptop with two GPUs that can wake the discrete GPU for a UI, which costs battery (not measured). Proposed for desktop: prefer the integrated GPU unless the app asks otherwise; on macOS, `MTLCopyAllDevices` with `isLowPower` | Yes: a game asks for the discrete GPU |
| Windows backend: Vulkan or Direct3D 12 | A question for the desktop phase (§8 question 9). Vulkan reuses this backend. Direct3D 12 is on every Windows 10 and 11 GPU with a current driver; Vulkan drivers ship from AMD, Intel and NVIDIA, and coverage on Windows on Arm laptops and older integrated GPUs was not confirmed today | A game picks per its own engine |

### 4.2 The framework's role for game-class content

The framework does not build these features in. The core carries only what the UI uses. For an app's own 3D or game content, the framework gives a custom GPU surface and access to the device (the advanced track, `docs/specs/2026-11-22-advanced-gpu-track.md`, owned by another agent), and it reports the detected capabilities (§5.6), so a game or niche app can use any feature its GPU has without the core carrying the code, the dependency or the licence.

The advanced track's raw path (its §5.5: a device request read before the instance and device are made, raw handles on the render thread, behind an opt-in crate) is that mechanism; the list below is what this survey needs from it, and it agrees with that design. What the framework must not block (requirements, not an API design):

1. **Asking for features at device creation.** Today the extension lists are fixed (`device.rs:142` instance, `device.rs:222` device) and no feature chain is passed (`device.rs:223-225`). An app needs a way to name extra instance extensions, device extensions and feature structs before the device exists, merged with the core's, with every refused request reported back and never dropped silently.
2. **Extension pass-through.** The framework enables what the app asked for even when the core does not know the extension, and does not filter the `pNext` chain beyond checking it against what the device reports.
3. **Device and queue access.** One queue exists today (`device.rs:218-221`). An app needs either its own queue (another family or index) or a defined way to submit on the shared one in order with the UI's frames, plus the raw handles (instance, physical device, device, queue family) behind `unsafe` with stated duties.
4. **Sharing images with the UI.** An app's rendered image composited inside the UI tree needs external memory and semaphores (core 1.1), or the same device, with the format and colour space stated.
5. **Device choice.** An app can prefer the discrete or the integrated GPU (§4.1); the default for a UI is the low-power one.
6. **API version.** The core asks for the newest up to 1.4 (`select.rs:67`); the cap rises when the bindings carry newer headers, so an app is not held at the core's needs.
7. **No cost to apps that do not ask.** The core never enables a feature it does not use (some, such as robust buffer access, cost speed on some GPUs), so one app's request costs only that app.
8. **Platform constructors.** Only an Android constructor exists (`mod.rs:133-160`); desktop and Metal constructors take the same requests.

### 4.3 Later support for some app types and games (the maintainer, 2026-11-22)

The features this survey marks "Skip" for the UI are not rejected for the framework. Ray tracing, mesh shaders, the upscalers and frame generators, variable rate shading, and the features that only tidy code (dynamic rendering, `synchronization2`, push descriptors, shader objects, pipeline libraries) are kept as later support for the app types and games that need them. The UI renderer does not use them. An app reaches them through the advanced track's raw path, on its own side, with the eight points above kept open. None of this is scheduled before the core efficiency stages and Android v1.

## 5. Proposed support policy

### 5.1 The required baseline

Vulkan 1.1 with `VK_KHR_surface`, the platform surface extension and `VK_KHR_swapchain`, on Android 11 (API 30) and later, 64-bit: what the code requires today (§1.1) and D-RENDER-08 and D-SCOPE-02 record. Why not higher: on the dashboard of November 2025, 62.09% of handhelds had Vulkan 1.1 and no newer, and 26.68% had 1.3 or 1.4. Raising the floor to 1.3 would drop most phones in use; the share on API 30 and later is higher (not confirmed by how much). The baseline stays until the maintainer changes D-RENDER-08 with fresh share data (§8 question 1).

### 5.2 Optional features: detect, use, fall back

- **(proposed)** At device creation the backend reads the device's extensions and features (`vkGetPhysicalDeviceFeatures2`, core in 1.1) and decides each optional feature once, by name, not by version: a 1.4 phone may lack an optional 1.4 feature, and a 1.1 phone may have the extension. The version only picks which struct to use (core or extension).
- A feature is enabled only when a renderer path uses it, and only after the deny list (§5.4) allows it on that device.
- Each feature has a fallback path, which is either today's path or one that gives the same pixels. Golden images (R-DX-2) compare both paths on the same scene: the pixels must match exactly, except where a feature changes nothing visible by design (a hint, a timing read).
- A feature enters only with a measured gain on a phone, compared release build against release build (rule 17 style), and its decision record names that measure. Measuring tools (timestamps, display timing reads, device memory report) are the exception: they change no pixels and no behaviour, and they produce the measures the others need, so they enter on their own use.

### 5.3 The promotion rule

A feature never becomes required for the core unless every phone the baseline admits has it. In practice a feature becomes required only by raising the baseline itself (a change to D-RENDER-08 with share data), never by quietly dropping its fallback.

### 5.4 Deny list

**(proposed)** One table in `framebind-render`, keyed by vendor ID, device ID range and driver version range, that turns named optional features off on matching devices, each row with the bug it avoids and its source. The table is data, tested by pure tests like `select.rs`. A row can also refuse the device altogether only if the maintainer decides so (today a device either starts or fails).

### 5.5 Testing a feature the phone lacks, and a fallback the phone does not need

- **Fallback on a phone that has the feature:** **(proposed)** a debug and test setting that masks features off, so the fallback runs on the same phone and the golden images compare both. This needs no new tool.
- **Feature on a phone that lacks it:** not possible on that phone. Options, each a new tool or service and so a question (§8 question 6): a software Vulkan driver on the Mac (lavapipe from Mesa, or SwiftShader), the Khronos profiles layer (it can only hide features, not add them), the Android emulator's Vulkan, a borrowed phone, or a device farm.
- **Families never tested:** both phones are Mali (§1.5). An Adreno phone is the largest gap (§8 question 6).
- **Pure logic:** feature choice, deny-list matching and fallback selection are pure functions over raw values, tested without a GPU, as `select.rs` is today.

### 5.6 What an app can read

**(proposed)** A read-only value from the backend: the backend kind (Vulkan or Metal), the API version as two numbers, and the set of optional features in use, as names (`&'static str`) or flags. Nothing else: no device name, vendor or driver strings, driver version, device UUID, pipeline-cache UUID or memory sizes, which identify the device more closely than an app needs. It stays on the device. The same names go in one log line at start, beside the existing `vulkan=` line (rule 7: kinds only). Whether to add the vendor ID is §8 question 8.

## 6. Ranked short list

Expected gains name the mechanism and what to measure; none is measured.

| Rank | Feature | Pillar | Expected gain (mechanism) | Measure |
| --- | --- | --- | --- | --- |
| 1 | GPU timestamp queries (core 1.0) | 2 | Explains the Pixel 6's four-to-six-times GPU energy by showing GPU time per frame and per step; every later change is then judged on a number. Also the input to ADPF's GPU form | GPU µs per frame on both phones, at rest and in the List fling |
| 2 | Incremental present (99.86% gpuinfo; AVP 2025), with the efficiency spec's partial redraw | 2 | Small changes (a caret blink, a spinner step) present a small damaged region; the compositor and display can skip work. A hint: the saving is the device's | Battery and GPU energy (the Pixel 6 method), caret blinking for a minute |
| 3 | Swapchain maintenance (76.13% gpuinfo; Android 15 chipsets) | 1, 3 | Present fences replace idle waits that have no bound (D-RENDER-07: a hung GPU can still block `stop()` into an ANR), make semaphore reuse exact, and give a defined scaling for the frame after a rotation | Count of `device_wait_idle` calls; rotation stale frames (`MAX_STALE_REDRAWS` reached or not) |
| 4 | `VK_GOOGLE_display_timing` (97.4% gpuinfo; AVP 2025) | 3, 2 | Real present times inside the app: frame pacing data that does not break with SurfaceFlinger changes (Android 17), then target vsyncs for flings | Missed refreshes in the List fling against the twin; works on Android 17 |
| 5 | Host image copy (19.9% gpuinfo; Android 16 and 17 chipsets; Metal always) | 1, 2 | Glyph pixels no longer pass through staging buffers (D-SEC-08's wipe has less to do); the staging buffers' memory goes | Staging bytes written per minute of typing (zero is the goal); PSS and GPU memory; CPU time of an atlas upload |

Next tier, each tied to planned work: the frame-rate hint (R-CORE-1, already designed: battery while stepped animations show); ADPF hints once timestamps exist; AHardwareBuffer import and YCbCr with the images work; descriptor indexing if image batches split the scene; device memory report as a debug-build tool for the GPU memory gap.

Not worth it for the UI: dynamic rendering, `synchronization2` and push descriptors on their own (a second path for clarity only while 1.1 is the floor); dynamic rendering local read and framebuffer fetch (no effect needs them, and WGSL cannot express them); shader objects, graphics pipeline library and pipeline binaries (five pipelines; cold start is low priority); fragment shading rate (text needs every pixel); multisampled render to single sampled (no MSAA); memory priority and pageable memory (near 0% on Android); protected swapchains (an experiment at most); in-app performance counters; mesh shaders, ray tracing and every upscaler or frame generator (§4: an app's own content, not the UI).

## 7. Risks

- **Driver bugs by GPU family.** A feature a driver reports can still be broken. Other engines keep deny lists:
  - Flutter's Impeller (`impeller/renderer/backend/vulkan/driver_info_vk.cc`, `IsKnownBadDriver`, read 2026-11-22) falls back to OpenGL ES on Adreno 650 and older (its comment: missing workarounds such as framebuffer fetch), on all Huawei GPUs, on Samsung Xclipse below Vulkan 1.3 (all Xclipse drivers report the same driver version), and on some PowerVR devices and driver versions. It denies no Mali GPU.
  - Skia (its Vulkan caps code), ANGLE (the Vulkan renderer's per-vendor feature conditions), Godot (its Vulkan rendering device driver) and wgpu (its Vulkan adapter's workaround flags) each keep per-vendor and per-driver workarounds in code; their contents were not re-read today (not confirmed which features each turns off).
  - The lesson they share: key rows by vendor, device and driver version; prefer turning one feature off to refusing the device; give each row its reason. §5.4 follows it. A deny list has no row for a bug nobody has seen, and both test phones are Mali.
- **Cost of many paths.** Each optional feature adds a code path, a fallback test, a golden-image pair and possibly a deny-list row, in `unsafe` code (rule 9). The renderer is about 3,200 lines today (`vulkan/`); five features could add a sizable share of that (not estimated). The rule in §5.2 (a measured gain first) is the brake.
- **Test burden.** Paths the phones cannot run (§5.5) stay untested on hardware until a tool or phone exists. A fallback that only CI runs, or only one phone runs, can rot; the mask setting keeps fallbacks running on the phones that have the feature.
- **Bindings.** `ash` 0.38 stops at headers 1.3.281; Android 17's newer extensions need newer bindings or hand-written definitions (more `unsafe` surface).
- **Shader language.** Features that need shader support depend on naga and WGSL (§1.4).
- **Share data ages.** The dashboard figures are from November 2025; gpuinfo counts reports, not phones.

## 8. Open questions for the maintainer

1. **Keep the Vulkan 1.1 floor?** **Recommended: yes.** About 62% of handhelds in use were 1.1-only in November 2025. Look again with Play Console's "Reach and devices" share for API 30 and later before 0.1.0.
2. **Adopt the policy of §5 (detect by name, fallback with the same pixels, deny list, promotion only by raising the floor)?** **Recommended: yes**, as a decision beside D-RENDER-08 (a D-RENDER entry for the maintainer to write or approve; this file does not edit `decisions.md`).
3. **Start with GPU timestamps (rank 1) in measure builds, before the other four?** **Recommended: yes**: it gives the number the other four and the efficiency spec are judged by.
4. **Ranks 2 to 5 as separate small specs and plans, each with its native comparison?** **Recommended: yes**, rank 2 inside the efficiency spec's partial-redraw work, ranks 3 to 5 each on its own.
5. **Protected swapchains for secret fields: an experiment or not at all?** **Recommended: not now.** `FLAG_SECURE` already blocks capture; adopt only if a threat model names something it stops that `FLAG_SECURE` does not.
6. **New tools for testing features the phones lack: lavapipe or SwiftShader on the Mac, the Khronos profiles layer, the emulator's Vulkan, a device farm, an Adreno phone, vendor GPU profilers?** Each is a new tool or service (rule 3). **Recommended: first borrow or buy one Adreno phone (the largest untested family) and use the feature mask on the two Mali phones; decide on a software driver for golden-image tests in CI later, with the repository split** (no Framebind CI before it).
7. **Update `ash` past 0.38 when a feature needs a newer header?** A dependency change. **Recommended: only when an adopted feature needs it.** Ranks 1 to 5 are all in 0.38 under their extension names; that a 1.4 driver still lists those names, so the extension path works there, is **(to verify)** on the Pixel 6.
12. **Record both phones' Vulkan extension and feature lists?** Neither is recorded (§1.5), so whether either phone has ranks 3 and 5 is unknown. **Recommended: yes, at the next phone session the maintainer allows** (one read of the device's extensions and features, kept in `benchmarks/results/android/`; how it is read, an app log line or a tool, is the plan's choice).
8. **Include the vendor ID in what an app can read (§5.6)?** **Recommended: no** for the core; the advanced track can hand the raw physical device to an app that asks, under its own `unsafe` contract.
9. **Windows backend for the desktop phase: Vulkan (reuse) or Direct3D 12?** **Recommended: decide in the desktop spec**, after a survey of Vulkan driver coverage on Windows laptops (Windows on Arm and older integrated GPUs in particular); default to Vulkan unless that survey shows a gap.
10. **Prefer the low-power GPU on desktop machines with two (§4.1)?** **Recommended: yes**, with an app setting for the discrete GPU.
11. **Upscalers and frame generators (DLSS, FSR, XeSS, MetalFX, Arm ASR, SGSR): never in the framework?** **Recommended: never in the framework.** They give the UI nothing; an app that wants one brings it into its custom surface under its own licence (DLSS and XeSS are closed, with terms an open-source framework cannot carry).

## Sources

All read on 2026-11-22 unless a date is given.

- Android Vulkan Profiles (formerly Android Baseline Profiles), with support shares from October 2025: <https://developer.android.com/ndk/guides/graphics/android-baseline-profile>
- Profile files (Khronos Vulkan-Profiles, `profiles/Android/`): `VP_ANDROID_vulkan_profile_2025.json`, `VP_ANDROID_15_requirements.json`, `VP_ANDROID_16_requirements.json`, `VP_ANDROID_17_requirements.json`, `VP_ANDROID_18_requirements.json`: <https://github.com/KhronosGroup/Vulkan-Profiles/tree/main/profiles/Android>
- Vulkan 1.4 proposal (what 1.4 makes mandatory; host image copy optional): <https://docs.vulkan.org/features/latest/features/proposals/VK_VERSION_1_4.html>; Vulkan 1.3 core features (`VkPhysicalDeviceVulkan13Features`): <https://docs.vulkan.org/refpages/latest/refpages/source/VkPhysicalDeviceVulkan13Features.html>; Vulkan 1.3 release coverage (dynamic rendering and `synchronization2` in core): <https://www.phoronix.com/review/vulkan-13-2022>
- Implement Vulkan (versions by Android release): <https://source.android.com/docs/core/graphics/implement-vulkan>
- Android distribution dashboard (Vulkan versions, 28 days ending 2025-11-24): <https://developer.android.com/about/dashboards>
- Vulkan hardware database, Android extension coverage (1,462 reports, updated 2026-11-22 03:20 UTC): <https://vulkan.gpuinfo.org/listextensions.php?platform=android>
- Performance hint NDK reference: <https://developer.android.com/ndk/reference/group/a-performance-hint>; `WorkDuration`: <https://developer.android.com/reference/android/os/WorkDuration>; AOSP `performance_hint.cpp` (API levels of `reportActualWorkDuration2`, 35, and `setNativeSurfaces`, 36): <https://android.googlesource.com/platform/frameworks/base/+/main/native/android/performance_hint.cpp>
- Frame-rate APIs: the sources listed in [`2026-11-16-frame-rate-hint.md`](2026-11-16-frame-rate-hint.md)
- Poco X8 Pro specifications (Mali-G720 MC8, Dimensity 8500-Ultra): <https://www.mi.com/global/product/poco-x8-pro/specs/>
- Impeller's driver deny list: <https://github.com/flutter/flutter/blob/master/engine/src/flutter/impeller/renderer/backend/vulkan/driver_info_vk.cc>
- NVIDIA DLSS SDK and its licence: <https://github.com/NVIDIA/DLSS>, `LICENSE.txt` in that repository
- AMD FidelityFX SDK: <https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK>
- Intel XeSS SDK and its licence: <https://github.com/intel/xess>, `LICENSE.txt` in that repository
- Arm Accuracy Super Resolution: <https://github.com/arm/accuracy-super-resolution>
- Snapdragon Game Super Resolution: <https://github.com/SnapdragonStudios/snapdragon-gsr>
- In this repository: `crates/framebind-render/src/vulkan/` (device setup), `Cargo.lock` (`ash` 0.38.0+1.3.281), [`../status.md`](../status.md), [`../../benchmarks/results/android/2026-11-19-release-baselines.md`](../../benchmarks/results/android/2026-11-19-release-baselines.md), [`../../benchmarks/results/android/2026-11-21-pixel-6.md`](../../benchmarks/results/android/2026-11-21-pixel-6.md)

Metal facts in this file come from Apple's documented API names as known on 2026-11-22; the iOS versions given for them were not re-checked against Apple's pages today, except where the iOS host spec states them.
