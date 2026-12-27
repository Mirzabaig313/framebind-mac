# iOS host for the UI framework (design)

**Date:** 2026-11-15
**Status:** design, not approved, not built.
**Note (2026-12-08, §4.2):** `FrameDriver` as built does not pause the link in `scheduleFrame(false)` as the table's `requestDeadlineFrame` row reads. A touch or a cancel returns only whether the app wants a frame, while a frame's own answer also covers fonts still owed, a colour change and plugin work, and `next_deadline_ns` does not read the host's `frame_due`; so a call that wants nothing leaves a running link running, as Android's `requestDeadlineFrame` returns early while a vsync callback is coming (`HostActivity.kt`), and only the frame's own answer pauses the link. `sceneDidEnterBackground` pauses it explicitly.
**Surfaces:** new `crates/framebind-ios`, `crates/framebind-gallery-ios`, `ios/`, `plugins/demo/ios`; additive changes in `framebind-core`, `framebind-text`, `framebind-render`, `framebind-widgets`; a pure move out of `crates/framebind-android` (Android behaviour unchanged).
**Read first:** [`../host-contract.md`](../host-contract.md) (what every host does; this spec says how iOS does it), [`../architecture.md`](../architecture.md), [`2026-11-09-rust-native-clients-design.md`](2026-11-09-rust-native-clients-design.md) (the overall design), [`2026-11-13-components-plugins-design.md`](2026-11-13-components-plugins-design.md) and [`-future.md`](2026-11-13-components-plugins-future.md) (plugins; roadmap items 8 and 11).

Paths are relative to `framebind/`. "Contract §n" means section n of `host-contract.md`. A statement marked **(to verify)** could not be confirmed from documentation and must be checked on a device (or through Mac Catalyst, where Catalyst can show it, §14) before code relies on it. The pages used are listed at the end.

## Open decisions for the maintainer

Each needs a yes or no before its milestone (§16). The recommendation comes first.

