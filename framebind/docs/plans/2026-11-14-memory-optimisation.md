# Memory optimisation: plan and measurements

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

Date: 2026-11-14. Asked for by the maintainer after P1's resource measurements ("it needs a big improvement for memory").

## What was measured

Phone: Xiaomi 2511FPC34I, 1268 × 2756, Android 16. Debug APK (`android-dev` profile), the gallery, home screen. One full-screen RGBA image is 14 MB.

Memory right after launch is higher than a little later: Android holds start-up window buffers until the first interaction. Every number below is "settled" (after opening the List page, flinging it, and returning to the home screen) unless it says "launch".

| Build | Total PSS | Graphics (EGL + GL mtrack) | GPU memory (`dumpsys gpu --gpumem`) |
| --- | --- | --- | --- |
| P1 as committed (4502636d) | 127–136 MB | 35 + 21 = 56 MB | 116.5 MB |
| + minimum swapchain image count | 128 MB | 30 + 21 = 51 MB | 102.6 MB |
| + draw into the window's own surface | 118 MB | 23 + 21 = 44 MB | 88.7 MB |
| + hardware acceleration off for the activity | 108.5 MB | 23 + 14 = 37 MB | 82.4 MB |

In the background the committed build is at 78 MB PSS, 6.5 MB graphics and 6.6 MB GPU memory: almost all the graphics memory is tied to having a surface.

Frame times did not change in any step: `frames=120`, `ui_avg_us` 590–720, `ui_p99_us` 1300–1900 on the List page fling.

## Native apps on the same phone, for a target

The maintainer's goal (2026-11-14): memory close to a native app's. Measured the same way, in the foreground, a few seconds after launch:

| App | Total PSS | Graphics | GPU memory | Native heap |
| --- | --- | --- | --- | --- |
| Xiaomi Calculator (native views) | 130 MB | 76 MB | 120 MB | 17 MB |
| Clock (native views) | 152 MB | 56 MB | 57 MB | 37 MB |
| Our gallery, P1 as committed | 127–136 MB | 56 MB | 116.5 MB | 11–22 MB |
| Our gallery, with the three experiments | 108.5 MB | 37 MB | 82 MB | 15 MB |

In the background: Calculator 89 MB, our gallery 78 MB (before the experiments). These are Xiaomi's own apps, which are heavier than a minimal native app; a minimal one would be lower, so the target stays "as low as is safe", not "equal to Calculator".

### A minimal native Kotlin app as the reference

Built for this comparison (not in the repo): one Kotlin `Activity` with a platform `ListView` of 10,000 two-line rows, no libraries, debug build. Same phone, same fling pattern.

| State | Native Kotlin list | Our gallery, P1 as committed | Our gallery, three experiments |
| --- | --- | --- | --- |
| Just launched: total PSS | 114 MB | (not taken) | 135 MB |
| Settled: total PSS | 111 MB | 127–136 MB | 108.5 MB |
| Settled: graphics | 50 MB | 56 MB | 37 MB |
| Settled: GPU memory | 95 MB | 116.5 MB | 82 MB |
| Settled: native heap | 12 MB | 11–22 MB | 15 MB |
| Settled: Java heap | 14 MB | 4–9 MB | (similar) |
| Flinging the list: CPU | 69% of one core | 61% | (similar) |
| Background: total PSS | 68 MB | 78 MB | (to measure) |

So on this screen a plain Kotlin list app is at about 111 MB in the foreground, and the three experiments already put the gallery slightly below it. The gallery is still about 10 MB above it in the background, and higher just after launch.

### App size and battery, same comparison

| | Native Kotlin list | Our gallery |
| --- | --- | --- |
| Release APK, one phone (arm64) | 21 KB (R8, no libraries) | about 3.9 MB (3.85 MB Rust library + 0.02 MB Kotlin; release build of 2026-11-12, before P1) |
| Debug APK as installed | 2.4 MB | 15.8 MB (two ABIs at 5.6 and 6.3 MB, plus 2.4 MB of unshrunk Kotlin) |
| Battery, app's CPU, 1 min flinging + 1 min idle | 1.16 mAh | 0.82 mAh (first run 0.94) |
| Battery, screen, same two minutes | 8.35 mAh | 8.35 mAh |

