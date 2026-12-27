# Milestone 0: Android shell and our own Vulkan renderer (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** An Android app whose every pixel is drawn by our own Rust Vulkan renderer: rounded cards with borders and a soft shadow, and shaped text, with frame time and memory measured on a real phone.

**Architecture:** A thin Kotlin `Activity` hands its `Surface`, vsync ticks and touches to Rust over JNI. The UI thread builds a `Scene` (display list) and sends it with glyph-atlas uploads to a render thread, which draws it with our Vulkan backend. Pure parts (display list, batching, text, atlas, Vulkan helper math) are unit-tested on the Mac; the GPU path is proven on the phone.

**Tech Stack:** Rust 2024 edition (toolchain 1.99), `ash` 0.38 (Vulkan 1.1), `naga` 30 (build-time WGSL → SPIR-V), `rustybuzz` 0.20, `swash` 0.2, `bytemuck` 1, `jni` 0.22, `ndk` 0.9 / `ndk-sys` 0.6, Kotlin via AGP 9.5.1 and Gradle 9.9.0, NDK 30.0.16248370, `cargo-ndk` 4.1.2.

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` (§3, §4, §7.2 apply; Milestone 0 in §9).

## Global Constraints

- Never `git commit`, `git push` or switch branches. Each task ends by listing changed files instead of committing.
- Dependencies use exact versions (`=x.y.z`) in `mobile/Cargo.toml` `[workspace.dependencies]`; crates reference them with `.workspace = true`. No other crates than the ones in Tech Stack without asking.
- Android `minSdk 30`, `targetSdk 36`, `compileSdk 36`; ABIs `arm64-v8a` and `x86_64`; Vulkan 1.1 (`VK_API_VERSION_1_1`), classic render passes (no dynamic rendering).
- Shaders: WGSL in `mobile/crates/ui-render/shaders/`, compiled by `naga` in `build.rs`. No shader compiler at runtime.
- `ui-*` crates never depend on `platform-*`, `memento-*` or Android types (Vulkan surface creation takes a raw window pointer behind `cfg(target_os = "android")`).
- Nothing logs anything but frame statistics and error kinds. No `println!` in library crates.
- Panics never cross JNI: every `extern "system"` entry point wraps its body in `std::panic::catch_unwind` and logs the error kind.
- Kotlin shell: `FLAG_SECURE` on the window, `android:allowBackup="false"`, no permissions in the manifest (M0 needs none).
- Colours in `Scene` are straight sRGB `u8` RGBA from the API; converted to linear premultiplied `f32` when building instances. The swapchain uses an `*_SRGB` format.
- Run checks from `mobile/`: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`.

## Review Focus

1. **Surface destroyed mid-frame** (home button, screen off): render thread must stop using the swapchain before `surfaceDestroyed` returns; no crash, no validation error. Task 5 test `surface_lost_stops_render_thread` + manual step.
2. **Rotation and resize:** swapchain recreated on `VK_ERROR_OUT_OF_DATE_KHR` / `VK_SUBOPTIMAL_KHR` and on `surfaceChanged`; pure test `choose_extent_*` in Task 4, manual rotate in Task 6.
3. **Phone without Vulkan 1.1:** a clear error kind (`RenderError::Unsupported`) logged and the Activity shows a plain Android `TextView` message; never a crash. Test `rejects_vulkan_1_0` in Task 4.
4. **Character missing from the font** (emoji, unknown script in M0): shaping returns glyph 0, rendered as the font's `.notdef`, no panic. Test `missing_glyph_renders_notdef` in Task 3.
5. **Atlas full:** least-recently-used glyphs are evicted first; if still full at 2048×2048 the frame draws without the new glyph rather than panicking. Test `atlas_evicts_lru_then_reports_full` in Task 3.

---

### Task 1: Workspace and the display list (`ui-render` scene and batching)

**Files:**
- Create: `mobile/Cargo.toml`, `mobile/.gitignore` (`target/`, `android/.gradle/`, `android/build/`, `android/app/build/`, `android/local.properties`, `android/app/src/main/jniLibs/`), `mobile/rustfmt.toml` (empty: defaults), `mobile/crates/ui-render/Cargo.toml`, `mobile/crates/ui-render/src/lib.rs`, `mobile/crates/ui-render/src/geometry.rs`, `mobile/crates/ui-render/src/color.rs`, `mobile/crates/ui-render/src/scene.rs`, `mobile/crates/ui-render/src/instances.rs`
- Test: in-file `#[cfg(test)] mod tests` in `scene.rs`, `color.rs`, `instances.rs`

