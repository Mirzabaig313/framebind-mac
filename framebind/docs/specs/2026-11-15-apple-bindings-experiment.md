# Apple bindings experiment: `objc2` crates or own `objc_msgSend` bindings

**Date:** 2026-11-15
**Status:** experiment done; informs open decision 2 of [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md).
**Code:** a throwaway Cargo workspace outside the repository, deleted after the run except for its sources. Nothing in the repository was changed except this file.

## What was tested

Two crates did the same work behind the same small Rust interface (`Gpu::new`, `draw(&[Instance])`, `set_scissor`, `read_pixel`, `device_name`, `max_threads_per_threadgroup`). Only the binding layer differed.

- **A, `objc2` crates:** `objc2 =0.6.5`, `objc2-foundation =0.3.2`, `objc2-metal =0.3.2`, default features off, only the 14 Metal header features and 2 Foundation features that the code uses turned on.
- **B, own bindings:** one internal module (`sys.rs`). `objc_msgSend` declared without a signature and cast per call to the exact C prototype through the `C-unwind` ABI. Selectors and classes cached per call site. An owning `Id<T>` with `Drop` (release), `from_owned` for +1 results, `retain` for +0 results. A compile-time check that the argument count matches the selector's colons. A `SAFETY:` comment on every `unsafe` block (clippy's `undocumented_unsafe_blocks` passes on both crates).

The work, in both:

1. `MTLCreateSystemDefaultDevice`, print the name ("Apple M4") and `maxThreadsPerThreadgroup` (a struct return; `[1024, 1024, 1024]`).
2. A command queue, a 256 × 256 `bgra8Unorm_srgb` texture in shared storage, a render pipeline compiled at run time from MSL source (`newLibraryWithSource:options:error:`), a 4-vertex unit-quad buffer and an instance buffer. The shader draws one instanced unit quad per instance with a pixel rectangle and a colour, as a stand-in for the framework's quad pipeline.
3. One render pass: clear to white, draw 400 instances (a 20 × 20 grid of 10 px squares), commit, wait, read pixels back. Nine probes check exact BGRA values: three gap pixels must be white, six cell centres must be red, green or blue.
4. 1,000 frames reusing all objects, one autorelease pool per frame.
5. A broken shader returns an error carrying the compiler's text: `program_source:1:1: error: expected unqualified-id`. Both variants pass this.

During the run one more call was added to both (`setScissorRect:`), to measure the cost of extending each.

