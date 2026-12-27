# Metal backend, slice 1: the position-coordinate set, headless on the Mac (implementation plan)

**Status:** built on 2026-12-06 (tasks 1 to 7 committed in `9e8302ab`, `d2a84f72`, `3c91be9c` and `804c4314`; the final review's fix wave in `a86c8aa7`; task 8's docs are committed with this plan). The design was approved by the maintainer on 2026-12-06; this plan carried it out and reopened none of its decisions. The maintainer amended the bound after task 6 (see "Amendment").

**Goal:** a private `metal` module in `framebind-render`, compiled only for `cfg(target_vendor = "apple")`, draws the five shaders of the position-coordinate set off-screen on this Mac's Apple M4 from the same WGSL, translated by naga to MSL at build time and compiled by Metal at run time, and each image is compared with `testing::reference::render` within the Metal bound (Global Constraints, "The bound", as amended on 2026-12-06).

**Architecture:** design [`../specs/2026-12-05-metal-backend-slice-1-design.md`](../specs/2026-12-05-metal-backend-slice-1-design.md).

- Build time: `build.rs` writes `<name>.metal` for the five shaders only when `CARGO_CFG_TARGET_VENDOR` is `apple`, from a prelude whose one difference from `common.wgsl` is the y-negated `to_clip` (design §4.2 choice 1, §5.3). The slot numbers live in `shaders/slots.rs`, read by `build.rs` and by `metal/pipelines.rs`.
- Run time: a `Renderer` holds the device, one queue, one `MTLSharedEvent`, five pipeline states, two samplers, the two atlases, a shared ring, one staging buffer per frame slot and the off-screen target with its readback buffer (design §5.1). Each frame runs `queue_uploads`, `MetalLoop` (the slot wait, pure, tested with a fake), staging, the blit of uploads, `pack_instances`, and a render pass that walks `plan_draws` with `FrameLayout::Plain` and `PipelineSet::Position` (design §5.5).
- Metal reaches the neutral Vulkan pieces where they are, through `pub(crate)` visibility and `pub(crate) use` lines (design §4.2 choice 3c, §5.9). No public name is added.

Decision id (label): D-RENDER-23.

**Tech stack:** Rust 1.100.0; naga 30.0.1 with `wgsl-in`, `spv-out` and `msl-out` in the build script; `objc2` 0.6.5, `objc2-foundation` 0.3.2, `objc2-metal` 0.3.2 (with `objc2-encode` 4.1.0 and `bitflags` 2.13.2); `ash` 0.38 types (`vk::Format`) only, through the existing layout tables.

**Spec:** [`../specs/2026-12-05-metal-backend-slice-1-design.md`](../specs/2026-12-05-metal-backend-slice-1-design.md). Read it beside this plan: §5.7's test table and §5.6's error table are the contract of tasks 3 to 7.

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 1, 3 to 9, 11, 17 to 21, guidelines 36, 42, 45, 46, 57 to 69, rules 79 to 96, "Verify a change"); the [bindings experiment](../specs/2026-11-15-apple-bindings-experiment.md) (how `objc2-metal` was called, the debug-build message checks); the [iOS host design](../specs/2026-11-15-ios-host-design.md) §3; the dim plan ([plan](2026-12-04-dim-without-blending.md)) for shape.

**Where the work stands (keep this line current):** (2026-12-06) tasks 1 to 7 are built, reviewed and committed (`9e8302ab`, `d2a84f72`, `3c91be9c`, `804c4314`); the final review's fix wave is committed in `a86c8aa7`, task 8's docs with this plan, and the closing runs passed on that code ("Final runs" in the Execution notes). The later slices of the design's §8 are not started.

**Amendment (the maintainer, 2026-12-06), after task 6's stop.** Task 6 measured 10,000 seeds per darkening. The device bound failed about half of the scenes, nearly all by one level over more than 6 pixels: the GPU's blend and sRGB-encode rounding, and a translucent clear one level low when the pass holds a draw (the "Quads", "Blending" and "sRGB" rows of `reference.rs`'s table allow a GPU's rounding). Every channel difference above 4 came from a non-finite input (the table has no row for one) or from an edge within 1/256 px of a pixel centre (the "Coverage" row). With both classes left out, "no pixel more than 4 levels apart" held on every remaining scene (5,817 `Off`, 5,799 `Mixed`). The maintainer chose that rule for Metal against the reference, with an exact guard test (opaque greys, mid-tones and clears match byte for byte, which they did in all 256 greys and 4,096 mid-tones), and 2,000 seeds per darkening in the default test run. Task 7 below carries it out; the design's constraint 5 and §3 carry the same amendment.

## Global Constraints