**Interfaces:**
- Produces:
  - `geometry.rs`: `#[derive(Clone, Copy, Debug, PartialEq)] pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }`, `pub struct Size { pub w: u32, pub h: u32 }` (physical pixels).
  - `color.rs`: `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Rgba(pub u8, pub u8, pub u8, pub u8)` (straight sRGB); `pub fn to_linear_premul(c: Rgba) -> [f32; 4]`.
  - `scene.rs`: `pub struct Quad { pub bounds: Rect, pub radii: [f32; 4] /* tl, tr, br, bl */, pub fill: Rgba, pub border_width: f32, pub border: Rgba }`, `pub struct Shadow { pub bounds: Rect, pub radius: f32, pub blur: f32, pub color: Rgba }`, `pub struct Glyph { pub bounds: Rect, pub uv: Rect /* atlas pixels */, pub color: Rgba }`; `#[derive(Default)] pub struct Scene` with `push_quad(&mut self, Quad)`, `push_shadow(&mut self, Shadow)`, `push_glyph(&mut self, Glyph)`, `new_layer(&mut self)`, `clear(&mut self)`, `batches(&self) -> Vec<Batch>`, `is_empty(&self) -> bool`; `#[derive(Debug, PartialEq, Eq)] pub enum Kind { Shadow, Quad, Glyph }`; `#[derive(Debug, PartialEq, Eq)] pub struct Batch { pub kind: Kind, pub range: std::ops::Range<u32> }`. `Scene: Send`.
  - `instances.rs`: `#[repr(C)] #[derive(Pod, Zeroable, Clone, Copy)]` `QuadInstance { bounds: [f32; 4], radii: [f32; 4], fill: [f32; 4], border: [f32; 4], border_width: f32, _pad: [f32; 3] }` (80 bytes), `ShadowInstance { bounds: [f32; 4], color: [f32; 4], radius: f32, blur: f32, _pad: [f32; 2] }` (48 bytes), `GlyphInstance { bounds: [f32; 4], uv: [f32; 4], color: [f32; 4] }` (48 bytes); `pub struct InstanceData { pub shadows: Vec<ShadowInstance>, pub quads: Vec<QuadInstance>, pub glyphs: Vec<GlyphInstance> }`; `impl Scene { pub fn instances(&self) -> InstanceData }`.

Draw order rule: layers draw in push order; inside a layer, all shadows, then all quads, then all glyphs. `Batch.range` indexes into the matching `InstanceData` vector. Empty kinds produce no batch.

- [ ] **Step 1: Write the failing tests**

```rust
// scene.rs
#[test] fn batches_order_shadow_quad_glyph_within_layer() {
    // push glyph, quad, shadow into one layer
    // assert batches() == [Shadow 0..1, Quad 0..1, Glyph 0..1]
}
#[test] fn layers_keep_push_order() {
    // layer A: 2 quads; new_layer(); layer B: 1 shadow, 1 quad
    // assert batches() == [Quad 0..2, Shadow 0..1, Quad 2..3]
}
#[test] fn empty_scene_has_no_batches() { assert!(Scene::default().batches().is_empty()); }
// color.rs
#[test] fn linear_premul_white_and_transparent() {
    // Rgba(255,255,255,255) -> [1.0,1.0,1.0,1.0]; Rgba(255,0,0,0) -> [0.0,0.0,0.0,0.0]
    // Rgba(188,188,188,255) -> each channel within 0.002 of 0.5029 (sRGB EOTF)
    // Rgba(255,255,255,128) -> rgb == alpha == 128/255
}
// instances.rs
#[test] fn instance_sizes_match_shader_layout() {
    assert_eq!(size_of::<QuadInstance>(), 80);
    assert_eq!(size_of::<ShadowInstance>(), 48);
    assert_eq!(size_of::<GlyphInstance>(), 48);
}
```

- [ ] **Step 2: Run** `cargo test -p ui-render` from `mobile/`. Expected: compile errors (types missing).
- [ ] **Step 3: Implement** the workspace (`resolver = "3"`, `edition = "2024"`, `[profile.release] lto = true, codegen-units = 1, strip = true, opt-level = 3`) and the types above. `Scene` stores three `Vec`s plus a `Vec<(u32, u32, u32)>` of layer start indices; `batches()` walks layers.
- [ ] **Step 4: Run** `cargo test -p ui-render && cargo clippy -p ui-render --all-targets -- -D warnings`. Expected: all pass.
- [ ] **Step 5: List changed files** (no commit).

---

### Task 2: Shaders compiled at build time, layout checked against Rust

**Files:**
- Create: `mobile/crates/ui-render/shaders/common.wgsl`, `shadow.wgsl`, `quad.wgsl`, `glyph.wgsl`, `mobile/crates/ui-render/build.rs`, `mobile/crates/ui-render/src/shaders.rs`
- Modify: `mobile/crates/ui-render/Cargo.toml` (build-dependency `naga` with features `wgsl-in`, `spv-out`; dev-dependency `naga` with `wgsl-in`)
- Test: `mobile/crates/ui-render/tests/shader_layout.rs`