The size is the framework's fixed cost (text shaping, the renderer, accessibility); the parent spec's budget is at most 5 MB per phone. The release size must be re-measured after P1 and this plan. Battery figures are Android's `batterystats` estimates with USB treated as unplugged.

## Where the memory goes

1. **Full-screen images.** The swapchain asked for one image more than the driver's minimum (4 instead of 3). The activity's normal window also had its own layer and buffers behind our `SurfaceView`, although nothing draws into it after the first frame.
2. **Android's own renderer (HWUI).** It is started for the activity's window and keeps a GPU context, threads and caches, while rendering zero frames.
3. **Fonts are read whole into the heap** (`std::fs::read`): Roboto 2.4 MB always; the emoji font 2.8 MB and the CJK font 32 MB as soon as one such character is drawn.
4. **Still unexplained:** about 40 MB of GPU memory beyond the three swapchain images (42 MB). The renderer's own resources are about 10 MB (two atlases at 1024², a 4 MiB instance ring). The rest is likely the Mali driver's per-device pools; it needs a build that logs each allocation.

## Tasks

Each task is measured on the phone before and after, in the "launch" and "settled" states, with frame times re-checked.

### Task A: graphics memory (host and renderer)
1. Swapchain: ask for the driver's minimum image count (at least 2), not minimum + 1.
2. Draw into the activity window's own surface (`Window.takeSurface`) instead of a `SurfaceView`. The content view becomes a plain `View` that keeps focus, the `InputConnection`, the accessibility node provider and insets.
3. No hardware acceleration for the host's activity, so HWUI keeps no GPU context.

Must keep: `FLAG_SECURE` (screenshots black), the keyboard and IME composition, accessibility (the node tree and actions), insets and the IME inset, predictive back, lifecycle (surface destroyed and recreated across background and foreground), the failure path that shows `app_failed`, and the plugin bridge's no-surface delivery.