**Machine:** Apple M4, 10 cores, 16 GB, macOS 27.2. Rust 1.99.0 (the project's pinned toolchain). Command Line Tools for the macOS and Mac Catalyst work. Full Xcode (Xcode-beta 27.0, iPhoneOS 27.0 SDK) used per command through `DEVELOPER_DIR` for the iOS build only. The release profile was copied from the workspace `Cargo.toml` (then `mobile/Cargo.toml`, now `framebind/Cargo.toml`): `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, no `panic` setting.

## Results side by side

| Measurement | A: `objc2` | B: own bindings |
| --- | --- | --- |
| Binding layer we own | 0 lines | `sys.rs`: 616 lines, 409 without comments and blank lines |
| Renderer (`gpu.rs`) | 227 lines (192 code) | 187 lines (160 code) |
| `unsafe` blocks we own (binding + renderer) | 8 blocks, 49 lines inside | 48 blocks, 131 lines inside (45 / 112 in `sys.rs`, 3 / 19 in `gpu.rs`) |
| `unsafe fn` we own | 0 | 5 (`from_owned`, `retain`, `error_text`, `set_vertex_buffer`, `draw_primitives_instanced`) |
| Objective-C entry points used | 38 methods and functions, the same set as B | 39 selectors, 4 classes, 1 Metal C function, 7 runtime functions |
| Third-party crates | 4 new: `objc2` (MIT), `objc2-encode` (MIT), `objc2-foundation` (MIT), `objc2-metal` (Zlib OR Apache-2.0 OR MIT); plus `bitflags` 2.13.2 (MIT OR Apache-2.0), already in the project's lock file | 0 |
| Dependency source | 157,316 lines of Rust in those 5 crates (only the enabled features compile); one 39-line build script, no proc macros | 0 |
| Clean build, debug (median of 4) | 2.35 s | 0.56 s |
| Clean build, release (median of 4) | 4.00 s | 2.03 s |
| Rebuild after touching the renderer, debug | 0.36 s | 0.36 s |
| Rebuild after touching the renderer, release | 2.06 s | 1.96 s |
| Clean build with all `objc2` default features on (1 run) | 9.15 s debug, 10.82 s release (pulls in `block2`, `dispatch2`, `libc`, `objc2-core-foundation`) | n/a |
| macOS release binary, file size | 353,696 bytes | 353,248 bytes |
| macOS release binary, sum of sections (no-op baseline: 258,768) | 321,452 bytes (+62,684 over baseline) | 314,363 bytes (+55,595 over baseline) |
| macOS `__text` (baseline 200,856) | 245,576 bytes | 241,872 bytes |
| iOS static library (`aarch64-apple-ios`, release) | 20,953,664 bytes | 18,534,200 bytes |
| iOS static library linked into a C host app (`-dead_strip`, stripped; no-op baseline 49,432) | 360,640 bytes, sections 283,542 | 355,384 bytes, sections 273,880 |
| iOS release binary (links with the iPhoneOS SDK) | 350,280 bytes | 333,464 bytes |
| Frame time, release, 1,000 frames, 3 runs: mean / p50 | 303.5–361.8 µs / 261.8–263.5 µs | 295.0–338.4 µs / 261.8–265.9 µs |
| CPU encode time per frame, release (start of frame to `commit`), mean | 6.8–7.0 µs | 6.8–7.0 µs |
| CPU encode time per frame, debug build, mean | 28.7–28.8 µs | 7.2–7.3 µs |
| Peak resident memory (`/usr/bin/time -l`), 1,000 frames | 15,073,280–15,187,968 bytes | 15,089,664–15,220,736 bytes |
| Peak memory footprint (`/usr/bin/time -l`) | 55,034,456–55,132,760 bytes | 55,050,840–55,181,912 bytes |
| Resident growth over 20,000 frames | 736 KiB | 736 KiB |
| `leaks --atExit`, 1,000 frames | 0 leaks, 0 bytes | 0 leaks, 0 bytes |
| Pixel checks (plain, with scissor, after the loop) | pass | pass |
| Metal API validation (`MTL_DEBUG_LAYER=1`) | no messages | no messages |
| Adding `setScissorRect:` | 0 binding lines; 18 renderer lines | 16 binding lines (a 9-line `#[repr(C)]` struct, a 7-line wrapper); 17 renderer lines |
| Android: `cargo tree --target aarch64-linux-android -e all` | no `objc2`, `block2` or `bitflags` line | nothing to show (no dependencies) |
| Android: `cargo check --target aarch64-linux-android --workspace --lib` | passes | passes |

Notes on the numbers:

- The 736 KiB growth over 20,000 frames is the driver's own timing arrays: two `Vec<Duration>` of 20,000 entries are 640,000 bytes, and their pages are touched as the loop fills them. It is the same in both variants, and `leaks` finds nothing, so neither variant leaks per frame.
- Frame time is almost all waiting for the GPU (`waitUntilCompleted` every frame). The binding layer shows only in the encode time, which is the same in release builds.
- The debug encode time of A is 4 times B's because `objc2` checks every message's type encoding against the runtime in debug builds. That check is what caught a deliberate type mistake (below). Release builds skip it.
- The file sizes of the two macOS binaries differ by 448 bytes because Mach-O segments are rounded up to 16 KiB pages. The section sums give the real difference: A is 7,089 bytes larger as a Rust binary and 9,662 bytes larger in the iOS C-host app (5,256 bytes in file size). Most of the roughly 55 KB that either variant adds over the no-op baseline is the Rust standard library's formatting and error paths, which any real renderer pulls in.
- The static libraries are large because Rust bundles the whole standard library into every `.a`. The A library is 2.4 MB larger because it also bundles the `objc2` crates' objects; the linker drops nearly all of them, as the C-host numbers show.
- `cargo bloat` is not installed, so it was not used.

## Code size and `unsafe`

A's renderer has 8 `unsafe` blocks. Each is there because `objc2-metal` marks the method `unsafe` where the generator cannot prove a precondition: buffer bindings and draws (the GPU must not read out of bounds), `setVertexBytes` (a raw pointer and length), `getBytes` (a raw destination), `objectAtIndexedSubscript` (index in range), `texture2DDescriptor…` (sizes), and two `copy_nonoverlapping` writes into buffer memory. These are real preconditions of the renderer, so B has them too: B's renderer has only 3 `unsafe` blocks because B's wrappers take slices and assert indices and lengths inside `sys.rs`, which moves the `unsafe` into the binding layer.

In B, all 45 `unsafe` blocks in `sys.rs` contain a hand-written C prototype. The compiler checks none of them against the SDK headers. Each one was copied from the header by hand, with the header's declaration in its `SAFETY:` comment.

## What each costs to extend

- **A:** a new Metal method is usually zero binding lines. If it lives in a header not yet enabled, it is one feature name in `Cargo.toml`. Some methods need `unsafe` at the call site.
- **B:** a method costs 5 to 8 lines: a wrapper, the selector string, the argument types, the return type, and an ownership decision. A new struct costs about 9 lines. The `CAMetalLayer` and drawable support for the Catalyst window test below (7 selectors, 2 structs and kinds, 1 framework link) took 67 lines in `sys.rs`, with 6 new `unsafe` blocks.
- **Blocks (completion and presented handlers):** not measured. The iOS host design plans `addCompletedHandler` and `addPresentedHandler` (§3.1). In A that is `block2::RcBlock` plus the `block2` feature. In B it means writing the Apple block ABI by hand: a block literal struct, a descriptor, and copy and dispose helpers that clone and drop the captured Rust state. That is more `unsafe` than any single method. B could avoid blocks with `MTLSharedEvent` and `waitUntilSignaledValue:timeoutMS:` (iOS 15 and later) for the frame fence, but no block-free form of `addPresentedHandler` exists.
- **Scale:** the planned Metal backend (§3.1 of the iOS host design) also needs blit encoders, samplers, private textures, vertex descriptors, events, `CAMetalLayer` and drawables. That is likely 2 to 3 times the 40 entry points used here. Not counted exactly.

## What can go wrong

### B: mistakes the compiler does not catch

Three mistakes were put in on purpose. All three compiled without a warning.

| Mistake | Result |
| --- | --- |
| `MTLScissorRect` fields declared `u32` instead of `NSUInteger` | crash (SIGSEGV, exit 139) on the first frame that sets a scissor, also with `MTL_DEBUG_LAYER=1` |
| `from_owned` instead of `retain` on the autoreleased `commandBuffer` (a missing retain) | crash (SIGSEGV, exit 139) on the first frame |
| `retain` instead of `from_owned` on `newCommandQueue` (an extra retain) | runs and passes every pixel check; only `leaks` found it: 30 leaks, 5,440 bytes, rooted at the command queue |

Other mistakes of the same kind: a wrong return type (a float read from an integer register), a `BOOL` declared as an integer, a struct passed by value with the wrong size (it changes which registers are used), the wrong ownership family on a method whose name does not start with `new`, `alloc` or `copy`, and an Objective-C exception crossing a non-`unwind` ABI (undefined behaviour; B uses `C-unwind` for that reason). A wrong signature can also run correctly by luck and fail on another chip or OS release.

While writing B, no mistake was made that reached run time. It compiled with one warning (an unused constant) and passed every check on the first run. That says little: every signature was checked against the headers by hand, and that care is the cost.

### A: what `objc2` catches and what it risks

- The same type mistake made through a hand-written `objc2::msg_send!` (a `u32` where `newBufferWithLength:options:` takes an `NSUInteger`) panicked in a debug build: `invalid message send to -[AGXG16GDevice newBufferWithLength:options:]: expected argument at index 0 to have type code 'Q', but found 'I'`. The release build ran and returned a buffer, so the check works only in debug builds. Generated methods from `objc2-metal` take typed arguments, so this mistake cannot be made through them.
- Ownership comes from the method family in the headers. `Retained<T>` does retain and release, so the two ownership mistakes above cannot be written.
- **API churn.** `objc2` broke its API in 0.4.0 (2023-06-20), 0.5.0 (2023-12-03) and 0.6.0 (2025-01-22). Since then there have been patch releases only (0.6.1 to 0.6.5). The framework crates broke in 0.2.0 (2024-04-17) and 0.3.0 (2025-01-22). Their changelog also lists breaking items in patch releases: 28 in 0.3.0, 5 in 0.3.1 (for example `MTLResource` became a sub-protocol of `MTLAllocation`, which moved methods behind a new feature) and 3 in the entry after 0.3.1. These are mostly nullability fixes from SDK updates. Exact `=` pins are therefore needed, and every update needs a build of the Apple targets.
- **A late correctness fix.** `objc2` 0.6.5 (2026-10-05) fixed "miscompilation when calling methods that return autoreleased objects" (upstream issue 861). The fix was also released as 0.5.3. A hand-written layer would have had to find such a bug alone.
- **MSRV.** 1.71 for all four crates. The project pins 1.99.0. No conflict.
- **Maintenance.** The repository's last push was 2026-10-17 (updating to Xcode 27.1), with 118 open issues. One main maintainer has 3,237 commits; the next contributor has 1,210 (historic). `objc2-metal` has about 51 million downloads, 22.8 million of them recent. The latest `objc2-metal` release is 0.3.2 (2025-10-04), so Metal APIs added since then are on the main branch but not released.
- **Version split.** `accesskit_ios` (decision 3 of the iOS host design) depends on `objc2 ^0.5.1` and `objc2-foundation ^0.2.0`. If it is adopted together with A, the iOS build carries both `objc2` 0.5 and 0.6. Not measured.

## Platform separation

- **A:** the crates sit under `[target.'cfg(target_vendor = "apple")'.dependencies]`. `cargo tree --target aarch64-linux-android -e all` lists only the workspace's own crates, with no `objc2`, `block2` or `bitflags` line, and `cargo check --target aarch64-linux-android` passes. Cargo's lock file is the same for every target, so it still names the 4 `objc2` crates. A per-target check must use `cargo tree --target …`, not the lock file. `cargo fetch` and `cargo vendor` without `--target` still download the crates.
- **B:** `#[cfg(target_vendor = "apple")]` on `mod sys` and `mod gpu`. There are no dependencies, so nothing reaches any other build.

## Running iOS code on this Mac

### What was run

1. **Real iOS target (`aarch64-apple-ios`).** With the Command Line Tools alone, both static libraries compile, but executables fail to link: `xcrun: error: SDK "iphoneos" cannot be located`. With `DEVELOPER_DIR` pointing at Xcode-beta (iPhoneOS 27.0 SDK), both static libraries and both executables build and link. The static library sizes and the sizes once linked into an app are in the table above. iOS executables cannot run on macOS, so none was run.
2. **Mac Catalyst (`aarch64-apple-ios-macabi`).** The rustc book lists it as Tier 2 without host tools. It needs the macOS SDK with `System/iOSSupport` (any Xcode 11 or later, and the Command Line Tools SDK has it), has a minimum OS of iOS 14.0 on arm64, and can be told apart in code with `cfg(target_env = "macabi")`. The book notes that some UIKit features need the binary to be in an app bundle. The target is one `rustup target add` away. Both variants built with the Command Line Tools alone and also with `DEVELOPER_DIR` set (Mach-O platform 6, Mac Catalyst, minimum OS 14.0, SDK 27.0). Both passed every pixel check. Two runs of 1,000 frames each:

   | | A: `objc2` | B: own bindings |
   | --- | --- | --- |
   | Binary size | 352,800 bytes | 335,888 bytes |
   | Frame time, mean / p50 | 276.1–286.7 µs / 258.8–264.8 µs | 277.4–288.8 µs / 259.1–266.0 µs |
   | Encode time, mean | 6.7–7.0 µs | 6.6–6.8 µs |
   | Peak resident memory | 15,089,664 bytes | 15,024,128–15,040,512 bytes |
   | Peak memory footprint | 54,985,304–55,001,688 bytes | 54,968,920–54,985,328 bytes |

3. **A UIKit window through Catalyst (variant B, which was quicker to extend with `CAMetalLayer` because it needs no new crate features).** A 67-line Swift file (`UIApplicationMain`, a scene delegate, a `UIView` whose `layerClass` is `CAMetalLayer`) is linked with the Rust static library. The Swift code passes the layer pointer to a Rust C function, which configures the layer (device, `bgra8Unorm_srgb`, 256 × 256 drawable) and draws the same 400 quads into `nextDrawable` 3 times (at 0.5 s, 1.0 s and 1.5 s). The app quits by itself at 2 s. `swiftc` built it with the Command Line Tools only after adding the `iOSSupport` search paths (`-Fsystem …/System/iOSSupport/System/Library/Frameworks`, `-I` and `-L …/System/iOSSupport/usr/lib/swift`); without them it fails with `no such module 'UIKit'`. The bundle was ad-hoc signed with `codesign --force --sign -`. It started with no signing or entitlement refusal, both when run directly and through `open`.
   - A 320 × 320 pt window was on screen (found with `CGWindowListCopyWindowInfo`). A capture of only that window (`screencapture -l <window id>`) shows the full 20 × 20 red, green and blue grid drawn by Rust. **The first frame was presented.**
   - All 3 presented handlers fired (attached from Swift through a hook Rust calls just before `presentDrawable:`), but `presentedTime` read 0.0 for every drawable, both from the handler and when polled later. On Catalyst, `presentedTime` cannot tell a presented frame from a dropped one. Whether the same is true on an iPhone: **to verify** on a device.
   - App process: peak resident 82,591,744 bytes, peak footprint 77,611,968 bytes, 3.08 s wall time.

### The three ways, compared

| Way | What it needs on this Mac today | What it can prove | What it cannot prove |
| --- | --- | --- | --- |
| Mac Catalyst | Works now: `rustup target add aarch64-apple-ios-macabi`, the Command Line Tools, `swiftc` with the `iOSSupport` paths, ad-hoc signing. No download. | UIKit scene and view lifecycle, the `CAMetalLayer` setup and present path, the Swift-to-Rust C interface, Metal pipelines and shaders, pixel-exact off-screen tests, leaks | Touch hardware and gestures (the mouse and trackpad stand in), the iPhone GPU (M4 here, not an A-series chip), iPhone memory accounting and jetsam limits, safe areas and the notch, the software keyboard (Catalyst uses the hardware keyboard, and `UITextInput` behaves differently), display rates, app suspension, the iOS sandbox, iOS VoiceOver |
| Real iOS build through PlayCover | `aarch64-apple-ios` builds and links with `DEVELOPER_DIR`; PlayCover 3.1.0 is installed but would need an `.ipa` package and signing | **Not tested.** It would run the real iOS binary on this Mac | Same hardware limits as Catalyst; also unknown how faithfully it reproduces iOS |
| iOS Simulator | Xcode-beta has `iPhoneSimulator.platform`, but no runtime is installed (`simctl list runtimes` is empty). A runtime is a download of several GB (not measured); this disk had 7 to 11 GB free during the experiment | Phone screen sizes and safe areas, the software keyboard, `UITextInput`, the scene lifecycle on iOS, XCUITest and accessibility queries | Real touch hardware, the device GPU and its limits, real memory pressure, device performance |

### Recommendation for the iOS host's day-to-day checks

- Use **Mac Catalyst** as the daily loop for the Metal backend and the Rust side of the host. It runs here with no download and gives pixel-exact checks of real Metal and `CAMetalLayer` code.
- Keep a **compile and link check for `aarch64-apple-ios`** (with Xcode) on every change, so code that only builds on Catalyst cannot hide.
- Use the **Simulator** (once a runtime is installed and there is room on the disk) for UIKit input, keyboard, safe-area and XCUITest work.
- Use a **real iPhone** before each milestone sign-off, for touch, GPU limits, memory, presentation timing and lifecycle.
- Keep any Catalyst-only code behind `cfg(target_env = "macabi")`, so it never ships in the iPhone build.

## What this experiment could not show

- Any run on iPhone hardware: A-series GPU limits and families, tile memory, thermal behaviour, iOS memory accounting and jetsam, app suspension.
- `CADisplayLink`, frame pacing with 2 frames in flight, and `nextDrawable` timeouts under load. The window test drew 3 frames, one at a time.
- Hand-written block support in B, and `block2` in A. Not measured.
- `objc2-quartz-core` (for `CAMetalLayer` in A): crate count, build time and size not measured. The window test used B.
- A full Metal backend (blits, samplers, private textures, vertex descriptors, events). The per-call costs above were measured on 40 calls only.
- The time it took to write each variant was not measured.
- `objc2` 0.5 and 0.6 side by side (if `accesskit_ios` is adopted). Not measured.
- PlayCover: not tested. The Simulator: not available (no runtime).

## Recommendation

**Use A, the `objc2` crates**, pinned exactly (`=`), with default features off and only the needed header features on, declared under `cfg(target_vendor = "apple")`, and with a CI step that runs `cargo tree --target aarch64-linux-android` and fails if an `objc2` crate appears.

Reasons, in the maintainer's order of priority:

- **Memory:** no difference. Peak memory, footprint and per-frame growth are equal, and neither variant leaks.
- **Binary size:** B is smaller, but only by 7 to 10 KB of code in a binary of about 300 KB. Dead-stripping removes the rest of the `objc2` crates.
- **`unsafe` we own:** A has 8 blocks at the call sites. B has 48 blocks plus 616 lines of bindings, and each block holds a hand-copied C prototype that the compiler never checks. The planned backend would multiply that by 2 to 3, plus a hand-written block ABI.
- **Build time:** A adds about 1.8 s to a clean debug build and 2 s to a clean release build. Incremental rebuilds are the same.
- **Cost per new Metal call:** usually 0 lines in A, against 5 to 9 lines and one more unchecked signature in B. B's mistakes compile cleanly and then crash or leak; `objc2` makes the same mistakes impossible through generated methods, and catches them at run time in debug builds through `msg_send!`.
- **Android separation:** both are clean, as shown above.

B would be the better choice if any of these held:

- The Rust side's Apple surface stayed small (about 20 calls, no blocks), for example if Swift owned the drawable and fence handling.
- `objc2` stopped being maintained, or a breaking release had to be taken at a bad time.
- Zero third-party code in the renderer mattered more than owning about 600 to 1,500 lines of `unsafe` bindings.
- Clean-build time on CI were the binding constraint.