**Interfaces:**
- Consumes: instance structs from Task 1.
- Produces: `shaders.rs`: `pub struct ShaderModuleWords { pub vertex: &'static [u32], pub fragment: &'static [u32] }`; `pub const SHADOW: ShaderModuleWords`, `pub const QUAD: ShaderModuleWords`, `pub const GLYPH: ShaderModuleWords` (SPIR-V words embedded with `include_bytes!` from `OUT_DIR`, converted via a `const`-aligned wrapper).

Shader contract (all three):
- Push constant: `viewport: vec2<f32>` and `atlas_size: vec2<f32>`, both in physical pixels (16 bytes, used by all three pipelines).
- Per-instance vertex attributes in the field order of the Task 1 structs; 4 vertices per instance generated from `vertex_index` (triangle strip), no vertex buffer.
- `quad.wgsl`: per-corner radius picked by quadrant; rounded-rect signed distance; 1-pixel antialiasing with `fwidth`-free analytic coverage `clamp(0.5 - d, 0, 1)`; border = band between `d` and `d + border_width`.
- `shadow.wgsl`: analytic Gaussian blur of a rounded rect (the separable erf approximation from Evan Wallace's "Fast Rounded Rectangle Shadows", as GPUI uses); quad inflated by `3 * blur`.
- `glyph.wgsl`: samples an `R8_UNORM` atlas at `binding 0` (combined image sampler, nearest filtering), multiplies coverage into premultiplied `color`.
- Output is premultiplied; pipelines blend with `ONE, ONE_MINUS_SRC_ALPHA`.

- [ ] **Step 1: Write the failing test** `tests/shader_layout.rs`:

```rust
#[test] fn every_shader_validates() { /* parse each .wgsl with naga, run naga::valid::Validator, assert Ok */ }
#[test] fn quad_instance_attributes_match_rust_struct() {
    // From the parsed quad.wgsl vertex entry point, sum the byte sizes of the
    // @location inputs in order; assert == size_of::<ui_render::instances::QuadInstance>() minus trailing padding (68)
    // and that the locations are 0..=4 in field order.
}
#[test] fn shadow_and_glyph_attributes_match_rust_structs() { /* same check: 40 and 48 bytes */ }
#[test] fn spirv_is_embedded() { assert!(ui_render::shaders::QUAD.vertex.len() > 5); assert_eq!(ui_render::shaders::QUAD.vertex[0], 0x0723_0203); }
```

- [ ] **Step 2: Run** `cargo test -p ui-render --test shader_layout`. Expected: FAIL (no shaders).
- [ ] **Step 3: Write the WGSL and `build.rs`.** `build.rs` parses each file (`common.wgsl` is prepended textually), validates, writes `<name>.vert.spv` / `<name>.frag.spv` into `OUT_DIR` with `naga::back::spv::write_vec` for each entry point (`vs_main`, `fs_main`), and emits `cargo:rerun-if-changed=shaders`. A validation error fails the build with the naga message.
- [ ] **Step 4: Run** `cargo test -p ui-render`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: Text: shaping, rasterising and the glyph atlas (`ui-text`)

**Files:**
- Create: `mobile/crates/ui-text/Cargo.toml`, `src/lib.rs`, `src/font.rs`, `src/shape.rs`, `src/atlas.rs`, `src/layout.rs`
- Test: in-file tests; font fixture via `include_bytes!("../../../../website/public/pdf-fonts/MPLUS1p-Regular.ttf")` in `#[cfg(test)]` only (OFL, already in the repo; not shipped).

**Interfaces:**
- Consumes: `ui_render::{Rect, Rgba, Scene, Glyph}`.
- Produces:
  - `font.rs`: `pub struct Font { /* owned bytes + face index */ }`, `impl Font { pub fn from_bytes(bytes: Vec<u8>, index: u32) -> Result<Font, TextError>; pub fn load_file(path: &std::path::Path) -> Result<Font, TextError> }`; `#[derive(Debug)] pub enum TextError { Io(std::io::ErrorKind), BadFont }` (implement `Display` by hand; no `thiserror`).
  - `shape.rs`: `pub struct ShapedGlyph { pub id: u16, pub x: f32, pub y: f32 /* pixels, pen position */ }`; `pub fn shape(font: &Font, text: &str, px: f32) -> Vec<ShapedGlyph>` (rustybuzz, direction and script guessed by rustybuzz).
  - `atlas.rs`: `pub struct GlyphAtlas`; `GlyphAtlas::new(initial: u32 /* 1024 */, max: u32 /* 2048 */)`; `pub fn get_or_insert(&mut self, key: GlyphKey, raster: impl FnOnce() -> Option<Bitmap>) -> Option<AtlasEntry>`; `pub fn begin_frame(&mut self)` (advances the LRU clock); `pub fn take_uploads(&mut self) -> Vec<AtlasUpload>`; `pub fn size(&self) -> u32`. Types: `#[derive(Hash, Eq, PartialEq, Clone, Copy)] pub struct GlyphKey { pub font_id: u32, pub glyph: u16, pub px_q: u16 /* size × 4 */ , pub subpx_x: u8 /* 0..4 */ }`, `pub struct Bitmap { pub w: u32, pub h: u32, pub left: i32, pub top: i32, pub data: Vec<u8> }`, `#[derive(Clone, Copy)] pub struct AtlasEntry { pub uv: Rect, pub left: i32, pub top: i32 }`, `pub enum AtlasUpload { Resize(u32), Region { x: u32, y: u32, w: u32, h: u32, data: Vec<u8> } }`.
  - `layout.rs`: `pub struct TextPainter { font: Font, font_id: u32, atlas: GlyphAtlas }` with `pub fn new(font: Font) -> Self`, `pub fn draw(&mut self, scene: &mut Scene, text: &str, origin: (f32, f32) /* baseline-left */, px: f32, color: Rgba)`, `pub fn atlas_mut(&mut self) -> &mut GlyphAtlas`. Rasterises with `swash` scaler (grayscale, hinting off) on cache miss.

Atlas rules: shelf packing with 1-pixel padding; on overflow first evict entries not used in the last 2 frames (least recently used first) and repack lazily (a full repack re-uploads everything as one `Region`); if still full, double the side up to `max` and emit `Resize`; if still full, return `None`. Upload data never contains anything but glyph coverage.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn shapes_memento_to_seven_advancing_glyphs() { /* shape(font,"Memento",32.0): len 7, x strictly increasing, all ids != 0 */ }
#[test] fn missing_glyph_renders_notdef() { /* shape(font,"\u{1F600}",32.0): one glyph with id 0; TextPainter::draw pushes 1 Glyph or 0 for empty .notdef, never panics */ }
#[test] fn cached_glyph_is_not_rasterised_twice() { /* get_or_insert twice with same key; raster closure call count == 1 */ }
#[test] fn packed_entries_never_overlap() { /* insert 500 random-size bitmaps (seeded LCG, no rand crate); assert pairwise uv rects disjoint incl. 1px padding */ }
#[test] fn atlas_grows_to_max_then_emits_resize() { /* initial 64, max 128: fill past 64×64; take_uploads contains Resize(128) */ }
#[test] fn atlas_evicts_lru_then_reports_full() { /* initial=max=64; frame 1 fill; begin_frame ×3; insert new -> Some (evicted old); fill again within one frame -> eventually None, no panic */ }
#[test] fn draw_pushes_one_glyph_per_visible_shaped_glyph() { /* "Memento" -> scene.instances().glyphs.len() == 7 */ }
```

- [ ] **Step 2: Run** `cargo test -p ui-text`. Expected: compile failure.
- [ ] **Step 3: Implement** to the interfaces above.
- [ ] **Step 4: Run** `cargo test -p ui-text && cargo clippy -p ui-text --all-targets -- -D warnings`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 4: Our Vulkan backend

**Files:**
- Create: `mobile/crates/ui-render/src/backend.rs` (the interface), `src/vulkan/mod.rs`, `src/vulkan/device.rs` (instance, physical-device choice, logical device, queue), `src/vulkan/swapchain.rs`, `src/vulkan/pipelines.rs`, `src/vulkan/ring.rs` (instance ring buffer), `src/vulkan/atlas_texture.rs`, `src/vulkan/select.rs` (pure helper functions)
- Modify: `mobile/crates/ui-render/Cargo.toml` (`ash` with `loaded` feature), `src/lib.rs`
- Test: in-file tests in `select.rs` and `ring.rs`

**Interfaces:**
- Consumes: `Scene`, `InstanceData`, `Size` (Task 1), `shaders::{SHADOW, QUAD, GLYPH}` (Task 2), `ui_text::AtlasUpload` is **not** imported (ui-render must not depend on ui-text): the backend takes its own `pub enum TextureUpload { Resize(u32), Region { x: u32, y: u32, w: u32, h: u32, data: Vec<u8> } }` defined in `backend.rs`; Task 5 maps one to the other.
- Produces:
  - `backend.rs`: `pub struct FramePacket { pub scene: Scene, pub uploads: Vec<TextureUpload>, pub clear: Rgba }`; `#[derive(Debug)] pub enum RenderError { Unsupported(&'static str), SurfaceLost, OutOfDate, Device(i32 /* VkResult */) }` with `Display`; `pub struct FrameStats { pub record_and_submit_us: u32 }`; `pub trait Backend { fn resize(&mut self, size: Size) -> Result<(), RenderError>; fn draw(&mut self, frame: FramePacket) -> Result<FrameStats, RenderError>; }`.
  - `vulkan/mod.rs`: `pub struct VulkanBackend`; `#[cfg(target_os = "android")] pub unsafe fn VulkanBackend::new_android(window: *mut std::ffi::c_void /* ANativeWindow */, size: Size) -> Result<VulkanBackend, RenderError>`; `impl Backend for VulkanBackend`; `impl Drop` waits for the device to be idle and destroys everything in reverse order.
  - `select.rs` (pure, platform-free): `pub fn choose_extent(caps_current: (u32, u32), caps_min: (u32, u32), caps_max: (u32, u32), wanted: Size) -> (u32, u32)`; `pub fn choose_format(available: &[(i32 /* VkFormat */, i32 /* colour space */)]) -> Option<(i32, i32)>` (prefer `R8G8B8A8_SRGB`, then `B8G8R8A8_SRGB`, both with `SRGB_NONLINEAR`; else `None`); `pub fn check_api_version(v: u32) -> Result<(), RenderError>` (needs ≥ 1.1); `pub fn find_memory_type(type_bits: u32, props: &[u32 /* flags per type */], want: u32) -> Option<u32>`.
  - `ring.rs` (pure): `pub struct Ring { capacity: u64, frames: u32 }` with `pub fn slice(&self, frame_index: u32, bytes: u64, align: u64) -> Option<std::ops::Range<u64>>` returning the region for that frame-in-flight; `None` when it does not fit (caller drops instances past the budget and logs `RingOverflow` once).

Backend rules: 2 frames in flight; FIFO present mode; one render pass, clear then load nothing; per-frame fence + semaphores; ring buffer 4 MiB host-visible coherent (2 MiB per frame); atlas texture `R8_UNORM` recreated on `Resize` (contents re-uploaded by the following `Region`); uploads via a staging buffer and `vkCmdCopyBufferToImage` with layout barriers; `OUT_OF_DATE`/`SUBOPTIMAL` → recreate swapchain then retry once next frame; `ERROR_SURFACE_LOST_KHR` → `RenderError::SurfaceLost`. Validation layers enabled only in debug builds when present.

- [ ] **Step 1: Write the failing pure tests**

```rust
#[test] fn choose_extent_uses_current_when_defined() { assert_eq!(choose_extent((1080,2400),(1,1),(4096,4096),Size{w:10,h:10}), (1080,2400)); }
#[test] fn choose_extent_clamps_wanted_when_current_is_undefined() { /* current = (u32::MAX,u32::MAX), wanted 5000×100 -> (4096,100) */ }
#[test] fn prefers_rgba_srgb_then_bgra_srgb() { /* VK_FORMAT_R8G8B8A8_SRGB=43, B8G8R8A8_SRGB=50, colour space 0 */ }
#[test] fn no_srgb_format_is_none() {}
#[test] fn rejects_vulkan_1_0() { assert!(matches!(check_api_version(ash::vk::API_VERSION_1_0), Err(RenderError::Unsupported(_)))); assert!(check_api_version(ash::vk::API_VERSION_1_1).is_ok()); }
#[test] fn memory_type_respects_type_bits_and_flags() {}
#[test] fn ring_slices_per_frame_do_not_overlap_and_respect_alignment() {}
#[test] fn ring_reports_overflow() { /* capacity 1024, frames 2, bytes 600 -> None */ }
```

- [ ] **Step 2: Run** `cargo test -p ui-render`. Expected: FAIL (missing).
- [ ] **Step 3: Implement** `select.rs`, `ring.rs`, then the Vulkan objects. Surface creation uses `VK_KHR_android_surface` (`ash::khr::android_surface`).
- [ ] **Step 4: Run** `cargo test -p ui-render && cargo clippy -p ui-render --all-targets -- -D warnings`, then `cargo ndk -t arm64-v8a check -p ui-render` (after Task 6 Step 1 installs the NDK and `cargo-ndk`; if they are not installed, do Task 6 Step 1 now). Expected: PASS and the Android check compiles.
- [ ] **Step 5: List changed files.**

---

### Task 5: Android host: Kotlin shell, JNI bridge, render thread, demo scene

**Files:**
- Create: `mobile/crates/platform-android/Cargo.toml` (`crate-type = ["cdylib", "rlib"]`, lib name `memento_android`), `src/lib.rs` (JNI entry points only), `src/host.rs` (UI-thread state), `src/render_thread.rs`, `src/demo.rs` (the demo scene), `src/stats.rs` (frame statistics), `src/logcat.rs` (`__android_log_write` via `ndk-sys`, tag `Memento`)
- Create: `mobile/android/settings.gradle.kts`, `build.gradle.kts`, `gradle.properties`, `gradle/wrapper/*` (generated), `gradlew`, `gradlew.bat`, `app/build.gradle.kts`, `app/proguard-rules.pro`, `app/src/main/AndroidManifest.xml`, `app/src/main/java/me/mementosite/app/MainActivity.kt`, `app/src/main/java/me/mementosite/app/NativeBridge.kt`, `app/src/main/res/values/strings.xml`, `app/src/main/res/xml/data_extraction_rules.xml`
- Test: in-file tests in `stats.rs`, `host.rs`, `render_thread.rs`

**Interfaces:**
- Consumes: `VulkanBackend`, `Backend`, `FramePacket`, `TextureUpload`, `RenderError` (Task 4); `TextPainter`, `AtlasUpload`, `Font` (Task 3).
- Produces (JNI, class `me.mementosite.app.NativeBridge`, all `external fun` in Kotlin, `extern "system" fn Java_me_mementosite_app_NativeBridge_*` in Rust):
  - `nativeCreate(fontPath: String): Long` → boxed `Host` pointer, 0 on failure.
  - `nativeSurfaceCreated(host: Long, surface: Surface, width: Int, height: Int): Boolean` → false with `Unsupported` logged when Vulkan 1.1 is missing.
  - `nativeSurfaceChanged(host: Long, width: Int, height: Int)`
  - `nativeSurfaceDestroyed(host: Long)` → returns only after the render thread has dropped the swapchain and surface.
  - `nativeFrame(host: Long, frameTimeNanos: Long): Boolean` → true when another frame is wanted.
  - `nativeTouch(host: Long, action: Int, x: Float, y: Float): Boolean` → true when a frame is wanted.
  - `nativeDestroy(host: Long)`
  - Rust: `render_thread.rs`: `pub struct RenderThread`; `pub fn spawn(backend: Box<dyn Backend + Send>) -> RenderThread`; `pub fn submit(&self, packet: FramePacket)` (bounded channel of 1, newest replaces a pending one); `pub fn resize(&self, size: Size)`; `pub fn stop(self)` (joins). `stats.rs`: `pub struct FrameStats` window of last 120 samples with `pub fn record(&mut self, ui_us: u32, render_us: u32)` and `pub fn summary(&self) -> Option<Summary>` where `Summary { frames: u32, ui_avg_us: u32, ui_p99_us: u32, render_avg_us: u32, render_p99_us: u32 }`.

Kotlin rules: `MainActivity` sets `FLAG_SECURE`, uses a `SurfaceView`, posts `Choreographer.FrameCallback` only while `nativeFrame` or `nativeTouch` asked for a frame (idle = no callbacks), forwards `MotionEvent` `ACTION_DOWN/MOVE/UP/CANCEL` (first pointer only in M0), loads `System.loadLibrary("memento_android")`, and on `nativeSurfaceCreated == false` replaces the content with a `TextView` showing `@string/vulkan_unsupported` ("This phone's graphics driver is not supported yet."). Font path: first existing of `/system/fonts/Roboto-Regular.ttf`, `/system/fonts/RobotoStatic-Regular.ttf`, `/system/fonts/NotoSans-Regular.ttf`. Manifest: no permissions, `allowBackup="false"`, `dataExtractionRules` excluding everything, `screenOrientation` unspecified (rotation must work), `android:hasCode="true"`.

Demo scene (`demo.rs`, `pub fn build(scene: &mut Scene, text: &mut TextPainter, size: Size, t: f32, animating: bool)`): background `Rgba(246, 244, 239, 255)`; three cards 24 px margins, radius 20, white fill, 1 px border `Rgba(0,0,0,20)`, shadow blur 24 `Rgba(0,0,0,40)`; titles "Memento", "Notes · Vault · Prompts · Links", and the last frame's stats text ("ui 0.42 ms · gpu-submit 0.31 ms"). When `animating`, the middle card's y offsets by `sin(t * 2π / 1.6 s) * 12 px`. A tap toggles `animating`; when not animating and no touch is in progress, `nativeFrame` returns false (no further frames).

Stats: once per second while frames are drawn, logcat line `frames=<n> ui_avg_us=<a> ui_p99_us=<b> render_avg_us=<c> render_p99_us=<d> atlas=<side>`.

- [ ] **Step 1: Write the failing tests**

```rust
// stats.rs
#[test] fn summary_reports_avg_and_p99() { /* record ui 1..=100 us; ui_avg_us == 50, ui_p99_us == 99 */ }
#[test] fn empty_stats_have_no_summary() {}
// render_thread.rs (uses a FakeBackend that records calls and can block)
#[test] fn newest_packet_replaces_pending_one() { /* block fake in draw; submit 3; unblock; fake saw packet 1 then 3 */ }
#[test] fn surface_lost_stops_render_thread() { /* fake returns SurfaceLost; stop() returns promptly; no further draw calls */ }
#[test] fn stop_joins_and_drops_backend() { /* fake sets flag in Drop */ }
// host.rs
#[test] fn idle_after_toggle_requests_no_frames() { /* Host::frame(t) with animating=false and no touch -> false; tap -> true */ }
```

- [ ] **Step 2: Run** `cargo test -p platform-android`. Expected: FAIL.
- [ ] **Step 3: Implement** the Rust crate (`Host` holds `TextPainter`, `Scene`, `RenderThread`, `FrameStats`, `animating`, `last_size`; `jni` 0.22 for strings and the `Surface`, `ndk::native_window::NativeWindow::from_surface` for the window pointer; every entry point in `catch_unwind`).
- [ ] **Step 4: Generate the Gradle wrapper** with the cached distribution: `~/.gradle/wrapper/dists/gradle-9.3.1-all/*/gradle-9.3.1/bin/gradle -p mobile/android wrapper --gradle-version 9.9.0 --distribution-type bin`. Write the Gradle files: plugin `com.android.application` 9.5.1 (AGP 9 has built-in Kotlin; add `org.jetbrains.kotlin.android` only if the build asks for it), `namespace = "me.mementosite.app"`, `applicationId = "me.mementosite.app"`, Java/Kotlin target 17, release `isMinifyEnabled = true`, `ndk { abiFilters += listOf("arm64-v8a", "x86_64") }`, `jniLibs` from `src/main/jniLibs` (filled by Task 6's script), no other dependencies.
- [ ] **Step 5: Run** `cargo test -p platform-android && cargo clippy --workspace --all-targets -- -D warnings`. Expected: PASS.
- [ ] **Step 6: List changed files.**

---

### Task 6: Build, run on the phone, measure, document

**Files:**
- Create: `mobile/scripts/build-android.sh`, `mobile/scripts/measure.sh`, `mobile/README.md`
- Modify: `mobile/docs/specs/2026-11-09-rust-native-clients-design.md` §4.3 (add a "Measured on <phone>, <date>" column)

- [ ] **Step 1: Install the toolchain (dev machine only).** `sdkmanager "ndk;30.0.16248370"`, `cargo install cargo-ndk --version 4.1.2 --locked`. Record both in `mobile/README.md` with the Rust targets `aarch64-linux-android` and `x86_64-linux-android` (already installed).
- [ ] **Step 2: Write `build-android.sh [debug|release]`:** sets `ANDROID_NDK_HOME` to `$HOME/Library/Android/sdk/ndk/30.0.16248370` unless already set, runs `cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build -p platform-android [--release]`, then `./gradlew assembleDebug` or `assembleRelease`. `set -euo pipefail`; exits non-zero on any failure.
- [ ] **Step 3: Write `measure.sh`:** installs the APK with `adb install -r`, starts `me.mementosite.app/.MainActivity`, waits for the first `frames=` logcat line (timeout 20 s, using `adb logcat -m`), collects 10 stats lines while animating, then prints `adb shell dumpsys meminfo me.mementosite.app` `TOTAL PSS` and the APK size. Prints a one-line summary. It reads logs only from tag `Memento`.
- [ ] **Step 4: Build.** Run `mobile/scripts/build-android.sh debug`. Expected: `BUILD SUCCESSFUL`, APK at `mobile/android/app/build/outputs/apk/debug/app-debug.apk`.
- [ ] **Step 5: Run on a device.** Ask the maintainer to connect their phone with USB debugging (or create an emulator `x86_64` API 36 image if they prefer). Run `measure.sh`. Expected: cards, shadow and text visible; logcat stats lines; tap stops the animation and the stats lines stop (idle = no frames); rotate → redraws at the new size; home → back → redraws; no crash in `adb logcat -b crash`.
- [ ] **Step 6: Release build and measure.** `build-android.sh release` (debug-signed for local install), `measure.sh` again. Record ui p99, render p99, TOTAL PSS idle and animating, and APK size in the spec §4.3 table.
- [ ] **Step 7: Full checks.** From `mobile/`: `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`. Expected: all pass. Remove anything the run created outside ignored build folders; `git status` shows only the intended files.
- [ ] **Step 8: List changed files and measured numbers** for the maintainer.

---

## Execution notes (2026-11-09)

Built task by task with a review after each; whole-milestone review clean after one fix wave. Ran on a POCO X8 Pro: correct rendering, smooth animation, rotation, home/back and screen off/on all fine; UI 0.29 ms + GPU submit 0.15 ms per frame. PSS was not measured then (it needs adb).

### Decisions taken during execution

- install NDK 30.0.16248370 and cargo-ndk 4.1.2 at controller level before Task 4 (started in background at setup). Why: T4 Step 4 needs them. Cost if wrong: ~1 GB SDK download on the dev machine, removable with sdkmanager --uninstall.
- rename the stats window in platform-android/src/stats.rs from `FrameStats` to `StatsWindow` (keep `Summary`). Why: avoids clashing with ui_render::FrameStats in the same crate. Cost if wrong: a rename.
- platform-android puts `jni`, `ndk`, `ndk-sys` under `[target.'cfg(target_os = "android")'.dependencies]` and gates lib.rs JNI entry points and logcat.rs behind `cfg(target_os = "android")`; host.rs, render_thread.rs, stats.rs, demo.rs stay platform-free so `cargo test` runs on the Mac. Cost if wrong: small cfg rework.
- glyph atlas uses separate texture (binding 0) + sampler (binding 1) instead of a combined image sampler. Why: WGSL has no combined image samplers. Cost if wrong: Task 4 descriptor layout change only.
- Vulkan clip space is y-down, so vertex shaders map pixels with clip = (2x/w - 1, 2y/h - 1); SPIR-V lang version <= 1.3 for Vulkan 1.1. Cost if wrong: upside-down frame, caught on device in Task 6.
- ui-text GlyphAtlas gains `generation()` (bumped on repack, not grow), `reupload_all()` (Resize + full Region, discarding queued uploads) and an initial Resize from new(). So Task 5 must call begin_frame each frame, rebuild the scene once if generation changed during the build, and call reupload_all on surface/texture recreation. Cost if wrong: small API change in ui-text + host.
- Vulkan backend reports non-fatal conditions through `take_warnings() -> Vec<&'static str>` (no logger in ui-render; Task 5 drains and logs to logcat). Why: keeps ui-render free of platform logging. Cost if wrong: small API change.
- swapchain preTransform = currentTransform, no pre-rotation in M0; rotation correctness checked on device in Task 6. Cost if wrong: slight extra compositor work on rotated phones.
- supersedes the earlier preTransform ruling: use preTransform = IDENTITY (when supported) so the compositor rotates; currentTransform without pre-rotating content draws rotated phones wrong. Cost if wrong: small compositor cost on rotation; pre-rotation can come later.
- Task 5 host: begin_frame each frame, one bounded rebuild if atlas generation changed, reupload_all on every new surface, drop uploads while no surface; render thread drops backend on Device/Unsupported, waits on SurfaceLost, retries OutOfDate; warnings drained on render thread through an injected log sink. Why: keeps render_thread.rs platform-free and testable. Cost if wrong: host-only rework.
- font load failure shows its own message (@string/font_missing) instead of the Vulkan-unsupported text. Why: accurate error for the user. Cost if wrong: one string.
- Task 5 Important 1 (unbounded Vulkan waits can ANR surfaceDestroyed) is fixed in ui-render by the Task 5 implementer: acquire and per-frame fence wait use a 1 s timeout; TIMEOUT/NOT_READY = skipped frame (Ok, no draw), not a Device error. Why: bounds the join. Cost if wrong: a skipped frame under heavy GPU stalls.
- promote Task 5 Minor 1 (resize error drops packet/uploads) and Minor 3 (setContentView inside surfaceCreated → post to decorView) into fix round 1. Why: both affect the first device run in Task 6 and are one-liners. Cost if wrong: none.
- Task 6 release build is signed with the debug keystore for local install/measurement only (no release keystore in M0). Why: store signing is Milestone 4. Cost if wrong: none for M0.
- final fix wave = Important 1 (correct the ANR-bound comment; API 30–31 may ignore finite acquire timeouts), Important 2 (README GPU-debug-layer setup + logcat validation check), Important 4 (TextPainter::with_atlas + generation-rebuild seam test), Minor 1 (ExtentMismatch warning), Minor 2 (README cargo-ndk clippy), Minor 3 (rust-toolchain.toml 1.99 + rust-version, README JDK 17), Minor 8 (measure.sh asserts no frames= while idle), plus cheap triage items: notdef test exact, gated tests fail instead of hang, gradle distributionSha256Sum, collapse pending_uploads to last Resize+Region in extend. Why: cheap and they unblock later milestones. Cost if wrong: small.
- deferred to the Milestone 2 plan (not M0): Important 3 (persistent instance/device/pipelines across surfaces, created on the render thread), Minor 5 (move take_warnings into Backend, API-neutral RenderError, move render_thread/stats out of platform-android), Minor 6 (atlas staging memory vs §4.3), Minor 7 (text blending gamma), Minor 9 (JNI handle table before M1 keys), AA bound inflation, blur=sigma vs CSS radius, backend recovery after Device/SurfaceLost, insets API, dp scaling. Why: they are framework design work, not M0 shell fixes. Cost if wrong: M0 stays a demo with those known limits.

### Deferred to Milestone 2

Persistent Vulkan instance/device/pipelines across surfaces (created on the render thread); API-neutral `RenderError` and `take_warnings` on `Backend`; move `render_thread`/`stats` out of `platform-android`; atlas staging memory vs §4.3; text blending gamma; JNI handle table before keys live behind `Host`; AA inflation of quad/shadow bounds; blur = σ vs CSS radius; backend recovery after Device/SurfaceLost; system-bar insets; dp scaling; spring-based stop of animations.

- 2026-11-10 (maintainer request): manifest requires `android.hardware.vulkan.version` 0x401000 (1.1) so the Play Store hides the app from phones without it; the renderer now asks for the newest Vulkan the loader and device both have, capped at 1.4 (`select::requested_api_version`), floor still 1.1, and logs `vulkan=<major>.<minor>` at surface creation. No 1.2+ feature was used then; a GLES or CPU fallback renderer stays a later option if Play device reports show a need.