**Status on 2026-11-15 (the maintainer's answers).** The text of each item below is kept as it was proposed.

| # | Item | Status |
| --- | --- | --- |
| 1 | Shared host crate (`framebind-host`) as milestone I0 | Decided: yes |
| 2 | How Rust calls Apple's APIs (`objc2` crates or own bindings) | Decided: the `objc2` crates, pinned exactly, Apple targets only, after the side-by-side experiment ([`2026-11-15-apple-bindings-experiment.md`](2026-11-15-apple-bindings-experiment.md)) |
| 3 | VoiceOver adapter (`accesskit_ios` spike or an own adapter) | Decided: `accesskit_ios` `=0.2.2` with a small fix in our glue, after the side-by-side experiment ([`2026-11-15-voiceover-adapter-experiment.md`](2026-11-15-voiceover-adapter-experiment.md)); §9 |
| 4 | XcodeGen for the Xcode project | Decided: yes |
| 5 | Scroll physics per platform | Decided: yes |
| 6 | Accept the "Allow Paste" prompt for now | Decided: yes |
| 7 | Additive `framebind-core` APIs for both hosts | Decided: yes |
| 8 | One phone session for Android reference frames | Decided: yes, when the phone is free |

A rule decided the same day binds item 2 whichever way it goes: **each platform's dependencies never reach another platform's build.** Apple-only crates are declared for Apple targets only; `ash` (Vulkan) leaves the iOS build when the Metal backend lands (§15). It stays in macOS builds of the workspace for now, because the Vulkan frame logic's tests run on the development Mac; when the macOS app is built, its build must exclude `ash` the same way, and how is designed with the macOS host. A check lists the dependency tree per target and fails if a foreign crate appears.

1. **Move the platform-neutral host code into a shared crate first** (working name `framebind-host`), as milestone I0. It is a pure move out of `crates/framebind-android` (render thread, frame statistics, the plugin queue, surface slot, `AppConfig`, most of `Host`); Android behaviour, tests and logs stay the same. **Recommended: yes.** The alternative, copying about 1,500 lines into `framebind-ios`, doubles every later fix. (§15.1)
2. **New Rust dependencies, Apple targets only:** `objc2` 0.6.x, `objc2-foundation`, `objc2-metal` 0.3.x, `objc2-quartz-core` 0.3.x and `block2` (Metal completion handlers), pinned exactly, licences MIT or `Zlib OR Apache-2.0 OR MIT`. **Recommended: yes.** The alternative is our own `objc_msgSend` declarations, as was done for `mmap`; Metal needs several dozen methods and block callbacks, so that would be a large `unsafe` surface for no saving. (§3.1)
3. **VoiceOver adapter: try `accesskit_ios` 0.2.2 first.** It exists (released 2026-10-25), depends on `accesskit ^0.25.2` (our pin) and follows the same low-level shape as the Android adapter. It uses `objc2` 0.5 (`objc2 ^0.5.1`, `objc2-foundation ^0.2.0`), so choosing the `objc2` crates in decision 2 (0.6) would put two `objc2` versions in the iOS build (not measured). **Recommended: a time-boxed spike in milestone I9; adopt it if it covers roles, actions, value, focus and announcements and adds less than about 0.3 MB to the arm64 binary; otherwise build the small Swift adapter of §9.3.** (§9)
4. **Generate the Xcode project with XcodeGen** (a pinned development tool, never shipped) from a reviewed `project.yml`, and do not check in the generated `.xcodeproj`. **Recommended: yes.** A hand-maintained `project.pbxproj` is hard to review and hard for an agent to edit safely. (§2.3)
5. **Scroll physics per platform.** `framebind-widgets/src/scroll.rs` copies Android's `OverScroller` fling. **Recommended: let the host choose the fling curve through a new `Env` value; the iOS host picks UIKit's deceleration (velocity × 0.998 per ms); Android keeps its curve unchanged.** (§5.6)
6. **Paste on iOS 16 and later.** The framework draws its own Cut/Copy/Paste menu, so a paste reads the pasteboard from code, and iOS then shows its "Allow Paste" prompt. **Recommended: accept the prompt in this host; write a follow-up spec for the system edit menu (`UIEditMenuInteraction`), which does not prompt.** (§6.7)
7. **Additive `framebind-core` APIs, used by both hosts:** a text-range query and caret/rectangle/point queries for the focused field (iOS needs them; Android can use them for its cursor-anchor info later); `Env::reduce_motion` (iOS Reduce Motion, Android's animator scale of 0, already a backlog item); a content-rate hint (roadmap item 11). **Recommended: yes, each additive and tested on both hosts.** (§15.2)
8. **Golden images from the Android test phone.** The Metal output is compared with Vulkan's. That needs one `adb` session to capture reference frames of a fixed test scene. **Recommended: yes, once, when the phone is free.** (§14.3)

Prerequisites: nothing for the maintainer to install. Xcode is installed: full Xcode 27.0 as `Xcode-beta.app`, used per command through `DEVELOPER_DIR` without changing system settings, with the iPhoneOS 27.0 SDK. No Simulator runtime is to be installed (decided 2026-11-15; §1.2, §14). Mac Catalyst needs only the Command Line Tools. Whether Xcode's Metal toolchain component (needed for `metallib` builds, §3.2) is present was not checked; milestone I0 checks it.

## 1. Goal, scope and non-goals

### 1.1 Goal

Run any app built on the framework (first the widget gallery, `framebind-gallery`) on iPhone, through a generic iOS host that meets every duty of the host contract, with the same rendering, behaviour, security rules and performance targets as Android. The Metal backend written here is reused for macOS later.

### 1.2 Decisions already made (not reopened)

| Date | Decision |
| --- | --- |
| 2026-11-09 | Own renderer backends, no `wgpu`. Metal on Apple platforms; no MoltenVK, no OpenGL on Apple. |
| 2026-11-09 | Shaders written once in WGSL, compiled at build time by naga; no shader compiler ships in the app. |
| 2026-11-09 | Reuse rustybuzz and swash for text, AccessKit's tree model for accessibility. |
| 2026-11-11 | Platforms: Android, iOS, Windows, macOS, Linux. Web is not a target. OpenGL fallback later for Android, Windows, Linux only. |
| 2026-11-11 | The framework is open-sourced later under its own name; placeholder `ui` (the name became Framebind on 2026-11-16, D-OSS-11). No `memento` in framework crate, module, type, bundle or log names. Framework crates never depend on `memento-core`. |
| standing | The thin native shell: Kotlin on Android, Swift on iOS. |
| 2026-11-13 | Plugins have a Rust half and a native half (roadmap item 8: the Swift half comes with the iOS host). |
| 2026-11-15 | iOS is the next platform after Android v1, before desktop. The Metal backend written for iOS is reused for macOS. (The order of 2026-11-09 had iOS last.) |
| 2026-11-15 | Minimum iOS 16. |
| 2026-11-15 | *Superseded the same day (see the next row).* Verification is the iOS Simulator on the maintainer's Mac. There is no iPhone and no paid developer account yet. Performance, memory and battery numbers on a device wait until one is available. |
| 2026-11-15 | No iOS Simulator runtime is installed (no further emulator install on the Mac). iOS code is checked on the Mac through Mac Catalyst (`aarch64-apple-ios-macabi`, Command Line Tools alone) and by building and linking for `aarch64-apple-ios` through the installed Xcode with `DEVELOPER_DIR`; PlayCover is installed and untested. What Catalyst cannot prove waits for an iPhone; it is not sent to a Simulator (§14). |
| 2026-11-15 | The VoiceOver adapter is `accesskit_ios`, pinned `=0.2.2`, with an 11-line fix in our glue (§9). |
| 2026-11-15 | VoiceOver gets basic support through a small adapter (labels, roles, values, actions, focus, announcements), proved by automated tests only. No manual VoiceOver walk-throughs, as with TalkBack. |
| standing | Performance target: the same as native, or better (memory, CPU, battery). No frames at rest; zero UI-thread heap operations per steady frame; stepped animations ask for a frame only when the picture changes; `Env::power_saving` lowers animation rates. |
| standing | Security rules of the repository's `CLAUDE.md` §7 on every platform: nothing secret in logs; secret text masked and wiped; keys only in the platform's secure store; screens hidden in the app switcher; least privilege. |

### 1.3 In scope

- `framebind-ios` (Rust host library) and `framebind-gallery-ios` (the gallery as an iOS static library).
- The Swift shell: a host package, the gallery app, the demo plugin's Swift half.
- A Metal backend in `framebind-render`, behind the same `Backend` trait as Vulkan.
- Every duty of the host contract: surface, frames, input, keyboard, clipboard, host state, fonts, VoiceOver, plugins, lifecycle, security, logging, build, tests.
- iPhone, portrait and landscape, iOS 16 and later, arm64 devices; checked on the Mac through Mac Catalyst until a device exists (§14).

### 1.4 Non-goals (this spec)

- iPad layouts, multiple windows (scenes), Split View, Stage Manager. The app is iPhone-only (`TARGETED_DEVICE_FAMILY = 1`); on an iPad it runs in iPhone compatibility mode. Recommended for a later spec.
- Pointer hover, scroll-wheel and trackpad scrolling (the framework has no hover or wheel input yet: backlog O-M26, desktop work).
- Embedded native views, images, camera and other plugins beyond the demo (roadmap items 1, 4, 5).
- The system edit menu, AutoFill, Handoff, widgets, App Clips, Apple Watch.
- Device measurements, TestFlight, App Store submission (no device, no paid account). §13.3 says what changes when they exist.
- The Memento app on iOS (it follows the Android milestones; its keys go to the Keychain through a plugin in its own spec).

## 2. Crates and layout

### 2.1 Overview

```
framebind/
  crates/
    framebind-host/             NEW (decision 1): platform-neutral host core, moved from framebind-android
    framebind-android/          Android host: JNI, Android accessibility adapter, keys, fonts.xml loading
    framebind-ios/              NEW, rlib: C ABI for Swift, iOS host wrapper, IME mapping,
                                VoiceOver bridge, font loading from paths, os_log sink, the app! macro
    framebind-gallery-android/  cdylib: framebind_android::app!(...)
    framebind-gallery-ios/      NEW, staticlib (libframebind_gallery_ios.a): framebind_ios::app!(...)
    framebind-render/           + metal/ module beside vulkan/; neutral modules shared by both
  ios/                          NEW: the Swift shell
    FramebindHost/              Swift package: product and module FramebindHost, C module FramebindHostFFI
    Gallery/                    the gallery app: project.yml (XcodeGen), sources, Info.plist,
                                PrivacyInfo.xcprivacy, permissions.allowlist, UI tests
    build/                      (git-ignored) XCFrameworks and the generated Xcode project
  plugins/demo/
    rust/                       unchanged
    android/                    unchanged
    ios/                        NEW: Swift package FramebindPluginDemo (DemoPlugin)
  scripts/
    build-ios.sh                NEW, mirrors build-android.sh
```

Dependencies point one way, as today: `framebind-gallery-ios` → `framebind-ios` → `framebind-host` → `framebind-core`, `framebind-render`, `framebind-text`. `framebind-ios` knows no app; `framebind-gallery` and `framebind-widgets` are only its dev-dependencies (its tests run the gallery, as `framebind-android`'s do).

Names: every framework name uses Framebind (`FramebindHost`, `FramebindHostFFI`, `FramebindPluginDemo`, log subsystem `dev.framebind.host`, queue labels `framebind.plugin.*`). The gallery's bundle identifier is `dev.framebind.gallery`, as on Android, and its display name "Framebind Gallery" (renamed from `ui.gallery` and "UI Gallery" on 2026-11-16, D-OSS-14; changed 2026-11-15: this spec first proposed `me.mementosite.gallery`; the `me.mementosite` identifiers are reserved for the first-party app, which gets its own in its milestone; D-OSS-08).

### 2.2 Rust targets and linking

| Target | Rust tier | Use |
| --- | --- | --- |
| `aarch64-apple-ios` | 2 | iPhone (device builds; none can run until a device exists) |
| `aarch64-apple-ios-macabi` | 2 (without host tools) | Mac Catalyst: the daily check on the Mac (§14). Catalyst-only code stays behind `cfg(target_env = "macabi")` |
| `aarch64-apple-ios-sim` | 2 | **not used now** (no Simulator runtime is installed, §1.2); a Simulator slice can be added later if a runtime is ever installed |
| `x86_64-apple-ios` | 2 (without host tools) | **not used.** It is the Simulator on Intel Macs. Xcode 27 runs only on Apple silicon, and the maintainer's Mac is arm64, so it would be dead weight in every build. |

- `rust-toolchain.toml` gains `aarch64-apple-ios` and `aarch64-apple-ios-macabi` in `targets` (a build-configuration change: ask first).
- The deployment target is set for every iOS build: `IPHONEOS_DEPLOYMENT_TARGET=16.0` in the environment of `cargo build`, so the Rust objects and the Swift app agree.
- `framebind-gallery-ios` is `crate-type = ["staticlib"]`. A static library linked into the app binary is simpler than an embedded dynamic framework, is smaller after dead-stripping, and costs nothing to load at start.
- **One Rust static library per app.** Two would each carry `std` and clash. Plugin Rust halves are `rlib`s linked through the app crate, as on Android.
- `scripts/build-ios.sh` builds for `aarch64-apple-ios` (the iPhone, through Xcode with `DEVELOPER_DIR`) and `aarch64-apple-ios-macabi` (Mac Catalyst) and wraps the archives in one XCFramework (`ios/build/GalleryRust.xcframework`) with `xcodebuild -create-xcframework -library … -headers …`, one library per platform slot. A daily Catalyst build may build only the Catalyst slice. A Simulator slice (`aarch64-apple-ios-sim`) can be added later if a runtime is ever installed.
- Profiles: a new `[profile.ios-dev]` (as `android-dev`: `opt-level = 2`, debug assertions and overflow checks on) for debug builds; `release` as today. Whether `strip = true` has any effect on a `staticlib` is **(to verify)**; Xcode strips the final app binary in release builds anyway.
- Size: LTO runs inside the static library build; the Swift app's linker dead-strips. The per-device size of the app (an IPA thinned for one device) is measured as soon as a release archive can be made (§13).

### 2.3 The Swift shell

`ios/FramebindHost` (Swift package, iOS 16):

| File | Role (Android twin) |
| --- | --- |
| `HostSceneDelegate.swift` | Base class an app subclasses: scene lifecycle, creates the host, lists plugins (`HostActivity`) |
| `HostViewController.swift` | Owns the views; status bar style from `page_dark`; rotation |
| `HostView.swift` | The content view. The `CAMetalLayer` is the layer of its first subview, `MetalView` (`MetalView.swift`, D-IOS-24), which a return from the background replaces; it takes touches and is the accessibility container. Never overrides `draw(_:)`. (`HostView` + the window surface) |
| `KeyInputView.swift` | A zero-size child that adopts `UITextInput`; first responder while a text input is focused (`RustInputConnection`) |
| `TextPositions.swift` | `FramebindTextPosition`, `FramebindTextRange` (UTF-16 offsets) |
| `FrameDriver.swift` | `CADisplayLink` and deadline timer (`doFrame`, `scheduleFrame`, `requestFrame`, `requestDeadlineFrame`) |
| `BackGesture.swift` | Left-edge pan → back events (`OnBackAnimationCallback`) |
| `Clipboard.swift` | Copy, sensitive copy, clear-if-ours, paste (`Clipboard.kt`) |
| `HostState.swift` | Dark mode, Dynamic Type, Bold Text, Low Power Mode, Reduce Motion, safe area and keyboard frame (`applyConfig`, `PowerSaving.kt`, insets listener) |
| `PrivacyCover.swift` | The app-switcher and capture cover (no Android twin: `FLAG_SECURE`) |
| `CaptureWatch.swift` | Whether the screen is captured, as the system says it (no Android twin: `FLAG_SECURE`) |
| `FontDiscovery.swift` | CoreText font list for `framebind_host_create` (`FONT_PATHS` + `fonts.xml`) |
| `Plugin/Plugin.swift`, `PluginHost.swift`, `PluginCall.swift`, `PluginBridge.swift`, `MessageReader.swift`, `MessageWriter.swift` | The plugin author's API and the bridge (`dev.framebind.host.plugin`) |
| `Sources/FramebindHostFFI/include/framebind_host.h`, `module.modulemap` | The C declarations of the Rust exports (`RustBridge.kt`) |

`ios/Gallery`: `project.yml` (XcodeGen; decision 4), `Gallery/AppDelegate.swift`, `Gallery/SceneDelegate.swift` (`final class SceneDelegate: HostSceneDelegate { override var plugins: [Plugin] { [DemoPlugin()] } }`), `Info.plist`, `PrivacyInfo.xcprivacy`, `permissions.allowlist`, `GalleryUITests/` (XCUITest; it needs a Simulator or a device, so it waits for a device, §14). The app target links `GalleryRust.xcframework`, `FramebindHost` and `FramebindPluginDemo`.

The app is a scene-based UIKit app with one scene (`UIApplicationSupportsMultipleScenes` false). SwiftUI is not used: the host needs a `UIView` subclass with its own layer, responder and accessibility methods.

### 2.4 How an app declares itself: `framebind_ios::app!`

```rust
// crates/framebind-gallery-ios/src/lib.rs
framebind_ios::app!(|| framebind_host::AppConfig::new(framebind_gallery::gallery));
```

- The macro expands to `#[unsafe(no_mangle)] pub extern "Rust" fn __framebind_ios_app() -> AppConfig`, as `framebind_android::app!` does. `framebind-ios` declares it `unsafe extern "Rust"` and calls it in `framebind_host_create`.
- Static linking makes a missing `app!` a link error in Xcode (undefined `__framebind_ios_app`), so no `build.rs` trick is needed (Android needs `-Wl,--no-undefined` because a shared library links with undefined symbols).
- A crate with no `app!` and no use of `framebind_ios` exports no `framebind_host_*` symbols. `build-ios.sh` refuses it: it checks with `nm -gU` that the archive defines `_ui_host_create` (the Android script's `llvm-nm` check).
- `AppConfig` moves to `framebind-host` (decision 1), so both macros take the same type.

### 2.5 The C ABI between Swift and Rust

The boundary is plain C: Rust exports `extern "C"` functions; Swift calls them through the `FramebindHostFFI` Clang module. No Objective-C, no generated bindings, no callbacks from Rust into Swift except the log sink (below).

**Naming.** Functions `framebind_host_*` (UI thread) and `framebind_plugin_*` (plugin queue, any thread); types `FramebindHost` and `FramebindPluginQueue` (opaque), `FramebindText`, `FramebindBytes`, `FramebindRequest`, `FramebindEditorInfo`, `FramebindFontEntry`, `FramebindRect` (plain structs). No `memento` anywhere.

**Ownership.**
1. `framebind_host_create` returns an owned `FramebindHost *` (a `Box`); `framebind_host_destroy` frees it. Swift keeps it in one place and sets it to nil after destroy.
2. Inputs are borrowed for the duration of the call: `(const uint16_t *units, size_t len)` for text, `(const uint8_t *ptr, size_t len)` for bytes. Rust copies what it keeps and never holds a Swift pointer after returning.
3. Outputs that carry memory are allocated by Rust and returned in a struct (`FramebindText { uint16_t *units; size_t len; }`, `FramebindBytes { uint8_t *ptr; size_t len; }`). Swift copies what it needs and frees each with `framebind_text_free` / `framebind_bytes_free`, which zero the memory before freeing it. A Swift test checks every path frees.
4. `framebind_plugin_queue(host)` returns a new `Arc` reference as `const FramebindPluginQueue *`; `framebind_plugin_release` drops it, once, after the pump ended (Android: `nativePluginBridge`, `nativePluginRelease`).
5. Objective-C objects cross only as `void *` in two places: the `CAMetalLayer` (`framebind_host_attach_layer`, borrowed; Rust retains it for the backend's life and releases it on its render thread) and, with `accesskit_ios`, the accessibility element array (returned at +0, autoreleased, as `accesskit_ios`' `accessibility_elements` documents).

**Text.** All text crosses as UTF-16 code units, the unit of both `NSString` and the framework's IME offsets. Rust decodes strictly (a lone surrogate rejects the call) with the same function Android uses (`ime::decode_utf16`, moved to `framebind-host`), caps at 512 Ki units, and wipes its copies.

**Errors and panics.**
- Every export runs inside `guarded(entry, fallback, body)` (`catch_unwind`), as `lib.rs` does on Android: a panic returns the fallback (false, -1, null) and logs `panic=<entry>`. Since Rust 1.81 a panic escaping an `extern "C"` function aborts the process; the guard is what keeps the app alive.
- A null or stale handle returns the fallback. Every value is checked in Rust (ranges, enum codes, lengths) as `host.rs` does (contract §14).
- Booleans are C `bool`. Enum-like values are `int32_t` codes listed in the header and in one Rust module (`framebind-ios/src/codes.rs`).

**Threads.** Each function's thread is in its header comment. `framebind_host_*`: main thread only (debug builds assert `pthread_main_np()`). `framebind_plugin_wait`: the pump thread only. `framebind_plugin_reply`, `framebind_plugin_event`, `framebind_plugin_close`: any thread.

**The log sink.** `framebind_host_create` takes `void (*log)(int32_t level, const uint8_t *utf8, size_t len)`, a C function the Swift shell provides. Rust calls it from any thread with fixed kind lines only (contract §15). Swift writes the line with `Logger(subsystem: "dev.framebind.host", category: "host")` as public text. This is the one call from Rust into Swift.

**Keeping both sides in step.**
1. `framebind_host.h` is written by hand, next to the Swift package.
2. `UI_HOST_ABI_VERSION` (a `#define` in the header) must equal `framebind_ios::ABI_VERSION`; Swift compares it with `framebind_host_abi_version()` at start and refuses to run on a mismatch (shows the start-up error).
3. A Rust test (`framebind-ios/tests/header.rs`) reads `framebind_host.h`, lists every declared `framebind_host_*`/`framebind_plugin_*`/`framebind_*_free` name, and compares the list with the exported functions (found by scanning `src/ffi.rs` for `pub extern "C" fn`). A name on one side only fails the test.
4. `build-ios.sh` checks with `nm -gU` that each declared name is defined in the archive.

**The functions** (Android twin in brackets; full signatures in the plan):

| Group | Functions |
| --- | --- |
| Life | `framebind_host_abi_version`, `framebind_host_create(fonts, n, locale, log)` (`nativeCreate`), `framebind_host_destroy` (`nativeDestroy`) |
| Surface | `framebind_host_attach_layer(layer, w_px, h_px)` (`nativeSurfaceCreated`), `framebind_host_resize(w_px, h_px)` (`nativeSurfaceChanged`), `framebind_host_detach_layer` (`nativeSurfaceDestroyed`), `framebind_host_submitted_frames`, `framebind_host_presented_frames`, `framebind_host_page_dark` |
| Frames | `framebind_host_frame(now_ns)` (`nativeFrame`), `framebind_host_next_deadline_ns` (`nativeNextDeadlineNanos`), `framebind_host_content_rate` (new, §4.4) |
| Input | `framebind_host_touch(phase, id, kind, x_px, y_px, time_ns, first)` (`nativeTouch`), `framebind_host_cancel_touches(time_ns)`, `framebind_host_key(key, mods, repeat, soft)` (`nativeKey`), `framebind_host_back(kind, fraction, edge)` (`nativeBack`), `framebind_host_can_go_back` |
| State | `framebind_host_config(scale, font_scale, weight_adjustment, dark)` (`nativeConfig`), `framebind_host_insets(l, t, r, b)` in px (`nativeInsets`), `framebind_host_foreground` (`nativeForeground`), `framebind_host_power_saving` (`nativePowerSaving`), `framebind_host_reduce_motion` (new), `framebind_host_trim_memory` (`nativeTrimMemory`) |
| Keyboard | `framebind_host_ime_edit(op, units, len, a, b)` (`nativeImeEdit`), `framebind_host_ime_text(which, a, b, out)` (`nativeImeText`), `framebind_host_editor_info(out)` (`nativeEditorInfo`), `framebind_host_ime_rect(start, end, out)`, `framebind_host_ime_offset_at(x_px, y_px)` (new) |
| Clipboard and requests | `framebind_host_take_request(out)` (`nativeTakeRequest`), `framebind_host_paste(units, len)` (`nativePaste`), `framebind_host_copied(serial)` (`nativeCopied`), `framebind_text_free` |
| Accessibility | §9 (depends on decision 3) |
| Plugins | `framebind_plugin_queue(host)` (`nativePluginBridge`), `framebind_plugin_wait(q, out)` (`nativePluginWait`), `framebind_plugin_reply(q, id, status, code, msg, msg_len, payload, len)` (`nativePluginReply`), `framebind_plugin_event(q, channel, len, event, payload, len)` (`nativePluginEvent`), `framebind_plugin_deliver(host)` (`nativePluginDeliver`), `framebind_plugin_close(q)`, `framebind_plugin_release(q)`, `framebind_bytes_free` |

## 3. Rendering

**Correction (2026-12-06, the first Metal slice, [D-RENDER-23](../decisions.md#d-render-23), [design](2026-12-05-metal-backend-slice-1-design.md)).** This section was written before renderer stages 0 to 3, darken and scale. The first Metal slice is built: a private `metal` module in `framebind-render`, headless, with no `CAMetalLayer`. Where this section differs from the code and the slice's design:

- §3.1, §3.4: `ring.rs` under `vulkan/` is now `pack.rs` at the crate root (`Ring`, `fit`, `pack_instances`, with the damage hashing and the opaque split). A shared `common/` module does not exist.
- §3.1, §3.4: "five pipelines" is now several sets: interpolated (5), position (4 and `line`), clamped (5), the flat opaque pipeline, pass A and pass B's six depth variants. The first slice builds only the position set's five.
- §3.1, §3.4: the push block is 32 bytes, not 16. The §3.1 correction below says so; §3.4 step 5 still says 16.
- §3.1: the atlas set has three bindings (the atlas, a nearest sampler and a linear sampler), not one sampler.
- §3.1: the neutral layout table must cover `U16X4` and `U32` (the opaque instance) and the colour glyph's `color_factor` at location 4, not only `f32` formats. The first slice maps the existing `vk::Format` tables instead; the neutral table comes with the neutral move.
- §3.3 item 1: the `CLIP_Y` change in `common.wgsl` is refused, because it changes every SPIR-V word. An MSL-only `to_clip`, composed in `build.rs`, replaces it.
- §3.1, §3.4: the completion handler with `block2` is replaced by an `MTLSharedEvent` wait with a timeout (`WAIT_TIMEOUT_MS`).
- §14.3: its tolerance (2 levels on 99.9% of pixels) differs from the bounds in force: the device bound of D-RENDER-15 (4 levels, 0.15%, one GPU against itself) and the Metal bound of D-RENDER-23 (no pixel more than 4 levels from the CPU reference, with two classes of scene left out).
- Line 38 and §16 I0: the Metal Toolchain component is not installed on the development Mac, so no `.metallib` can be built and no offline MSL compile can run.
- §16 I1: it bundled the `.metallib`, `CLIP_Y` and the neutral layouts. The slice splits them: the `.metallib` and the neutral move are later steps (slice design §8).
- §1.2 and D-IOS-01: the platform order changed on 2026-12-05: iOS work starts now, in parallel with the Android track.
- `mathMode`, the strict math setting of the MSL compile, needs macOS 15 and iOS 18; the iOS 16 minimum (D-IOS-02) needs a fallback (`fastMathEnabled`, deprecated in the SDK). Built in the Metal slice (2026-12-06): `setMathMode(Safe)` where `objc2::available!` reports macOS 15 or iOS 18, `setFastMathEnabled(false)` below; the older branch is compiled and not run on the Mac.

### 3.1 A Metal backend beside Vulkan

**What `framebind-render` has today.** Platform-neutral: `backend.rs` (`Backend`, `FramePacket`, `TextureUpload`, `RenderError`, `Warning`, `FrameStats`), `scene.rs`, `instances.rs`, `geometry.rs`, `color.rs`. Vulkan-specific: everything under `vulkan/`. Measured by uses of `ash` (`vk::` or `ash::`) per file: `atlas_texture.rs` 62, `device.rs` 41, `flow.rs` 23, `frame.rs` 24, `mod.rs` 28, `pipelines.rs` 129, `select.rs` 32, `swapchain.rs` 30; and **0** in `ring.rs`, `upload_plan.rs`, `warnings.rs`.

**What must be generalised** (all in §15.3, none changes Android behaviour):

| Piece | Today | Change |
| --- | --- | --- |
| `ash` dependency | unconditional (`framebind-render/Cargo.toml`) | `cfg(not(target_os = "ios"))`, so macOS host tests keep compiling the Vulkan logic; the macOS app's build must exclude it later (designed with the macOS host) |
| Apple dependencies | none | `objc2`, `objc2-foundation`, `objc2-metal`, `objc2-quartz-core`, `block2` under `cfg(target_vendor = "apple")` (decision 2) |
| `RenderBackend` trait (`take_warnings`, `flush_warnings`, `take_spare_scene`, `stale`, `redraw`, `presented_frames`) | in `framebind-android/src/render_thread.rs`, implemented there for `VulkanBackend` | moves to `framebind-render/src/backend.rs`; each backend implements it in its own module |
| `ring.rs` (`Ring`, `fit`, `pack_instances`), `upload_plan.rs` (`queue_uploads`, `plan_uploads`), `warnings.rs` (`WarningLog`), `Kept` (in `vulkan/mod.rs`) | under `vulkan/` | move to `framebind-render/src/common/` unchanged |
| `InstanceLayout { stride, attrs: &[(vk::Format, usize)] }` and `QUAD_LAYOUT` etc. (`vulkan/pipelines.rs`) | Vulkan formats | a neutral table in `instances.rs` (`AttrKind::F32x4`, `F32`, …), mapped to `vk::Format` and to `MTLVertexFormat` by each backend; `tests/shader_layout.rs` checks the neutral table once |
| `FrameLoop` (`vulkan/flow.rs`) | logic neutral, errors typed `vk::Result` | stays Vulkan's; Metal gets its own smaller loop (§3.4), tested the same way (pure logic behind a trait, no GPU) |
| `RenderError::Device(i32)` docs ("raw `VkResult`") | Vulkan wording | "the backend's own error code"; no variant change |
| `shaders.rs`, `build.rs` | SPIR-V only | add MSL and a `metallib` (§3.3) |
| `VulkanBackend::new_android` | Android in `framebind-render` | unchanged here (an Android piece kept by decision); see §15.4 |

**The Metal backend** (`framebind-render/src/metal/`, `cfg(target_vendor = "apple")`):

| Vulkan (`vulkan/`) | Metal (`metal/`) |
| --- | --- |
| instance, physical device, `Gpu` (`device.rs`) | `MTLCreateSystemDefaultDevice`, one `MTLCommandQueue` |
| `VkSurfaceKHR` + `Swapchain` (`swapchain.rs`) | the `CAMetalLayer` Swift hands over; `nextDrawable` |
| render pass, five pipelines (`pipelines.rs`) | five `MTLRenderPipelineState`s, same blend (`ONE`, `ONE_MINUS_SRC_ALPHA`, premultiplied), vertex descriptors from the neutral instance layouts, `stepFunction = .perInstance` |
| push constants, 16 bytes | `setVertexBytes` / `setFragmentBytes`, 16 bytes, at naga's immediates slot |
| descriptor set: atlas image + sampler | `setFragmentTexture` + a nearest, clamp-to-edge sampler (a sampler state, or a naga inline sampler) |
| grey atlas `R8_UNORM`, colour atlas `R8G8B8A8_SRGB` (`atlas_texture.rs`) | `.r8Unorm`, `.rgba8Unorm_srgb`, `storageMode = .private` |
| staging buffer + `vkCmdCopyBufferToImage` before the render pass | a shared `MTLBuffer` per frame in flight + a blit encoder (`copy(from:… to:…)`) before the render encoder; `upload_plan` unchanged; a clear is a render pass with `loadAction = .clear` on the atlas (`usage` adds `.renderTarget`) |
| instance ring, host-visible, 4 MiB (`RING_BYTES`), split per frame | one `MTLBuffer` of `RING_BYTES`, `storageModeShared`, the same `Ring` and `pack_instances` |
| one `cmd_draw` per batch, `first_instance` = batch start (`vulkan/frame.rs`) | `drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4, instanceCount: n, baseInstance: start)` (base instance support on every iOS 16 GPU: **to verify**; the fallback is a per-batch `setVertexBufferOffset`) |
| fence per frame, wait ≤ `WAIT_TIMEOUT_NS` | a completion handler (`addCompletedHandler`, `block2`) signals a `Condvar`; the render thread waits ≤ `WAIT_TIMEOUT_NS` (1 s); on timeout the frame is skipped with `FenceTimeout` and keeps its uploads |
| acquire ≤ 1 s, `AcquireTimeout` | `nextDrawable` blocks at most 1 s (`allowsNextDrawableTimeout = true`) and returns nil: skip with `DrawableTimeout`, keep uploads |
| present | `commandBuffer.present(drawable)`, `commit`; `addPresentedHandler` on the drawable counts `presented_frames` |
| `FRAMES_IN_FLIGHT` 2 | 2 |
| `vulkan=major.minor` log line | `metal=<GPU family>` (for example `metal=apple8`) |

Errors: a command buffer with an error status logs `render_error=Metal(<code>)` and maps to `RenderError::Device(code)`; the background-execution error ("insufficient permission to submit GPU work from background") maps to `SurfaceLost`, so the render thread stops and the next foreground attaches a new backend. Device creation failure is `Unsupported("metal")`.

**Correction (2026-11-25, renderer stage 2):** the push constant block of `shaders/common.wgsl` is 32 bytes, not 16: `viewport` and `atlas_size` (16 bytes, offsets 0 and 8), then `sequence_base` (`u32`, offset 16, a glyph batch's paint-order number; no shader reads it), then 12 reserved bytes. Every frame pushes the first 16 bytes; no host pushes `sequence_base`, and no shader reads it (the table row above and the render encoder step in §3.4 say 16).

### 3.2 `CAMetalLayer` setup

Set by Swift in `HostView` and `MetalView` (main thread), before `framebind_host_attach_layer`:

| Property | Value | Why |
| --- | --- | --- |
| `pixelFormat` | `.bgra8Unorm_srgb` | the GPU encodes our linear output to sRGB, as Vulkan's `B8G8R8A8_SRGB` / `R8G8B8A8_SRGB` swapchain does (`vulkan/select.rs`: `choose_format`) |
| `colorspace` | `CGColorSpace(name: CGColorSpace.sRGB)` | Apple: `nil` means "not colour-matched". iPhone panels are Display P3, so unmatched sRGB values would show more saturated than on Android. With sRGB set, Core Animation converts while compositing. That this gives the same look as Android's `SRGB_NONLINEAR`: golden images through Catalyst first, then **needs a device** (Display P3 panels) |
| `framebufferOnly` | true | drawables are only render targets; saves memory and bandwidth |
| `isOpaque` | true | the clear colour is opaque; no blending with views behind |
| `contentsScale` | `window.screen.nativeScale` | draw at the panel's real pixels (§7) |
| `drawableSize` | `bounds.size × nativeScale`, set in `layoutSubviews` | then `framebind_host_resize(w_px, h_px)` |
| `maximumDrawableCount` | 2 (Apple allows 2 or 3; default 3) | the equivalent of asking for the minimum swapchain image count. One drawable is on screen, one is drawn; the render thread, not the UI thread, waits for a free one. Measure on a device whether 120 Hz still holds; if not, 3 (§17, R3) |
| `presentsWithTransaction` | false | presents go straight to the display; the render thread never waits for a Core Animation commit on the main thread |
| `allowsNextDrawableTimeout` | true | `nextDrawable` returns nil after 1 s instead of blocking for ever |
| `wantsExtendedDynamicRangeContent` | false | SDR only |

Layer properties are set on the main thread; `nextDrawable`, encoding and `present` run on the render thread, which Metal allows.

Rotation: the layer's bounds change during the rotation animation; `layoutSubviews` sets the new `drawableSize` and calls `framebind_host_resize`. A frame drawn at the old size is stale, and the render thread redraws it (`RenderBackend::stale`, `redraw`, at most `MAX_STALE_REDRAWS`), as on Android. Whether a stretched frame shows during the rotation animation with `presentsWithTransaction = false`: **to verify**; if it does, the fix is `presentsWithTransaction = true` for the frames of a resize only.

First frame: until the first present, the layer shows its `backgroundColor`. Swift sets it to the page colour (`framebind_host_page_dark`: black or white before the first frame), and the launch screen (`UILaunchScreen` in `Info.plist`) uses the same system background colour, so launch shows no flash. The privacy cover (§12) is removed on foreground only after `framebind_host_presented_frames` reaches `framebind_host_submitted_frames`, or after 500 ms (Android's `REPORT_TIMEOUT_MS`).

### 3.3 Shaders: the same WGSL through naga's MSL output

`framebind-render/build.rs` today: prepends `common.wgsl`, parses with `naga::front::wgsl`, validates with `Capabilities::IMMEDIATES`, writes SPIR-V 1.3 per entry point (`vs_main`, `fs_main`). It gains:

1. **The clip-space sign.** `common.wgsl`: `to_clip` writes Vulkan's y-down clip space and `build.rs` turns off naga's flip (`common.wgsl` lines 23–25). Metal's clip space is y-up, so the same shader would draw upside down. `build.rs` prepends one line before `common.wgsl`: `const CLIP_Y: f32 = 1.0;` for SPIR-V and `-1.0;` for MSL, and `to_clip` multiplies its y by `CLIP_Y`. Multiplying by 1.0 changes no Vulkan result; the SPIR-V bytes may change, the pixels may not (checked by the Android golden test, decision 8). `@builtin(position)` in the fragment stage is in framebuffer pixels from the top-left in both APIs, so `outside_clip` is unchanged.
2. **MSL output** when the target vendor is Apple: `naga::back::msl::write_string` with `Options { lang_version, per_entry_point_map, inline_samplers, fake_missing_bindings: false, … }` and `PipelineOptions { entry_point, vertex_pulling_transform: false, … }`. Slots are fixed in one table in `metal/pipelines.rs`: instance buffer at buffer 0 (from the vertex descriptor), immediates at buffer 1 (`EntryPointResources::immediates_buffer`), atlas at texture 0, sampler at sampler 0. MSL version: 2.4 (iOS 15 and later; **to verify** naga 30 writes it and nothing newer is needed).
3. **A `metallib` at build time** for iOS targets: `xcrun -sdk iphoneos metal -c` on each MSL file (Catalyst test builds compile the MSL at run time, as the macOS tests do, item 4), then `xcrun metallib`, embedded with `include_bytes!` and loaded with `device.makeLibrary(data:)`. No shader compiler runs in the app; the GPU-specific compile at pipeline creation is the driver's, as with SPIR-V on Android. Since Xcode 26 the Metal toolchain is a separate download; `build.rs` fails with a clear message when `xcrun --find metal` does not find it.
4. **macOS host tests compile MSL at run time** (`device.makeLibrary(source:options:)`), test builds only. So `cargo test` on the Mac exercises the Metal backend without Xcode's Metal toolchain (the Command Line Tools suffice); release iOS builds never contain MSL source.

How the struct-layout tests carry over:
- `tests/shader_layout.rs` keeps checking each WGSL `@location` input against the instance structs, now through the neutral layout table that both backends read.
- A new macOS test builds every Metal pipeline from the MSL and the vertex descriptors made from the same table. Metal checks at pipeline creation that each vertex attribute matches the shader's `[[attribute(n)]]` type, so a mismatch fails the test on the Mac.
- A test parses naga's MSL output for the immediates slot and the texture and sampler slots and compares them with the table in `metal/pipelines.rs`.

### 3.4 The Metal frame loop

On the render thread, per packet (the `RenderThread` from `framebind-host` is unchanged):

1. `upload_plan::queue_uploads` (as Vulkan; uploads of a skipped frame are kept).
2. Wait until this frame slot's previous command buffer completed (≤ 1 s, else `FenceTimeout`, skip).
3. `layer.nextDrawable()` (nil after 1 s: `DrawableTimeout`, skip). Stale check: the drawable's texture size against the size asked for.
4. Blit encoder: atlas resizes, regions, clears from the slot's staging buffer.
5. Render encoder: clear to `FramePacket::clear` converted to linear; per batch: pipeline, instance buffer, 16 bytes of immediates (viewport and atlas size), atlas texture, one instanced draw.
6. `present(drawable)`, `commit`. The completion handler signals the slot; the presented handler bumps the presented count.
7. Keep the scene for `redraw`; hand the one before back as a spare (`Kept`).

The loop's decisions (skip, keep uploads, stale, poison after an error) live in a `MetalLoop` behind a small trait, tested with a fake as `vulkan/flow.rs`: `FrameOps` is.

### 3.5 Memory: the Android lessons on iOS

| Android lesson (`docs/plans/2026-11-14-memory-optimisation.md`) | iOS equivalent |
| --- | --- |
| Ask for the minimum swapchain image count (saved 14 MB) | `maximumDrawableCount = 2`. One drawable is width × height × 4 bytes: about 12.1 MB on a 1179 × 2556 panel. 2 instead of the default 3 saves one of those (to measure on a device) |
| Draw into the window's own surface, no `SurfaceView` (one layer, one set of buffers) | the `CAMetalLayer` is the own layer of `MetalView`, a view that fills `HostView` ([D-IOS-24](../decisions.md#d-ios-24)); `HostView` is the root view controller's view, with no other view behind it drawing |
| No HWUI GPU context (`hardwareAccelerated="false"`) | no equivalent switch: Core Animation composites out of process. What costs memory is a UIKit view with its own backing store: no view in the host overrides `draw(_:)`; the privacy cover is a plain `backgroundColor` view, which needs no bitmap |
| Map system fonts instead of copying them | the same: CoreText gives file URLs, Rust maps them (§8). Apple Color Emoji is about 192 MB on macOS 27.2 (measured here); on iOS it must be mapped, never read |
| Launch memory reads high until each swapchain image was shown once (an accounting effect) | iOS measures the app's footprint (`phys_footprint`, which jetsam uses); drawables are IOSurfaces whose cost is charged to the app (**to verify** how, with Xcode's memory report on a device) |
| Trim text caches under pressure, keep them when merely hidden | the same, on `didReceiveMemoryWarningNotification` (§11) |
| Graphics memory is tied to having a surface; in the background it is near zero | the Metal backend is dropped on `sceneDidEnterBackground` and the host view is removed from the window while hidden behind the cover, so its drawable pool can go (**to verify** that removing the layer from the window releases its drawables) |

Renderer-owned memory is the same as on Android: two atlases (grey R8, 1 MiB at 1024 px, 4 MiB if it grows to 2048 px; colour RGBA8, 1 MiB at 512 px, 4 MiB at 1024 px), the 4 MiB ring, per-frame staging buffers sized by the uploads. Catalyst's numbers are the Mac's and say nothing about a device's (§14).

## 4. Frame scheduling

### 4.1 Thread model

| Thread | Made by | Owns | Rules |
| --- | --- | --- | --- |
| Main (the UI thread) | UIKit | `FramebindHost` (so the `App`), every UIKit view, the `CADisplayLink`, `UITextInput`, the accessibility adapter, Swift plugin calls with `runsOnMain` | UIKit is main-thread only, and UIKit asks text-input and accessibility questions synchronously, so the `App` must live here, as on Android. Never waits on the GPU or a plugin |
| `framebind-render` | `RenderThread` (`framebind-host`) | the `MetalBackend`, the drawables | no app state; never touches UIKit except `nextDrawable` and `present` |
| `font-reader` | `FontCollection::read_in_background` | fallback font files while reading | unchanged; `Host::frame` polls |
| `plugin-pump` | Swift `Thread` in `PluginBridge` | nothing of Rust's | waits in `framebind_plugin_wait`, hands messages on |
| `framebind.plugin.background` | a serial `DispatchQueue` | background plugin calls, in order | P1 parity; per-plugin queues when roadmap item 10 lands |

### 4.2 `CADisplayLink` and the contract's scheduling rules

`FrameDriver` owns one `CADisplayLink` (target through a weak proxy, since the link retains its target), added to `RunLoop.main` in `.common` mode so it fires during touch tracking. It starts paused.

| Android (`HostActivity`) | iOS (`FrameDriver`) |
| --- | --- |
| `scheduleFrame(wanted)` after every native call | `scheduleFrame(wanted)` after every `framebind_host_*` call |
| `requestFrame()`: one `postFrameCallback` | `link.isPaused = false`; cancel any deadline timer |
| `requestDeadlineFrame()`: `postFrameCallbackDelayed` at `nativeNextDeadlineNanos`, rounded up to ms, capped at 60 s | `link.isPaused = true`; `d = framebind_host_next_deadline_ns()`; if `d ≥ 0`, one `DispatchSourceTimer` on the main queue at `d − now` (rounded up to ms, capped at 60 s, small leeway); when it fires, `link.isPaused = false` |
| `doFrame(frameTimeNanos)` → `nativeFrame` → `scheduleFrame` | `tick(link)`: `now_ns = link.timestamp × 10⁹` → `framebind_host_frame(now_ns)` → `scheduleFrame` |
| nothing posted at rest | link paused and no timer at rest: no wake-ups at all |
| `drainRequests`, `flushAccessibility`, plugin delivery without a surface, `syncBack` | the same four steps, in the same order |

The frame clock is the host's monotonic clock in ns. `CADisplayLink.timestamp` is in seconds on the `CACurrentMediaTime()` time base; `UITouch.timestamp` is in seconds since boot. Both are believed to come from `mach_absolute_time` and so to agree (**needs a device**: log both for one touch; if they differ, the host converts touch times with one offset measured at start). Deadlines from Rust are on the same clock, so the timer delay is `d − CACurrentMediaTime() × 10⁹`.

Without a surface (background) the link stays paused and nothing is scheduled; plugin replies are delivered by `framebind_plugin_deliver` posted to the main queue, as on Android.

### 4.3 ProMotion

- On iPhones with ProMotion (120 Hz), apps run their display links at most 60 Hz unless `Info.plist` sets `CADisableMinimumFrameDurationOnPhone` to true. The gallery and the apps `framebind-cli` makes set it (iPad Pro does not need it). The key alone is not enough: on an iPhone 16 Pro the display link stayed at 60 Hz with it and ran at 120 Hz only when it also had a `preferredFrameRateRange`, which `FrameDriver.swift` sets to the `Full` range of section 4.4 ([result](../../benchmarks/results/apple/2026-12-25-testlab-gallery.md)).
- `CADisplayLink.preferredFrameRateRange` (iOS 15 and later) is the platform's own frame-rate hint, so roadmap item 11 has a direct iOS form.
- Low Power Mode caps the display at 60 Hz system-wide (**to verify**), as does the "Limit Frame Rate" accessibility setting.

### 4.4 The frame-rate hint (roadmap item 11) on iOS

`framebind-core` knows what drives frames. The proposal (shared with Android, §15.2): `App::content_rate() -> ContentRate`, read by the host after each frame and each input call:

| `ContentRate` | When | iOS `preferredFrameRateRange` |
| --- | --- | --- |
| `Rest` | nothing wanted, no deadline | link paused; no range matters |
| `Full` | a pointer is down or a pan is active, a spring or tween runs, a ticker runs every frame | `CAFrameRateRange(minimum: 80, maximum: 120, preferred: 120)` |
| `Steps(hz)` | only sleeping tickers run (stepped animations: spinner 8, bar 32 or 16 while saving power) | `CAFrameRateRange(minimum: hz, maximum: hz, preferred: hz)` |

Design for stepped animations, keeping Android's proven pattern: between steps the link stays paused and the deadline timer wakes it (§4.2), so no callbacks run between steps. Before un-pausing for a step, the host sets the `Steps(hz)` range, so this one frame does not ask the panel for 120 Hz. With power saving on (`Env::power_saving`), the bar steps at 16 instead of 32, as today. The alternative, a link left running at `preferred: hz`, gives the display a steady low rate but runs a callback per vsync the link keeps; which of the two lets the panel drop lower is measured on a device (**to verify**). Hysteresis: go up at once (a touch must not wait), go down only after the lower rate held for 500 ms, so a one-second animation causes no mode switching.

## 5. Input

### 5.1 Touches

`HostView` sets `isMultipleTouchEnabled = true` and implements `touchesBegan`, `touchesMoved`, `touchesEnded`, `touchesCancelled`.

| Android | iOS |
| --- | --- |
| `getPointerId` (0..31) | a small id per `UITouch`: the lowest free of 0..31, kept in a dictionary keyed by `ObjectIdentifier(touch)` from began to ended or cancelled |
| `ACTION_DOWN` (first finger; cancels a lost gesture first) | `began` while no other touch is down: `framebind_host_touch(..., first: true)`; Rust does what `Host::touch` does for `ACTION_DOWN` |
| `ACTION_POINTER_DOWN` / `_UP` | `began` / `ended` of another touch |
| `ACTION_MOVE` with historical samples | `moved`: each of `event.coalescedTouches(for: touch)`, oldest first, each with its own `timestamp`; then nothing more (the last coalesced touch is the current one) |
| `ACTION_CANCEL` | `touchesCancelled`: `framebind_host_cancel_touches(time)` (every gesture ends, as `PointerEvent::cancel`) |
| `getX`, `getY` in px | `touch.location(in: hostView)` in points × `HostView.pixelsPerPoint` |
| `getToolType`: finger, stylus, mouse | `touch.type`: `.direct` → `Touch`, `.pencil` → `Pen`, `.indirectPointer` → `Mouse` |
| `cancelTouch()` on `onPause` and focus loss | `framebind_host_cancel_touches` on `sceneWillResignActive` |

Predicted touches (`predictedTouches(for:)`) are not used: the framework draws what happened, and at 120 Hz the gain does not justify a gesture arena that must undo predictions.

### 5.2 Hardware keyboard

Characters go through the text system, so dead keys, input methods and Option-letter accents are composed by iOS (as marked text, §6) and the host needs none of Android's dead-key code (`ime.rs`: `DeadKeys` stays Android-only). Keys without characters go to the app first:

| `UIKeyboardHIDUsage` (`UIPress.key.keyCode`, iOS 13.4) | `Key` |
| --- | --- |
| `keyboardDeleteOrBackspace` | `Backspace` |
| `keyboardDeleteForward` | `Delete` |
| `keyboardReturnOrEnter`, `keypadEnter` | `Enter` |
| `keyboardTab` | `Tab` |
| `keyboardEscape` | `Escape` (when not handled: Back, §5.4) |
| arrows | `Left`, `Right`, `Up`, `Down` |
| `keyboardHome`, `keyboardEnd` | `Home`, `End` |
| `keyboardApplication` | `ContextMenu` |

Apple's shortcuts differ from Android's, and `framebind-core` follows Android (`text_input.rs`: `key_command`: Ctrl for shortcuts and word moves). The iOS host maps them before `framebind_host_key`:

| On iOS | Sent as |
| --- | --- |
| Command + A, C, X, V | `Char` with `ctrl` (the framework's menu shortcuts) |
| Option + Left / Right | `Left` / `Right` with `ctrl` (word moves) |
| Command + Left / Right | `Home` / `End` |
| Command + Up / Down | `Home` / `End` with `ctrl` (start and end of the text) |
| Option + Backspace, Command + Z | not handled (the framework has no word delete or undo yet): passed to the system |

Delivery: the navigation keys are `UIKeyCommand`s with `wantsPriorityOverSystemBehavior = true` on the first responder, because key commands repeat while held and `pressesBegan` does not (**to verify** on iOS 16 and 27); a repeat is sent with `repeat: true`. Other keys go through `pressesBegan`; a key the app does not take is passed to `super`. Presses are sent with `soft: false`. The software keyboard never sends presses, only `UITextInput` calls; its one key event, `deleteBackward`, is sent as `Backspace` with `soft: true` (§6.2), as Android's soft keys are.

Which view gets presses: the first responder. `HostView` is first responder while no text input is focused (so Tab and arrows reach the app); `KeyInputView` while one is (§6.1), and it forwards keys the same way.

### 5.3 Pointer and trackpad on iPad

Out of scope (§1.4). The app is iPhone-only. `UIApplicationSupportsIndirectInputEvents` is true, so a mouse or trackpad click on an iPad in compatibility mode arrives as an `.indirectPointer` touch and works as a tap. Hover (`UIHoverGestureRecognizer`) and scrolling with a wheel or two fingers (`UIPanGestureRecognizer.allowedScrollTypesMask`) wait for the framework's hover and wheel input (backlog O-M26).

### 5.4 Back

iOS has no Back button. Its back gesture is a swipe from the left edge, which `UINavigationController` provides; this app has no navigation controller, so the host provides it.

| `BackEvent` | iOS source |
| --- | --- |
| `Started { edge: Left }` | a `UIScreenEdgePanGestureRecognizer` (edges `.left`) on `HostView` begins. Its `cancelsTouchesInView` cancels the view's touches, so the press in progress ends (Rust's `Host::back` also cancels) |
| `Progress { fraction }` | `.changed`: `translation.x / bounds.width`, clamped to 0..=1 |
| `Invoked` | `.ended` with `fraction > 0.5`, or with horizontal velocity above about 500 points/s (UIKit-like; tuned on a device) |
| `Cancelled` | `.ended` otherwise, `.cancelled`, `.failed` |
| `Invoked` (no gesture) | Escape not handled by the app; Command + `[`; the VoiceOver escape gesture (`accessibilityPerformEscape` on `HostView`) |

The recognizer is enabled only while `framebind_host_can_go_back()` is true (Android's `syncBack`), re-read after every call. On the root screen there is no back on iOS (apps do not close themselves), so nothing happens. `BackEdge::Right` is unused until the framework has right-to-left layout.

Gap: the navigator (`framebind-widgets/src/navigator.rs`) animates Android's predictive back (the page shrinks and shifts). An iOS user expects the page to follow the finger and the previous page to show behind it. The events fit; the animation does not. A per-platform transition is a follow-up in `framebind-widgets` (R7).

### 5.5 Other input

- Shake to undo: not supported (no undo).
- Volume buttons, Action button: not used.
- System gestures at the bottom edge (home indicator): left to the system; `preferredScreenEdgesDeferringSystemGestures` stays empty.

### 5.6 Scroll physics: the gap

`framebind-widgets/src/scroll.rs` flings along Android's `OverScroller` spline (lines 35–130: `FLING_FRICTION`, `spline_positions`, `fling_extent`), and its tests compare with Android's formula (`scroll/tests.rs` line 314). The edge behaviour is already iOS-like: rubber-band resistance `RESISTANCE = 0.55` and a spring back.

`UIScrollView` decelerates exponentially: velocity × 0.998 per millisecond (`.normal`; `.fast` is 0.99). From a release velocity v₀ in points/s, the distance is v₀ / 1000 / (−ln 0.998) ≈ 0.4995 × v₀ points. An Android fling of the same speed travels a different distance and lasts a different time; an iPhone user notices.

Recommendation (decision 5): a host-set `Env` value picks the fling curve (`Android` spline or `Ios` decay); `scroll.rs` keeps the spline code and gains the decay; Android sends nothing and keeps its behaviour and tests; the iOS host sets the decay before the first frame. New tests pin the decay's distance and duration against the formula above.

## 6. Text input

### 6.1 Two views

- `HostView` is first responder when no text input is focused. It does not adopt `UIKeyInput`, so no keyboard shows.
- `KeyInputView` (a zero-size subview of `HostView`, alpha 0) adopts `UITextInput` (which includes `UIKeyInput` and `UITextInputTraits`). It becomes first responder on `StartInput` and `ShowKeyboard`, and resigns on `HideKeyboard`. `canBecomeFirstResponder` is true only while `framebind_host_editor_info` says a field is focused.
- Becoming first responder anew sends `ImeEdit::Reset` first (a new keyboard connection, as Android's `onCreateInputConnection`).

### 6.2 `UITextInput` against the framework's IME contract

Positions are UTF-16 offsets into the focused field (`FramebindTextPosition { offset: Int }`, `FramebindTextRange { start, end }`), clamped to its length (`framebind_host_ime_text` reports `len16`).

| `UITextInput` / `UIKeyInput` member | Framework call |
| --- | --- |
| `hasText` | `len16 > 0` (from `framebind_host_editor_info`) |
| `insertText(_:)` | `"\n"` in a one-line field: `ImeEdit::Action(config.action)`; otherwise `Commit { text, cursor: 1 }` |
| `deleteBackward()` | `Key::Backspace` through `framebind_host_key` with `soft` true (grapheme-aware, deletes a selection; marked text is handled by the system through `setMarkedText`) |
| `text(in:)` | **new** `ImeText::Range { start, end }` (a secret answers one `•` per unit, as `App::ime_text` already does) |
| `replace(_:withText:)` | `BeginBatch`, `SetSelection { start, end }`, `Commit { text, cursor: 1 }`, `EndBatch` |
| `selectedTextRange` (get) | `framebind_host_editor_info` selection |
| `selectedTextRange` (set) | `SetSelection { start, end }` |
| `markedTextRange` | the composing range from `ImeSelection::composing` |
| `setMarkedText(_:selectedRange:)` | `Compose { text, cursor: 1 }`; if `selectedRange` is not at the end of the marked text, then `SetSelection` inside it (Android's `cursor` cannot say "inside") |
| `unmarkText()` | `FinishComposing` |
| `markedTextStyle` | ignored (the framework underlines composing text itself) |
| `beginningOfDocument`, `endOfDocument`, `textRange(from:to:)`, `position(from:offset:)`, `position(from:in:offset:)`, `compare(_:to:)`, `offset(from:to:)`, `position(within:farthestIn:)`, `characterRange(byExtending:in:)` | pure Swift on offsets |
| `tokenizer` | `UITextInputStringTokenizer(textInput: self)`, which works through `text(in:)` |
| `baseWritingDirection(for:in:)`, `setBaseWritingDirection` | left to right only (the framework has no bidi) |
| `firstRect(for:)`, `caretRect(for:)` | **new** `framebind_host_ime_rect(start, end)`: the first line's box of the range, or the caret's box, in window px, converted to points. iOS places the marked-text candidate bar and the dictation indicator from these; without them CJK input is unusable |
| `selectionRects(for:)` | empty: the framework draws its own selection and handles |
| `closestPosition(to:)`, `closestPosition(to:within:)`, `characterRange(at:)` | **new** `framebind_host_ime_offset_at(x_px, y_px)` |
| `inputDelegate` | told of changes the keyboard did not make: `textWillChange`/`textDidChange` around a `StartInput` that follows a text change; `selectionWillChange`/`selectionDidChange` around a `SelectionChanged`. Never during the system's own call into us (a flag suppresses the requests that call caused), because UIKit expects to hear only of outside changes |
| `copy(_:)`, `cut(_:)`, `paste(_:)`, `selectAll(_:)` (responder actions, for example from the keyboard's shortcut bar or Command keys) | `ImeEdit::Menu(Copy / Cut / Paste / SelectAll)`; `canPerformAction` answers from the field's state |

`ImeEdit` cases Android uses that iOS never produces: `ComposeRegion`, `DeleteSurrounding`, `DeleteSurroundingCodePoints`. They stay in the enum.

### 6.3 Keyboard appearance from `InputConfig` (`UITextInputTraits`)

| `InputConfig` | `UITextInputTraits` |
| --- | --- |
| `kind: Text` | `keyboardType = .default` |
| `kind: Multiline` | `.default`; Return inserts a newline (`Enter` is `Insert('\n')` in `key_command`) |
| `kind: Email` | `.emailAddress`, `autocapitalizationType = .none` |
| `kind: Url` | `.URL`, `.none` |
| `kind: Number` | `.numbersAndPunctuation` (it has a Return key; `.numberPad` has none, so `EnterAction` could not be reached) |
| `kind: Secret { revealed: false }` | `isSecureTextEntry = true`, `keyboardType = .asciiCapable` |
| `kind: Secret { revealed: true }` | `isSecureTextEntry = false`, `.asciiCapable`, suggestions and smart punctuation off |
| `action: Default, Done, Next, Go, Search, Send` | `returnKeyType = .default, .done, .next, .go, .search, .send` |
| `capitalize: None, Sentences, Words` | `autocapitalizationType = .none, .sentences, .words` |
| `suggestions: false` (always for a secret) | `autocorrectionType = .no`, `spellCheckingType = .no`, `smartQuotesType`, `smartDashesType`, `smartInsertDeleteType = .no`; `inlinePredictionType = .no` (iOS 17 and later) |
| any | `textContentType = nil` (no AutoFill; an app may opt in later), `enablesReturnKeyAutomatically = false` |

A config change while focused (a password revealed) calls `reloadInputViews()` on `KeyInputView`, which makes iOS read the traits again (Android: `restartInput`).

### 6.4 Secure entry

- `isSecureTextEntry = true` asks iOS to use the system keyboard, turn off suggestions, learning and dictation, and, per Apple's documentation, disable copying and in some cases recording. Whether all of that applies to a custom `UITextInput` view and not only to `UITextField`: **needs a device** (third-party keyboards replaced, no QuickType bar). If it does not, the host refuses third-party keyboards while a secret is focused cannot be done per field; the fallback is the app-wide refusal in §12.
- The keyboard never sees the secret: `text(in:)` and every query answer bullets (`App::ime_text`, `InputKind::holds_secret`), as on Android.
- What `UITextField` does to its own layer to blank secure text in screenshots does not apply to text we draw with Metal. §12 covers screenshots.

### 6.5 Dictation, autocorrection, CJK

- Dictation results arrive as `insertText` or as marked text; the default `insertDictationResult(_:)` inserts the best phrase. Secure fields get no dictation.
- Autocorrection replaces text through `replace(_:withText:)` or marked text; both map above.
- Chinese, Japanese and Korean input use marked text (`setMarkedText`) and the candidate bar placed with `firstRect(for:)`. Typing in each is a device check (§14.4).

### 6.6 The keyboard and the safe area

- `UIResponder.keyboardWillChangeFrameNotification` (and `keyboardWillHide`): convert the end frame to `HostView`'s coordinates, take its overlap with the view's bottom, and send `framebind_host_insets` with `bottom = max(safeAreaInsets.bottom, overlap)` in px. This matches Android's `max(bars.bottom, ime.bottom)` in the insets listener, so the focused field's scroll view keeps the caret in sight (`App::reveal_focus`).
- The inset changes in one step at the start of the keyboard animation; the page moves without following the keyboard's curve. Matching the curve (the notification carries its duration and curve) is a later polish.

### 6.7 Clipboard

| `PlatformRequest` | iOS |
| --- | --- |
| `Copy { text, sensitive: false, serial }` | `UIPasteboard.general.string = text`; remember `changeCount` for `serial`; then `framebind_host_copied(serial)` |
| `Copy { text, sensitive: true, serial }` | `UIPasteboard.general.setItems([[UTType.utf8PlainText.identifier: text]], options: [.localOnly: true, .expirationDate: now + 60 s])`; remember `changeCount`; `framebind_host_copied(serial)`. `.localOnly` keeps it off Universal Clipboard; `.expirationDate` makes iOS clear it after 60 s even while the app is suspended (Android needs `Clipboard.clearExpired` for that) |
| `ClearClipboard { serial }` | if `UIPasteboard.general.changeCount` still equals the one remembered for `serial`, `items = []` (reading `changeCount` reads no content) |
| `Paste` | `UIPasteboard.general.string`, joined items within 512 Ki UTF-16 units → `framebind_host_paste`; refused (too long, or the user denied the prompt): `UINotificationFeedbackGenerator().notificationOccurred(.error)` |

iOS 16 shows "Allow Paste" when an app reads the pasteboard from code, unless the user pasted through a system control (the edit menu, a keyboard shortcut, `UIPasteControl`) or allowed it in Settings (iOS 16.1 and later). The framework's Paste button reads from code, so the prompt shows (decision 6). A `paste(_:)` responder action from a Command+V or the keyboard's shortcut bar is a system paste and does not prompt (**to verify** for a custom responder). Swift `String`s cannot be wiped; the copy Swift holds lives until released, as Kotlin's do.

## 7. Host state

Every `Env` value the host sets (contract §9), and its iOS source:

| `Env` value (setter) | iOS source | When |
| --- | --- | --- |
| `system_dark` (`set_system_dark`) | `traitCollection.userInterfaceStyle == .dark` | start; `traitCollectionDidChange` (iOS 16), `registerForTraitChanges` on iOS 17 and later |
| `scale` (`set_viewport`) | `window.screen.nativeScale` (the panel's pixels per point; on some models it differs from `scale`, for example 2.608 against 3 on an iPhone 8 Plus, and Display Zoom changes it) | window attached; screen or zoom change |
| viewport size | `bounds × nativeScale`, in px | `layoutSubviews` |
| `safe_area` (`set_safe_area`, through `framebind_host_insets` in px) | `safeAreaInsets` (status bar, home indicator, the camera housing) and the keyboard's overlap (§6.6) | `safeAreaInsetsDidChange`, keyboard notifications, rotation |
| `font_scale` (`set_font_scale`) | Dynamic Type: `UIFontMetrics(forTextStyle: .body).scaledValue(for: 17, compatibleWith: traitCollection) / 17` (17 points is the body size at the default category). The largest accessibility sizes exceed 3 and are clamped to 3 by the app (`MAX_FONT_SCALE`) | start; `UIContentSizeCategory.didChangeNotification` |
| font weight adjustment (`set_font_weight_adjustment`) | Bold Text: `UIAccessibility.isBoldTextEnabled` → +300 (Android's bold text is +300), else 0 | start; `UIAccessibility.boldTextStatusDidChangeNotification` |
| `foreground` (`set_foreground`) | `sceneWillEnterForeground` → true; `sceneDidEnterBackground` → false | lifecycle (§11) |
| `power_saving` (`set_power_saving`) | `ProcessInfo.processInfo.isLowPowerModeEnabled`. iOS has no "low-RAM device" flag; none is invented | start, each foreground, `NSProcessInfoPowerStateDidChange` (posted on any thread: hop to main) |
| Reduce Motion (**new**, `Env::reduce_motion`, §15.2) | `UIAccessibility.isReduceMotionEnabled` | start; `reduceMotionStatusDidChangeNotification` |
| `color_emoji`, `frame_stats` | shared host code, from the painter and the stats window | after frames |

Not passed (later, shared with Android's backlog): thermal state (`ProcessInfo.thermalState`, for `power_saving`), Increase Contrast, Differentiate Without Colour, the `legibilityWeight` trait (equal to Bold Text in practice).

Status bar: its text colour follows the page (`preferredStatusBarStyle` from `framebind_host_page_dark`: `.lightContent` on a dark page, `.darkContent` otherwise), the iOS twin of `HostActivity.syncBarIcons`.

## 8. Fonts and text

### 8.1 Finding system fonts

Swift (`FontDiscovery.swift`) asks CoreText, because only CoreText knows iOS's font set and its fallback order:

1. The primary font: `CTFontCreateUIFontForLanguage(.system, 0, nil)`; its file: `CTFontCopyAttribute(font, kCTFontURLAttribute)`; its PostScript name: `CTFontCopyPostScriptName`.
2. The fallback chain: `CTFontCopyDefaultCascadeListForLanguages(font, Locale.preferredLanguages)`, an ordered list of font descriptors; for each, `kCTFontURLAttribute` and `kCTFontNameAttribute`. This list is iOS's equivalent of `fonts.xml`, already ordered for the user's languages (Japanese before Chinese on a Japanese phone).
3. `framebind_host_create` gets an array of `FramebindFontEntry { path (UTF-8), postscript_name, kind: primary | fallback }` and the locale tag.

Rust (`framebind-ios/src/fonts.rs`):
1. Each path is mapped read-only with `MappedFile` (moved to `framebind-host`, its `cfg_select!` extended to `target_os = "ios"`), with an iOS allowlist of directories: `/System/Library/Fonts/` and the system's font asset directories (the exact list: **needs a device**, from the URLs CoreText returns there). Files outside it are refused, not read.
2. A collection (`.ttc`) is opened at the face whose PostScript name matches (a new `framebind-text` helper that reads the `name` table of each face).
3. The chain is built with a new generic constructor (§15.2): `FontCollection::from_chain(primary, fallbacks, load)`. The Android `fonts.xml` path becomes one caller of it.
4. Fallback faces are read on the `font-reader` thread, as today (`read_in_background`).

Allowed and not allowed:
- No public API promises that a system font file can be opened by an app. CoreText-supplied URLs are reported openable from the sandbox; listing the font directories is reported blocked. Opening and mapping them: **needs a device** (Catalyst sees macOS's fonts, not iOS's).
- Fallback when a URL is missing or the file cannot be opened: for the primary font only, Swift builds the font's bytes from its tables (`CTFontCopyAvailableTables`, `CTFontCopyTable`, an sfnt header around them) and passes them as `FramebindBytes`; Rust keeps them on the heap within `MAX_FONT_BYTES`. A fallback face that cannot be opened is skipped (its characters show as `.notdef`, and `warning=FontUnreadable` is logged once). Copying Apple Color Emoji this way is never done: 192 MB.
- Mapping safety: iOS's system volume is read-only and signed, so a mapped font cannot be truncated under us (the `SIGBUS` risk on Android is a remounted device).
- `std::fs::metadata` (`stat`, `fstat`) is a "required reason" API on Apple platforms (§13.4). On iOS the mapping code takes the size with `lseek(fd, 0, SEEK_END)` instead, and opens without `stat` (a directory fails at `mmap`).

### 8.2 CJK and emoji

- CJK faces (PingFang, Hiragino Sans, Apple SD Gothic Neo) come through the cascade list in the user's language order. `LocalePref` in `framebind-text/src/fallback.rs` is not needed on iOS.
- **Apple Color Emoji is an `sbix` bitmap font** (PNG images per size). `framebind-text` already supports it: `font.rs`: `color_format` returns `Bitmap` for `sbix`, `layout.rs`: `rasterise` draws bitmaps through swash, and the ignored test `system_emoji_font_draws_in_color` draws two emoji from macOS's `Apple Color Emoji.ttc` in colour.
- **Gaps:**
  1. The file is about 192 MB on macOS 27.2 (measured: 192,120,460 bytes; the iOS size: **to verify**). The `MAX_FONT_BYTES` cap (64 MiB, `framebind-android/src/system_fonts.rs`) would refuse it. Mapped files get their own, higher cap (512 MiB proposed); read files keep 64 MiB.
  2. Each emoji is a PNG decoded once per size and kept in the colour atlas (512 → 1024 px, `MAX_COLOR_ATLAS_PX`). At 3× scale a 17-point emoji is about 51 px, so a 1024 atlas holds about 400; an emoji-heavy screen may evict and decode again. Measure on a device; a 2048 colour atlas on Apple is the likely fix (4 MiB more GPU memory, wiped on eviction like today).
  3. The emoji font is about 30 times larger than Android's, so the first emoji costs more page-ins; it is read on the worker, so the UI thread does not wait.

### 8.3 The same shaping stack, and how text will differ from native

- rustybuzz shaping, swash rasterising, the grey and colour atlases, line breaking and editing are unchanged.
- SF Pro (the system font) is a variable font with an optical-size axis (`opsz`). `framebind-text/src/weight.rs` sets only `wght`, so every size is drawn at the default optical size, and Apple's tracking table (`trak`) is not applied (**to verify** whether rustybuzz applies `trak`). Text will look slightly different from UIKit's at small and large sizes. Setting `opsz` to the size in points is a small, shared `framebind-text` change worth doing for every variable font (§15.2).
- The planned move from rustybuzz and ttf-parser to harfrust and skrifa (backlog, before the open-source release) touches the same code; doing it before or after this host changes nothing here.
- Sub-pixel positioning, grey anti-aliasing and no LCD filtering match iOS's own text rendering style (iOS has no sub-pixel colour anti-aliasing).
- Licence note: the app renders the system font on the device it ships with, as CoreText does; it does not copy or redistribute the font files.

## 9. Accessibility (VoiceOver)

### 9.1 What exists

- `framebind-core` builds an `accesskit::TreeUpdate` (`App::accessibility_tree`) with roles, labels, values, actions, focus, live nodes for announcements and the modal flag. That part is shared.
- An AccessKit iOS adapter exists: crate `accesskit_ios`, versions 0.1.0 (2026-05-11) to 0.2.2 (2026-10-25), "implements the UIAccessibility protocols in the UIKit framework", funded by NLnet with "feature-parity with Android" as its aim. 0.2.2 depends on `accesskit ^0.25.2` and `accesskit_consumer ^0.39.2` (both our pins), and on `objc2 ^0.5.1`, `objc2-foundation ^0.2.0`, `objc2-ui-kit ^0.2.0`.
- Its low-level `Adapter::new(view: *mut c_void, activation_handler, action_handler, deactivation_handler)` takes a `UIView`; the host view forwards `isAccessibilityElement`, `accessibilityElements` and `accessibilityHitTest:` to `is_accessibility_element`, `accessibility_elements` and `hit_test`; `update_if_active` applies a tree update and returns `QueuedEvents` to `raise`; `view_did_appear` builds the tree when a screen reader is running. All on the main thread. (A `SubclassingAdapter` swaps the methods in at run time instead; not needed, since we own the view.)

### 9.2 The plan: `accesskit_ios` (decision 3, decided 2026-11-15)

The adapter is `accesskit_ios`, pinned `=0.2.2` and declared under `cfg(target_vendor = "apple")`, chosen from a side-by-side experiment ([`2026-11-15-voiceover-adapter-experiment.md`](2026-11-15-voiceover-adapter-experiment.md)) against an own adapter in Rust on `objc2` 0.6. The facts that decided it: 53 lines of glue and 1 `unsafe` block against 733 lines and 7 `unsafe` blocks; the secret field exposed by neither (a masked secret is bullets only, even when the tree carries the raw secret, because `accesskit_consumer` masks a password input's value itself); about 177 to 180 KB of sections added to an iPhone app by either, well under the 0.3 MB limit; peak resident memory +2.98 MB against +4.44 MB; 0 leaks in both. The own adapter matched all 8 expected steps, partly by construction: it was written to the same mapping (§9.4) as the expected result.

- **The glue fix.** As shipped, the crate makes any node with a non-scroll action a leaf, and `Focus` counts. `framebind-core` gives a scroll view `Focus` when nothing focusable is inside it, so the rows of a list inside a scroll view disappear behind one unlabelled leaf. An 11-line change in the glue drops `Focus` from scroll views that have children before each update (the alternative is a one-line patch in the crate's `filters.rs`).
- **Known gaps**, which change what is announced but not what can be reached: the dialog's title and modal flag (its name sits on a plain container, with no `accessibilityViewIsModal`); announcement nodes listed as zero-size elements; the notifications (`layoutChanged` where a new screen should post `screenChanged`, no `PageScrolled` after a scroll, a value-only update posts `layoutChanged`). A modal with the page still in the tree is also not handled, but `framebind-core` never builds that tree.
- **A second `objc2` family.** The crate is on `objc2` 0.5 (with `objc-sys`, `objc2-foundation` 0.2, `objc2-ui-kit` 0.2) beside the renderer's 0.6; measured at about 3 to 5 KB.
- **Upkeep risks:** version 0.2, a month old; an outside pull request moving it to `objc2` 0.6 has waited 14 months; our `accesskit` pin is tied to its releases (as it is to `accesskit_android`'s).
- **Planned follow-ups:** open upstream issues for the gaps and for the move to `objc2` 0.6; vendor and patch the crate, as `accesskit_android` is, only if a device check shows it is needed.
- **Revisit** (take the own adapter) if a device check shows VoiceOver lands on the zero-size announcements or misses the dialog's title and upstream does not take the fixes; if custom actions or text editing through VoiceOver are needed; or if the crate falls behind `accesskit`.

- `framebind-ios/src/accessibility.rs` wraps `accesskit_ios::Adapter` as `framebind-android/src/accessibility.rs` wraps the Android one, with the same policy: urgent changes at once, routine ones at most every 100 ms, a held change becomes a deadline, events raised after the host's borrow ends.
- C functions: `framebind_host_a11y_is_element`, `framebind_host_a11y_elements` (an `NSArray *` at +0), `framebind_host_a11y_hit_test(x_pt, y_pt)`, `framebind_host_a11y_flush` (raise queued events), `framebind_host_a11y_view_did_appear`.
- Re-entrancy: VoiceOver calls an element's `accessibilityActivate` directly, so `accesskit_ios` calls our action handler outside any `framebind_host_*` call, or, rarely, inside one (a raised event that makes VoiceOver call back). The handler takes the host through a `RefCell`-like guard; when it is busy, the action is queued and run at the end of the current call. A test drives that path.
- Settled by the experiment: a progress indicator maps to `updatesFrequently` with its value; a switch to `button` with the value "1"/"0" (plus `toggleButton` from iOS 17, looked up at run time); a dialog to a plain container (a gap, above); a password field's value is bullets only; live announcement nodes are announced (polite queued; assertive with priority High but still queued) and also listed as zero-size elements; the size with the second `objc2` family is about 3 to 5 KB. List positions were not checked. Still open, **needs a device** with VoiceOver: what VoiceOver says, whether it lands on zero-size elements, whether it reads a plain container's label, the point space of `accessibilityHitTest`, scroll direction semantics, and what VoiceOver says for the switch's "1" below iOS 17.

### 9.3 The recorded alternative: a small own adapter

Rejected on 2026-11-15 for `accesskit_ios` (§9.2); kept as the design to take if the revisit conditions in §9.2 are met. The experiment built an own adapter in Rust on `objc2` 0.6 (the tree kept in `accesskit_consumer`); the Swift form below was not built:
- Rust: `framebind_host_a11y_nodes(out)` fills a flat array of `FramebindA11yNode { id: u64, parent: u64, role: i32, flags: u32, frame: FramebindRect (dp), actions: u32, label: FramebindText, value: FramebindText }` from the last tree (the label and value of a masked secret are bullets, as today); `framebind_host_a11y_action(id, action, arg)` maps to `App::accessibility_action`. Built only while active, as on Android.
- Swift: `A11yElement: UIAccessibilityElement` objects kept by id; `HostView.accessibilityElements` returns them in tree order; frames converted with `UIAccessibility.convertToScreenCoordinates`.

### 9.4 Mapping (the target; §9.2 lists where `accesskit_ios` differs)

| Framework (`Semantics`, `Role`) | UIKit |
| --- | --- |
| `Role::Button` | `.button` |
| `Role::Heading` | `.header` |
| `Role::Label` | `.staticText` |
| `Role::Image` | `.image` |
| `Role::Switch` | `.button` with the value "1"/"0" spoken as on/off, as `UISwitch` reports (iOS 17's `.toggleButton` when available) |
| `Role::ProgressIndicator` | `.updatesFrequently`, value from `Semantics::value` |
| `Role::List`, `ListItem` | the list as an accessibility container (`accessibilityContainerType = .list`); items as plain elements |
| `Role::ScrollView` | a container; `accessibilityScroll(_:)` performs `ScrollUp/Down/Left/Right` (pages) and posts `.pageScrolled` |
| `Role::Dialog` / `Semantics::modal` | the tree already leaves out what is outside a shown modal (`framebind-core/src/accessibility.rs`: `modal_root`); the dialog's container sets `accessibilityViewIsModal` |
| `Role::Group` | a semantic group container |
| text input | the element whose activation focuses the field; editing then goes through `KeyInputView`'s `UITextInput`, which VoiceOver uses for the first responder |
| `Semantics::disabled` | `.notEnabled` (and actions refused, as today) |
| `Semantics::selected`, `toggled` | `.selected`; the switch value |
| label, value | `accessibilityLabel`, `accessibilityValue` |
| extra actions (`BuildCx::accessibility_action`) | `UIAccessibilityCustomAction`s |
| Click | `accessibilityActivate` |
| Back | `accessibilityPerformEscape` on `HostView` → back `Invoked` |
| focus moved by the app | `UIAccessibility.post(notification: .layoutChanged, argument: element)` |
| a new screen (navigator push or pop) | `.screenChanged` |
| `announce(text, Urgency)` | `UIAccessibility.post(notification: .announcement, argument: NSAttributedString(string: text, attributes: [.accessibilitySpeechQueueAnnouncement: true]))` for polite, without the queue attribute for urgent |

### 9.5 Testing without a device or VoiceOver

1. **Rust on the Mac:** the glue fix and the adapter's tree for the gallery's pages; a masked secret's value is bullets; actions reach the app; routine changes go once per interval; deactivation drops everything. These copy the Android `accessibility.rs` tests.
2. **An in-process walk under Mac Catalyst**, as the VoiceOver experiment did: the Swift app walks the UIKit accessibility hierarchy from the host view, reads each element's label, value, hint, traits, frame and custom actions, checks the container chain, and writes a stable dump compared with an expected one; every string property and every posted notification is searched for secrets; posted notifications are captured by a hook on `UIAccessibilityPostNotification`. No screen reader runs.
3. Accessibility Inspector is a manual tool: not part of the definition of done.

Limits: nothing checks what VoiceOver says, the rotor, braille, or Switch Control. By decision, no manual VoiceOver walk-through.

## 10. Plugins on iOS (roadmap item 8)

### 10.1 The Swift half of the channel

| Kotlin (`android/host/.../plugin/`) | Swift (`ios/FramebindHost/Sources/FramebindHost/Plugin/`) |
| --- | --- |
| `interface Plugin { channel, runsOnMain, maxMessage, sensitive, onAttach, onDetach, onForeground, onCall, onCancel, onListen, onUnlisten }` | `protocol Plugin: AnyObject` with the same members (`var channel: String`, `var runsOnMain: Bool { true }`, `var maxMessage: Int { 1 << 20 }`, `var sensitive: Bool { false }`, `func onAttach(_ host: PluginHost)`, …, `func onCall(_ call: PluginCall)`, `func onCancel(_ callId: Int64)`) with default implementations in an extension |
| `PluginCall.reply / error / unknownMethod / badMessage` | the same methods, callable once from any thread |
| `PluginHost.emit(event, payload)` | `emit(event: UInt32, payload: [UInt8])` |
| `PluginHost.activity` | `PluginHost.viewController` (the host's root view controller, main thread only, to present system UI) |
| `PluginHost.requestPermission`, `startForResult` | none: iOS asks for each permission through its own framework (`AVCaptureDevice.requestAccess`, `UNUserNotificationCenter.requestAuthorization`, …), and a plugin calls those itself |
| `MessageReader.kt`, `MessageWriter.kt` | `MessageReader.swift`, `MessageWriter.swift` (the codec's Swift twin) |
| `PluginBridge.kt` | `PluginBridge.swift` |
| `HostActivity.plugins` | `HostSceneDelegate.plugins: [Plugin]` |

**Threads** (as Kotlin): one pump `Thread` ("plugin-pump") blocks in `framebind_plugin_wait` and hands each message to its plugin: `runsOnMain` plugins on `DispatchQueue.main`, others on one serial `DispatchQueue` ("framebind.plugin.background"), in order. Every time the wait returns a message, one `framebind_plugin_deliver` is posted to the main queue (Rust may have answered a call itself), and one more each time `framebind_plugin_reply` or `framebind_plugin_event` returns true.

**Limits:** `maxMessage` checked as in Kotlin: a call over it is answered `REPLY_TOO_LARGE` without reaching the plugin, a reply over it becomes `REPLY_TOO_LARGE`, an event over it is dropped. It must equal the Rust `Channel::max_message`. Statuses are the same numbers (`REPLY_OK` 0 … `REPLY_TOO_LARGE` 6).

**Payload wiping:** payloads are `[UInt8]`. For a `sensitive` plugin, the bridge zeroes every array it handed on (`withUnsafeMutableBytes` and `memset_s`), and Rust wipes its copies. Swift arrays are copy-on-write: a plugin that copies a sensitive array makes a copy the bridge cannot wipe; `Data` and `String` cannot be wiped reliably. The author's guide says so, as it says for Kotlin `String`s.

**The gate on shutdown:** replies and events pass an in-flight count; `shutdown()` (on `sceneDidDisconnect`, before `framebind_host_destroy`) closes the queue (`framebind_plugin_close`), joins the pump, waits for a running background call within a shared 2 s budget, calls `onDetach` on every plugin, and releases the handle (`framebind_plugin_release`) only when the pump ended and the count is 0. A plugin that throws (Swift `throws` from `onCall`) is answered with a plugin error, code −1, the error's type name as the message. Swift cannot catch a crash (a trap); a plugin that traps takes the app down, which the guide states.

**Tests on the Mac:** `swift test` runs the codec against `plugins/codec-vectors.txt` and the bridge against a fake native queue (the twins of Kotlin `CodecTest` and `PluginBridgeTest`); these need no UIKit, so they run on macOS without a Simulator.

### 10.2 The demo plugin's Swift half

`plugins/demo/ios` (Swift package `FramebindPluginDemo`, class `DemoPlugin`, channel `framebind.demo`), the twin of `DemoPlugin.kt`:

| Method or event | Swift |
| --- | --- |
| 1 `METHOD_DEVICE_INFO` | `model` (`utsname().machine`, for example "iPhone16,1"), `os_version` (`UIDevice.current.systemVersion`), `app_version` (`CFBundleShortVersionString`), each within `MAX_INFO_LEN` |
| 2 `METHOD_FAIL` | `call.error(code: 7, message: "demo failure")` |
| 3 `METHOD_SLOW` | reply after the given milliseconds (≤ `MAX_SLOW_MILLIS`) on a timer; `onCancel` stops it |
| event 1 `TICK` | a 1 s timer between `onListen` and `onUnlisten`, emitting the seconds as `u64` |

No permission, no usage description.

### 10.3 Registering a plugin

1. Add its Swift package to the app in `project.yml`.
2. List an instance in the app's `SceneDelegate.plugins`.
3. Add its Rust crate to the app crate's dependencies (`framebind-gallery-ios/Cargo.toml`).
Two plugins with one channel name, or an empty name, fail the start with the start-up error (as Kotlin's `IllegalStateException`).

### 10.4 The permission allowlist's iOS counterpart

Android merges plugin manifests and checks the merged permissions against the `permissions.allowlist` of the Android app (the `permission.*` keys of `framebind-app.properties` since part A, 2026-11-18). On iOS what grants access is:
- usage-description keys in `Info.plist` (`NSCameraUsageDescription`, `NSFaceIDUsageDescription`, …; without one, asking for that access crashes the app);
- entitlements (Keychain access groups, App Groups, push);
- `UIBackgroundModes`;
- privacy manifests (`PrivacyInfo.xcprivacy`): data collected and required-reason APIs used.

`ios/Gallery/permissions.allowlist` lists the allowed usage keys, entitlements and background modes (empty for the gallery). `scripts/check-ios-permissions.sh`, run by `build-ios.sh` after the Xcode build, reads the built app's `Info.plist` and its entitlements (`codesign -d --entitlements`) and fails, naming each, when one is not listed. Each plugin package ships its own `PrivacyInfo.xcprivacy` as a resource for the APIs its Swift code uses; the app's manifest covers the Rust code (§13.4).

## 11. Lifecycle and memory

### 11.1 Mapping

| Android (`HostActivity`) | iOS (`HostSceneDelegate`, `HostView`) |
| --- | --- |
| `onCreate`: load library, `nativeCreate`, view, take surface, insets, config, power saving, plugins | `scene(_:willConnectTo:options:)`: discover fonts, `framebind_host_create`, check the ABI version, make the window and views, send config, insets, power saving, Reduce Motion, start plugins |
| `surfaceCreated` / `surfaceChanged` | `HostView.didMoveToWindow` + `layoutSubviews` with a non-zero size: `framebind_host_attach_layer`, later `framebind_host_resize` |
| `onStart` | `sceneWillEnterForeground`: `framebind_host_foreground(true)`, power saving re-read, plugins' `onForeground(true)` |
| `onResume` | `sceneDidBecomeActive`: attach the layer again if its renderer stopped or did not start; remove the privacy cover (§12.1). The fresh layer and the attach came before, in `sceneWillEnterForeground` |
| `onPause`, focus loss | `sceneWillResignActive`: cancel touches; show the privacy cover (§12) |
| `onStop` | `sceneDidEnterBackground`: `framebind_host_enter_background`, one call that does in this order: (1) the frame with a shown password masked, (2) the wipe and the purge, (3) a wait of at most 1 s for both, (4) the layer let go (the render thread drops the Metal backend; no GPU work after this). The privacy cover (§12.1) is up before it (changed 2026-12-26, below) |
| `surfaceDestroyed` | the layer detach in step (4) |
| `onTrimMemory(level)` | `UIApplication.didReceiveMemoryWarningNotification` → `framebind_host_trim_memory` (clears text caches and spare scenes, as `RUNNING_LOW`) |
| `onDestroy` | `sceneDidDisconnect`: plugins shut down, then `framebind_host_destroy` |
| `onConfigurationChanged` | trait changes and the notifications in §7 |
| `onSaveInstanceState` (only the graphics-failure flag) | nothing kept; a renderer failure shows the start-up message view instead of the host view |

GPU work in the background is not permitted on iOS: command buffers committed after the app went to the background fail. So the backend is gone before `sceneDidEnterBackground` returns.

**Changed 2026-12-26 ([D-IOS-24](../decisions.md#d-ios-24)).** This design first detached the layer and then called `framebind_host_foreground(false)`. The order above draws the masked frame while the system still allows it. The privacy cover of section 12.1 is built, as a window of its own. It goes when the scene is active again: the return first puts a fresh Metal layer in the old one's place, so no old picture is left under it, and no frame is waited for. The "≤ 500 ms" of this section's first version is gone. The plugins' `onForeground(false)` and the removal of `HostView` from the window are not built.

### 11.2 Memory

- **Foreground:** as on Android; numbers wait for a device (§14.4).
- **Memory warnings:** `didReceiveMemoryWarningNotification` clears the text caches (`App::clear_text_caches` wipes them) and the spare scenes. Merely leaving the screen keeps them, so a return lays out nothing again.
- **Background memory on iOS:** a backgrounded app is suspended within seconds and keeps its memory until the system needs it; then jetsam ends it without warning, picking apps by priority and footprint. A smaller footprint makes an early kill less likely. The host lowers it on background by dropping the Metal backend (pipelines, ring, atlas textures, staging) and letting the drawable pool go (§3.5). Text caches stay unless a memory warning came.
- **What "background memory" means here:** `phys_footprint` of the suspended process (Xcode's memory report, or `task_info` with `TASK_VM_INFO` in a debug build). The Android figure it compares with is background total PSS (69 MB for the gallery).
- `os_proc_available_memory()` (iOS 13) can go into a debug stats line later; not used for decisions.

### 11.3 State restoration

None, as on Android. A process ended in the background starts fresh on the home screen. UIKit's state restoration (`NSUserActivity`, `stateRestorationActivity`) is not used: the framework has no saved-state API, and for Memento a fresh start behind the lock is the secure default.

## 12. Security

### 12.1 The app switcher and screenshots

There is no `FLAG_SECURE` on iOS.

**What is done:**
1. **The privacy cover** (built 2026-12-26, [D-IOS-24](../decisions.md#d-ios-24): an opaque window of its own above alerts, not a view above `HostView`; no app symbol; off when the scene is active, on a fresh layer; an app that turned it off has it in the background when a secret is on the page; the Catalyst check below is not built, as Catalyst has no cover). On `sceneWillResignActive`, `PrivacyCover` adds a full-screen opaque view (the page's background colour, no content, an optional app symbol) above `HostView`. iOS takes the app-switcher snapshot after the app moves to the background, so the snapshot shows the cover. It is also added again in `sceneDidEnterBackground`, because `willResignActive` is reported to come late or not at all in some swipes to the switcher. It is removed on `sceneDidBecomeActive` after the first new frame is presented. The cover is a `UIView` with a `backgroundColor` only (no bitmap, §3.5). Snapshot tests: a check under Mac Catalyst that moves the scene to the background and finds the cover in the view tree; the real switcher picture is a device check.
2. **Capture detection** (built 2026-12-27, [D-IOS-25](../decisions.md#d-ios-25), and changed there: by the maintainer's decision only secrets are hidden by default, not the whole app; the cover is the developer's choice). iOS 16: `UIScreen.isCaptured` and `UIScreen.capturedDidChangeNotification`; iOS 17 and later: `traitCollection.sceneCaptureState` (the SDK of the Xcode 27 beta marks `isCaptured` as `API_TO_BE_DEPRECATED`, with no version). While captured (screen recording, AirPlay or wired mirroring, QuickTime), the cover is shown. Detection is best effort: developers report missed cases (recording already running at launch on an iOS 18 beta, Live Activities) and `sceneCaptureState` does not say which kind of capture it is.
3. **Screenshot notice.** `UIApplication.userDidTakeScreenshotNotification` fires after a screenshot was taken. It cannot prevent it. The host forwards it to the app as an event later (no `framebind-core` API yet; not in this spec's scope beyond logging `warning=Screenshot`).

**What cannot be prevented:** user screenshots (only detected afterwards); a screenshot or recording that capture detection misses; a second device's camera; the system's own screen recording on a supervised device. The undocumented trick of placing content inside a secure `UITextField`'s layer is not used: it relies on private behaviour and could break or fail App Review (guideline 2.5.1: public APIs only).

### 12.2 Secure text entry and the keyboard

- `isSecureTextEntry` for masked secrets (§6.4); suggestions, smart punctuation and inline predictions off for every secret.
- Third-party keyboards can log keystrokes. iOS uses the system keyboard for secure fields (**to verify** for a custom `UITextInput`). An app may refuse all third-party keyboards with `application(_:shouldAllowExtensionPointIdentifier:)` returning false for `.keyboard`. The host offers this as `HostSceneDelegate.allowsThirdPartyKeyboards` (default true for the framework); the Memento app is expected to set it false.
- A revealed password is masked again on background (`Env::foreground`), on a press outside, and on focus loss, as on Android.

### 12.3 Pasteboard

`.localOnly` (no Universal Clipboard) and `.expirationDate` (60 s, enforced by iOS) for sensitive copies; clear-if-ours by `changeCount`; the pasteboard is read only for a Paste request (§6.7).

### 12.4 Keys and storage

The host persists nothing. Keys go to the Keychain only through a plugin (milestone 1d's secure-storage plugin gets an iOS half: `kSecAttrAccessibleWhenUnlockedThisDeviceOnly`, access control with `.biometryCurrentSet` for the sealed blob, the twin of the Android Keystore design in the parent spec §7.1). That plugin needs its own spec and the maintainer's approval (`CLAUDE.md` §3). Files an app writes later use `NSFileProtectionComplete`.

### 12.5 Logging

Rust logs kinds and numbers only (contract §15); Swift forwards them as public `Logger` text and logs nothing of its own. `print`, `NSLog` and `os_log` with private interpolation of user data are not used anywhere in the shell. A debug build's `Logger` lines appear in Console.app and `xcrun simctl spawn booted log stream --predicate 'subsystem == "dev.framebind.host"'`.

### 12.6 Accessibility exposure

iOS exposes the accessibility tree only to the system's assistive technologies (VoiceOver, Switch Control, Voice Control, Full Keyboard Access) and to development tools (XCUITest, Accessibility Inspector); there are no third-party accessibility services as on Android. A masked secret is bullets in the tree; a revealed one is read out, as `UITextField` does. Whether system features such as Siri's on-screen awareness read app content through the accessibility tree: **to verify**.

### 12.7 Threat model

| Data touched | Where it is | Protection | How it fails |
| --- | --- | --- | --- |
| Text the user types (a password among it) | Rust `EditBuffer` (wiped), Swift `String`s inside `UITextInput` calls (not wipable), the system keyboard process | strict decoding, Rust copies wiped, secrets answered as bullets, `isSecureTextEntry` | Swift `String` copies live until released; a third-party keyboard sees typed text unless refused (§12.2) |
| What the screen shows | drawables (GPU memory), the app-switcher snapshot | privacy cover before the snapshot; drawables dropped in the background; capture detection | user screenshots; capture detection misses; a cover that shows late (§12.1) |
| Clipboard copies of secrets | the system pasteboard | `.localOnly`, 60 s expiry, clear-if-ours | another app reading the pasteboard within 60 s (it triggers iOS's paste prompt for that app); the user pasting elsewhere |
| Glyph pixels (they reveal which characters were shown) | CPU atlas copies, staging buffers, GPU textures | wiped on eviction and on `clear_text_caches`, as on Android; GPU textures overwritten by later uploads | GPU memory freed without wiping when the backend is dropped (the same as Android) |
| Plugin payloads | Rust buffers, Swift `[UInt8]` | sensitive channels wiped on both sides; never logged | copies a plugin makes; `Data`/`String` in plugin code |
| Accessibility copies | `accesskit` tree, adapter, UIKit element objects | masked secrets are bullets; adapter dropped when VoiceOver turns off | a revealed password's text sits in UIKit objects while revealed (same as Android) |
| Font file paths | Swift → Rust at start | allowlisted directories only; no listing of directories | none expected |
| Logs | the unified log | kinds and numbers only | a future log line that includes user text: caught by review and the logging tests |

Not protected: a jailbroken device, a debugger attached to a development build, a compromised OS.

## 13. Distribution and tooling

### 13.1 Tools

- **Xcode 27** (requires macOS 26.6 or later on Apple silicon; the maintainer's Mac runs macOS 27.2 on arm64). Its SDKs are iOS 27; it accepts deployment targets from iOS 15, so iOS 16 is fine.
- **The Metal toolchain** is a separate Xcode component since Xcode 26: `xcodebuild -downloadComponent metalToolchain`.
- **No Simulator runtime** (§1.2). Xcode 27 debugs iOS 17 and later on devices, per secondary sources (**needs a device**). Until an iOS 16 device can be used, the iOS 16 floor is held by the compiler: Swift refuses an API newer than the deployment target outside `if #available`, and the Rust side calls no Apple API newer than iOS 16 without a run-time check. An iOS 16 run waits for a device or an older Xcode.
- **XcodeGen** (decision 4), pinned, development only.
- `rustup target add aarch64-apple-ios aarch64-apple-ios-macabi` (through `rust-toolchain.toml`). For Catalyst, `swiftc` needs the `System/iOSSupport` search paths for UIKit.

### 13.2 Signing with no paid account

- Catalyst builds run with ad-hoc signing (`codesign --force --sign -`); the bindings experiment's Catalyst app started with no signing or entitlement refusal.
- `build-ios.sh debug --catalyst` builds the Catalyst app and runs it on the Mac; `build-ios.sh` without it builds and links for `aarch64-apple-ios` (which cannot run until a device exists).

### 13.3 When a device and an account exist

- **A free Apple ID** (Personal Team) can already run the app on the maintainer's own iPhone: profiles last 7 days, at most 3 apps per device, no paid capabilities (no push, no App Groups). Enough for every device measurement in §14.4.
- **The paid Apple Developer Program** ($99 a year) adds TestFlight and the App Store, year-long profiles, and capabilities.
- Then: a `release` archive (`xcodebuild archive`, `-exportArchive` with app thinning) gives the per-device size; `scripts/measure-ios.sh` (new) reads the `frames=` lines with `log stream` on the device and records memory from Xcode's report.

### 13.4 App Store review points that shape the design

| Rule | Effect on this design |
| --- | --- |
| Public APIs only (guideline 2.5.1) | no private selectors, no secure-text-field layer trick, CoreText's public URL attribute only |
| Apps must be built with Xcode 26 or later and an iOS 26 SDK (since 2026-04-28) | Xcode 27 meets it |
| Required-reason APIs: since 2026-01-31 uploads must declare approved reasons for listed APIs, in code from SDKs too | five categories: file timestamp (the `stat` family and others), system boot time (`mach_absolute_time`, `systemUptime`), disk space, active keyboards, user defaults. Rust's `std` may call some of them (`std::fs::metadata` → `stat`/`fstat`; `Instant` → `mach_absolute_time` or `clock_gettime`: **to verify** which). `build-ios.sh` lists the undefined symbols of the Rust archive (`nm -u`) against the listed APIs and fails on one the app's `PrivacyInfo.xcprivacy` does not declare. Likely declarations: system boot time with reason 35F9.1 (elapsed time between in-app events); file timestamp only if `stat` stays, and which reason fits reading system font files is unclear (**to verify**), hence §8.1 avoids `stat` on iOS |
| Privacy manifest for the app and each plugin package | `ios/Gallery/PrivacyInfo.xcprivacy` (no tracking, no data collected, the API declarations above); one per plugin package |
| Usage descriptions for any protected resource | none for the gallery; the allowlist check (§10.4) |
| Export compliance (`ITSAppUsesNonExemptEncryption`) | false for the gallery; the Memento app uses encryption and needs its own answer |
| Minimum functionality, no downloaded code | the app ships all its code; no shader compiler, no interpreter |

## 14. Testing and verification

### Ways to run iOS code on this Mac (found 2026-11-15)

The bindings experiment ([`2026-11-15-apple-bindings-experiment.md`](2026-11-15-apple-bindings-experiment.md), "Running iOS code on this Mac") found three ways. Full Xcode 27.0 is installed as `Xcode-beta.app` and is used per command through `DEVELOPER_DIR`, without changing system settings. It has the iPhoneOS 27.0 SDK and `iPhoneSimulator.platform`, but no Simulator runtime (`simctl list runtimes` is empty). Both binding variants built static libraries and executables that link for `aarch64-apple-ios`; iOS executables cannot run on macOS, so none was run. Mac Catalyst (`aarch64-apple-ios-macabi`) builds with the Command Line Tools alone (`swiftc` needs the `System/iOSSupport` search paths for UIKit), and ran the Metal test and a UIKit window whose `CAMetalLayer` Rust drew into; the first frame was presented. PlayCover 3.1.0 is installed but was not tested.

| Way | What it needs on this Mac today | What it can prove | What it cannot prove |
| --- | --- | --- | --- |
| Mac Catalyst | Works now: `rustup target add aarch64-apple-ios-macabi`, the Command Line Tools, `swiftc` with the `iOSSupport` paths, ad-hoc signing. No download. | UIKit scene and view lifecycle, the `CAMetalLayer` setup and present path, the Swift-to-Rust C interface, Metal pipelines and shaders, pixel-exact off-screen tests, leaks | Touch hardware and gestures (the mouse and trackpad stand in), the iPhone GPU (M4 here, not an A-series chip), iPhone memory accounting and jetsam limits, safe areas and the notch, the software keyboard (Catalyst uses the hardware keyboard, and `UITextInput` behaves differently), display rates, app suspension, the iOS sandbox, iOS VoiceOver |
| Real iOS build through PlayCover | `aarch64-apple-ios` builds and links with `DEVELOPER_DIR`; PlayCover 3.1.0 is installed but would need an `.ipa` package and signing | **Not tested.** It would run the real iOS binary on this Mac | Same hardware limits as Catalyst; also unknown how faithfully it reproduces iOS |
| iOS Simulator | Xcode-beta has `iPhoneSimulator.platform`, but no runtime is installed (`simctl list runtimes` is empty). A runtime is a download of several GB (not measured); this disk had 7 to 11 GB free during the experiment | Phone screen sizes and safe areas, the software keyboard, `UITextInput`, the scene lifecycle on iOS, XCUITest and accessibility queries | Real touch hardware, the device GPU and its limits, real memory pressure, device performance |

Also seen on Catalyst: `presentedTime` read 0.0 for every drawable, so there it cannot tell a presented frame from a dropped one; whether the same holds on an iPhone: **to verify** on a device.

**The verification route** (decided 2026-11-15, §1.2): no Simulator runtime is installed.

- **Mac Catalyst** is the daily check for the Metal backend, the Rust side of the host and the Swift shell: it runs here with no download and gives pixel-exact checks of real Metal and `CAMetalLayer` code. The VoiceOver experiment ([`2026-11-15-voiceover-adapter-experiment.md`](2026-11-15-voiceover-adapter-experiment.md)) also used it to walk the UIKit accessibility hierarchy in process.
- A **compile and link check for `aarch64-apple-ios`** (with Xcode, through `DEVELOPER_DIR`) on every change, so code that only builds on Catalyst cannot hide.
- What Catalyst cannot prove (the table's last column: the software keyboard and `UITextInput` as on a phone, iOS system fonts and emoji, real touch, safe areas and Dynamic Type as on a phone, display rates, app suspension, the sandbox, VoiceOver itself, device memory and performance) waits for a **real iPhone**. It is not sent to a Simulator.
- PlayCover is installed and untested; it is not part of the route.
- Catalyst-only code stays behind `cfg(target_env = "macabi")`, so it never ships in the iPhone build.

The Simulator row in the table above records what a Simulator would offer; none is used.

### 14.1 On the Mac (`cargo test`, `swift test`, cross-target lint)

- `cargo test --workspace`: `framebind-host` (the moved Android tests, unchanged), `framebind-ios` (its logic compiled for macOS: the C ABI functions called directly from tests, the twins of `host.rs`'s tests in contract §17, the header test of §2.5), `framebind-render` (Metal backend tests on the Mac's GPU: every primitive kind drawn offscreen and read back; pipelines built from the MSL; the `MetalLoop` logic with a fake), `framebind-text` (the new chain constructor, PostScript-name face selection), `framebind-core` (the new queries and `Env` values, idle and allocation tests).
- `swift test` in `ios/FramebindHost` and `plugins/demo/ios`: codec vectors, plugin bridge with a fake native queue, position and range arithmetic of `UITextInput`, trait mapping from `InputConfig` (UIKit-free parts only).
- `cargo clippy --target aarch64-apple-ios -p framebind-ios -p framebind-render -p framebind-gallery-ios --all-targets -- -D warnings` (with `DEVELOPER_DIR` set to the installed Xcode, for the iOS SDK) and the same with `--target aarch64-apple-ios-macabi` (Command Line Tools) compile the `cfg(target_os = "ios")` code. This is the iOS twin of the NDK clippy line.
- Allocation counting: the counting allocator (`framebind-render/src/alloc_count.rs`, `test_support.rs`: `heap`) runs the steady-frame tests with the Metal backend on the Mac: zero heap operations per steady frame on the UI thread and the render thread.

### 14.2 Through Mac Catalyst

- The gallery as a Catalyst app: launch, the first frame presented into the `CAMetalLayer`, every page reached with the mouse and trackpad standing in for touch, the demo plugin's page (the Swift-to-Rust C interface), the scene's lifecycle.
- The accessibility walk of §9.5 item 2, on every gallery page.
- Idle check: after the home screen settles, the `frames=` line stops and the process's CPU time stays flat for 20 s (`ps -o time` on the Catalyst process).
- Golden images (§14.3) of the Catalyst output; `leaks` on a run.
- Catalyst runs on the Mac's GPU (an M4, not an A-series chip), and its timing, memory and power are the Mac's, not an iPhone's. No performance or memory number from Catalyst is recorded as a result.

### 14.3 Pixel parity with Android

1. A fixed test scene (a gallery page with every primitive kind, grey text, colour emoji, a canvas) is captured once on the Android test phone with a screenshots-allowed build (decision 8), at a known size and scale.
2. The same scene is drawn by the Metal backend offscreen on the Mac at the same size.
3. A test compares them with a tolerance (per channel ≤ 2 of 255 on at least 99.9% of pixels; anti-aliased edges of signed-distance shapes and glyph rasters may differ by a little between GPUs). Text and emoji regions are compared only where the same font files can be used on both (the test scene uses a font from the repository's test fixtures, not the system's).
4. Later Metal changes compare against Metal's own accepted goldens.

### 14.4 Measurements that wait for a real iPhone

Each is the twin of an Android figure in `docs/status.md`:
1. Frame times on the List page fling: `frames=` (120 on ProMotion), `ui_avg_us`, `ui_p99_us`, `render_avg_us`.
2. Memory: just launched, settled, and in the background (`phys_footprint`), against a native UIKit list (`UITableView`, 10,000 two-line rows), a SwiftUI `List`, and a Flutter list, measured the same way.
3. GPU and drawable memory with `maximumDrawableCount` 2 and 3; whether 2 holds 120 Hz.
4. CPU while flinging and at rest (0 expected).
5. Battery: Xcode's energy report or MetricKit, one minute of flinging and one minute idle, against the native list.
6. The panel's refresh rate with only the spinner, only the bar, and at rest, with and without the frame-rate hint (§4.4), and with Low Power Mode.
7. App size for one device (thinned IPA).
8. Typing: Japanese kana and romaji, Chinese pinyin, Korean, emoji, dictation, autocorrection, a hardware keyboard, the candidate bar's position.
9. Secure entry: the QuickType bar is hidden and third-party keyboards are replaced for a custom `UITextInput`.
10. The real app-switcher picture, screen recording and mirroring detection, the screenshot notice.
11. Opening and mapping system font files from the sandbox on a device; the emoji font's size.
12. Touch timing: event times against display-link times on a device clock.

### 14.5 The conformance checklist

The iOS host is done when every line of contract §18 is ticked, with the evidence (test name, or Catalyst check, or "waits for a device") written next to it in the milestone plan's execution notes.

## 15. What changes in the existing crates

Every change below must not change Android behaviour: the Android tests, the NDK clippy line, `scripts/build-android.sh debug` and the Kotlin tests pass unchanged, and the next device session confirms `frames=120` and the memory figures (`AGENTS.md`, "Verify a change").

### 15.1 Moved out of `framebind-android` into `framebind-host` (decision 1)

| What | From | Why |
| --- | --- | --- |
| `AppConfig` | `framebind-android/src/app_config.rs` (the `app!` macro stays per platform) | both hosts build apps from it |
| `Host` core: frame, stats, fonts owed, Env setters, pointer, back, keyboard requests, plugins, trim | `host.rs` (`Host` minus its `A11y` field and the dead-key fields) | platform-neutral already; Android's `Host` becomes a wrapper holding the core, its `A11y` and `DeadKeys` |
| `touch_time`, `back_event`, `color_emoji`, `is_dark`, `stats_text`, `init_guarded`, `Log` | `host.rs` | shared rules |
| `RenderThread`, `FrameProgress`, `LogSink` | `render_thread.rs` (its `impl RenderBackend for VulkanBackend` moves to `framebind-render`) | backend-neutral |
| `StatsWindow` | `statistics.rs` | shared |
| `SurfaceSlot`, `SurfaceWindow` | `surface.rs` | generic already |
| the plugin queue (`AndroidNative` renamed, for example `QueueNative`), `encode`, `call_id`, `reply_result`, `REPLY_*`, `MAX_QUEUED`, `MAX_ERROR_MESSAGE_CHARS` | `plugin_native.rs` | the same wire format serves Swift |
| `MappedFile`, `map_font` | `mapped_file.rs`, `mapped_file/mmap.rs` | iOS maps fonts too; the allowlist becomes per platform |
| `decode_utf16`, `MAX_JNI_UNITS` (renamed `MAX_TEXT_UNITS`) | `ime.rs` | strict UTF-16 for both |

Android keeps: `lib.rs` (JNI), `accessibility.rs`, `ime.rs` (key codes, `EditorInfo`, op codes, dead keys), `system_fonts.rs`, `logcat.rs`. The move is mechanical; tests move with their code.

### 15.2 Additive changes in framework crates

| Crate and file | Change | Reason | Android |
| --- | --- | --- | --- |
| `framebind-core/src/text_input.rs` | `ImeText::Range { start, end }` | `UITextInput.text(in:)` asks for any range | unused; no change |
| `framebind-core/src/app.rs` | `App::ime_rect(start, end) -> Option<[f32; 4]>` (window px) and `App::ime_offset_at(x_px, y_px) -> Option<usize>`, from the last painted `Editable` (`editable.rs`: `Painted`, `EditGeometry`) | `firstRect`, `caretRect`, `closestPosition`; the candidate bar | can feed `CursorAnchorInfo` later |
| `framebind-core/src/view.rs`, `app.rs` | `Env::reduce_motion: Signal<bool>`, `App::set_reduce_motion` | Reduce Motion; backlog item "the system's remove-animations setting" | Android host sends `ValueAnimator.areAnimatorsEnabled()` in its own change |
| `framebind-core/src/app.rs`, `animation.rs` | `App::content_rate() -> ContentRate { Rest, Full, Steps(hz) }` | roadmap item 11; iOS `preferredFrameRateRange` | Android's surface frame-rate call, item 11's own plan |
| `framebind-core/src/view.rs`, `framebind-widgets/src/scroll.rs` | a host-set fling curve (`Env` value, default Android's spline) and the iOS decay | decision 5 | default unchanged; its tests unchanged |
| `framebind-text/src/fallback.rs` | `FontCollection::from_chain(primary, fallbacks, load)`; `from_fonts_xml` becomes a caller of it | iOS has no `fonts.xml` | same chain, same tests |
| `framebind-text/src/font.rs` | open a collection's face by PostScript name | CoreText gives names, not indices | unused |
| `framebind-text/src/weight.rs` | set `opsz` to the size in points when a face has the axis | SF Pro's optical sizes | Roboto Flex-style faces benefit; a test pins that faces without `opsz` are unchanged |
| `framebind-text/src/layout.rs` | colour atlas maximum per platform (2048 on Apple, after a device measurement) | `sbix` emoji at 3× | 1024 kept |
| `framebind-render` | features and modules of §3.1; `common.wgsl` `CLIP_Y`; `build.rs` MSL and `metallib`; naga `msl-out` feature (Apple targets; today only `wgsl-in` and `spv-out` are on) | the Metal backend | SPIR-V results identical (golden test) |
| `framebind-render/src/backend.rs` | `RenderBackend` moves here; `RenderError::Device` doc reworded | both backends | none |
| workspace `Cargo.toml` | members `framebind-host`, `framebind-ios`, `framebind-gallery-ios`; `[profile.ios-dev]`; Apple-only dependencies (decision 2: the `objc2` 0.6 family), `accesskit_ios =0.2.2` (decision 3, which brings the `objc2` 0.5 family: `objc2` 0.5, `objc-sys`, `objc2-foundation` 0.2, `objc2-ui-kit` 0.2), all under `cfg(target_vendor = "apple")` and kept out of the Android tree by the per-target check | — | none |
| `rust-toolchain.toml` | targets `aarch64-apple-ios`, `aarch64-apple-ios-macabi` | — | none |
| `deny.toml` | nothing new expected: the new licences are MIT or include MIT (the allow list has `MIT`, `Apache-2.0`, `Zlib`) | — | — |

Each public-API change regenerates `docs/public-api/*.txt` (`AGENTS.md` rule 12).

### 15.3 What in `framebind-render` is Vulkan-specific today, and where it goes

Covered in §3.1's tables. In short: `ring.rs`, `upload_plan.rs`, `warnings.rs` and `Kept` move to a shared module unchanged; the instance layouts become neutral; `RenderBackend` moves into `backend.rs`; everything else under `vulkan/` stays Vulkan's.

### 15.4 The three Android pieces left in framework crates

| Piece | This spec |
| --- | --- |
| `framebind-text/src/fonts_xml.rs` and `FontCollection::from_fonts_xml` | The generic `from_chain` is added (§15.2). The parser itself moves to `framebind-android` at the open-source split, as already planned; iOS does not need the move, only the generic constructor. |
| `VulkanBackend::new_android` (`framebind-render/src/vulkan/mod.rs`, its `cfg(target_os = "android")` block) | Stays. `ash` becomes `cfg(not(target_os = "ios"))`, so iOS builds never compile it (the macOS app's build must exclude it later too). Moving it to `framebind-android` stays an open-source-split task. |
| The fling copied from Android's `OverScroller` (`framebind-widgets/src/scroll.rs`, `scroll/tests.rs`) | Becomes one of two curves the host picks (decision 5). |

Other Android assumptions found (contract §20): `key_command`'s Ctrl shortcuts (handled by the iOS host's key mapping, §5.2); `ImeEdit`'s Android cursor semantics (mapped in §6.2); the Android-style text menu, handles and 500 ms caret blink (`field_menu.rs`, `field.rs`: `BLINK_MS`) (left as they are: a per-platform look is a later widget task, R8).

## 16. Milestones

Each milestone gets a plan in `docs/plans/`, follows `AGENTS.md`'s verification list plus the iOS checks of §14, and records "Execution notes".

| # | Delivers | Done when |
| --- | --- | --- |
| I0 | Prerequisites (Xcode 27 is installed as `Xcode-beta.app`; check the Metal toolchain component; XcodeGen, decision 4; no Simulator runtime) and the shared host crate (decision 1) | `framebind-host` exists; `framebind-android` uses it; every Android check in `AGENTS.md` passes unchanged; the NDK clippy line passes; the diff moves code without changing it except paths and names |
| I1 | The Metal backend on the Mac: `metal/` module, MSL and `metallib` from `build.rs`, the `CLIP_Y` change, neutral instance layouts | `cargo test -p framebind-render` on the Mac draws each primitive kind offscreen with Metal and matches its expected pixels; pipelines build from the MSL; the steady-frame allocation test passes on the render thread; Android's goldens unchanged |
| I2 | A first frame through Mac Catalyst: `framebind-ios`, `framebind-gallery-ios`, the C ABI with its header test, `build-ios.sh`, the Swift package and app, primary system font through CoreText | the gallery's home screen shows through Mac Catalyst (with macOS's fonts through CoreText); the `aarch64-apple-ios` build links; `nm` checks pass; the log shows `fonts=…` and `metal=…`; a missing `app!` fails the link. Waits for a device: the iOS system font and the first frame on an iPhone |
| I3 | Frames and surface: `FrameDriver`, deadlines, resize and rotation, stale redraws, first-frame cover | through Mac Catalyst, the idle check of §14.2 passes (no `frames=` line and flat CPU for 20 s at rest), a spinner page steps 8 times a second, and a window resize redraws at the new size; host tests for deadlines pass. Waits for a device: display rates, rotation and frame pacing on an iPhone |
| I4 | Touch, scrolling and Back | through Mac Catalyst, with the mouse and trackpad standing in for touch, the List page scrolls and pages open and close; the touch tests of contract §17 item 7 pass on the Mac; the iOS fling curve (decision 5) has its tests. Waits for a device: real touch and gestures, the edge swipe |
| I5 | Host state | the twins of `host_feeds_the_app_env` pass on the Mac; the Catalyst app runs the host's settings path in its UIKit scene. Waits for a device: dark mode, Dynamic Type, Bold Text, Low Power Mode, Reduce Motion and safe-area changes reaching the app as on a phone |
| I6 | Text input and clipboard: `KeyInputView`, the new `framebind-core` queries, traits, secure entry, keyboard insets, hardware keys, the pasteboard | on the Mac: the secret round-trip test passes, the new `framebind-core` queries have their tests, and `swift test` covers the `UITextInput` position and range arithmetic and the trait mapping. Waits for a device: the software keyboard and `UITextInput` as on a phone (Catalyst uses the hardware keyboard, and `UITextInput` behaves differently there), typing, selection, marked text and the candidate bar, Return actions, secure entry, password reveal and mask, copy, sensitive copy, cut and paste, the caret above the keyboard |
| I7 | Fonts complete: cascade list, mapping allowlist, collections by PostScript name, emoji | on the Mac: the chain constructor and PostScript-name tests pass, fallbacks are read on the worker, and no font is read onto the heap except the documented fallback. Waits for a device: iOS system fonts and emoji: the Text page with Japanese, Chinese, Korean and colour emoji, the mapping allowlist, sandbox access |
| I8 | Plugins: the Swift bridge, the demo plugin, the allowlist and privacy checks | through Mac Catalyst, the Plugins page shows device info, the failure, a cancelled slow call and ticks; `swift test` passes the codec vectors and the bridge tests; the allowlist check fails a build with an unlisted usage key |
| I9 | VoiceOver: `accesskit_ios` with the glue fix (decision 3) | through Mac Catalyst, the in-process accessibility walk of §9.5 matches the expected dump on every gallery page (list rows reachable inside scroll views); a masked secret's value is bullets and no secret is in any property or notification; announcements are posted; the Rust glue tests pass; upstream issues are opened for the gaps and the `objc2` 0.6 move. Waits for a device: what VoiceOver says, whether it lands on the zero-size announcements, whether it reads the dialog's title |
| I10 | Lifecycle and security: privacy cover, capture detection, background GPU release, memory warnings, third-party keyboard switch | through Mac Catalyst, the scene's background and foreground show the cover and mask the password, and no Metal error appears in the log after backgrounding; the memory-warning path is tested on the Mac by calling it directly. Waits for a device: app suspension, real memory warnings and jetsam, capture detection, the third-party keyboard switch |
| I11 | The gallery complete and the checklist | every line of contract §18 ticked with its evidence or "waits for a device"; docs updated (`architecture.md`, `status.md`, `README.md`, a `docs/reference/framebind-ios.md`, the plugin guide's Swift half) |
| I12 (with a device) | The measurements of §14.4 | numbers recorded in `docs/status.md` next to Android's, with the comparisons |

I1 and the Swift-only parts of I8 (codec, bridge) can run in parallel with I0. Fonts in I2 are the primary font only; I7 completes them.

## 17. Risks and open questions

**Added 2026-11-20 (D-IOS-17).** The look on iOS is reached in three steps: the system's own navigation bar, tab bar and sheets around Framebind's content; then an Apple-style theme for Framebind's own widgets; then an own blur and refraction pass only if the first two are not enough. This design does not cover them: step 1 adds a native-chrome API to the host contract and insets to the core, and is designed with milestone I2 to I5.

| # | Risk or question | Recommendation |
| --- | --- | --- |
| R1 | System font files may not be openable from the sandbox on a device, or only some of them | Test on the first device (Catalyst sees macOS's fonts, not iOS's). Fallback: the primary font from CoreText tables (§8.1); fallbacks that fail are skipped and logged. If emoji cannot be opened, colour emoji need a different path (rendering through CoreText into the atlas, a much larger change: decide only with evidence) |
| R2 | `isSecureTextEntry` may not give a custom `UITextInput` the full secure-keyboard behaviour | Check in I6. If not, the Memento app refuses third-party keyboards app-wide (§12.2), which closes the main risk |
| R3 | Two drawables may not hold 120 Hz | Measure on a device (§14.4 item 3). Use 3 if frames drop; the memory difference is one drawable |
| R4 | iOS 16 cannot be run with Xcode 27 | Hold the floor by compile-time availability checks; run iOS 16 on a device or older Xcode when available. Revisit raising the floor to 17 if a needed API is 17+ and 16's share is small at release time (maintainer's call then) |
| R5 | Two `objc2` versions in one build (`accesskit_ios` on 0.5, Metal on 0.6) | Measured by the VoiceOver experiment: about 3 to 5 KB. Accepted with decision 3; an upstream issue asks for the move to 0.6 (its pull request has waited 14 months) |
| R6 | The paste prompt annoys users of the framework's own menu | Accept now (decision 6); the system edit menu spec follows |
| R7 | The navigator's back animation is Android's predictive back, not iOS's interactive pop | A per-platform transition in `framebind-widgets` after I4, chosen by the same host-set platform value as the fling (decision 5) |
| R8 | Text field look (handles, menu, caret blink) is Android's | Accept for the host; a per-platform look is widget work, after the system edit menu decision. Since 2026-12-25 a plain caret has no handle on Apple systems (`Env::caret_handle`). Missing for what iOS users use in its place: a long press that moves the caret under a loupe (here it selects a word, and a drag after it extends the selection; past the text it places the caret, which a drag moves, with no loupe), a drag of the caret itself, a tap on the caret that opens the menu (here a long press or a double tap opens it), and the keyboard's trackpad (`UITextInput`'s floating cursor) |
| R9 | Colours may differ from Android (P3 panel, colour matching) | The golden test in I1/I3 and a device check; `colorspace` is the switch |
| R10 | SF Pro's optical size and tracking make text look slightly unlike native | The `opsz` change (§15.2); `trak` checked when rustybuzz support is known |
| R11 | Display-link and touch timestamps may not share a clock | Check in I3; if they differ, convert with one offset |
| R12 | Rust `std` uses required-reason APIs whose approved reasons do not fit | The `nm` check in `build-ios.sh` finds them; avoid the calls on iOS where possible (as `lseek` for file size); declare the rest |
| R13 | Capture detection misses some recordings | Documented limit (§12.1); nothing more can be done with public APIs |
| R14 | Catalyst's Metal (the Mac's M4) differs from a device's A-series GPU (features, precision, performance) | Treat Catalyst results as functional only; the goldens tolerate small GPU differences; device checks in I12 |
| R15 | `UIKeyCommand` repeat behaviour for navigation keys | Check in I6; fall back to a host-side repeat timer for arrows and Backspace if needed |
| R16 | The emoji atlas thrashes on emoji-heavy screens at 3× | Measure; raise the colour atlas maximum on Apple |
| R17 | Swift `String` and `[UInt8]` copies of secrets cannot all be wiped | Documented, as for Kotlin; keep secret text in Swift only for the duration of one call |
| R18 | No device means the performance target ("same as native or better") is unproven on iOS | Say so in `status.md`; plan I12 as soon as an iPhone is available; a free Apple ID suffices for it |
| R19 | What Mac Catalyst cannot prove (the software keyboard, iOS system fonts and emoji, real touch, safe areas and Dynamic Type as on a phone, device memory and performance) stays unverified until an iPhone exists; no Simulator is used (§1.2) | Decided 2026-11-15. Record each such item as "waits for a device" in the milestone plans; plan I12 and a device pass of I2 to I10 as soon as an iPhone is available |

## Pages used

Accessed 2026-11-15.

- Rust platform support, iOS targets and tiers: <https://doc.rust-lang.org/rustc/platform-support.html>, <https://doc.rust-lang.org/rustc/platform-support/apple-ios.html>, <https://doc.rust-lang.org/rustc/platform-support/aarch64-apple-ios-sim.html>
- XCFramework from Rust static libraries: <https://searchfox.org/mozilla-mobile/source/application-services/megazords/ios-rust/build-xcframework.sh>, <https://depasqualeorg.github.io/rust-for-swift-developers/interop-and-ffi/rust-on-apple-platforms>
- AccessKit repository (adapters listed, iOS adapter available): <https://github.com/AccessKit/accesskit>
- `accesskit_ios` documentation and versions: <https://docs.rs/accesskit_ios/0.2.2/accesskit_ios/>, <https://docs.rs/accesskit_ios/0.2.2/accesskit_ios/struct.Adapter.html>, crates.io API for `accesskit_ios` versions and dependencies
- NLnet, AccessKit iOS grant: <https://nlnet.nl/project/AccessKit-iOS/>
- crates.io API for `objc2`, `objc2-metal`, `objc2-quartz-core`, `objc2-ui-kit`, `objc2-core-text`, `metal` versions and licences
- naga 30 MSL backend: <https://docs.rs/naga/30.0.1/naga/back/msl/struct.Options.html>, <https://docs.rs/naga/30.0.1/naga/back/msl/struct.PipelineOptions.html>, <https://docs.rs/naga/30.0.1/naga/back/msl/struct.EntryPointResources.html>
- ProMotion and `CADisableMinimumFrameDurationOnPhone`: <https://developer.apple.com/forums/thread/761616>, <https://imore.com/apple-clears-120hz-iphone-13-pro-confusion-developers>, <https://api.flutter.dev/ios-embedder/vsync__waiter__ios_8h.html>
- `CAMetalLayer`: <https://developer.apple.com/documentation/quartzcore/cametallayer>, <https://developer.apple.com/documentation/quartzcore/cametallayer/colorspace>, <https://developer.apple.com/forums/thread/724223>
- Metal in the background: <https://developer.apple.com/documentation/metal/preparing-your-metal-app-to-run-in-the-background>, <https://developer.apple.com/forums/thread/691805>
- Metal toolchain as a separate Xcode component: <https://developer.apple.com/documentation/xcode/downloading-and-installing-additional-xcode-components>, <https://developer.apple.com/forums/thread/787221>
- Metal storage modes and Simulator reports: <https://developer.apple.com/documentation/metal/choosing-a-resource-storage-mode-for-apple-gpus>, <https://developer.apple.com/forums/thread/734753>
- Xcode 27 requirements and deployment targets (secondary): <https://blakecrosley.com/blog/xcode-27-release>, <https://macos-tahoe.com/blog/xcode-27-minimum-deployment-target-macos-12-ios-15-build-error-fix-2026/>, <https://developer.apple.com/documentation/xcode-release-notes/xcode-27_2-release-notes>
- App Store SDK minimum and required-reason deadline: <https://developer.apple.com/news/upcoming-requirements/>
- Required-reason APIs and privacy manifests: <https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api>, <https://developer.apple.com/documentation/bundleresources/privacy-manifest-files>, <https://learn.microsoft.com/dotnet/maui/ios/privacy-manifest>
- Screen capture: <https://developer.apple.com/documentation/uikit/uiscreen/iscaptured>, <https://developer.apple.com/forums/thread/762744>, <https://developer.apple.com/forums/thread/760859>, <https://developer.apple.com/forums/thread/824922>
- App-switcher snapshot: <https://developer.apple.com/documentation/uikit/preparing-your-ui-to-run-in-the-background>, <https://developer.apple.com/forums/thread/798618>, <https://developer.apple.com/library/ios/qa/qa1838/_index.html>
- `UITextInputTraits` and secure entry: <https://developer.apple.com/documentation/uikit/uitextinputtraits>, <https://developer.apple.com/documentation/uikit/uitextinputtraits/issecuretextentry>
- System font files and CoreText URLs: <https://developer.apple.com/documentation/coretext/kctfonturlattribute>, <https://docs.rs/crate/rust-fontconfig/4.4.11/source/src/mobile_ios.rs>, <https://developer.apple.com/forums/thread/744594>
- Pasteboard options and the iOS 16 paste prompt: <https://developer.apple.com/documentation/uikit/uipasteboard/optionskey>, <https://sarunw.com/posts/uipasteboard-privacy-change-ios16/>, <https://www.macrumors.com/2022/10/17/ios-16-1-paste-from-other-apps-settings/>
- `UIScrollView` deceleration rates: <https://medium.com/@esskeetit/scrolling-mechanics-of-uiscrollview-142adee1142c>
- Free and paid Apple developer accounts: <https://expo.dev/blog/apple-developer-program-explained-free-vs-paid>
