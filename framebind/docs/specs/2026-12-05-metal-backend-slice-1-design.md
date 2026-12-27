# Metal backend, slice 1: the position-coordinate set, headless on the Mac (design)

**Date:** 2026-12-05
**Status:** approved by the maintainer on 2026-12-06, with §7's five changes and the rule 17 exception (§3) approved on 2026-12-05. The plan is `docs/plans/2026-12-05-metal-backend-slice-1.md`. Amended by the maintainer on 2026-12-06 after the measurement of §5.7 step 1: the Metal comparison's bound (constraint 5, §3). Built on 2026-12-06 ([plan](../plans/2026-12-05-metal-backend-slice-1.md), commits `9e8302ab`, `d2a84f72`, `3c91be9c`, `804c4314`, the final review's fix wave and the docs of its task 8, the last two uncommitted); the closing runs passed on that code; the departures and the facts verified on the Mac are in the plan's "Execution notes", and the decision is [D-RENDER-23](../decisions.md#d-render-23).
**Surfaces:** `crates/framebind-render` only: a new private module `metal` (`src/metal.rs`, `src/metal/`), a new build-time file `shaders/msl.rs` and slot file `shaders/slots.rs`, and small additive edits to shared files (listed in §5.9). No public name is added.
**Decision label (proposed):** D-RENDER-23, the Metal backend. `docs/decisions.md` has D-RENDER-20 and D-RENDER-22 as headings; D-RENDER-21 is claimed as a label twice (the stage 3 plan for incremental present, the scale-transform design for linear glyph sampling) and is not a heading, so the next free id is 23.
**Read first:** [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) §3, §14, §15, §16; [`2026-11-15-apple-bindings-experiment.md`](2026-11-15-apple-bindings-experiment.md); `docs/decisions.md` D-RENDER-01, D-RENDER-02, D-RENDER-15, D-SCOPE-11, D-IOS-01, D-IOS-05, D-IOS-08, D-IOS-14, D-TEST-12.

Paths are relative to `framebind/`. "To verify" marks a statement the builder checks on this Mac before code relies on it.

## 1. Intent and the why

iOS work starts now, in parallel with the Android track (the maintainer, 2026-12-05). This changes the order of D-IOS-01, which put iOS after Android v1; the decision update is owed (§10).

This slice proves one thing: that Metal draws Framebind's shaders correctly on Apple's GPU. It draws scenes off-screen on this Mac (Apple M4) with the same WGSL the Android build uses, translated by naga to MSL, and compares each image with the CPU reference renderer. It builds on code that is stable and in force on Android today: stage 0b's position-coordinate shaders, the packer in `pack.rs`, the upload plan and the draw plan. Both later Apple hosts reuse it: the iOS host (D-IOS-01) and the macOS host (the iOS host design §1.1).

## 2. Constraints

Each is a fact the design rests on.

1. **Every existing SPIR-V module's words stay unchanged.** `existing_spirv_words_are_unchanged` and `the_clamped_and_opaque_words_are_unchanged` (`src/shaders/tests.rs`) pin them by FNV-1a hash, and stages 0 to 3 rest on them. So the iOS design's `CLIP_Y` line in `common.wgsl` (§3.3 item 1) is not allowed. Metal's y-up clip space is handled on the Metal side only (§4.2, choice 1).
2. **Android builds and behaviour do not change.** The Vulkan code compiles in macOS host tests as today. On every non-Apple target the build script writes the same files as today and the library has the same code.
3. **New dependencies and build changes need the maintainer's yes** (rules 3 and 4). §7 lists each; the maintainer approved all five on 2026-12-05. Any change beyond them comes back to the maintainer.
4. **`unsafe` only in `framebind-render`** (rule 9). `objc2-metal` marks some methods `unsafe` (buffer binds, `setVertexBytes`, draws, raw buffer writes and reads). Each block has a `// SAFETY:` comment that names the duty and the code that keeps it (guideline 58); an `unsafe fn` has a `# Safety` section (rule 95).
5. **The GPU does not match the CPU reference byte for byte.** Rounding, `exp` and `sqrt`, the rasteriser's sub-pixel snap and edge coverage differ (the table in `src/testing/reference.rs`). The bound is the device bound of `src/identity.rs`: `MAX_DEVICE_CHANNEL_DELTA` = 4 levels and `MAX_DEVICE_DIFFERING_PIXELS_PER_TEN_THOUSAND` = 15, checked by `meets_coordinates_bound`. On the fuzzer's 64 by 64 surface (4,096 pixels) that is at most 6 differing pixels (4,096 × 15 / 10,000 = 6.144, rounded down). A scene beyond the bound is a defect to investigate, never a reason to widen the bound. The fit is not measured: D-RENDER-15 set this bound from one GPU against itself (two routings on the Mali-G720, 3.5 million pixels). No test or lab check in the repository compares a GPU image with the CPU reference (searched: the lab's readback compares two GPU images, and D-TEST-05's lavapipe goldens are not built), so §5.7 step 1 measures first.

   **Amendment (the maintainer, 2026-12-06).** Step 1 measured 10,000 fuzzer seeds per darkening. The device bound's pixel count does not fit Metal against the CPU reference: about half of the scenes differ by one level over more than 6 pixels (the GPU's blend and sRGB-encode rounding, and a translucent clear one level low when the pass holds a draw; the table's "Quads", "Blending" and "sRGB" rows allow a GPU's rounding). Every difference above 4 levels came from a non-finite input or from a drawn edge within 1/256 px of a pixel centre. The Metal bound is therefore: no pixel more than 4 levels from the reference in any channel (`MAX_METAL_CHANNEL_DELTA` = 4), any number of pixels at 1 to 4 levels, with scenes holding a non-finite value (a new "Non-finite values" row of the table: not claimed equal) or a drawn edge within 1/256 px of a pixel centre (the "Coverage" row) left out. It held on every remaining scene (5,817 and 5,799). An exact test guards against a uniform bias: opaque greys, mid-tones and clears match byte for byte. The fuzz test runs 2,000 seeds per darkening. The device bound of `identity.rs` stays as it is: it is D-RENDER-15's comparison of one GPU against itself.
6. **The scenes the render crate's tests can reach:** the fuzzer (`testing::reference::fuzz`, crate-private test code) and hand-built scenes. The gallery's scene set (S1 to S9 today; `framebind-gallery`, `scene_set`) is out of reach without a public entry point (§4.2, choice 2).
7. **Toolchain on this Mac (checked 2026-12-05):**
   - Xcode 27.0 beta (build 27A5218g) is at `/Applications/Xcode-beta.app`. It is not the active developer directory: `xcode-select -p` gives `/Library/Developer/CommandLineTools`. It is used per command through `DEVELOPER_DIR`, without changing system settings (D-IOS-14); `sudo xcode-select` is not part of any plan.
   - With `DEVELOPER_DIR` set, the iPhoneOS 27.0 and iPhoneSimulator 27.0 SDKs are present.
   - `xcrun --find metal` finds the Xcode toolchain's `metal`, but compiling with it fails: `cannot execute tool 'metal' due to missing Metal Toolchain; use: xcodebuild -downloadComponent MetalToolchain`. So no `.metallib` can be built today, and no offline MSL compile can run.
   - `xcrun simctl list runtimes` is empty. No Simulator runtime is installed, and none is planned (D-IOS-14 supersedes D-IOS-03).
   - The disk has about 9.6 GiB free.
   - `MTLCreateSystemDefaultDevice` returns the Apple M4 from an agent's shell here (a two-line Swift probe, deleted after the run).
   - Rust 1.100.0 is pinned with the Android targets only; macOS host tests need no new target.
8. **The neutral pieces live under `vulkan/` today:** `plan_uploads` and `queue_uploads` (`vulkan/upload_plan.rs`), `WarningLog` (`vulkan/warnings.rs`), `plan_draws` and its step types (`vulkan/draw_plan.rs`, `pub(super)`), `AtlasUse` (`vulkan/frame.rs`, `pub(super)`), `RING_BYTES` (private in `vulkan/mod.rs`) and the `*_LAYOUT` tables (`vulkan/pipelines.rs`, typed by `vk::Format`). `upload_plan.rs`, `warnings.rs` and `draw_plan.rs` use no `ash` type; `frame.rs`, `mod.rs` and `pipelines.rs` do. Rule 20 forbids copies, so Metal reaches these pieces where they are (§4.2, choice 3).
9. **Size and names:** a file at most 3,500 lines, a source file aiming at 1,500 (rule 18); a non-test function at most 100 lines, 4 levels of nesting, complexity 25 (rules 19, 96); tests in their own files; module names short full words (rule 81); no new `mod.rs` (rule 84); test names at most 8 words (rule 88).
10. **Shared folder.** Another session (`claude2`) works in `framebind/` on Android and renderer work. Metal lives in new files; each edit to a shared file is small and additive, and the builder reads `git diff` of a shared file before editing it. The work is committed with a temporary index (`GIT_INDEX_FILE`), holding only this slice's files, when the maintainer asks for the commit.
11. **A Mac with no Metal device**, or a sandbox where `MTLCreateSystemDefaultDevice` returns nil, is possible; the tests' behaviour there is choice 4 (§4.2).

## 3. Goals, non-goals, anti-goals

**Goals**

- A private `metal` module in `framebind-render`, compiled only for `cfg(target_vendor = "apple")`.
- MSL generated at build time from the same WGSL by naga's MSL backend, for the five shaders of the position-coordinate set, and compiled at run time in Mac tests.
- The position-coordinate set: `shadow_position`, `quad_position`, `glyph_position`, `color_glyph_position` and `line` (Vulkan's `PipelineSet::Position` draws lines with `line.wgsl`). Every scene kind is covered: quads, shadows, lines, grey glyphs (nearest and scaled), colour glyphs, with darken.
- Scenes drawn off-screen on the Mac's GPU and compared with `testing::reference::render` within the device bound.
- Pipeline-creation tests and a slot test.
- The Metal frame loop's decisions in pure code, tested with a fake, as `vulkan/flow.rs` is.
- Zero Rust heap operations on a steady frame.
- The wipe duties of rule 8 for what this slice holds (§5.6).

**Non-goals (later slices, §8)**

- The clamped set, the opaque path (pass A, pass B, depth), partial redraw, the stage switches on Metal.
- The flat opaque fill. It does not fit this set: a plain-packed frame has an empty opaque array, because interiors come only from `pack_split`, whose strips are clamped quads. It could be at most a pipeline-creation test with hand-packed instances; it comes with the opaque path instead.
- An implementation of `Backend` (`resize`, `draw` with a present, `purge`), a `CAMetalLayer`, a drawable, an iOS or macOS host, a `.metallib`.
- The gallery's scene set (§4.2, choice 2).
- A native twin and benchmark (rule 17). This is a recorded exception for slice 1, approved by the maintainer on 2026-12-05: the slice has no app, no window and no screen, so there is nothing to compare against SwiftUI. It is proven against the CPU reference only. The SwiftUI twin and its recorded comparison are owed by the iOS host slice (§8 item 9), as each Android page brought its Compose twin.

**Anti-goals**

- Changing any SPIR-V word.
- Growing the Android dependency tree (D-SCOPE-11).
- Colliding with `claude2`'s in-flight files: no reformat, rename or move in a shared file.
- Widening the device bound to make a scene pass. (The Metal comparison has its own bound since the amendment of 2026-12-06, constraint 5; the device bound is unchanged.)
- A test that passes when Metal is absent (rule 65), except in a run that opts out by name (choice 4).

## 4. Approaches

### 4.1 A and B

| | A: Metal headless on this Mac, the position set | B: parity with every Vulkan set |
| --- | --- | --- |
| Scope | One pipeline set, off-screen, `cargo test` | Clamped set, opaque path with depth, darken and scale in every set, partial redraw, stage switches |
| Needs | `objc2` crates, naga `msl-out` | All of A, plus depth textures, the split packer's layouts, the retention question on Metal |
| Proves | Metal draws the shaders correctly on Apple's GPU | Metal draws every frame Vulkan draws |
| Risk | Low: stage 0b is in force and stable | High: stages 1 to 3 still change on Android |

**A is chosen (the maintainer, 2026-12-05).** It proves the hard part (shaders, slots, coordinates, uploads, the bound) on code that no longer moves, and touches nothing `claude2` changes. B is the ordered list of §8.

### 4.2 Smaller choices inside A

**Choice 1: Metal's y-up clip space.** Fragment `@builtin(position)` is in framebuffer pixels from the top left in both APIs, so `outside_clip` and every position-derived coordinate are unchanged. Only the vertex stage's clip-space y differs. A row flip at readback is not an option: the position shaders read the fragment position, which a flipped draw changes.

| Option | Trade-off |
| --- | --- |
| a. An MSL-only `to_clip`, composed in `build.rs` as a text step on a copy of `common.wgsl` (the pattern of `shaders/compose.rs` for pass B) | `common.wgsl` and every SPIR-V word stay. The step asserts the exact `to_clip` text occurs once, so an edit to `common.wgsl` fails the build instead of drawing upside down. Negation is exact in `f32`, so the clip y is the exact negation of Vulkan's |
| b. A viewport with negative height (`MTLViewport { originY: h, height: -h }`) | No shader change. Apple's headers (`MTLViewport` is six `double`s) say nothing on negative heights: unverified, and the validation layer may refuse it |
| c. naga's own flip | naga 30.0.1's MSL backend has no coordinate-space option (searched: only the SPIR-V backend has `ADJUST_COORDINATE_SPACE`) |
| d. Standard y-up WGSL with naga's SPIR-V flip on | Changes every SPIR-V word: refused by constraint 1 |
| e. A pipeline-overridable constant in `common.wgsl` | Changes the SPIR-V words: refused |
| f. A text replace in naga's MSL output | Depends on naga's generated names, which change between versions |

**Recommended: a.** The tests that prove it: `msl_prelude_changes_only_to_clip` (the composed prelude equals `common.wgsl` except for the one function) and `a_top_left_quad_lands_top_left` (a red quad in the top-left quarter and a green one in the bottom-right: the pixels read back where the scene put them). The second fails when the swap is removed (rule 65). Every reference comparison would also fail on a flipped image.

**Choice 2: the gallery's scene set now or later.**

| Option | Trade-off |
| --- | --- |
| Now | Real screens (text, icons, sheets) in this slice. Needs a narrow public test-support entry point in `framebind-render` (for example a function that draws a scene off-screen with Metal and returns an `Image`), so a new public name and the maintainer's word; the gallery's tests then depend on an Apple-only API |
| Later | No public name now. The fuzzer and hand-built scenes cover every kind, every clip case, darken and scaled glyphs |

**Recommended: later**, as its own step once this slice passes (§8 item 1), with the public name proposed then.

**Choice 3: the instance-layout table and the other shared pieces.**

| Option | Trade-off |
| --- | --- |
| a. The neutral table now: `InstanceLayout` moves off `vk::Format` into `instances.rs`, Vulkan maps it | One table, ready for iOS. Edits `vulkan/pipelines.rs` and `pipelines/pass_b.rs`, which `claude2` edits |
| b. A Metal-side copy of the layouts | Two tables: breaks rule 20 |
| c. A Metal mapping function over the existing table (`vk::Format` to `MTLVertexFormat`), reached by one `pub(crate) use` line | One table; `pipelines.rs` untouched. Metal reads `vk::Format`, so it depends on `ash` types until the neutral move lands |

**Recommended: c now, a later.** The same holds for the other pieces of constraint 8: Metal reaches them through `pub(crate)` visibility (§5.9). The cost is stated: on iOS `ash` leaves the build (D-SCOPE-11), and the `vulkan` module with it, so the neutral move, a pure move (guideline 61) with no behaviour change, lands before the iOS host step (§8 item 9).

**Choice 4: a Mac with no Metal device**, or a sandbox where `MTLCreateSystemDefaultDevice` returns nil.

| Option | Trade-off |
| --- | --- |
| Fail loudly, naming the cause | A test cannot pass without Metal (rule 65). A machine with no GPU fails `cargo test --workspace` |
| Skip with a printed reason | Keeps the run green where Metal is missing, and hides a broken suite on any machine |
| Fail unless an environment variable opts out | Green where opted out; one more switch to document and keep |

**Settled: fail loudly by default, with a named opt-out** (the coordinator's call, 2026-12-05). With no device, every device test fails with `RenderError::Unsupported("metal")` in its message. A run that sets `FRAMEBIND_METAL_TESTS=skip`, that exact value, makes each device test return early after printing one line that names the variable; any other value, or none, still requires the device. Tests that need no device (the MSL text, the slots, the push block, the formats, the loop with its fake, the timeout) run in every case. One crate-private helper reads the variable, and `only_the_exact_skip_value_skips_metal` holds that unset, empty, `0` and `SKIP` all require the device. The variable is documented in `docs/guides/testing.md` (§10).

Why: every session's `cargo test --workspace` on this Mac, `claude2`'s included, then depends on Metal access. The probe of constraint 7 shows one agent's shell here gets the device; other sessions' sandboxes are not probed. Without an opt-out, a session whose sandbox has no GPU could not run the rest of the suite at all; with a silent skip, a broken suite hides. The builder runs the suite from a second session before the change lands, and reports whether that session needed the opt-out. A Mac CI runner without a GPU (none exists for Framebind) reopens the question.

**Choice 5: the bounded completion wait.**

| Option | Trade-off |
| --- | --- |
| `MTLSharedEvent`: the command buffer signals a rising value; the CPU calls `waitUntilSignaledValue:timeoutMS:` (macOS 12, iOS 15: the SDK header) | One object for the backend's life, no block, no per-frame closure, no new crate |
| `addCompletedHandler` with a `block2` block signalling a `Condvar` | One more crate (`block2`) and a block copy per frame |
| `waitUntilCompleted` | No timeout: refused by D-RENDER-07 |

**Recommended: the shared event.** `block2` and `objc2-quartz-core` are then needed only with the `CAMetalLayer` step (`addPresentedHandler`, the layer). How an error status of the command buffer is read after the wait is an open question (§9).

**Choice 6: the samplers.** WGSL's glyph shaders declare three bindings: the atlas (0), the nearest sampler (1), the linear sampler (2). Options: two `MTLSamplerState` objects at sampler slots 0 and 1, or naga inline samplers (`constexpr sampler` in the MSL). **Recommended: sampler states**, which mirror Vulkan's two samplers one to one (`atlas_sampler_info`, `linear_atlas_sampler_info`) and keep the naga options small.

**Choice 7: an offline MSL compile check** (the coordinator's question). It needs the Metal Toolchain component, which is missing (constraint 7). A test that runs only when the tool is found passes without checking anything where it is not. **Recommended: not in slice 1.** Run-time compilation is the path the tests rely on; the offline compile joins the `.metallib` step (§8 item 8).

## 5. The design

### 5.1 The module's parts

| Part | File | What it does |
| --- | --- | --- |
| Root | `src/metal.rs` | `Renderer` (device, queue, pipelines, atlases, ring, staging, shared event, off-screen target); constants; error mapping; `#![cfg_attr(not(test), expect(dead_code, reason = "only tests draw with Metal in this slice"))]` |
| Device | `metal/device.rs` | `MTLCreateSystemDefaultDevice`, one command queue, the shared event, shared buffers with a wipe |
| Pipelines | `metal/pipelines.rs` | The MSL text (`include_str!` from `OUT_DIR`), the run-time library compile, five render pipeline states, vertex descriptors, the two sampler states |
| Layout | `metal/layout.rs` | `vk::Format` to `MTLVertexFormat` (F4 to `Float4`, F1 to `Float`, `U16X4` to `UShort4`, U1 to `UInt`) and the descriptor from an `InstanceLayout` |
| Atlases | `metal/atlas.rs` | The grey (`R8Unorm`) and colour (`RGBA8Unorm_sRGB`) textures, private storage; resize, regions and clears from `plan_uploads` |
| Staging | `metal/staging.rs` | One shared buffer per frame slot; the wipe-then-write order of `vulkan/staging.rs` |
| Encoding | `metal/encode.rs` | One frame: blit encoder for uploads, render encoder walking `plan_draws` |
| Loop | `metal/flow.rs` | `MetalLoop`, the frame's decisions, behind the `MetalOps` trait; pure |
| Target | `metal/target.rs` | The off-screen `RGBA8Unorm_sRGB` texture (private) and a shared readback buffer, wiped after each read |
| Slots | `shaders/slots.rs` | The slot numbers, one table read by `build.rs` and by `metal/pipelines.rs` (both through `#[path]`); no naga type |
| MSL prelude | `shaders/msl.rs` | The `to_clip` swap and the list of the five shaders, as plain text functions with no naga type (as `shaders/compose.rs`), included by `build.rs` and by `metal/tests/msl.rs` |

Constants: `FRAMES_IN_FLIGHT` (2, shared with Vulkan), `RING_BYTES` (4 MiB, shared), `WAIT_TIMEOUT_MS: u64 = 1_000` (the `u64` of `waitUntilSignaledValue:timeoutMS:`, rule 86; its doc names `vulkan::WAIT_TIMEOUT_NS` as its twin and a test holds them equal), `MAX_TEXTURE_SIDE_PX: u32 = 16_384` (Apple's feature-set table for the GPU families iOS 16 runs on: to verify). Each bound gets a row in `docs/architecture.md` §14 (guideline 36).

### 5.2 Shared with Vulkan, and new

| Shared, unchanged | New for Metal |
| --- | --- |
| The WGSL sources, `common.wgsl` included | The MSL prelude (one function differs) |
| `Scene`, the instance structs, `pack_instances` and `Ring` (`pack.rs`) | The ring as one shared `MTLBuffer` |
| `queue_uploads`, `plan_uploads` | Blit copies and render-pass clears of the atlases |
| `plan_draws` with `FrameLayout::Plain` and `PipelineSet::Position`, `PipelineRef::binding` | The mapping of each `Step` to encoder calls |
| The `*_LAYOUT` tables, `PUSH_CONSTANT_BYTES` | The format mapping and vertex descriptors |
| `WarningLog`, the warning kinds (`RingOverflow`, `FenceTimeout`) | The shared-event wait |
| `compare_rgba`, `meets_coordinates_bound`, `testing::reference::render` | The off-screen target and readback |
| The staging rules and constants | The staging buffers |

### 5.3 MSL generation and the slot table

`build.rs` gains one gated step. The script is compiled for the host, so `cfg!(target_vendor)` inside it reads the Mac, not the target; the step reads `CARGO_CFG_TARGET_VENDOR` at run time and writes MSL only when it is `apple`. For the five shaders of the set it composes the prelude (`shaders/msl.rs`: `common.wgsl` with the swapped `to_clip`), parses and validates as today, and writes `<name>.metal` with `naga::back::msl::write_string`. It asserts that the translated entry point names are `vs_main` and `fs_main`, so the Rust side can name them. naga's MSL options sit in `build.rs` beside the SPIR-V options, so the test that checks the prelude needs no naga feature: it includes `shaders/msl.rs` and compares its output with `common.wgsl` as text.

naga's options:

- `lang_version: (2, 4)`, the MSL of iOS 15 and macOS 12 and later. D-IOS-02 sets iOS 16 as the minimum, so 2.4 is within it (to verify that naga writes nothing newer for these shaders);
- `per_entry_point_map` for `vs_main` and `fs_main`: the bindings below and `immediates_buffer: Some(1)`;
- `inline_samplers` empty (choice 6); `fake_missing_bindings: false`, so a binding missing from the table fails the build;
- `PipelineOptions { entry_point: None, vertex_pulling_transform: false, .. }`: both stages in one source, and Metal's `[[stage_in]]` fetches the instance attributes through the vertex descriptor.

The slot table (`shaders/slots.rs`):

| Resource | Stage | Metal slot | WGSL |
| --- | --- | --- | --- |
| Instance buffer, per-instance step, stride of the layout | vertex | buffer 0 (vertex descriptor) | `@location(0..n)` |
| Push block, 32 bytes | vertex | buffer 1 | `var<immediate> pc` |
| Atlas texture | fragment | texture 0 | `@group(0) @binding(0)` |
| Nearest sampler | fragment | sampler 0 | `@group(0) @binding(1)` |
| Linear sampler | fragment | sampler 1 | `@group(0) @binding(2)` |

The position fragment stages read no push constant (the vertex stage divides the glyph source rectangle by the atlas side), so the fragment stage has no buffer; the slot test confirms what naga wrote.

Run-time compile: `newLibraryWithSource:options:error:` with the language version set to 2.4 and fast math off (`fastMathEnabled = NO`, or `mathMode = .safe` where the SDK and `objc2-metal` offer it; the builder records which), so `exp`, `sqrt` and division keep IEEE behaviour as close as Metal allows. A compile error maps to `RenderError` without the compiler's text.

### 5.4 The push block

`#[repr(C)] struct PushBlock { viewport: [f32; 2], atlas_size: [f32; 2], sequence_base: u32, reserved: [u32; 3] }`, `Pod`, 32 bytes, asserted equal to `PUSH_CONSTANT_BYTES` at compile time. Every bind sets all 32 bytes with `setVertexBytes:length:atIndex:` at buffer 1, because naga's MSL declares the whole struct, and a shorter binding leaves the shader reading bytes past it (to verify what the validation layer reports; setting all 32 avoids the question). `sequence_base` and the reserved words are 0 (no pass B in this slice). `atlas_size` is the side of the atlas the pipeline samples, 1.0 without one, as `draw_batches_with` pushes it.

### 5.5 One frame

Inside one autorelease pool per frame (`objc2::rc::autoreleasepool`):

1. `queue_uploads` appends the packet's uploads to the pending list.
2. `MetalLoop` takes the frame slot and waits for the shared event to reach the slot's last signalled value, at most `WAIT_TIMEOUT_MS`. On timeout the frame is skipped with `FenceTimeout` and the uploads stay pending.
3. Staging: the slot wipes the bytes its last upload wrote, then writes this frame's regions at the offsets `plan_uploads` gives.
4. Blit encoder: for each atlas, a resize makes a new private texture (the old one is cleared by a render pass before its last reference goes, rule 8), then regions are copied from staging, and a clear is a render pass with `loadAction = .clear` (`usage` includes `.renderTarget`).
5. `pack_instances` writes the scene into the slot's ring range; a frame with drops counts `RingOverflow`.
6. Render encoder on the target: clear to `to_linear_premul(clear)`, the full viewport, then each step of `plan_draws` with `FrameLayout::Plain`, `PipelineSet::Position`, no runs and an empty `LineRoutes` (`LineRoutes::new()`). For that layout and set the walk (read in `draw_plan.rs`) emits only `PipelineRef::Kind(Position, kind)`, lines included, and never reads the routes; a `PipelineRef::Line` or `PipelineRef::Opaque` step, or `Step::GlyphBase`, cannot occur and is refused with a `debug_assert!` and an error. `Bind` sets the pipeline state, the ring at the array's offset at buffer 0, the push block, and for a glyph kind the atlas and both samplers; `Draw` calls `drawPrimitives(.triangleStrip, 0, 4, count, baseInstance: first)`. A glyph batch whose atlas has no texture is skipped by the plan (`AtlasUse`), as on Vulkan.
7. A blit copies the target to the readback buffer (the test path), the command buffer encodes the event's next value and is committed.

`baseInstance` with a per-instance `[[stage_in]]` offsets the attribute fetch on Apple GPUs (to verify; the fallback is `setVertexBufferOffset` per draw, as the iOS design says).

### 5.6 The loop, errors and wiping

`MetalLoop` keeps the Vulkan loop's decisions that apply without a swapchain: the slot to use next, skip and keep uploads on a late slot, poison after an error once encoding began (every later frame returns the same error), and a count of committed frames. `MetalOps` has `wait_slot`, `encode_and_commit` and `warn`; the fake records calls and scripts results. Acquire, stale, present and the presented count come with the `CAMetalLayer` step.

| Metal result | `RenderError` |
| --- | --- |
| `MTLCreateSystemDefaultDevice` returns nil | `Unsupported("metal")` |
| Library compile or pipeline creation fails | `Device(code)` from the `NSError`, never its text |
| A buffer or texture is not made | to decide (§9) |
| The slot's wait times out | no error: skipped, `FenceTimeout` |
| A command buffer ends with an error status | `Device(code)`, the loop poisoned |

Wiping (rule 8): glyph pixels and drawn frames are held in staging, the ring (instance colours and positions), the atlases and the readback buffer.

- Staging: the last upload's bytes are wiped before the slot's next write and when the buffer is dropped or replaced.
- Ring and readback: wiped when dropped; the readback range is wiped after each read.
- An atlas: cleared by a render pass before its last reference goes (resize and drop), as Vulkan clears one before freeing it.
- `Renderer`'s drop waits for the last signalled value (bounded); when the wait fails it leaks the buffers unwiped rather than wipe memory the GPU may still read, as Vulkan's drop does.
- The off-screen target texture: it holds the last drawn frame as the readback buffer does, so it is cleared by a render pass in the drop's command buffer with the atlases, and leaked with them when that clear does not end. The drop waits on every slot that keeps a command buffer before it clears or wipes anything. (Amendment by the final review, 2026-12-06: this list omitted the target texture.)

`Backend::purge` has no default; it comes with the `Backend` implementation in the `CAMetalLayer` step (§8 item 9), which owns the purge's wipes and presents.

### 5.7 The test plan

Tests sit in `src/metal/tests.rs` and `src/metal/tests/*.rs`, and `src/metal/flow/tests.rs`. Every device test makes its own `Renderer`.

**Step 1, measure before pinning.** The builder's first task, before any bound is written into a test, runs the fuzzer's seeds through Metal and the reference and reports to the maintainer the distribution of differing pixels and largest channel difference per scene. It is split by which inputs the scene holds that `reference.rs`'s table does not claim equal: an infinite number kept in a quad (the shader's maths is NaN), a shadow of negative height ("not claimed equal there"), a colour glyph (sRGB decode "close, not claimed equal"), a glyph drawn scaled (linear filter, "equal in form"). The classes are read from `testing::instances(&case.scene)`, with no edit to `fuzz.rs`.

Step 1 is a stop point (the coordinator's call, 2026-12-05). The builder reports and waits for the maintainer before any bound is written into step 2's tests. A class found beyond the device bound is a defect to investigate (constraint 5): the builder does not exclude it, widen the bound, or drop its seeds. Only the maintainer excludes a class, and each exclusion is tied to its row of the reference's table (§9 item 6).

**Step 2, the tests.**

| Test | What it holds |
| --- | --- |
| `msl_prelude_changes_only_to_clip` | The MSL prelude equals `common.wgsl` but for `to_clip` |
| `msl_slots_match_the_slot_table` | Parses the generated MSL: `[[buffer(1)]]` for `pc` in `vs_main` and no other buffer, `[[texture(0)]]`, `[[sampler(0)]]`, `[[sampler(1)]]` in the glyph fragment stages, `[[stage_in]]` with one `[[attribute(n)]]` per layout entry |
| `the_push_block_is_32_bytes` | `PushBlock` against `PUSH_CONSTANT_BYTES` and the WGSL struct |
| `every_layout_format_has_a_metal_format` | Every format in the five layouts maps |
| `position_pipelines_build_from_msl` | All five pipeline states are made |
| `a_missing_attribute_fails_the_pipeline` | A descriptor with one attribute removed is refused (negative, rule 69; Metal's checks at creation: to verify what they cover) |
| `broken_msl_is_a_render_error` | A broken source returns `Device`, no text |
| `a_top_left_quad_lands_top_left` | The image is upright |
| `quads_match_the_reference`, `shadows_match_the_reference`, `lines_match_the_reference`, `nearest_glyphs_match_the_reference`, `scaled_glyphs_match_the_reference`, `color_glyphs_match_the_reference`, `clipped_primitives_match_the_reference`, `darkened_primitives_match_the_reference` | Hand-built scenes per kind within the device bound |
| `fuzzed_scenes_stay_within_the_device_bound` | The fuzzer's seeds (plain and `Darkening::Mixed`), on the population step 1 settles with the maintainer; a failure names the seed and its counts, never a pixel |
| `a_glyph_batch_without_atlas_draws_nothing` | As the reference and Vulkan |
| `uploads_reach_the_atlas_in_plan_order` | Resize, region, clear, a region before its resize dropped |
| `an_oversized_scene_drops_and_warns` | `RingOverflow` counted |
| `a_late_slot_skips_and_keeps_uploads`, `an_error_poisons_every_later_frame`, `frames_alternate_between_two_slots`, `kept_uploads_draw_with_the_next_frame` | `MetalLoop` with the fake |
| `a_steady_frame_allocates_nothing` | `alloc_count` on the fourth draw of an unchanged scene, after three warm-up draws: 0 |
| `only_the_exact_skip_value_skips_metal` | The opt-out of choice 4: only `skip` skips; unset, empty, `0` and `SKIP` require the device |
| `staging_is_wiped_before_its_next_use`, `drop_wipes_ring_staging_and_readback`, `an_atlas_is_cleared_before_release` | Through `backend::wiped_by` and a readback of the old texture |
| `the_metal_timeout_equals_the_vulkan_timeout` | `WAIT_TIMEOUT_MS × 1,000,000 == WAIT_TIMEOUT_NS` |

The fuzzer's atlases are rebuilt as uploads from `case.atlases` (the crate-private `side()` and `texel()` of `ReferenceAtlas`): a resize and one full region per atlas that has a texture, which is what `fuzz.rs` fed the reference.

The heap count covers Rust's global allocator on the calling thread only. Metal's own objects (the command buffer, the encoders) come from the Objective-C runtime and Metal, outside the count; the per-frame autorelease pool releases them.

If the count is not 0 on a steady frame because `objc2`'s message checks in debug builds touch Rust's allocator (§9 item 8), the builder reports the count and its source to the maintainer. It does not change the test profile, turn the checks off or relax the expected count: a profile change is build configuration (rule 4) (the coordinator's call, 2026-12-05).

### 5.8 Files created

`src/metal.rs`; `src/metal/{device,pipelines,layout,atlas,staging,encode,flow,target}.rs`; `src/metal/tests.rs` and `src/metal/tests/{msl,pipelines,kinds,fuzz,uploads,heap,wipe}.rs`; `src/metal/flow/tests.rs`; `shaders/msl.rs`; `shaders/slots.rs`. Each source file is planned well under rule 18's aim of 1,500 lines (estimated, not measured).

### 5.9 Edits to existing files

| File | Edit |
| --- | --- |
| `crates/framebind-render/Cargo.toml` | `[target.'cfg(target_vendor = "apple")'.dependencies]` with the three crates of §7; `msl-out` added to the naga build dependency's features |
| `Cargo.toml` (workspace) | The three crates in `[workspace.dependencies]`, exact pins, `default-features = false` |
| `Cargo.lock` | The new crates (shared file: written once, with the builder checking that `claude2` has no lock change in flight) |
| `crates/framebind-render/build.rs` | `#[path]` lines for `shaders/msl.rs` and `shaders/slots.rs`, one gated call, and the function that writes MSL with naga's options (about 40 lines, beside `compile`) |
| `crates/framebind-render/src/lib.rs` | `#[cfg(target_vendor = "apple")] mod metal;` |
| `vulkan/mod.rs` | `RING_BYTES` becomes `pub(crate)`; `pub(crate) use` lines for `queue_uploads`, `WarningLog`, the layout tables, `PipelineSet` and the draw plan |
| `vulkan/draw_plan.rs`, `vulkan/frame.rs` | `pub(super)` becomes `pub(crate)` on `plan_draws`, `DrawPlan` and its fields, `Step`, `PipelineRef` and `PipelineRef::binding`, `Binding` and its fields, `BindLayout`, `FrameLayout`, `AtlasUse` and its fields; no other change. The plan lists every token the Metal code names, checked by compiling it |
| `vulkan/staging.rs` | See §9: either the two constants become `pub(crate)`, or `Staging` becomes generic over its buffer |

## 6. Verification

From `framebind/`, with `CARGO_INCREMENTAL=0`:

1. "Verify a change" steps 1 to 7 of `AGENTS.md`, each passing: `cargo fmt --check`; host clippy with `--all-targets`; `cargo test --workspace`; the NDK clippy line; the function limits on the host and the NDK line (step 4a); `cargo doc` with warnings denied; `cargo deny check`; the script checks of step 7, including `scripts/check-size.sh`. Step 8 (Kotlin) and step 9 (`scripts/build-android.sh debug`) run to show Android is unchanged. Step 10 does not apply (no public item changes); step 11 does not apply (no device change).
2. `cargo test -p framebind-render` on the Mac: each kind drawn and within the bound, the fuzzed scenes within the bound on the agreed population, the pipelines built, the slot test, the upright test, the loop tests with the fake, the wipe tests, and `a_steady_frame_allocates_nothing`.
3. The same run once with `MTL_DEBUG_LAYER=1`: no validation message (recorded in the plan's execution notes).
4. `existing_spirv_words_are_unchanged` and `the_clamped_and_opaque_words_are_unchanged` pass with no edit to their hashes.
5. `cargo tree --target aarch64-linux-android -e all -p framebind-render` and the same for `x86_64-linux-android` print no `objc2`, `objc2-encode`, `objc2-foundation`, `objc2-metal` or `block2` line; the per-target check of D-SCOPE-11 (§7 item 5) prints the same.
6. `cargo ndk -t arm64-v8a build -p framebind-render` writes no `.metal` file into its `OUT_DIR`.
7. `git status` shows only this slice's files and the edits of §5.9; temporary files are deleted.

## 7. Approved by the maintainer (2026-12-05)

The maintainer approved all five changes below on 2026-12-05 (rules 3 and 4). The builder makes exactly these. Any change beyond them (another crate, another feature, another build step, a profile change) comes back to the maintainer first.

1. **The `objc2` crates**, under `[target.'cfg(target_vendor = "apple")'.dependencies]` in `framebind-render`, pinned exactly, `default-features = false`:
   - `objc2 = "=0.6.5"` (MIT), `objc2-foundation = "=0.3.2"` (MIT), `objc2-metal = "=0.3.2"` (Zlib OR Apache-2.0 OR MIT); with them `objc2-encode` 4.1.0 (MIT) and `bitflags` (2.13.2 is already in the lock file).
   - These are the experiment's versions; `cargo search` on 2026-12-05 shows `objc2` 0.6.5 and `objc2-metal` 0.3.2 as the latest, so nothing newer exists to weigh.
   - Only the `objc2-metal` header features the code uses are turned on (`MTLDevice`, `MTLCommandQueue`, `MTLCommandBuffer`, `MTLRenderCommandEncoder`, `MTLBlitCommandEncoder`, `MTLBuffer`, `MTLTexture`, `MTLLibrary`, `MTLRenderPipeline`, `MTLVertexDescriptor`, `MTLSampler`, `MTLEvent`, `MTLPixelFormat` and their dependencies); the plan lists the final set.
   - Licences: `deny.toml` allows MIT, Apache-2.0 and Zlib, and its graph includes `aarch64-apple-darwin`, so `cargo deny check` covers them. The graph has no iOS target; adding `aarch64-apple-ios` to it comes with the iOS host step.
   - Not asked now: `block2` and `objc2-quartz-core` (choice 5; they come with the `CAMetalLayer` step).
2. **naga's `msl-out` feature** on the existing build dependency (`naga = { workspace = true, features = ["wgsl-in", "spv-out", "msl-out"] }`). The feature adds no crate (`msl-out = []` in naga 30.0.1). A build dependency is compiled for the host, so the feature is on for every target's build script, Android's included; the script's output for a non-Apple target is unchanged. Whether a target-specific build-dependency table would narrow it is to verify; it is not proposed.
3. **The `build.rs` step that writes MSL**, gated on `CARGO_CFG_TARGET_VENDOR == "apple"` (rule 4: build configuration).
4. **The visibility edits in `vulkan/`** of §5.9, as the way Metal reaches the shared pieces without copies until the neutral move.
5. **The per-target dependency check of D-SCOPE-11**: a script `scripts/check-target-deps.sh`, with `scripts/check-target-deps-test.sh` on fixtures (guideline 77), that runs `cargo tree --target <t> -e all` for both Android targets and fails on any `objc2` or `block2` line. Adding it to "Verify a change" step 7 is an edit to `AGENTS.md`.

No new public name is proposed.

## 8. Later slices, in order

Each line names what it depends on.

1. **The scene set on Metal**: S1 to S9 drawn with Metal and compared with the reference. Needs a narrow public test-support entry point, named with the maintainer. After this slice passes. Built on 2026-12-07 ([design](2026-12-06-metal-scene-set-design.md), [plan](../plans/2026-12-06-metal-scene-set.md), [D-RENDER-24](../decisions.md#d-render-24)): the public handle `testing::metal`, and all 172 frames of the scene set held to the bound with no exclusion.
2. **The clamped set** (`*_clamped`, `line_clamped`) with `lines.rs`'s routes. Byte-equal to the position set on the reference; on Metal within the bound against the reference, and against Metal's own position set byte for byte where the GPU allows. After item 1, and after the clamped set's latest Poco round stands on Android.
3. **The opaque path in runs**: `pack_split`, the flat opaque pipeline with blending off, `FrameLayout::Runs` through the same `plan_draws`. After item 2.
4. **The opaque path with depth**: pass A, pass B's six variants, a `Depth16Unorm` memoryless depth attachment (Vulkan's D16), `sequence_base`. After item 3.
5. **Darken in every set**: this slice already covers it in the position set (`color_glyph_position` reads `color_factor`, and the fuzzer's `Darkening::Mixed` seeds run); what remains are the clamped and depth colour-glyph shaders, tested with items 2 and 4.
6. **Scale's linear glyph sampling**: the position glyph shaders already hold the scaled branch, so this slice binds the linear sampler and tests scaled glyphs; what remains is the clamped and depth glyph shaders and the scale scene S8, with items 1, 2 and 4.
7. **Partial redraw and the stage switches**: the region pass and the `RendererConfig` stage choices honoured on Metal. Partial redraw is paused in the Lab state on Android (D-RENDER-20), so it waits for that pause to end.
8. **A `.metallib` at build time** for iOS builds, and the offline compile check. Needs the Metal Toolchain component: `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer xcodebuild -downloadComponent MetalToolchain`, a tool download (rule 3: the maintainer's yes; disk space first, size not measured). Then `xcrun -sdk iphoneos metal` and `metallib` with `DEVELOPER_DIR`, never `xcode-select`.
9. **The neutral move, then the `CAMetalLayer` and the iOS host.**
   - First a pure move (guideline 61): `upload_plan`, `warnings`, `draw_plan`, the layout tables (neutral formats, choice 3a), `RING_BYTES` and the staging rules out of `vulkan/`, so `ash` can leave the iOS build (D-SCOPE-11, `cfg(not(target_os = "ios"))`). As built, Metal also reads `AtlasUse` (`vulkan/frame.rs`), `PipelineSet`, `PUSH_CONSTANT_BYTES`, `FRAMES_IN_FLIGHT`, the `WARN_*` names, and `Staging` with `StagingBuffer`; they move too. Metal does not name `RenderPassUse`: it reaches it only through the variants `PipelineRef::Line` and `PipelineRef::Opaque`, which carry one, so its visibility (`pub(crate)`) follows `PipelineRef`'s; it moves with `PipelineRef`.
   - Then `Backend` and `RenderBackend` for Metal: the layer, `nextDrawable`, present, `addPresentedHandler` (`block2`, `objc2-quartz-core`: a new yes), `purge`, the `RenderError::Device` wording.
   - Then the iOS host of the iOS design (I0, I2 onward), with the twin and benchmarks of rule 17.
   - Two ways to run it on this Mac, side by side:

   | Route | Needs | Shows that the other does not |
   | --- | --- | --- |
   | Mac Catalyst (`aarch64-apple-ios-macabi`), D-IOS-14 | The Command Line Tools, `swiftc` with the `iOSSupport` paths, ad-hoc signing; works today | A Mac build of UIKit with no signing identity; the daily loop |
   | "Designed for iPhone/iPad" (Xcode's destination "My Mac (Designed for iPhone/iPad)", Apple's "Running your iOS apps in macOS") | An Xcode project (XcodeGen, D-IOS-09: a tool install, rule 3), the `aarch64-apple-ios` build with `DEVELOPER_DIR`, and code signing with an Apple ID (whether a free personal team suffices: to verify) | The unmodified iOS binary (`target_os = "ios"`, not `macabi`) on the iOS SDK's frameworks, closer to a phone than Catalyst's separate Mac build |

   Neither shows touch hardware, the iPhone GPU, iOS memory accounting or display rates; those wait for an iPhone (D-IOS-14, D-IOS-16). No Simulator runtime is downloaded.

## 9. Open questions and what is left to the builder

1. **Staging policy, one or two copies.** Recommended: make `Staging` in `vulkan/staging.rs` generic over a small buffer trait (`size`, `wipe_front`, `write`) with Vulkan's tests unchanged, if `staging.rs` is not in `claude2`'s diff at that moment. Otherwise make `KEEP_STAGING_BYTES` and `STAGING_SHRINK_AFTER_FRAMES` `pub(crate)`, copy the shrink decision into `metal/staging.rs` with a comment naming its twin, and put the merge first in the neutral move (§8 item 9).
2. **A nil buffer or texture.** Metal returns nil without an `NSError`. Options: `Device` with a named constant code, or `Unsupported`. Recommended: `Device(METAL_ALLOCATION_FAILED)`, a named crate-private constant.
3. **The command buffer's error status** after a shared-event wait. The event is signalled by an encoded command even when an earlier command failed (to verify). Recommended: keep each slot's last command buffer (`Retained`) and read its `status` and `error` after the slot's wait, before the slot is reused.
4. **`RenderError::Device`'s wording.** Its doc says "the raw `VkResult` value" and `Display` prints `vulkan error {code}`. Changing `Display` changes Android's log text; a new variant is a public name. No host logs a Metal error in this slice; the choice is the maintainer's before the `CAMetalLayer` step.
5. **`Send` for the renderer.** `RenderBackend` needs `Send`. Whether `objc2-metal`'s protocol objects are `Send` is to verify; not needed in this slice.
6. **The fuzz population and seed count.** Step 1's report decides which classes are compared under the bound (each excluded class tied to its row of the reference's table, with the maintainer's word) and how many seeds run (the reference's own test runs 10,000; aim for a run under about 30 s here). A seed found out of bound is kept in a seeds file beside `seeds.txt`, with its signature, as the reference keeps its own.
7. **Failure images.** On a failing scene the test may write the Metal and reference images as binary PPM under the target folder, as the scene-set test does (never in the repository); the builder decides.
8. **To verify on this Mac:** negative viewport height (choice 1b, for the record only); `baseInstance` with `[[stage_in]]`; MSL 2.4 sufficing; what Metal checks at pipeline creation; `mathMode` against `fastMathEnabled` in `objc2-metal` 0.3.2; whether `objc2`'s message checks in debug builds (the bindings experiment saw them) touch Rust's allocator in the test profile, which `a_steady_frame_allocates_nothing` would count (if they do, §5.7 says what happens).

### Calls made in this document

Settled by the coordinator on 2026-12-05 after the builder check; each is marked where it appears. The maintainer can overturn any of them before approving.

1. **Step 1 stops for the maintainer** (§5.7). A class beyond the device bound is a defect; only the maintainer excludes one.
2. **No Metal device: fail loudly, with a named opt-out** (§4.2 choice 4). `FRAMEBIND_METAL_TESTS=skip` skips the device tests; nothing else does.
3. **Steady-frame allocations from `objc2`'s debug checks** (§5.7). Measured after three warm-up draws; a count above 0 is reported, never hidden by a profile change.
4. **MSL 2.4** (§5.3) is within D-IOS-02's minimum of iOS 16.

## 10. Docs owed

Sequenced after `claude2`'s current edits, since `AGENTS.md`, `docs/decisions.md`, `docs/architecture.md` and `docs/status.md` have uncommitted changes today.

- `docs/decisions.md`:
  - **D-IOS-01**: iOS starts now, in parallel with the Android track (the maintainer, 2026-12-05); its order "after Android v1" and its cost "Desktop waits" change. D-SCOPE-08 is checked for the same order.
  - **D-RENDER-23** (new): the Metal backend's first slice, with the choices of §4.2, and the rule 17 exception for this slice (the maintainer, 2026-12-05): the SwiftUI twin is owed by the iOS host slice.
  - **D-RENDER-01** status ("Metal planned with iOS") and **D-SCOPE-11** status (the per-target check lands with this slice).
  - **D-RENDER-15**: a line that `meets_coordinates_bound` also holds the Metal comparison, and the measured fit.
- `docs/architecture.md`: §14 rows for `WAIT_TIMEOUT_MS`, `MAX_TEXTURE_SIDE_PX`, and the Metal use of `RING_BYTES`, `FRAMES_IN_FLIGHT` and the staging bounds; §15 (where to change what: the Metal module and the MSL step).
- `docs/reference/framebind-render.md`: the Metal backend, the slot table, the MSL step.
- `docs/guides/testing.md`: the Metal device tests on a Mac, and the `FRAMEBIND_METAL_TESTS=skip` opt-out of choice 4.
- `AGENTS.md`: the repository map's `framebind-render` row (Vulkan and Metal; MSL from naga), and the check of §7 item 5 in "Verify a change", with the maintainer's yes.
- `docs/status.md`: the slice and its results.
- `docs/plans/2026-12-05-metal-backend-slice-1.md`: the plan with its "Execution notes" (rule 42), written once this design is approved; and this design's line in the `docs/README.md` index.
- The iOS host design, a dated correction block at the head of §3 (below).

### Where the iOS host design (2026-11-15) is out of date

It predates stages 0 to 3, darken and scale:

- §3.1: `ring.rs` under `vulkan/` is now `pack.rs` at the crate root (`Ring`, `fit`, `pack_instances`, with the damage hashing and the opaque split). A shared `common/` module does not exist.
- §3.1, §3.4: "five pipelines" is now several sets: interpolated (5), position (4 and `line`), clamped (5), the flat opaque pipeline, pass A and pass B's six depth variants.
- §3.1, §3.4: the push block is 32 bytes, not 16 (the §3.1 correction exists; §3.4 step 5 still says 16).
- §3.1: the atlas set has three bindings (the atlas, a nearest sampler and a linear sampler), not one sampler.
- §3.1: the neutral layout table must cover `U16X4` and `U32` (the opaque instance) and the colour glyph's `color_factor` at location 4, not only `f32` formats.
- §3.3 item 1: the `CLIP_Y` change is refused (constraint 1); the MSL-only `to_clip` replaces it.
- §3.1, §3.4: the completion handler with `block2` is replaced by the shared event in this slice.
- §14.3: its tolerance (2 levels on 99.9% of pixels) differs from the device bound in force (4 levels, 0.15%), which this slice uses.
- Line 38 and §16 I0: the Metal Toolchain component is now known to be missing (constraint 7).
- §16 I1: it bundled the `.metallib`, `CLIP_Y` and the neutral layouts; this slice splits them (§8).
- §1.2 and D-IOS-01: the platform order changed on 2026-12-05.