### Task B: fonts without copying
Map font files read-only instead of reading them, with our own small mapping code (maintainer's decision: no new dependency). The mapping lives in `platform-android`; `ui-text` stays `#![forbid(unsafe_code)]` and takes shared bytes.

### Task C: the unexplained GPU memory
Log every Vulkan allocation the renderer makes (size, kind) in a diagnostic build, compare with `dumpsys gpu`, then decide. Possible outcomes: smaller atlases to start with, a smaller instance ring, or nothing (driver overhead).

### Task D: give memory back in the background
On `onTrimMemory` / background: drop paragraph and shape caches, shrink the glyph atlas, release font mappings that are not in use. Measured against the 78 MB background figure and the swapped pages seen in the foreground.

## Execution notes

(Filled in during execution.)

### Task A: graphics memory (2026-11-14)

Done: the three experiments, finished, then a review round (fix round 1). Built and checked on the host only (the phone is the controller's).

- **Swapchain** (`ui-render/src/vulkan/select.rs`): `choose_image_count` asks for the surface's minimum (at least two, within the maximum). Its comment says why that is enough: the minimum counts the compositor's buffers, and the frame loop holds at most one acquired image (each draw acquires, submits and presents before the next acquire). A slower acquire still ends as before: after `WAIT_TIMEOUT_NS` (1 s) the frame is skipped with `AcquireTimeout`, keeps its uploads and is redrawn (`flow.rs`, tests `acquire_timeout_skips_the_frame_and_keeps_its_uploads`, `a_skipped_frame_is_stale_until_drawn`); the render thread blocks, never the UI thread.
- **The window's own surface** (`HostActivity`, `UiView`): `Window.takeSurface(this)` in `onCreate`, only once the native host exists, so the earlier failure messages still draw. `UiSurfaceView` is now `UiView`, a plain `View` that never draws (`setWillNotDraw`) and keeps the focus, the input connection, the accessibility provider and the insets. The host asks for no title and lays out edge to edge on every version (`setDecorFitsSystemWindows(false)`, which Android 15+ already does), so the view, touches, accessibility bounds and the surface share one origin and the IME inset reaches the listener on API 30–34 too.
- **Bars**: the page shows under both system bars on every version. Below Android 15 the opaque bar colours were drawn by the window's views, which no longer draw; the page keeps its content inside the safe area. The bar icons follow the page's background (`nativePageDark`, from the last frame's clear colour, so the app's own theme choice counts), not the system theme.
- **A surface replaced while valid**: the window then reports `surfaceChanged` only, with the same `Surface` over a new native window. `nativeSurfaceChanged` now takes the `Surface`; `platform-android/src/surface.rs` (`SurfaceSlot`) compares the native windows: the same one resizes, another one is drawn into as a new surface (old backend dropped on its render thread, then the old window released, then a backend for the new one). A change with no surface yet starts drawing too.
- **Redraw before show**: `surfaceRedrawNeededAsync` hands a frame to the render thread at once (without draining the keyboard and clipboard requests inside the window's draw) and reports the window drawn once that frame, or a newer one, is presented: the render thread numbers the packets it takes and records the newest one presented (`FrameProgress`, read by `nativeSubmittedFrames` and `nativePresentedFrames`, which never block), and Kotlin checks at each vsync. At most 500 ms, then the report runs anyway; at once when the renderer stopped. So the window is not revealed over a surface without its frame, unless that frame takes longer than 500 ms. The count goes on across surfaces; a skipped or failed frame does not count.
- **Graphics failure**: with the surface taken, a view is never drawn, so the `vulkan_unsupported` path recreates the activity; the new instance sees the saved flag, does not take the surface, and shows the message (software-drawn, padded off the bars).
- **No hardware acceleration**: kept on the gallery's activity with a comment. It is what stops `ActivityThread` calling `HardwareRenderer.preload()` for the activity; a taken surface alone already keeps HWUI off the window itself. Documented in `HostActivity`'s KDoc and the README. A debuggable build fails at start (`IllegalStateException`, nothing logged) when the activity is hardware accelerated or misses `orientation|screenSize|smallestScreenSize|screenLayout` in `configChanges`.

To measure on the phone (debug APK, gallery):

1. Memory in the "launch" and "settled" states (total PSS, EGL + GL mtrack, `dumpsys gpu --gpumem`), against the last row of the table (108.5 MB, 37 MB, 82.4 MB), and in the background (78 MB, 6.5 MB, 6.6 MB).
2. Frame times on the List fling (`frames=120`, `ui_avg_us`, `ui_p99_us`) unchanged; logcat free of `AcquireTimeout` and `FenceTimeout`.
3. The device checks listed under "Extra device checks" below.

### Task B: fonts without copying (2026-11-14)

Done, measured on the host only (the phone is the controller's).

- `ui-text` (still `#![forbid(unsafe_code)]`) holds font bytes as `FontData`: an `Arc` of any `AsRef<[u8]> + Send + Sync` owner, cheap to clone, `Debug` prints the length only. `Font::from_data(FontData, index)` is new; `Font::from_bytes` and `Font::load_file` keep reading owned bytes. Faces of one `.ttc` share one `FontData`. `FontCollection::from_fonts_xml` takes a loader returning `Option<D>` with `D: Into<FontData>`, so loaders returning `Vec<u8>` still work. The hostile-font pre-pass (`counts_fit`, `variation_stores_fit`) runs on every `FontData` before any parser.
- `platform-android/src/mapped_file.rs` and `mapped_file/mmap.rs` (new): `MappedFile`, a read-only private `mmap` of a regular file, unmapped on drop, with our own `mmap`/`munmap` declarations (no `libc` dependency; a compile-time check refuses 32-bit targets; one `cfg_select!` names the targets, elsewhere every font is read). `MappedFile::open` is the only way in: it resolves the path once and maps only a file under `/system`, `/system_ext`, `/product` or `/vendor`. A file truncated while mapped would raise `SIGBUS`; those partitions are read-only on a stock device. The gate is a path check, not a mount check: a rooted or remounted userdebug device could still truncate a mapped font.
- `FontData` records its owner's slice (address and length) when wrapped and `as_bytes` asserts it is unchanged (release builds too), so an owner that changed its bytes could not get them past the hostile-font pre-pass.
- `system_fonts.rs`: every font file from `fonts.xml` (on the worker thread too) and the font Kotlin names (`nativeCreate`, through `load_font_file`) is mapped when it is on a system partition, and read as before otherwise or when mapping fails. The 64 MiB cap applies to both.

To measure on the phone (debug APK, gallery), against the "settled" figures above:

1. Home screen, launch and settled: native heap (`dumpsys meminfo`: Native Heap) and total PSS. Expected: native heap about 2.4 MB lower (Roboto no longer copied); the mapped Roboto pages that were read show as file-backed (`.ttf mmap` / Other mmap), shared and reclaimable.
2. After opening the Text page (Japanese and emoji): native heap and PSS. Expected: no 32 MB CJK or 2.8 MB emoji copy on the heap; only the pages read show in `.ttf mmap` / `.ttc mmap` PSS.
3. `logcat`: `fonts=system`, the Text page draws Japanese and color emoji as before, and no crash on start or on the Text page.
4. Frame times on the List fling unchanged.

### Retest with Tasks A and B finished (2026-11-14 01:17–01:25)

Same phone. Our gallery is the debug APK (`android-dev` profile) of the working tree; the native Kotlin list is a debug build; the Flutter list (Flutter 3.47.1, `ListView.builder`, 10,000 two-line rows) is a release build, its lightest mode. Same swipes for all three.

| | Native Kotlin | Our gallery, P1 as committed | Our gallery, now | Flutter (release) |
| --- | --- | --- | --- | --- |
| Just launched: total PSS | 114 MB | (not taken) | 131 MB | 183 MB |
| Settled: total PSS | 111 MB | 127–136 MB | 102 MB | 174 MB |
| Settled: graphics | 50 MB | 56 MB | 37.5 MB | 77 MB |
| Settled: GPU memory | 95 MB | 116.5 MB | 82 MB | 132 MB |
| Settled: native heap | 12 MB | 11–22 MB | 14 MB | 29 MB |
| Background: total PSS | 68 MB | 78 MB | 69 MB | 112 MB |
| Flinging the list: CPU | 69% of one core | 61% | 58% | 81% |
| Idle CPU | — | 0 | 0 | about 2% (16 ticks in 8 s, measured while dumps ran) |
| Battery, app CPU, 1 min fling + 1 min idle | 1.16 mAh | 0.94 mAh | 0.85 mAh | 0.96 mAh |
| Release size for one phone (arm64) | 21 KB | about 3.9 MB | about 4.2 MB (4.14 MB library + 0.06 MB Kotlin) | 14.8 MB |

- Fonts: on the Text page (Japanese text and colour emoji drawn) the native heap is 16.9 MB and the fonts show as 4.5 MB of shared, clean `.ttf mmap`; before, the 32 MB CJK collection and the 2.8 MB emoji font were copied into the heap.
- Frame times: `frames=120`; a one-way deep fling gives `ui_avg_us` 948, `ui_p99_us` 2551 (the same pattern gave 950–986 and 1963–2545 on P1).
- Checks on the final build: one secure layer and no child surface layer; the keyboard opens and typed text arrives; the Plugins page works (device info, the failure, ticks); screenshots are black; back works; background and return works; no crash or error line in the log.
- Not yet run on a device: the reviewer's extra checks for Task A (quick stop and restart ten times, split screen and floating window, "Don't keep activities", rotation with the keyboard up, 3-button navigation, cold start after reinstall, API 30 and 34 emulators, the forced graphics-failure path).
- Still open: memory just after launch (131 MB against native's 114 MB), the 40 MB of GPU memory beyond the three swapchain images (Task C), and trimming in the background (Task D).

### Extra device checks for Task A (2026-11-14 01:26–01:33, same phone, Android 16)

After each step the List page was flung and a `frames=` line required, as proof that frames are still drawn and presented.

| Check | Result |
| --- | --- |
| Home and back as fast as adb allows, ten times | Drawing: `frames=120`, `ui_avg_us` 588; no error lines |
| Home, wait for the launcher, return, five times | Drawing: `frames=120`, `ui_avg_us` 781 |
| Switch to another app and back, three times | Drawing: `frames=120`, `ui_avg_us` 985 |
| Rotate to landscape and back | Drawing in landscape (2756 × 1268, content inset beside the cutout): `frames=120`, `ui_avg_us` 502; drawing again in portrait |
| Rotate with the keyboard open | The keyboard stays open; text typed in landscape and after rotating back both arrive |
| Dark mode and font size toggled while open | Same process, no recreate; the layout follows the font size; drawing afterwards |
| Cold start with cleared app data | Starts in 560 ms, clean log, drawing |
| Back out of the app (activity destroyed), relaunch | Warm start in 176 ms, drawing |
| Layers | One secure layer, no child surface layer |

Not run: "Don't keep activities" (the setting was switched on, but the activity came back in its previous state, so it was not actually destroyed on this phone: inconclusive); power off and on (it would lock the phone); split screen and floating window; 3-button navigation; API 30 and 34 emulators; the forced graphics-failure path. These stay open for a hands-on session or an emulator.

### The open items, investigated (2026-11-14 01:40–01:55)

**1. Memory just after launch (131 MB against native's 114 MB): an accounting effect, not extra memory.** GPU memory is constant from the first second (80.7 MB at 1 s, 6 s, 12 s and after touching). What changes is `EGL mtrack`: 61 MB at launch, 52 MB after one tap, 23 MB once every swapchain image has been presented. Android splits a graphics buffer's cost between the processes that hold it, and the compositor only takes its share of an image after that image has been shown once. The native app shows the same effect (54 MB at launch, 23 MB settled). Nothing to fix.

**2. The "unexplained" GPU memory: it is two more screen images than assumed.** A diagnostic build logged the swapchain: the driver's minimum image count on this phone is 5 (maximum 64), and it creates 5 images. That is 70 MB of the 81 MB; the renderer's own resources are the other 10 MB. The compositor reports `mMaxAcquiredBufferCount=3` for our layer (a 120 Hz display), which is where the minimum of 5 comes from. Vulkan does not allow asking for fewer than the driver's minimum, so this cannot be lowered through the swapchain. Before Task A the phone was creating 6.

The only way to hold fewer is to stop using a Vulkan swapchain: allocate our own hardware buffers (`AHardwareBuffer`), draw into them with Vulkan, and hand them to the compositor ourselves (`ASurfaceControl` / `ASurfaceTransaction`, Android 10+). Then the app decides how many exist: 3 would do (one on screen, one queued, one being drawn), saving two images, 28 MB of GPU memory and about 14 MB of the app's PSS. It is a new presentation path in the renderer and the host: its own spec, with frame pacing, resize, the secure flag and the fallback to the swapchain all to be designed. Not started.

**3. Trimming in the background: already at parity; no change made.** The host already drops its text caches on `onTrimMemory` under pressure (`RUNNING_LOW`, `RUNNING_CRITICAL`, and `BACKGROUND` and beyond) and deliberately keeps them on `UI_HIDDEN`, so returning to the app does not lay every text out again. In the background the gallery is at 69 MB against the native app's 68 MB, with 0 MB of graphics. Dropping more on `UI_HIDDEN` would save a few MB and cost a slower return.

### gpui-mobile, same test (2026-11-14 01:50–01:57)

The maintainer asked to compare with https://github.com/itsbalamurali/gpui-mobile (a mobile platform layer for Zed's GPUI; wgpu on Vulkan, cosmic-text; last commit 2026-10-23). A minimal app was built outside the repo: `uniform_list` with the same 10,000 two-line rows, no optional packages, no permissions, release build with the project's own size-optimised profile. Same phone and swipes.

| | Native Kotlin | Our gallery | Flutter (release) | gpui-mobile (release) |
| --- | --- | --- | --- | --- |
| Just launched: total PSS | 114 MB | 131 MB | 183 MB | 213 MB |
| Settled: total PSS | 111 MB | 102 MB | 174 MB | 239 MB |
| Settled: graphics | 50 MB | 37.5 MB | 77 MB | 132 MB |
| Settled: GPU memory | 95 MB | 82 MB | 132 MB | 183 MB |
| Settled: native heap | 12 MB | 14 MB | 29 MB | 75 MB |
| Background: total PSS | 68 MB | 69 MB | 112 MB | 195 MB (graphics 87 MB kept) |
| Flinging the list: CPU | 69% of one core | 58% | 81% | 60% |
| Battery, app CPU, 1 min fling + 1 min idle | 1.16 mAh | 0.85 mAh | 0.96 mAh | 0.97 mAh |
| Release size for one phone (arm64) | 21 KB | about 4.2 MB | 14.8 MB | 6.5 MB |

Notes: its fling physics is GPUI's own, so the same swipes may scroll a different distance; it has no accessibility tree (its TODO lists it), so the list could only be checked by screenshot (rows scrolled and drew correctly); it starts in 0.28 s.

### The own-buffers experiment (2026-11-14, a spike that was tried and dropped)

Tried: no Vulkan swapchain on the window; three `AHardwareBuffer`s imported into Vulkan and presented through a child `ASurfaceControl` with `ASurfaceTransaction` (paced on the commit callback, a sync-fd acquire fence). The spike's code was deleted on the maintainer's decision (2026-11-14); this section is the record. The numbers that matter:

| | Default path (5 swapchain images) | Own buffers (3) |
| --- | --- | --- |
| GPU memory | 81–82 MB | 53–55 MB |
| Total PSS, settled | about 101.5 MB | about 96.5 MB |
| Deep one-way fling: `ui_avg_us` / `ui_p99_us` | 839 / 2290 | 1144–1248 / 2739–3427 |
| Same: `render_avg_us` / `render_p99_us` | 300 / 529 | 476–519 / 678–983 |
| CPU while flinging | 58% of one core | 65% |
| Leave and return | keeps its page | the activity is recreated: the app is back on its first screen, and PSS was 131–151 MB afterwards |

- The picture is pixel-identical, screenshots stay black, and it runs at 120 frames per second; two buffers instead of three halves the frame rate.
- Touch needed a fix: with nothing drawn into the window's own surface its input frame is empty, so no touch arrives. A 1×1 buffer does not help (the input frame comes from the buffer's own size), so the window gets one full-size RGB 565 placeholder buffer, 7 MB. That is why the settled saving in PSS is only about 5 MB although GPU memory falls by 28 MB.
- Found with real input (controller, after the fix): taps and scrolling work; UI-thread time per frame is about 40% higher and render-thread time about 60% higher than the default path on the same test; and leaving and returning recreates the activity and loses the app's state, with memory higher afterwards.
- Not handled in the spike: a fallback to the swapchain, sizes that arrive late after a rotation, pacing below Android 12.

Conclusion: not worth turning into a feature as it stands. The real saving is about 5 MB of PSS for more CPU per frame, a state-losing bug to fix, and a second presentation path to maintain. The default path stays.
