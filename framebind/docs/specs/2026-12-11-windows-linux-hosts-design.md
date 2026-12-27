# Windows and Linux desktop hosts (design)

**Date:** 2026-12-11 (written); 2026-12-11 (fix round after an independent review); 2026-12-12 (revised to the maintainer's answers).
**Status:** answered. The maintainer answered questions 1 to 46 on 2026-12-12; each is marked "Answered 2026-12-12" in place, and the body follows the answers where they differ from the recommendation (questions 14, 15, 32, 34, 35, 40 and 44). Two questions are new and open (47 and 48). The plan is [`../plans/2026-12-11-windows-linux-hosts.md`](../plans/2026-12-11-windows-linux-hosts.md).
**Surfaces:** new crates `crates/framebind-windows`, `crates/framebind-linux`, `crates/framebind-desktop` and `crates/framebind-gallery-desktop`; a Direct3D backend in `crates/framebind-render`; changes in `framebind-core`, `framebind-host`, `framebind-render` and `framebind-widgets`, all additive (section 20); new twins `benchmarks/windows-winui` and `benchmarks/linux-gtk`; new scripts; `rust-toolchain.toml`, `deny.toml` and `scripts/check-target-deps.sh` (each a question under rules 3 and 4).
**Decision labels (proposed):** D-DESKTOP-06 for the hosts' shape (crates, window layer, slices); D-RENDER-27 for the Direct3D backend and the choice of backend on Windows; D-TEST-14 for the twins' pages, measures and test machines. Already recorded on 2026-12-11: [D-RENDER-26](../decisions.md#d-render-26) (the `PlatformSurface` port, built) and [D-DESKTOP-05](../decisions.md#d-desktop-05) (Vulkan and Direct3D on Windows; the WinUI 3 and GTK 4 twins; the work in parallel with the release; the "?" recheck later).
**Read first:** [`../desktop-parity.md`](../desktop-parity.md) (§3 rows marked W/L, §6); [`2026-12-11-app-builder-essentials.md`](2026-12-11-app-builder-essentials.md) (lanes E5 and E10, which share `framebind-render` with this work); [`../host-contract.md`](../host-contract.md) (called "HC" below); [`2026-12-06-metal-window-design.md`](2026-12-06-metal-window-design.md) and [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) for the shape of a host slice; D-DESKTOP-01 to 04, D-RENDER-02, D-RENDER-05, D-RENDER-11, D-PLUGIN-15, D-SCOPE-11, D-IOS-07, D-IOS-18, D-IOS-20, D-IOS-21 and D-TEST-08 in [`../decisions.md`](../decisions.md).

Paths are relative to `framebind/`. A fact about this repository cites its file. An outside fact carries a link where its source was read for this document on 2026-12-11; "unchecked" marks a claim whose source was not read, and section 23 lists the claims a slice relies on. Platform API behaviour stated without a link (the meaning of a Win32 message, a Wayland request, an X11 extension or a D-Bus interface) comes from the platforms' public documentation and was not read again here: section 23, item 16, lists the references each slice reads before it builds on them. Crate facts (versions, licences, dates, minimum Rust versions, dependency lists) come from the crates.io API, read on 2026-12-11. Dependency counts are approximate: a script walked each crate's normal and build dependencies on crates.io with default features and the target's `cfg`, picking the newest matching version, which is not cargo's resolver; nothing was added to any manifest to count them.

## 1. Intent and the why

The maintainer started the Windows and Linux hosts on 2026-12-11 ([D-DESKTOP-04](../decisions.md#d-desktop-04)): Framebind runs as a desktop app on both, with a window, a GPU surface, mouse, keyboard, wheel and touchpad, the platform's input methods, the clipboard, accessibility, system fonts, DPI scaling, and the gallery. The work runs beside the Android 0.1.0 release, is not part of it, and does not wait for it.

The maintainer also decided on 2026-12-11, recorded as [D-DESKTOP-05](../decisions.md#d-desktop-05) (these are givens here, not questions):

1. Rule 17's native twins are **WinUI 3 in C#** (Windows App SDK) on Windows and **GTK 4 with libadwaita** on Linux.
2. **Windows renders with both** the existing Vulkan backend and a new Direct3D backend. This replaces D-DESKTOP-01's "Vulkan" for Windows. Which one is the default, how the host picks at start, and Direct3D 11 or 12 are laid out in section 6 with a recommendation; measurements decide later.
3. The work runs in parallel with the 0.1.0 release and is not paused.
4. The unconfirmed reference cells of [`desktop-capabilities.md`](../desktop-capabilities.md) are rechecked before the first desktop release.

Two more facts shape the order of work. Every framework plugin serves every platform, and on Windows and Linux a plugin's platform half is Rust in the plugin's own crate ([D-PLUGIN-19](../decisions.md#d-plugin-19)); the HTTPS plugin's desktop stack is this spec's to decide (section 15.2). And the same session that writes this spec owns release lanes E5 (images) and E10 (arcs, gradients, rotation, motion helpers), which change `framebind-render` beside this work ([`app-builder-essentials.md`](2026-12-11-app-builder-essentials.md) §3.2, D-SCOPE-27, D-SCOPE-28; section 21.5).

This document answers the 17 points of the handoff's step 2, each with its options, a recommendation and the reason, and every question of [`desktop-parity.md`](../desktop-parity.md) §6.2 (section 22 maps them). It changes no code.

## 2. Givens and constraints

1. **The surface port is built and committed** ([D-RENDER-26](../decisions.md#d-render-26), lane G, commit `8a15312d`). `framebind_render::vulkan::PlatformSurface` (`crates/framebind-render/src/vulkan/surface.rs`) is a `pub unsafe trait` with `instance_extensions(&self) -> &'static [&'static CStr]`, `region_origin(&self) -> RegionOrigin` (default `TopLeft`) and `unsafe fn create(&self, entry, instance) -> Result<vk::SurfaceKHR, vk::Result>`; `VulkanBackend::new(surface: &dyn PlatformSurface, size, config)` is an `unsafe fn` that borrows the surface while it starts and keeps only the region origin (`vulkan/mod.rs:279-330`). `ash` is re-exported as `framebind_render::vulkan::ash`. Android's implementation is `AndroidSurface` in `crates/framebind-android/src/vulkan_surface/mod.rs`. Every desktop surface in section 6.1 is written against that trait as it stands in the tree.
2. **File boundaries** (the handoff): no edit of `crates/framebind-text` until the font move (lane A) is committed; `crates/framebind-render` beyond lane G only after coordination; a new workspace member is a few added lines in `framebind/Cargo.toml` after a line in the release ledger; `mobile/` and `android/build-logic` are not this work's.
3. **Rules 3 and 4.** Every new dependency, tool, Rust target and build, CI or release change needs the maintainer's yes. This document proposes them; each is a numbered open question.
4. **D-SCOPE-11.** A crate one platform needs is declared for that platform's targets only. Every crate proposed here sits under a `[target.'cfg(...)'.dependencies]` table, and `scripts/check-target-deps.sh` gains the desktop targets (question 38).
5. **Locks.** A dependency added to a framework crate changes `framebind/Cargo.lock`, `fuzz/Cargo.lock` (when the crate is in the fuzz graph) and `mobile/Cargo.lock` (when `mobile/` depends on the crate). The new host crates are outside both graphs, so their dependencies touch `framebind/Cargo.lock` only. A dependency added to `framebind-render` or `framebind-host` (section 6.3) touches all three; that is part of each such question.
6. **Shared files with lanes E5 and E10.** Both change `framebind-render` (an image texture and its draw; arcs, paths, gradients, rotation), as the Direct3D backend (W1a) and the device ranking (L1) do. The essentials inventory asks for a written split of the files or for E5 and E10 to start after the desktop lane's first task (§3.2, "Order"; its decision 5). Section 21.5 gives the split and question 45 the order.
7. **No Windows machine today, and no Windows virtual machine** (the maintainer, 2026-12-12, question 40). The maintainer is getting a Windows PC and a Linux PC (question 35). Until the Windows PC arrives, Windows code is only type-checked on this Mac (`cargo clippy --target x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`); every Windows run, the FXC bytecode and the Narrator checks wait for it. Linux builds and tests run in the Podman container and the UTM Linux VM (section 19); every rule 17 measure waits for the physical machines.
8. **Threads.** The UI thread owns `App` (AGENTS.md guideline 26); the render thread owns the backend; a thread the host starts has a name, a bound and an end (guideline 29). On both desktops the UI thread is the thread that runs the window's event loop, which is the process's main thread.
9. **The pillars.** Security first: every security duty of HC §13 and §14 applies, and where an OS cannot meet one the limit is written down (section 14). Efficiency: no frame and no CPU at rest (rule 11, HC §3), measured on each OS.

## 3. Goals, non-goals, anti-goals

**Goals.** The gallery runs on Windows 10 version 1809 and later and on Windows 11 (x86_64 and ARM64; question 44 and section 14.11) and on Linux (Wayland and X11, x86_64 and ARM64) through every duty of HC §18's checklist; each host passes HC §17's tests without a device where the duty is platform-neutral; the twins measure the gallery against WinUI 3 and GTK 4 on the same pages, release against release.

**Non-goals for the first scope** (each a later slice or another item): multiple windows, owned and modal windows, frameless and transparent windows, backdrop materials (Mica, Acrylic), always on top, full screen, window geometry persistence, the monitor list, drag and drop between apps, rich clipboard formats and images and files, the Linux primary selection, a close request with veto, single instance, file and URL activation, custom cursor images, trackpad pinch, pen pressure, embedded native views, Snap, AppImage, deb and rpm, the Microsoft Store. The oldest Windows is Windows 10 version 1809 (question 44); on a build older than an API's minimum, the protection it gives runs as a logged, documented limit, never a refusal to start (section 14.11).

**Anti-goals.** No OpenGL backend (D-RENDER-05 stands); no `winit` or other cross-platform windowing layer unless the maintainer picks it in question 2; no second language in a host (the shells are Rust; the twins alone are C# and the GTK twin's language); no app logic in a platform callback; no user text in logs.

## 4. Crate layout (point 1)

### 4.1 Options

| Option | Crates | For | Against |
| --- | --- | --- | --- |
| A. One desktop crate | `framebind-desktop` with `windows/` and `linux/` modules under `cfg` | one `app!`, one crate to version | Windows and Linux share little platform code (Win32 messages against Wayland and X11 protocols); one crate holds two unrelated platform layers and their `unsafe`; its manifest carries two target tables that grow independently |
| B. One crate per OS | `framebind-windows`, `framebind-linux` | the shape of `framebind-android` and `framebind-apple` (one host crate per platform family); each crate's `unsafe` list (rule 9) names one OS | an app that ships on both writes two `app!` lines under `cfg` |
| C. One crate per OS and a facade | B, plus `framebind-desktop`: no platform code, target tables only, and the `app!` macro that names the OS crate for the target being built | one line for an app on every desktop; the OS crates stay separate | a fourth crate (small: a macro and re-exports) |

What both desktop hosts share and no phone host needs is platform-neutral logic: the vsync arming rule of section 6.6, the clipboard expiry policy of section 9, and the step from a window's DPI and pixel size to `App::set_viewport` (section 12). It goes into `framebind-host`, beside `HostCore`, where Android and Apple could use it too, as D-IOS-07 asks of shared host logic. The mapping from a key to `Key` is not shared: Win32 virtual keys and xkbcommon keysyms are each OS's own, so each host crate keeps that table. The physical-code tables are shared: the evdev-to-HID and Windows-scan-code-to-HID tables are numbers only and live in `framebind-host` (section 7.4). The facade holds no logic.

**Recommendation: C.** `framebind-windows` and `framebind-linux` are `rlib`s with the platform code; `framebind-desktop` is a thin `rlib` whose manifest depends on `framebind-windows` under `cfg(target_os = "windows")` and on `framebind-linux` under `cfg(target_os = "linux")`, and re-exports `app!`, `AppConfig`, `ZeroOnFree` and `ZeroOnFreeChoice` from the one built. It keeps the developer pillar (one line for every desktop) without mixing the OS layers. Question 1.

D-DESKTOP-01 said each desktop platform adds "a platform crate beside `framebind-android` with no `framebind-*` change". Lane G already changed `framebind-render` for every host, and section 20 lists the further framework changes the desktop needs (mouse buttons, keys, the device choice, the Direct3D backend, Windows file mapping and page lock). The "no change" clause does not hold; the new decision says so.

### 4.2 The app on desktop and the `app!` macro

On Android an app is a `cdylib` the Kotlin shell loads; on Apple a `staticlib` the Swift shell links. On desktop there is no shell in another language: **an app is a binary crate** (`src/main.rs`), and the host is Rust from the process entry on. The macro's forms stay those of Android and Apple (`app!(config)`, `app!(config, allocator: T = value)`, `app!(config, zero_on_free = off)`):

- it installs the global allocator (`ZeroOnFree` over `System` by default, D-SEC-09), as on the other hosts;
- it emits `fn main()`, which calls `framebind_desktop::run(config_fn, choice)`. `run` installs the panic hook and the page lock first, then builds the host inside `init_guarded` and runs the event loop until the window closes; it returns the process exit code (0, or a fixed non-zero code per start-up failure, section 6.5).

Because the app is the binary, no `extern "Rust"` symbol and no `-Wl,--no-undefined` build script are needed: a crate with no `app!` has no `main` and fails to build with rustc's own error.

`zero_on_free = off` needs an acknowledgement on Android (`security.off.zero-on-free` in `framebind-app.properties`, checked by the Gradle plugin's `CheckNativeLibraryTask`, which every Gradle build runs). The desktop has no Gradle step, and a check in a build script of our own would fail open: a plain `cargo build` or `cargo run` never runs it, and release builds strip symbols (`strip = true`, `Cargo.toml:170`), so a marker symbol such as `__framebind_zero_on_free_off` is not there to read afterwards. The check must sit where every build passes. Options:

1. **In the `app!` expansion, from a file.** The `zero_on_free = off` arm expands, in the app's own crate, `const _: () = $crate::require_zero_on_free_reason(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/framebind-app.toml")));`. `env!("CARGO_MANIFEST_DIR")` is the app crate's folder because the macro expands there; the `const fn` looks for a non-empty `security.off.zero-on-free` key and panics at compile time without it, and a missing file is a compile error of `include_str!`. Every `cargo build`, `check`, `run` and `test` of the app runs it; the reason sits in a file a reviewer reads, as on Android.
2. **In the `app!` expansion, as an argument:** `app!(config, zero_on_free = off, reason = "...")`, a compile error without a non-empty literal. No file, but the reason hides in source.
3. **A `build.rs` in `framebind-desktop`:** a dependency's build script is not told the app's folder (its `CARGO_MANIFEST_DIR` is its own), so it cannot find the app's file reliably. Rejected.

**Recommendation: option 1.** The host still logs `zero_on_free=off` at start, as on the other hosts. Question 24.

**Windows subsystem.** A Windows GUI program is linked for the `windows` subsystem, or a console window opens beside it. The attribute `#![windows_subsystem = "windows"]` is a crate-level inner attribute, which a macro cannot emit. Options: the app's `main.rs` carries `#![cfg_attr(windows, windows_subsystem = "windows")]` (one line the guide and the project template add), or the desktop build script passes `-C link-arg=/SUBSYSTEM:WINDOWS -C link-arg=/ENTRY:mainCRTStartup`. Recommendation: the attribute line, because it needs no build configuration and a debug build may keep the console by leaving it out (`cfg_attr(all(windows, not(debug_assertions)), ...)`). Question 27.

### 4.3 The gallery on desktop

`crates/framebind-gallery-desktop`, a binary crate with one `framebind_desktop::app!` line and the lab root's mapping, as `framebind-gallery-android` has. Look: Soft at start on both OSes (neither has a look package; a Fluent or Adwaita look is not planned, parity rows "Fluent design kit" and "Native look per OS"), Glass on the Lab page's switch. The binary is named `framebind-gallery-desktop` (`framebind-gallery-desktop.exe`): a binary named `framebind-gallery` would share its output name with the `framebind-gallery` library it uses, which `cargo doc --workspace` reports as a collision.

### 4.4 The lab channel

Android reads the system property `debug.framebind.renderer`; Apple reads none. The desktop reads the environment variable `FRAMEBIND_RENDERER` under the same rules (HC §2: only when the app allows the override, at most 91 bytes of printable ASCII, known keys only, `warning=RendererProp count=<n>`), parsed by the existing `framebind-host/src/lab_property` parser. It also carries the backend choice of section 6.4 (`backend=d3d11|vulkan|warp`) and the Linux display choice (`display=wayland|x11`), two new keys.

## 5. The window layer (point 2)

### 5.1 Options

| | A. The platform APIs directly | B. `winit` |
| --- | --- | --- |
| What | Windows: Win32 through the `windows` crate. Linux: `wayland-client` with `wayland-protocols`, `x11rb`, `libxkbcommon`, and an event loop of our own | `winit` 0.30.13 (2026-03-02, Apache-2.0, minimum Rust 1.70.0); 0.31.0-beta.5 published 2026-12-08 |
| Who uses it | GPUI (`gpui-reference.md`) | Bevy, egui's `eframe`, Slint's winit backend (unchecked for each) |
| IME | full control: TSF on Windows (section 8), text-input-v3 with surrounding text and `delete_surrounding_text` on Wayland, XIM or IBus on X11 | 0.30.13: `Ime` is `Enabled`, `Preedit(String, Option<(usize, usize)>)`, `Commit(String)`, `Disabled` ([docs.rs](https://docs.rs/winit/0.30.13/winit/event/enum.Ime.html)): no surrounding text and no deletes, so `ImeEdit::DeleteSurrounding` and the input method's view of the field have no source. 0.30.13 already has `ImePurpose::{Normal, Password, Terminal}` and `Window::set_ime_purpose`, documented as unsupported on Windows and X11 among others, so it reaches Wayland's input method only ([`window.rs` at v0.30.13](https://github.com/rust-windowing/winit/blob/v0.30.13/src/window.rs)). 0.31.0-beta.5 adds `Ime::DeleteSurrounding { before_bytes, after_bytes }` and the request types `ImeSurroundingText` and `ImeHint` ([docs.rs](https://docs.rs/winit/0.31.0-beta.5/winit/event/enum.Ime.html), [item list](https://docs.rs/winit/0.31.0-beta.5/winit/all.html)); which backends implement them is unchecked, and 0.31 is a beta |
| Precision touchpad | DirectManipulation on Windows; `wl_pointer` axis source `finger` and `axis_stop` on Wayland give the gesture's begin and end | `MouseWheel` with a delta and a `TouchPhase`; on Windows 0.30.13 builds every `WM_MOUSEWHEEL` and `WM_MOUSEHWHEEL` as `LineDelta` with `phase: TouchPhase::Moved` ([`event_loop.rs` at v0.30.13](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/windows/event_loop.rs)), so no `Begin` or `End` with a velocity and no fling from a two-finger scroll |
| Decorations | the system frame on Windows; `zxdg_decoration_manager_v1` server-side where offered, our own on GNOME (section 13.2) | Windows frame; on Wayland its own client-side frame (`sctk-adwaita`, default feature `wayland-csd-adwaita`), drawn by winit beside our renderer |
| Fractional DPI | `wp_fractional_scale_v1` and `wp_viewporter` | supported on Wayland (unchecked); per-monitor v2 on Windows |
| Multiple windows | ours to build when needed | built in |
| Accessibility hooks | `WM_GETOBJECT` in our window procedure for UI Automation; AT-SPI over D-Bus needs no window hook | `accesskit_winit` 0.33 subclasses the window procedure (unchecked) |
| Frame pacing | our vsync source (section 6.6) | `request_redraw` coalesces redraws but is not tied to vsync on Windows or X11 (unchecked); we still need our own vsync thread |
| Clipboard, display affinity, clipboard history formats, session lock | ours | none in winit; reached through the raw handle, beside winit's own message loop |
| Dependencies (approximate, see the head) | Windows: `windows` 0.62.2 brings 14 crates (`windows-core`, `windows-implement`, `windows-interface`, `windows-link`, `windows-result`, `windows-strings`, `windows-collections`, `windows-future`, `windows-numerics`, `windows-threading`, and the proc-macro crates `syn`, `quote`, `proc-macro2`, `unicode-ident`). Linux: section 5.3, 32 crates | 0.30.13 with default features: about 71 crates on Linux (`smithay-client-toolkit`, `sctk-adwaita`, `tiny-skia`, `ab_glyph`, `x11rb` 0.13.2, `x11-dl`, `calloop` 0.13.0 among them) and 12 on Windows (with `windows-sys` 0.52.0, a third copy beside the 0.45.0 and 0.61.2 already in `framebind/Cargo.lock`); it does not replace the `windows` crate on Windows (D3D, UIA, DirectWrite, DirectManipulation still need it) |
| `unsafe` in our code | yes: Win32 and COM calls; the Vulkan surface; `libxkbcommon` and `libfontconfig` calls | still yes: the raw window handle for the Vulkan surface, display affinity, clipboard, IME details winit does not carry |
| Size of our code | large: GPUI's Windows layer is about 420 KB of source and its Linux layer about 800 KB (`gpui-reference.md`) | smaller, but each gap above becomes code that works around winit's loop |

**Recommendation: A, the platform APIs directly.** The deciding gaps are the IME (HC §7 needs surrounding text and deletes, which winit 0.30 does not carry and 0.31's beta begins to), the trackpad's phases (HC §5 scroll input needs `Begin`, `Update` and `End` with a velocity), vsync pacing, and the security duties (display affinity, clipboard history formats, the session lock, keeping every input method away from a secret field on Windows and X11), which all need the raw platform beside or instead of winit's loop. On Windows the `windows` crate is needed for Direct3D, UI Automation, DirectWrite and DirectManipulation whatever the window layer, so winit saves little there. The cost is the size of the code we own; the slices of section 21 bound it by shipping one duty at a time. Question 2.

### 5.2 Windows: the crates

| Crate | Version | Licence | Published | Minimum Rust | Brings | `unsafe` in our code |
| --- | --- | --- | --- | --- | --- | --- |
| `windows` | 0.62.2 (pinned `=0.62.2`) | MIT OR Apache-2.0 | 2025-10-06 | 1.82 | 14 crates (5.1) | yes: every Win32 and COM call |
| `windows-sys` | already in the lock at 0.61.2 (through other crates) | MIT OR Apache-2.0 | | | `windows-link` | not proposed: `windows` covers the plain Win32 calls too |

Why 0.62.2 and not the newest, 0.101.0 (2026-11-30): `accesskit_windows` 0.35.2 and 0.35.3 depend on `windows ^0.62.0` and `windows-core ^0.62.0` (crates.io dependency list), and GPUI uses 0.62. With 0.101 the Windows build would hold two `windows` and two `windows-core` crates. Maintainer activity: Microsoft's `microsoft/windows-rs`, releases monthly through 2026 (crates.io version list).

The features are the namespaces the host and backend use, each named in the manifest: `Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Input_Pointer`, `Win32_UI_Input_Ime`, `Win32_UI_HiDpi`, `Win32_UI_Controls` (DirectManipulation lives in `Win32_Graphics_DirectManipulation`), `Win32_Graphics_Gdi`, `Win32_Graphics_Dwm`, `Win32_Graphics_Direct3D`, `Win32_Graphics_Direct3D11`, `Win32_Graphics_Dxgi`, `Win32_Graphics_Dxgi_Common`, `Win32_Graphics_DirectComposition`, `Win32_Graphics_DirectWrite`, `Win32_System_Com`, `Win32_System_DataExchange` (clipboard), `Win32_System_Memory` (`VirtualLock`, file mapping), `Win32_System_RemoteDesktop` (session notifications), `Win32_System_Power`, `Win32_System_Threading`, `Win32_Security`, `UI_ViewManagement` (accent colour and text scale, a WinRT class). The exact list is the plan's; each feature only compiles more bindings of the same crate.

### 5.3 Linux: Wayland, X11, or both

**Options.** Wayland only (X11 sessions fall back to nothing: XWayland does not help an X11 session); X11 only (runs on Wayland sessions through XWayland, with XWayland's limits: integer scale, no text-input-v3, blurry fractional scale); both in one binary, chosen at run time.

**Recommendation: both, chosen at run time; Wayland first.** The host connects to Wayland when `WAYLAND_DISPLAY` is set and the connection succeeds, else to X11 through `DISPLAY`; the lab key `display=x11` forces X11 for tests. GNOME and KDE default to Wayland sessions (unchecked for each distribution's current default), so Wayland is the first slice and X11 a later one (section 21). `PlatformSurface::instance_extensions` answers at run time, so one binary asks for `VK_KHR_wayland_surface` or `VK_KHR_xcb_surface` as the session needs (section 6.1). Question 4 (both displays); question 3 (the crates).

| Crate | Version | Licence | Published | Minimum Rust | Purpose | `unsafe` in our code |
| --- | --- | --- | --- | --- | --- | --- |
| `wayland-client` | 0.31.15, features `system` and `dlopen` | MIT | 2026-07-22 | 1.71 | the Wayland protocol. Its default backend is pure Rust; the Vulkan surface needs the C library's `wl_display*` and `wl_surface*`, which only the `system` backend gives: `wayland-client`'s `system` feature turns on `wayland-backend`'s `client_system` (`libwayland-client` through `wayland-sys`), and `dlopen` loads the library at run time instead of linking it | one block: the two pointers for `vkCreateWaylandSurfaceKHR` |
| `wayland-backend` | 0.3.17, pinned (the resolver's pick, 2026-08-14), feature `client_system` through `wayland-client` | MIT | 2026-08-14 | 1.71 | the backend. Read in its 0.3.17 archive: `Backend::display_ptr()` returns the `*mut wl_display` (`src/sys/mod.rs:111`, its inner at `src/sys/client_impl/mod.rs:226`) and `ObjectId::as_ptr()` the `*mut wl_proxy` of an object such as the `wl_surface` (`src/sys/mod.rs:68`), both under `client_system`; `ObjectId::display_ptr()` (`client_impl/mod.rs:153`) needs `libwayland_client_1_23` and is not used | the same block |
| `wayland-protocols` | 0.32.13, features `client`, `staging`, `unstable` | MIT | 2026-06-19 | 1.86 | `xdg-shell`, `xdg-decoration`, `text-input-v3`, `fractional-scale-v1`, `viewporter`, `cursor-shape-v1`, `presentation-time`, `xdg-activation-v1`, `primary-selection` | no |
| `x11rb` | 0.14.0, features `xkb`, `randr`, `xinput`, `present`, `render` and `cursor` (themed cursors, section 7.2), `resource_manager` (`Xft.dpi`, section 12), `allow-unsafe-code`, `dl-libxcb` | MIT OR Apache-2.0 | 2026-07-16 | 1.68 | X11; `XCBConnection` over `libxcb` loaded at run time, because `VK_KHR_xcb_surface` needs an `xcb_connection_t*`, which x11rb's pure-Rust `RustConnection` cannot give | one block: the raw connection pointer for the surface |
| `xkbcommon-dl` | 0.4.2, feature `x11` | MIT | 2024-02-11 | 1.64 | `libxkbcommon` loaded at run time: keymaps from the Wayland keymap file, keysyms, the compose tables of section 8.4; with `x11`, `libxkbcommon-x11` too, which holds `xkb_x11_keymap_new_from_device` for X11's keymap | yes: each C call |
| `rustix` | 1.1.6, features `event` (`poll`, `eventfd`), `time` (`timerfd`) and `pipe` (the clipboard's pipes); which call sits behind which feature is read from rustix's docs (unchecked here) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2026-10-27 | 1.65 | our event loop: `poll` over the display's file descriptor, an `eventfd` for the wake hook and a `timerfd` for deadlines. A new direct dependency: `framebind/Cargo.lock` holds no `rustix` today; `wayland-backend` 0.3.17 depends on it without a feature gate (`rustix ^1.0.2`, crates.io), so it enters the lock with the Wayland crates either way | none: `rustix` gives these calls safely |

Together: 32 crates beside the roots, counted with the pure-Rust backend and with `calloop` among the roots; `calloop` alone brings `polling`, `tracing`, `tracing-core` and `pin-project-lite`, so without it about 28, and the `system` backend adds `scoped-tls`, about 29. Among them `wayland-backend`, `wayland-scanner` (a build-time proc macro), `wayland-sys`, `quick-xml`, `rustix`, `linux-raw-sys`, `x11rb-protocol`, `libloading` (two versions: 0.8.9 through `dlib` and 0.9.1 through `x11rb`), `dlib`, `xkeysym` and the proc-macro crates. None of them is in `framebind/Cargo.lock` today. Every licence in the set is one of `deny.toml`'s allowed licences or offers one (MIT, Apache-2.0, ISC for `libloading`), read on crates.io for each crate named here. The duplicate `libloading` is a `multiple-versions` warning under `deny.toml` (warn, not deny).

**The event loop: `calloop` 0.14.5 or our own.** `calloop` (MIT, 2026-10-01, minimum Rust 1.86.0; 8 crates: `polling`, `rustix`, `tracing` among them) is what GPUI and Smithay use. Our loop needs three sources (the display, the wake `eventfd`, one deadline `timerfd`) and no async; a `poll` loop of about a hundred lines on `rustix` does it with `rustix` as a direct dependency, a crate the Wayland stack brings anyway. **Recommendation: our own loop on `rustix`.** Question 5.

**`winit` 0.30.13 for comparison**: its default features on Linux are `x11`, `wayland`, `wayland-dlopen` and `wayland-csd-adwaita`, which bring about 71 crates, against the 32 above (section 23, item 1).

### 5.4 Threads and the event loop

The threads each desktop host runs, for [`architecture.md`](../architecture.md) §2 (each named, bounded and ended, guideline 29):

| Thread | Windows | Linux | Bound | Ends |
| --- | --- | --- | --- | --- |
| UI (the process's main thread) | the message loop: `MsgWaitForMultipleObjectsEx` over the deadline timer and the wake event, then `PeekMessageW` and `DispatchMessageW` until the queue is empty; every `App` call runs in the window procedure or right after the wait | the `poll` loop over the display's file descriptor, the wake `eventfd` and the deadline `timerfd`; Wayland: `prepare_read`, `poll`, `read_events`, `dispatch_pending`; X11: `poll_for_event` until empty | one | `run` returns after the window closed |
| `framebind-render` | `RenderThread::spawn_with_progress`, one per window, owning the Direct3D or Vulkan backend | the same, owning the Vulkan backend | one per window | `RenderThread::stop` before the window is destroyed |
| `framebind-vsync` | one per window, armed only while frames are wanted (6.6) | none: Wayland's frame callback and X11's Present events arrive on the loop | one per window (Windows) | the window's close |
| `font-reader` | `FontCollection::read_in_background`, as on every host | the same | one | its own end |
| `plugin-pump` and plugin threads | Rust threads, the twins of Android's Kotlin `plugin-pump`, `plugin-bg` and `plugin-control` (section 15) | the same | per HC §12 | the host's close |
| `framebind-dbus` | none | the D-Bus client's (section 10.1): AT-SPI, the settings portal, logind; owned by `zbus` and `accesskit_unix` | as the crates start them (to check in L3) | the host's close |
| `clip-reader`, `clip-writer` | none (the clipboard is the UI thread's, through window messages) | Wayland: `clip-reader` reads a paste from the selection's pipe off the UI thread, within 2 s and `MAX_PASTE_BYTES`, one at a time; `clip-writer` writes our clip into the descriptor of a `send`, within 2 s each | `clip-reader` one, `clip-writer` up to 2 (`MAX_CLIP_WRITERS`) | each ends after its one transfer |

The wake hook (HC §3 step 8): Windows sets an auto-reset event the message loop waits on (or posts a private message to the window; the event works with no window and never fails on a full message queue, so it is the recommendation); Linux writes to the `eventfd`. Both arrange one `App::deliver_plugin` on the UI thread, with or without a window surface, and several wakes before a delivery make one, as `QueueNative::wake` does.

Reentrancy: Win32 calls the window procedure from inside `DispatchMessageW` and, for some messages, from inside other calls (`SetWindowPos` sends `WM_SIZE` and `WM_DPICHANGED` synchronously). The host holds no borrow of its state across a Win32 call that can send a message; each window procedure arm takes what it needs, calls `App`, and returns (the rule of `App::call_at`, applied to the host's own state).

## 6. Rendering (point 3)

### 6.1 The `PlatformSurface` implementations

Each lives in its host crate, compiled on every target as `AndroidSurface` is, so host tests on this Mac pin its extension list and origin; only the code that makes one from a live window is OS-gated.

| Surface | Crate | Holds | `instance_extensions` | `region_origin` | `create` |
| --- | --- | --- | --- | --- | --- |
| `Win32Surface` | `framebind-windows` | `hinstance: NonNull<c_void>`, `hwnd: NonNull<c_void>` | `VK_KHR_win32_surface` | default (`TopLeft`) | `vkCreateWin32SurfaceKHR` through `ash::khr::win32_surface` |
| `WaylandSurface` | `framebind-linux` | `display: NonNull<c_void>` (`wl_display*`), `surface: NonNull<c_void>` (`wl_surface*`) | `VK_KHR_wayland_surface` | default | `vkCreateWaylandSurfaceKHR` through `ash::khr::wayland_surface` |
| `XcbSurface` | `framebind-linux` | `connection: NonNull<c_void>` (`xcb_connection_t*`), `window: u32` (`xcb_window_t`, non-zero) | `VK_KHR_xcb_surface` | default | `vkCreateXcbSurfaceKHR` through `ash::khr::xcb_surface` |
| `XlibSurface` | `framebind-linux`, not built unless needed | `display: NonNull<c_void>` (`Display*`), `window: u64` | `VK_KHR_xlib_surface` | default | `vkCreateXlibSurfaceKHR` |

The Linux host picks `WaylandSurface` or `XcbSurface` at run time; each answers its own extension, which is why lane G made the answer a method. **Xlib** needs a `Display*` from `libX11`; the XCB path covers X11 with `libxcb` alone, and the Vulkan loader on Linux offers both surface extensions where it offers either (Mesa and NVIDIA list both; unchecked per driver). Recommendation: XCB only; `XlibSurface` is designed here and not built unless a driver lacks `VK_KHR_xcb_surface`.

**The origin.** `VK_KHR_incremental_present` defines the rectangle's offset in the image's own space, which the specification leaves without a direction; Android's loader reads it from the bottom left (the Poco trace in `AndroidSurface`). On Windows and Linux the rectangle goes to the driver, not to a platform loader, and is expected top-left (unchecked). Incremental present is a lab choice that is off by default (`partial::incremental_present_choice`), so the desktop surfaces keep the default and the lab run on each OS checks it before the choice is offered there (section 23).

**Safety.** Each `unsafe impl PlatformSurface` carries the duty of lane G's trait: the window outlives every backend made with the surface. On Windows the host destroys the window only after `RenderThread::stop` returned (the `WM_DESTROY` path stops the render thread first); on Wayland the `wl_surface` and the connection are dropped after the stop; on X11 the window and the connection likewise. Each `new` is an `unsafe fn` whose `# Safety` names that duty, as `AndroidSurface::new` does.

**`SurfaceWindow`.** Each host's window kind implements `framebind_host::surface::SurfaceWindow` (`same_window`), so `SurfaceSlot::change` tells a resize from a new window, as on Android and Apple.

### 6.2 The Vulkan device on a desktop

`vulkan/device/mod.rs: open_device` takes, among the physical devices that present to the surface at Vulkan 1.1 or newer with `VK_KHR_swapchain`, the one whose requested version is newest, the first enumerated on a tie (`vulkan/device/mod.rs:580-604`, `candidate_for` after it). The requested version is the device's own capped at `NEWEST_API_VERSION`, Vulkan 1.4 (`vulkan/select/mod.rs:67`, `requested_api_version`). A phone has one device. A desktop can have several: an integrated and a discrete GPU in a laptop, and Mesa's CPU device `lavapipe` (`VK_PHYSICAL_DEVICE_TYPE_CPU`, Vulkan 1.3 or newer; unchecked for each Mesa version), which many distributions install with the GPU drivers. Today's rule picks `lavapipe` over a GPU driver that reports an older Vulkan version, and also over a GPU at 1.4 or above when `lavapipe` is enumerated first and reports 1.4 too (the cap makes them tie), and then draws on the CPU.

**Proposal (a `framebind-render` change, section 20):** rank by device type first, then by version: integrated, discrete, virtual, other, CPU. Integrated first because it draws a UI at lower power than a discrete GPU (the efficiency pillar; a hybrid laptop's discrete GPU is for heavy work). Options: integrated first (recommended), discrete first (the faster GPU), or the OS's choice (on Windows the user's per-app GPU preference is applied by DXGI for Direct3D, not by the Vulkan loader; unchecked). Question 6.

**A CPU device as the last resort.** Options: accept `lavapipe` only when no GPU presents, logged as `vulkan=1.3 cpu=1` (recommended: the app runs, slowly, and a report shows why); or refuse every CPU device, so a machine without a GPU driver gets the start-up error of section 6.5. Question 7.

### 6.3 The Direct3D backend

A new backend beside `VulkanBackend` and `MetalBackend`, in `crates/framebind-render/src/d3d/` under `cfg(target_os = "windows")`, made by `pub unsafe fn D3dBackend::new(hwnd: NonNull<c_void>, size: Size, config: &RendererConfig) -> Result<Self, RenderError>`, which takes the window as an address and no `windows` type, as `MetalBackend::new` takes its layer (its `# Safety`: the window outlives the backend), implementing `Backend` and `RenderBackend` as the others do, drawing the same scene with the same instance layouts, and tested against the CPU reference (`testing::reference`) with the scene set, as Metal is (D-RENDER-24).

#### Direct3D 11 or 12

| | Direct3D 11 | Direct3D 12 |
| --- | --- | --- |
| Model | immediate context; the driver tracks resources and synchronises | explicit: command lists, fences, descriptor heaps, resource barriers, root signatures; the same model as the Vulkan backend |
| Reach | every Windows GPU with a WDDM driver, feature level 10_0 or 11_0; Parallels on Apple Silicon offers Direct3D 11.1 to a Windows 11 ARM guest ([Parallels KB 129497](https://kb.parallels.com/en/129497)) | GPUs with D3D12 drivers (feature level 11_0 and up); Parallels' product page claims Direct3D 12 for the ARM guest while its KB lists 11.1 ([product page](https://www.parallels.com/en/windows-11-arm-apple-m-series/)): unchecked which holds |
| Software fallback | WARP 11 (`D3D_DRIVER_TYPE_WARP`) | WARP 12 (`IDXGIFactory4::EnumWarpAdapter`) |
| Shaders from our WGSL through `naga` | **not usable as written** (below) | usable: Shader Model 5.1 through FXC, or 6.0 and up through DXC |
| Work | the smallest backend; most state is the driver's | about the Vulkan backend's size again: rings, fences, frames in flight, descriptor heaps |
| GPUI | uses D3D11 with WARP and DirectComposition (`gpui-reference.md`); its blog names fewer driver bugs and lower memory after leaving Vulkan on Windows | not used |

**What `naga` 30.0.1 writes for HLSL** (the workspace pins `naga = "=30.0.1"`; read in `~/.cargo/registry/src/*/naga-30.0.1/src/back/hlsl/`):

- `ShaderModel` lists `V5_0`, `V5_1` and `V6_0` to `V6_9` (`mod.rs:252-265`), so 5.0, Direct3D 11's model, is among the names; the default is `V5_1` (`mod.rs:570`).
- The writer emits, with no check of the shader model: every sampler global as a read from a 2,048-entry sampler heap (`write_global_sampler`, `writer.rs:1222-1262`), declared as `SamplerState nagaSamplerHeap[2048]: register(s{n}, space{m})` with its space always written (`help.rs:2027-2047`) and indexed through a `StructuredBuffer<uint>` (`help.rs:2094`); and `var<immediate>` as `ConstantBuffer<T>` (`writer.rs:1118`). Ordinary bindings write `space{n}` only when the space is not 0 (`writer.rs:1158-1163`, `1177-1181`). `V5_0` appears nowhere in the writer's checks.
- Register spaces, `ConstantBuffer<T>` and arrays of descriptors are Shader Model 5.1 features, "introduced with D3D12" ([Shader Model 5.1](https://learn.microsoft.com/en-us/windows/win32/direct3dhlsl/shader-model-5-1)). Direct3D 11 has 16 sampler slots per stage (`D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT` in `d3d11.h`; unchecked here), and Direct3D 12's resource binding tier 1 also allows 16 samplers per stage; tiers 2 and 3 allow 2,048 ([Hardware Tiers](https://learn.microsoft.com/en-us/windows/win32/direct3d12/hardware-support)).
- Our glyph shaders bind a texture and two samplers (`shaders/glyph.wgsl`, `color_glyph.wgsl`: `atlas_sampler`, `atlas_sampler_linear`), and `common.wgsl` declares `var<immediate> pc: PushConstants`.

So `naga`'s HLSL output for our shaders targets Direct3D 12 on resource binding tier 2 or above. For Direct3D 11 the HLSL is written by hand, one file per primitive, kept equal to the WGSL by the scene-set bound test against the CPU reference. Whether FXC accepts naga's output at `vs_5_0` was not run (no FXC on this Mac); the constructs above say it does not.

**How many shaders.** The Metal backend draws today's five primitives with five shaders (`shaders/msl.rs: MSL_SHADERS`: `shadow_position`, `quad_position`, `line`, `glyph_position`, `color_glyph_position`). That is today's set, not the set the Direct3D backend must cover. Release lanes E5 and E10, in 0.1.0 under D-SCOPE-27 and D-SCOPE-28, add primitives every backend draws: E5 an image texture and its draw, E10 arcs and paths, linear and radial gradients and rotation ([`app-builder-essentials.md`](2026-12-11-app-builder-essentials.md) §3.2; R-CORE-12, R-CORE-13). Whichever of them lands before W1a's HLSL is written is in W1a's set; on the order of section 21.5 (answered, question 45) that is all of them. Their plans settle the count: E5 adds a picture shader and an opaque picture shader (`shaders/picture*.wgsl`, `picture_opaque.wgsl`; [`../plans/2026-12-11-essentials-images.md`](../plans/2026-12-11-essentials-images.md) §7.1 and §7.2); E10 adds an arc, a gradient kind of its own with linear and radial modes, and five turned variants (quad, shadow, glyph, colour glyph, picture) that read a 128-byte per-run constant buffer, while paths need no shader, being grey-atlas glyphs ([`../plans/2026-12-11-essentials-drawing.md`](../plans/2026-12-11-essentials-drawing.md), "Direct3D: what a future backend draws for this lane"). So about fourteen hand-written shaders for the clip-tested forms: today's five, two for pictures, one arc, one gradient, five turned. Each later primitive adds one HLSL file beside its WGSL, and that per-primitive cost is the price of Direct3D 11 that Direct3D 12 with naga does not pay. A third path, patching naga's output into Shader Model 5.0 text (the sampler heap into plain registers, `ConstantBuffer<T>` into `cbuffer`), is rejected: a text rewrite of another tool's output breaks at its next release.

**Where HLSL is compiled.** D-RENDER-02: no shader compiler ships in the app; shaders are compiled at build time.

| Compiler | Output | Direct3D | Runs on |
| --- | --- | --- | --- |
| FXC (`fxc.exe`, `d3dcompiler_47.dll`) | DXBC, Shader Model up to 5.1 | 11 and 12 | Windows only (Windows SDK) |
| DXC | DXIL, Shader Model 6.0 and up | 12 only | Windows and Linux releases; no official macOS release, and DXIL needs the validator's hash, whose library ships with the Linux and Windows releases ([HLSL spec proposal INF-0004](https://microsoft.github.io/hlsl-specs/proposals/infra/inf-0004-validator-hashing), [DirectX blog, 2024-07-10](https://devblogs.microsoft.com/directx/open-sourcing-dxil-validator-hash/)) |

Neither runs on this Mac. Options for the build step:

1. **Compile in `build.rs` on Windows only** (FXC from the Windows SDK); a Windows build from a Mac or Linux has no Direct3D backend. Simple; ties every Windows release build to a Windows machine, which signing needs anyway (section 17).
2. **Compiled bytecode in the repository.** A script run on Windows writes `shaders/d3d/*.cso` and a manifest of each source's SHA-256; `build.rs` embeds the bytecode on every host and a test fails when a source's hash differs from the manifest, so an edit without regeneration cannot pass. Cross builds work everywhere; the repository holds a few small binary files (DXBC of about fourteen shaders, tens of KB, unchecked).
3. **Compile at run time** with the OS's `D3DCompile` (`d3dcompiler_47.dll`, present on Windows 10 and 11; unchecked whether it is an OS component on every edition). No compiler ships in the app, but every start compiles (a cold-start cost) unless a cache is kept on disk.

**Recommendation: Direct3D 11, feature level 11_0 with 10_x accepted where the shaders allow (unchecked), hand-written HLSL for every primitive, and option 2 for the bytecode.** Why: the reason for a Direct3D backend beside Vulkan is reach (machines and VMs without a working Vulkan, ARM64 laptops), and Direct3D 11 reaches furthest, virtual machines included; Direct3D 12's main gift, naga's HLSL, comes with a resource binding tier of 2 and the model of the Vulkan backend we already have. Hand-written HLSL is the cost Zed named; about fourteen shaders, one more per new primitive, and the CPU-reference test bound it. Options: D3D11 (recommended), D3D12, or both D3D12 and D3D11 later. Question 8 (the API) and question 9 (the bytecode, a build change under rule 4; FXC is a tool under rule 3).

**The `windows` crate in a framework manifest.** Either API puts `windows` `=0.62.2` into `framebind-render`'s manifest, under `[target.'cfg(target_os = "windows")'.dependencies]`, the first Windows crate of a framework crate. A framework crate's dependency enters `framebind/Cargo.lock`, `fuzz/Cargo.lock` (the fuzz targets depend on `framebind-text`, which depends on `framebind-render`) and `mobile/Cargo.lock` (`mobile/` builds on the framework); each lock lists the Windows crates as entries, though no Android, Apple or fuzz build compiles them (D-SCOPE-11: a lock is a list, not code in the build). The change to `mobile/Cargo.lock` is another session's file and is made with its owner. Part of question 8.

**Swap chain and composition.** A flip-model swap chain (`DXGI_SWAP_EFFECT_FLIP_DISCARD`, two buffers, `DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT` with a maximum latency of 1) made for the `HWND` (`CreateSwapChainForHwnd`). DirectComposition (`CreateSwapChainForComposition`) is needed only for transparent windows and backdrop materials, which are out of the first scope; GPUI makes it optional the same way. Present with sync interval 1; a partial present (`Present1` with dirty rectangles) mirrors the Vulkan backend's partial redraw and comes with the lab's partial redraw stage, not the first slice. sRGB: the swap chain format is `DXGI_FORMAT_B8G8R8A8_UNORM` with a `B8G8R8A8_UNORM_SRGB` render target view (a flip-model swap chain takes no sRGB format of its own; unchecked here), matching the Vulkan backend, which picks `R8G8B8A8_SRGB`, then `B8G8R8A8_SRGB`, in `SRGB_NONLINEAR` (`vulkan/select/mod.rs:44-47`).

**WARP.** WARP 11 draws on the CPU. It serves virtual machines without a GPU driver, CI runners, and machines whose GPU driver fails; it is always present in Windows (unchecked per edition). The backend logs `d3d11=warp` so a report shows it.

### 6.4 How Windows picks Vulkan or Direct3D

**Options.**

1. Direct3D 11 first; Vulkan only when the app or the lab channel asks.
2. Vulkan first; Direct3D 11 when the Vulkan loader, the instance, a 1.1 device or the first frame fails (D-RENDER-05's pattern).
3. A per-machine rule from measurements (for example Vulkan on discrete GPUs, Direct3D on integrated and ARM64).

**Recommendation until measured: option 1**, with the order hardware Direct3D 11, then hardware Vulkan, then WARP 11, so a machine with a broken Direct3D driver and a working Vulkan driver still draws on its GPU, and WARP is the last resort. The choice is visible: `RendererConfig` gains a backend preference (`BackendPreference::{Default, Direct3D, Vulkan}`, `#[non_exhaustive]`, an additive public item), the lab key `backend=` overrides it, and the start-up log names the backend chosen and why the earlier ones failed (`render_fallback=Vulkan reason=Unsupported`). The measurements of section 18.4 (memory, CPU per frame, GPU time, start time) on at least one Intel, one AMD or NVIDIA, and one ARM64 machine decide whether option 3 replaces it. Question 10.

A fallback after the first frame failed changes backend on a live window: the render thread stops, the backend is dropped and the other is made for the same `HWND`. A `HWND` that had a Vulkan swap chain can take a DXGI swap chain after the Vulkan surface is destroyed (unchecked; the flip model forbids two swap chains on one window at once).

### 6.5 Linux without Vulkan 1.1

D-RENDER-05 stands: no OpenGL backend. A Linux machine without a Vulkan 1.1 device that presents gets, in order: a GPU driver; Mesa's `lavapipe` when installed (section 6.2: ranked last, logged `cpu=1`); otherwise no window. With no device the host writes `render_error=Unsupported` on standard error and exits with code 3, after showing nothing (a Linux process has no system message box without a toolkit). On Windows the same failure shows a `MessageBoxW` with a fixed sentence and exits with code 3. A machine that runs lavapipe draws correctly but spends CPU per frame; the frame log's `cpu=1` makes a report of it readable. Virtual machines on this Mac: section 19.

### 6.6 The vsync source and zero frames at rest

HC §3 asks for one frame at the next vsync when the app wants one, a timer for a deadline, and nothing at rest: no periodic timer and no free-running vsync source.

| OS | Source | At rest |
| --- | --- | --- |
| Windows | a vsync thread (`framebind-vsync`, one per window, named, ended by the window's close) that, only while armed, waits with `DCompositionWaitForCompositorClock` (Windows build 22000 and later; [docs](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-dcompositionwaitforcompositorclock), which also say it returns at once with `STATUS_GRAPHICS_PRESENT_OCCLUDED` while the display is off) and posts one message to the window per tick; it sleeps one refresh interval when the wait returns in under 1 ms, as GPUI does for a sleeping monitor. `DwmFlush` is the fallback where the first call fails or the build is older than 22000, Windows 10 (14.11) | the thread waits on a condition variable, unarmed; no wait, no tick |
| Wayland | `wl_surface.frame`: one callback per frame requested, which the compositor sends when it wants the next frame (it sends none for a hidden surface) | no callback requested |
| X11 | the Present extension's `PresentNotifyMSC` for the next MSC on the window's CRTC, requested once per wanted frame | nothing requested |

Deadlines: a waitable timer (`CreateWaitableTimerExW` with `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`) in `MsgWaitForMultipleObjectsEx` on Windows; the `timerfd` of the loop on Linux; each capped at 60 s and asked again (HC §3 step 5). The frame clock: `QueryPerformanceCounter` in ns on Windows, `CLOCK_MONOTONIC` on Linux; the Wayland frame callback carries ms since an undefined base, so the host reads its own clock at the callback, and `wp_presentation` feedback gives the presented time for the frame report.

The arming rule (a wanted frame arms the source once, a frame that wants nothing disarms it, a touch that wants nothing leaves a running source running, HC §3 and the Apple `FrameDriver`'s rule) is the same on every desktop source; it goes into `framebind-host` as a small state machine with its tests, and each host wires its source to it.

**Measuring rest.** HC §3 asks for zero frames and zero CPU over 20 s on the platform. Windows: the process's CPU time from `GetProcessTimes` before and after 20 s, and the host's own frame counter, read by the gallery's `--check` run (section 17.3). Linux: `/proc/<pid>/stat` utime and stime, and the same counter. The Linux check runs in the Podman container and the UTM VM, the Windows check on the Windows PC (section 19); both read counts, not energy.

### 6.7 The parts of the Direct3D 11 backend

What the Vulkan and Metal backends hold, and its Direct3D 11 counterpart, so the plan can size it:

| Part | Vulkan (`vulkan/`) | Metal (`metal/`) | Direct3D 11 |
| --- | --- | --- | --- |
| Device | `Gpu::new`: instance, physical device, logical device, queue | `MTLCreateSystemDefaultDevice` | `D3D11CreateDevice` on the adapter DXGI ranks first (`IDXGIFactory6::EnumAdapterByGpuPreference` with `MINIMUM_POWER`, the twin of 6.2's ranking), feature levels 11_1, 11_0, 10_1, 10_0; WARP on failure |
| Instances | a 4 MiB ring in host-visible memory | a ring of `MTLBuffer`s | a dynamic vertex buffer written with `Map(WRITE_NO_OVERWRITE)` and `WRITE_DISCARD` at the wrap, the same 4 MiB bound |
| Push constants | `vkCmdPushConstants` | `setVertexBytes` | a 64-byte constant buffer updated per draw batch (`UpdateSubresource`), bound at `b0` in the hand-written HLSL |
| Atlases | two textures with staging copies, wiped (D-SEC-08) | two `MTLTexture`s | two `ID3D11Texture2D` (`R8_UNORM` grey, `B8G8R8A8_UNORM` colour) updated with `UpdateSubresource` from the wiped upload buffers; no staging resource of our own, so the wipe duty is on our upload buffers only (the driver's copies are the driver's, as with Metal) |
| Frames in flight | `FRAMES_IN_FLIGHT` 2 with fences, bounded waits | the drawable count and a semaphore | the swap chain's frame latency waitable object (maximum latency 1), waited with a 1 s bound (`WAIT_TIMEOUT_NS`'s twin) |
| Present | `vkQueuePresentKHR`, incremental present in the lab | `presentDrawable` | `IDXGISwapChain1::Present(1, 0)`; `Present1` with dirty rectangles in the lab's partial redraw |
| Frame report's GPU time | timestamp queries | command buffer GPU times | `D3D11_QUERY_TIMESTAMP` and `TIMESTAMP_DISJOINT` queries, read two frames later |
| Purge (HC §13) | atlas clear and up to `MAX_PURGE_PRESENTS` presents | the same | the same: clear both atlases, present the masked frame again into the next buffers |
| Lost device | `SurfaceLost`, `Device` | the same | `DXGI_ERROR_DEVICE_REMOVED` and `DEVICE_RESET` map to `RenderError::Device`; the host makes a new backend, as for a lost surface |
| Pipelines | per primitive, the clamped and position variants | the five position variants today | one per primitive the renderer has when W1a writes it (today's five, E5's image and E10's paths and gradients; 6.3), the position variants as on Metal: depth and clamped variants are Vulkan's lab stages and are not ported |
| Image textures (E5) | E5's texture primitive | E5's | `ID3D11Texture2D` per image with a shader resource view, uploaded from the decoder's wiped buffer, freed with the image cache's eviction |

The backend's tests follow Metal's: the scene set within the bound against the CPU reference (`every_frame_stays_within_the_d3d_bound`, ignored by default, run on Windows), a steady frame allocating nothing on the render thread (release build), and the error mapping.

## 7. Input (point 4)

The core half of desktop input exists and is tested: `App::pointer`, `App::hover`, `App::hover_end`, `App::cursor`, `App::scroll_input`, `App::key_event`, and the shared host parts `HostCore::hover`, `hover_end`, `cursor` (`framebind-host/src/host/hover_input.rs`) and `touch_time`. The Apple host feeds them on Mac Catalyst; the desktop hosts feed the same calls. Every value from the OS is checked in Rust before it reaches `App` (HC §14 duty 6): coordinates finite, ids in range, enum codes known.

### 7.1 Mouse buttons (R-DESK-1)

`PointerKind::Mouse` exists; a click acts as a touch, and no event carries which button. Parity question 6 asks whether the host waits for R-DESK-1's core work or defines the host half with it. **Recommendation: define both here, and build the core half as the first part of the input slice.** The core change is additive: `PointerEvent::with_button(PointerButton)` with `PointerButton::{Primary, Secondary, Middle, Back, Forward}` (`#[non_exhaustive]`), the primary button as default so every existing host is unchanged. A primary press is today's touch path; a secondary press (or the context-menu key, already `BuildCx::on_context_key`) asks the element for its context menu through a new handler `BuildCx::on_secondary_click_at`, and the back and forward buttons go to `App::back(BackEvent::Invoked)` when the app can go back, as Escape does on Apple. Middle click pastes the primary selection on Linux only when that is in scope (section 9.4). The names are the plan's to settle with R-DESK-1. Question 11. As built (K2, 2026-12-15), the forward button does nothing: the app has no forward to go to.

### 7.2 Pointer, hover and cursors

**Windows.** The host calls `EnableMouseInPointer(TRUE)` once at start, so mouse, pen and touch all arrive as `WM_POINTERDOWN`, `WM_POINTERUPDATE` and `WM_POINTERUP` with `GetPointerInfo` (pointer id, type, position in screen pixels, time in ms and `PerformanceCount`), mapped to `PointerEvent` with `PointerKind` from `POINTER_INPUT_TYPE` and the id from a small table that keeps ids 0 to 31 (HC §5 duty 4); `GetPointerInfoHistory` gives the coalesced samples, oldest first (HC §5 duty 1). Hover is `WM_POINTERUPDATE` without `POINTER_FLAG_INCONTACT` for a mouse or pen in range; `WM_POINTERLEAVE` and `WM_MOUSELEAVE` send `hover_end`. GPUI keeps the classic `WM_MOUSE*` messages instead; the pointer messages give touch, pen and mouse one path and a time per sample, which the classic messages do not (`GetMessageTime` is per message). A cancel (HC §5 duty 3) on `WM_POINTERCAPTURECHANGED`, `WM_CANCELMODE`, `WM_KILLFOCUS` and minimise. Cursors: `App::cursor()` read after every call and frame, `SetCursor` with `LoadCursorW(IDC_ARROW, IDC_HAND, IDC_IBEAM, IDC_NO, IDC_SIZEWE, IDC_SIZENS)` in `WM_SETCURSOR` for the client area.

**Wayland.** `wl_pointer` `enter`, `motion`, `button`, `leave` and `frame`, in surface-local coordinates in logical units, multiplied by the window's scale into px; `wl_touch` for touch screens; time in ms from the event, replaced by the host's clock at receipt (the event's base is undefined). Cursors: `wp_cursor_shape_manager_v1` (`default`, `pointer`, `text`, `not-allowed`, `ew-resize`, `ns-resize`) where the compositor offers it; where it does not, the first slice leaves the compositor's last cursor, and loading a cursor theme (`wayland-cursor`, `xcursor`) is a later choice (question 12).

**X11.** XInput 2.2 (`XIDeviceEvent` for mouse and touch, `XI_Enter`, `XI_Leave`), positions in px; cursors through x11rb's `cursor` module, which reads the cursor theme (pure Rust in x11rb; unchecked that it is behind a feature we already turn on).

### 7.3 Wheel and touchpad

**Windows: wheel.** `WM_MOUSEWHEEL` and `WM_MOUSEHWHEEL` with deltas in multiples of `WHEEL_DELTA` (120) per notch; one `ScrollInputPhase::Step` per message, in px through the user's `SPI_GETWHEELSCROLLLINES` and the line height of 16 dp (unchecked against what Windows apps use).

**Windows: precision touchpad.** A precision touchpad also sends `WM_MOUSEWHEEL` with small deltas and no phases, so a two-finger scroll looks like a fast wheel and ends without a velocity. Options: (a) **DirectManipulation**: a viewport (`IDirectManipulationManager`, `IDirectManipulationViewport`) on the window takes the touchpad's contacts (`SetContact` on `DM_POINTERHITTEST`), and its event handler reports the pan as it runs and the system's inertia after the lift; GPUI does this. (b) Our own physics: treat the deltas as `Update`s and end the gesture after a quiet gap, with the framework's fling from the measured velocity. (c) Steps only: no phase, no fling.

**Recommendation: (a), with the inertia reported as host flings.** The user's touchpad gesture then ends with Windows' own deceleration, which is the native feel; the scroll arrives as `Begin`, `Update`s and `End { velocity }`, and the inertia phase becomes `FlingCurve::Host` reports (HC §3 step 7, `App::report_fling`), as Android reports `OverScroller`. Cost: a COM object and a second time source (DirectManipulation's `Update` is driven by our frame or its own; unchecked which it needs in a non-XAML window). Option (b) is the fallback where DirectManipulation is missing (it ships with Windows 8 and later; unchecked on Windows 11 ARM). Question 13.

**Wayland.** `wl_pointer.axis_source` tells a wheel (`wheel`, with `axis_value120` for high-resolution wheels) from a finger on a touchpad (`finger`) and a continuous device; a finger scroll is `Begin` at the first `axis`, `Update` per `frame`, and `End` at `axis_stop` with the velocity the host measures over the last 100 ms of updates. Libinput gives no inertia on Wayland; GTK and Qt apply their own (unchecked), so the framework flings itself: `FlingCurve::Decay` with UIKit's rate is the Apple host's choice; GTK's own deceleration (`GtkKineticScrolling`) is the native feel here, and copying its curve is a later choice (question 13).

**X11.** XInput 2.1 smooth scrolling valuators give deltas but no source or phase; the host sends `Step`s for a wheel (a delta of whole increments) and `Begin`, `Update` and an `End` after 150 ms of quiet otherwise (GTK's rule on X11, unchecked).

### 7.4 Keyboard and physical keys

**Windows.** `WM_KEYDOWN` and `WM_SYSKEYDOWN` give the virtual key, the scan code and the repeat bit; `TranslateMessage` turns character keys into `WM_CHAR` (UTF-16; a pair of surrogates arrives as two messages and is joined and decoded strictly) and dead keys into `WM_DEADCHAR` followed by the composed `WM_CHAR`. The host maps virtual keys to `Key` (Backspace, Delete, Enter, Tab, Escape, the arrows, Home, End, the context-menu key `VK_APPS`) with `Modifiers` from `GetKeyState`, and a `WM_CHAR` to `Key::Char`. **Linux.** The keymap comes from `wl_keyboard.keymap` (a file descriptor, mapped read-only and parsed by `libxkbcommon`) or from X11's XKB extension (`xkb_x11_keymap_new_from_device`); `xkb_state_key_get_one_sym` and `xkb_state_key_get_utf8` give the keysym and the text; key repeat on Wayland is the client's job (`wl_keyboard.repeat_info`: rate and delay), so the host runs the repeat with a deadline of its own, armed only while a key is held, on the loop's `timerfd`; X11 repeats in the server.

**Missing in `Key`** (parity rows "Keyboard layout awareness", "Keyboard scrolling"): Page Up, Page Down, Insert and the function keys. `Key` is `#[non_exhaustive]`, so adding `PageUp`, `PageDown`, `Insert` and `F(u8)` is additive (section 20). Release lane E12's task C2 also adds `PageUp` and `PageDown` ([`../plans/2026-12-11-essentials-controls.md`](../plans/2026-12-11-essentials-controls.md), task C2); whichever lands first adds them, and L2 adds only what is left.

**Physical key codes, now** (answered 2026-12-12, question 14: in L2, beside the new keys). A physical code names a key's place on the keyboard, whatever the layout: what a shortcut on letter positions, a game's WASD or a key-remapping setting needs. `Key::Char` stays the layout's character.

| Form | What | For | Against |
| --- | --- | --- | --- |
| a. A `#[non_exhaustive]` enum of key positions | `KeyCode::KeyA`, `Digit1`, `ShiftLeft`, `F1`, ... after the names of the W3C UI Events `code` values (about 150; unchecked count) | reads well in a match; the names are a known standard | a large public enum to keep; a key no variant names is lost, or needs an `Other(u32)` arm |
| b. A newtype over the USB HID keyboard usage | `KeyCode(u16)`, the usage on HID page 0x07 (keyboard and keypad), with associated constants for the keys a shortcut names (`KeyCode::A`, `KeyCode::DIGIT_1`, `KeyCode::F1`, `KeyCode::SHIFT_LEFT`, ...) and `KeyCode::UNKNOWN` (0) | one numbering every platform reaches: Apple hands the HID usage itself (`UIKeyboardHIDUsage`, read by `KeyPresses.swift`, HC §6); Linux's evdev codes (`xkb` keycode minus 8 on both Wayland and X11) and Android's scan codes, which are evdev codes too (unchecked), map through one table; Windows' scan codes with the extended bit through another; no key is lost; not an enum, so guideline 40 is untouched | a match reads constants, not variants |
| c. The platform's raw scan code | the number as it comes | nothing to map | differs per platform, so an app's shortcut is per platform: against pillar 4 |

**Recommendation: b**, `KeyCode` as a `Copy` newtype over the HID usage, with `KeyEvent::with_code(KeyCode)` and the field `code` (additive: `KeyEvent` is `#[non_exhaustive]`), the constants named after the W3C `code` names in the naming guide's case. The two tables (evdev to HID, Windows scan code to HID) are numbers only and live in `framebind-host`, so the Android host's evdev codes use the Linux table. **Secrets:** a code says which key was pressed, so in a secret field it says as much as the character does. `Key` has a hand-written `Debug` that prints `Char(_)` for a character (`text_input/mod.rs:379-390`), so `KeyEvent`'s derived `Debug` (`:399`) prints no character today. `KeyCode` gets a hand-written `Debug` of the same kind, printing `KeyCode(_)` and never the number, so `KeyEvent`'s derived `Debug` prints no code either (rule 7, guideline 37, D-SEC-12). Question 14.

**Shortcuts the system keeps.** Windows: Alt+F4 and Alt+Space (`DefWindowProc` handles `WM_SYSKEYDOWN` and `WM_SYSCHAR` the app did not take), Alt+Tab, Ctrl+Alt+Del, Win+any key and Print Screen never reach the window; F10 and a lone Alt open the window menu through `DefWindowProc` when the app does not take them. The host passes every `WM_SYSKEYDOWN` the app did not take to `DefWindowProc`, so Alt+F4 always closes. Linux: the compositor keeps its own shortcuts (Super combinations, workspace switches); the host has nothing to pass on. `framebind-core`'s field commands already follow Ctrl (`key_command`, `framebind-core/src/text_input/key_command/mod.rs:54`), which is the Windows and Linux convention, so the desktop hosts need no key rule like Apple's `keys::key_action`, except the route while a field composes (section 8).

### 7.5 Focus between windows

One window per app in the first scope. Losing the window's activation (`WM_ACTIVATE` with `WA_INACTIVE`, Wayland `wl_keyboard.leave`, X11 `FocusOut`) cancels the pointer gesture (HC §5 duty 3), sends `hover_end`, and releases held keys; it does not move the app to the background (section 14.6). Multiple windows (parity row "Multiple windows") need one `App` per window or one `App` with several roots; a second `App` in one process works (D-DESKTOP-02, 2d-3), and the host design keeps one window's state in one struct so a second window adds a second struct, not a rewrite.

**Two Vulkan backends in one process (2026-12-26): a lock comes before the second window.** The Khronos loader, which Linux and Windows use, keeps one list of every instance, driver and device of the process. Before 1.4.345 it walks that list under one lock and changes the devices and drivers in it under another, so a walk can read freed memory ([issue 1863](https://github.com/KhronosGroup/Vulkan-Loader/issues/1863), fixed by [pull request 1866](https://github.com/KhronosGroup/Vulkan-Loader/pull/1866); read in the source of 1.4.309). An instance per window does not help: the list is the process's.

- **Calls that walk it:** `vkCreateSwapchainKHR`, and `vkGetDeviceProcAddr`, which `ash` calls for every device function after `vkCreateDevice`.
- **Calls that change it unsafely:** `vkCreateDevice`, `vkDestroyDevice`, and `vkEnumeratePhysicalDevices`, which frees and unloads each driver that has no device.
- **Today no app meets it.** A process has one window, and `SurfaceSlot::create` joins the old render thread, which has dropped its backend, before the next backend is made. With two windows it takes one resize: window A's render thread makes a swapchain while the UI thread starts window B's backend, or while B's render thread drops its own.
- **The rule.** Before a host opens a second window, `framebind-render` gets one process-wide lock, on Linux and Windows only, held in three places: all of `Gpu::new`, the one `create_swapchain` call, and `Gpu::destroy`. None of the three is inside another, and no frame that keeps its swapchain takes it. It comes with a test of threads that make swapchains while others start and drop devices.
- **On Windows the lock can stop the app for ever if the UI thread waits for it plainly.** A driver may send the window a message from the render thread while it makes or destroys a swapchain (`held_backend`'s module docs) and waits for the UI thread's answer. So the UI thread takes the lock only in a wait that answers sent messages, or the backend is made on the window's render thread.
- **Android needs no lock:** its own loader keeps each instance's and device's data with the handle and has no such list.

### 7.6 Touch and pen on desktop

Touch screens: `WM_POINTER` with `PT_TOUCH` on Windows, `wl_touch` on Wayland, XInput 2.2 touch on X11, as `PointerKind::Touch` with ids from the same table. Pen: `PT_PEN` and `wp_tablet_v2` (Wayland's tablet protocol is not in the first scope) as `PointerKind::Pen`; pressure and tilt have no field in `PointerEvent` (parity row "Pen and tablet"). `Density` follows the last pointer kind only when the maintainer wants it (section 13.3).

## 8. Text input (point 5)

HC §7 is the contract: `ImeEdit` in, `PlatformRequest` out, offsets in UTF-16 units, text decoded strictly and wiped, a secret field with secure entry and no suggestions.

### 8.1 Windows: the Text Services Framework from the start

The first draft recommended IMM32 first and TSF later. The maintainer answered TSF from the start (2026-12-12, question 15). The comparison stays for the record:

| | IMM32 | Text Services Framework (TSF) |
| --- | --- | --- |
| Shape | window messages: `WM_IME_STARTCOMPOSITION`, `WM_IME_COMPOSITION` (`GCS_COMPSTR`, `GCS_RESULTSTR`, `GCS_CURSORPOS`), `WM_IME_ENDCOMPOSITION`; `ImmSetCompositionWindow` and `ImmSetCandidateWindow` | a COM text store the app implements: the input method reads and edits the app's text through it, with locks, ranges and layout queries |
| Maps to `ImeEdit` | `Compose`, `Commit`, `FinishComposing`; no surrounding text | every `ImeEdit` and `ImeText` query |
| Reach | input methods through TSF's IMM32 compatibility layer (unchecked for each current Microsoft IME) | full: reconversion, the touch keyboard's text suggestions, input methods that need the surrounding text |
| Used by | GPUI, winit (unchecked for winit) | Chromium, Firefox, WinUI's text box (unchecked) |
| Size | small | large: a COM server with reentrancy rules and lock semantics |

**The design** (TSF's interfaces from Microsoft's Text Services Framework documentation, read by the slice before it builds; unchecked here, section 23 item 16):

1. **Start.** The UI thread is a single-threaded COM apartment (`CoInitializeEx` with `COINIT_APARTMENTTHREADED` in `run`, before the window). The host creates the thread manager (`ITfThreadMgr`, `Activate`, keeping its client id) and one document manager per window (`ITfThreadMgr::CreateDocumentMgr`).
2. **The text store.** One COM object of our own, `TextStore`, implements `ITextStoreACP2` (unchecked: available from Windows 8; `ITextStoreACP` is the older form) and `ITfContextOwnerCompositionSink`. It holds no text: every read asks `App` (`App::ime_text`, `App::ime_selection`), every write becomes an `ImeEdit`. Its methods:
   - `AdviseSink` and `UnadviseSink`: keeps TSF's `ITextStoreACPSink`.
   - `RequestLock(flags)`: grants a read or read-write lock and calls the sink's `OnLockGranted` before it returns when no lock is held; inside a lock a synchronous request fails with `TS_E_SYNCHRONOUS` and an asynchronous one is queued and granted when the current lock ends (one queued grant, a bound with a named constant).
   - `GetSelection`, `SetSelection` (`ImeEdit::SetSelection`), `GetText` (`App::ime_text`), `SetText` and `InsertTextAtSelection` (below), `GetEndACP`, `GetStatus`, `QueryInsert`.
   - `GetTextExt` (a range's box: `App::ime_rect`, converted from client px to screen coordinates), `GetScreenExt` (the window's client rectangle), `GetACPFromPoint` (`App::ime_offset_at`), `GetWnd`.
   - The attribute calls (`RequestSupportedAttrs`, `RetrieveRequestedAttrs`) answer the input scope of the field (`GUID_PROP_INPUTSCOPE`: `IS_EMAIL_SMTPEMAILADDRESS`, `IS_URL`, `IS_NUMBER` from `InputKind`) and nothing else.
   - Offsets are UTF-16 units on both sides, so no conversion is needed (HC §7).
3. **The edit cookie and the lock.** A text service changes the text only inside an edit session it holds a cookie for; to our store that arrives as calls made inside a lock we granted. The store records which lock is held. While TSF holds a lock, the app's own changes are not reported; when the app changes the text or selection on its own (a `PlatformRequest::SelectionChanged`, a `StartInput`), the store calls the sink's `OnSelectionChange`, `OnTextChange` or `OnLayoutChange` only while no lock is held, and never while it holds a borrow of the host's state (the rule of `App::call_at`), because the sink can call back into the store at once.
4. **Composition ranges.** `ITfContextOwnerCompositionSink::OnStartComposition`, `OnUpdateComposition` and `OnEndComposition` tell the store which range composes. Within a composition, a `SetText` or `InsertTextAtSelection` over the composing range is `ImeEdit::Compose`, and the range itself `ImeEdit::ComposeRegion`; outside one it is `ImeEdit::Commit` (a `SetText` with empty text over a range is a selection and an empty commit); `OnEndComposition` is `ImeEdit::FinishComposing`. A composition's range is read through `ITfRangeACP::GetExtent` (unchecked that it needs an edit cookie, which the context's `RequestEditSession` gives). The mapping from the store's calls to `ImeEdit`s, and the lock bookkeeping, are pure functions tested on this Mac with recorded call sequences (HC §17 item 10).
5. **Keys.** With TSF active, a text service sees a key before the app: the loop asks `ITfKeystrokeMgr::TestKeyDown` and `KeyDown` (and the `Up` pair) for each `WM_KEYDOWN` and `WM_KEYUP`, and a key it eats goes no further (unchecked: whether `ITfMessagePump` is needed instead of `PeekMessageW`). A key it does not eat goes to `App::key_event` first, as on Apple (D-IOS-20), and the `WM_CHAR` of a key the app took is dropped, so Backspace and Enter never act twice. The route is a pure function in `framebind-windows`, tested on this Mac.
6. **The candidate window** is placed by the text service from `GetTextExt`, so no separate placement call exists.

**Secure entry (rule 8, `InputKind::holds_secret`, HC §14 duty 3).** Options: (a) **no context for a secret field**: the window's focus is associated with no document manager (`ITfThreadMgr::AssociateFocus(hwnd, None)`, or setting focus to an empty document manager), so no text service sees the keystrokes or learns from them, and characters arrive as `WM_CHAR`, wiped after `App::ime_edit`; the window's input scope is set to `IS_PASSWORD` with `SetInputScope` (`msctf.dll`) so the touch keyboard shows its password layout; (b) **the context stays, with the input scope `IS_PASSWORD`** from the store's attributes: text services are asked to treat the field as a password, which is a request, not a guarantee. **Recommendation: (a)**, the twin of the Linux choice in 8.2; on leaving the field the host restores the window's document manager. Both calls' behaviour is checked on the Windows PC (section 23 item 9).

**Size.** The text store is the largest single piece of the Windows host: W4a carries it alone (section 21.2), with the design judgment tier, and it runs only on the Windows PC.

### 8.2 Linux: Wayland text-input-v3, IBus, Fcitx or XIM

| Interface | Where | What |
| --- | --- | --- |
| `zwp_text_input_v3` | Wayland: GNOME (Mutter), KDE (KWin), wlroots compositors with an input-method frontend (unchecked per compositor) | `enable`, `set_surrounding_text` (UTF-8, at most 4,000 bytes per the protocol, unchecked), `set_content_type` (hint and purpose), `set_cursor_rectangle`, `commit`; events `preedit_string`, `commit_string`, `delete_surrounding_text`, `done` |
| IBus or Fcitx 5 over D-Bus | X11 and Wayland, where the input method framework runs | each framework's own D-Bus interface; the input method context API of IBus and Fcitx differ |
| XIM | X11 | the X Input Method protocol over X11 client messages; GPUI uses a fork of `xim-rs` |

**Recommendation: text-input-v3 on Wayland in the first text slice; XIM on X11 in the X11 slice.** text-input-v3 is the compositor's own channel to whatever input method the user runs (IBus, Fcitx, the GNOME on-screen keyboard), and it carries surrounding text and deletes, so every `ImeEdit` but `DeleteSurroundingCodePoints` has a source (the host converts byte offsets in UTF-8 to UTF-16 units at the boundary). XIM reaches IBus and Fcitx on X11 through their XIM frontends; a direct IBus or Fcitx D-Bus client would add a second path per framework. XIM is written on `x11rb` in our crate or taken from the `xim` crate (a dependency question for the X11 slice, question 16).

**Secure entry.** text-input-v3's content type has the purpose `password` and the hints `sensitive_data` and `hidden_text`; the host sends them for a secret field and sends no surrounding text (`App::ime_text` already gives bullets for a masked secret; the host sends none at all for a secret, so even the bullets' count does not leave). Whether every input method honours the hints is up to it (unchecked for IBus and Fcitx); the alternative is to disable text-input for a secret field (`disable`) and type through `wl_keyboard` with xkbcommon, which no input method then sees. **Recommendation: disable text-input for a secret field**, the Linux twin of section 8.1's choice, because a hint is only a request. On X11, XIM is not opened for a secret field.

### 8.3 Placement of the candidate window

Windows: the text service places it from the store's `GetTextExt` (8.1); Wayland: `set_cursor_rectangle` in surface-local logical units; X11 XIM: the spot location. All from `App::ime_rect`; a secret field answers `[0, y, 0, height]` (D-SEC-20), so no geometry measured from a password leaves.

### 8.4 Dead keys and compose

Windows composes dead keys in `TranslateMessage` (a `WM_DEADCHAR`, then the composed `WM_CHAR`): the host commits the composed character and shows nothing between, which is what Win32 edit controls do (unchecked against WinUI's text box). Linux without an input method: `libxkbcommon`'s compose tables (`xkb_compose_table_new_from_locale` with the locale, `xkb_compose_state_feed`) give the pending sequence and the result; the host commits the result and may show the pending dead key as composing text through `ImeEdit::Compose`, as Android's `AccentHold` does. With text-input-v3 enabled the input method composes and the host forwards.

## 9. Clipboard (point 6)

HC §8: copy, sensitive copy kept out of previews and history where the platform allows and cleared after `SENSITIVE_CLIP_MS` (60 s) if the clipboard still holds it, clear-if-ours, paste only on request, a cut that deletes only once the copy is confirmed, and a copy refused where the platform cannot keep a sensitive clip out of its history.

### 9.1 Windows

- **Copy.** `OpenClipboard(hwnd)`, `EmptyClipboard`, then the text as `CF_UNICODETEXT`. For a **sensitive** copy the host also places three registered formats: `ExcludeClipboardContentFromMonitorProcessing` (any data), `CanIncludeInClipboardHistory` (a `DWORD` 0) and `CanUploadToCloudClipboard` (a `DWORD` 0); Microsoft documents that these keep the item out of clipboard history and out of the cloud clipboard ([Clipboard Formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats), "Cloud Clipboard and Clipboard History Formats"). Other clipboard monitors (`AddClipboardFormatListener` apps) can still read it; the first format asks monitors to skip it, which a monitor may ignore.
- **Delayed rendering for a sensitive copy.** `SetClipboardData(CF_UNICODETEXT, NULL)` announces the format without data; Windows sends `WM_RENDERFORMAT` when another app pastes, and the host renders the text then from its wiped buffer. Until a paste, the secret is only in our process, in a buffer that wipes on drop. At exit (`WM_RENDERALLFORMATS`) the host renders nothing for a sensitive clip and empties the clipboard if it is still ours, so a secret never outlives the app on the clipboard. A plain copy is rendered at once, as every app does. The host's own copy is wiped once the clipboard is no longer ours (`WM_DESTROYCLIPBOARD`).
- **Clear-if-ours.** `GetClipboardSequenceNumber` after the copy identifies the clip; the clear runs only while `GetClipboardOwner()` is our window and the sequence number is unchanged. No read of the clipboard's text is needed, and no focus.
- **Expiry.** A timer on the UI thread's deadline list (the host's own, not the app's: the clear is a host duty), due 60 s after the copy. A desktop process keeps running while minimised or covered, so the clear is on time while the app runs; at exit the clear runs at once. The maintainer kept this on 2026-12-14 ([D-DESKTOP-06](../decisions.md#d-desktop-06)): the deadline and its expiry live in the shared `ClipPolicy` of `framebind-host`, each host runs one OS timer on it, and core's `ClearClipboard` request stays a second trigger, matched by serial.
- **Paste.** `GetClipboardData(CF_UNICODETEXT)` only on `PlatformRequest::Paste`, at most `MAX_PASTE_UNITS`, decoded strictly, wiped after `App::paste`.

### 9.2 Wayland

- **Copy.** A `wl_data_source` offering `text/plain;charset=utf-8` (and `UTF8_STRING`, `text/plain`), set with `wl_data_device.set_selection` and the serial of the input event that caused the copy (the protocol requires a recent serial; a copy outside an input event is refused by the compositor). The data is served on `send` from our buffer through a pipe; for a sensitive copy the buffer is the only copy we hold.
- **Clear-if-ours.** Destroying our `wl_data_source` while it is the selection unsets it (unchecked against the protocol text: question for the Linux clipboard slice to verify); a `cancelled` event says another client took the selection, and the host then drops and wipes its copy. No focus is needed to destroy a source.
- **History.** Clipboard managers read the selection through `ext_data_control_v1` or `zwlr_data_control_manager_v1` where the compositor offers it. KDE's Klipper skips an offer that carries the MIME type `x-kde-passwordManagerHint` with the data `secret` (KeePassXC uses it; unchecked). The host adds that type to a sensitive copy. No protocol lets a client keep a selection from every manager, so HC §8's rule "where the platform cannot keep a sensitive clip out of clipboard history, the host refuses the copy" applies: **options:** (a) refuse a sensitive copy on Wayland, (b) allow it with the hint and the 60 s clear, and write the limit down (a manager that ignores the hint keeps the secret). **Recommendation: (b)**, because the managers that keep history are user-installed tools the user chose (GNOME has none by default, unchecked), and (a) removes copying a revealed password on every Linux desktop; the limit goes into HC §14. Question 17 lists the options in the same order.

### 9.3 X11

Copy: the host takes the `CLIPBOARD` selection (`SetSelectionOwner`) and serves `UTF8_STRING` and `text/plain;charset=utf-8` on `SelectionRequest`, with `INCR` transfers for large text. Clear-if-ours: `GetSelectionOwner` is our window, then `SetSelectionOwner(None)`. Clipboard managers on X11 ask for the data at once (`CLIPBOARD_MANAGER` and the `SAVE_TARGETS` protocol at exit); the host does not hand a sensitive clip to `SAVE_TARGETS`, adds `x-kde-passwordManagerHint`, and the limit is as on Wayland.

### 9.4 The primary selection

Linux's middle-click paste: X11's `PRIMARY` selection and Wayland's `zwp_primary_selection_device_manager_v1`. A selection in a field would become the primary selection as the user selects, so a secret field's selection must never be offered. **Recommendation: not in the first scope** (parity row "Primary selection (Linux)", Not planned); when added, a secret field never sets it and a masked field's selection is not text the host has.

## 10. Accessibility (point 7)

The tree is AccessKit's (`framebind-core/src/accessibility`); Android wraps the patched `accesskit_android`, and Apple has its own adapter on `objc2` (D-IOS-21) because `accesskit_ios` brought a second `objc2` family and four gaps.

### 10.1 The options

| | AccessKit's adapters | Our own adapters, as on Apple |
| --- | --- | --- |
| Windows | `accesskit_windows` 0.35.2: depends on `accesskit ^0.25.2`, `accesskit_consumer ^0.39.2`, `windows ^0.62.0`, `windows-core ^0.62.0`, `hashbrown ^0.17`, `static_assertions` (crates.io, published 2026-10-25, MIT OR Apache-2.0, minimum Rust 1.87). It admits the workspace's pins `accesskit =0.25.2` and `accesskit_consumer =0.39.2`; 0.35.3 (2026-12-06) needs `accesskit_consumer ^0.39.3`, a pin bump. About 21 crates in all, of which the `windows` 0.62.2 family is the host's own (section 5.2), so the adapter adds `accesskit_windows`, `hashbrown`, `foldhash`, `static_assertions` and `uuid` (approximate) | a UI Automation provider (`IRawElementProviderSimple`, `IRawElementProviderFragment`, `IRawElementProviderFragmentRoot`, the control patterns) as COM objects on the `windows` crate: thousands of lines (unchecked estimate from the Apple adapter's 2,450) |
| Linux | `accesskit_unix` 0.24.1: `accesskit ^0.25.2`, `accesskit_atspi_common ^0.21.1`, `atspi ^0.29`, `zbus ^5.19`, `futures-lite`, `serde`, and by its default feature `async-io` the `async-executor`, `async-channel`, `async-task` and `futures-util` crates (published 2026-10-25, MIT OR Apache-2.0, minimum Rust 1.87). 0.24.2 (2026-12-06) needs `accesskit_atspi_common ^0.21.2`, which needs `accesskit_consumer ^0.39.3`; 0.24.1 takes `accesskit_atspi_common` 0.21.1, which needs `^0.39.2`, so 0.24.1 is the newest that keeps the workspace's pin `accesskit_consumer =0.39.2` (crates.io dependency lists). Moving to 0.24.2 and `accesskit_windows` 0.35.3 means one pin bump of `accesskit_consumer` to 0.39.3 for every host, Android's vendored adapter and Apple's glue included, a change of its own. About 86 crates in all, among them `zbus` 5.19.0, `zvariant`, `async-io`, `async-process`, `async-signal`, `blocking`, `polling`, `event-listener`, `serde`, `toml_edit` and `winnow` (build-time, through `proc-macro-crate`), `phf` and `uuid` (approximate) | an AT-SPI server over D-Bus: needs a D-Bus client either way (`zbus`, or our own D-Bus wire code over the session bus socket) |

**Licences.** Every crate of both adapters' sets above (the `windows` family, `accesskit_*`, `hashbrown`, `foldhash`, `static_assertions`, `uuid`, and the `zbus`, `zvariant`, `atspi`, `async-*`, `blocking`, `polling`, `event-listener`, `serde`, `toml_*`, `winnow`, `phf` and `tracing` crates of the Linux set) carries one of `deny.toml`'s allowed licences or offers one, read on crates.io for each crate in the counts.

**`accesskit_unix` and D-REUSE-03.** D-REUSE-03 says "The core is plain blocking code on its own threads; threads talk through bounded channels", and rejects an async runtime for fewer dependencies and less memory. `accesskit_unix` runs `zbus` on an executor of its own (`async-executor`, `async-io`, `blocking`), on threads the adapter and `zbus` start (unchecked: their names and bounds are not read here). The core stays as it is, but the Linux host's process then holds an async runtime, which bends D-REUSE-03's reason (dependencies, memory) if not its words. Recommending it is a change to D-REUSE-03 for the Linux host, stated as such: the decision would read that the framework's own code has no async runtime, and a platform adapter may bring one on its own threads where the platform's only interface is an asynchronous bus. Rule 29 (a named, bounded thread with an end) is then checked in the adapter's and `zbus`'s source in the slice.

**The alternative: blocking D-Bus wire code of our own.** D-Bus is a documented wire protocol over a Unix socket: authentication (`EXTERNAL`), message headers, the type signature marshalling, and method calls, replies and signals ([D-Bus specification](https://dbus.freedesktop.org/doc/dbus-specification.html), unchecked here). A blocking client on one named thread, with `rustix` for the socket, is a few thousand lines (unchecked estimate) and keeps D-REUSE-03 whole; but AT-SPI is then also ours, since `accesskit_unix` is built on `zbus`: the adapter becomes our own, as on Apple (D-IOS-21), on `accesskit_atspi_common` (which holds the tree mapping without the bus) or without it. Cost: the largest Linux slice of all, and a D-Bus implementation to keep.

**D-Bus beyond accessibility.** The Linux host needs D-Bus for more than AT-SPI: the settings portal (dark mode, accent, contrast, reduced motion; section 13.4), the session lock (logind), and the plugins of section 15 (file chooser portal, notifications, open URI). One D-Bus client for all of them is cheaper than several. `zbus` 5.19 is the one `accesskit_unix` brings; `zbus::blocking` gives blocking calls that the host makes off the UI thread; the blocking API runs the same executor inside (unchecked). Its newest release is 6.6.0 (2026-11-30, minimum Rust 1.89); `accesskit_unix` 0.24 needs `^5.19`, so the host takes 5.19 with it.

**Recommendation.** Windows: `accesskit_windows` 0.35.2, pinned, in the accessibility slice (question 18); no gap like Apple's `objc2` conflict exists, and the slice runs the gallery's pages under Narrator and Accessibility Insights, a Microsoft tool (question 20), to find gaps of the kind D-IOS-21 found, deciding then whether a patch or our own adapter is needed. Linux: `accesskit_unix` 0.24.1 with `zbus` 5.19, pinned, as the host's one D-Bus client, with the change to D-REUSE-03 stated above (question 19); checked under Orca. Both adapters follow the core slices; R-DESK-4 is part of this spec's slices, not a later item (parity question 15).

### 10.2 Wiring

Windows: `WM_GETOBJECT` with `UiaRootObjectId` returns the adapter's provider (`accesskit_windows::Adapter`); the adapter is made only when a client asks (that message is the activation), as Android activates on a service. Linux: the adapter registers on the accessibility bus when the AT-SPI bus says a screen reader is on (`org.a11y.Status.IsEnabled`, unchecked name). Both use `framebind-host`'s `Pacing` and `PendingEvents` for HC §11's routine and urgent changes, as Android does. On every move to the background (section 14.6) the adapter is replaced with a fresh one holding the masked tree (HC §13). A masked secret is bullets in the tree (D-SEC-23's rule on Apple); UI Automation's `IsPassword` property is set for a secret field (AccessKit's `Node::set_protected`, unchecked mapping) so Narrator reads "password" and no characters.

## 11. System fonts (point 8)

HC §10: the host finds the system fonts and an ordered fallback chain, maps the files without heap copies where the platform allows, and the fallbacks are read on a worker. The text crate's entry for a list a platform gives is `FontCollection::from_chain(primary, fallbacks, prefer_lang, load)` with `ChainFont { file, face: FaceName, langs }` (`framebind-text/src/fallback/chain/mod.rs`), which the Apple host uses.

### 11.1 What the hosts need from lane G2

Lane G2 moves the `fonts.xml` parser out of `framebind-text` behind a font-list trait. The desktop hosts do not parse `fonts.xml`; they need only what Apple uses: **a host-given chain**, a primary entry and fallback entries, each a file path, a face by index or PostScript name, and language tags, plus a loader the worker calls. If G2's trait is the port through which a host hands its list to the text crate, the desktop hosts implement it; if `from_chain` stays the port, they call it. Either way the interface the desktop needs is the one that exists today, so **desktop fonts wait for lane A's commit (to build on the moved crates), not for G2.** The request to G2's designer is that `ChainFont`, `FaceName` and the loader closure keep their meaning. This document designs nothing inside the text crate.

### 11.2 Windows: DirectWrite

The host asks DirectWrite for the system font collection (`IDWriteFactory::GetSystemFontCollection`) and the system fallback (`IDWriteFactory2::GetSystemFontFallback`). The fallback is a per-text query (`IDWriteFontFallback::MapCharacters`), not a list, so the host builds the chain the Apple host builds from CoreText's cascade: the primary is Segoe UI (the face DirectWrite maps for the UI locale; unchecked that Windows 11's UI face is "Segoe UI Variable", a variable font with `wght`), and the fallbacks are the faces `MapCharacters` returns for one probe text per script (Latin, Greek, Cyrillic, Arabic, Hebrew, Devanagari, Thai, Han for the user's language, Hiragana, Hangul, emoji), each with its language tag; the probe kinds are the Apple host's (`framebind-apple/src/fonts`). For each face the file path comes from `IDWriteFontFace::GetFiles` and `IDWriteLocalFontFileLoader::GetFilePathFromKey`, and the face index from `GetIndex`. Emoji: Segoe UI Emoji is a COLR font (v0, and v1 in recent Windows 11 builds; unchecked), which `framebind-text` draws.

**Mapping on Windows.** `framebind-host/src/mapped_file` maps with `mmap` on Android, Linux, macOS and iOS; on Windows `map_font` returns `None` and every font file is read onto the heap (the `_` arm of its `cfg_select!`). Windows' CJK fonts are tens of MB (Microsoft YaHei, Yu Gothic, Malgun Gothic; unchecked sizes). **Proposal:** a Windows arm in `mapped_file`: `CreateFileW` (read, share read, `OPEN_EXISTING`, `FILE_FLAG_OPEN_REPARSE_POINT` so a link is not followed), `CreateFileMappingW` (`PAGE_READONLY`), `MapViewOfFile` (`FILE_MAP_READ`), and `UnmapViewOfFile` on drop, with its own `extern "system"` declarations, as the `mmap` module declares its own (the maintainer's choice there: no new dependency). Allowed folder: `%WINDIR%\Fonts` (`C:\Windows\Fonts`), which a standard user cannot write. Fonts a user installed for themselves live in `%LOCALAPPDATA%\Microsoft\Windows\Fonts`, which the user can write; such a file is read (bounded by `MAX_FONT_BYTES`) rather than mapped, so a file swapped after the check cannot change under a mapping, and every font goes through the hostile-font pre-pass either way (D-SEC-05). This adds `unsafe` to `framebind-host` (rule 9's list gains the Windows mapping) and is a `framebind-host` change (section 20).

### 11.3 Linux: fontconfig

| Option | What | Cost |
| --- | --- | --- |
| a. `libfontconfig` through our own declarations, loaded at run time | `FcFontSort` on the pattern `sans-serif` with the user's language gives the ordered list with file, index and languages: exactly `ChainFont`'s fields | `unsafe` C calls in `framebind-linux`; `libfontconfig` is on every desktop Linux |
| b. a fontconfig crate (`fontconfig` with `yeslogic-fontconfig-sys`) | the same calls, bound by a crate | a dependency (rule 3); links at build time unless its `dlopen` feature is on (unchecked) |
| c. read fontconfig's XML and the font folders ourselves | no C | a large parser of fontconfig's rules, and different results from every other app |

**Recommendation: a.** It gives the same chain every GTK and Qt app gets, needs no build-time library, and the calls are few (`FcInitLoadConfigAndFonts`, `FcPatternCreate`, `FcPatternAddString`, `FcConfigSubstitute`, `FcDefaultSubstitute`, `FcFontSort`, `FcPatternGetString`, `FcPatternGetInteger`, the destroy calls). `FcFontSort` returns every installed face in preference order, hundreds on a desktop with many fonts, so the host keeps at most `MAX_FONT_ENTRIES` of them, a named constant shared with the Apple host's limit of the same name (64, `framebind-apple/src/lib.rs`; HC §10), and counts the rest as `fonts_skipped=<n>` (guideline 36: the bound, its behaviour at the bound, a row in `architecture.md` §14). The same bound applies to the Windows chain of 11.2. The worker reads the fallbacks as on Android. Question 21.

**Mapping on Linux.** `MappedFile::open` today allows only Android's partitions (`/system`, `/system_ext`, `/product`, `/vendor`); the Linux host calls `MappedFile::open_in` with its own list, `/usr/share/fonts` and `/usr/local/share/fonts` (root-owned on every distribution; unchecked for immutable distributions), and in a Flatpak sandbox `/run/host/fonts` and `/usr/share/fonts` of the runtime. Fonts in the user's folders (`~/.local/share/fonts`, `~/.fonts`) are writable by the user and are read, not mapped, as on Windows.

`open_in` does not itself refuse a writable folder: its documentation makes that the caller's duty ("name only folders the process cannot write", `mapped_file/mmap/mod.rs:101-106`), and `under_folders` compares path components only (`mmap/mod.rs:236-250`). On Android the four partitions are read-only by the platform, and on Apple the system font folders are on the sealed system volume, so the duty holds by construction there. On Linux it does not: `/usr/local/share/fonts` can be writable by a local admin group, an immutable distribution can mount `/usr` differently, and a Flatpak runtime's folders are the runtime's. **Proposal:** at start the Linux host checks each listed folder once and drops any the process can write (`access(folder, W_OK)` through `rustix`, and the owner and mode bits from `fstat`: not owned by root, or group or world writable, is dropped), logging `font_dir_skipped=<n>`; files under a dropped folder are read, not mapped. The Windows list of 11.2 gets the same check (`%WINDIR%\Fonts`'s owner and DACL, read with `GetNamedSecurityInfoW`; unchecked as the call to use). The check narrows the window between check and open; it does not close it for a folder whose rights change later, which is the documented limit of `open_in`.

## 12. DPI and monitors (point 9)

**Windows.** The process declares per-monitor v2 awareness. Options: an application manifest embedded at link time (Microsoft's recommended way; needs a resource compiler step: `rc.exe` or a crate such as `embed-resource`, a tool or dependency under rule 3), or `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` as the first call of `run`, before any window. **Recommendation: the call**, since it needs no build step; the manifest comes with packaging (section 17), which needs one anyway for MSIX. The scale is `GetDpiForWindow / 96`; `WM_DPICHANGED` gives the new DPI and a suggested rectangle, which the host applies with `SetWindowPos`, then calls `App::set_viewport` with the new size and scale (a resize and a scale change in one call), so a move between monitors of different scale lays the tree out once.

**Wayland.** `wp_fractional_scale_v1` gives the preferred scale in 120ths; the buffer is the logical size times the scale, rounded, and `wp_viewporter` maps it back to the logical size. Without the protocol, `wl_surface.preferred_buffer_scale` (`wl_surface` version 6) or the scale of the outputs the surface is on gives an integer scale. A move to another output sends a new preferred scale, which the host passes to `App::set_viewport`.

**X11.** One scale for the whole screen: `Xft.dpi` from the `RESOURCE_MANAGER` property divided by 96 (GNOME and KDE set it), else 1. X11 has no per-monitor scale that apps agree on; the host does not invent one.

**Monitor list and placement** (parity row): not in the first scope. A window opens where the window manager places it, at a default size of 1,024 by 720 dp (unchecked against the twins' default sizes; the twins and the gallery use the same size for comparisons).

## 13. Window chrome, `Env` and density (point 10)

### 13.1 Windows

The system frame (`WS_OVERLAPPEDWINDOW`), with the title bar following the app's theme: `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE, TRUE)` while `Env::dark` is true ([DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute), the value 20, supported from Windows 11 build 22000; on Windows 10 the title bar stays light, 14.11). The window's background before the first frame is `HostCore::page_color(dark)` (a brush in `WM_ERASEBKGND`), as the Apple layer's. A custom title bar (parity row) is not in the first scope; when added it uses `DwmExtendFrameIntoClientArea` and `WM_NCHITTEST`, and the app draws the caption with a framework widget.

### 13.2 Linux decorations

KDE and wlroots compositors offer server-side decorations through `zxdg_decoration_manager_v1`; GNOME's Mutter offers none, so on GNOME (the default desktop of Ubuntu and Fedora Workstation; unchecked for current releases) a Wayland window has no title bar, no close button and cannot be moved unless the client draws them.

| Option | What | Cost |
| --- | --- | --- |
| a. A title bar drawn by the framework | the host asks for server-side decorations; where refused, it sets a top inset in `Env::safe_area` and the app draws a header bar (a widget, `window_bar`, in `framebind-widgets`), whose buttons and drag area ask for window actions; the host maps them to `xdg_toplevel.move`, `resize`, `set_minimized`, `set_maximized` and close | a widget, and a way for the app to ask for a window action: (a1) new `PlatformRequest` variants, a breaking change, since `PlatformRequest` is exhaustive (guideline 40) and Android and Apple must add arms that ignore them; or (a2) a pull of its own, `App::take_window_requests() -> Vec<WindowRequest>`, which only the desktop hosts call, as `App::cursor()` is a pull no phone host reads (HC §5): additive. Guideline 40 names exactly eight exhaustive host-facing enums, so `WindowRequest` is either `#[non_exhaustive]` (a2a: the rule stands, and a host matches it with a wildcard arm, so a new window action can reach a host that ignores it silently) or exhaustive (a2b: the rule changes to nine enums, and a new action is a compile error in every desktop host, which is guideline 40's reason for the eight) |
| b. `libdecor` | the C library SDL and GLFW use; its GTK plugin draws a GNOME title bar in a subsurface | a C library at run time with its own use of `libwayland-client` (our Wayland connection would have to be the C one); its look is GTK's, not the app's |
| c. No decorations | the window manager's keyboard shortcuts move and close it | not acceptable for native feel |

**Recommendation: a, with the pull, and the enum exhaustive (a2b),** a change to guideline 40's list that the maintainer decides: a window action a host drops without a word is a header bar button that does nothing. The header bar is the app's own (it follows the look, as libadwaita apps' header bars do), the same widget serves Windows' custom title bar later, the host keeps one Wayland connection, and the pull changes no existing host. Question 22. The first Wayland slice is checked headless in weston, where decorations do not matter, and by eye on KDE, which offers server-side decorations, so it does not wait for the header bar.

X11: the window manager draws the frame (`_NET_WM_NAME` and `WM_CLASS` set); `_GTK_THEME_VARIANT` = `dark` asks GNOME's X11 window manager for a dark frame (unchecked).

### 13.3 Density

`Density::Compact` on both desktops (24 dp touch targets), set by `App::set_density` at start, as the Apple host does on the Mac idiom. A touch-first device (a Windows tablet in tablet posture) could take `Touch`; the first scope sets `Compact` always, and a rule from the last pointer kind or Windows' `UIViewSettings.UserInteractionMode` is a later choice.

### 13.4 Settings into `Env`

| `Env` value | Windows source | Linux source |
| --- | --- | --- |
| `system_dark` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme` (a `DWORD`; 0 is dark), read at start and on `WM_SETTINGCHANGE` with `ImmersiveColorSet` (unchecked message text) | the settings portal: `org.freedesktop.appearance` `color-scheme` (1 is dark), read through `org.freedesktop.portal.Settings.Read` and followed through its `SettingChanged` signal; X11 without the portal: the GTK theme's name ending in `-dark` (unchecked) |
| accent (not in `Env`; parity row "System accent colour", Not planned) | `UISettings.GetColorValue(UIColorType::Accent)` (WinRT) | `org.freedesktop.appearance` `accent-color` |
| `increase_contrast` | `SystemParametersInfoW(SPI_GETHIGHCONTRAST)` with `HCF_HIGHCONTRASTON` | `org.freedesktop.appearance` `contrast` (1 is high); where the portal has no `contrast`, GNOME's `org.gnome.desktop.a11y.interface` `high-contrast` |
| `font_scale` | `UISettings.TextScaleFactor` (Settings, Accessibility, Text size), on its `TextScaleFactorChanged` event | `org.gnome.desktop.interface` `text-scaling-factor` through the portal's settings (GNOME only; KDE scales fonts by DPI) |
| `system_reduce_motion` | `SPI_GETCLIENTAREAANIMATION` false | `org.gnome.desktop.interface` `enable-animations` false; `org.freedesktop.appearance` `reduced-motion` where the portal has it (`u`, 1 is reduced motion; checked in the portal's interface file, 2026-12-20) |
| `reduce_transparency` | `HKCU\...\Themes\Personalize\EnableTransparency` 0 | none |
| `power_saving` | `GetSystemPowerStatus` `SystemStatusFlag` (energy saver) | the portal's `org.freedesktop.portal.PowerProfileMonitor` `power-saver-enabled` (`b`, read with `org.freedesktop.DBus.Properties.Get` and followed through `PropertiesChanged`), which follows `power-profiles-daemon`'s power-saver profile: on the session bus, so one connection serves every setting, and reachable from a Flatpak sandbox, where the system bus often is not |
| `density` | `Compact` | `Compact` |
| `safe_area` | 0, or the header bar's height while a custom title bar is drawn | 0, or the header bar's height on a compositor without server-side decorations (13.2) |
| `keyboard_inset` | 0 (the touch keyboard overlaps without an inset API in Win32; unchecked) | 0 |
| locale (not in `Env`, R-CORE-26) | `GetUserDefaultLocaleName` for the font chain's language | `LC_ALL`, `LC_MESSAGES`, `LANG` for the font chain's language |

The Linux sources are D-Bus calls, so they come with the D-Bus client of section 10.1. The Linux host reads them with one `ReadAll` of the three namespaces beside the power `Get`, both at once, on its `framebind-dbus` thread, through `zbus`'s async API inside `zbus::block_on` with every wait raced against the host's close (task L3b). Without a bus or a portal it keeps the defaults (light, no contrast, scale 1, animations on) and logs `settings=defaults` once.

## 14. Security duties per OS (point 11)

HC §13 and §14, duty by duty. Where an OS cannot meet a duty, the limit is written into HC §14 with the host (duty 1 asks for that).

### 14.1 Screen capture and the switcher

| | Windows | Wayland | X11 |
| --- | --- | --- | --- |
| What the platform allows | `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)`: the window "does not appear at all" in captures; from Windows 10 2004; on older systems the value acts as `WDA_MONITOR` (the window shows black). It works only while DWM composes, and Microsoft says it is not a security feature: "there is no guarantee [...] will strictly protect windowed content" ([SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)) | a client cannot read another client's pixels; screenshots and screen casts go through the compositor or the screencast portal, with the user's consent; no protocol lets a client exclude its window from a capture the user started (unchecked against the current protocol list) | any client can read the root window's pixels (`GetImage`); nothing protects a window |
| What the host does | sets `WDA_EXCLUDEFROMCAPTURE` before the window is shown, unless the build allows screenshots. Android's switch is the Gradle property `framebind.allowScreenshots`, set by `scripts/build-android.sh --allow-screenshots` for local test builds only. The desktop twin: a Cargo feature `allow-screenshots` of `framebind-windows`, off by default, which `scripts/build-desktop.sh --allow-screenshots` turns on for a local test build; with it on, the host logs `screenshots=allowed` at start, so a log shows such a build. A release route of the script refuses the flag | nothing to set; writes the limit down | nothing possible; writes the limit down |
| The switcher | Alt+Tab and the taskbar thumbnail use DWM's copy of the window; an excluded window shows no content there (unchecked) | the compositor's overview shows live windows; the masked frame of 14.6 covers a revealed secret only when the window is in the background by 14.6's rule | as Wayland |

Windows Recall (Copilot+ PCs) snapshots the screen; Microsoft states that content protected with display affinity is not saved (unchecked; the slice cites Microsoft's Recall documentation when it builds the duty).

### 14.2 Content capture and assistants

Windows: UI Automation clients read the accessibility tree (that is its purpose); a masked secret is bullets there and `IsPassword` is set (section 10.2). Linux: AT-SPI likewise. No other capture channel exists on either for a window that draws its own pixels.

### 14.3 The page lock

| | Windows | Linux |
| --- | --- | --- |
| Call | `VirtualLock` and `VirtualUnlock` | `mlock` and `munlock`, as Android and Apple |
| Bound | the process's minimum working set (default about 200 KB, minus some pages: [VirtualLock](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtuallock), unchecked figures); `SetProcessWorkingSetSize` raises it | `RLIMIT_MEMLOCK` (8 MiB on systemd distributions since systemd 253, unchecked; 64 KiB on older ones) |
| Where | a Windows kernel in `framebind-host/src/page_lock/` beside `posix.rs`, with `VirtualLock`'s semantics: a page is locked once however often it is asked, and `VirtualUnlock` of a page not locked fails (unchecked), so the existing `PageBook` counting holds as it does for `mlock` | `posix.rs` with Linux's constants (`RLIMIT_MEMLOCK` 8, `_SC_PAGESIZE` 30 on glibc; unchecked), by widening its `cfg(any(target_os = "android", target_vendor = "apple"))` to Linux |

Both are `framebind-host` changes (section 20); the Windows one adds `unsafe` there and its `limit_line` reads the working set's minimum. The host raises the working set minimum by `MAX_LOCKED_PAGES` pages at start (bounded, logged as `memlock_kib=<n>`).

### 14.4 `ZeroOnFree`, panics and crash dumps

`ZeroOnFree` is a `GlobalAlloc` wrapper with no platform code (`framebind-host/src/zero_on_free/mod.rs`), so the desktop `app!` installs it unchanged. The panic hook prints file and line only (D-SEC-16); `panic = "unwind"` stays.

Crash dumps carry memory, so a dump can hold a secret:

- **Linux:** `prctl(PR_SET_DUMPABLE, 0)` at start makes the process undumpable: no core file, and another process of the same user cannot attach with `ptrace` or read `/proc/<pid>/mem` (Linux `prctl(2)`, unchecked here). It also stops a debugger from attaching, so a debug build leaves it off and a release build sets it unless the app names an opt-out, as `zero_on_free = off` is named. Recommendation: on in release builds.
- **Windows:** Windows Error Reporting writes a minidump on a crash; `WerSetFlags(WER_FAULT_REPORTING_FLAG_NOHEAP)` asks it to leave the heap out (unchecked flag name and effect), and a full dump needs the user's `LocalDumps` registry setting. `SetErrorMode(SEM_NOGPFAULTERRORBOX)` is not used: the user sees the crash. Recommendation: the no-heap flag at start.

The existing `prctl` in `framebind-host/src/thread_name` sets the render thread's name on Android only; the standard library names threads on Linux and Windows from `Builder::name` (`pthread_setname_np`, `SetThreadDescription`), so the desktop needs no change there. Questions 25 and 26 cover the two crash-dump settings.

### 14.5 Secure entry and the clipboard

Sections 8.1 and 8.2 (no input method sees a secret field) and section 9 (history formats, delayed rendering, clear-if-ours, the Linux limit).

### 14.6 What "background" means on a desktop

HC §13 masks revealed secrets, wipes, replaces the accessibility adapter and purges the renderer "on every move to the background". A phone app is in the background when it is not on screen. A desktop window can be minimised, hidden, covered, on another virtual desktop, or behind a locked session.

| State | Windows signal | Linux signal | Background? |
| --- | --- | --- | --- |
| Minimised | `WM_SIZE` with `SIZE_MINIMIZED`; `IsIconic` | X11: `_NET_WM_STATE_HIDDEN` or an unmap; Wayland: no minimised state is sent to the client; `xdg_toplevel` state `suspended` (xdg-shell version 6) says the surface is not visible (unchecked per compositor) | yes |
| Session locked or the screen saver on | `WTSRegisterSessionNotification`: `WTS_SESSION_LOCK` | logind's `Lock` signal on the session object, or `org.freedesktop.ScreenSaver` `ActiveChanged` over D-Bus | yes |
| Covered by another window, or another virtual desktop | none reliable (DWM cloaking: `DWMWA_CLOAKED` for another virtual desktop) | Wayland: frame callbacks stop; X11: `VisibilityNotify` | no (a covered window is one click away; masking it would mask on every window switch) |
| Lost focus | `WM_ACTIVATE` inactive | keyboard leave, `FocusOut` | no, by default |
| Closing | `WM_CLOSE`, `WM_QUERYENDSESSION`/`WM_ENDSESSION` | `xdg_toplevel.close`, `WM_DELETE_WINDOW`, logind `PrepareForShutdown`, `SIGTERM` | yes, then exit |

**Recommendation:** background is minimised, hidden, suspended (Wayland) or a locked session; focus loss is not. An app that wants a stricter rule (a vault that masks on every focus loss) gets an additive `AppConfig` option, `mask_on_focus_loss(true)`, which the desktop hosts read (Android and Apple have no such state). Question 28.

On a move to the background the host runs `HostCore::foreground(false)`'s sequence (the masked frame, the wipe, a fresh accessibility adapter, one purge) exactly as Android does; the render thread and the swap chain live on (a minimised window keeps its surface), and no frame or deadline is reported until the return.

### 14.7 Close and session end

A close request (the window's close button, Alt+F4, `xdg_toplevel.close`, `WM_DELETE_WINDOW`) closes the window: the host runs the background sequence, clears a sensitive clip that is still ours (section 9), closes the plugin queue, stops the render thread, destroys the window and returns from `run`. A veto (parity row "Close request with veto") needs a core API and is not in the first scope. Session end: `WM_QUERYENDSESSION` answers true and `WM_ENDSESSION` runs the same close; on Linux, `SIGTERM` (through a `signalfd` or a self-pipe on the loop, not a handler that does work) and logind's `PrepareForShutdown(true)` (with a delay inhibitor taken at start, released after the close; unchecked that an app may take one without privilege) run it.

### 14.8 Obscured touches and overlays

HC §14 duty 11 (another app's window must not act on the app) is Android's. Windows has no flag for input through another app's transparent window, and a desktop's windows overlap by design; Linux likewise. The limit is written down; no filter is built.

### 14.9 Panics at the boundary

HC §14 duty 7: no unwind crosses into the platform. Since Rust 1.81 a panic that reaches an `extern "C"` or `extern "system"` function's boundary aborts the process (unchecked against the Rust reference's wording), so every entry the OS calls runs its body inside `catch_unwind` and drops the payload with `framebind_text::unwind::drop_panic_payload` (guideline 53), as Android's `guarded` does for each JNI export and Apple's for each C export. The entries:

| Entry | Windows | Linux | On a panic |
| --- | --- | --- | --- |
| The window procedure | `extern "system" fn wnd_proc` for every message | not applicable | log `panic=wnd_proc`, answer the message with `DefWindowProcW`'s result, and close the window through the close path of 14.7 (the app's state is not trusted after a panic) |
| COM callbacks | TSF's calls into our `TextStore` (every `ITextStoreACP2` and `ITfContextOwnerCompositionSink` method), DirectManipulation's `IDirectManipulationViewportEventHandler`, UI Automation's providers (inside `accesskit_windows`, which guards its own; unchecked), DirectWrite's file loader if one is written | not applicable | return `E_FAIL`, log `panic=<interface>`, close as above |
| The vsync thread | its loop | not applicable | as any framework thread: `catch_unwind` around the loop, the payload dropped, the thread ended and the window told |
| Event dispatch | not applicable | the `wayland-client` dispatch closures (`Dispatch::event`), the X11 event loop's handlers, the `timerfd` and `eventfd` handlers | log `panic=dispatch`, close as above |
| D-Bus callbacks | not applicable | signal handlers on the `zbus` connection (settings changed, session lock), and the adapter's (inside `accesskit_unix`; unchecked) | log `panic=dbus`; the callback runs on the D-Bus thread and only sends a message to the UI thread, so a panic there loses that message only |
| `main` | `run`'s own body | the same | the process exits with a fixed code after the panic hook's `panic_at=` line |

Each guard has a test that makes its body panic and checks the fallback answer and the log line, as `framebind-apple/src/ffi/tests.rs` does for the C exports; the window procedure's test calls the Rust function behind it with numbers, not through Win32, so it runs on this Mac.

### 14.10 Hostile input and logging

Every value from a window message, a Wayland event, an X11 event, a D-Bus reply and a clipboard read is checked in Rust before it reaches `App` (HC §14 duty 6), with the same negative tests as `jni_rejects_bad_values`. Logs: fixed kinds and numbers only (HC §15), written to standard error on Linux (journald keeps it when the app runs under systemd; unchecked for desktop launches) and through `OutputDebugStringW` on Windows (a debugger or DebugView shows it), with no file written by the host.

### 14.11 Windows versions: each API's minimum, and the limit below it

The oldest Windows is Windows 10 version 1809 (answered 2026-12-12, question 44). Where a build lacks an API, the host runs without it, logs one fixed line at start (`limit=<name>`), and the limit is written into HC §14 for Windows; it never refuses to start. The minimums, from Microsoft's documentation where a link is given:

| API | Minimum | Below it | Source |
| --- | --- | --- | --- |
| `WDA_EXCLUDEFROMCAPTURE` (14.1) | Windows 10 version 2004 | 1809 to 1909: the value acts as `WDA_MONITOR`, so a capture shows the window black instead of leaving it out; logged `limit=capture_monitor` | [SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) |
| The clipboard history and cloud formats (9.1) | clipboard history and the cloud clipboard came with Windows 10 version 1809, which the formats page links | below 1809 there is no history to keep a clip out of; whether every 1809 build honours all three formats is unchecked | [Clipboard Formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats) and its link to "What's new in Windows 10, version 1809" |
| `DCompositionWaitForCompositorClock` (6.6) | Windows build 22000 (Windows 11) | Windows 10: the vsync thread waits with `DwmFlush` instead; logged `limit=vsync_dwmflush`; frames are paced, the timing is coarser (unchecked how much) | [DCompositionWaitForCompositorClock](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-dcompositionwaitforcompositorclock) |
| `DWMWA_USE_IMMERSIVE_DARK_MODE` (13.1) | Windows 11 build 22000 | Windows 10: the title bar stays light in dark mode (an undocumented value on older builds is not used); logged `limit=light_title_bar` | [DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute) |
| `SetProcessDpiAwarenessContext` with per-monitor v2 (12) | Windows 10 version 1703 | not reached (below 1809) | [SetProcessDpiAwarenessContext](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setprocessdpiawarenesscontext) |
| `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` (6.6) | Windows 10 version 1803 | not reached | [CreateWaitableTimerExW](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createwaitabletimerexw) |
| `EnableMouseInPointer`, `WM_POINTER`, DirectManipulation (7.2, 7.3) | Windows 8 (unchecked) | not reached | |
| TSF; `ITextStoreACP2` (8.1) | TSF since Windows XP; `ITextStoreACP2` Windows 8 (unchecked) | not reached | |
| `IDWriteFactory2::GetSystemFontFallback` (11.2) | Windows 8.1 (unchecked) | not reached | |
| `UISettings.TextScaleFactor` (13.4) | Windows 10 (unchecked which version) | if absent on 1809, the text size stays 1 and `limit=text_scale` is logged | |
| Flip-model `DXGI_SWAP_EFFECT_FLIP_DISCARD` (6.3) | Windows 10 (unchecked) | not reached | |
| `VirtualLock`, `WerSetFlags`, `SetInputScope` (14.3, 14.4, 8.1) | Windows Vista or older (unchecked) | not reached | |

**Test versions.** Windows 10 1809 (the oldest), Windows 10 22H2 (the last Windows 10 release, unchecked as the last), and the current Windows 11 on the Windows PC. Without a Windows virtual machine (question 40), the older two need another installation: question 47.

## 15. Plugins on desktop (point 12)

On Android a plugin is a Rust crate on `Channel` plus a Kotlin module; on Apple the Swift half is designed. On a desktop there is no second language: D-PLUGIN-15 ("Rust first for platform access") says a capability with a native or Rust API is reached from Rust, and on Windows and Linux every capability has a C, COM, WinRT or D-Bus API.

### 15.1 The desktop half: decided by D-PLUGIN-19; its shape is open

[D-PLUGIN-19](../decisions.md#d-plugin-19) decided that every framework plugin serves every platform, and that on Windows and Linux a plugin's platform half is "a Rust half in the plugin's own crate", registered with the desktop host; adding it changes nothing a published version holds. Rejected there or by it: the app calling the platform directly with no channel (the plugin's API would differ per platform); plugins left out of desktop scope; a plugin per platform with its own API. What is left for this spec is the shape of the host's side.

**The host side.** The desktop host implements `NativeSide` with the same `QueueNative` as Android (`framebind-host/src/plugin_native`), and its pump thread (5.4) hands each call to the plugin's Rust half on the UI thread or on the plugin's own thread, with the same limits, statuses, cancels and 2 s shutdown (HC §12).

**The shape of `DesktopPlugin`.** Options:

1. **A trait object per plugin, mirroring the Kotlin `Plugin` class:** `channel`, `max_message`, `sensitive`, `concurrency`, `runs_on_ui`, and `on_call`, `on_cancel`, `on_listen`, `on_unlisten`, with a `PluginHost` handle for replies, events and scheduled blocks; registered with `AppConfig::with_desktop_plugin(Box<dyn DesktopPlugin>)` (additive). The guide teaches one shape on both platforms, and the generated metadata test that ties `max_message` and `sensitive` to the crate's `[package.metadata.framebind]` (AGENTS.md, Common traps) has a Rust twin.
2. **A table of closures per channel** (`on_call` only, the rest defaulted): less to write for a small plugin, but cancels, listens and scheduling become special cases.
3. **The Rust half implements `NativeSide` itself** for its channel and the host multiplexes: no host-owned threads per plugin, but every plugin then reimplements the queue's bounds and shutdown.

**Recommendation: 1** (answered 2026-12-12, question 29). Where the trait itself lives is open: guideline 22 lets a plugin crate use core only, so a trait in `framebind-host` would need a plugin crate to depend on a host crate; the plan's question PQ4 asks the maintainer, recommending the trait in core beside `NativeSide` under a platform-neutral name. The half is declared in the plugin crate under `cfg(any(target_os = "windows", target_os = "linux"))`, so one plugin crate serves Android through Kotlin and the desktop through Rust with one `Channel`, one codec and one set of wire vectors. The permission allowlist of HC §12 has no desktop equivalent outside sandboxes (Flatpak's `finish-args`, MSIX capabilities); the packaging slice checks those lists (section 17). Question 29.

### 15.2 The HTTPS plugin's desktop stack

D-PLUGIN-19's cost line and the HTTPS plugin's plan (`docs/plans/2026-12-11-https-plugin.md`, task N16) leave the HTTP stack of the plugin's Windows and Linux half to this spec. On Android the plugin uses the platform's Java stack, chosen for size and for the OS's TLS patches (D-REUSE-04). `memento-core`'s desktop transport is `ureq` on rustls with the `ring` provider (D-DESKTOP-03; `mobile/Cargo.toml:59-69`, `ureq` 3.5.0 in `mobile/Cargo.lock`).

| | a. `ureq` on rustls, both OSes | b. Each system's own stack | c. WinHTTP on Windows, `ureq` on rustls on Linux |
| --- | --- | --- | --- |
| Windows | `ureq` 3.6.0 (2026-12-05, MIT OR Apache-2.0, minimum Rust 1.85), `rustls` 0.23.48 (2026-12-03, Apache-2.0 OR ISC OR MIT, 1.71) with `ring` 0.17.14 (Apache-2.0 AND ISC, 1.66.0), `rustls-platform-verifier` 0.7.1 (MIT OR Apache-2.0, 1.85) for the system's trust store; dependency counts not run (unchecked) | WinHTTP, a C API in Windows, with SChannel for TLS: the system's trust store, proxy settings and TLS patches from Windows Update; `windows` crate features only, no new crate | as b |
| Linux | as a | there is no single system HTTP stack: "the system's own" would mean `libcurl` (`libcurl.so.4`) loaded at run time, built by each distribution with its own TLS library (OpenSSL or GnuTLS), patched by the distribution; or GNOME's `libsoup`, which only GNOME systems carry (unchecked for each distribution and for the Flatpak runtimes) | as a: rustls with the system's CA bundle through `rustls-platform-verifier` |
| For | one Rust implementation of the plugin's checks and caps; the same stack as `memento-core`'s desktop transport; our buffers can be wiped (the TLS library's own are not, unchecked) | TLS patches and enterprise proxies and inspection certificates follow the OS, as the Android half does; nothing added to the app's size | the OS's stack where one exists, one Rust stack where none does |
| Against | TLS fixes ship only with an app update; Windows' system proxy and its auto-proxy settings are not read by `ureq` (unchecked); `ring` needs a C compiler for the target at build time | on Linux, `libcurl`'s presence, version and TLS backend differ per distribution, and its `unsafe` C interface is ours; two implementations of the same checks | two implementations on desktop |

**Recommendation: c.** On Windows the plugin follows its Android choice, the platform's stack, patched by the OS and aware of the user's proxy; on Linux no platform stack exists, so the desktop's existing choice, `ureq` on rustls, serves, with the system's CA bundle. All four crates' licences are within `deny.toml`'s list or offer one (`ring` needs both Apache-2.0 and ISC, both allowed). Question 30. It blocks task N16 of the HTTPS plan, which also waits for D1 (section 21.4).

### 15.3 Secure storage of keys

HC §14 duty 9: nothing secret is persisted; keys go only to the platform's secure store, through a plugin. The first app is a vault, so the desktop needs that store from its first release.

| | Windows | Linux |
| --- | --- | --- |
| Store | (i) DPAPI (`CryptProtectData` with the user's key) on a blob in the app's local folder; (ii) Credential Manager (`CredWriteW`, encrypted with DPAPI, roaming with a roaming profile unless stored per machine; unchecked); (iii) a key in the TPM through CNG's Microsoft Platform Crypto Provider (`NCryptCreatePersistedKey`), which never leaves the chip, the nearest twin of Android's Keystore sealing (D-SEC-06); Windows Hello (`KeyCredentialManager`) for a biometric gate | (i) the Secret Service API (`org.freedesktop.secrets`: GNOME Keyring, KWallet) over D-Bus; (ii) in a Flatpak sandbox, the Secret portal (`org.freedesktop.portal.Secret`), which gives the app a secret of its own to seal a local store with; (iii) a TPM through `tpm2-tss` (a C library; later) |
| Protects against | another user, and an offline copy of the disk (DPAPI keys follow the user's password; unchecked detail); the TPM key also against copying the blob to another machine | another user; the keyring is unlocked at login, so any process of the same user can ask the Secret Service for an item (the portal narrows that to the app in a sandbox) |

**Recommendation:** Windows: a TPM-held key through CNG where a TPM is present, sealing a local blob, and DPAPI where none is; Linux: the Secret Service over the host's D-Bus client, and the Secret portal inside Flatpak. Both as the desktop half of release lane E7's storage plugin (`app-builder-essentials.md` §3.2), which carries its own threat model first. This touches key handling: rule 4. Question 31.

### 15.4 Host duties or plugins

None of these is a host duty; each is a plugin, first-party, after the host slices:

| Capability | Windows | Linux |
| --- | --- | --- |
| Open and save dialogs | `IFileOpenDialog`, `IFileSaveDialog` (COM) | `org.freedesktop.portal.FileChooser` |
| Notifications | toast notifications (`Windows.UI.Notifications`, which needs an app identity: an MSIX package, or a Start menu shortcut with an AppUserModelID; unchecked) | `org.freedesktop.Notifications`, or `org.freedesktop.portal.Notification` in a sandbox |
| Tray | `Shell_NotifyIconW` | StatusNotifierItem over D-Bus (KDE; GNOME needs an extension, unchecked) |
| Open a URL or file | `ShellExecuteW` | `org.freedesktop.portal.OpenURI`, else `xdg-open` |
| Taskbar progress, badges, jump lists | `ITaskbarList3`, `ICustomDestinationList` | Unity launcher API over D-Bus (KDE, unchecked) |
| HTTPS | 15.2 | 15.2 |
| Secure storage | 15.3 | 15.3 |

The parity map's "host or plugin" rows (badge, taskbar progress, jump lists, tray, recent files, dialogs, global hotkeys, spell checking) are plugins by this rule (parity question 17).

## 16. Images (point 13)

D-RENDER-11: images use the platform's decoders by default; decoding in Rust is an experiment first. Images are not later work: release lane E5 builds them into 0.1.0 under D-SCOPE-27 and D-SCOPE-28 (rows I2, I3, I4, X9 and X11 of [`app-builder-essentials.md`](2026-12-11-app-builder-essentials.md)): a texture primitive and its draw in `framebind-render`, an image element with fit, corner radius and a bounded cache in `framebind-core`, the widget, and on Android PNG, JPEG and WebP decoded by the NDK's `AImageDecoder` (its first form, inventory §3.3, row I2). The decoding interface E5 defines is the one the desktop hosts implement; this spec does not design it.

What each desktop host gives E5's interface:

- **Windows:** the Windows Imaging Component (`IWICImagingFactory`: PNG, JPEG, GIF, BMP, TIFF, ICO and JPEG XR built in; WebP, HEIF and AVIF through codecs Windows installs or the Store provides; unchecked per Windows 11 build), decoding to premultiplied BGRA on a worker thread. WIC covers E5's three formats on Windows 11 (WebP through the codec Windows 11 ships; unchecked that it is present on every edition).
- **Linux:** no system decoder in the sense of D-RENDER-11. GNOME's `glycin` (sandboxed loaders over D-Bus) and `gdk-pixbuf` are GNOME libraries, not the system's (unchecked that every distribution ships glycin). So the Linux host takes what the D-RENDER-11 experiment chooses for a platform without a decoder: a Rust decoder per format, measured as that decision describes. Until the experiment, the Linux host answers the interface's "no decoder" result for every format, as a plugin answers where no half is registered (D-PLUGIN-19), and the gallery's image page shows its placeholder there.
- **The Direct3D backend** draws E5's texture primitive like any other (6.3); the Vulkan backend's draw comes with E5 itself.

**Recommendation:** the Windows decoder (WIC) joins W3, once E5's interface is committed; the Linux decoder follows the D-RENDER-11 experiment, which is not part of these slices. The parity row "Raster images" (Planned) moves with E5.

## 17. Packaging and distribution (point 14)

### 17.1 Windows

| Format | What | Needs |
| --- | --- | --- |
| A folder or zip | `framebind-gallery-desktop.exe` and nothing else (the app is one binary; the Vulkan loader and Direct3D are the system's) | nothing |
| MSIX | a package with identity: clean install and removal, the Store, toast notifications, the manifest that declares per-monitor DPI | `makeappx.exe` and `signtool.exe` from the Windows SDK (Windows only), a code-signing certificate |
| MSI | a Windows Installer database: per-machine installs, Group Policy and enterprise deployment tools that take MSI and not MSIX (unchecked how many) | a tool that writes MSI databases, asked when P1 starts (question 48). The usual one is the WiX Toolset: since version 4 a .NET tool (`dotnet tool install wix`), so it needs the .NET SDK on the Windows PC; its licence is MS-RL, and version 6 added an "Open Source Maintenance Fee" for some users (both unchecked; the question reads its current terms) |
| EXE installer | Inno Setup or NSIS | a tool |

Signing: Authenticode; an unsigned or newly signed binary meets SmartScreen's reputation warning (unchecked how long a new certificate takes). **Answered 2026-12-12 (question 32):** the zip for development and the twins' measurements; MSIX **and MSI** for releases, both signed; no EXE installer. The MSI tool is its own rule 3 question, asked when P1 starts (question 48).

### 17.2 Linux

| Format | What | Needs |
| --- | --- | --- |
| A tarball | the binary; it needs `libwayland-client`, `libxcb`, `libxkbcommon`, `libxkbcommon-x11` (for X11 sessions), `libfontconfig` and the Vulkan loader at run time, all loaded at run time with `dlopen` (section 5.3), so a missing one is a start-up error, not a link failure | nothing |
| Flatpak | a sandboxed app on a shared runtime (the freedesktop or GNOME runtime), on Flathub; the portals of sections 13.4 and 15 are its native channel | `flatpak-builder` (Linux only), a runtime choice |
| AppImage | one file with its libraries | `appimagetool` |
| deb and rpm | distribution packages | `cargo-deb`, `cargo-generate-rpm`, or the distributions' own tools |
| Snap | Canonical's store | `snapcraft` |

**Recommendation:** the tarball for development; Flatpak for releases, because its sandbox and portals fit the security pillar and the host already speaks the portals. AppImage, deb, rpm and Snap are not in the first scope. Question 32.

### 17.3 The build script per OS

HC §16 asks for one build script per platform that checks the entry points and compiles shaders at build time. **Proposal:** `scripts/build-desktop.sh linux|windows [debug|release] [--target <triple>] [--check]`, a bash script with a `build-desktop-test.sh` on stub tools (guideline 77). On Linux it runs `cargo build -p framebind-gallery-desktop`, checks the binary's dynamic section names no library outside the allowed list (`readelf -d`; everything else is `dlopen`ed), and with `--check` runs the gallery for up to 20 s under the given display and exits 0 once a frame was presented and the at-rest counters read zero, as `build-apple.sh catalyst --check` does. On Windows it runs in Git Bash (Git for Windows, a tool on the Windows machine only, question 23) with the same steps (`dumpbin /dependents` for the import check, from Visual Studio Build Tools, question 40) and, for releases, makes the MSIX. The Direct3D bytecode regeneration of section 6.3 is its own route, `build-desktop.sh shaders`, Windows only. Question 23.

## 18. The native twins (point 15)

Rule 17: every framework feature is compared against a native version of the same feature, release build against release build. The maintainer chose WinUI 3 in C# and GTK 4 with libadwaita.

### 18.1 Windows: `benchmarks/windows-winui`

- **What:** a WinUI 3 app in C# on the Windows App SDK, unpackaged (`<WindowsPackageType>None</WindowsPackageType>`, so it runs from a folder like the gallery's zip; unchecked that an unpackaged app needs the Windows App SDK runtime installed or bundled self-contained, `WindowsAppSDKSelfContained`). Application id `dev.framebind.winuitwin`, window title "Framebind WinUI Twin".
- **Built with:** the .NET SDK (`dotnet build -c Release`, `dotnet publish` for a self-contained folder), on Windows. A tool under rule 3; its NuGet packages (`Microsoft.WindowsAppSDK`) are the twin's own, pinned in its project file with a lock file (`packages.lock.json`), never a framework dependency.
- **Shape:** a `NavigationView` with the pages in its pane, the twin of the SwiftUI twin's `NavigationSplitView`, WinUI's own styles (no custom theme), `--open <page>` like the other twins.
- **Tests:** the plain parts (the list model, the Fields model, the `--open` parsing) in an xUnit or MSTest project run by `dotnet test` (a choice for the twin's plan).

### 18.2 Linux: `benchmarks/linux-gtk`

- **What:** a GTK 4 app with libadwaita (`AdwApplicationWindow`, `AdwNavigationSplitView`, `AdwPreferencesGroup` for Home, `GtkListView` for the List), application id `dev.framebind.gtktwin`.
- **Language (not decided):** GNOME apps are written today in C, Rust (`gtk4-rs`, `libadwaita-rs`), Python (PyGObject), Vala and JavaScript (GJS) (unchecked shares). Options: **Rust with gtk4-rs**: the language of this repository, its own Cargo workspace and lock under `benchmarks/linux-gtk` so no crate reaches the framework, measured cost close to C (unchecked); **C**: the toolkit's own language, the leanest; **Python**: popular for small GNOME apps, but its interpreter's start and memory would be measured against the framework, which is not a fair comparison of UI toolkits. **Recommendation: Rust with gtk4-rs and libadwaita-rs**, built with `cargo` on Linux, the twin's crates pinned in its own lock. Question 33.
- **Built with:** `cargo build --release` in the twin's folder, on Linux (GTK's development files from the distribution, a tool question on the Linux machine).

### 18.3 Pages first

The pages of the SwiftUI twin first: Home, List, Fields and Text; then Feed, Sheets and Transition, as on Android. Each page is the twin of the gallery's page as it stands then, with the platform's own controls.

### 18.4 How results are measured

| Measure | Windows | Linux |
| --- | --- | --- |
| Memory | private working set and commit (`GetProcessMemoryInfo`, or `Get-Process` in PowerShell) settled after the List flings, as `measure.sh` settles on Android | PSS from `/proc/<pid>/smaps_rollup` |
| GPU memory | DXGI `QueryVideoMemoryInfo` for the process's adapter (unchecked that it can be read for another process; else Task Manager's "Dedicated GPU memory" through the `GPU Process Memory` performance counters) | the DRM file descriptors' `drm-memory-*` lines in `/proc/<pid>/fdinfo` (unchecked per driver) |
| Frame times | the gallery's `frames=` line; for the twin, PresentMon (Intel's open-source tool, a new tool) on both | the gallery's `frames=` line; the twin's frames through `GTK_DEBUG=interactive`'s frame clock or `wp_presentation` (unchecked for a GTK app) |
| CPU | process CPU time over a fixed fling script | `/proc/<pid>/stat` over the same script |
| At rest | zero frames and zero CPU over 20 s, both apps | the same |
| Energy | the Energy Estimation Engine (`powercfg /srumutil`, unchecked usability) on a laptop | RAPL through `/sys/class/powercap` on Intel and AMD laptops |
| Input | the fling script: `SendInput` wheel and touch injection (a test-only helper binary) | `ydotool` or a virtual `uinput` device (root; a tool) on X11 and Wayland |

Each tool in this table is asked for when the slice that uses it starts (answered 2026-12-12, question 34: per tool, nothing approved in bulk). A virtual machine's GPU and energy numbers say nothing about real hardware: the twins' measurements run on the physical Windows and Linux PCs the maintainer is getting, and wait for them (question 35); the container and the UTM VM of section 19 check correctness and the at-rest counters only. Results go to `benchmarks/results/windows/` and `benchmarks/results/linux/`, in the format of `benchmarks/results/android/`.

## 19. Testing without a Windows machine (point 16)

### 19.1 What runs on this Mac today, unchanged

`cargo test --workspace` on macOS builds every crate for `aarch64-apple-darwin`. The platform-neutral parts of both host crates compile and run here, as `AndroidSurface` does: the surfaces' extension lists and origins, the Win32 message decoders and key tables as pure functions over numbers, the Wayland and X11 event decoders over recorded byte streams, the vsync arming state machine, the clipboard expiry policy, the DPI conversions, the IME key route, the font chain built from a recorded fontconfig or DirectWrite answer, and every negative test of bad values (HC §17 items 7, 9, 10, 11). Only the code that calls the OS is gated by `cfg(target_os = ...)`. `cargo clippy --target <desktop triple>` on this Mac type-checks the gated code without a linker once the targets are installed (question 36); a crate with a C build step for the target would fail there, and none of the proposed crates has one except `wayland-sys` with its `dlopen` feature off (unchecked).

### 19.2 Windows: the physical PC, no virtual machine

The first draft proposed a Windows 11 ARM guest on this Mac (Parallels, which offers Direct3D 11.1 to an ARM guest per its [KB 129497](https://kb.parallels.com/en/129497), or UTM with WARP only). The maintainer answered no Windows virtual machine (2026-12-12, question 40): Windows work waits for the physical Windows PC the maintainer is getting (question 35).

**Before the PC arrives,** Windows code is type-checked on this Mac only: `CARGO_INCREMENTAL=0 cargo clippy --target x86_64-pc-windows-msvc` and `--target aarch64-pc-windows-msvc` over `framebind-windows`, `framebind-desktop` and the Direct3D module of `framebind-render` (no linker is needed for a check; a crate with a C build step for the target would fail, and none of the proposed Windows crates has one, unchecked). The pure parts (message decoders, key tables, the TSF store's call-to-edit mapping, the vsync arming, the clipboard policy, the DXGI and swap chain choices as functions of numbers) compile on every target and run in `cargo test` on this Mac.

**What waits for the PC:** every Windows run; the FXC bytecode of section 6.3 (option b: the hash manifest and its test can exist first, with the bytecode files added on the PC); the scene-set bound test of the Direct3D backend; Narrator and Accessibility Insights; the TSF store against real input methods; DirectManipulation; the WinUI twin. **Inside the PC**, each tool asked when the slice that needs it starts (question 34): rustup with the MSVC toolchain, Visual Studio Build Tools (the MSVC linker, `dumpbin`, the Windows SDK with FXC, `makeappx` and `signtool`; licence terms unchecked), Git for Windows for the build script (question 23), the .NET SDK for the WinUI twin, Accessibility Insights (question 20), PresentMon, and later the MSI tool (question 48).

### 19.3 A Linux virtual machine or container

- **A UTM Linux VM** (free; answered 2026-12-12, question 41) with an ARM64 Fedora or Ubuntu: `virtio-gpu` with VirGL gives OpenGL, not Vulkan (unchecked for each), and Mesa's `lavapipe` gives Vulkan 1.3 on the CPU. Installed in the guest, each a tool under rule 3 (question 41): GNOME on Wayland and an X11 session, KDE Plasma (server-side decorations, Klipper), Orca, IBus and Fcitx 5 with a Japanese input method (Mozc or Anthy), and the GTK 4 and libadwaita development files for the GTK twin (question 33).
- **A container** (Docker Desktop, paid for larger companies, unchecked terms, or Podman, free; both run a Linux VM themselves; each a tool under rule 3, question 39): an `aarch64-unknown-linux-gnu` userland with Mesa's `lavapipe`, `weston --backend=headless` as the Wayland compositor, and `Xvfb` for X11 (L5). The gallery runs there with `--check` (section 17.3), draws on the CPU through lavapipe, and the host's integration tests run under it: the window opens, frames are presented, a key and a pointer event injected through the compositor's test protocol reach the app (unchecked that weston's headless backend accepts injected input without a test plugin), and the process is idle at rest. The headless checks need no decorations; whether weston offers server-side decorations (`zxdg_decoration_manager_v1`) to a window a person looks at is unchecked, and KDE in the VM offers them where weston does not.

Recommendation: the container for every Linux slice's checks (scriptable, no desktop), and a Linux VM with GNOME for what a person must see (decorations, the input method, Orca).

### 19.4 Cross-compiling from the Mac

| Target | Tool | What it needs |
| --- | --- | --- |
| `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu` | `cargo-zigbuild` (with Zig as the linker), or the container's own toolchain | Zig and `cargo-zigbuild`: two tools; the container needs neither |
| `aarch64-pc-windows-msvc`, `x86_64-pc-windows-msvc` | `cargo-xwin` (downloads the MSVC CRT and the Windows SDK, after accepting Microsoft's licence; unchecked terms) | one tool and the downloaded SDK |
| `*-pc-windows-gnullvm` | `llvm-mingw` | a different ABI from what Windows developers use |

**Answered 2026-12-12 (question 42):** no cross-linking tool now. Type-check here with `cargo clippy --target` (no linker needed); build and run Linux in the container and the UTM VM, and Windows on the Windows PC once it exists. `cargo-xwin` is the first tool to ask for if building inside the guest is too slow. Question 42.

### 19.5 Public CI after the split (D-TEST-08)

No CI files in this repository until the split. After it: Linux runners (x86_64, and ARM64 where the provider offers them) with lavapipe and weston for the `--check` runs and the host tests; Windows runners (x86_64, and the provider's Windows 11 ARM64 runners where offered; unchecked availability) with WARP for Direct3D. A hosted runner has no GPU, so the Vulkan backend on Windows runs only where a layered or software Vulkan driver is installed (SwiftShader, a Google project, or Dozen; each a tool question for the CI plan).

### 19.6 Rust targets and the dependency check

`rust-toolchain.toml` lists the targets every developer of the workspace downloads. Proposed additions (a build change under rule 4): `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`. Each adds its standard library to every developer's toolchain (the download size is unchecked). Alternative: leave `rust-toolchain.toml` as it is and document `rustup target add` for desktop work only. `deny.toml`'s `[graph] targets` gains the Windows targets (it has `x86_64-unknown-linux-gnu` already), so licences and advisories cover the Windows-only crates. `scripts/check-target-deps.sh` gains the four desktop targets: no `objc2`, `objc2-*` or `block2` line in any of them, no `windows` or `windows-*` crate in the Linux trees, no `wayland-*`, `x11rb` or `zbus` in the Windows trees (the `windows-sys` and `windows-link` crates that cross-platform crates pull for Windows targets are allowed there). Questions 36, 37 and 38.

### 19.7 HC §17's tests on each host

Each item of HC §17, where it runs for the desktop hosts. "Here" is this Mac with `cargo test`; "container" and "VM" are 19.3; "PC" is the Windows PC of 19.2.

| HC §17 item | Linux | Windows |
| --- | --- | --- |
| 1. Any root view runs; 2. idle after the first frame; 4. deadlines | here (`HostCore` with the fake backend, as Android's `host/tests/lifecycle.rs`), and container `--check` | here, and `--check` on the PC |
| 3. Zero heap operations per steady frame | here (UI thread, the counting allocator); render thread: container (Vulkan on lavapipe) | here; render thread: the PC, release build (the Direct3D backend's own test) |
| 5. Surface lifecycle; 6. render thread | here (`SurfaceSlot` with the host's `SurfaceWindow`, fake backend) | here |
| 7. Input: ids, cancels, times, batched samples, scroll phases | here: the decoders take recorded Wayland and X11 events and Win32 message parameters as numbers; negative tests for every unknown code and non-finite value | here |
| 8. Back | here: the back and forward mouse buttons and Escape to `App::back` | here |
| 9. `Env` | here: each settings source decoded from a recorded value (portal replies, registry values) | here |
| 10. Keyboard: the edit round trip, a secret never hands its text back, requests in order, a cut after the copy is confirmed | here: text-input-v3 decoders and the TSF store's call-to-edit mapping over recorded sequences; the key route as a pure function | here |
| 11. The boundary rejects bad values | here | here |
| 12. Accessibility | here (pacing, the masked tree on background); the adapter itself in the VM (Orca) | here; Narrator on the PC |
| 13. Fonts | here: the chain from a recorded `FcFontSort` answer; the worker; a revealed password never reaches the worker | here: the chain from recorded `MapCharacters` answers; the Windows mapping's refusals (a link, a path outside `%WINDIR%\Fonts`) run on the PC |
| 14. Plugins | here (the queue is `framebind-host`'s) | here |
| 15. Memory pressure | Linux has no memory-pressure signal to apps besides PSI files (unchecked); the host clears caches on the background move only | `CreateMemoryResourceNotification(LowMemoryResourceNotification)` on the loop's wait list (unchecked that it suits a UI app) |
| 16. Logging | here | here |
| 17. On the platform | container and VM | the PC |
| 18. Host flings | Linux runs the framework's fling: not applicable | here: DirectManipulation's reports decoded from recorded values; the inertia itself on the PC |
| 19. Background wipe and purges | here (the shared sequence), with each OS's background signals decoded from recorded events | here |

## 20. Changes outside the new crates

D-DESKTOP-01's "no `framebind-*` change" no longer holds (section 4.1). Each change below is small and additive unless marked; each lands in the slice that needs it, after coordination with the release's lanes.

| Crate | Change | Public API | Slice |
| --- | --- | --- | --- |
| `framebind-render` | device ranking by type, then version (6.2) | no | L1 |
| `framebind-render` | the Direct3D 11 backend, `cfg(target_os = "windows")`, its HLSL and bytecode, its `build.rs` step; `windows` `=0.62.2` for Windows targets, which enters the `framebind/`, `fuzz/` and `mobile/` locks (6.3) | yes: `framebind_render::d3d::D3dBackend` and its constructor | W1 |
| `framebind-render` | `RendererConfig` backend preference (6.4) | yes, additive | W5 |
| `framebind-core` | `PointerButton` and `PointerEvent::with_button`; `BuildCx::on_secondary_click_at` (7.1) | yes, additive | L2 |
| `framebind-core` | `Key::PageUp`, `PageDown` (unless E12's C2 adds them first), `Insert`, `F(u8)` (7.4); `Key` is `#[non_exhaustive]`; `KeyCode` (the HID usage newtype, with a hand-written `Debug` that prints `KeyCode(_)`) with `KeyEvent::with_code` and `code` | yes, additive | L2 |
| `framebind-host` | the evdev-to-HID and Windows-scan-code-to-HID tables (7.4), numbers only | no | L2, W0 |
| `framebind-core` | window requests for the header bar: `App::take_window_requests()` and `WindowRequest::{Move, Resize { edge }, Minimize, Maximize, Close}` and `ResizeEdge` (13.2, option a2b): `WindowRequest` grows guideline 40's list by one, and `ResizeEdge`, which a host matches inside it, is exhaustive too, as `FlingAxis` is inside `PlatformRequest::FlingStart`, so the list grows by two (the list is re-read when L3c starts: E1 and E12's `AutofillHint` may have joined it); with option a1 instead, `PlatformRequest` variants, a breaking change | yes, additive with a2 | L3 |
| `framebind-widgets` | `window_bar` (13.2) | yes, additive | L3 |
| `framebind-host` | the vsync arming state machine (6.6); the clipboard expiry policy (9.1); the step from a window's DPI and pixel size to `App::set_viewport` (12) | no (crate-internal to hosts) | L1, L3, L4 |
| `framebind-host` | page lock: Linux in `posix.rs`'s `cfg`; a Windows kernel (14.3) | no | L4, W3 |
| `framebind-host` | Windows file mapping in `mapped_file` (11.2); the start-up check that drops a writable font folder from a host's list (11.3) | no | W1, L1 |
| `framebind-host` | a shared boundary guard for OS callbacks (`catch_unwind`, the payload dropped, a fixed `panic=<entry>` line), the desktop twin of Android's `guarded` (14.9) | no | L1, W1 |
| `framebind-host` | `AppConfig::mask_on_focus_loss`, `with_desktop_plugin` (14.6, 15) | yes, additive | L4, later |
| `framebind-host` | lab keys `backend=` and `display=` (4.4) | no | L1, W5 |
| `framebind-text` | none | | |
| workspace | four members; target tables; `rust-toolchain.toml`, `deny.toml`, `check-target-deps.sh` (19.6) | | L1, W1 |
| docs | `AGENTS.md`: map rows, rule 9's `unsafe` list, the commands, guideline 22's crate graph (the four new crates: `framebind-windows` and `framebind-linux` use core, host, text and render, as the other host crates; `framebind-desktop` uses the two OS crates and host; `framebind-gallery-desktop` is an app crate), guideline 25's "an app is a `cdylib` with `app!`" (on desktop an app is a binary with `app!`), guideline 40's list of exhaustive enums if question 22 adds `WindowRequest`, and D-REUSE-03's wording if question 19 takes `zbus`; `host-contract.md` (a Windows and a Linux line per duty, the limits of 14.1 and 9.2), `architecture.md` §2 (the desktop UI thread, `framebind-vsync`) and §14 (new limits), `docs/public-api/*.txt`, `CHANGELOG.md` | | each slice |

Rule 9's `unsafe` list gains: `framebind-windows` (Win32 and COM calls, the Win32 surface), `framebind-linux` (the Wayland and XCB surfaces, `libxkbcommon` and `libfontconfig` calls, the raw connection pointers), `framebind-render`'s Direct3D backend, `framebind-host`'s Windows mapping and page lock, and the `app!` expansion in `framebind-gallery-desktop`. `framebind-desktop` holds none.

## 21. Slices (point 17)

Each slice ends with every step of "Verify a change" for the crates it touched, its own tests, the docs it changes, and a review. Sizes: S (a few days of agent work), M (about a week), L (more). "Runs on" says where its done-when is shown.

### 21.1 Linux line

| Slice | What | Done when | Size | Runs on | Waits on |
| --- | --- | --- | --- | --- | --- |
| L1 | `framebind-linux`, `framebind-desktop`, `framebind-gallery-desktop`; the Wayland connection, an `xdg_toplevel` window with server-side decorations, `WaylandSurface`, `VulkanBackend::new`, the render thread, frame callbacks, deadlines, resize, close; fonts from fontconfig; the lab channel; device ranking | the gallery's Home page draws in weston (headless, lavapipe), resizes, and `--check` reads zero frames and zero CPU over 20 s at rest; HC §17 items 1 to 6 pass on this Mac | L | the container | lane G committed; lane A committed (fonts); questions 1, 2, 3, 4, 5, 6, 7, 21, 23, 36, 39 |
| L2 | pointer, hover, cursors (cursor-shape), wheel and touchpad phases, keys with xkbcommon and repeat, the core change (mouse buttons of 7.1; physical key codes, `Insert`, the function keys and, unless E12's C2 has added them, `PageUp` and `PageDown`, 7.4), compose | the List scrolls by wheel and touchpad, a right click reaches `on_secondary_click_at`, every key of HC §6 reaches `App::key_event`; the negative tests of every decoder pass | M | the container (injected input), the VM (a person's touchpad) | L1; R-DESK-1's names (question 11) |
| L3 | fractional scale and viewporter, outputs, the settings portal and `Env` (needs the D-Bus client), the header bar on GNOME | the gallery draws sharp at 125% and 150% and follows dark mode on GNOME; on GNOME the window moves, resizes and closes from its header bar | M | the VM with GNOME | L1; questions 19 (zbus), 22 |
| L4 | text-input-v3 with secure entry, the clipboard (copy, sensitive copy with the hint, clear-if-ours, expiry, paste), the background rule, the page lock on Linux, `PR_SET_DUMPABLE`, close and session end | a field composes Japanese through IBus or Fcitx, a secret field types with no input method, a revealed password copied is gone from the clipboard after 60 s, minimising masks the secret and purges; HC §17 items 10, 13, 19 | L | the VM | L2 |
| L5 | X11: the XCB connection, `XcbSurface`, XInput 2, the Present extension's vsync, XKB keymaps, `Xft.dpi`, the clipboard selections, XIM | the L1 to L4 checks pass under an X11 session and under `Xvfb` | L | the container (Xvfb), the VM | L4; question 16 |
| L6 | accessibility: `accesskit_unix`, the pacing, the masked tree on background | Orca reads the gallery's Home, List and Fields pages; HC §17 item 12 | M | the VM | L4; question 19 |

### 21.2 Windows line

Every Windows slice runs on the physical Windows PC and waits for it (answered 2026-12-12, questions 35 and 40), except W0, which is type-check work on this Mac. The Windows line starts after the Linux line's L1 and L2 have landed the shared crates and core changes, and when the PC exists.

| Slice | What | Done when | Size | Runs on | Waits on |
| --- | --- | --- | --- | --- | --- |
| W0 | type-check-only: the `framebind-windows` crate skeleton with its pure parts (the window-message and key decoders, the HID table for Windows scan codes, the TSF store's call-to-edit mapping and lock bookkeeping, the clipboard and background policies), each tested with numbers on this Mac; `cargo clippy` for both Windows targets | `cargo test -p framebind-windows` passes on this Mac and the clippy lines for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` pass | M | this Mac | L1 (the shared crates); questions 36, 38 (answered) |
| W1a | the Direct3D 11 backend in `framebind-render`: device, swap chain, HLSL for every primitive the renderer has then (6.3), the hash manifest and its test, the bytecode from FXC, the scene-set bound test against the CPU reference | the scene set stays within the bound on the PC's GPU and on WARP | L | the PC (the manifest's test on this Mac first) | E5 and E10's primitives (21.5); the PC; the Build Tools with FXC (question 34, asked at the start) |
| W1b | the window, the message loop, per-monitor DPI, the vsync thread and deadlines (`DwmFlush` below build 22000), fonts through DirectWrite with the Windows file mapping, the panic guards | the gallery's Home page draws on the PC's GPU, resizes, moves between scales, and is idle at rest over 20 s; the same on WARP | L | the PC | W0, W1a; questions 1, 2, 8, 9, 10, 23, 27, 44 (answered) |
| W2 | `WM_POINTER` input, hover, cursors, wheel, DirectManipulation with host flings, keys, physical codes and the new keys (L2's core change), mouse buttons | the List scrolls by wheel and touchpad with the system's inertia; every key of HC §6 reaches the app | M | the PC | W1b; L2's core change |
| W3 | `Env` from Windows settings, the dark title bar (Windows 11), the background rule with the session lock, display affinity, `VirtualLock`, the WER flag, close and session end, the version limits of 14.11 | display affinity hides the window from the Snipping Tool; minimising and locking mask and purge; each `limit=` line shows on a build below its API's minimum (question 47) | M | the PC | W1b |
| W4a | TSF: the text store, locks, composition ranges, the key route through `ITfKeystrokeMgr`, secure entry without a context (8.1) | a field composes through the Microsoft Japanese IME and Pinyin, with reconversion; the touch keyboard types into it; a secret field types with no text service seeing it | L | the PC | W2 |
| W4b | the clipboard with the history formats, delayed rendering, clear-if-ours and expiry | a sensitive copy is absent from Win+V's history and gone after 60 s | M | the PC | W1b |
| W5 | the `Win32Surface` and the Vulkan backend on Windows; the backend preference and fallback order | the gallery draws on Vulkan and falls back to Direct3D when the Vulkan loader is missing | M | the PC | W1b |
| W6 | accessibility: `accesskit_windows` | Narrator reads Home, List and Fields; Accessibility Insights reports no error on them | M | the PC | W4a; questions 18, 20 |

### 21.3 Rule 17 per slice

Rule 17: a feature is not done without its native twin page and a recorded measure, release against release, or an exception the maintainer accepts. Each slice below is "built" when its done-when holds and "done" when its row here is measured on the physical machines of question 35 or its exception is accepted. M1 is the first run of these measures; later slices add theirs to the same results folders.

| Slice | Twin page (GTK on Linux, WinUI on Windows) | Measure | Exception proposed |
| --- | --- | --- | --- |
| L1, W1 | Home | settled memory (PSS on Linux; private working set and GPU memory on Windows), zero frames and zero CPU over 20 s at rest, time to the first frame (low priority, pillar note) | none |
| L2, W2 | List | frame times and CPU over the fixed fling script (wheel steps and a touchpad fling, injected as 18.4 says) | none |
| L3 | Home and List at 100%, 125% and 150% scale | memory and frame times at each scale against the GTK twin at the same scale (fractional DPI's cost) | the settings into `Env` (dark mode, contrast, text size) carry no cost to compare; proposed as an exception |
| L4, W4a, W4b | Fields | CPU and frame time per keystroke while typing, and through a composing input method | the background wipe, the clipboard's clear and secure entry: security duties no twin performs; proposed as an exception |
| L5 | Home, List and Fields under an X11 session | the L1, L2 and L4 measures again; GTK 4 runs on X11 too | none |
| W3 | none | none | `Env` from Windows settings, display affinity, the session lock and the page lock: no visible feature to compare; proposed as an exception |
| W5 | the gallery against itself and the WinUI twin | Vulkan against Direct3D 11 on the same machines and pages: memory, CPU per frame, GPU time, time to the first frame, energy on a laptop (18.4); this measure decides question 10's order | none |
| L6, W6 | Home, List and Fields | the accessibility tree against the twin's, page by page, as `benchmarks/apple-swiftui/tools/ax-dump.swift` and `scripts/ax-compare.ts` do on the Mac: a Linux reader over AT-SPI and a Windows reader over UI Automation, each writing `ax-dump`'s line format so `ax-compare.ts` reads it unchanged; plus the time to build the tree once a screen reader asks (question 46) | none |
| D1 | one twin page per plugin making the same platform call (`FileOpenPicker` in WinUI, `GtkFileDialog` in GTK) | time from the tap to the dialog shown, and CPU, as the Android plugins' Compose pages measure | none |
| P1 | the twins' packages | installed size against the twin's MSIX and Flatpak | none |

### 21.4 Shared and later

| Slice | What | Done when | Size | Waits on |
| --- | --- | --- | --- | --- |
| T1 | the GTK twin's Home, List, Fields and Text | it builds and runs in the VM with `--open` | M | question 33 |
| T2 | the WinUI twin's Home, List, Fields and Text | it builds and runs on the PC with `--open` | M | the PC; the .NET SDK (question 34, asked at the start) |
| M1 | the first measured comparison on a physical Linux machine and a physical Windows machine | results files in `benchmarks/results/linux/` and `windows/`, release against release | M | T1, T2, L4, W4; question 35 |
| P1 | Flatpak and MSIX packaging, signing | an installed gallery runs from each package | M | question 32 |
| D1 | the desktop plugins of section 15 (file dialogs first) | a file is picked through the portal and through `IFileOpenDialog` | M | question 29 |

### 21.5 Lanes E5 and E10: the order and the file split

The session that writes this spec also owns release lanes E5 (images: an image texture and its draw) and E10 (arcs, paths, gradients, rotation, motion helpers), both in 0.1.0 (D-SCOPE-27, D-SCOPE-28) and both in `framebind-render` beside this work. The inventory asks for a written split of the renderer's files with the desktop lane, or for E5 and E10 to start after the desktop lane's first task ([`app-builder-essentials.md`](2026-12-11-app-builder-essentials.md) §3.2, "Order", and its decision 5).

**The order. Options:** (a) E5 and E10 first in the renderer's shared files, the desktop slices beside them in their own new files, and W1a's shaders after E5 and E10 have landed their primitives; (b) the desktop lane's renderer work first (L1's device ranking, W1a), then E5 and E10, which then write their primitives for three backends at once; (c) both at once on a strict file split, with W1a writing HLSL for primitives still in flux.

**Answered 2026-12-12 (question 45; D-SCOPE-29): (a), E5's renderer work first, E10's after it, both before any desktop renderer code.** E5 and E10 are part of 0.1.0 and the desktop is not (D-DESKTOP-05); W1a then writes the Direct3D shaders once, for the primitives as they ship (6.3), instead of chasing them. Nothing else in the desktop lane waits: L1 to L6 and W1b live in new crates, and L1's device ranking is one function in a file E5 and E10 do not need. Question 45.

**The file split** (each row is one owner while the lanes run; a shared row gets a line in the release ledger before each edit, as the handoff asks for the workspace manifest). The E5 and E10 rows are the files their plans list ([`../plans/2026-12-11-essentials-images.md`](../plans/2026-12-11-essentials-images.md) §7.1; [`../plans/2026-12-11-essentials-drawing.md`](../plans/2026-12-11-essentials-drawing.md), "Docs differ" and "Sharing `framebind-render`"); one agent in the renderer at a time across the three lanes for the shared rows (the drawing plan's rule 2):

| Files in `crates/framebind-render` | Owner |
| --- | --- |
| `src/scene/` (E5: `Picture`, `Kind::Picture`; E10: its kinds), `src/instances/`, `src/pipelines.rs`, `tests/shader_layout.rs`, `src/vertex_format.rs` (E10) | E5, then E10 |
| `src/picture_plan/` (new), `src/upload_plan/`, `src/staging/`, `src/draw_plan/`, `src/damage/`, `src/pack/` and `src/pack/opaque/`, `src/cost/`, `src/report/`, `src/lines/` or a new `src/turns/` (E10's turn runs), `src/geometry.rs` (E10, only for a shared helper), `src/testing/mod.rs`, `src/testing/reference/` (`pictures.rs`, `shaders.rs`, `ordered.rs` and the rest E5 lists) | E5, then E10 |
| `shaders/*.wgsl` (E5's `picture*.wgsl` and `picture_opaque.wgsl`; E10's `arc.wgsl`, `gradient.wgsl`, the turned variants), `shaders/common.wgsl`, `shaders/clamp.wgsl`, `shaders/compose.rs`, `shaders/msl.rs`, `shaders/slots.rs`, `src/shaders/mod.rs`, `src/shaders/tests.rs` | E5, then E10 |
| `src/vulkan/pictures/` and `src/vulkan/picture_atlas/` (new), `src/vulkan/mod.rs`, `src/vulkan/frame.rs`, `src/vulkan/pipelines/` (with `pass_b/`, `groups/`), `src/vulkan/staging/`, `src/vulkan/purge/`, `src/vulkan/occlusion/`, `src/vulkan/flow/`, `src/vulkan/lab/` (E10), `src/vulkan/atlas_texture.rs` (if it lists kinds) | E5, then E10 |
| `src/metal/` (`pictures.rs` new, `pipelines.rs`, `encode.rs`, `render_core.rs`, `backend.rs`, `layout.rs` for E10, `flow/`, `staging.rs`, `tests/`), `src/testing/metal/` | E5, then E10 |
| `src/renderer_config/` (E5's two A/B stages, then one removed after E5-24) | E5; the desktop's `BackendPreference` (W5) after E5-24 |
| `src/backend/mod.rs` (E5's `TextureSlot`, `SlotSet`, `PictureUpload`; E10's kinds) | E5, then E10; the desktop adds nothing here before W5 |
| `src/lib.rs` | shared: each lane's re-exports by added lines, a ledger line before each edit |
| `build.rs` | shared: E5 and E10 add WGSL entries to the SPIR-V and MSL steps; W1a adds a separate D3D step function; a ledger line before each edit |
| `src/d3d/` (new), `shaders/d3d/` (new: HLSL, bytecode, hash manifest) | desktop (W1a) |
| `src/vulkan/device/mod.rs` (`open_device`'s ranking), `src/vulkan/select/`, `src/vulkan/surface.rs`, `src/vulkan/swapchain.rs` | desktop (L1); E5 and E10 list them as not changed |
| `Cargo.toml` | desktop (W1a: the `windows` target table); E5 and E10 add no dependency there (E10's plan: "No new crate"; E5's `ndk-sys` feature is `framebind-android`'s) |
| The gallery's scene set and cost readers (`scene_set/`, `golden/measured.rs`, `weights.rs`, `clamped.rs`, `metal.rs`, `src/tests/gpu_energy.rs`) and `screenshots/reference/scene-set.txt` | E5, then E10; the desktop's Direct3D bound test reads the set and adds no frame |

### 21.6 What runs in parallel and what waits

- **The Linux line first** (answered 2026-12-12, questions 35 and 40): L1 to L6 with T1, in the Podman container and the UTM VM. The Windows line starts when the Windows PC exists; only W0 (type-check work on this Mac) runs before, after L1 has landed the shared crates (`framebind-desktop`, the gallery crate, the `framebind-host` additions), since both lines edit the workspace manifest and `framebind-host`.
- W1a (the Direct3D backend in `framebind-render`) starts once E5 and E10 have landed their primitives (21.5) and the PC exists; its hash manifest and its test can be written on this Mac before, in its own folders `src/d3d/` and `shaders/d3d/`. Its scene-set test runs on the PC.
- The core changes of L2 (mouse buttons, physical key codes, the new keys) are one change used by L2 and W2; L2 makes it. It can start at once (it touches neither the renderer nor `framebind-text`), after E12's task C2 if C2 is under way, since both edit `Key`.
- T1 runs beside the Linux line; T2 waits for the PC. Every rule 17 measure (21.3) waits for the physical machines.
- Waits on the release: every slice waits for lane G's commit (the `PlatformSurface` trait); every slice that reads system fonts (L1, W1) waits for lane A's commit; none waits for lane G2 (section 11.1).
- Waits on the maintainer: the questions named per slice.

### 21.7 HC §18's checklist by slice

The slice in which each line of HC §18 is first ticked on each OS.

| HC §18 line | Linux (Wayland, then X11 in L5) | Windows |
| --- | --- | --- |
| §1 app built once, inside a panic guard; native side set after `App::new` | L1 | W1b |
| §2 one surface per window; `set_viewport`, `repaint_all`, `reupload_all` on a new surface; backend dropped first; no window shown empty | L1 (Wayland maps the window on its first buffer, so it is never shown empty) | W1b (the window is shown after its first present; `WM_ERASEBKGND` paints the page colour until then) |
| §3 frames only when wanted; one clock; capped deadlines; zero at rest; wake hook | L1 | W1b |
| §3 host flings | not applicable | W2 |
| §4 render thread; spare scenes; stale redraws; errors | L1 | W1 |
| §5 pointer samples, ids, cancels | L2 | W2 |
| §6 keys to the app first; Back | L2 | W2 |
| §7 the input method; requests; UTF-16; secure entry | L4 (Wayland), L5 (X11) | W4a |
| §8 clipboard | L4, L5 | W4b |
| §9 `Env` before the first frame and on change; background masks at once | L3 (`Env`), L4 (background) | W3 |
| §10 fonts mapped, fallbacks on a worker, CJK and emoji | L1 | W1b |
| §11 accessibility | L6 | W6 |
| §12 plugin queue; permission list | L1 (the queue), D1 (plugins), P1 (Flatpak's permissions) | W1b, D1, P1 (MSIX capabilities) |
| §13 background sequence; lock purge; memory pressure | L4 | W3 |
| §14 capture protection and its limits; no panic across; values checked | L4 (limits written), every slice (checks) | W3, every slice |
| §15 logs | L1 | W1b |
| §16 one build script | L1 | W1b |
| §17 the tests | each slice adds its items (19.7) | each slice |

## 22. The parity map's questions

[`desktop-parity.md`](../desktop-parity.md) §6.2 asks 20 questions; each is answered here or carried as an open question.

| §6.2 | Where answered | Open question |
| --- | --- | --- |
| 1. One crate or two | 4.1 | 1 |
| 2. The window layer, Wayland or X11, windows in scope | 5.1, 5.3, 7.5 | 2, 3, 4 |
| 3. The surface | 6.1 | 3 (the Wayland system backend) |
| 4. Without Vulkan 1.1 | 6.2, 6.5, 19.2 | 6, 7 |
| 5. Vsync and rest | 6.6 | 5 (the event loop) |
| 6. Mouse buttons | 7.1 | 11 |
| 7. Keys and shortcuts | 7.4 | 14 |
| 8. The IME | 8 | 15, 16 |
| 9. The clipboard | 9 | 17 |
| 10. Fonts | 11 | 21 |
| 11. DPI and monitors | 12 | |
| 12. Window chrome | 13.1, 13.2 | 22 |
| 13. Lifecycle and the background | 14.6, 14.7 | 28 |
| 14. Security duties | 14 | 24, 25, 26, 28, 31 |
| 15. Accessibility | 10 | 18, 19, 20, 46 |
| 16. Env values | 13.3, 13.4 | 19 (the D-Bus client for Linux settings) |
| 17. Plugins on desktop | 15 | 29, 30, 31 |
| 18. Images | 16 | 45 (E5's order) |
| 19. Packaging | 17 | 32 |
| 20. Toolchain and tests | 18, 19 | 33 to 42 |

### 22.1 The 75 W/L rows by slice

Each row [`desktop-parity.md`](../desktop-parity.md) marks for these hosts (75 since its correction of 2026-12-11), with the slice that covers it on Linux and Windows, or "later" (not in the first scope; it stays at its status). "Core" marks a row that also needs a framework change of section 20.

| Row (status today) | Linux | Windows | Note |
| --- | --- | --- | --- |
| Top-level window (Partial) | L1 | W1b | |
| Multiple windows (Partial) | later | later | one window per app first (7.5) |
| Owned windows (Not planned) | later | later | needs multiple windows |
| Modal windows (Partial) | later | later | the in-window `dialog` stays |
| Minimise, maximise, restore (Not planned) | L3 (header bar requests, core) | later | the system frame does it on Windows; an app API is later |
| Full screen (Not planned) | later | later | |
| Window size and position persistence (Not planned) | later | later | |
| Custom title bar (Not planned) | L3 (GNOME, core) | later | 13.1, 13.2 |
| Frameless windows (Not planned) | later | later | |
| Transparent windows (Not planned) | later | later | needs DirectComposition on Windows (6.3) |
| Backdrop materials (Not planned) | not applicable | later | |
| Per-monitor DPI (Partial) | L3 | W1b | 12 |
| Mixed-DPI moves (Partial) | L3 | W1b | 12 |
| Monitor list and placement (Not planned) | later | later | 12 |
| Always on top (Not planned) | later | later | |
| Single instance (Not planned) | later | later | |
| Open documents from the file manager (Planned) | later | later | with R-CORE-19 |
| Custom URL schemes (Planned) | later | later | with R-CORE-19 and packaging |
| Splash screen (Not planned) | not built | not built | the page colour shows before the first frame (W1b, L1), which is the desktop's splash |
| Application lifecycle events (Partial) | L4 | W3 | the background rule (14.6); quit is the close (14.7) |
| Close request with veto (Not planned) | later (core) | later (core) | close without veto in L4, W3 |
| Session end (Not planned) | L4 | W3 | 14.7 |
| Platform-standard shortcuts (Partial) | L2 | W2 | Ctrl is the convention; no key rule needed (7.4) |
| Floating tool windows (Not planned) | later | later | |
| Tear-off tabs (Not planned) | later | later | |
| Mouse buttons (Planned) | L2 (core) | W2 | 7.1 |
| Hover, enter, leave (Partial) | L2 | W2 | widgets' hover states are R-DESK-1's, not the host's |
| System cursors (Partial) | L2 | W2 | |
| Custom cursor images (Not planned) | later | later | |
| Mouse wheel (Partial) | L2 | W2 | |
| Precise trackpad scrolling (Partial) | L2 | W2 | 7.3 |
| Trackpad pinch (Not planned) | later (core) | later (core) | needs R-CORE-20's scale gesture |
| Touch on desktop (Partial) | L2 | W2 | 7.6 |
| Pen and tablet (Partial) | later | W2 (as a pointer kind) | Android and Apple report the pen today; pressure and tilt need a core field |
| Keyboard layout awareness (Partial) | L2 | W2 | page keys in L2 (core); physical codes later (question 14) |
| IME on Windows (Partial) | | W4a | TSF (8.1) |
| IME on Linux (Partial) | L4 (Wayland), L5 (X11) | | 8.2 |
| IME candidate window placement (Partial) | L4, L5 | W4a | 8.3 |
| Dead keys and compose (Partial) | L2 | W2 | 8.4 |
| Drop from other apps and the file manager (Not planned) | later | later | |
| Drag out to other apps (Not planned) | later | later | |
| Clipboard text (Partial) | L4, L5 | W4b | 9 |
| Clipboard rich formats (Not planned) | later | later | |
| Clipboard images (Not planned) | later | later | |
| Clipboard files (Not planned) | later | later | |
| Primary selection (Linux) (Not planned) | later | | 9.4 |
| Modeless dialog (Not planned) | later | later | needs a second window or R-CORE-4's overlay layer |
| Font fallback (Partial) | L1 | W1b | 11 |
| Raster images (Planned) | after E5 and the D-RENDER-11 experiment | W3, after E5 (WIC) | 16; lane E5 builds images into 0.1.0 |
| GPU surface embedding (Not planned) | later | later | |
| Native child windows (Planned) | with R-PKG-8 | with R-PKG-8 | |
| Light and dark from the system (Partial) | L3 | W3 | 13.4 |
| System accent colour (Not planned) | later (core) | later (core) | the sources are named in 13.4; `Env` has no field |
| High contrast (Partial) | L3 | W3 | `increase_contrast`; Windows' high-contrast colour themes are later |
| Windows UI Automation (Planned) | | W6 | 10 |
| Linux AT-SPI (Planned) | L6 | | 10 |
| OS text size (Partial) | L3 | W3 | 13.4 |
| Reduced motion (Partial) | L3 | W3 | 13.4 |
| System locale and languages (Partial) | L1 (font chain) | W1b (font chain) | a locale in `Env` is R-CORE-26 |
| Power and sleep events (Partial) | L3 (power saving) | W3 (power saving) | suspend and resume events are later (core) |
| MSIX (Not planned) | | P1 | 17.1 |
| EXE installer (Not planned) | | not built | 17.1 |
| MSI (Not planned) | | P1 (question 32: MSI on Windows; its tool is question 48) | 17.1 |
| AppImage (Not planned) | later | | 17.2 |
| deb and rpm (Not planned) | later | | 17.2 |
| Flatpak (Not planned) | P1 | | 17.2 |
| Snap (Not planned) | not built | | 17.2 |
| Code signing and notarisation (Partial) | P1 (Flatpak repository signing) | P1 (Authenticode) | |
| Microsoft Store (Not planned) | | later | after MSIX |
| Self-contained deployment (Partial) | L1 (one binary) | W1b (one binary) | |
| Sandboxing (Not planned) | P1 (Flatpak) | later (MSIX AppContainer) | |
| ARM64 builds (Partial) | L1 | W1b | question 25 |
| Direct3D on Windows (Planned) | | W1a, W1b | 6.3, 6.4, 6.7 |
| Vulkan (Partial) | L1 | W5 | 6.1, 6.4 |
| Frame scheduling on vsync (Partial) | L1 | W1b | 6.6 |

### 22.2 The map as corrected

The coordinator corrected the map on 2026-12-11 after this spec's first draft: "Direct3D on Windows" is Planned and W/L, citing D-DESKTOP-05; "Vulkan" cites `VulkanBackend::new` (D-RENDER-26); "Pen and tablet" names the Apple host beside Android; "Font fallback" waits for lane A only, as section 11.1 says. The map now marks 75 rows W/L (31 Partial, 8 Planned, 36 Not planned, its §6.1). Table 22.1 follows the corrected map. One wording point remains: the map's §6.2 question 4 says D-DESKTOP-04 "tests Windows in a virtual machine", where D-DESKTOP-04 says testing needs "a virtual machine or the public CI's runners".

## 23. Facts to verify

Each item is marked "unchecked" where it appears above; the slice that relies on it checks it first.

1. **Dependency counts** (approximate, crates.io metadata, not cargo's resolver): `windows` 0.62.2: 14 crates; `accesskit_windows` 0.35.2 with it: about 21; the Linux stack of 5.3 (`wayland-client`, `wayland-protocols`, `x11rb`, `xkbcommon-dl`): 32 beside them with `calloop` among the roots, about 28 without it, about 29 with the `system` backend; `calloop` 0.14.5: 8; `accesskit_unix` 0.24.1: about 86; `winit` 0.30.13 with default features: about 71 on Linux (among them `smithay-client-toolkit`, `sctk-adwaita`, `tiny-skia`, `ab_glyph`, `x11rb` 0.13.2, `x11-dl`, `calloop` 0.13.0) and 12 on Windows (with `windows-sys` 0.52.0, a third `windows-sys` beside the 0.45.0 and 0.61.2 in `framebind/Cargo.lock`). The plan reruns them with `cargo tree` once a crate is approved.
2. Whether FXC compiles `naga`'s HLSL at `vs_5_0` (6.3): the source says no; not run.
3. The Windows PC's GPU driver: Vulkan 1.1 and Direct3D 11 feature level, read on the PC (19.2).
4. The orientation of `VK_KHR_incremental_present` rectangles on Windows and Linux drivers (6.1).
5. `DCompositionWaitForCompositorClock`'s behaviour and availability on Windows 11 ARM (6.6).
6. Destroying a `wl_data_source` that is the selection unsets it (9.2); Klipper's `x-kde-passwordManagerHint` (9.2, 9.3).
7. The UTM Linux VM's GPU path (VirGL, no Vulkan) and lavapipe's version there (19.3).
8. `WerSetFlags(WER_FAULT_REPORTING_FLAG_NOHEAP)` and Recall's treatment of display affinity (14.1, 14.4).
9. `ITfThreadMgr::AssociateFocus` with no document manager as secure entry, `SetInputScope(IS_PASSWORD)`, `ITextStoreACP2`'s minimum Windows version, and whether TSF needs `ITfMessagePump` (8.1).
10. Windows 11's UI font and Segoe UI Emoji's COLR version (11.2).
11. The Wayland `suspended` state across GNOME and KDE (14.6).
12. GNOME's and KDE's text-input-v3 support with IBus and Fcitx, and whether they honour `sensitive_data` (8.2).
13. `RLIMIT_MEMLOCK` on current distributions and `VirtualLock`'s working-set bound (14.3).
14. The Windows PC's touchpad: a precision touchpad, for DirectManipulation (21.2 W2).
15. Every crate named lists a minimum Rust version at or below 1.100.0 (crates.io; `wayland-client` 0.31.15 and `wayland-backend` 0.3.17 declare 1.71, `rustix` 1.1.6 1.65, `ureq` 3.6.0 1.85); the dependency counts of the HTTPS crates of 15.2 were not run.
16. **Platform API behaviour stated without a link.** Each slice reads its references before it builds on them: Win32 (window messages, pointer input, TSF (`ITfThreadMgr`, `ITextStoreACP2`, `ITfContextOwnerCompositionSink`, `ITfKeystrokeMgr`), `SetInputScope`, DPI, DWM attributes, `WM_RENDERFORMAT`, session notifications, `VirtualLock`, WER) on Microsoft Learn; DirectManipulation and DirectWrite's `IDWriteFontFallback`; the Wayland protocols (`xdg-shell`, `xdg-decoration`, `text-input-unstable-v3`, `fractional-scale-v1`, `viewporter`, `cursor-shape-v1`, `presentation-time`, `primary-selection`, `ext-data-control`) at wayland.app or in `wayland-protocols`; the X11 extensions (XInput 2, XKB, Present, RandR) and ICCCM's selections and `INCR`; the XDG desktop portal's Settings, FileChooser, OpenURI and Notification interfaces; logind's `Session` and `Manager` interfaces; AT-SPI2; fontconfig's `FcFontSort`; `libxkbcommon`'s compose API; `prctl(2)`.

## 24. Sources

- This repository at the tree of 2026-12-11 (HEAD `10d807f7` with lane G's uncommitted changes): `crates/framebind-render/src/vulkan/surface.rs`, `vulkan/mod.rs`, `vulkan/device/mod.rs`, `shaders/*.wgsl`, `shaders/msl.rs`, `build.rs`; `crates/framebind-android/src/vulkan_surface/mod.rs`; `crates/framebind-host/src/{surface,mapped_file,page_lock,zero_on_free,thread_name}`; `crates/framebind-core/src/input.rs`, `text_input/mod.rs`; `crates/framebind-apple/src/{lib.rs,touch,codes.rs}`; `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`.
- `naga` 30.0.1's source: `src/back/hlsl/mod.rs`, `writer.rs`, `help.rs` (the cargo registry copy on this Mac).
- The crates.io API (`/api/v1/crates/<name>`, `/versions`, `/<version>/dependencies`), read 2026-12-11.
- Microsoft: [Shader Model 5.1](https://learn.microsoft.com/en-us/windows/win32/direct3dhlsl/shader-model-5-1); [Hardware Tiers](https://learn.microsoft.com/en-us/windows/win32/direct3d12/hardware-support); [SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity); [Clipboard Formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats); [Open sourcing the DXIL validator hash](https://devblogs.microsoft.com/directx/open-sourcing-dxil-validator-hash/); [INF-0004 validator hashing](https://microsoft.github.io/hlsl-specs/proposals/infra/inf-0004-validator-hashing). Cited and not read here (unchecked): `DCompositionWaitForCompositorClock`, `DWMWINDOWATTRIBUTE`, `VirtualLock`.
- Parallels: [KB 129497](https://kb.parallels.com/en/129497); [Windows 11 on Apple Silicon](https://www.parallels.com/en/windows-11-arm-apple-m-series/).
- GPUI: `.superpowers/sdd/2026-12-11-desktop-win-linux/gpui-reference.md` (a design reference; Apache-2.0, no code taken).

## Open questions for the maintainer

Each question has its options, the recommendation, and what it blocks. Every new dependency, tool, Rust target and build or CI change is one of them (rules 3 and 4). The maintainer answered questions 1 to 46 on 2026-12-12; questions 47 and 48 are new and open.

**Crates and the window layer**

1. **Crate layout.** (a) one desktop crate; (b) one crate per OS; (c) one per OS and a facade `framebind-desktop` with the `app!` macro. **Recommend (c)**, plus `framebind-gallery-desktop`: four workspace members (4.1). Blocks L1. **Answered 2026-12-12:** as recommended: per-OS crates, the facade and the desktop gallery.
2. **Window layer.** (a) the platform APIs directly; (b) `winit` 0.30.13 (Apache-2.0; about 71 crates on Linux, 12 on Windows). **Recommend (a)**: winit 0.30's IME carries no surrounding text (0.31, in beta, adds it), its Windows wheel events have no phases, and the security duties need the raw platform anyway (5.1). Blocks L1 and W1. **Answered 2026-12-12:** as recommended: our own code on the OS APIs, not winit.
3. **The Linux crates (rule 3).** `wayland-client` `=0.31.15` (`system`, `dlopen`), `wayland-backend` `=0.3.17`, `wayland-protocols` `=0.32.13` (`client`, `staging`, `unstable`), `xkbcommon-dl` `=0.4.2` (`x11`), and for X11 `x11rb` `=0.14.0` (`xkb`, `randr`, `xinput`, `present`, `render`, `cursor`, `resource_manager`, `allow-unsafe-code`, `dl-libxcb`); all MIT or MIT OR Apache-2.0 (5.3). **Recommend all.** Blocks L1 (the Wayland crates and xkbcommon) and L5 (`x11rb`). **Answered 2026-12-12:** as recommended: the Linux crates (rule 3 yes).
4. **Wayland and X11 in one binary.** (a) both, chosen at run time, Wayland first; (b) Wayland only; (c) X11 only. **Recommend (a)** (5.3). Blocks L5's place in the plan. **Answered 2026-12-12:** as recommended: both displays in one binary, Wayland first.
5. **The Linux event loop.** (a) our own `poll` loop with `rustix` `=1.1.6` as a new direct dependency (not in `framebind/Cargo.lock` today; the Wayland crates bring it anyway); (b) `calloop` `=0.14.5` (8 crates). **Recommend (a)** (5.3). Blocks L1. **Answered 2026-12-12:** as recommended: our own `poll` loop on `rustix` `=1.1.6` (rule 3 yes).

**Rendering**

6. **Vulkan device ranking.** Rank by type (integrated, discrete, virtual, other, CPU), then version, a `framebind-render` change; or discrete first; or today's rule (newest version, first enumerated on a tie). **Recommend integrated first** (6.2). Blocks L1. **Answered 2026-12-12:** as recommended: integrated first.
7. **A CPU Vulkan device.** (a) accept `lavapipe` as the last resort, logged `cpu=1`; (b) refuse every CPU device. **Recommend (a)** (6.2). Blocks L1. **Answered 2026-12-12:** as recommended: `lavapipe` as the last resort.
8. **Direct3D 11 or 12.** (a) Direct3D 11 with hand-written HLSL for every primitive (about fourteen once E5 and E10 land, one more per later primitive); (b) Direct3D 12 with `naga`'s HLSL (the `hlsl-out` feature on `naga`, a build change, and resource binding tier 2); (c) both, 12 later. Either puts `windows` `=0.62.2` into `framebind-render` for Windows targets (rule 3), with new entries in the `framebind/`, `fuzz/` and `mobile/` locks. **Recommend (a)**, for reach (Parallels offers 11.1; WARP; older GPUs) (6.3). Blocks W1. **Answered 2026-12-12:** as recommended: Direct3D 11 with hand-written HLSL; `windows` `=0.62.2` in `framebind-render` (rule 3 yes).
9. **Where the Direct3D shaders are compiled (rules 3 and 4).** (a) FXC in `build.rs` on Windows only; (b) bytecode committed with a hash manifest and a test, regenerated by a Windows-only script with FXC; (c) at run time with the OS's `D3DCompile`. **Recommend (b).** FXC (Windows SDK) is a tool on the Windows machine. Blocks W1. **Answered 2026-12-12:** as recommended: bytecode committed with a hash manifest and its test.
10. **Backend order on Windows.** (a) Direct3D 11, then Vulkan, then WARP, with an app preference in `RendererConfig` and the lab key `backend=`; (b) Vulkan first, Direct3D on failure; (c) a per-machine rule. **Recommend (a) until W5's measure (21.3) decides**, then (c) if it says so (6.4). Blocks W5 and the default in W1. **Answered 2026-12-12:** as recommended: Direct3D 11, then Vulkan, then WARP, until W5 measures.

**Input and text**

11. **Mouse buttons in the core (R-DESK-1).** Add `PointerButton`, `PointerEvent::with_button` and `BuildCx::on_secondary_click_at` now, in L2; or wait for a separate R-DESK-1 spec. **Recommend now** (7.1). Blocks L2 and W2. **Answered 2026-12-12:** as recommended: mouse buttons now, in L2.
12. **Cursor themes on Wayland.** (a) the cursor-shape protocol only; (b) also load themes (`wayland-cursor`, `xcursor`). **Recommend (a)** (7.2). Blocks nothing first. **Answered 2026-12-12:** as recommended: the cursor-shape protocol only.
13. **Touchpad inertia.** Windows: DirectManipulation with the system's inertia as host flings, or our own physics; Linux: the framework's `Decay` fling, GTK's curve later. **Recommend DirectManipulation and `Decay`** (7.3). Blocks W2 and L2. **Answered 2026-12-12:** as recommended: DirectManipulation on Windows, `Decay` on Linux.
14. **Keys.** Add `Key::PageUp`, `PageDown`, `Insert`, `F(u8)` now (additive); physical key codes later. **Recommend** (7.4). Blocks L2. **Answered 2026-12-12:** **differently: physical key codes now too**, in L2, beside `PageUp`, `PageDown`, `Insert` and `F(u8)`. The body (7.4) designs the form: `KeyCode`, a newtype over the USB HID usage, recommended over an enum of positions.
15. **Windows IME.** IMM32 first, TSF later on evidence; or TSF from the start. **Recommend IMM32 first** (8.1). Blocks W4. **Answered 2026-12-12:** **differently: TSF from the start.** The body (8.1) designs the text store, its locks, the composition ranges and secure entry without a context; W4 splits into W4a (TSF, large) and W4b (the clipboard), on the Windows PC.
16. **X11 IME.** Our own XIM client on `x11rb`; the `xim` crate (a dependency to count when asked); no IME on X11. **Recommend our own**, decided when L5 starts (8.2). Blocks L5. **Answered 2026-12-12:** as recommended: our own XIM client.
17. **A sensitive copy on Linux**, where no protocol keeps a clip from every clipboard manager: (a) refuse it, as HC §8 says for a platform without history exclusion; (b) allow it with `x-kde-passwordManagerHint`, the 60 s clear and the limit written into HC §14. **Recommend (b)**, a change to HC §8's rule for Linux (9.2). Blocks L4. **Answered 2026-12-12:** as recommended: (b), allowed with the hint, the 60 s clear and the limit written.

**Accessibility and D-Bus**

18. **`accesskit_windows` `=0.35.2`** (MIT OR Apache-2.0; keeps the pin `accesskit_consumer =0.39.2`; its `windows` 0.62 is the host's), or our own UI Automation adapter. **Recommend the crate**, checked with Narrator in W6 (10.1). Blocks W6. **Answered 2026-12-12:** as recommended: `accesskit_windows` `=0.35.2`.
19. **The Linux D-Bus client.** (a) `accesskit_unix` `=0.24.1` with `zbus` 5.19 (about 86 crates, an executor of its own; 0.24.2 needs an `accesskit_consumer` pin bump) as the one client for AT-SPI, the settings portal, logind and the plugins, with D-REUSE-03 changed to allow an async runtime inside a platform adapter's own threads on Linux; (b) blocking D-Bus wire code of our own, keeping D-REUSE-03 whole, with our own AT-SPI adapter. **Recommend (a)** (10.1). Blocks L3 (settings), L6 and D1 on Linux. **Answered 2026-12-12:** as recommended: (a), `accesskit_unix` `=0.24.1` with `zbus` 5.19; D-REUSE-03 relaxed for the Linux adapter's own threads.
20. **Accessibility Insights for Windows** as a test tool on the Windows PC (rule 3). **Recommend.** Blocks W6's check. **Answered 2026-12-12:** as recommended (asked on the Windows PC when W6 starts).

**Fonts, chrome and security**

21. **Linux fonts.** `libfontconfig` through our own `dlopen` declarations, bounded by `MAX_FONT_ENTRIES`; a fontconfig crate; our own parser. **Recommend the first** (11.3). Blocks L1. **Answered 2026-12-12:** as recommended: our own fontconfig declarations.
22. **Decorations on GNOME.** (a) a framework header bar (`window_bar`) asking for window actions through (a1) new `PlatformRequest` variants (breaking) or (a2) a separate pull, `App::take_window_requests()` (additive), its `WindowRequest` enum exhaustive (a2b: guideline 40's list grows from eight to nine) or `#[non_exhaustive]` (a2a: the list stands); (b) `libdecor` through `dlopen`; (c) none. **Recommend (a2b)** (13.2). Blocks L3. **Answered 2026-12-12:** as recommended: (a2b), the framework header bar; guideline 40's list grows to nine. (Planning added: `ResizeEdge` travels inside `WindowRequest` and is exhaustive too, as `FlingAxis` is, so the list grows by two, and E1 and E12's `AutofillHint` may join it first: section 20.)
23. **The desktop build script.** `scripts/build-desktop.sh` with its test (a build change, rule 4), and Git for Windows to run it on the Windows PC (a tool, rule 3). **Recommend** (17.3). Blocks L1. **Answered 2026-12-12:** as recommended: `build-desktop.sh` and Git for Windows.
24. **The `zero_on_free = off` acknowledgement.** The `app!` expansion reads `framebind-app.toml` from the app's folder at compile time; or the reason as a macro argument. **Recommend the file** (4.2). Blocks L1. **Answered 2026-12-12:** as recommended: `framebind-app.toml` read in the `app!` expansion.
25. **`PR_SET_DUMPABLE(0)` in Linux release builds**, with a named opt-out. **Recommend** (14.4). Blocks L4. **Answered 2026-12-12:** as recommended.
26. **`WerSetFlags` without the heap on Windows.** **Recommend** (14.4). Blocks W3. **Answered 2026-12-12:** as recommended.
27. **The `windows_subsystem` attribute line** in the app's `main.rs` (the template and the guide), or linker arguments from a build script. **Recommend the line** (4.2). Blocks W1. **Answered 2026-12-12:** as recommended.
28. **"Background" on a desktop.** Minimised, hidden, suspended or a locked session, not focus loss, with an additive `AppConfig::mask_on_focus_loss`. **Recommend**, a change to what HC §13 says (14.6). Blocks L4 and W3. **Answered 2026-12-12:** as recommended, with `mask_on_focus_loss`.

**Plugins**

29. **The shape of `DesktopPlugin`** (the Rust half itself is decided by D-PLUGIN-19): (1) a trait object mirroring the Kotlin `Plugin` class; (2) a table of closures; (3) the half implements `NativeSide` itself. **Recommend (1)** (15.1). Blocks D1. **Answered 2026-12-12:** as recommended: a trait like Kotlin's `Plugin`.
30. **The HTTPS plugin's desktop stack.** (a) `ureq` on rustls on both OSes (D-DESKTOP-03's stack); (b) each system's own (WinHTTP with SChannel; on Linux `libcurl` loaded at run time, which is a distribution library, not one system stack); (c) WinHTTP on Windows, `ureq` on rustls on Linux. **Recommend (c)** (15.2): new dependencies `ureq` `=3.6.0`, `rustls` `=0.23.48`, `ring` `=0.17.14`, `rustls-platform-verifier` `=0.7.1` in the HTTPS plugin crate for Linux targets (rule 3). Blocks the HTTPS plan's task N16. **Answered 2026-12-12:** as recommended: WinHTTP on Windows, `ureq` on rustls on Linux. **Changed 2026-12-23:** the Linux half uses the system's libcurl, loaded at run time ([spec](2026-12-23-plugin-halves-apple-desktop.md) §4), so none of these crates is added; the half is the crate `framebind-plugin-https-desktop`.
31. **Secure storage on desktop (rule 4: key handling).** Windows: a TPM key through CNG where present, DPAPI otherwise, or Credential Manager; Linux: the Secret Service over D-Bus, the Secret portal in Flatpak. **Recommend the TPM with DPAPI fallback, and the Secret Service with the portal** (15.3), as lane E7's desktop half with its threat model first. Blocks the vault's desktop release. **Answered 2026-12-12:** as recommended: a TPM key through CNG with DPAPI as fallback, and the Secret Service with the Secret portal, as E7's desktop direction.

**Packaging, twins and machines**

32. **Packaging (rule 4; tools under rule 3).** The zip and the tarball for development; MSIX (`makeappx`, `signtool`, a certificate) and Flatpak (`flatpak-builder`, a runtime) for releases; no MSI, AppImage, deb, rpm or Snap at first. **Recommend** (17). Blocks P1. **Answered 2026-12-12:** **differently: MSIX and Flatpak for releases, plus MSI on Windows.** The MSI tool is asked when P1 starts (question 48).
33. **The GTK twin's language.** Rust with `gtk4-rs` and `libadwaita-rs` in its own workspace; C; Python. **Recommend Rust** (18.2). Blocks T1. **Answered 2026-12-12:** as recommended: the GTK twin in Rust.
34. **Twin and measurement tools (rule 3).** The .NET SDK and NuGet's Windows App SDK for the WinUI twin (in its own project); PresentMon; `ydotool` or a `uinput` helper on Linux. **Recommend all** (18.4). Blocks T2 and M1. **Answered 2026-12-12:** **differently: asked per tool**, each when the slice that uses it starts; nothing is approved in bulk.
35. **Physical machines for rule 17.** A Windows PC and a Linux PC (at least one laptop each, for energy), since a virtual machine's GPU and energy numbers do not count. **Recommend, with the machines named by the maintainer** (18.4). Blocks M1 and every slice's "done" (21.3). **Answered 2026-12-12:** **differently: the maintainer is getting a Windows PC and a Linux PC.** Until they arrive, desktop measures wait (each slice's rule 17 measure runs when the machines exist), and builds and tests run in the Podman container and the UTM Linux VM.

**Toolchain, checks and test machines**

36. **Rust targets (rule 4).** Add `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` to `rust-toolchain.toml`; or document `rustup target add` for desktop work only. **Recommend adding them** (19.6). Blocks L1 and W1. **Answered 2026-12-12:** as recommended: the four targets in `rust-toolchain.toml`.
37. **`deny.toml` targets (rule 4).** Add the Windows targets to `[graph] targets`. **Recommend** (19.6). Blocks W1. **Answered 2026-12-12:** as recommended.
38. **`scripts/check-target-deps.sh` (rule 4).** Extend it to the four desktop targets with the rules of 19.6. **Recommend** (19.6). Blocks L1 and W1. **Answered 2026-12-12:** as recommended.
39. **The Linux container (rule 3).** Podman (free) or Docker Desktop (paid for larger companies), with Mesa's `lavapipe`, weston and Xvfb. **Recommend Podman** (19.3). Blocks L1's checks. **Answered 2026-12-12:** as recommended: Podman.
40. **The Windows guest (rule 3).** Parallels Desktop, a paid product, which offers Direct3D 11.1 to the guest; or UTM, free, with WARP only. Inside it: rustup, Visual Studio Build Tools (the MSVC linker, the Windows SDK with FXC, `dumpbin`). **Recommend Parallels with the Build Tools** (19.2). Blocks W1. **Answered 2026-12-12:** **differently: no Windows virtual machine.** Windows work waits for the physical Windows PC; before it, Windows code is only type-checked on this Mac (`cargo clippy --target x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`); the FXC bytecode, every Windows run and the Narrator checks wait for the PC; the Linux line runs first (19.2, 21.2, 21.6).
41. **The Linux VM (rule 3).** UTM (free) or Parallels, with GNOME, KDE Plasma, Orca, IBus and Fcitx 5 with a Japanese input method, and GTK's development files. **Recommend UTM** with those (19.3). Blocks L3, L4 and L6's checks by eye. **Answered 2026-12-12:** as recommended: a UTM Linux VM with GNOME, KDE, Orca, IBus, and Fcitx 5 with Japanese.
42. **Cross-linking tools.** None at first; `cargo-xwin` or `cargo-zigbuild` asked for later if building on the PC or in the VM is too slow. **Recommend none now** (19.4). Blocks nothing. **Answered 2026-12-12:** as recommended: no cross-linking tools now.

**Records and order**

43. **D-DESKTOP-01's "no `framebind-*` change".** Record that the desktop hosts change `framebind-core`, `framebind-host`, `framebind-render` and `framebind-widgets` as section 20 lists (D-DESKTOP-05 already records the renderers). **Recommend recording it** with D-DESKTOP-06. Blocks nothing; the decisions file is the coordinator's. **Answered 2026-12-12:** as recommended: recorded with D-DESKTOP-06.
44. **The oldest Windows.** (a) Windows 11 only (22H2 or later); (b) Windows 10 22H2 too; (c) Windows 10 1809 or later. The vsync source prefers a Windows 11 call and falls back to `DwmFlush`; `WDA_EXCLUDEFROMCAPTURE` needs Windows 10 2004; the clipboard history formats need 1809 (unchecked). **Recommend (a)**, with the fallbacks kept so (b) costs only testing. Blocks W1. **Answered 2026-12-12:** **differently: Windows 10 1809 and later.** On a build older than an API's minimum, its protection runs as a logged, documented limit, never a refusal (14.11, with each API's minimum and the test versions).
45. **The order of lanes E5 and E10 against the desktop slices.** (a) E5 and E10 first in the renderer's shared files, the desktop slices beside them in their own files, W1a's shaders after them; (b) the desktop's renderer work first; (c) both at once on the file split. **Recommend (a)** with the file split of 21.5. Blocks W1a's shaders. **Answered 2026-12-12:** as recommended: (a), E5 and E10 first (D-SCOPE-29).

**Rule 17**

46. **Accessibility tree readers for rule 17 on desktop.** A Linux reader over AT-SPI and a Windows reader over UI Automation, each writing `ax-dump`'s line format for `scripts/ax-compare.ts` (new tools in `benchmarks/`, like `ax-dump.swift`); or name accessibility a rule 17 exception on desktop. **Recommend the readers** (21.3). Blocks L6's and W6's "done". **Answered 2026-12-12:** as recommended: readers over AT-SPI and UI Automation in `ax-dump`'s format.

**New and open (2026-12-12)**

47. **Testing older Windows builds without a virtual machine.** Section 14.11's limits show only on Windows 10 builds below 2004 and below build 22000. Options: (a) test on the Windows PC's own version only, and record the older builds as untested; (b) a second Windows installation on the PC (a second disk or partition) with Windows 10 Enterprise LTSC 2019, which is version 1809 (a licence the maintainer holds or buys; unchecked availability); (c) the public CI's Windows runners after the split, where an older image exists (unchecked). **Recommend (a) until the first desktop release, then (b) for the release's checks.** Blocks W3's check of the `limit=` lines only.
48. **The MSI tool (rule 3), asked when P1 starts.** The WiX Toolset (a .NET tool since version 4; the .NET SDK on the PC; licence MS-RL and, from version 6, an "Open Source Maintenance Fee" for some users, both unchecked until the question reads the current terms); or the Windows SDK's MSI database tools, `msidb` and Orca (unchecked whether they suffice to author an installer). **Recommend WiX**, its terms read at P1. Blocks P1's MSI.

## Decision entries the coordinator writes

- **D-DESKTOP-06: The Windows and Linux hosts' shape.** Per-OS host crates with a `framebind-desktop` facade and a desktop gallery binary; our own code on Win32, Wayland and X11 (no winit); Wayland and X11 in one binary; our own `poll` loop on `rustix`; TSF from the start on Windows and text-input-v3 and XIM on Linux; the physical key codes as HID usages; background as minimised, hidden, suspended or locked; Windows 10 1809 and later with logged limits; the Linux line first, the Windows line on the physical PC, no Windows virtual machine; D-DESKTOP-01's "no `framebind-*` change" replaced; D-REUSE-03 relaxed for the Linux accessibility adapter's own threads; guideline 40's list grows by `WindowRequest` and `ResizeEdge`.
- **D-RENDER-27: Direct3D 11 on Windows, first in order, with hand-written HLSL.** Direct3D 11 beside Vulkan, chosen at start in the order Direct3D 11, Vulkan, WARP until W5's measure; hand-written HLSL per primitive kept equal by the scene-set bound test; FXC bytecode committed with a hash manifest and a test; the Vulkan device ranked integrated first with `lavapipe` as the last resort; `windows` `=0.62.2` in `framebind-render` for Windows targets.
- **D-TEST-14: The desktop twins' pages and measures, and the machines.** The GTK 4 twin in Rust and the WinUI 3 twin in C#, on Home, List, Fields and Text first; each slice's rule 17 measure (21.3) on the physical Windows and Linux PCs when they exist; the Linux checks in Podman with lavapipe, weston and Xvfb, and a UTM Linux VM with GNOME, KDE, Orca, IBus and Fcitx 5; the accessibility tree readers over AT-SPI and UI Automation in `ax-dump`'s format; each tool asked when its slice starts.