- Never commit, stage, stash or push (rule 1). Each task ends with "List the changed and new files for the coordinator"; the coordinator commits later with a temporary index (`GIT_INDEX_FILE`) holding only this slice's files.
- **The shared folder.** Another session (`claude2`) edits Android and renderer code in `framebind/` at the same time.
  - Before editing any existing file, run `git diff -- <file>`. When it shows changes this slice did not make, edit only by adding: new lines, or words added to a line that holds none of the other session's changes. Change nothing of theirs, and name the file and its foreign changes in the task's file list.
  - Never reformat, rename or move code in a shared file.
  - Never run `cargo fmt` in a way that rewrites another session's files: run `cargo fmt --check`, and fix only this slice's files (`rustfmt --edition 2024 <file>` on this slice's files).
  - `Cargo.lock` is written once, in task 1, after `git diff --quiet -- Cargo.lock` shows it has no uncommitted change.
  - No file swaps: never overwrite a working file to compare with HEAD. A recorded break (rule 65) edits only this slice's new files in place and is undone at once; a break in a shared file is made in a scratch copy under the session's scratchpad, deleted after.
- **Disk.** About 15 GB is free and `target/` is shared: no second target folder for routine work, `CARGO_INCREMENTAL=0` on every cargo command, and a scratch target deleted when its run ends.
- **Xcode.** No command in this plan needs Xcode: Metal links from the Command Line Tools SDK. If a command does need it, use `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer` on that command only, never `xcode-select`, and record it. No Metal Toolchain download (design §8 item 8).
- **Approved changes only** (design §7). The three crates, pinned exactly with `default-features = false`; naga's `msl-out`; the `build.rs` step; the visibility edits in `vulkan/`; `scripts/check-target-deps.sh`. Another crate, another crate feature that pulls in an optional dependency (`block2`, `dispatch2`, `objc2-core-foundation`, `objc2-io-surface`, `libc`), another build step or a profile change stops the task for the maintainer.
- **No public name** (rule 39). `docs/public-api/framebind-render.txt` stays as it is, and `tests/public_api.rs` passes unedited.
- **Every SPIR-V word stays.** `existing_spirv_words_are_unchanged` and `the_clamped_and_opaque_words_are_unchanged` pass with their hashes unedited after every task.
- **Android unchanged.** On every non-Apple target the build script writes the files it writes today, and the library has the code it has today. Tasks 1 to 5 end with the NDK clippy line.
- **The bound** (amended by the maintainer on 2026-12-06, after task 6's measurement; see "Amendment" below). Metal against the CPU reference: no pixel differs by more than 4 levels in any channel (`MAX_METAL_CHANNEL_DELTA` = 4), and any number of pixels may differ by 1 to 4. Two input classes are left out: a scene with a non-finite value in any instance, and a scene with an axis-aligned primitive whose drawn edge lies within 1/256 px of a pixel-centre line (the "Coverage" row). The device bound (`meets_coordinates_bound`, `MAX_DEVICE_CHANNEL_DELTA`, `MAX_DEVICE_DIFFERING_PIXELS_PER_TEN_THOUSAND`) is D-RENDER-15's, for one GPU against itself, and stays as it is. A scene beyond the Metal bound is a defect to investigate. The builder never widens the bound, excludes another class or drops a seed.
- **No device, no pass** (design §4.2 choice 4). With no Metal device every device test fails with `Unsupported("metal")` in its message. Only `FRAMEBIND_METAL_TESTS=skip`, that exact value, makes a device test print one line naming the variable and return early. Tests that need no device run in every case.
- **Values the design pins:** `WAIT_TIMEOUT_MS: u64 = 1_000`; `MAX_TEXTURE_SIDE_PX: u32 = 16_384`; `FRAMES_IN_FLIGHT` (2) and `RING_BYTES` (4 MiB) shared with Vulkan; the push block 32 bytes; MSL 2.4; the target and colour atlas `RGBA8Unorm_sRGB`, the grey atlas `R8Unorm`, both atlases in private storage.
- **`unsafe`** only in `framebind-render` (rule 9). Each block has a `// SAFETY:` comment that names the duty and the code that keeps it (guideline 58); an `unsafe fn` and an unsafe trait method have a `# Safety` section (rule 95).
- **Rule 7.** No test message, panic or log prints a pixel, a position or an image: counts, seeds and signatures only. `ImageDifference` is never formatted with `Debug` (its `first_differing_px` is a position).
- **Rule 8.** Glyph pixels and drawn frames held in staging, the ring, the atlases and the readback buffer are wiped as design §5.6 says. Every wipe of a buffer's bytes goes through `crate::backend::wipe`, so `backend::wiped_by` counts it.
- **Rule 11.** No Rust heap operation on a steady frame (`crate::alloc_count::heap_ops`, design §5.7).
- **Size and names.** A file at most 3,500 lines, a source file aiming at 1,500, tests in their own files (rule 18); a non-test function at most 100 lines, 4 levels of nesting, complexity 25, 7 arguments (rules 19, 96); short full-word module names, no new `mod.rs` (rules 81, 84); a test name at most 8 words (rule 88).
- **Tests first** (rule 6). Each new test is seen failing before its code exists. Each guard test records one break (rule 65) in the task's Execution note.
- **Words.** Comments and docs in plain present tense; no "will", "yet", "soon" or "should" for facts, no em dashes, no marketing words (guideline 63). No plan-task id in a code comment (guideline 62).
- **Command lines** used by the tasks, run from `framebind/`:
  - the host clippy line: `CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings`;
  - the NDK clippy line: `CARGO_INCREMENTAL=0 ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings`;
  - the two function-limit lines: `CARGO_INCREMENTAL=0 CLIPPY_CONF_DIR=lints cargo clippy --workspace --exclude accesskit_android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity` and `CARGO_INCREMENTAL=0 CLIPPY_CONF_DIR=lints ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-render -p framebind-gallery-android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`;
  - the word tests: `CARGO_INCREMENTAL=0 cargo test -p framebind-render words_are_unchanged` (expected: `2 passed`).
  Each passes with `Finished` and no warning or error line.

## Review Focus

1. **A surface the target cannot have.** A surface with a zero side, or a side over `MAX_TEXTURE_SIDE_PX`, is refused with `Device(METAL_ALLOCATION_FAILED)` before Metal is asked for anything (task 4: `an_unusable_surface_size_is_refused`).
2. **Atlas steps the plan refuses.** A resize to 0 or past `MAX_TEXTURE_SIDE_PX`, a region outside the atlas and a region before the atlas's first resize leave both textures as they were and count their warnings (task 5: `invalid_atlas_steps_change_no_texture`).
3. **Uploads with an empty scene.** A frame that carries uploads and no primitive still applies them, and the next frame's glyphs read them (task 5: `an_empty_scene_still_applies_uploads`).
4. **An upload past `KEEP_STAGING_BYTES`.** A full 256 by 256 colour atlas region (256 KiB) grows staging, reaches the atlas byte for byte, and its bytes are wiped at the slot's next use (task 5: `a_large_upload_reaches_the_atlas`).
5. **Non-finite instance values.** NaN and infinite bounds, radii and colours reach the GPU at the fuzzer's rate; a frame holding them returns `Ok`, does not hang and raises no validation message (task 4: `non_finite_values_draw_without_error`; task 8's debug-layer run).

## File Structure

| File | Change |
| --- | --- |
| `Cargo.toml` (workspace) | `objc2`, `objc2-foundation`, `objc2-metal` in `[workspace.dependencies]`, exact pins, `default-features = false` (task 1) |
| `Cargo.lock` | the four new crates, written once (task 1) |
| `crates/framebind-render/Cargo.toml` | the Apple target table with the final feature set; `msl-out` on the naga build dependency (task 1) |
| `scripts/check-target-deps.sh`, `scripts/check-target-deps-test.sh`, `scripts/fixtures/check-target-deps/` | the per-target check of D-SCOPE-11 and its fixture test (task 1) |
| `crates/framebind-render/build.rs` | two `#[path]` lines, one gated call, `write_msl` and `msl_options` (task 2) |
| `crates/framebind-render/shaders/msl.rs`, `shaders/slots.rs` | the MSL prelude and the five names; the slot table (task 2) |
| `crates/framebind-render/src/lib.rs` | `#[cfg(target_vendor = "apple")] mod metal;` (task 2) |
| `crates/framebind-render/src/metal.rs` | `Renderer`, constants, error mapping (tasks 2 to 5) |
| `crates/framebind-render/src/metal/{pipelines,device,layout,flow,target,encode,atlas,staging}.rs` | design §5.1 (tasks 2 to 5) |
| `crates/framebind-render/src/metal/tests.rs`, `metal/tests/{msl,pipelines,kinds,fuzz,uploads,heap,wipe}.rs`, `metal/flow/tests.rs` | the tests of design §5.7 (tasks 2 to 7) |
| `crates/framebind-render/src/vulkan/mod.rs` | `RING_BYTES` `pub(crate)`; `pub(crate) use` lines (tasks 3 to 5) |
| `crates/framebind-render/src/vulkan/draw_plan.rs`, `vulkan/frame.rs`, `vulkan/pipelines/groups.rs` | `pub(super)` (and `pub(in crate::vulkan)`) to `pub(crate)` on the named items, no other change (task 4) |
| `crates/framebind-render/src/vulkan/staging.rs` | branch A: `Staging` generic over `StagingBuffer`; branch B: two constants `pub(crate)` (task 5) |
| `crates/framebind-render/src/testing/reference.rs` | one row of the module doc's table, "Non-finite values" (task 7); no kept-seed file in this slice (amendment) |
| `AGENTS.md`, `docs/decisions.md`, `docs/architecture.md`, `docs/status.md`, `docs/reference/framebind-render.md`, `docs/guides/testing.md`, `docs/README.md`, `docs/specs/2026-11-15-ios-host-design.md`, the design's status line, this plan | design §10 (task 8) |

## Tasks

### Task 1: The approved dependencies and the per-target check (size: S)

**Files:**
- Create: `scripts/check-target-deps.sh`, `scripts/check-target-deps-test.sh`, `scripts/fixtures/check-target-deps/{clean.txt,objc2.txt,block2.txt,feature.txt}`
- Modify: `Cargo.toml` (workspace, `[workspace.dependencies]`), `crates/framebind-render/Cargo.toml`, `Cargo.lock`

**Interfaces:**
- Consumes: nothing.
- Produces: the three crates under `[target.'cfg(target_vendor = "apple")'.dependencies]` of `framebind-render` with the final feature set below; `naga` build dependency features `["wgsl-in", "spv-out", "msl-out"]`; `scripts/check-target-deps.sh` (exit 0 clean, 1 on a found crate, 2 when `cargo tree` fails), read by task 8's "Verify a change" step 7a.

- [ ] **Step 1: Read the shared files.** `git diff -- Cargo.toml Cargo.lock crates/framebind-render/Cargo.toml`. The workspace `Cargo.toml` holds another session's change on 2026-12-06 (a `[workspace.lints.rust]` table for `cfg(fuzzing)`): the dependency lines are added beside it and nothing of it changes. If `Cargo.lock` shows a change, stop and tell the coordinator; the lock is written once, by this task.

- [ ] **Step 2: Write the fixture test first.** `scripts/check-target-deps-test.sh` (guideline 77: `set -euo pipefail`, no device). It puts a stub `cargo` on a temporary `PATH` (or passes it through `CARGO`), which prints the fixture named for the requested `--target` and records its arguments; a `trap` deletes the temporary folder. The fixtures are a few hand-written lines each in `cargo tree`'s format. Cases:
  - both targets print `clean.txt`: exit 0, one summary line naming both targets;
  - `aarch64-linux-android` prints `objc2.txt` (an `objc2 v0.6.5` line): exit 1, the line names that target and the crate;
  - `x86_64-linux-android` prints `block2.txt`: exit 1, names that target;
  - `feature.txt` (an `objc2-metal feature "MTLDevice"` line, as `-e all` prints feature edges): exit 1;
  - the stub exits 101: exit 2, one line naming the target;
  - the recorded arguments hold `tree --locked --target <t> -e all` for each target.

- [ ] **Step 3: Run it.** `scripts/check-target-deps-test.sh`. Expected: fails, the script does not exist.

- [ ] **Step 4: Write `scripts/check-target-deps.sh`.** `set -euo pipefail`; `cd` to the `framebind/` folder as `check-size.sh` does; for `aarch64-linux-android` and `x86_64-linux-android`, run `"${CARGO:-cargo}" tree --locked --target "$t" -e all` over the whole workspace and fail on any line that names an `objc2` or `block2` crate or feature (`objc2`, `objc2-*`, `block2`). `--locked` keeps the check from writing `Cargo.lock`. It prints fixed words, target names and crate names only, never `cargo`'s own output.

- [ ] **Step 5: Run the test again.** `scripts/check-target-deps-test.sh`, `bash -n scripts/check-target-deps.sh scripts/check-target-deps-test.sh`, `shellcheck scripts/check-target-deps.sh scripts/check-target-deps-test.sh`. Expected: every case passes, no shellcheck line.

- [ ] **Step 6: Add the dependencies.**
  - Workspace `[workspace.dependencies]`, in name order after `ndk-sys`, each with a comment that gives its licence and why it is here (the file's style): `objc2 = { version = "=0.6.5", default-features = false }`, `objc2-foundation = { version = "=0.3.2", default-features = false }`, `objc2-metal = { version = "=0.3.2", default-features = false }`.
  - `crates/framebind-render/Cargo.toml`: a `[target.'cfg(target_vendor = "apple")'.dependencies]` table with `objc2.workspace = true`, `objc2-foundation = { workspace = true, features = ["NSError", "NSString"] }` and `objc2-metal = { workspace = true, features = [...] }` with these 19 header features: `MTLAllocation`, `MTLBlitCommandEncoder`, `MTLBuffer`, `MTLCommandBuffer`, `MTLCommandEncoder`, `MTLCommandQueue`, `MTLDevice`, `MTLEvent`, `MTLGPUAddress`, `MTLLibrary`, `MTLPixelFormat`, `MTLRenderCommandEncoder`, `MTLRenderPass`, `MTLRenderPipeline`, `MTLResource`, `MTLSampler`, `MTLTexture`, `MTLTypes`, `MTLVertexDescriptor`. A scratch crate with exactly these features compiled these calls (2026-12-06, before this plan): `MTLCreateSystemDefaultDevice`, `newCommandQueue`, `newSharedEvent` and `waitUntilSignaledValue_timeoutMS`, `newBufferWithLength_options` and `contents`, `newLibraryWithSource_options_error` with `MTLCompileOptions::setLanguageVersion(Version2_4)` and `setMathMode(Safe)`, `newFunctionWithName`, a vertex descriptor, a pipeline state with a vertex function and blending, a sampler, a private texture, both blit copies, a render pass with a clear, `setRenderPipelineState`, `setViewport`, `setVertexBuffer_offset_atIndex`, `setVertexBytes_length_atIndex`, `setFragmentTexture_atIndex`, `setFragmentSamplerState_atIndex`, `drawPrimitives..baseInstance`, `encodeSignalEvent_value`, `commit`, `status` and `error`. It did not hold `setFragmentFunction` or `setVertexBufferOffset_atIndex` (task 3 step 5 checks the rest). The set resolved to `objc2` 0.6.5, `objc2-encode` 4.1.0, `objc2-foundation` 0.3.2, `objc2-metal` 0.3.2 and `bitflags` 2.13.2, with nothing for an Android target.
  - The naga build dependency: `naga = { workspace = true, features = ["wgsl-in", "spv-out", "msl-out"] }`. The dev-dependency stays `["wgsl-in"]`.

- [ ] **Step 7: Write the lock and check the graph.**
  - `CARGO_INCREMENTAL=0 cargo check -p framebind-render` (writes `Cargo.lock` once).
  - `git diff --stat -- Cargo.lock`: the four new packages and three new entries in `framebind-render`'s dependency list; no other package changes version.
  - `CARGO_INCREMENTAL=0 cargo tree -p framebind-render --target aarch64-apple-darwin -e normal`: exactly the five crates above under `framebind-render` besides `ash`, `bytemuck` and `zeroize`.
  - `CARGO_INCREMENTAL=0 cargo tree --target aarch64-linux-android -e all -p framebind-render` and the same for `x86_64-linux-android`: no `objc2`, `objc2-encode`, `objc2-foundation`, `objc2-metal` or `block2` line (`| command grep -E 'objc2|block2'` prints nothing).
  - `scripts/check-target-deps.sh`: exit 0.
  - `CARGO_INCREMENTAL=0 cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.

- [ ] **Step 8: Verify.** `cargo fmt --check` (no line for this task's files), the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render` (`test result: ok` for each binary), the NDK clippy line, the word tests.

- [ ] **Step 9: List the changed and new files for the coordinator.**

### Task 2: MSL at build time, the prelude and the slot table (size: M)

**Files:**
- Create: `crates/framebind-render/shaders/msl.rs`, `crates/framebind-render/shaders/slots.rs`, `crates/framebind-render/src/metal.rs`, `crates/framebind-render/src/metal/pipelines.rs` (the MSL table only), `crates/framebind-render/src/metal/tests.rs`, `crates/framebind-render/src/metal/tests/msl.rs`
- Modify: `crates/framebind-render/build.rs` (beside `compile`), `crates/framebind-render/src/lib.rs` (one line after `mod lines;`)

**Interfaces:**
- Consumes: naga's `msl-out` (task 1).
- Produces:
  - `shaders/slots.rs` (plain `pub const`s, no naga type): `INSTANCE_BUFFER: u8 = 0`, `PUSH_BUFFER: u8 = 1`, `ATLAS_TEXTURE: u8 = 0`, `NEAREST_SAMPLER: u8 = 0`, `LINEAR_SAMPLER: u8 = 1`, and the WGSL side `ATLAS_BINDING: u32 = 0`, `NEAREST_BINDING: u32 = 1`, `LINEAR_BINDING: u32 = 2` (all in `@group(0)`).
  - `shaders/msl.rs` (plain text functions, no naga type, as `shaders/compose.rs`): `pub const MSL_SHADERS: [&str; 5] = ["shadow_position", "quad_position", "line", "glyph_position", "color_glyph_position"]` (the ring's kind order: shadow, quad, line, glyph, colour glyph), `pub const VULKAN_TO_CLIP: &str`, `pub const METAL_TO_CLIP: &str`, `pub fn msl_prelude(common: &str) -> String`.
  - `metal/pipelines.rs`: `pub(crate) const MSL_SOURCES: [(Kind, &str, &str); 5]`, each `(kind, name, include_str!(concat!(env!("OUT_DIR"), "/<name>.metal")))`, in `kind_index` order; and `#[path = "../../shaders/slots.rs"] pub(super) mod slots;`, which `layout.rs` and `encode.rs` reach as `super::pipelines::slots`.
  - `metal.rs`: the module root, with `#![cfg_attr(not(test), expect(dead_code, reason = "only tests draw with Metal in this slice"))]` and a module doc that names the design.

- [ ] **Step 1: Read the shared files.** `git diff -- crates/framebind-render/build.rs crates/framebind-render/src/lib.rs`. Note any foreign change; edit by adding only.

- [ ] **Step 2: Write the failing text tests** in `src/metal/tests/msl.rs`, which includes `shaders/msl.rs` with `#[path = "../../../shaders/msl.rs"] mod prelude;` and reads `common.wgsl` with `include_str!`; `src/metal/tests.rs` declares `mod msl;` (and later the other files).

  ```rust
  #[test]
  fn msl_prelude_changes_only_to_clip() {
      let prelude = prelude::msl_prelude(COMMON);
      assert_eq!(prelude.matches(prelude::METAL_TO_CLIP).count(), 1);
      assert_eq!(prelude.replacen(prelude::METAL_TO_CLIP, prelude::VULKAN_TO_CLIP, 1), COMMON);
      assert_ne!(wgsl_function(&prelude, "to_clip"), wgsl_function(COMMON, "to_clip"));
  }

  #[test]
  #[should_panic(expected = "to_clip")]
  fn an_edited_to_clip_fails_the_prelude() {
      prelude::msl_prelude(&COMMON.replace("* 2.0 - 1.0", "* 2.0 - 1.0 + 0.0"));
  }
  ```

  `msl_slots_match_the_slot_table` parses each entry of `MSL_SOURCES` as text: the `vs_main` function's parameters hold `[[stage_in]]` and `[[buffer(1)]]` (`PUSH_BUFFER`) and no other `[[buffer(`; the glyph shaders' `fs_main` parameters hold `[[texture(0)]]`, `[[sampler(0)]]` and `[[sampler(1)]]`; every `fs_main` holds no `[[buffer(`; the shadow, quad and line `fs_main` hold no `[[texture(` and no `[[sampler(`. It also holds that the names of `MSL_SOURCES` equal `prelude::MSL_SHADERS` in order, and that `glyph_position.wgsl` and `color_glyph_position.wgsl` declare `@group(0) @binding(n)` for `n` in `ATLAS_BINDING`, `NEAREST_BINDING` and `LINEAR_BINDING`, so every `pub` item of both included files has a reader in the crate and in `build.rs`. (Task 3 adds the attribute count, once the layouts are reachable.) `wgsl_function` is `crate::test_support::wgsl_function` (rule 94).

- [ ] **Step 3: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render msl`. Expected: fails to build (no `shaders/msl.rs`, no `.metal` files).

- [ ] **Step 4: Write `shaders/msl.rs` and `shaders/slots.rs`.** `VULKAN_TO_CLIP` is the exact text of `to_clip` in `common.wgsl` today:

  ```wgsl
  fn to_clip(pixel: vec2<f32>) -> vec4<f32> {
      return vec4<f32>(pixel / pc.viewport * 2.0 - 1.0, 0.0, 1.0);
  }
  ```

  `METAL_TO_CLIP` returns the same x and the exact negation of the same y:

  ```wgsl
  fn to_clip(pixel: vec2<f32>) -> vec4<f32> {
      let clip = pixel / pc.viewport * 2.0 - 1.0;
      return vec4<f32>(clip.x, -clip.y, 0.0, 1.0);
  }
  ```

  `msl_prelude` asserts `VULKAN_TO_CLIP` occurs exactly once in `common` (a panic message that names `to_clip` and says the MSL prelude needs its text unchanged) and replaces it. The comment lines above the function stay as they are. A doc comment on `METAL_TO_CLIP` says why: Metal's clip space is y-up, the fragment position is the same in both APIs, and negation is exact in `f32`.

- [ ] **Step 5: Write the build step** in `build.rs`: `#[path = "shaders/msl.rs"] mod msl;` and `#[path = "shaders/slots.rs"] mod slots;` beside the `compose` line; in `main`, after the SPIR-V loops, `if env::var("CARGO_CFG_TARGET_VENDOR").as_deref() == Ok("apple") { write_msl(&common, shader_dir, &out_dir); }` with a comment that the script runs on the host, so `cfg!` would read the Mac. Two new functions beside `compile`:
  - `fn msl_options() -> naga::back::msl::Options`: `lang_version: (2, 4)`; `per_entry_point_map` with `"vs_main"` and `"fs_main"`, each an `EntryPointResources` whose `resources` map `ResourceBinding { group: 0, binding: ATLAS_BINDING }` to `BindTarget { texture: Some(ATLAS_TEXTURE), .. }`, `NEAREST_BINDING` to `sampler: Some(BindSamplerTarget::Resource(NEAREST_SAMPLER))`, `LINEAR_BINDING` to `Resource(LINEAR_SAMPLER)`, with `immediates_buffer: Some(PUSH_BUFFER)` and `sizes_buffer: None`; `inline_samplers` empty; `fake_missing_bindings: false`; the rest `..Default::default()`. A `const` assertion holds `PUSH_BUFFER != INSTANCE_BUFFER`.
  - `fn write_msl(common: &str, shader_dir: &Path, out_dir: &Path)`: for each of `msl::MSL_SHADERS`, compose `msl::msl_prelude(common)` and the shader as `main` composes the SPIR-V source, parse and validate as `compile` does, call `naga::back::msl::write_string` with `PipelineOptions { entry_point: None, vertex_pulling_transform: false, ..Default::default() }`, and write `<name>.metal`. It panics, naming the shader, when `write_string` fails, when any entry of `TranslationInfo::entry_point_names` is an `Err` (a missing binding), and when the names are not exactly `vs_main` and `fs_main`.
  - Parsing and validating go into one new function, `parse_and_validate(name, path, source) -> (Module, ModuleInfo)`, which `write_msl` calls. When `git diff` shows no foreign change in `build.rs`, `compile` calls it too, so the code exists once (rule 20) and `compile`'s body otherwise stays as it is; when it shows one, `compile` is left alone and the two copies are listed for the coordinator.

- [ ] **Step 6: Verify on the Mac the facts the step relies on** and record each in the Execution notes:
  - the translated entry point names are `vs_main` and `fs_main` (the build's assertion passes). If naga renames them, keep the assertion on the names naga writes, give `MSL_SOURCES` the matching names in a constant beside it, and record the names;
  - naga writes all five shaders at `lang_version (2, 4)` without an error. If it refuses a construct at 2.4, stop and report the construct to the coordinator (design §9 call 4 holds MSL 2.4);
  - `naga::back::msl::Options` and `PipelineOptions` have the fields named above in 30.0.1 (`vertex_pulling_transform` is at `src/back/msl/mod.rs:425`).

- [ ] **Step 7: Add the module.** `src/lib.rs`: `#[cfg(target_vendor = "apple")] mod metal;` after `mod lines;`. `src/metal.rs` declares `mod pipelines;` and `#[cfg(test)] mod tests;`; `src/metal/pipelines.rs` holds `MSL_SOURCES`.

- [ ] **Step 8: Run the tests.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render msl`. Expected: `msl_prelude_changes_only_to_clip`, `an_edited_to_clip_fails_the_prelude`, `msl_slots_match_the_slot_table` pass. Recorded breaks: return `common` unchanged from `msl_prelude` (the first test fails); give `immediates_buffer` slot 2 (the slot test fails).

- [ ] **Step 9: Show Android is unchanged.**
  - `CARGO_INCREMENTAL=0 ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a build -p framebind-render`, then `find target/aarch64-linux-android -path '*framebind-render-*/out/*' -name '*.metal'`. Expected: no output.
  - `find target/debug/build -path '*framebind-render-*/out/*' -name '*.metal' | xargs -n1 basename | sort -u`. Expected: the five names.

- [ ] **Step 10: Verify.** `cargo fmt --check`, the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render`, the NDK clippy line, both function-limit lines (`write_msl` and `msl_options` within rule 19), the word tests, `CARGO_INCREMENTAL=0 cargo test -p framebind-render --test shader_layout`.

- [ ] **Step 11: List the changed and new files for the coordinator.**

### Task 3: The device, the layout mapping and the pipelines (size: M; `unsafe`: yes)

**Files:**
- Create: `crates/framebind-render/src/metal/device.rs`, `src/metal/layout.rs`, `src/metal/tests/pipelines.rs`
- Modify: `src/metal.rs`, `src/metal/pipelines.rs`, `src/metal/tests.rs`, `src/metal/tests/msl.rs` (the attribute count), `src/vulkan/mod.rs` (one new gated `pub(crate) use` line)

**Interfaces:**
- Consumes: `MSL_SOURCES`, `shaders/slots.rs` (task 2).
- Produces:
  - `src/vulkan/mod.rs`: a new block for the names only Metal reads, `#[cfg(target_vendor = "apple")] pub(crate) use self::pipelines::{COLOR_GLYPH_LAYOUT, GLYPH_LAYOUT, InstanceLayout, LINE_LAYOUT, QUAD_LAYOUT, SHADOW_LAYOUT};`. The gate is needed: on Android nothing reads these names through the re-export, and an unused `pub(crate) use` fails `-D warnings` (checked in a scratch crate for both targets). The names are `pub(crate)` in `pipelines.rs` already, which stays untouched.
  - `metal.rs`: `pub(crate) const METAL_ALLOCATION_FAILED: i32 = i32::MIN;` (a buffer, texture, command buffer or encoder Metal did not make; outside every `VkResult` and every `NSError` code Metal documents); `pub(crate) fn device_error(error: &NSError) -> RenderError` (`Device(i32::try_from(error.code()).unwrap_or(i32::MAX))`, never the error's text).
  - `metal/device.rs`: `pub(crate) type Device = ProtocolObject<dyn MTLDevice>;` `pub(crate) struct Gpu { pub(crate) device: Retained<Device>, pub(crate) queue: Retained<ProtocolObject<dyn MTLCommandQueue>>, pub(crate) event: Retained<ProtocolObject<dyn MTLSharedEvent>> }` with `pub(crate) fn new() -> Result<Gpu, RenderError>` (`Unsupported("metal")` when `MTLCreateSystemDefaultDevice` returns nil; `Device(METAL_ALLOCATION_FAILED)` for a nil queue or event); `pub(crate) struct SharedBuffer` with `new(device: &Device, size: u64) -> Result<SharedBuffer, RenderError>` (shared storage), `buffer(&self) -> &ProtocolObject<dyn MTLBuffer>`, `size(&self) -> u64`, `unsafe fn bytes(&self) -> &[u8]`, `unsafe fn wipe_front(&mut self, len: u64)`, `unsafe fn write(&mut self, offset: u64, bytes: &[u8])`, `fn leak(self)`; its `Drop` wipes every byte through `backend::wipe`, and its doc says the owner drops it only once the GPU is done with it and calls `leak` otherwise.
  - `metal/layout.rs`: `pub(crate) fn vertex_format(format: vk::Format) -> Option<MTLVertexFormat>` (`R32G32B32A32_SFLOAT` to `Float4`, `R32_SFLOAT` to `Float`, `R16G16B16A16_UINT` to `UShort4`, `R32_UINT` to `UInt`, anything else `None`); `pub(crate) fn vertex_descriptor(layout: &InstanceLayout) -> Result<Retained<MTLVertexDescriptor>, RenderError>` (buffer `INSTANCE_BUFFER`, per-instance step, step rate 1, stride `layout.stride`, attribute `i` at `layout.attrs[i]`; an unmapped format is `Unsupported("metal vertex format")`).
  - `metal/pipelines.rs`: `pub(crate) type PipelineState = ProtocolObject<dyn MTLRenderPipelineState>;` `pub(crate) fn layout_of(kind: Kind) -> &'static InstanceLayout`; `pub(crate) fn compile_library(device: &Device, source: &str) -> Result<Retained<ProtocolObject<dyn MTLLibrary>>, RenderError>`; `pub(crate) fn make_pipeline(device: &Device, library: &ProtocolObject<dyn MTLLibrary>, descriptor: &MTLVertexDescriptor) -> Result<Retained<PipelineState>, RenderError>`; `pub(crate) struct Pipelines` with `new(device: &Device) -> Result<Pipelines, RenderError>`, `state(&self, kind: Kind) -> &PipelineState`, `nearest(&self) -> &ProtocolObject<dyn MTLSamplerState>`, `linear(&self) -> &ProtocolObject<dyn MTLSamplerState>`.
  - `metal/tests.rs`: `fn skips_metal(value: Option<&str>) -> bool` (true only for `Some("skip")`); `pub(super) fn metal_or_skip<T>(make: impl FnOnce() -> Result<T, RenderError>) -> Option<T>` (reads `FRAMEBIND_METAL_TESTS`; on skip prints one line naming the variable and returns `None`; otherwise panics with `{error:?}`, so the message holds `Unsupported("metal")`).

- [ ] **Step 1: Read the shared file.** `git diff -- crates/framebind-render/src/vulkan/mod.rs`. Add the one line; change nothing else.

- [ ] **Step 2: Write the failing tests** in `src/metal/tests/pipelines.rs` and `src/metal/tests.rs`:

  ```rust
  #[test]
  fn only_the_exact_skip_value_skips_metal() {
      assert!(skips_metal(Some("skip")));
      for value in [None, Some(""), Some("0"), Some("SKIP"), Some("skip ")] {
          assert!(!skips_metal(value));
      }
  }

  #[test]
  fn every_layout_format_has_a_metal_format() {
      for kind in [Kind::Shadow, Kind::Quad, Kind::Line, Kind::Glyph, Kind::ColorGlyph] {
          for (format, _) in layout_of(kind).attrs {
              assert!(vertex_format(*format).is_some(), "{kind:?}");
          }
      }
      assert_eq!(vertex_format(vk::Format::R16G16B16A16_UINT), Some(MTLVertexFormat::UShort4));
      assert_eq!(vertex_format(vk::Format::R32_UINT), Some(MTLVertexFormat::UInt));
      assert_eq!(vertex_format(vk::Format::R8_UNORM), None);
  }
  ```

  Device tests, each starting `let Some(gpu) = metal_or_skip(Gpu::new) else { return };`:
  - `position_pipelines_build_from_msl`: `Pipelines::new(&gpu.device)` is `Ok`, and `state(kind)` answers for all five kinds.
  - `a_missing_attribute_fails_the_pipeline`: the quad's library and a descriptor from `InstanceLayout { stride: QUAD_LAYOUT.stride, attrs: &QUAD_LAYOUT.attrs[..5] }` give `Err(RenderError::Device(_))` from `make_pipeline`; the full layout gives `Ok` (so the test can fail).
  - `broken_msl_is_a_render_error`: `compile_library` of `MSL_SOURCES[1].2` with one `}` removed is `Err(RenderError::Device(_))`, and its `Display` text is `vulkan error <code>`, which holds none of the compiler's words.
  - `msl_slots_match_the_slot_table` (in `tests/msl.rs`) gains: each MSL holds exactly `layout_of(kind).attrs.len()` `[[attribute(n)]]` markers, for `n` in `0..len`.

- [ ] **Step 3: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal`. Expected: fails to build.

- [ ] **Step 4: Build `device.rs`, `layout.rs` and `pipelines.rs`.**
  - `compile_library`: `MTLCompileOptions` with `setLanguageVersion(MTLLanguageVersion::Version2_4)` and `setMathMode(MTLMathMode::Safe)`; `newLibraryWithSource_options_error`; an error maps through `device_error`.
  - `make_pipeline`: `vs_main` and `fs_main` from the library, the descriptor, one colour attachment `RGBA8Unorm_sRGB` with premultiplied over (source factor `One`, destination `OneMinusSourceAlpha`, for colour and alpha, as `vulkan/pipelines.rs`'s `premultiplied_over`); a missing function or a refused state maps to `Device`.
  - `Pipelines::new`: one library and one state per entry of `MSL_SOURCES`; the nearest sampler (nearest min and mag filter, no mipmaps, clamp to edge on all three axes, normalised coordinates, LOD 0 to 0) and the linear one (the same with linear filters), the twins of `atlas_sampler_info` and `linear_atlas_sampler_info`, named in their docs.
  - Each `unsafe` call (`objectAtIndexedSubscript`, `setOffset`, `setBufferIndex`, `setStride`, the colour attachment subscript) gets its `// SAFETY:` comment: the index is below Metal's 31 attributes and 31 buffer layouts, and the descriptor is the one just made.

- [ ] **Step 5: Verify on the Mac and record:**
  - `mathMode` against `fastMathEnabled`: `objc2-metal` 0.3.2 marks `fastMathEnabled` deprecated and has `setMathMode(MTLMathMode::Safe)` (read in the registry copy, `MTLLibrary.rs` lines 628 to 648). The SDK header gives `mathMode`'s first OS versions; record them, and that the iOS host step (iOS 16 minimum, D-IOS-02) needs a fallback below them.
  - MSL 2.4 sufficing: all five libraries compile at 2.4. If one does not, stop and report the error class (not its text in code) to the coordinator.
  - What Metal checks at pipeline creation: whether the missing attribute is refused by `newRenderPipelineStateWithDescriptor` without the debug layer. If it is not, stop and report to the coordinator with what Metal does refuse there; the test is not weakened.
  - The `objc2-metal` feature names: a call that does not compile for want of a header feature (in this task or a later one) gets that feature added to `crates/framebind-render/Cargo.toml` when `git diff --quiet -- Cargo.lock` stays true after the build; when the lock changes, or the feature pulls in an optional dependency, undo it and stop for the maintainer. Record each added feature.

- [ ] **Step 6: Run the tests.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal`. Expected: all pass. Recorded breaks: `skips_metal` that lowercases its input (`only_the_exact_skip_value_skips_metal` fails); map `R32_SFLOAT` to `Float2` (record whether `position_pipelines_build_from_msl` fails, that is whether Metal refuses the mismatched attribute).

- [ ] **Step 7: Verify.** `cargo fmt --check`, the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render`, the NDK clippy line, both function-limit lines, the word tests.

- [ ] **Step 8: List the changed and new files for the coordinator.**

### Task 4: The frame: loop, target, ring, push block and encoding (size: L; `unsafe`: yes)

**Files:**
- Create: `src/metal/flow.rs`, `src/metal/flow/tests.rs`, `src/metal/target.rs`, `src/metal/encode.rs`, `src/metal/tests/kinds.rs` (the exact-pixel tests now; task 7 adds the bound tests)
- Modify: `src/metal.rs`, `src/metal/tests.rs`, `src/vulkan/mod.rs`, `src/vulkan/draw_plan.rs`, `src/vulkan/frame.rs`, `src/vulkan/pipelines/groups.rs`

**Interfaces:**
- Consumes: `Gpu`, `SharedBuffer`, `Pipelines`, `METAL_ALLOCATION_FAILED`, `device_error`, `metal_or_skip` (task 3); `INSTANCE_BUFFER`, `PUSH_BUFFER`, `ATLAS_TEXTURE`, `NEAREST_SAMPLER`, `LINEAR_SAMPLER` (task 2).
- Produces:
  - The visibility edits (design §5.9; no other change in these files):
    - `vulkan/draw_plan.rs`: `pub(super)` to `pub(crate)` on `FrameLayout`, `PipelineRef`, `PipelineRef::binding`, `BindLayout`, `Binding` and its three fields, `Step`, `DrawPlan` and its six fields, `plan_draws`.
    - `vulkan/frame.rs`: `pub(super) struct AtlasUse` to `pub(crate)` (its fields are `pub` already).
    - `vulkan/pipelines/groups.rs:56`: `pub(in crate::vulkan) enum RenderPassUse` to `pub(crate)`. `PipelineRef::Line` and `PipelineRef::Opaque` carry it, and with `PipelineRef` at `pub(crate)` rustc 1.100 reports `private_interfaces` for it (checked in a scratch crate); see "Open points".
    - `vulkan/mod.rs`, the names `mod.rs` itself reads, in place (a second `use` of a name is E0252): `const RING_BYTES` becomes `pub(crate) const RING_BYTES`; `use self::draw_plan::FrameLayout;` becomes `pub(crate) use`; `use self::warnings::WarningLog;` becomes `pub(crate) use`; `PipelineSet` leaves the private `use self::pipelines::{..}` line for its own `pub(crate) use self::pipelines::PipelineSet;`.
    - `vulkan/mod.rs`, the names only Metal reads, in task 3's gated block: `#[cfg(target_vendor = "apple")] pub(crate) use self::draw_plan::{BindLayout, Binding, DrawPlan, PipelineRef, Step, plan_draws};`, `self::frame::AtlasUse`, `self::pipelines::PUSH_CONSTANT_BYTES` and `self::upload_plan::queue_uploads`. The existing `pub(crate) use self::upload_plan::plan_uploads;` stays as it is.
    - Each changed line is listed in the task's file list. If `git diff` shows a foreign change on one of them, stop and tell the coordinator.
  - `metal.rs`: `pub(crate) const WAIT_TIMEOUT_MS: u64 = 1_000;` (the `u64` of `waitUntilSignaledValue:timeoutMS:`, rule 86; its doc names `vulkan::WAIT_TIMEOUT_NS` as its twin); `pub(crate) const MAX_TEXTURE_SIDE_PX: u32 = 16_384;`; `pub(crate) const METAL_WAIT_TIMED_OUT: i32 = i32::MIN + 1;` (the readback's wait did not end in time); `pub(crate) struct Renderer` with:
    - `pub(crate) fn new(surface: Size) -> Result<Renderer, RenderError>`: refuses a side of 0 or above `MAX_TEXTURE_SIDE_PX` with `Device(METAL_ALLOCATION_FAILED)` before any Metal call;
    - `pub(crate) fn draw(&mut self, scene: &Scene, uploads: Vec<TextureUpload>, clear: Rgba) -> Result<FrameStats, RenderError>`;
    - `pub(crate) fn read_image(&mut self) -> Result<Image, RenderError>`: waits for the last committed frame, at most `WAIT_TIMEOUT_MS` (`Device(METAL_WAIT_TIMED_OUT)` past it), reads its command buffer's status, copies the readback into an `Image`, then wipes the readback range;
    - `pub(crate) fn take_warnings(&mut self) -> Vec<Warning>` and `pub(crate) fn committed_frames(&self) -> u64`.
  - `metal/flow.rs` (pure, no Metal type):
    - `pub(crate) trait MetalOps { fn wait_slot(&mut self, slot: usize) -> Result<bool, RenderError>; fn encode_and_commit(&mut self, slot: usize, uploads: &[TextureUpload]) -> Result<FrameStats, RenderError>; fn warn(&mut self, kind: &'static str); }` (`Ok(false)` from `wait_slot` is a timeout);
    - `#[derive(Default)] pub(crate) struct MetalLoop` with `pub(crate) fn draw(&mut self, ops: &mut impl MetalOps, uploads: Vec<TextureUpload>) -> Result<FrameStats, RenderError>` and `pub(crate) fn committed(&self) -> u64`;
    - `pub(crate) enum BufferState { Pending, Completed, Failed(i32) }` and `pub(crate) fn slot_ready(signalled: bool, state: BufferState) -> Result<bool, RenderError>`.
  - `metal/target.rs`: `pub(crate) struct Target` with `new(device: &Device, size: Size) -> Result<Target, RenderError>`, `texture(&self) -> &ProtocolObject<dyn MTLTexture>`, `encode_readback(&self, command_buffer: &ProtocolObject<dyn MTLCommandBuffer>) -> Result<(), RenderError>`, `unsafe fn read(&mut self) -> Image`.
  - `metal/encode.rs`: `#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)] pub(crate) struct PushBlock { viewport: [f32; 2], atlas_size: [f32; 2], sequence_base: u32, reserved: [u32; 3] }` with a compile-time assertion that its size is `PUSH_CONSTANT_BYTES`; `pub(crate) fn push_block(viewport: Size, atlas_side: Option<u32>) -> PushBlock`; `pub(crate) struct AtlasView<'a> { pub(crate) texture: &'a ProtocolObject<dyn MTLTexture>, pub(crate) side: u32 }`; `pub(crate) struct EncodeFrame<'a> { pub(crate) pipelines: &'a Pipelines, pub(crate) ring: &'a ProtocolObject<dyn MTLBuffer>, pub(crate) arrays: [(u64, u32); ARRAYS], pub(crate) batches: &'a [Batch], pub(crate) viewport: Size, pub(crate) atlases: [Option<AtlasView<'a>>; 2] }` (index 0 grey, 1 colour); `pub(crate) fn encode_draws(encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>, frame: &EncodeFrame<'_>) -> Result<(), RenderError>`.
  - `metal/tests.rs`: `pub(super) fn draw_image(renderer: &mut Renderer, scene: &Scene, uploads: Vec<TextureUpload>, clear: Rgba) -> Image` (draw, then `read_image`).

- [ ] **Step 1: Read the shared files.** `git diff -- crates/framebind-render/src/vulkan/mod.rs crates/framebind-render/src/vulkan/draw_plan.rs crates/framebind-render/src/vulkan/frame.rs crates/framebind-render/src/vulkan/pipelines/groups.rs`.

- [ ] **Step 2: Write the loop's failing tests** in `src/metal/flow/tests.rs`, with a fake `MetalOps` that records `Wait(slot)`, `Encode { slot, uploads }` and `Warn(kind)` and scripts the wait and encode results (the pattern of `vulkan/flow/tests.rs`):
  - `frames_alternate_between_two_slots`: three committed frames encode slots 0, 1, 0; `committed()` is 3.
  - `a_late_slot_skips_and_keeps_uploads`: slot 0's wait returns `Ok(false)`; the frame returns default stats, warns `WARN_FENCE_TIMEOUT` once, records no `Encode`, and the next frame waits on slot 0 again.
  - `kept_uploads_draw_with_the_next_frame`: after the late frame, the next frame's `Encode` carries the late frame's uploads and its own, in order (`queue_uploads` with `MAX_TEXTURE_SIDE_PX`).
  - `an_error_poisons_every_later_frame`: an `Err(Device(-7))` from `encode_and_commit` returns that error; the next two frames return `Device(-7)` and record no call. The same for an `Err` from `wait_slot`.
  - `a_failed_buffer_wins_over_a_late_signal`:

    ```rust
    assert!(matches!(slot_ready(false, BufferState::Failed(3)), Err(RenderError::Device(3))));
    assert!(matches!(slot_ready(true, BufferState::Failed(3)), Err(RenderError::Device(3))));
    assert!(matches!(slot_ready(false, BufferState::Completed), Ok(true)));
    assert!(matches!(slot_ready(true, BufferState::Pending), Ok(true)));
    assert!(matches!(slot_ready(false, BufferState::Pending), Ok(false)));
    ```

  And in `src/metal/tests.rs`:

  ```rust
  #[test]
  fn the_metal_timeout_equals_the_vulkan_timeout() {
      assert_eq!(WAIT_TIMEOUT_MS * 1_000_000, crate::vulkan::WAIT_TIMEOUT_NS);
  }

  #[test]
  fn the_push_block_is_32_bytes() {
      assert_eq!(size_of::<PushBlock>(), PUSH_CONSTANT_BYTES as usize);
      assert_eq!(offset_of!(PushBlock, atlas_size), 8);
      assert_eq!(offset_of!(PushBlock, sequence_base), 16);
  }

  #[test]
  fn an_unusable_surface_size_is_refused() {
      for (w, h) in [(0, 64), (64, 0), (MAX_TEXTURE_SIDE_PX + 1, 1)] {
          let refused = Renderer::new(Size { w, h });
          assert!(matches!(refused, Err(RenderError::Device(METAL_ALLOCATION_FAILED))));
      }
  }
  ```

  (`the_push_block_is_32_bytes` reads the WGSL side through `push_constants_are_32_bytes_on_both_sides` in `vulkan/pipelines/tests.rs`, which pins `PUSH_CONSTANT_BYTES` to naga's size of the block and `sequence_base` to offset 16.)

- [ ] **Step 3: Write the device tests' failing forms** in `src/metal/tests/kinds.rs`. Each makes its own `Renderer` through `metal_or_skip`, uses whole-pixel rectangles and colours whose channels are 0 or 255, and asserts exact bytes at pixel centres away from edges (no bound; the bound waits for task 6):
  - `a_top_left_quad_lands_top_left`: on 64 by 64 cleared to opaque black, a red quad over `(0, 0, 32, 32)` and a green one over `(32, 32, 32, 32)`; `image.pixel(8, 8) == [255, 0, 0, 255]`, `image.pixel(48, 48) == [0, 255, 0, 255]`, `image.pixel(48, 8) == [0, 0, 0, 255]`, `image.pixel(8, 48) == [0, 0, 0, 255]`.
  - `a_later_batch_draws_its_own_instances`: quad A (red, left half), a shadow, then quad B (blue, right half) in that push order, so B's batch draws from instance 1 of the quad array (`baseInstance` 1); the right half reads blue and the left red.
  - `an_empty_scene_draws_the_clear`: every pixel equals the reference's clear bytes for an opaque clear of 0 and 255 channels.
  - `an_oversized_scene_drops_and_warns`: more quads than one frame's 2 MiB slice holds (`RING_BYTES / FRAMES_IN_FLIGHT / size_of::<QuadInstance>() + 1`); `draw` is `Ok` and `take_warnings()` holds `Warning { kind: WARN_RING_OVERFLOW, count: 1 }`.
  - `non_finite_values_draw_without_error`: quads with NaN and infinite bounds, radii and fill, a shadow with an infinite blur, a line with a NaN point; `draw` and `read_image` are `Ok`.

- [ ] **Step 4: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal`. Expected: fails to build.

- [ ] **Step 5: Make the visibility edits** listed above, and compile: `CARGO_INCREMENTAL=0 cargo check -p framebind-render --tests`. The list above is every token the Metal code names; if the compiler asks for another (a `private_interfaces` warning or an E0603), stop and tell the coordinator before widening it. Then the NDK clippy line, which shows no gated name is left unread on Android.

- [ ] **Step 6: Build `flow.rs`.** `MetalLoop` holds the next slot, `pending: Vec<TextureUpload>`, the poisoning error and the committed count. `draw`: a poisoned loop returns the same error (a private `fn copy_of(error: &RenderError) -> RenderError`, since `RenderError` is not `Clone`) and calls nothing; `queue_uploads(&mut self.pending, uploads, MAX_TEXTURE_SIDE_PX)`; `wait_slot(slot)`: `Ok(false)` warns `WARN_FENCE_TIMEOUT`, keeps the slot and the uploads and returns `FrameStats::default()`; `Err` poisons; `encode_and_commit(slot, &self.pending)`: `Ok` clears `pending`, moves to the next slot (`FRAMES_IN_FLIGHT`) and counts; `Err` poisons. Acquire, stale, present and the presented count are not part of it (design §5.6).

- [ ] **Step 7: Build `target.rs`, `encode.rs` and the frame in `metal.rs`.**
  - `Target`: a private `RGBA8Unorm_sRGB` texture (usage render target), and a `SharedBuffer` readback of `4 * w * h` bytes, rows of `4 * w` bytes; `read` copies into an `Image` and wipes the range through `SharedBuffer::wipe_front`.
  - `Renderer` holds `Gpu`, `Pipelines`, `Target`, the ring (`SharedBuffer` of `RING_BYTES`, written through `Ring::new(RING_BYTES, FRAMES_IN_FLIGHT)`), a `MetalLoop`, per slot its last signalled value and its last command buffer (`Retained`, design §9 item 3), the next event value, a kept `Vec<Batch>` (`Scene::batches_into`), and a `WarningLog`. A private struct that borrows the renderer's fields other than its `MetalLoop`, plus the scene and the clear, implements `MetalOps`.
  - `wait_slot`: a slot with no kept command buffer is `Ok(true)`; otherwise `waitUntilSignaledValue_timeoutMS(value, WAIT_TIMEOUT_MS)`, then the kept buffer's `status()` and `error()` read into a `BufferState` (`Failed` carries the `NSError` code through `device_error`'s conversion), then `slot_ready`. The status is read even after a timeout, so a failed buffer that never signals still reports its error. On `Ok(true)` the kept buffer is dropped.
  - `encode_and_commit`, inside `objc2::rc::autoreleasepool`: a command buffer (`None` is `Device(METAL_ALLOCATION_FAILED)`); `pack_instances(&ring, slot as u32, scene, ..)` into the ring, `RingOverflow` noted when `packed.dropped`; the render pass on the target (clear to `to_linear_premul(clear)`, store), the full viewport (`MTLViewport { originX: 0.0, originY: 0.0, width, height, znear: 0.0, zfar: 1.0 }`), `encode_draws`, `endEncoding` (also on an error, before returning it); `Target::encode_readback`; `encodeSignalEvent_value` with the next value; `commit`. The slot keeps the value and the buffer. `WarningLog::next_frame` once per draw. `FrameStats::record_and_submit_us` as Vulkan measures it.
  - `encode_draws` calls `plan_draws(&DrawPlan { layout: FrameLayout::Plain, set: PipelineSet::Position, atlases, counts: arrays.map(|(_, n)| n), runs: &[], routes: &LineRoutes::new() }, batches, ..)`, with `atlases` from which entries of `frame.atlases` are `Some`. For each step:
    - `Step::Bind { pipeline: PipelineRef::Kind(PipelineSet::Position, kind), array }`: `setRenderPipelineState(pipelines.state(kind))`; the ring at `arrays[array].0` on `INSTANCE_BUFFER`; `push_block(viewport, side of the atlas pipeline.binding().push names)` with `setVertexBytes` of all 32 bytes on `PUSH_BUFFER`; for `binding.set == Some(atlas)`, the atlas texture on `ATLAS_TEXTURE`, `pipelines.nearest()` on `NEAREST_SAMPLER` and `pipelines.linear()` on `LINEAR_SAMPLER`.
    - `Step::Draw { first, count }`: `drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(TriangleStrip, 0, 4, count, first)`.
    - Any other `PipelineRef`, any other set, and `Step::GlyphBase`: `debug_assert!(false, ..)` and `Err(RenderError::Unsupported("metal step"))`. For this layout and set the walk emits none of them (read in `draw_plan.rs`).
  - `push_block`: `viewport` in pixels, `atlas_size` the atlas side as `f32` in both lanes, 1.0 without an atlas, as `draw_batches_with` pushes it; `sequence_base` and `reserved` 0.

- [ ] **Step 8: Verify on the Mac and record:**
  - `baseInstance` with a per-instance `[[stage_in]]` offsets the attribute fetch: `a_later_batch_draws_its_own_instances` passes. If it does not, set the ring offset per draw with `setVertexBufferOffset_atIndex(arrays[array].0 + first * stride, INSTANCE_BUFFER)` and draw with `baseInstance` 0, record the outcome, and keep the test.
  - The shared event after a failed command buffer (design §9 item 3): search the SDK header (`MTLEvent.h`, `MTLCommandBuffer.h` under the Command Line Tools SDK) and Apple's documentation for whether an encoded signal runs after an earlier command fails. Record the answer, or that neither says. `wait_slot` reads the kept buffer's status after every wait, timed out or not, so the code is right under either behaviour and nothing changes on either outcome.
  - `MAX_TEXTURE_SIDE_PX`: Apple's Metal feature set tables give the largest 2D texture side for the GPU families iOS 16 runs on and for the M4. If any of them is below 16,384, use the smallest, update the constant, and record the source.
  - For the record only (design §9 item 8): a throwaway test, deleted before the task ends, sets `MTLViewport { originY: h, height: -h }` on a frame and reports whether `MTL_DEBUG_LAYER=1` accepts it. Record the answer; nothing depends on it.

- [ ] **Step 9: Run the tests.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal`. Expected: all pass. Recorded breaks: return `VULKAN_TO_CLIP` from `msl_prelude` (`a_top_left_quad_lands_top_left` fails); drop the uploads on a late slot (`kept_uploads_draw_with_the_next_frame` fails); clear the poison after one frame (`an_error_poisons_every_later_frame` fails); use `baseInstance` 0 (`a_later_batch_draws_its_own_instances` fails); never note `RingOverflow` (`an_oversized_scene_drops_and_warns` fails).

- [ ] **Step 10: Verify.** `cargo fmt --check`, the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render`, the NDK clippy line, both function-limit lines, the word tests.

- [ ] **Step 11: List the changed and new files for the coordinator**, with each changed `vulkan/` line.

### Task 5: Uploads, atlases, staging, the wipes and the heap count (size: L; `unsafe`: yes)

**Files:**
- Create: `src/metal/atlas.rs`, `src/metal/staging.rs`, `src/metal/tests/uploads.rs`, `src/metal/tests/wipe.rs`, `src/metal/tests/heap.rs`
- Modify: `src/metal.rs`, `src/metal/encode.rs` (atlases in `EncodeFrame`), `src/metal/tests.rs`, `src/vulkan/mod.rs`, `src/vulkan/staging.rs` (branch A) or its two constants (branch B)

**Interfaces:**
- Consumes: `Renderer`, `EncodeFrame`, `AtlasView`, `SharedBuffer`, `MAX_TEXTURE_SIDE_PX`, `METAL_ALLOCATION_FAILED` (tasks 3, 4); `plan_uploads`, `queue_uploads`, `AtlasUse`, `WarningLog` (task 4).
- Produces:
  - `src/vulkan/mod.rs`: `self::upload_plan::UploadPlan` joins the gated block; the staging names of the chosen branch below.
  - `metal/atlas.rs`: `pub(crate) struct Atlases` with `new() -> Atlases`, `plans<'a>(&self, uploads: &'a [TextureUpload]) -> [UploadPlan<'a>; 2]` (grey from staging offset 0, colour from the grey plan's `staging_bytes`, as `vulkan/frame.rs` does; `max_side` `MAX_TEXTURE_SIDE_PX`), `encode_uploads(&mut self, device: &Device, command_buffer: &ProtocolObject<dyn MTLCommandBuffer>, plans: &[UploadPlan<'_>; 2], staging: Option<&ProtocolObject<dyn MTLBuffer>>) -> Result<(), RenderError>`, `encode_release(&mut self, command_buffer: &ProtocolObject<dyn MTLCommandBuffer>) -> Result<(), RenderError>`, `in_use(&self) -> AtlasUse`, `views(&self) -> [Option<AtlasView<'_>>; 2]`.
  - `Renderer`: `pub(crate) fn release(&mut self, waited: bool)`, the drop's second half: `true` drops every buffer, which wipes it; `false` leaks every buffer and texture unwiped. `Drop` waits for the last signalled value (bounded by `WAIT_TIMEOUT_MS`) and calls `release` with the result; `release` runs once.
  - `Renderer` test seams, `#[cfg(test)]`: `pub(crate) fn atlas_texture(&self, atlas: Atlas) -> Option<Retained<ProtocolObject<dyn MTLTexture>>>`; `pub(crate) fn read_texture(&mut self, texture: &ProtocolObject<dyn MTLTexture>) -> Result<Vec<u8>, RenderError>` (blit into a temporary `SharedBuffer`, wait, copy, the buffer dropped and so wiped).
  - `metal/tests.rs`: `pub(super) fn every_kind_scene() -> Scene` (a quad, a shadow, a line, a nearest glyph, a scaled glyph and a colour glyph) and `pub(super) fn atlas_uploads() -> Vec<TextureUpload>` (both atlases a texture of 8 texels a side and a full region of known bytes), shared by the upload, wipe and heap tests (rule 94).
  - Staging, one of two branches (below).

- [ ] **Step 1: Choose the staging branch** (design §9 item 1). Run `git diff -- crates/framebind-render/src/vulkan/staging.rs crates/framebind-render/src/vulkan/frame.rs crates/framebind-render/src/vulkan/staging/tests.rs` now, and record the output in the Execution notes.
  - **Branch A, no foreign change in those files:** `Staging` becomes generic, with Vulkan's tests and `frame.rs` unchanged.
    - `pub(crate) trait StagingBuffer { fn size(&self) -> u64; unsafe fn wipe_front(&mut self, len: u64); unsafe fn write(&mut self, offset: u64, bytes: &[u8]); }`; each unsafe method's `# Safety`: no GPU command reads the bytes it touches.
    - `pub(crate) struct Staging<B = HostBuffer>` with the same three fields; a hand-written `impl<B> Default` (a derive would require `B: Default`).
    - `impl<B: StagingBuffer> Staging<B>`: `wipe_used`, `shrink_due`, and `pub(crate) unsafe fn stage_into<'a>(&mut self, bytes: u64, regions: impl Iterator<Item = &'a CopyRegion<'a>>, ensure: impl FnOnce(&mut Option<B>, u64, bool) -> Result<(), RenderError>) -> Result<Option<&B>, RenderError>`, holding today's body of `stage`.
    - `impl Staging<HostBuffer>`: `stage` with today's signature, returning `stage_into(..)`'s buffer as `vk::Buffer` (null for none); `destroy` as today. `impl StagingBuffer for HostBuffer` forwards to its methods. `wipe_used_in_all` and `wipe_all_once_idle` stay over `Staging` (`HostBuffer`).
    - `KEEP_STAGING_BYTES`, `STAGING_SHRINK_AFTER_FRAMES` and `Staging` become `pub(crate)`, `StagingBuffer` is new. In `vulkan/mod.rs`, `use self::staging::{Staging, wipe_all_once_idle};` becomes `pub(crate) use self::staging::Staging;` and `use self::staging::wipe_all_once_idle;` (in place), and `self::staging::{KEEP_STAGING_BYTES, StagingBuffer}` join the gated block.
    - `metal/staging.rs`: `impl StagingBuffer for SharedBuffer`; `pub(crate) unsafe fn ensure_shared(device: &Device, slot: &mut Option<SharedBuffer>, bytes: u64, shrink: bool) -> Result<(), RenderError>`, with `ensure_staging`'s size rule (`bytes.max(KEEP_STAGING_BYTES).next_power_of_two()`, replace when too small or when shrinking a larger one), its doc naming `vulkan::atlas_texture::ensure_staging` as its twin. The renderer holds `[Staging<SharedBuffer>; FRAMES_IN_FLIGHT as usize]`.
    - First check: `CARGO_INCREMENTAL=0 cargo test -p framebind-render vulkan::staging` passes with `staging/tests.rs` untouched.
  - **Branch B, a foreign change in any of those files:** `KEEP_STAGING_BYTES` and `STAGING_SHRINK_AFTER_FRAMES` become `pub(crate)` (two tokens, added only if those lines hold no foreign change), with `self::staging::{KEEP_STAGING_BYTES, STAGING_SHRINK_AFTER_FRAMES}` in the gated block of `vulkan/mod.rs`. `metal/staging.rs` holds `pub(crate) struct MetalStaging { buffer: Option<SharedBuffer>, used: u64, frames_since_large: u32 }` with `pub(crate) unsafe fn stage<'a>(&mut self, device: &Device, bytes: u64, regions: impl Iterator<Item = &'a CopyRegion<'a>>) -> Result<Option<&ProtocolObject<dyn MTLBuffer>>, RenderError>` (`self::upload_plan::CopyRegion` joins the gated block) and a copy of `shrink_due` and of the size rule, each doc naming its twin in `vulkan/staging.rs` and `vulkan/atlas_texture.rs`, and saying the neutral move (design §8 item 9) merges them first. Port the shrink tests of `vulkan/staging/tests.rs` to `metal/tests/wipe.rs` for the copy.

- [ ] **Step 2: Write the failing tests.** In `src/metal/tests/uploads.rs` (device tests through `metal_or_skip`; exact bytes, no bound):
  - `uploads_reach_the_atlas_in_plan_order`: for each atlas, one frame's list `[region before any resize, Resize(4), region (0, 0, 4, 4), Clear, region (1, 1, 2, 2)]` (the colour ones as `ColorResize`, `ColorRegion`, `ColorClear`); `read_texture` of the atlas equals, texel for texel, a `ReferenceAtlases` fed the same list (`grey.texel(x, y)`, `color.texel(x, y)`); `take_warnings()` holds `AtlasRegionBeforeResize`.
  - `a_glyph_batch_without_atlas_draws_nothing`: glyphs and colour glyphs with no upload ever; the image equals the empty scene's image byte for byte.
  - `invalid_atlas_steps_change_no_texture`: after a valid `Resize(4)` and region, a frame with `Resize(0)`, `Resize(MAX_TEXTURE_SIDE_PX + 1)` and a region at `(3, 3, 2, 2)`: the grey texture is the same object (`Retained::as_ptr` equal) with the same texels, and `take_warnings()` holds `AtlasResizeInvalid` and `AtlasRegionInvalid`.
  - `an_empty_scene_still_applies_uploads`: frame 1, an empty scene with `Resize(8)` and a full region; frame 2, a nearest glyph over that region and no upload; the atlas's texels equal the region, and the glyph's centre pixel is not the clear.
  - `a_large_upload_reaches_the_atlas`: `ColorResize(256)` and one 256 by 256 `ColorRegion` (256 KiB, past `KEEP_STAGING_BYTES`); `read_texture` equals the region's bytes.

  In `src/metal/tests/wipe.rs`:
  - `staging_is_wiped_before_its_next_use`: frame 1 uploads `n` bytes on slot 0; frame 2 (slot 1) uploads nothing; frame 3 (slot 0 again) uploads nothing; `wiped_by(|| draw frame 3)` is `n` rounded as the plan places it (the staging bytes of frame 1's plan).
  - `an_atlas_is_cleared_before_release`: keep `atlas_texture(Atlas::Grey)` of a filled atlas; a frame with `Resize(16)` replaces it; after `read_image`, `read_texture(&kept)` is all zeros. The same for the colour atlas.
  - `drop_wipes_ring_staging_and_readback`: after one frame with an upload, `wiped_by(|| drop(renderer))` equals `RING_BYTES + KEEP_STAGING_BYTES + 4 * w * h` (the ring, the one grown staging buffer, the readback).
  - `a_failed_drop_wait_wipes_nothing`: `wiped_by(|| renderer.release(false))` is 0; the test then drops the renderer, whose `release` does not run again.

  In `src/metal/tests/heap.rs`:

  ```rust
  #[test]
  fn a_steady_frame_allocates_nothing() {
      let surface = Size { w: 64, h: 64 };
      let Some(mut renderer) = metal_or_skip(|| Renderer::new(surface)) else { return };
      let scene = every_kind_scene();
      renderer.draw(&scene, atlas_uploads(), CLEAR).expect("first frame");
      for _ in 0..2 {
          renderer.draw(&scene, Vec::new(), CLEAR).expect("warm-up frame");
      }
      let ops = heap_ops(|| {
          renderer.draw(&scene, Vec::new(), CLEAR).expect("steady frame");
      });
      assert_eq!(ops, 0);
  }
  ```

  `CLEAR` is an opaque colour local to the file.

- [ ] **Step 3: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal`. Expected: fails to build.

- [ ] **Step 4: Build `atlas.rs`, `staging.rs` and the frame's upload half.** In `encode_and_commit`, after the slot's wait:
  - the slot's staging wipes the bytes its last upload wrote, then writes this frame's regions at the plans' offsets (`stage_into` or `MetalStaging::stage`, with `ensure_shared`);
  - each plan's warnings are noted in the `WarningLog`;
  - for each atlas whose plan has a resize: the old texture, if any, is cleared by a render pass (`loadAction` clear to zero, store) before its last reference goes; the new private texture (`R8Unorm` or `RGBA8Unorm_sRGB`, usage shader read and render target, side the plan's) is cleared by a render pass too, since Metal does not promise a new private texture's contents and the plan's model is a texture of zeros; a plan's `clear` on an existing texture is the same pass;
  - then one blit encoder copies each region from staging (`copyFromBuffer:..:toTexture:..`, source bytes per row `w * bytes_per_texel`);
  - `in_use()` and `views()` feed `EncodeFrame`, so a glyph batch whose atlas has no texture is skipped by the plan (`AtlasUse`), as on Vulkan.
  - A texture Metal does not make is `Device(METAL_ALLOCATION_FAILED)`.
  - `Drop`: waits for the last signalled value; on success encodes `encode_release` (both atlases cleared), commits, waits again, then `release(true)`; on a failed wait `release(false)`, which leaks the ring, the readback, the staging buffers and the atlases unwiped, as Vulkan's drop leaks after a failed idle wait.

- [ ] **Step 5: Verify on the Mac and record:**
  - The heap count: if `a_steady_frame_allocates_nothing` reads above 0, find the source. Run the same test in release (`CARGO_INCREMENTAL=0 cargo test -p framebind-render --release a_steady_frame_allocates_nothing`): a 0 there and a count in debug points at `objc2`'s debug-build message checks (design §9 item 8). Report the count and its source to the coordinator and stop. Do not change the test profile, turn the checks off or relax the expected count (design §5.7).

- [ ] **Step 6: Run the tests.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal` and, for branch A, `CARGO_INCREMENTAL=0 cargo test -p framebind-render vulkan::staging`. Expected: all pass. Recorded breaks: skip the old texture's clear pass (`an_atlas_is_cleared_before_release` fails); skip the wipe before staging's next write (`staging_is_wiped_before_its_next_use` fails); leave a new texture uncleared (`uploads_reach_the_atlas_in_plan_order` reads nonzero texels where the reference has zeros, or record that Metal happened to hand back zeros); `release(false)` that wipes (`a_failed_drop_wait_wipes_nothing` fails); one `Vec::with_capacity(1)` in `encode_and_commit` (`a_steady_frame_allocates_nothing` fails).

- [ ] **Step 7: Verify.** `cargo fmt --check`, the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render`, the NDK clippy line, both function-limit lines, the word tests.

- [ ] **Step 8: List the changed and new files for the coordinator**, with the branch taken and the `git diff` that chose it.

### Task 6: Measure the spread, then stop for the maintainer (size: S)

**Files:**
- Create: `src/metal/tests/fuzz.rs` (the class reader, the upload rebuild, the measuring test)
- Modify: `src/metal/tests.rs` (`mod fuzz;`)

**Interfaces:**
- Consumes: `Renderer`, `draw_image`, `metal_or_skip` (tasks 3, 4); `testing::reference::fuzz::{generate_with, Darkening, Case, SURFACE}`, `testing::instances`, `compare_rgba`, `meets_coordinates_bound`, `MAX_DEVICE_CHANNEL_DELTA` (existing, crate-private test code).
- Produces, for task 7:
  - `pub(super) struct InputClasses { pub(super) non_finite_quad: bool, pub(super) negative_shadow: bool, pub(super) color_glyph: bool, pub(super) scaled_glyph: bool }` with `fn plain(&self) -> bool` (none of the four);
  - `pub(super) fn input_classes(scene: &Scene) -> InputClasses`, read from `testing::instances(scene)` with no edit to `fuzz.rs`: a quad instance with any non-finite `f32`; a shadow instance whose `bounds[3]` is below 0; any colour glyph instance; a glyph or colour glyph instance whose `bounds[2..4]` differs from its `uv[2..4]` (the vertex stage's flag);
  - `pub(super) fn fuzz_uploads(case: &Case) -> Vec<TextureUpload>`: for each atlas of `case.atlases` with a texture (`side()`), its resize and one full region built from `texel(x, y)`, which is what `fuzz.rs` fed the reference;
  - the population this task measures: `generate_with(seed, true, darkening)` for `Darkening::Off` and `Darkening::Mixed` (the scene told the clear colour, as an app's scene is), drawn on `fuzz::SURFACE` with `case.clear`.

- [ ] **Step 1: Write the failing tests of the two helpers** (no device):
  - `input_classes_read_the_instances`: a scene of one plain quad is `plain()`; one quad of infinite width sets only `non_finite_quad`; a shadow of height -4 sets only `negative_shadow`; a colour glyph sets `color_glyph`; a glyph drawn at twice its source size sets `scaled_glyph`, and the same glyph at its source size does not.
  - `fuzz_uploads_rebuild_the_reference_atlases`: for seeds 0 to 49 of both darkenings, a fresh `ReferenceAtlases` fed `fuzz_uploads(&case)` has the sides of `case.atlases` and equal texels; a `Darkening::Off` case gives no colour resize.

- [ ] **Step 2: Run them, see them fail, write the helpers, run them again.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal::tests::fuzz`. Expected: fail to build, then pass. Recorded break: drop the `uv` comparison from `scaled_glyph` (the first test fails).

- [ ] **Step 3: Write the measuring test.** `fuzz_spread_by_input_class`, `#[ignore = "a measurement, run by hand"]` as `atlas/tests.rs` in `framebind-text` has. One `Renderer` on `fuzz::SURFACE` draws seeds `0..10_000` for each darkening, single-threaded (`Renderer::draw` takes `&mut self`, so `fuzz::run_seeds`, which shares its check across threads, does not fit). For each scene it compares with `case.render()` through `compare_rgba` and `meets_coordinates_bound(&diff, 4_096)`. It prints, per darkening and per class (`plain`, `non_finite_quad`, `negative_shadow`, `color_glyph`, `scaled_glyph`; a scene counts in every class it holds):
  - the scenes, and how many are within the bound and beyond it;
  - differing pixels: how many scenes have 0, 1, 2 to 6, 7 to 40 and more than 40, and the largest count;
  - `max_channel_delta`: how many scenes have 0, 1, 2, 3, 4 and above 4;
  - the lowest five seeds beyond the bound, with their two counts;
  - the run's time per 1,000 seeds.
  Counts and seeds only: no pixel, no position, no image (rule 7).

- [ ] **Step 4: Run it.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render fuzz_spread_by_input_class -- --ignored --nocapture`. Copy its output into this task's Execution note.

- [ ] **Step 5: Investigate any class beyond the bound** as a defect (`superpowers:systematic-debugging`). Take the lowest seed of that class, reduce its scene by hand to the fewest primitives that still break the bound, and compare the kinds and inputs with `reference.rs`'s table. Report candidate causes with evidence (for example the math functions Metal compiles with, the rasteriser's snap, the sRGB decode). Change no code to make a class pass, exclude no class, widen no bound and drop no seed. A scratch experiment (for example `MTLCompileOptions::setMathFloatingPointFunctions`) runs only in a throwaway test deleted after, and its result is reported, not kept.

- [ ] **Step 6: Verify.** `cargo fmt --check`, the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render`.

- [ ] **Step 7: List the changed and new files for the coordinator.**

- [ ] **Step 8: Stop, report, and wait for the maintainer's word.** Send the coordinator the step 4 output, the investigation of step 5, the time per 1,000 seeds and the seed count it gives for a run under about 30 s. Ask for the maintainer's decisions on: the population compared under the bound in task 7 (each excluded class tied by the maintainer to its row of `reference.rs`'s table); the seed count; and any seed to keep in `metal_seeds.txt`. **Task 7 does not start until the coordinator says so.**

### Task 7: The comparison tests, per kind and fuzzed (size: M)

Starts on the coordinator's word after task 6's stop. The maintainer's decisions (2026-12-06) are in the Amendment at the head of this plan and in Global Constraints, "The bound".

**Files:**
- Modify: `src/metal/tests.rs`, `src/metal/tests/kinds.rs`, `src/metal/tests/fuzz.rs`, `src/testing/reference.rs` (one row of the module doc's table)

**Interfaces:**
- Consumes: `Renderer`, `draw_image`, `metal_or_skip`, `surface`, `every_kind_scene`, `atlas_uploads` (tasks 3 to 5); `input_classes`, `InputClasses`, `fuzz_uploads`, `has_non_finite`, `has_edge_tie`, `level_counts` (task 6, whatever names task 6 gave them: read `metal/tests/fuzz.rs`).
- Produces, in `src/metal/tests.rs`:
  - `pub(super) const MAX_METAL_CHANNEL_DELTA: u8 = 4;` with a doc that names the amendment, says it is the largest channel difference Metal may show against the CPU reference on any pixel, and that the device bound of `identity.rs` is a different comparison (one GPU against itself) and stays as it is;
  - `pub(super) fn assert_within_metal_bound(name: &str, scene: &Scene, uploads: Vec<TextureUpload>, clear: Rgba, surface: Size)`: draws with a fresh `Renderer` (through `metal_or_skip`), renders the reference with `ReferenceAtlases` fed the same uploads, and panics when any pixel's largest channel difference is above `MAX_METAL_CHANNEL_DELTA`, with `name`, the number of pixels above it and the largest difference, never a pixel or a position;
  - in `src/metal/tests/fuzz.rs`: `const METAL_FUZZ_SEEDS: u64 = 2_000;`.

- [ ] **Step 1: The reference table's new row.** In `src/testing/reference.rs`'s module doc table, after "Shadow of negative height", add a row "Non-finite values": the reference's maths and its rasteriser give a defined result for an infinite or NaN input (a NaN edge covers nothing, `raster.rs`); WGSL leaves such arithmetic undefined and a GPU's rasteriser may drop or clip the primitive; consequence "Not claimed equal". Check the claims against `raster.rs` and the shaders before writing them (guideline 62). Run `git diff -- src/testing/reference.rs` first; add only.

- [ ] **Step 2: The exact guard test** in `src/metal/tests/kinds.rs`: `opaque_colours_match_the_reference_exactly`. Through `metal_or_skip`, on 64 by 64: (a) an opaque clear alone, (b) an opaque clear with one quad that covers no pixel, (c) whole-pixel opaque quads over an opaque clear, each for all 256 greys and for every opaque colour whose channels are multiples of 17 (4,096). Every pixel equals the reference byte for byte. A failure names the case and the count of differing pixels, never a pixel. This is the guard against a uniform bias that the 4-level allowance would hide (task 6 found 0 differing pixels in all of them). Record a break: raise the Metal clear colour's red channel by one 8-bit step before `to_linear_premul` in the Metal clear path only (a scratch change, undone) and see the test fail.

- [ ] **Step 3: The per-kind tests** in `src/metal/tests/kinds.rs`, each a hand-built scene on 64 by 64 (or 96 by 96 where the kind needs room) through `assert_within_metal_bound`. No scene holds a non-finite value or a drawn edge within 1/256 px of a pixel-centre line (each test asserts that of its own scene with task 6's readers before drawing, so a later edit cannot slip a tie in):
  - `quads_match_the_reference`: square, rounded and asymmetric radii, a border, fractional edges (at least 1/64 px from a centre line), translucent fills;
  - `shadows_match_the_reference`: three blurs and radii, one fractional;
  - `lines_match_the_reference`: horizontal, vertical, diagonal, a width below one pixel;
  - `nearest_glyphs_match_the_reference`: glyphs at their source size from an 8-texel grey atlas of known bytes (the fuzzer never draws one, so this test is the nearest path's only comparison);
  - `scaled_glyphs_match_the_reference`: the same glyphs at 1.5 and 2 times their source size (the linear sampler);
  - `color_glyphs_match_the_reference`: colour glyphs at opacity 1 and 0.5 from a colour atlas of known bytes;
  - `clipped_primitives_match_the_reference`: every kind under a clip with fractional edges and a nested clip;
  - `darkened_primitives_match_the_reference`: every kind under `Scene::set_darken(0.3)` beside the same kinds undarkened.

- [ ] **Step 4: The fuzz test** in `src/metal/tests/fuzz.rs`: `fuzzed_scenes_stay_within_the_metal_bound`. Seeds `0..METAL_FUZZ_SEEDS` of `Darkening::Off` and `Darkening::Mixed`, `tell_clear` true, one `Renderer` per darkening (task 6's reason: a colour atlas left from a `Mixed` scene would draw in an `Off` one), single-threaded. A scene with a non-finite value or an edge tie is skipped before it is drawn; the test's doc names both exclusions with their table rows and the amendment's date. It runs every seed, then fails naming the lowest failing seed, its darkening, its classes, its pixel count above the bound and its largest difference, and how many seeds failed, and how many were compared. No kept-seed file is made in this slice: no seed showed a defect in task 6 (its candidates are in the excluded classes or within the bound).

- [ ] **Step 5: Run them.** `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal::tests::kinds` and `metal::tests::fuzz`. Expected: all pass. A failure is a defect: report it and stop. Recorded breaks: drop the push block's `atlas_size` (set 1.0): the glyph tests fail; bind the nearest sampler at `LINEAR_SAMPLER` too: `scaled_glyphs_match_the_reference` fails; return `VULKAN_TO_CLIP` from `msl_prelude`: the per-kind and fuzz tests fail; set `MTLMathMode::Fast` in a throwaway run and record whether any test moves.

- [ ] **Step 6: Time it.** Record the fuzz test's time in debug; about 5 s is expected for 2,000 seeds per darkening with the excluded scenes skipped.

- [ ] **Step 7: Verify.** `cargo fmt --check`, the host clippy line, `CARGO_INCREMENTAL=0 cargo test -p framebind-render` (and `--release a_steady_frame_allocates_nothing`), both function-limit lines, the word tests.

- [ ] **Step 8: List the changed and new files for the coordinator.**

### Task 8: The docs, the debug-layer run and the whole verify (size: M)

**Files:**
- Modify: `AGENTS.md`, `docs/decisions.md`, `docs/architecture.md` (§14, §15), `docs/status.md`, `docs/reference/framebind-render.md`, `docs/guides/testing.md`, `docs/README.md`, `docs/specs/2026-11-15-ios-host-design.md` (head of §3), `docs/specs/2026-12-05-metal-backend-slice-1-design.md` (its status line), this plan (status, "Where the work stands", Execution notes)

**Interfaces:**
- Consumes: every name above; the results recorded in tasks 2 to 7.
- Produces: the docs of design §10; the closing runs.

- [ ] **Step 1: Read each shared doc's diff.** `git diff -- AGENTS.md docs/decisions.md docs/architecture.md docs/status.md docs/reference/framebind-render.md docs/guides/testing.md docs/README.md`. Record which hold another session's changes (`AGENTS.md` does today). In those files, edit only by adding: new lines, or words added to a line that holds none of their changes. Never reformat, move or rewrite their lines. A line the design asks to change that holds a foreign change: stop and tell the coordinator.

- [ ] **Step 2: Write the docs.** Check each sentence against the code it describes (guideline 62).
  - `docs/decisions.md`:
    - **D-RENDER-23** (a new heading after D-RENDER-22): the Metal backend's first slice; date, decision, why, rejected, cost, status in the file's form. It holds the choices of design §4.2 (the MSL-only `to_clip`; the scene set later; the mapping over the existing table, the neutral move later; fail loudly with the `FRAMEBIND_METAL_TESTS=skip` opt-out; the shared event; sampler states; no offline compile), §7's five approved changes, MSL 2.4, the staging branch taken, and **the rule 17 exception**: approved by the maintainer on 2026-12-05 for this slice, which has no app, window or screen to compare against SwiftUI; it is proven against the CPU reference only, and the SwiftUI twin and its recorded comparison are owed by the iOS host slice (design §8 item 9).
    - **D-IOS-01:** an appended "Changed 2026-12-05" line: iOS starts now, in parallel with the Android track (the maintainer), so its order "after Android v1" and its cost "Desktop waits" change. Read D-SCOPE-08 for the same order and append a line there if it states it.
    - **D-RENDER-01** and **D-SCOPE-11:** an appended status line each (Metal's first slice is built; the per-target check `scripts/check-target-deps.sh` runs in "Verify a change").
    - **D-RENDER-15:** an appended line: the device bound is not the Metal comparison against the CPU reference; that one is D-RENDER-23's (the amendment of 2026-12-06).
    - In **D-RENDER-23**, also: the Metal bound (no pixel more than `MAX_METAL_CHANNEL_DELTA` = 4 levels from the reference; the two excluded classes with their table rows; task 6's measured spread and why the device bound's pixel count does not fit; the exact guard test; 2,000 seeds per darkening), and the heap test in release only (the maintainer, 2026-12-06: objc2's debug message checks allocate; 39 in debug, 0 in release).
  - `docs/architecture.md`: §14 rows for `WAIT_TIMEOUT_MS` (1 s, `framebind-render/src/metal.rs`, "frame skipped; `FenceTimeout`"; the readback's wait answers `Device(METAL_WAIT_TIMED_OUT)`) and `MAX_TEXTURE_SIDE_PX` (16,384 px, same file, "an atlas resize past it is dropped with `AtlasResizeInvalid`; a surface past it is refused"), and a row whose text says the Metal renderer uses `RING_BYTES`, `FRAMES_IN_FLIGHT` and the staging bounds of `vulkan/` as Vulkan does. Run `scripts/check-doc-facts.sh`; if it refuses a name listed in two rows, the shared names go in the new row's text in plain words, not in its Name cell. §15: rows for the Metal module (`src/metal.rs`, `src/metal/`) and the MSL step (`build.rs`, `shaders/msl.rs`, `shaders/slots.rs`).
  - `docs/reference/framebind-render.md`: a "Metal backend" section after "Vulkan backend": headless and test-only in this slice, the module's parts, the slot table of design §5.3, the MSL step and its gate, the MSL-only `to_clip`, and the errors of design §5.6 with the two named codes.
  - `docs/guides/testing.md`: the Metal device tests on a Mac (they fail with `Unsupported("metal")` without a device) and the `FRAMEBIND_METAL_TESTS=skip` opt-out, that exact value; the Metal bound and its two exclusions; the two measuring tests and how to run them; `a_steady_frame_allocates_nothing` runs in release (`cargo test -p framebind-render --release a_steady_frame_allocates_nothing`).
  - `AGENTS.md`: the repository map's `framebind-render` row gains "and the Metal backend (`objc2-metal`, Apple targets only); MSL from naga at build time"; the `scripts/` row gains `check-target-deps.sh` (and `check-target-deps-test.sh`; its fixtures in `fixtures/check-target-deps/`); a new Commands row "Per-target dependencies" with the two scripts; a new line `7a.` under "Verify a change" step 7: `scripts/check-target-deps-test.sh` and `scripts/check-target-deps.sh` (the maintainer's yes: design §7 item 5); a new line `3a.` under step 3: `CARGO_INCREMENTAL=0 cargo test -p framebind-render --release a_steady_frame_allocates_nothing` on a Mac (the maintainer's decision of 2026-12-06).
  - `docs/status.md`: the slice, its tasks and results, and the open items (the opt-out's second-session answer; design §8's next slices; the error paths no test reaches without a failing command buffer: `METAL_WAIT_TIMED_OUT`, `METAL_COMMAND_FAILED`, the drop's idle-but-uncleared branch; a new texture's clear has no failing test because Metal returned zeros; `mathMode` needs macOS 15 and iOS 18, so the iOS host needs a fallback for iOS 16 and 17).
  - `docs/README.md`: the design's line in the specs list and the plan's row in the plans table.
  - The iOS host design: a dated correction block (2026-12-06) at the head of §3, listing design §10's "Where the iOS host design (2026-11-15) is out of date".
  - The design's status line: built, with the plan's link; this plan's status and "Where the work stands".

- [ ] **Step 3: The debug-layer run** (design §6 item 3). `MTL_DEBUG_LAYER=1 CARGO_INCREMENTAL=0 cargo test -p framebind-render metal 2>&1 | command grep -iE 'MTLDebug|validation|failed assertion'`. Expected: no output, and the run without the filter passes. If the layer aborts in `a_missing_attribute_fails_the_pipeline` or `broken_msl_is_a_render_error`, which ask Metal to refuse on purpose, record the message and rerun with `-- --skip a_missing_attribute_fails_the_pipeline --skip broken_msl_is_a_render_error`; a message from any other test is a defect, reported and not skipped. Record the run in the Execution notes.

- [ ] **Step 4: The second-session run** (design §4.2 choice 4). Ask the coordinator to run `CARGO_INCREMENTAL=0 cargo test -p framebind-render metal` from a second session's shell, with no opt-out set. Record whether that session got the device or needed `FRAMEBIND_METAL_TESTS=skip`.

- [ ] **Step 5: The whole "Verify a change"** (AGENTS.md steps 1 to 9 and 12; step 10 does not apply, no public item changes; step 11 does not apply, no device change). Each passes; report failures exactly as printed.
  1. `CARGO_INCREMENTAL=0 cargo fmt --check` (no line for this slice's files).
  2. The host clippy line.
  3. `CARGO_INCREMENTAL=0 cargo test --workspace`.
  4. The NDK clippy line.
  4a. Both function-limit lines.
  5. `CARGO_INCREMENTAL=0 RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`.
  6. `CARGO_INCREMENTAL=0 cargo deny check`.
  7. `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/measure-test.sh`, `scripts/compare-test.sh`, `scripts/check-size-test.sh`, `scripts/check-size.sh`, `scripts/check-doc-facts-test.sh`, `scripts/check-doc-facts.sh`, `scripts/battery-ab-test.sh`, `scripts/lab-energy-test.sh`, `bun test scripts/`; 7a. `scripts/check-target-deps-test.sh`, `scripts/check-target-deps.sh`.
  8. `(cd android && ./gradlew :host:testDebugUnitTest :plugin-demo:testDebugUnitTest :plugin-live-update:testDebugUnitTest)`.
  9. `scripts/build-android.sh debug`.
  12. Delete the temporary files this slice made (scratch copies and their targets, throwaway tests); `git status` shows only this slice's files, the edits of design §5.9 and the docs above, beside the other session's own changes.

- [ ] **Step 6: Design §6 items 2 to 7.**
  - 2: `CARGO_INCREMENTAL=0 cargo test -p framebind-render` on the Mac: every test of design §5.7 passes, named in the Execution notes with its count.
  - 3: step 3 above.
  - 4: the word tests, hashes unedited (`git diff -- crates/framebind-render/src/shaders/tests.rs` prints nothing).
  - 5: `CARGO_INCREMENTAL=0 cargo tree --target aarch64-linux-android -e all -p framebind-render | command grep -E 'objc2|block2'` and the same for `x86_64-linux-android` print nothing; `scripts/check-target-deps.sh` exits 0.
  - 6: task 2 step 9's `find` over the Android `OUT_DIR` prints no `.metal` file.
  - 7: step 5's item 12.

- [ ] **Step 7: List the changed and new files for the coordinator**, with the foreign changes found in step 1.

## Open points for the coordinator

1. **`RenderPassUse` widens too.** Making `PipelineRef` `pub(crate)` (design §5.9) makes rustc 1.100 report `private_interfaces` for `RenderPassUse`, which `PipelineRef::Line` and `PipelineRef::Opaque` carry; it is `pub(in crate::vulkan)` in `vulkan/pipelines/groups.rs:56` (checked with a scratch crate). Task 4 widens it to `pub(crate)`: one token in a file §5.9 does not list, of the same kind as the approved visibility edits (§7 item 4). `pipelines.rs` itself stays untouched.
2. **The re-exports are gated, and four change in place.** Design §5.9 gives plain `pub(crate) use` lines. On Android nothing reads the Metal-only names through them, and an unused `pub(crate) use` fails `-D warnings` on the NDK clippy line, so they sit in one added block under `#[cfg(target_vendor = "apple")]` (checked in a scratch crate for the host and `aarch64-linux-android`; the same check showed `RenderPassUse` at `pub(crate)` clears `private_interfaces`). `vulkan/mod.rs` already imports `FrameLayout`, `PipelineSet`, `WarningLog` and `Staging` privately, and a second `use` of a name is E0252 (checked), so those four lines change in place. They hold no foreign change today; tasks 4 and 5 stop if one does.
3. **Names the design leaves open, pinned here:** `METAL_ALLOCATION_FAILED = i32::MIN` (design §9 item 2's recommendation; also a refused surface size); `METAL_WAIT_TIMED_OUT = i32::MIN + 1` for the readback's bounded wait, which design §5.6's table does not cover; `Unsupported("metal step")` for a refused draw step and `Unsupported("metal vertex format")` for an unmapped format; `Device(i32::try_from(code).unwrap_or(i32::MAX))` for an `NSError` code.
4. **`mathMode` is the only form.** `objc2-metal` 0.3.2 marks `fastMathEnabled` deprecated and has `setMathMode`; the SDK gives `mathMode` a first OS release that task 3 records. The iOS host step, with D-IOS-02's iOS 16 minimum, needs a fallback below it.
5. **The staging size rule.** In branch A, `ensure_staging`'s two-line size rule (`vulkan/atlas_texture.rs`, not in §5.9) is mirrored in Metal's `ensure_shared`, its doc naming the twin; merging it needs an edit to `atlas_texture.rs`, left to the neutral move (design §8 item 9).
6. **The shared event after a failed command.** No reliable way to make a command buffer fail on purpose is known, so the behaviour may stay unobserved. The plan reads the kept buffer's status after every wait, timed out or not, which reports the error under either behaviour.
7. **Exact tests before the stop.** Design §5.7 lists `a_steady_frame_allocates_nothing`, the upload, glyph-without-atlas and wipe tests among step 2's tests. They assert exact bytes or counts and never the bound, so tasks 4 and 5 hold them before task 6's stop; every test that reads `meets_coordinates_bound` waits for the stop.
8. **Docs that change existing lines.** Design §10 asks for words in the `AGENTS.md` map row and decision status changes. The plan appends dated lines where it can and adds words in place only on lines that hold no other session's change.
9. **The fuzz loop is single-threaded.** `Renderer::draw` takes `&mut self`, so the fuzz test and the measuring test do not use `fuzz::run_seeds`; task 6 measures the time this gives.

## Execution notes

What changed against the plan, and the facts verified on the Mac (Apple M4, 2026-12-06). Each entry is one task; the rulings are the coordinator's, shown to the maintainer.

**Task 1: the crates and the per-target check.** `scripts/check-target-deps.sh` prints fixed words, target names and crate names only, and exits 2 when `cargo tree` fails (a failure beats a finding). Its test is 27 checks on a stub `cargo`; removing `|block2` from the script's pattern fails 4 of them (`block2-on-x86-status`, `block2-on-x86-names-target`, `block2-on-x86-names-crate`, `both-bad-names-both`). `Cargo.lock` gained 39 lines (`objc2` 0.6.5, `objc2-encode` 4.1.0, `objc2-foundation` 0.3.2, `objc2-metal` 0.3.2; `bitflags` was in the lock). The `objc2-metal` feature set is 19 headers and `objc2-foundation` takes `NSError` and `NSString`. Review fix: the `block2` fixture lists `block2` as its only Apple crate.

**Task 2: MSL at build time.** `parse_and_validate(path, source)` takes no `name` (it would be unused), and `compile` calls it too. `msl_slots_match_the_slot_table` also checks the `kind_index` order and that the vertex stage has exactly one buffer. naga 30.0.1 names the entry points `vs_main` and `fs_main`, in that order, for all five shaders; MSL 2.4 is accepted for all five (header `metal2.4`); `to_clip` comes out as `metal::float4(clip_1.x, -(clip_1.y), 0.0, 1.0)`; the vertex stage reads `[[vertex_id]]`, so a draw uses `vertexStart` 0. The NDK build writes no `.metal` file. Breaks: the prelude without the swap (`msl_prelude_changes_only_to_clip` fails), `immediates_buffer: Some(2)` (the slot test fails), the `assert_eq!` in `msl_prelude` removed (`an_edited_to_clip_fails_the_prelude` fails).

**Task 3: the device, the layout mapping, the pipelines.** `mathMode` is `API_AVAILABLE(macos(15.0), ios(18.0))` and `fastMathEnabled` is deprecated from the same releases, so the iOS host needs a fallback for iOS 16 and 17; `MTLLanguageVersion2_4` is macOS 12 and iOS 15. All five libraries compile at 2.4 with `MTLMathMode::Safe`. At pipeline creation Metal refuses a vertex descriptor that lacks an attribute the shader reads, and accepts a wider format than the shader's type (`Float2` for a `float`), so `every_layout_format_has_a_metal_format` asserts `Float4` and `Float` exactly. A broken MSL is `Device(code)`. Departures: `metal_or_skip` skips only on `Unsupported("metal")` with the variable set to `skip` (another error panics even then); added `device_or_skip`, `tests/device.rs`, a 31-attribute check (a 32-entry layout aborts the process in Metal, so the check is needed) and two negative tests. Review fix: `a_write_past_the_end_panics` uses `catch_unwind`, because `#[should_panic]` fails under `skip` with no device. The no-device break (`Gpu::new` returns `Unsupported("metal")`): with `skip` 19 pass, without it 10 fail naming `Unsupported("metal")`.

**Task 4: the frame.** `baseInstance` works with a per-instance `[[stage_in]]` on the M4 (`a_later_batch_draws_its_own_instances` passes with `first` and fails with 0), so the `setVertexBufferOffset` fallback is not written. The SDK headers (`MTLEvent.h`, `MTLCommandBuffer.h`) do not say whether an encoded signal runs after an earlier command in the buffer failed, so the kept buffer's status is read after every wait, timed out or not. `MAX_TEXTURE_SIDE_PX` is 16,384: Apple's Metal Feature Set Tables (PDF dated 2026-10-23), "Maximum 2D texture width and height": Apple2 8,192, Apple3 to Apple9 16,384, Apple10 and Apple11 32,768; iOS 16 runs on Apple4 and later and the M4 is Apple9. A viewport with a negative height is accepted under `MTL_DEBUG_LAYER=1` with no message and flips the image, so the `to_clip` choice stays. Departures: `RenderPassUse` is `pub(crate)` too (open point 1); the re-exports sit in one block under `#[cfg(target_vendor = "apple")]` and four existing `use` lines changed in place (open point 2); `BindLayout` and `Binding` are widened but not re-exported; `METAL_WAIT_TIMED_OUT` (`i32::MIN + 1`) and `METAL_COMMAND_FAILED` (`i32::MIN + 2`) are named beside `METAL_ALLOCATION_FAILED` (open point 3). Ruling: task 3's `a_zero_sized_buffer_is_refused` aborted under the debug layer (`-[MTLDebugDevice newBufferWithLength:options:]: failed assertion 'Cannot create buffer of zero length.'`), so `SharedBuffer::new` refuses size 0 before asking Metal; without the layer Metal returns nil to the same code, so the test guards the abort only under the layer. Breaks: the swap removed (upright test fails), a late slot clearing its uploads, a poison cleared after one frame, `baseInstance` 0, `RingOverflow` never noted, `Renderer::drop` never dropping the buffers.

**Task 5: uploads, atlases, staging, wipes, heap.** Branch A of design §9 item 1: `Staging` is generic over `StagingBuffer` (`vulkan/staging.rs`), `vulkan/staging/tests.rs` is untouched (10 tests pass), and `ensure_shared` in `metal/staging.rs` mirrors `ensure_staging`'s two-line size rule with its twin named (open point 5); `STAGING_SHRINK_AFTER_FRAMES` stays `pub(super)`. `a_steady_frame_allocates_nothing` read 39 in debug and 0 in release: objc2's debug-build message checks allocate on every Metal call with a struct argument (`setClearColor` 4, `setViewport` 5, the blit's `MTLOrigin` and `MTLSize` about 8; plain calls 0). Maintainer's decision (2026-12-06): the test runs in release only, `#[ignore]`d in debug with that reason, and `AGENTS.md` step 3a runs it with `--release`. Ruling: `uploads_reach_the_atlas_in_plan_order` expects no `AtlasRegionBeforeResize` for `[region, Resize(4), ...]`, because Vulkan's draw also calls `queue_uploads` every frame (`vulkan/mod.rs`), which drops the steps before the last resize; `a_region_before_any_resize_warns` covers the warning. Ruling: `Renderer::release` is private and only `Drop` calls it with the real wait result (the plan's `release(waited)` was a safe function that could wipe memory the GPU still reads); a `#[cfg(test)]` seam that consumes the renderer forces the leak path. Review fixes: a resized atlas texture becomes current only after its command buffer is committed (`an_uncommitted_resize_keeps_the_old_texture`); a drop with an idle GPU and a failed atlas clear leaks only the textures; `drop_clears_the_atlases`. A new texture's clear has no failing test (Metal returned zeros on this Mac); the branch for an idle GPU with a failed atlas clear had no test then; the final review's wave covers it through a seam. Breaks: the old texture's clear skipped, no wipe before staging's next write, `release(false)` that wipes, a `Vec` allocation in the encode path (release: `left: 2`).

**Task 6: the measurement and the bound.** The plan asked for a stop; the measurement ran 10,000 seeds per darkening (`Off`, `Mixed`) in release in 23.6 s. Against the device bound (at most 6 differing pixels of 4,096, none above 4 levels) 1,458 of 3,719 plain scenes without darkening failed, nearly all by one level (max delta at most 1 in 3,613). Causes: a translucent clear one level low when the pass holds a draw; blend and sRGB-encode rounding (`MTLMathMode::Precise` moved nothing); a drawn edge within 1/256 px of a pixel centre (all 27 finite quads above 4 levels); non-finite values (the GPU draws fewer pixels). The fuzzer draws every glyph scaled, so no nearest glyph is in the fuzz population. The maintainer's decision: the rule "no pixel above 4 levels, any count at 1 to 4", with the two classes left out, an exact guard test and 2,000 seeds per darkening; the design (constraint 5, §3) and this plan carry the amendment. After the rule and classes: 0 beyond in 5,817 (`Off`) and 5,799 (`Mixed`) of 10,000 scenes, with 4,183 and 4,201 removed by the two classes; a uniform-bias check was exact (256 greys, 4,096 mid-tones, opaque clears). Review fix: the edge-tie check tests the drawn quad (a shadow grown by 3 times its blur), and `edge_ties_follow_the_drawn_edges` holds it. Ruling: `fuzz_spread_by_input_class` asserts nothing, as the measuring tool design §5.7 step 1 requires; no `metal_seeds.txt` is kept, because no seed is out of bound under the rule.

**Task 7: the comparison tests.** `opaque_colours_match_the_reference_exactly` (0 differing pixels in all six cases, about 11 s in debug), eight per-kind tests (largest difference 1, 2 to 363 differing pixels each) and `fuzzed_scenes_stay_within_the_metal_bound` (without darkening: 1,211 compared, 789 left out, 0 failed; `Mixed`: 1,209, 791, 0 failed; 5.7 s in debug). `MAX_METAL_CHANNEL_DELTA` is test code in `src/metal/tests.rs`. Departures: `LevelCounts::above_4` is `above_bound` and reads the constant; one table row ("Non-finite values", not claimed equal) added to `testing/reference.rs`; the shared helpers moved from `fuzz.rs` to `tests.rs`; line scenes use hand-picked coordinates because the edge-tie check does not cover lines (each edge is at least 1/8 px from a centre line). Breaks: the clear's red raised one step (the guard fails in all six cases), `atlas_size` `[1.0, 1.0]` (six tests fail), the nearest sampler bound at the linear slot (`scaled_glyphs`, `color_glyphs`, `clipped_primitives`, `darkened_primitives` and the fuzz test fail), the prelude unchanged (eleven tests fail); `MTLMathMode::Fast` moved no test result, so no test guards the `Safe` setting.

**Task 8: the docs and the closing runs.** Docs: `AGENTS.md` (the map row, rule 9's list, a Commands row, steps 3a and 7a), `docs/decisions.md` (D-RENDER-23; changed lines in D-IOS-01, D-SCOPE-08, D-RENDER-01, D-SCOPE-11 and D-RENDER-15), `docs/architecture.md` (three §14 rows, two §15 rows), `docs/status.md`, `docs/reference/framebind-render.md` ("Metal backend"), `docs/guides/testing.md` (section 16), `docs/README.md`, the iOS host design's correction block at the head of §3, the design's status line and this plan. `scripts/check-doc-facts.sh` accepted the `RING_BYTES` and `FRAMES_IN_FLIGHT` names in a second row (the Metal row, file `vulkan/mod.rs`). The scripts row of the map in `AGENTS.md` holds another session's changes at its end, so the two new script names went in beside `check-doc-facts.sh`, in the middle of the row. The second-session run (design §4.2 choice 4), made by the maintainer on 2026-12-06 in the other Claude session's shell with no opt-out: `cargo test -p framebind-render metal` gave 63 passed, 0 failed, 3 ignored, so that session reaches the device and `FRAMEBIND_METAL_TESTS=skip` was not needed. The debug-layer run, the whole "Verify a change" and design §6 items 2 to 7 were run once on the final code, after the final review's fixes; "Final runs" below holds their results.

**Final whole-slice review and its fix wave (2026-12-06).** The whole-slice code review of tasks 1 to 7 (0 Critical) found three Important and nine Minor items that the coordinator sent to one fix wave; two Minors are closed. Fixed:
- The readback wipe after a read and the replace and shrink branches of `ensure_shared` had no test that could fail: `reading_a_frame_wipes_the_readback_buffer` and the three tests of `metal/tests/staging.rs`. Each seen failing with its wipe, replace or shrink condition removed.
- `setMathMode` was called on every macOS, and the selector exists from macOS 15 and iOS 18, so an older Mac would abort the test binary even with `FRAMEBIND_METAL_TESTS=skip`. `use_strict_math` takes `setMathMode(Safe)` where `objc2::available!` holds and `setFastMathEnabled(false)` otherwise (`#[expect(deprecated)]`). The macro needs no new crate feature (no `Cargo.toml` or lock change). `strict_math_is_set_on_the_compile_options` runs the new branch; the older branch is compiled and has not run, because this Mac's macOS is newer. This closes the iOS host's "needs a fallback" item in code.
- The off-screen target texture was released without a clear (the design's §5.6 list omitted it). The drop now clears it in the command buffer that clears the atlases, and leaks it with the atlases when the clear does not end. `drop_clears_the_target_texture` reads it back through a second renderer; `a_failed_clear_wipes_buffers_and_keeps_textures` forces the unfinished clear through a seam (it first read the texture's retain count, which flaked once in about 20 runs because a Metal thread can hold a reference for a moment; a follow-up replaced it with `leaked_by` in the test-only `metal/leak.rs`, which counts the textures handed to a leak, in the style of `wiped_by`). The design's §5.6 has the amendment line.
- `release` is an `unsafe fn` with a `# Safety` section, called only by `Drop` and the test seams (`drop_after_failed_wait`, `drop_after_failed_clear`).
- `gpu_is_idle` waits on every slot that keeps a command buffer, not only the last (`idle_looks_at_every_kept_slot`, with a late slot made by hand).
- Autorelease pools wrap `Renderer::new`, `draw`, `read_image` and the drop, and `gpu` and `pipelines` are `ManuallyDrop` so their drop runs inside the drop's pool. `OBJC_DEBUG_MISSING_POOLS=YES` lines: 6,631 before, 3,721 after; 3,642 of the rest are the GPU driver's autoreleases from Metal's own completion thread (an lldb backtrace of one), which this code cannot wrap, and 77 are one set per renderer or per process from start-up. The release heap test still reads 0.
- The fuzz test has a floor (`require_compared_floor`: at least half the seeds compared, `a_run_that_compares_few_seeds_fails`); `level_counts` and `metal_excess` refuse images of unequal size (`unequal_images_are_refused_not_compared_in_part`); `atlas::index` is the one index function; the `copy_regions` SAFETY comment names the staged texture; the "E1" and "E2" labels left the helper docs.
- `read_image` returns `Unsupported("metal no unread frame")` (`NO_UNREAD_FRAME`, in the style of `metal step`) when no frame was committed since the last read: a second read, a read before any frame, and a read after a skipped frame (`frames_read`; `reading_twice_is_refused`, `reading_after_a_skipped_frame_is_refused`, `a_skipped_frame_leaves_the_unread_one_readable`).
- Counts after the wave: 77 metal tests pass and 3 are ignored in debug (`cargo test -p framebind-render`: 1,022 in the library); the release heap test passes. `MTL_DEBUG_LAYER=1` prints only the banner "Metal API Validation Enabled" on the grep line of the debug-layer check (`grep -iE 'MTLDebug|validation|failed assertion'`).
Rulings: Minor 13 is closed: `read_image` and `Target::read` return the testing `Image` from non-test code, and only tests reach the module in this slice (`expect(dead_code)` outside tests), so the `Backend` step decides the read path (`docs/status.md`). Minor 14: design §8 item 9's neutral-move list is completed by the coordinator.

**The docs review's fixes (2026-12-06).** Four Important: the reference's drop paragraph had the two leak paths reversed (an idle-wait failure leaks the buffers and the textures; an idle GPU with a failed clear leaks only the textures); D-RENDER-23's poison trigger now includes the slot wait and its `METAL_ALLOCATION_FAILED` list names the command buffer and encoder; D-RENDER-23 says the fuzzed scenes hold lines no edge check guards; `docs/framework.md`, `docs/guides/extending.md` and `docs/flutter-parity.md` carry the dated note on the iOS order (`docs/parity-completion.md` line 582 quotes D-IOS-01 and is left). Minors: the staging row names the shrink delay; the guard test's three cases are named; the measuring tests' times are the recorded runs; "no validation message" plus the banner is the one wording; the README row and this plan state what is true; the `read_image` ruling is in `docs/status.md`; the §15 row says "the device tests need a Metal device"; `AGENTS.md`'s `scripts/` row names `check-target-deps.sh`, `check-target-deps-test.sh` and `fixtures/check-target-deps/` (added beside `check-doc-facts.sh`, away from the other session's words at the row's end); design §8 item 9 says Metal reaches `RenderPassUse` only through `PipelineRef`'s `Line` and `Opaque` variants.

**Final runs (2026-12-06, the final code, `CARGO_INCREMENTAL=0`, from `framebind/`).** All passed on the first attempt; no failure, in this slice's files or another session's.
- Debug layer (design §6 item 3): `MTL_DEBUG_LAYER=1 cargo test -p framebind-render metal` gave `test result: ok. 77 passed; 0 failed; 3 ignored; 0 measured; 946 filtered out`. The filter `MTLDebug|validation|failed assertion` printed one line, the banner `Metal API Validation Enabled`; no validation message, and neither `a_missing_attribute_fails_the_pipeline` nor `broken_msl_is_a_render_error` aborted.
- Step 1 `cargo fmt --check`: no output, exit 0. Step 2 host clippy: `Finished dev profile`, no warning. Step 3 `cargo test --workspace`: every binary `ok`, 3,934 tests passed, 0 failed, 7 ignored, no "never executed" stop. Step 3a `--release a_steady_frame_allocates_nothing`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1024 filtered out`. Step 4 NDK clippy: `Finished dev profile`. Step 4a, host and NDK: `Finished dev profile`, no warning. Step 5 `cargo doc` with `-D warnings`: `Finished dev profile`. Step 6 `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.
- Step 7: `bash -n` and `shellcheck` over `scripts/*.sh`: no output. `measure-test.sh`, `compare-test.sh`, `check-size-test.sh` (`95 checks passed`), `check-size.sh`, `check-doc-facts-test.sh`, `check-doc-facts.sh` (`145 rows, 184 constants agree`), `battery-ab-test.sh`, `lab-energy-test.sh` (`all cases passed`), `bun test scripts/` (`Ran 153 tests across 7 files`): exit 0 each. Step 7a: `check-target-deps-test.sh` `27 checks passed`; `check-target-deps.sh` `target deps: no objc2 or block2 crate for aarch64-linux-android or x86_64-linux-android`.
- Step 8: the three Kotlin test tasks with `--rerun` and `:gallery:testDebugUnitTest --rerun` (the form of the working-tree `AGENTS.md` step 8): `BUILD SUCCESSFUL` each. Step 9 `scripts/build-android.sh debug`: `BUILD SUCCESSFUL in 41s`, the gallery APK written. Step 12: `git status` shows this slice's files and the other session's own changes.
- Design §6 item 2 `cargo test -p framebind-render`: lib `1022 passed; 0 failed; 4 ignored`, then `6 passed`, `22 passed`, `2 passed`, `1 passed`. Item 4: `words_are_unchanged` `2 passed`, and `git diff -- crates/framebind-render/src/shaders/tests.rs` prints nothing. Item 5: `cargo tree --target aarch64-linux-android -e all -p framebind-render` and the same for `x86_64-linux-android` piped to `grep -E 'objc2|block2'` print nothing; `check-target-deps.sh` exits 0. Item 6: the `find` over the Android `OUT_DIR` prints no `.metal` file (it prints `.spv` files). Item 7: item 12 above.
