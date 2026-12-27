# The Framebind SDK on Linux and Windows: `create`, `doctor`, `build` and `run` for desktop apps (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status:** written on 2026-12-20; the maintainer answered its five questions the same day, and the plan had one review and this fix round. A plan: nothing in it is built. It is the SDK's part of [D-OSS-21](../decisions.md#d-oss-21), whose SDK line says that the SDK gains Linux and Windows (`create`, `doctor`, `build` and `run` for both) and that no plan for it existed.

**Goal:** a developer on Linux (Wayland) or Windows runs `framebind create hello`, `framebind doctor`, `framebind build linux` or `framebind build windows`, and `framebind run linux` or `framebind run windows`, and gets a desktop app built from the published crates, with its own title and app id, started with its log on the terminal. The same project still builds for Android, iOS and the Mac.

**Architecture:** the tool of [`2026-12-11-framebind-sdk.md`](2026-12-11-framebind-sdk.md) (crate `framebind-cli`, binary `framebind`) gains two platform words, `linux` and `windows`, beside `android`, `ios` and `mac`. A desktop app is one more binary crate in the app's workspace, `crates/<app>-desktop`, whose `main.rs` holds one `framebind_desktop::app!` line, as `crates/framebind-gallery-desktop/src/main.rs:55` does. Its settings are a file of their own, `framebind-desktop.properties`, read by the Rust tool only, as [D-IOS-23](../decisions.md#d-ios-23) gave Apple its own file; the tool hands the title and the app id to the build, and the hosts use them (the new host task H3). Every check of a built binary is the tool's own code over the `System` port: a hand-written ELF reader on Linux (the dynamic section) and PE reader on Windows (the imports and the load flags), so no `readelf` or `dumpbin` is needed and every rule runs in unit tests on the Mac. The tool builds only for the machine it runs on; on any other system `build linux` and `build windows` exit 2 with a fixed line, as the Apple routes do off a Mac (`NEEDS_A_MAC`, `crates/framebind-cli/src/apple/mod.rs:44`, uncommitted, another session's SA2).

**Tech stack:** Rust 1.100.1 (`crates/framebind-cli/src/pins/mod.rs:7` at HEAD), the standard library only (rule 3, as the SDK plan's "No dependency" constraint says). On Linux: glibc and a C linker (`cc`). On Windows: the MSVC target, Visual Studio's C++ build tools and the Windows SDK. `cargo install framebind-cli` itself links a binary, so a developer installs the linker before the tool (`cc` on Linux, `link.exe` from the C++ build tools on Windows); the guide and the README say so first (SD10).

**Inputs:** [D-OSS-16](../decisions.md#d-oss-16), [D-OSS-18](../decisions.md#d-oss-18) to [D-OSS-21](../decisions.md#d-oss-21), [D-DESKTOP-04](../decisions.md#d-desktop-04) to [D-DESKTOP-07](../decisions.md#d-desktop-07), [D-SCOPE-31](../decisions.md#d-scope-31), [D-IOS-23](../decisions.md#d-ios-23), [D-TEST-15](../decisions.md#d-test-15); the SDK spec [`../specs/2026-12-11-framebind-sdk.md`](../specs/2026-12-11-framebind-sdk.md) and plan [`2026-12-11-framebind-sdk.md`](2026-12-11-framebind-sdk.md) (form, `System` port, fakes, pins, `doctor` rows); the Apple release plan [`2026-12-14-apple-release.md`](2026-12-14-apple-release.md) (tasks SA1 to SA5 and their execution notes); the host spec [`../specs/2026-12-11-windows-linux-hosts-design.md`](../specs/2026-12-11-windows-linux-hosts-design.md) and plan [`2026-12-11-windows-linux-hosts.md`](2026-12-11-windows-linux-hosts.md) (its task H3, added 2026-12-20 for this plan); [`../host-contract.md`](../host-contract.md) §1 and §16; [`../../AGENTS.md`](../../AGENTS.md) (the four pillars, rules 3, 7, 9, 17, 18, 19, 22, 81, 96, guidelines 62 and 63); the release plan [`2026-12-11-first-public-release.md`](2026-12-11-first-public-release.md) (lanes D, K, S and task X). Code read on 2026-12-20; other sessions edit `crates/framebind-cli` (the Apple tasks SA2 and SA3) and the hosts, so each task reads its files again first.

## The maintainer's answers

All five answered 2026-12-20.

1. **Publish: "Publish all three".** `framebind-desktop`, `framebind-linux` and `framebind-windows` go to crates.io after `framebind-host`; `framebind-gallery-desktop` stays unpublished. Lane D adds their metadata; SD9 and release task X wait for it.
2. **Platforms: "All five".** `create` with no `--platforms` writes android, ios, mac, linux and windows (`Platforms::ALL`, `crates/framebind-cli/src/project/platforms.rs:20`, grows; SD1).
3. **Windows exe: "Safe, self-contained".** The static C runtime (`-C target-feature=+crt-static` for the MSVC targets in the template's `.cargo/config.toml`); `/DEPENDENTLOADFLAG:0x800` (imports load from System32 only) from the desktop crate's `build.rs`; and a resource file the tool writes itself (an icon made in code, the version information, a manifest with per-monitor v2 DPI, `longPathAware`, the Windows 10 `supportedOS` entry and `asInvoker`), linked by the same `build.rs`. No new crate, no `rc.exe`. Not checked: that `link.exe` takes a `.res` file given as a link argument, and that the load flag reaches every import; SD5b and SD9 check both on GitHub's Windows machine, and if `link.exe` refuses the `.res` the question goes back to the maintainer.
4. **Release output: "Folder plus archive".** A release build writes the folder with the binary alone and an archive of it made with the system's `tar` (`.tar.gz` on Linux; `.zip` through Windows' own `tar.exe`, whose zip writing with `-a` is not checked here).
5. **App name: "A proper name and app id".** Not the plan's first recommendation. `framebind-desktop.properties` carries `desktop.title` and `desktop.id`; the Linux host sets them as the Wayland window title and app id, and the Windows host sets the title. This is a 16th host task on 0.1.0's path: task H3 of the host plan, written there on 2026-12-20. Its form and checks are C2.

## Decided in this plan

Each row: the choice, the reason, and what it costs a pillar.

| # | Point | Choice | Reason | Cost |
| --- | --- | --- | --- | --- |
| C1 | The desktop half's shape | One binary crate `crates/<app>-desktop` with `[[bin]] name = "<app>"`, `doc = false`, `src/main.rs` holding `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`, `#![forbid(unsafe_code)]` and one `framebind_desktop::app!(\|\| AppConfig::new(<app>::app))` line, a `framebind-app.toml` with no `security.off` line (as the gallery's: `crates/framebind-gallery-desktop/src/main.rs:7`, `:55`), a `build.rs` (answer 3) and `icon.ico` (SD3). The title and app id reach the config through `app!` (host task H3), not through `main.rs`, so they live in one file | Host spec §4.2 (an app is a binary; the subsystem line, which a macro cannot write); the default `app!` form installs `ZeroOnFree` (`crates/framebind-desktop/src/lib.rs:319`); `doc = false` keeps the binary's documentation from colliding with the views library of the same name, the reason the gallery's binary carries `-desktop` (`crates/framebind-gallery-desktop/Cargo.toml:9` to `:15`; that `doc = false` clears it is not checked: SD3's template test runs `cargo doc`; if it does not, the binary is `<app>-desktop`) | Developer-friendly: a binary named after the app. None to security |
| C2 | The desktop settings | `framebind-desktop.properties` at the app's root, read by the Rust tool only: `desktop.platforms` (`linux`, `windows` or `linux,windows`), `desktop.crate`, `desktop.title` and `desktop.id`. **Title:** 1 to 50 printable ASCII characters, none of `<`, `>`, `&`, a quote or a backslash, not starting with `@` or `?` (the rule `create --name` already applies, `is_label` in `crates/framebind-cli/src/project/apple.rs:124`); `create` writes the `--name` label (default: the crate name). **App id:** the Android application id's form, reverse-domain: 3 to 247 bytes (with `.desktop` the id is a file name) of ASCII letters, digits, `_` and `.`, at least two segments, each starting with a letter; `create` writes the `--id` value unchanged (default `com.example.<crate with - as _>`). It is not the Apple bundle id of D-IOS-23, whose `-` the D-Bus well-known name rules discourage (those rules are from memory, not checked). Both values reach a Wayland request or a Win32 call, so they are untrusted input there: the tool checks them when it reads the file, `app!` checks them at compile time, and the host checks them at start (H3), each with the same limits; `tests/pins.rs` compares the tool's limits with H3's constants. Unknown keys, a key given twice, a continued line, a backslash and non-UTF-8 are refused; each refusal is exit 2 naming the file and the key, never the value | D-IOS-23: a platform's settings are its own file, and the Gradle plugin never sees them; answer 5 | Developer-friendly: the title is ASCII only in 0.1.0 |
| C3 | One project, five platforms | `--platforms` takes the five words; android from `framebind-app.properties`, ios and mac from `framebind-apple.properties`, linux and windows from `framebind-desktop.properties`. `project::locate` finds an app by any of the three files | The rule SA1's fix round 2 set (`crates/framebind-cli/src/project/mod.rs:82`) | None |
| C4 | Rust targets | The template's `rust-toolchain.toml` lists no desktop target; `build` uses the machine's own triple from `rustc -vV`'s `host:` line (`x86_64` or `aarch64`), with the MSVC triple of the same processor on Windows | A host's own standard library comes with every toolchain; listing a desktop target makes every machine of the project download it (pillar 2) | With "All five", a Linux or Windows developer also gets the Android and Apple halves (their crates, the Android Gradle root, the Swift shell's copy) and the Android targets in the toolchain file, which rustup downloads; `cargo test --workspace` compiles every crate the machine can, and `cargo fetch` with no `--target` downloads the sources of every platform's crates (not measured). A Windows machine whose rustup host is `-gnu` needs the MSVC target: a `doctor` row and `--fix` add it |
| C5 | Cross-building | None in 0.1.0: `build linux` on Linux only, `build windows` on Windows only; elsewhere exit 2 with "Linux apps build on a Linux machine; the guide's desktop section says why" or the Windows twin (the `doctor` rows are `n/a` off their OS, so the sentence does not send the developer there) | Host spec §19.4, question 42 answered 2026-12-12 (no cross-linking tool); the Windows route would need Microsoft's runtime and SDK downloaded with a licence accepted (`cargo-xwin`), which the tool never does (D-OSS-19 (2)) | Developer-friendly: a Mac developer cannot make a Windows exe; the release notes say so |
| C6 | Release flags | The template's `[profile.release]` stays the framework's (`lto = true`, `codegen-units = 1`, `strip = true`, `opt-level = 3`: `Cargo.toml:224` to `:228`, held equal by the drift test `template_profiles_match_the_workspace`, `crates/framebind-cli/tests/pins.rs:305`); `panic` stays `unwind`, since the hosts catch panics at every boundary (guideline 53) | One profile for every platform | Efficiency: unwinding tables stay in the binary |
| C7 | Size | `build` prints the binary's size in bytes; the test repository's jobs record the template app's release size per OS and processor; no limit fails a build in 0.1.0 | No desktop size budget is decided (host contract §16 holds Android's only) | A growth shows in the recorded numbers, not as a failure |
| C8 | Packaging and signing | Answer 4 and nothing more: no Flatpak, AppImage, MSIX, MSI or installer, no Authenticode signature. The release notes say: the Windows exe is unsigned and SmartScreen warns on first start; the Linux binary is unsigned; X11-only desktops do not run 0.1.0 apps The Linux folder also holds `share/`, the app's `.desktop` file and icon: GNOME Shell drops the notifications of a program without one (the maintainer, 2026-12-25). The tool installs nothing. | D-OSS-21's host list holds no P1; D-DESKTOP-06 makes MSIX, MSI and Flatpak the release formats, each signed, after P1 | Security: an unsigned binary has no publisher check; native feel: no installer |
| C9 | Lab keys and logs at `run` | `run` starts the binary with the developer's environment, so `FRAMEBIND_RENDERER` reaches the app as it does a hand-started one (`crates/framebind-linux/src/run/mod.rs:19`; read only when the app allows the lab override); the tool never prints its value. The app's lines stream unchanged; on Windows which stream carries them is W1b part 2's choice (SD6) | Android's `run` sets no lab property either (`crates/framebind-cli/src/run/mod.rs` has no `setprop`): the device keeps what `adb shell setprop` set, as the shell keeps what `export` set | None |
| C10 | `doctor --fix` on the desktops | One more target for the existing `rustup target add` kind (the MSVC triple on Windows); nothing else. It never runs `sudo`, a package manager (`apt`, `dnf`, `pacman`, `winget`), the Visual Studio installer or a registry write, and never installs a driver, a font or a library: each failing row prints the line the developer runs | D-OSS-19 (2): no licence accepted, no JDK or command-line tools installed; the same reasons hold for system packages (they need the administrator and change the whole machine) | Developer-friendly: a Linux developer copies one line per missing library |
| C11 | Where libraries load from | Linux: the binary may need only `libc.so.6`, `libm.so.6`, `libgcc_s.so.1` and the dynamic loader, and holds no `RPATH` or `RUNPATH` entry; its `PT_INTERP` path is the target's loader, and it holds no `DT_AUDIT`, `DT_DEPAUDIT`, `DT_FILTER` or `DT_AUXILIARY` entry (SD2's review, 2026-12-20). Windows: no import outside System32 and no delay import (changed on 2026-12-27: SD5b's note), `DependentLoadFlags` holding `LOAD_LIBRARY_SEARCH_SYSTEM32` (0x800), the output folder holding the exe alone, and a run with a planted DLL that must not load (SD5b, SD9) | The host loads its run-time libraries itself: in the working tree the Vulkan backend calls `loader::load_entry()` (`crates/framebind-render/src/vulkan/device/mod.rs:237`), which loads `vulkan-1.dll` with `LOAD_LIBRARY_SEARCH_SYSTEM32` (`vulkan/device/loader/mod.rs:31` to `:33`, `:48`, `:73`; both uncommitted, another session's; at HEAD line 237 holds `ash::Entry::load()`, the default search), as `dcomp.dll` loads (`crates/framebind-windows/src/vsync/clock.rs:71`). The build check covers what the host cannot: the imports the linker writes. A `RUNPATH` would make the `dlopen`s of `libvulkan.so.1`, `libwayland-client.so.0`, `libxkbcommon.so.0` and `libfontconfig.so.1` search a folder the binary names. Reading the 0x800 field proves only that it is in the file, hence the planted-DLL run | None |
| C12 | Downloads and their checks | The tool downloads nothing itself and adds no download on the desktops: `cargo generate-lockfile` and `cargo fetch --locked` fetch crates from crates.io, which cargo checks against the checksums in `Cargo.lock`; `rustup target add` runs only under `--fix`, after the one `y` (the SDK plan's S1d). No installer, package manager or archive is fetched (C5, C10) | Pillar 1: every download goes through a tool that checks what it fetches | None |
| C13 | Secrets and values in output | The SDK plan's Output rule: fixed ASCII sentences; no environment value, no captured tool output, no settings value (the title and app id are never printed). The app's own lines stream unchanged, and the framework writes no user text (rule 7). `--check` reads two lines of numbers only. The one exception is the absolute paths of `APP:` and `ARCHIVE:`, as the SDK plan's `APK:` path is: printed through `Path::display`, so they may hold non-ASCII characters of the developer's own folder names | Rule 7; the developer needs the path | None |

## What exists, and what it waits for

- **The tool.** HEAD holds `create` (with `--platforms` and the Apple half, SA1), `doctor` (with the Apple rows, SA4), the Android `build`, `run` and `add`. The Apple `build` (SA2: `src/apple/`, the platform word in `src/arguments/mod.rs`, the port's `run_lines` and `remove_dir_all`) is in the working tree, not committed; `run` for Apple (SA3) is not built. This plan's tasks that touch the same files (`arguments`, `main.rs`, `system`, `run`) start after SA2 is committed and SA3 has settled `run`'s platform word.
- **The port** reads at most `MAX_READ_BYTES` (1 MiB, `crates/framebind-cli/src/system/mod.rs:43` at HEAD) and has no copy and no ranged read, so a binary of several MB can be neither checked nor copied through it. SD2 adds both.
- **The Linux host** opens a Wayland window, draws, takes the mouse, touch and keyboard, and has the check run (`--check`, `crates/framebind-linux/src/check/mod.rs:25`): committed through L2 (`6585dfac`). Exit codes: 2 start refused, 3 no Vulkan device, 4 no display (`run/mod.rs:24`, `:36`), 5 unsupported platform, 101 a panic in the loop (`run/mod.rs:47`). Its title and app id are the program's file name (`wayland/client.rs:356` to `:358` at HEAD, `:358` to `:360` in the working tree; `app_name` at `wayland/window/mod.rs:155`) until H3.
- **The Windows host** opens no window: its `event_loop` is empty (`crates/framebind-windows/src/lib.rs:165` in the working tree, `:156` at HEAD). Its window, loop, the check run and the log sink are W1b part 2's (the host plan's W1b part 1 note, item 10). Until W1b part 2 lands, `framebind build windows` makes an exe that exits at once (its static imports still load, so the planted-DLL run works before it) and `framebind run windows` shows nothing.
- **The Windows log sink is two answers.** The host spec §14.10 (`docs/specs/2026-12-11-windows-linux-hosts-design.md:613`) sends the Windows host's lines through `OutputDebugStringW`; the code writes them to standard error (`crates/framebind-windows/src/lib.rs:158` in the working tree, `:149` at HEAD, `write_stderr_line`); `docs/host-contract.md` §1 says W1b part 2 adds an `OutputDebugStringW` sink for the release build. W1b part 2's choice is an input to SD6 (see there).
- **The desktop crates are unpublished** (every crate's `publish` comes from the workspace's `publish = false`, `Cargo.toml:54`); answer 1 adds them to lane D.

## Global Constraints

- Paths are relative to `framebind/`.
- **Never commit, stage or stash** (rule 1). Each task ends with the implementer listing the files it changed. The controller snapshots `git status --short` before each task.
- **Tests first** (rule 6): the test, run red (a missing item is a compile failure: say which), then the code. Never weaken, ignore or delete a test. Every guard gets a recorded break: removed, a test fails naming its rule, restored and compared with `cmp`.
- **Device-free and network-free tests** through the `System` fake (`src/system/fake.rs`), with Windows paths tested on the Mac as SA2 does. Binary fixtures for the ELF and PE readers are byte arrays built in the tests (no binary file in `templates/` or `tests/fixtures/`, SA1's rule), plus headers copied from a real build as hex text with their source named.
- **GitHub's machines** are reached through `desktop-test-runs` (D-TEST-15: actions pinned by commit, read-only permissions, no secrets; the coordinator pushes). SD0 sets its workflows up first, so every task's step there has a job to run in.
- **No dependency** (rule 3), at runtime or for tests, in `crates/framebind-cli`, and none in the template beyond answer 3.
- **Output:** C13.
- **Every tool by absolute path**, as the SDK plan's lookups do (`crates/framebind-cli/src/tools/mod.rs:99`, `cargo`, at HEAD). Windows tools from fixed folders only: `%SystemRoot%\System32` for `reg.exe` and `tar.exe`, `%ProgramFiles(x86)%\Microsoft Visual Studio\Installer` for `vswhere.exe`; Linux's `ldconfig` from `/sbin` or `/usr/sbin`.
- **Code rules:** `#![forbid(unsafe_code)]` stays; rule 18 (a source file aims at 1,500 lines, tests in their own files), rule 19 (100 lines a non-test function), rule 96, rule 81 (short full-word names), rule 86 (units in constant names), rule 88 (test names of at most 8 words), guideline 45 (no `unwrap()` outside tests).
- **Checks after every Rust task** (the SDK plan's "CLI checks", with Rust 1.100.1): `cargo fmt -p framebind-cli --check`; `cargo clippy -p framebind-cli --all-targets -- -D warnings`; `cargo test -p framebind-cli`; the function limits line with `CLIPPY_CONF_DIR=lints`; `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-cli --no-deps`; `scripts/check-size.sh`; the clippy lines for `x86_64-pc-windows-msvc` and `aarch64-unknown-linux-gnu` (compile checks; nothing runs). Each cargo line runs with `CARGO_INCREMENTAL=0`, a target folder of its own (`CARGO_TARGET_DIR=target/sdk-desktop`), and through `.superpowers/sdd/one-at-a-time.sh` at the repository root (the root `CLAUDE.md`'s two-builds rule).
- **Disk:** no `df`. A build that fails for space is reported as printed; `target/sdk-desktop` and every scratch folder are deleted at the end of each task.
- `cat` is `bat` on this machine: write files with the editor tools or `command cat`. Docs and comments follow guidelines 62 and 63.

## Review Focus

1. **Nothing quoted** beyond C13's exception; the environment's and the settings' values never printed.
2. **The OS is a value** of the port: the desktop routes' refusals, paths and tool names are tested for `MacOs`, `Linux` and `Windows` on the Mac.
3. **Load-path rules** (C11): each refused NEEDED name, each `RPATH` or `RUNPATH`, each import outside the list and a missing load flag has a negative test on built bytes; the planted-DLL run has its recorded break.
4. **`--fix` adds one target kind only** (C10), and the never-list has a test per item that it is not offered.
5. **Exit codes** 0, 1, 2, 64 as the SDK spec §2.3 assigns them; the app's own exit codes mapped to fixed sentences at `run`.
6. **The template keeps every security default**: `ZeroOnFree` through `app!`, no `security.off` line, the static runtime and the load flag.
7. **Rule 20:** the Linux library list lives in the tool and in `scripts/build-desktop.sh:44`, and the identity limits in the tool and in H3's constants; unit tests read the other copy and compare, as SA2 compares its tables with `build-apple.sh`. `--allow-screenshots` behaves as `build-desktop.sh` does (SD4).

## File Structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `src/project/platforms.rs` | the five words; `Platforms` gains `linux` and `windows`; `ALL` holds five; `desktop()` and `desktop_list()` | SD1 |
| `src/project/desktop.rs` (new), `src/project/tests/desktop.rs` (new) | `read_desktop`: `framebind-desktop.properties`, its four keys and their checks | SD1 |
| `src/project/mod.rs` | `locate` finds the third file | SD1 |
| `src/system/{mod,real,fake,tests}.rs` | `read_at` (offset and length, at most `MAX_READ_BYTES`), `file_size`, `copy_file`, and a deadline on `run_lines` | SD2 |
| `src/binary/{mod,elf,pe}.rs` (new), `src/binary/tests/` (new) | the ELF dynamic section reader and the PE import and load-config reader; pure | SD2 |
| `src/create/files.rs`, `src/create/icon.rs`, `src/create/templates/` | the desktop half: `crates/app-desktop/{Cargo.toml.in,framebind-app.toml,src/main.rs,build.rs}`, `crates/<app>-desktop/icon.ico` (made in code), `framebind-desktop.properties`, `cargo/config.toml` (written as `.cargo/config.toml`), `Cargo.toml.in`'s member and `framebind-desktop` line, `README.md`'s desktop rows | SD3 |
| `src/desktop/{mod,resources}.rs` (new), `src/desktop/tests/resources.rs` (new) | the Windows resource file writer; pure | SD5a |
| `src/desktop/{linux,windows}.rs` (new), `src/desktop/tests/{linux,windows}.rs` (new) | `build linux`, `build windows` | SD4, SD5b |
| `src/tools/windows.rs` (new), `src/tools/tests/windows.rs` (new) | the Windows lookups both `doctor` and `build` use: `reg.exe`, `vswhere.exe`, the Windows SDK root from `KitsRoot10` | SD8 |
| `src/arguments/mod.rs`, `src/main.rs` | the `linux` and `windows` words of `build` and `run` | SD4, SD5b, SD6 |
| `src/run/` | `run linux`, `run windows`, `--check` | SD6 |
| `src/doctor/{linux,windows}.rs` (new), `src/doctor/tests/{linux,windows}.rs` (new), `src/doctor/fix.rs` | the desktop rows and the MSVC target in `--fix` | SD7, SD8 |
| `src/pins/mod.rs`, `tests/pins.rs` | `LINUX_LIBRARIES`, `WINDOWS_SYSTEM_DLLS`, the identity limits; their comparisons with the script and H3 | SD1, SD4, SD5b |
| `tests/template.rs`, `tests/stub.rs`, `tests/desktop_build.rs` (new, `#[cfg(unix)]`) | the template builds the desktop crate; the real binary end to end on stubs | SD3 to SD6 |
| `tests/fixtures/planted-dll/` (new: `Cargo.toml.in`, `src/lib.rs`) | a library whose load writes a marker file, built only by the Windows job | SD5b |
| Workflows in `desktop-test-runs` (not this repository) | the Linux and Windows jobs | SD0, SD9 |
| docs and records | the guide, the release notes, decisions, status (`AGENTS.md` is the coordinator's) | SD10 |

## The `doctor` rows

Each row prints `ok`, `warn`, `fail` or `n/a` with what it found (versions and counts only). On a machine that is not the row's OS, or in an app whose platforms lack it, the row is `n/a` and runs nothing, as the Apple rows do (`crates/framebind-cli/src/doctor/mod.rs:52`). Outside an app, the rows of the machine's own OS run. A row fails only for what `build` needs; what only `run` needs is a warning, as the SDK spec's device row is, so a build machine with no display or GPU passes `doctor` (the SDK plan's lane K step 3 expects exit 0 on a bare runner). The rows read variables, files and a few system tools; none connects to a display.

**Not checked, read first by the task named:** the ELF and PE constants (SD2), the resource file's layout and the value 0x800 (SD5a, SD5b), the Windows SDK's folder layout, the `KitsRoot10` key, the other registry keys and `vswhere`'s answers (SD8), `ldconfig`'s output and the Vulkan driver folders (SD7). They are written from memory of the formats' and tools' documentation, not from a page read for this plan.

**Linux** (an app with `linux`, on Linux):

| Row | How | Fails or warns when | Fix line | `--fix` |
| --- | --- | --- | --- | --- |
| C library | `rustc -vV`'s `host:` ends in `-linux-gnu` | fail: another C library (musl): "0.1.0 builds Linux apps for glibc" | none | no |
| C linker | `cc` on the absolute `PATH` entries. `cargo install framebind-cli` already needed it, so the row fails only when it was removed or is off `PATH` in this shell | fail: missing | "Install a C compiler: sudo apt install gcc, or sudo dnf install gcc, or sudo pacman -S gcc" (the Fedora and Arch names are not checked) | no |
| Wayland session | `WAYLAND_DISPLAY` set, and its socket in `XDG_RUNTIME_DIR` (or the absolute path it holds) exists | warn (only `run` needs it): no Wayland; with `DISPLAY` alone the sentence says that X11 sessions do not run 0.1.0 apps | "Log in to a Wayland session (GNOME and KDE offer one at the login screen)" | no |
| Compositor | `XDG_CURRENT_DESKTOP` compared with a fixed list (GNOME, KDE, sway, weston, Hyprland); prints the listed name or "other" | never fails: the protocols the host needs cannot be read without a Wayland connection, which the tool does not make; `framebind run linux --check` proves them | none | no |
| Runtime libraries | `ldconfig -p` (absolute path; its folder and output form are not checked on Fedora and Arch) holds `libwayland-client.so.0`, `libxkbcommon.so.0`, `libfontconfig.so.1` and `libvulkan.so.1`, the names the host loads (`wayland-sys` 0.31.11, `xkbcommon-dl` 0.4.2, `crates/framebind-linux/src/fonts/fontconfig/mod.rs:36`, `ash` 0.38.0); the row names each missing one | warn (only `run` needs them; the app exits at start without them) | one install line per missing library, with the Debian names the Linux container installs (`libwayland-client0`, `libxkbcommon0`, `libfontconfig1`, `libvulkan1`: `scripts/desktop/Containerfile:26` to `:27`, Debian 13); other distributions' names are not checked | no |
| Vulkan driver | the count of `*.json` files in `/usr/share/vulkan/icd.d`, `/etc/vulkan/icd.d` and `/usr/local/share/vulkan/icd.d` (file names only, no file read); a file named `lvp_icd*` is Mesa's lavapipe | warn: none ("the app exits with code 3"); warn: lavapipe alone ("the app draws on the CPU") | "Install your GPU's Vulkan driver (Mesa: mesa-vulkan-drivers)" | no |
| Fonts | `fc-list` on the absolute `PATH` entries, its line count | warn: no `fc-list` ("not checked"); warn: 0 fonts (the host exits 2 with `start_error=NoFonts`) | "Install fonts: sudo apt install fonts-noto-core" (`Containerfile:28`) | no |
| Loader variables | any of `LD_LIBRARY_PATH`, `LD_PRELOAD`, `VK_ICD_FILENAMES`, `VK_DRIVER_FILES`, `VK_ADD_DRIVER_FILES`, `VK_LAYER_PATH` and `VK_INSTANCE_LAYERS` set | warn: "libraries, Vulkan drivers or Vulkan layers may load from a place these variables name"; names each variable set, never its value | none | no |
| Session bus | `DBUS_SESSION_BUS_ADDRESS` set | warn: missing ("dark mode, text size and the screen reader need a session bus"). **Added by SD7b only, after L3b and L6**, whose features need the bus | none | no |

**Windows** (an app with `windows`, on Windows):

| Row | How | Fails or warns when | Fix line | `--fix` |
| --- | --- | --- | --- | --- |
| Windows version | `reg query "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion" /v CurrentBuildNumber` (System32's `reg.exe`) | fail: below 17763 (Windows 10 1809, D-DESKTOP-06; that 1809 is build 17763 is not checked against a Microsoft page here) | "0.1.0 apps need Windows 10 version 1809 or newer" | no |
| MSVC target | `rustup target list --installed --toolchain <pin>` holds `<arch>-pc-windows-msvc` | fail | `rustup target add --toolchain 1.100.1 x86_64-pc-windows-msvc` (or `aarch64`) | **yes** (the existing targets kind) |
| C++ build tools | `vswhere.exe -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath` (`VC.Tools.ARM64` on ARM64) prints one folder that exists. `cargo install framebind-cli` already needed `link.exe`, so the row fails only when the tools were removed or `vswhere` does not see them (the arguments and component names are read on GitHub's machine first, SD8) | fail | "Install Visual Studio Build Tools with Desktop development with C++ (https://visualstudio.microsoft.com/downloads/), then open a new terminal" | no |
| Windows SDK | the root from the `KitsRoot10` value under `HKLM\SOFTWARE\Microsoft\Windows Kits\Installed Roots` (the key path is not checked), then a `Lib\<version>` folder of version 10.0.17763 or newer holding `um\x64\kernel32.lib` (`um\arm64\` on ARM64) | fail | the same installer line, with the Windows SDK selected | no |
| Direct3D 11 | `%SystemRoot%\System32\d3d11.dll` exists | warn (only `run` needs it) | none (every Windows 10 has it) | no |
| Vulkan runtime | `%SystemRoot%\System32\vulkan-1.dll` exists; no other folder is looked at (C11) | warn: missing ("the app draws with Direct3D 11; Vulkan comes with a GPU driver") | none | no |
| Vulkan drivers | `reg query HKLM\SOFTWARE\Khronos\Vulkan\Drivers` lists at least one entry (counted, never printed) | warn: none | none | no |
| Loader variables | `VK_ICD_FILENAMES`, `VK_DRIVER_FILES`, `VK_ADD_DRIVER_FILES`, `VK_LAYER_PATH` and `VK_INSTANCE_LAYERS` set | warn: names each variable set, never its value. Recorded fact: on GitHub's Windows machine (2026-12-20, the review's run) the Vulkan loader ignored `VK_DRIVER_FILES` in an elevated process, so a driver there is registered under `HKLM\SOFTWARE\Khronos\Vulkan\Drivers`; this fits the loader's documented rule that elevated processes ignore those variables, which is not checked against Khronos' docs here. The sentence says the variables apply to processes that are not elevated | none | no |
| Long paths | `reg query HKLM\SYSTEM\CurrentControlSet\Control\FileSystem /v LongPathsEnabled` | warn: 0 or missing ("keep the app's folder short"; whether cargo's or the linker's paths pass 260 characters at this layout is not checked) | none: the tool never writes the registry | no |
| Archive tool | `%SystemRoot%\System32\tar.exe` exists | warn (only a release build's archive needs it) | none | no |

No row for WebView: a Framebind app draws its own UI and needs no WebView2, which the guide says once. No row for Git Bash: the tool is Rust.

## Tasks

### Task SD0: The `desktop-test-runs` workflows for the tool (model: prose or several files; size: small) **Now**

**Files:** none in this repository. Two workflows in `desktop-test-runs` (D-TEST-15), pushed by the coordinator: a Linux job on `ubuntu-24.04` and a Windows job on `windows-2025`, each with Rust 1.100.1, that run `cargo test -p framebind-cli` on the copied tree, plus a manual-dispatch job per OS that runs one command a task names (`framebind create`, `build`, `doctor --offline`, a header dump for SD2) on a scratch app and keeps its log. The Linux job's `apt` step installs what the container installs (`scripts/desktop/Containerfile:26` to `:28`); the tool never installs anything.

- [x] **Step 1:** write the workflows; push a copy of the current tree; record each job's first result here. (`desktop-test-runs` `4a8d232`: `tool-linux.yml`, `tool-windows.yml`, on `a0374280`'s tree. First results, 2026-12-20: `ubuntu-24.04` 684 passed, 0 failed; `windows-2025` 613 passed, 47 failed, the tool's first test run on Windows; the visible failures join a Unix-style fake path with Windows' separator in `add::tests` and `apk::tests`. Reported to the SDK's owner in the release ledger.)
- [ ] **Step 2:** a manual run of each command job with `framebind --version`.

**Done when:** both test jobs and both command jobs pass on the copied tree.

### Task SD1: The desktop platforms and their settings file (model: design judgment; size: medium) **After SA2 is committed**

**Files:** `src/project/platforms.rs`, `src/project/desktop.rs` (new), `src/project/mod.rs`, `src/project/tests/desktop.rs` (new), `src/project/tests/platforms.rs`; `src/pins/mod.rs` (`MAX_WINDOW_TITLE_BYTES` 50, `MAX_APP_ID_BYTES` 247), `tests/pins.rs` (their comparison with H3's constants in `crates/framebind-host/src/app_config/`, added once H3 lands); `src/create/` where `--platforms` is checked.

**Behaviour:** C2 and C3. `Platforms::parse` takes the five words and `ALL` holds five (answer 2); `parse_desktop` takes `linux`, `windows` or both; `desktop_list` writes the list. `read_desktop` returns the platforms, the crate, the title and the app id, with every refusal of C2. `locate` finds the nearest folder with any of the three files; `find` (the Android commands) still refuses a folder with no Android manifest, naming the files it found.

- [ ] **Step 1: Tests first.** `the_five_words_parse_in_any_order`, `all_holds_five_platforms`, `a_desktop_list_refuses_android`, `an_unknown_desktop_key_is_refused`, `a_desktop_key_given_twice_is_refused`, `a_backslash_in_desktop_settings_is_refused`, `a_title_with_an_ampersand_is_refused`, `a_fifty_one_byte_title_is_refused`, `an_app_id_with_a_hyphen_is_refused`, `an_app_id_segment_starting_with_a_digit_is_refused`, `a_one_segment_app_id_is_refused`, `no_refusal_prints_the_value`, `locate_finds_a_desktop_only_app`, `find_refuses_a_desktop_only_app`. Run: compile failure (`unresolved import crate::project::desktop`).
- [ ] **Step 2: Implement.** **Step 3:** recorded breaks (the android filter, the unknown-key check, the twice check, the segment rule, the locate rule); the CLI checks; list the files.

**Done when:** every refusal has a test and a break, and an app with only `framebind-desktop.properties` is found.

### Task SD2: The port's reads and copies, and the binary readers (model: design judgment; size: medium) **The readers now; the port part after SA2 is committed; the real headers after SD0**

**Files:** `src/system/{mod,real,fake,tests}.rs`; `src/binary/{mod,elf,pe}.rs` (new), `src/binary/tests/{mod,elf,pe}.rs` (new).

**Behaviour:**
- `System::read_at(path, offset, length)` (length at most `MAX_READ_BYTES`; a short file is an error), `file_size(path)`, `copy_file(from, to)` (the real port copies with `std::fs::copy`; a link at `to` is refused), and an optional deadline on `run_lines` that stops the tool's own child after `MAX_CHECK_RUN_MS` (20,000, the script's `BUILD_DESKTOP_TIMEOUT_S`, `scripts/build-desktop.sh:97`) and reports it.
- `binary::elf`: from the file header (64-bit, little-endian, `e_machine` 62 or 183 against the target) and the program headers, the `PT_DYNAMIC` segment's entries: every `DT_NEEDED` string, and whether a `DT_RPATH` or `DT_RUNPATH` is present. Every offset and count is checked against the file size before a read; a count above `MAX_DYNAMIC_ENTRIES` (4,096) is refused.
- `binary::pe`: the DOS header's `e_lfanew`, the `PE\0\0` signature, the machine (0x8664 or 0xAA64 against the target), the optional header (magic 0x20B), the subsystem (2 for a windows-subsystem release, 3 for a console debug build), the import directory's DLL names (lower-cased), the load configuration's `DependentLoadFlags`, and whether a version resource is present. Bounds as above, with `MAX_IMPORTED_DLLS` (256).
- Neither reader prints a byte it read; a refusal names the file and the field.

- [ ] **Step 1: Tests first** on bytes built in the tests: `a_needed_list_reads_in_order`, `a_runpath_entry_is_found`, `an_rpath_entry_is_found`, `a_truncated_dynamic_segment_is_refused`, `an_offset_past_the_end_is_refused`, `a_wrong_machine_is_refused`, `pe_imports_read_lower_case`, `a_missing_load_config_reads_no_flags`, `the_subsystem_is_read`, `a_pe_offset_past_the_end_is_refused`, `read_at_refuses_past_the_bound`, `copy_refuses_a_link_target` (`#[cfg(unix)]`), `a_run_past_its_deadline_is_stopped`. Then one header each copied as hex from a real binary: the desktop gallery built in the Linux container (`scripts/desktop/run-container.sh`), and an exe built by SD0's Windows command job, each with its source and date in the test's comment. Run: compile failure.
- [ ] **Step 2: Implement.** **Step 3:** recorded breaks (each bound check, the machine check, the `RUNPATH` tag); the CLI checks; list the files.

**Done when:** both readers read the real headers and refuse every malformed case without reading past the file.

### Task SD3: `create` writes the desktop half (model: design judgment; size: medium) **After SD1**

**Files:** `src/create/files.rs` (rows with `Needs::Desktop` and, for the Windows-only files, `Needs::Windows`), `src/create/render.rs` (the `{{#desktop}}`, `{{#linux}}` and `{{#windows}}` blocks), `src/create/icon.rs` (`crates/<app>-desktop/icon.ico`: an ICO holding the PNG sizes 16 to 256, made in code as SA1's icons are), `src/create/templates/`: `crates/app-desktop/Cargo.toml.in`, `crates/app-desktop/framebind-app.toml`, `crates/app-desktop/src/main.rs`, `crates/app-desktop/build.rs`, `framebind-desktop.properties`, `cargo/config.toml`, `Cargo.toml.in`, `README.md`, `gitignore`; `crates/<app>-desktop/icon.svg` (`Needs::Linux`), a placeholder of one colour to replace; `src/create/tests/desktop.rs` (new); `tests/template.rs`.

**Behaviour:** C1 to C4 and answers 2, 3 and 5. The workspace gains `crates/<app>-desktop` and `framebind-desktop = "={{version}}"`. `framebind-desktop.properties` holds `desktop.platforms`, `desktop.crate = {{crate}}-desktop`, `desktop.title = {{label}}` and `desktop.id = {{id}}`, the same values the Android and Apple halves get from `--id` and `--name`. `build.rs`: for a `windows` target with `target_env = "msvc"`, the link argument `/DEPENDENTLOADFLAG:0x800`, and, when `FRAMEBIND_WINDOWS_RESOURCES` names a file inside the app's `target/` folder, that file as a link argument (a plain `cargo build` then has no icon but has the load flag); `cargo:rerun-if-changed=build.rs`, `cargo:rerun-if-env-changed=FRAMEBIND_WINDOWS_RESOURCES` and, when the file is given, `cargo:rerun-if-changed=<that file>`; it reads no other variable and prints nothing but `cargo:` lines. `.cargo/config.toml` sets `-C target-feature=+crt-static` for `cfg(all(windows, target_env = "msvc"))` and nothing else. The README gains the desktop rows: install the C linker before `cargo install framebind-cli`, `framebind build linux`, `framebind run linux`, their Windows twins, where the folder and the archive are, and that X11-only desktops do not run the app. For `linux`, `crates/<app>-desktop/icon.svg` is a placeholder of one colour to replace.

- [ ] **Step 1: Tests first.** `the_desktop_files_follow_the_platforms`, `no_desktop_file_without_linux_or_windows`, `the_main_line_installs_zero_on_free`, `the_manifest_holds_no_security_off_line`, `the_binary_is_named_after_the_app`, `the_toolchain_lists_no_desktop_target`, `the_settings_take_the_id_and_label`, `every_host_writes_the_same_desktop_bytes` (the Linux and Windows fakes against the Mac's, as SA1's test), `the_build_script_reads_one_variable`, `the_build_script_names_its_rerun_lines`, `the_ico_holds_each_size_once`. `tests/template.rs` (ignored): the generated workspace's `cargo build -p hello-desktop` and `cargo doc --no-deps` on the machine it runs on (on the Mac the binary builds and exits with code 5; in the Linux container it is the real host), against the repository's crates through the same `--config 'patch.crates-io...'` lines the test holds for the others. Run: the render tests fail (no desktop files).
- [ ] **Step 2: Implement.** **Step 3:** recorded breaks (each `Needs` row, the subsystem line, the load flag, the static runtime line, a rerun line); the template test on the Mac and in the container; the CLI checks; list the files.

**Done when:** a new app holds its desktop half, and the ignored template test builds it on the Mac and in the Linux container.

### Task SD4: `build linux` (model: design judgment; size: medium) **After SD2 and SD3; no host task**

**Files:** `src/desktop/{mod,linux}.rs`, `src/desktop/tests/{mod,linux}.rs`, `src/arguments/mod.rs` (the `linux` word of `build`), `src/main.rs`, `src/pins/mod.rs` (`LINUX_LIBRARIES`), `tests/pins.rs`, `tests/desktop_build.rs` (new, `#[cfg(unix)]`).

**Behaviour:** `framebind build linux [debug|release] [--allow-screenshots] [--exec <path>]`:

**From SD2's readers (2026-12-20):** the check of step 4 also requires `interpreter` to be `/lib64/ld-linux-x86-64.so.2` on x86_64 or `/lib/ld-linux-aarch64.so.1` on aarch64, and `has_audit` and `has_filter` false; a failure names the field.
1. Refusals before any tool runs, exit 2: not on Linux (C5), no `linux` in the settings, the settings malformed, the host triple not one of `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`. `--abi`, `--sign`, `--profile` and `--` are exit 64. `--allow-screenshots` follows `scripts/build-desktop.sh` (rule 20): accepted for a debug build with the line "Linux has no screen-capture block, so --allow-screenshots changes nothing", refused for a release build (exit 64).
2. The lock (`cargo generate-lockfile` when missing), `cargo fetch --locked`, and the version check with `cargo pkgid --locked --offline framebind-desktop` against the tool's version (the Android check's form, `src/project/version.rs`).
3. `cargo build -p <desktop.crate> --bin <app> --target <triple> [--release] --message-format=json-render-diagnostics`, streamed, in the app's folder, with `RUSTUP_AUTO_INSTALL=0`, `FRAMEBIND_DESKTOP_TITLE` and `FRAMEBIND_DESKTOP_APP_ID` set from the settings (H3 reads them; before H3 nothing does). The binary's path comes from cargo's report, read by the reader SA2 wrote for the Apple archive (`src/apple/archive.rs`, uncommitted, another session's; moved to a shared module, rule 20), so `CARGO_TARGET_DIR` and a configured target folder work.
4. The checks of C11 through `binary::elf`: every NEEDED name on `LINUX_LIBRARIES` (`libc.so.6`, `libm.so.6`, `libgcc_s.so.1`, `ld-linux-x86-64.so.2`, `ld-linux-aarch64.so.1`), `libc.so.6` among them, the machine the target's, no `RPATH` and no `RUNPATH`. A failure is exit 1 naming the entry.
5. `target/desktop/linux/<debug|release>/` cleared (`remove_dir_all`), the binary copied into it, and `share/applications/<desktop.id>.desktop` and `share/icons/hicolor/scalable/apps/<desktop.id>.svg` written beside it, folders with mode 755 and files with 644. The entry is, line for line, what `desktop_entry` in `scripts/build-desktop.sh` writes: `[Desktop Entry]`, `Type=Application`, `Name=<desktop.title>`, `Exec=<path>`, `Icon=<desktop.id>`, `StartupWMClass=<desktop.id>`, `Terminal=false`, and `Categories=` from the new optional key `desktop.categories` (no line without it). `Exec` is the copied binary's absolute path, or `--exec <path>`: absolute, printable ASCII, no `=` and no `%`, else exit 64 for the option and exit 1 for the built path; quoted as `exec_value` does. The archive holds the folder. An archive's `Exec` is right only with `--exec`, so a release build without it prints: "share/ names this build's path; --exec <path> names the installed one". `size: <n> bytes`; `APP: <absolute path>`. On a release build, `tar -czf <app>-<version>-linux-<arch>.tar.gz` of that folder and `ARCHIVE: <path>` (answer 4).
6. On a release build, a warning when the binary holds the text of the developer's home folder (panic locations keep source paths; the check reads the file in `read_at` chunks and prints no path): "the binary holds your home folder's path; the guide shows --remap-path-prefix". A warning, not a failure.

- [x] **Step 1: Tests first.** `linux_builds_on_linux_only`, `a_musl_host_is_refused`, `allow_screenshots_changes_nothing_on_linux`, `a_release_refuses_allow_screenshots`, `the_cargo_line_names_the_desktop_crate`, `the_identity_reaches_cargo_as_variables`, `a_version_mismatch_stops_before_cargo`, `an_unlisted_library_fails_the_build`, `a_runpath_fails_the_build`, `a_missing_libc_fails_the_build`, `the_folder_holds_the_binary_and_share`, `the_entry_matches_the_desktop_script`, `a_path_with_a_space_is_quoted`, `reserved_characters_are_escaped`, `a_path_with_an_equal_sign_or_a_percent_is_refused`, `the_share_folder_holds_the_entry_and_the_icon`, `a_release_writes_the_archive`, `a_home_path_in_the_binary_warns`, `no_line_prints_an_environment_value`; `tests/pins.rs`: `linux_libraries_match_the_desktop_script` (reads `scripts/build-desktop.sh:44`); `tests/desktop_build.rs`: the real binary on stub `cargo`, `rustc`, `tar` and a built ELF file, exits 0, 1, 2 and 64. Run: compile failure.
- [x] **Step 2: Implement.** **Step 3:** recorded breaks (each check of step 4, the OS refusal, the clearing of the folder); in the Linux container: `framebind create` of a scratch app with the repository's crates patched in, `framebind build linux` and `build linux release`, each output's size recorded here; the CLI checks; delete the scratch app; list the files.

**Done when:** `build linux` makes a checked binary and archive in the container, debug and release, and every refusal has a test.

### Task SD5a: The Windows resource file (model: design judgment; size: medium) **Now (pure, new files)**

**Files:** `src/desktop/mod.rs` (new, the module's root), `src/desktop/resources.rs` (new), `src/desktop/tests/resources.rs` (new).

**Behaviour:** `resources::write(icon, version, manifest) -> Vec<u8>`: a 32-bit resource file, as the format is documented: an empty first entry, then one header and its data per resource, each aligned to four bytes; a `RT_GROUP_ICON` and its `RT_ICON` entries from the ICO's images; a `RT_VERSION` block from the workspace version; `RT_MANIFEST` id 1 with the manifest's text (per-monitor v2 DPI, `longPathAware`, the Windows 10 `supportedOS` entry, `asInvoker`). A malformed ICO is refused naming the file. No `rc.exe`.

- [x] **Step 1: Tests first.** `the_resource_file_starts_with_an_empty_entry`, `each_resource_is_aligned_to_four_bytes`, `the_icon_group_names_each_image`, `the_manifest_declares_per_monitor_v2`, `the_manifest_runs_as_invoker`, `the_version_block_holds_the_workspace_version`, `a_truncated_ico_is_refused`. Run: compile failure.
- [x] **Step 2: Implement.** **Step 3:** recorded breaks (the alignment, the empty entry, the manifest id); the CLI checks; list the files. Whether `link.exe` accepts the file is SD5b's step 3.

**Done when:** the writer's output matches the documented layout in every test.

### Task SD5b: `build windows` (model: design judgment; size: large) **After SD2, SD3, SD5a and SD8 (its lookups); real runs through SD0's Windows jobs**

**Files:** `src/desktop/windows.rs` (new), `src/desktop/tests/windows.rs` (new), `src/arguments/mod.rs`, `src/main.rs`, `src/pins/mod.rs` (`WINDOWS_SYSTEM_DLLS`), `tests/desktop_build.rs`, `tests/fixtures/planted-dll/` (new: `Cargo.toml.in`, `src/lib.rs`; a library whose load writes a marker file beside itself, built only by the Windows job, never by this workspace).

**Behaviour:** `framebind build windows [debug|release]`:

**From SD2's readers (2026-12-20):** the check of step 5 also holds every `delay_imports` name to `WINDOWS_SYSTEM_DLLS`, as the imports are; the C runtime sentence covers a delay-imported runtime DLL too. A library loaded at run time (`LoadLibrary`) is out of reach of any static check, and Rust's standard library registers a TLS callback in every Windows exe; the readers read neither.
1. Refusals before any tool runs, exit 2: not on Windows (C5), no `windows` in the settings, a host processor other than `x86_64` and `aarch64`, the MSVC target missing for the pin (the line names `framebind doctor --fix`), no C++ build tools or Windows SDK (through SD8's lookups in `src/tools/windows.rs`). `--allow-screenshots` is exit 64 with "--allow-screenshots on Windows needs a host feature this version lacks" until task W3 names its cargo feature; then it is accepted for a debug build only and refused for a release build, as on Android. The tool runs `cargo.exe` directly, so no argument reaches a batch file.
2. The lock, fetch and version check as SD4.
3. `resources::write` (SD5a) into `target/desktop/windows/resources.res`, from `crates/<app>-desktop/icon.ico`.
4. `cargo build -p <desktop.crate> --bin <app> --target <arch>-pc-windows-msvc [--release] --message-format=json-render-diagnostics`, streamed, with `FRAMEBIND_WINDOWS_RESOURCES`, `FRAMEBIND_DESKTOP_TITLE` and `FRAMEBIND_DESKTOP_APP_ID` set; the exe's path from cargo's report, as SD4 reads it.
5. The checks of C11 through `binary::pe`: the machine, the subsystem (2 for release, 3 for debug), every import on `WINDOWS_SYSTEM_DLLS`, `DependentLoadFlags` holding 0x800, and a version resource present. A `vcruntime*.dll`, `msvcp*.dll` or `ucrtbase.dll` import fails with "the exe imports the C runtime, so +crt-static is off: RUSTFLAGS or CARGO_ENCODED_RUSTFLAGS in the environment replaces the rustflags of .cargo/config.toml". Any failure is exit 1 naming the field or the DLL.
6. `target/desktop/windows/<debug|release>/` cleared and `<app>.exe` copied into it alone (no `.pdb`, no `.dll`); `size: <n> bytes`; `APP: <path>`; on a release build, `tar.exe -a -c -f <app>-<version>-windows-<arch>.zip` of the folder and `ARCHIVE: <path>` (answer 4).

`WINDOWS_SYSTEM_DLLS` is read from a real build: step 3 lists the imports of the template app's release exe and records the list in the test's comment. The list grows with the host tasks that add imports (W1a's Direct3D 11, W3, W5, W6); each of them reruns step 3, so the list is final only after the last of them lands ("Order").

- [ ] **Step 1: Tests first.** `windows_builds_on_windows_only`, `a_missing_msvc_target_names_doctor_fix`, `allow_screenshots_waits_for_the_host_feature`, `a_vcruntime_import_names_rustflags`, `an_unlisted_import_fails_the_build`, `a_missing_load_flag_fails_the_build`, `a_console_release_build_fails`, `a_missing_version_resource_fails`, `the_folder_holds_the_exe_alone`, `a_release_writes_the_zip`, `windows_paths_test_on_every_host`. Run: compile failure.
- [ ] **Step 2: Implement.**
- [ ] **Step 3: Through SD0's Windows command job:** `framebind create`, `framebind build windows` and `build windows release` of the template app; record the imports, whether `link.exe` took the `.res`, whether `link.exe` embeds a manifest of its own beside the resource's (two `RT_MANIFEST` entries fail the link), whether `DependentLoadFlags` reads 0x800, whether `strip = true` leaves a `.pdb` in cargo's folder, and whether `tar.exe -a` wrote a zip. Then the **planted-DLL run**: build `tests/fixtures/planted-dll`, copy it beside the release exe under the name of an import on the list that is not one of Windows' known DLLs (the job lists them first), start the exe, and check that no marker file was written; static imports load before `main`, so this runs before W1b part 2. Recorded break: the same run with the load flag left out of `build.rs` writes the marker. Fold the findings into the table and the tests; if `link.exe` refuses the `.res`, stop and return answer 3 to the maintainer.
- [ ] **Step 4:** recorded breaks (each check of step 5, the subsystem rule); the CLI checks; list the files.

**Done when:** `build windows` on GitHub's Windows machine makes an exe that passes every check, debug and release, and the planted DLL does not load. Before W1b part 2 the exe exits at once (its host opens no window), so this task proves the build, not the window.

### Task SD6: `run linux` and `run windows` (model: prose or several files; size: medium) **After SA3 (`run`'s platform word), SD4 and SD5b; the Windows part waits for W1b part 2**

**Files:** `src/run/` (a desktop part beside Android's and SA3's Apple part), `src/arguments/mod.rs`, the run tests as SA3 leaves them, `tests/desktop_build.rs`.

**Behaviour:** `framebind run linux|windows [debug|release] [--check]`: `build` for the machine (SD4 or SD5b), then the copied binary started by its absolute path with the app's folder as its working folder and the developer's environment (C9). Ctrl-C reaches both on Linux (one process group). On Windows a windows-subsystem release exe is not attached to the console, so Ctrl-C ends the tool and leaves the window open, which the user closes. The app's exit code becomes a fixed sentence and the tool's exit 1: 2 "the app refused to start; its line above says why", 3 "no Vulkan device or Direct3D device draws here; framebind doctor checks the driver", 4 "no Wayland display; X11 sessions do not run 0.1.0 apps", 101 "the app panicked"; 0 is exit 0. `--check` passes `--check` to the binary, reads its lines with the SD2 deadline, and passes on `presented=<n>` with n of 1 or more followed by `rest_frames=0 rest_cpu_ticks=0` and a clean exit, the verdict of `scripts/build-desktop.sh`'s `read_check_verdict` (`:133`); only those two lines are read, and only their numbers. The tool clears and sets no variable (C9).

**What `run windows` reads depends on W1b part 2's log sink** (see "What exists"):
- **Standard error, alone or beside `OutputDebugStringW`:** `run windows` streams the lines, and `--check` reads its two lines from standard error, as on Linux. Whether a windows-subsystem release exe gets the standard-error handle the tool passes it is not checked; step 3 reads it.
- **`OutputDebugStringW` alone:** the tool cannot follow it (only a debugger reads it, and attaching one needs `unsafe` Win32 calls the crate forbids), so `run windows` shows no line and says so once, and `--check` needs its verdict from another channel: W1b part 2 then gives the check run a distinct exit code for a pass and a failure, which `--check` reads instead.
- This plan asks W1b part 2 for the first case: each line to standard error when the process has a valid handle, and to `OutputDebugStringW` always (a line for the coordinator).

- [ ] **Step 1: Tests first.** `run_starts_the_copied_binary`, `the_environment_reaches_the_app_unchanged`, `no_line_prints_the_lab_variable`, `exit_3_names_the_driver`, `exit_4_names_wayland`, `check_passes_on_presented_then_rest`, `check_fails_on_a_frame_at_rest`, `check_fails_past_its_deadline`, `a_malformed_check_line_fails`, `windows_run_uses_the_exe`, and, after W1b part 2 has chosen, the Windows check's test of that case. Run: compile failure.
- [ ] **Step 2: Implement.** **Step 3:** in the Linux container, `framebind run linux --check` of a scratch app under headless weston (exit 0); the same through SD0's Linux job; through SD0's Windows job, once W1b part 2 has landed, `framebind run windows --check` on WARP and whether the release exe's lines reach the terminal; recorded breaks (the rest check, the deadline, the exit-code table); the CLI checks; list the files.

**Done when:** `run linux --check` passes in the container and on GitHub's Linux machine, and `run windows --check` passes on GitHub's Windows machine. The Linux part can be done first; the task is open until W1b part 2 lands.

### Task SD7: `doctor`'s Linux rows (model: prose or several files; size: medium) **After SD1** (SD7b, the session-bus row: after L3b and L6)

**Files:** `src/doctor/linux.rs` (new), `src/doctor/tests/linux.rs` (new), `src/doctor/mod.rs` (the rows after the Apple rows), `tests/stub.rs` (its Linux section).

**Behaviour:** the Linux table above, through the port (variables, `exists`, `list_dir`, `run` of `ldconfig`, the `cc` lookup, `fc-list`).

- [ ] **Step 1: Tests first.** One test per fail and warn row asserting its fix line; `every_linux_row_is_na_off_linux`, `every_linux_row_is_na_without_linux`, `an_x11_session_names_x11`, `lavapipe_alone_warns`, `no_icd_warns`, `a_missing_library_is_named`, `the_compositor_value_is_never_printed` (a value outside the list reads "other"), `each_loader_variable_prints_its_name_only` (the seven names), `fix_offers_nothing_for_linux_rows`. Run: compile failure.
- [ ] **Step 2: Implement.** **Step 3:** `framebind doctor --offline` in the Linux container and through SD0's Linux job; recorded breaks; the CLI checks; list the files.

**Done when:** every row has its tests, and the container run shows every Linux row.

**SD7b (small):** the session-bus row, after L3b (the settings portal) and L6 (accessibility) land; before them no Framebind feature uses the bus, and a row for it would warn about nothing.

### Task SD8: `doctor`'s Windows rows, the Windows lookups and `--fix`'s MSVC target (model: prose or several files; size: medium) **After SD1; the answers read through SD0's Windows job; the renderer sentences true after W1a and W5**

**Files:** `src/tools/windows.rs` (new: `reg.exe` queries, `vswhere.exe`, the Windows SDK root from `KitsRoot10` and its `x64` or `arm64` folder), `src/tools/tests/windows.rs` (new), `src/doctor/windows.rs` (new), `src/doctor/tests/windows.rs` (new), `src/doctor/mod.rs`, `src/doctor/fix.rs`, `src/doctor/tests/fix.rs`.

**Behaviour:** the Windows table above. The lookups live in `src/tools/windows.rs`, so `build windows` (SD5b) uses the same code (rule 20). `--fix` gains the MSVC triple in the existing `Install::Targets` kind (`crates/framebind-cli/src/doctor/fix.rs:50`) for the pin only, as SA4 added the Apple targets; nothing else (C10).

- [ ] **Step 1: Tests first.** One test per fail and warn row with its fix line; `every_windows_row_is_na_off_windows`, `a_build_below_17763_fails`, `the_sdk_root_comes_from_kitsroot10`, `arm64_reads_the_arm64_lib_folder`, `vulkan_is_looked_for_in_system32_only`, `driver_entries_are_counted_not_printed`, `each_vk_variable_prints_its_name_only`, `fix_adds_the_msvc_target_only`, `fix_never_offers_build_tools`, `fix_never_writes_the_registry`, `the_vswhere_line_uses_the_arm64_component`. Run: compile failure.
- [ ] **Step 2: Implement.** **Step 3:** `framebind doctor --offline` through SD0's Windows job (the `vswhere` arguments, the `KitsRoot10` key and the registry answers are read there first, and the fakes are corrected to them); recorded breaks; the CLI checks; list the files.

**Done when:** the rows run on GitHub's Windows machine with every answer read there.

### Task SD9: The final desktop jobs in `desktop-test-runs` (model: prose or several files; size: small) **After SD4, SD5b, SD6, SD7 and SD8, and lane D's metadata for the three desktop crates**

**Files:** none in this repository; SD0's workflows grow.

**Jobs** (the ARM64 runners `ubuntu-24.04-arm` and `windows-11-arm` are named by the review; their availability is not checked here, and a job whose runner is not offered is recorded as not run):
1. **ubuntu-24.04 and ubuntu-24.04-arm:** `cargo test -p framebind-cli`; the `apt` step of SD0; `cargo install --path crates/framebind-cli --locked`; `framebind create` of a scratch app with the repository's crates through `.cargo/config.toml` source replacement, as the SDK plan's task S6b does; `framebind doctor --offline`; `framebind build linux` and `build linux release` (the size and the archive's listing to the log, C7); `framebind run linux --check` under `weston --backend=headless`; after H3, the run's log shows the app id and title from the settings (read through weston's own debug output; whether weston prints them is not checked).
2. **windows-2025 and windows-11-arm:** `cargo test -p framebind-cli` (the fake tests; the stub tests are Unix only, the SDK plan's P7); the same install, `create`, `doctor --offline`, `build windows` and `build windows release`; SD5b's planted-DLL run; after W1b part 2, `framebind run windows --check` on WARP; after H3 and W1b part 2, the window's title read with a PowerShell `Get-Process` `MainWindowTitle` step of the workflow.
3. Every job repeats the build with the app in a folder whose path holds a space.

**Done when:** every job passes on a pushed copy of a commit that holds SD1 to SD8, and the logs hold the sizes. The Windows `run` and title steps wait for W1b part 2 and H3.

### Task SD10: Docs and records (model: prose or several files; size: medium) **After SD1 to SD9**

**Files:** `docs/guides/building-an-app.md` (a desktop section from what `create` writes: install the C linker or the C++ build tools before `cargo install framebind-cli`; the files; `build` and `run`; the doctor rows; the title and app id; X11 not supported; no WebView; `--remap-path-prefix` for the home-path warning; no cross-building); `README.md`'s install section (the linker first, on each OS); the release notes' desktop lines (C8's sentences, "Windows renderers tested on GitHub's software drivers only" from D-OSS-21, the release sizes); `docs/status.md`; `docs/architecture.md` §14 rows for `MAX_DYNAMIC_ENTRIES`, `MAX_IMPORTED_DLLS`, `MAX_CHECK_RUN_MS`, `MAX_WINDOW_TITLE_BYTES` and `MAX_APP_ID_BYTES` (rule 36). `AGENTS.md` and `docs/decisions.md` are the coordinator's: SD10 hands them lines. Each file is edited by other sessions: re-read first.

- [ ] **Step 1:** each sentence checked against the code (guideline 62). **Step 2:** "Verify a change" for the crate, and `scripts/check-doc-facts.sh`.

**Done when:** every doc that describes the SDK names the desktop routes as built.

## Order and dependencies

The edges, each one line (the table below says the same):

```
SD0 ─► the GitHub steps of SD2, SD5b, SD6, SD7, SD8, and SD9
SA2 committed ─► SD1;  SA2 committed ─► SD2's port part
SD1 ─► SD3;  SD1 ─► SD7;  SD1 ─► SD8
SD2 ─► SD4;  SD2 ─► SD5b
SD3 ─► SD4;  SD3 ─► SD5b
SD5a ─► SD5b;  SD8 ─► SD5b
SA3 ─► SD6;  SD4 ─► SD6;  SD5b ─► SD6
SD4, SD5b, SD6, SD7, SD8, lane D ─► SD9 ─► SD10
L3b, L6 ─► SD7b
H3 ─► SD9's title and app id steps
W1b part 2 ─► SD6's Windows part, SD9's Windows run and title steps
W1a, W3, W5, W6 ─► SD5b's final import table; W3 ─► SD5b's --allow-screenshots
```

| SDK task | Waits for (SDK and other lanes) | Waits for (host tasks, D-OSS-21's 15 and H3) | Can finish before that host task? |
| --- | --- | --- | --- |
| SD0 | nothing | none | yes |
| SD1 | SA2 committed | none (the comparison with H3's constants is added when H3 lands) | yes |
| SD2 | the readers: nothing; the port: SA2 committed; the real headers: SD0 | none | yes |
| SD3 | SD1 | none | yes |
| SD4 | SD2, SD3 | none: L1a, L1b, L1c and L2 are committed; L3a to L4c and L6 change what the binary does, not how it is built | yes |
| SD5a | nothing | none | yes |
| SD5b | SD2, SD3, SD5a, SD8 | W1a, W3, W5 and W6 each add imports, so `WINDOWS_SYSTEM_DLLS` is rechecked after each; W3 for `--allow-screenshots` | the build, yes; its import table is final only after the last of those four |
| SD6 | SA3, SD4, SD5b | Linux: none. Windows: **W1b part 2** (the window, the loop, the check run, the log sink) | Linux, yes; **Windows, no** |
| SD7 | SD1 | SD7b: L3b and L6 | SD7 yes; SD7b no |
| SD8 | SD1, SD0 | the Direct3D 11 row's sentence is true after W1a, the Vulkan rows' after W5 | the rows, yes; their sentences are checked again after W1a and W5 |
| SD9 | SD4, SD5b, SD6, SD7, SD8; lane D's metadata for the three desktop crates (answer 1) | W1b part 2 (the Windows run and title steps); H3 (the title and app id steps) | the build jobs, yes; the Windows run and the identity steps, no |
| SD10 | SD1 to SD9 | as above | no |
| Release task X on the desktops | lane D (the three crates published in the scratch registry), SD4, SD5b, SD6 | all 16 host tasks | no |

**The longest chain to 0.1.0** runs through the Windows host: W1b part 2 (its order was changed by the coordinator to the first window on Vulkan, before Direct3D 11: the host plan's W1b part 1 note), then SD6's Windows part, then SD9's Windows steps. H3's Windows half lands with or after W1b part 2. Every SDK task but SD6's Windows part, SD7b and SD9's Windows and identity steps can be done before the host tasks end.

## Records: findings in the existing SDK plan and code

Confirmed by the review on 2026-12-20; none is edited by this plan.
- The SDK plan says Rust 1.100.0 (`docs/plans/2026-12-11-framebind-sdk.md:11`, `:47`) and its spec too (`docs/specs/2026-12-11-framebind-sdk.md:154` to `:155`); the pin is 1.100.1 (`crates/framebind-cli/src/pins/mod.rs:7`).
- The SDK plan's Global Constraints tell agents to run `df -h` before each build step (`docs/plans/2026-12-11-framebind-sdk.md:58`); this plan does not.
- The working tree's `crates/framebind-cli/src/pins/mod.rs` and `src/create/templates/rust-toolchain.toml` list four Apple targets with `x86_64-apple-ios` (uncommitted, another session's); HEAD lists three, as the Apple plan's SA2 fix round 1 note records.
- `scripts/build-desktop.sh`'s library check (`:230` to `:253`) does not refuse `RPATH` or `RUNPATH`; SD4 does, and the script could take the same line.
- `crates/framebind-cli/src/arguments/mod.rs:33` (another session's uncommitted edit) says `--platforms` defaults to "all three"; SD1 changes it to five.

## Lines for files this plan does not edit

**`docs/decisions.md`** (the coordinator's), a new entry:

> ### D-OSS-22: The SDK's desktop parts: three crates published, five platforms by default, a self-contained Windows exe, folder and archive, a title and app id
>
> - **Date:** 2026-12-20 (the maintainer, answering the five questions of [`plans/2026-12-20-framebind-sdk-desktop.md`](plans/2026-12-20-framebind-sdk-desktop.md): "Publish all three", "All five", "Safe, self-contained", "Folder plus archive", "A proper name and app id").
> - **Decision:** (1) `framebind-desktop`, `framebind-linux` and `framebind-windows` join D-OSS-18's published set, after `framebind-host`; `framebind-gallery-desktop` stays unpublished. (2) `framebind create` writes all five platforms by default. (3) A Windows app is built with the static C runtime, `/DEPENDENTLOADFLAG:0x800` and a resource file the tool writes itself (icon, version, a manifest with per-monitor v2 DPI, `longPathAware`, `supportedOS` and `asInvoker`), with no new crate and no `rc.exe`. (4) A release build writes a folder holding the binary alone and a `.tar.gz` or `.zip` of it made with the system's `tar`. (5) `framebind-desktop.properties` carries `desktop.title` and `desktop.id`; the Linux host sets the Wayland title and app id from them and the Windows host the window title (host task H3).
> - **Why:** An app made by `create` must build from the registries (1); one project builds on every machine (2); the exe starts on a clean Windows and loads no DLL planted beside it (3); a developer hands one file to a tester (4); a desktop app shows its own name (5).
> - **Rejected:** No desktop crates on crates.io (git dependencies in every app); the three phone platforms by default; Rust's default dynamic C runtime and no resource; `rc.exe` or a resource crate; a folder alone; Flatpak and MSIX in 0.1.0; the executable's name as title and app id.
> - **Cost:** Three more crates published and kept at one version. Every new app carries all five halves. A `.res` writer and a PE reader in the tool; the load flag and `link.exe`'s acceptance of the `.res` are proved on GitHub's Windows machine only. A 16th host task on 0.1.0's path (H3). The title is ASCII in 0.1.0.
> - **Status:** Decided; amends D-OSS-18 (the published set) and D-OSS-21 (16 host tasks). Planned in the SDK desktop plan and the host plan's H3.

**`docs/decisions.md`, D-OSS-21's Cost line:** "0.1.0 waits for 15 host tasks (7 on Linux, 8 on Windows)" becomes "0.1.0 waits for 16 host tasks (7 on Linux, 8 on Windows, and H3 on both, added by D-OSS-22)", and its SDK line, which says the plan does not exist, points at `plans/2026-12-20-framebind-sdk-desktop.md`.

**`docs/decisions.md`, D-OSS-18's published set:** add `framebind-desktop`, `framebind-linux` and `framebind-windows` (D-OSS-22).

**`docs/plans/2026-12-11-first-public-release.md`:** lane S's row adds "the desktop parts by [`2026-12-20-framebind-sdk-desktop.md`](2026-12-20-framebind-sdk-desktop.md) (SD0 to SD10)"; lane D's row adds the publish metadata of `framebind-desktop`, `framebind-linux` and `framebind-windows`; task X adds `framebind create`, `build linux`, `build windows`, `run linux --check` and `run windows --check` against the scratch sources on GitHub's Linux and Windows machines.

**`docs/plans/2026-12-11-windows-linux-hosts.md`, "Edits for the coordinator" item 2:** "if they are published" becomes "they are published (D-OSS-22)". **W1b's task:** part 2 writes each log line to standard error when the process has a valid handle, and to `OutputDebugStringW` always, so `framebind run windows` and `--check` can read it (SDK task SD6).

**`AGENTS.md`** (the coordinator's): the map row of `crates/framebind-windows` says "`run`, as the Linux host's, which starts nothing: no window opens"; the Linux host's `run` opens the Wayland window, so "as the Linux host's" is stale. After SD10: the map row of `crates/framebind-cli` names the desktop routes, and Commands gains the desktop template test.

## Execution notes

- **SD0 (2026-12-20, claude4).** Two new workflow files, so the existing runs do not change. The command job's input is a fixed choice, compared only in `if:` expressions and never placed in a `run:` body. `build-release` and `header-dump` were added; `doctor --offline` runs inside the scratch app; the command jobs only read the main jobs' cache. `build` and `build-release` exit 64 until SD4 and SD5b; `create` uses `--offline`, and the source replacement is left for SD4, SD5b and SD9. Step 2, a manual run of each command job, needs a dispatch from a signed-in GitHub account; it has not run. The Windows test job found 47 failing tests of the tool (step 1).
- **SD2, the readers (2026-12-20, claude4; built, reviewed and fixed; laid, uncommitted).** `crates/framebind-cli/src/binary/{mod,elf,pe}.rs` with `tests/{mod,elf,pe}.rs` (88 tests), pure, read through `ByteSource` in ranges of at most `MAX_PIECE_BYTES` (64 KiB). Added beyond the block, most from its review: `PT_INTERP` (`MAX_INTERPRETER_BYTES` 4,096), `has_audit` and `has_filter`, `delay_imports`, the `PT_LOAD` order and page check (4 KiB on x86_64, 64 KiB on aarch64), the PE alignment checks (`MIN_SECTION_ALIGNMENT_BYTES`, `RAW_DATA_ALIGNMENT_BYTES`, `MAX_FILE_ALIGNMENT_BYTES`), and the caps of `docs/architecture.md` §14. A static ELF reads as an empty list. Checked against `llvm-readelf` and `llvm-readobj` on rustup's glibc `libstd-*.so` and `std-*.dll` for both processors, NDK simpleperf and pip's four launchers; the Android gallery `.so` (16 KiB pages) is refused by the 64 KiB page rule, as it is no Linux binary. Not checked: an ELF built from our own code, an exe with the load flag set, the `DT_AUDIT` and `DT_DEPAUDIT` values and the alignment rules (from memory), and the fixture's resource root; the two real-header hex tests wait for SD0's `header-dump` job. 45 recorded breaks, each failing its named test (the list is in the readers' report of 2026-12-20, the coordinator's ledger). The port's reads and copies (the rest of SD2) wait for SA2.
- **SD1, SD3 and SD7 (2026-12-26, claude2; built, reviewed and fixed).** The five platform words, `framebind-desktop.properties` (`src/project/desktop.rs`), the desktop half of the template and `doctor`'s eight Linux rows (`src/doctor/linux.rs`). `tests/template.rs` has a test that builds the app `create` writes with no `--platforms` and starts its check run through `cargo run`, and one that compiles the Windows build script alone and runs it with cargo's variables. Where this differs from the tasks above:
  - **No text of the tool or the template names `framebind build linux` or `framebind run linux`** (nor the Windows twins), since neither exists: the README and `create`'s last line name `cargo run`, and `find`'s refusal names no command for the desktop half. SD4, SD5b and SD6 change these lines: the constants of `src/create/next_steps.rs`, `no_android_half` in `src/project/mod.rs`, the template's `README.md`. The same tasks add where the folder and the archive are.
  - **`build.rs`, `icon.ico` and `.cargo/config.toml` are written for `windows` only, `icon.svg` for `linux` only.** The build script reads cargo's own `CARGO_CFG_TARGET_OS`, `CARGO_CFG_TARGET_ENV` and `CARGO_MANIFEST_DIR` beside the tool's one variable. It refuses a relative path, a control character and a file outside the app's `target` folder, links followed, so SD5b writes the `.res` there whatever `CARGO_TARGET_DIR` says.
  - **The pictures of `icon.ico` are RGBA** (sizes 16, 24, 32, 48, 64, 128, 256), not the RGB of the Apple icons. That Windows wants 32 bits a pixel is from memory.
  - **`create` refuses an `--id` over 247 bytes** on every platform list, since the id is the app id too.
  - **`doctor` has one more row, "desktop settings"**, for an app with the file, as "Apple settings" has. The C library row also fails for a processor other than x86_64 and aarch64, and has a fix line. The libraries row prints one `apt` line with every missing package, and counts 64-bit libraries only.
  - **`desktop.categories`** (SD4) is not a key yet and is refused as unknown.
  - **SD7b is open:** L3b has landed, L6 has not.
  - **Not checked:** anything on Windows (the load flag, the static runtime, the icon), and `ldconfig`'s folder and output on Fedora and Arch.
- **SD1, SD3 and SD7, fix round 1 (2026-12-26, claude2; after the review).** `create` refuses the folder names `build`, `deps`, `examples` and `incremental` on every platform list, since cargo refuses a program of these names. Its last lines fit the machine (`src/create/next_steps.rs` holds every one), and `framebind add` knows an app with a desktop half only. The Vulkan row warns when `/dev/dri` has no render node, and looks in NixOS's folder too. A build with Rust's GNU toolchain for Windows prints a cargo warning; SD8's row checks the machine for the same.
- **SD8 (2026-12-26, claude2; built, reviewed and fixed; step 3's run on GitHub's Windows machine has not happened).** `src/tools/windows.rs` (the lookups SD5b takes), `src/doctor/windows.rs` (ten rows) and the MSVC target in `--fix`. The tests of `src/tools` moved from `tests.rs` to `tests/mod.rs`. Where this differs from the task:
  - **Read in Microsoft's documentation:** `reg query`'s arguments, its two views and its exit codes 0 and 1; build 17763 is version 1809; `LongPathsEnabled`; `vswhere.exe`'s fixed folder and its command line; the two component ids; `tar`'s zip writing with `-a`. Khronos' loader document confirms the drivers' key, its number 0, and that an elevated process ignores the three driver variables.
  - **Believed only:** the line `reg.exe` prints for a value, that `CurrentBuildNumber` is a `REG_SZ`, that `vswhere.exe` prints nothing and exits 0 when no installation fits, the names of the SDK's folders and libraries, the linker's folder in Visual Studio, and `tar.exe`'s place in `System32`. The fakes hold these forms and are corrected in step 3.
  - **The SDK is looked up as the crate `find-msvc-tools` does, with which rustc links** (0.1.18, `src/find_tools.rs` lines 1099 to 1161): the system's libraries under `InstallationFolder` of `Microsoft SDKs\Windows\v10.0`, or the folder a developer prompt names, and the C runtime under `KitsRoot10`, both in the 32-bit view. `windows_sdk` returns the newest version with both for the processor. rustc chooses its version without a look at the processor, so the row warns when that choice lacks libraries (`WindowsSdk::links`). SD5b can set `WindowsSdkDir` and `WindowsSDKVersion` for the system's libraries; for the C runtime there is no such setting.
  - **C++ build tools of a preview, and older toolsets, are found too,** as rustc takes them; the row names the kind.
  - **A registry that `reg.exe` may not read is not an empty one:** `Registry::open` reads the build number first, which every Windows has. Without it the four registry rows warn.
  - **`vswhere.exe` gets `-utf8` too,** so a folder with other letters than the console's is found.
  - **The fix line for the C++ build tools on ARM64 names their component as well:** Microsoft's workload holds the tools for x64 only.
  - **The renderer sentences say what holds now:** apps draw with Vulkan only. The constants `DIRECT3D_FOUND`, `DIRECT3D_MISSING`, `VULKAN_MISSING` and `DRIVERS_MISSING` in `src/doctor/windows.rs` change with W1a, and `doctor_names_the_windows_renderers` in `tests/pins.rs` fails until they do.
  - **The drivers row reads three keys, not one:** Khronos' key, and `VulkanDriverName` of each device in the classes of the display adapters and the software components, where the loader's document says today's GPU drivers are. It warns only when none has an entry. `VulkanDriverNameWow` is not counted: it names 32-bit drivers, and an app is a 64-bit program. That `reg query <class> /s /v` answers as the fakes do is believed only.
  - **"Vulkan variables"** is the name of the Windows row of loader variables, apart from the Linux one.
  - **A pinned toolchain that is not installed gets no MSVC target in the same `--fix`:** the processor comes from `rustc`. The checks run again after the install and print the row; a toolchain whose host is MSVC has the target already.
- **The release profile of a new app (2026-12-26, claude2; built, reviewed and fixed).** C6's "one profile for every platform" now has the crates built for size: four in every app, four more in an Android app. `template_sizes_the_crates_the_workspace_does` holds the template and the workspace the same, and `the_release_profile_names_only_the_apps_crates` (ignored by default) has cargo plan the release build of each single platform and of all five with no warning. The app's own crates and the Apple, Linux and Windows hosts are left at 3: not measured. `framebind add` writes no such line for a plugin.
- **SD2, the port part, and SD5a (2026-12-26, claude2; built, reviewed and fixed).** SD2's boxes stay open for the two real-header tests alone, which wait for SD0's `header-dump` job. Where the code differs from the text above:
  - **`copy_file`** refuses anything at `to`, not a link alone: it makes a new file (`create_new`), so no link put there a moment before is followed. `std::fs::copy` follows one. It copies the read, write and execute bits and no set-user bit. The new reads and the copy refuse a link as the source too, and a file that changes while it is copied.
  - **The deadline** is a method of its own, `run_lines_within(invocation, limit_ms, each)`, not an option of `run_lines`: it reads standard output and standard error, since the hosts write `presented=` to standard error and `build-desktop.sh` reads both. Past the limit it answers `TimedOut`. A run ends with its own process, also when a process it started holds an output open. It does not limit the number of lines, so SD6 must not keep them all.
  - **`binary::BinaryFile`** reads a built binary through the port. Check the copied binary in the output folder, not cargo's, so the checked bytes are the shipped ones (SD4 step 4 after step 5, SD5b step 5 after step 6).
  - **`resources::write`** takes the icon, the title, the exe's name and the version, and makes the manifest itself. The title is `FileDescription` and `ProductName`; there is no `CompanyName`, as no setting holds one. The manifest starts with an `assemblyIdentity`, which Microsoft's page requires.
  - **Read by LLVM:** `rust-lld -flavor link` made an x86_64 and an arm64 DLL from the file, `llvm-readobj` lists its six resources, and `binary::pe` finds the version in the x86_64 one. `link.exe` and Windows have not read it (SD5b step 3).
  - **The tool's tests on Windows** (SD0's 47 failures, 125 a day later) were repaired by `aac543eb0`. Checked again with a standard library that has Windows' path rules: 930 of 934 unit tests pass, and the other four are built on Unix only. No run on a real Windows machine since that commit is on record.
- **SD4 and the Linux part of SD6 (2026-12-26, claude2; built, reviewed and fixed).** `src/desktop/{route,linux,entry,machine_paths,launch}.rs`. SD6's boxes stay open for Windows. `the_linux_build_ships_and_runs` in `tests/template.rs` proves both on a Linux machine: the app of `framebind create`, built debug and release, its check run through the tool, and the program out of the unpacked archive, under headless weston. Sizes for x86_64: debug program 32,909,376 bytes, release 6,518,832, archive 2,906,912. Where this differs from the tasks:
  - **The start is in `src/desktop/launch.rs`,** not in `src/run`, which is Android's, as Apple's is in `src/apple/launch`.
  - **`cargo build` runs with `--locked` and without `--bin`:** the program's name is known from cargo's report only, and a crate with two programs is refused. The report's readers moved from `src/apple` to `src/cargo_report`. They read no path with a backslash, so SD5b has to teach them Windows' (`\\` in JSON).
  - **`cargo fetch` names the target,** so the crates of the four other platforms are not downloaded for a Linux build.
  - **Compiler flags in the shell (`RUSTFLAGS` and its three relatives) do not reach the build,** as in the Apple build. Flags in `.cargo/config.toml` do.
  - **A folder a desktop entry cannot name is refused before any tool runs,** so with exit 2, not 1. `run` goes on there and writes no `share/`, since it needs none; it makes no archive either.
  - **Each run fills a hidden folder of its own** and renames it into place once it is checked and packed, so two builds at once both succeed. A build that fails leaves the last good folder as it was and removes the archive of the name it would have written.
  - **The folder in the archive is named as the archive is,** and its records hold the user 0, not the builder: `--transform`, `--owner` and `--numeric-owner` are GNU tar's.
  - **The warning of step 6** looks for `CARGO_HOME` and the app's folder too, and names `trim-paths` where the task named `--remap-path-prefix`.
  - **The port has `set_mode`** (755 or 644, no link followed). The icon is read beside the `Cargo.toml` cargo reports, and one that is missing or a link ends the build.
  - **Exit code 3 at `run linux`** says "no Vulkan device draws here"; the sentence with Direct3D is Windows'.
  - **A release's desktop entry names the program alone without `--exec`** (decided after the review): the path of the build would name the builder's folders. A desktop ignores the entry until the program is on `PATH`, and the build says so. A debug build's entry holds the path, as the task has it.
  - **`run linux` starts the app under the port's guard** (`System::supervise`), so it ends with the tool. That is `Unsupported` off Unix: `run windows` needs `stream`.
  - **A program linked by Nix** (its store's loader and a RUNPATH) starts with a debug `run` and is refused by every build that ships.
  - **A release prints the oldest glibc the program starts on,** read from its table of symbol versions (`src/binary/elf_versions.rs`).
- **SD5b and the Windows part of SD6 (2026-12-26, claude2; built; not run on Windows).** `src/desktop/{windows,ship}.rs`: `ship` holds the steps `linux` had for itself, and each system gives its own checks, files and tar. SD5b's boxes and SD6's stay open for the runs on Windows (the list below). Where this differs from the tasks:
  - **The name and version of the program come from `cargo metadata --no-deps`** before the build, as the resource file holds both.
  - **The resource file is `target/desktop/windows/<app>.res`,** written only when its bytes change: cargo links again when its time does.
  - **C11's rule for a DLL that is not on the list changed (2026-12-27, the coordinator's decision after the review):** an ordinary import that is not on `WINDOWS_SYSTEM_DLLS` warns, and fails when this PC's `System32` lacks it; a name of an API set (`api-ms-win-*`, `ext-ms-*`) only warns. Every delay import fails, as the flag is documented for ordinary imports only, and so do a name with a folder and the DLLs of Microsoft's Redistributable (`vcomp`, `vccorlib`, `mfc` and `atl` too, from version 70 on, since `mfc42.dll` and `msvcp60.dll` are Windows' own).
  - **A manifest must be there** beside the version (`has_manifest`), and `LINK` and `_LINK_` of the shell do not reach the linker.
  - **The load flag must be 0x800 alone,** in debug builds too. With 0x200 beside it the program's own folder would be searched.
  - **The subsystem is checked in a release only.** A release that names its PDB file with a folder fails (`names_pdb_folder` in `src/binary/pe.rs`). A path of the builder elsewhere in it warns, as on Linux; there it is looked for with either separator and in either case, below `USERPROFILE` too.
  - **No planted-DLL library.** A file that is no DLL, under the name of an import, stops a program that looks at it, which needs no crate and no `unsafe`; a library without the right exports would stop it as well, before its own code ran. `the_windows_build_ships_and_runs` in `tests/template.rs` does this, with the build without the flag as its break.
  - **The folder has the archive's name while it is packed,** since Windows' `tar.exe` cannot rename what it packs.
  - **A rename that Windows refuses is tried again for two seconds** (`MAX_BUSY_TRIES`): a virus scanner holds a new program open for a moment. Windows' errors 32 and 33, a file held open, count as such a refusal. Whether an app that still runs keeps its folder from a rename is not known: the texts say "may". When the last good folder cannot be put back it stays in the run's own, and the message says where; a run's folder that cannot be removed is named too.
  - **An answer of `reg.exe` or `vswhere.exe` that is not read refuses nothing.** When Rust would link with another SDK than the whole one, a line says so; `WindowsSdkDir` is not set, since it would not change the C runtime's folder.
  - **`--allow-screenshots`** turns on the new feature `allow-screenshots` of `framebind-desktop`, which passes it to `framebind-windows`. There it works with debug assertions only, so no crate can turn it on in a release.
  - **`run windows` reads the app's lines through a pipe,** with no time limit. Nothing ends the app when the tool alone is ended: that takes a job object, whose calls need `unsafe`. Ctrl-C reaches a debug build only.
  - **Exit code 3 says "no Vulkan device draws here"** until Direct3D 11 is in; then this sentence changes, for Windows, with those of `doctor`.
  - **`doctor`'s MSVC row is ok with a GNU toolchain that has the target,** since the build names the target.
  - **A real program was read, not run:** the app of `framebind create`, built for x86_64-pc-windows-msvc on the Linux machine, debug and release, with LLVM's linker in place of `link.exe`. Microsoft's C runtime was missing there: its functions were left open, and its load configuration was a stand-in, so the program cannot start. LLVM's linker took the `.res`. The PE reader and every check of the build but the C runtime's pass on both. They import the first 14 of `WINDOWS_SYSTEM_DLLS`; a release without the C runtime is 4,119,552 bytes. Microsoft's runtime may add a DLL of its own to the list, and ARM64 was not built.

## For the first Windows run

From the review of SD8, and from SD5b (11 on). Correct the fakes in `src/doctor/tests/windows.rs` and `src/tools/tests/windows.rs` to what is seen.

**Seen on 2026-12-27** on GitHub's `windows-2025` machine (build 26100, Visual Studio 18 Enterprise, Windows SDK 10.0.26100):

- **1:** `reg query /v` exits 0 with the value's line, and 1 with "ERROR: The system was unable to find the specified registry key or value." for one that is not there. With the policy it exits 1 with "ERROR: Registry editing has been disabled by your administrator.", and the four rows warn. The fakes were right.
- **2:** `vswhere.exe` exits 0 with the folder, and 0 with nothing for a component that is not there. A preview or an older toolset alone was not there to ask.
- **4:** both values name `C:\Program Files (x86)\Windows Kits\10\`.
- **6:** the rows are the same in code pages 850 and 932. A folder with other letters was not there.
- **11, 12, 17:** pass, with SwiftShader as the Vulkan driver; without a driver the program ends with exit 3 and `render_error=NotBuilt`.
- **13, 14:** pass. The debug program has 10.0 MB, the release 4.3 MB.
- **15:** the release's `Dependent Load Flags` is 0800.
- **Not on the list, and a fault:** `framebind doctor` through a pipe never ended when no adb server ran. The server held the tool's own output open. The tool now starts the server handed nothing (`System::start_server`).

The other points are open: they need a PC with a person at it, or an ARM64 one.

1. The raw lines and exit codes of `reg query /v` for `CurrentBuildNumber`, `InstallationFolder`, `KitsRoot10` and `LongPathsEnabled`, and of a value that is not there. The same with the policy "Prevent access to registry editing tools": do the four rows warn?
2. The raw answer and exit code of `vswhere.exe`: with the component, without it (is it 0 and empty?), with a preview only, with an older toolset only (is `link.exe` where the lookup expects it?).
3. `reg query <class> /s /v VulkanDriverName` as a normal user: does it go on after "Access is denied", and is the driver's line printed before it?
4. `InstallationFolder` of `Microsoft SDKs\Windows\v10.0` against `KitsRoot10`: one folder? The names `um\x64\kernel32.lib` and `ucrt\x64\libucrt.lib`.
5. Two SDKs, the newest without the libraries of the processor: does the link fail, as `links` says? Then with `WindowsSdkDir` and `WindowsSDKVersion` set to the older one.
6. A German or Japanese Windows (`chcp` 850, 932): the same rows, and an SDK or Visual Studio folder with other letters: `?`, a wrong byte or the right letter?
7. An ARM64 PC with the C++ workload alone: does the fix line's component name match the installer's?
8. `doctor` all ok, then `framebind build windows` links; remove the SDK, and both must fail.
9. A GNU host before `--fix` and after it: the row fails, then is ok, and `framebind build windows` links with the MSVC target.
10. A PC without a GPU driver, and one whose driver comes from the Microsoft Store.

For 11 to 21, on a PC with Rust, the C++ build tools and the Windows SDK, from the repository's `framebind` folder: `cargo install --path crates/framebind-cli --locked`, then `framebind create hello --name "Hello App" --offline` in a new folder. Until the crates are published, the app needs the `patch.crates-io` lines that `take_crates_from_here` in `tests/template.rs` writes into `.cargo\config.toml` above it.

11. `cargo test -p framebind-cli`: every test passes. The tests of `src/desktop/tests/windows.rs` join paths with Windows' own separator there for the first time.
12. `cargo test -p framebind-cli --test template the_windows_build_ships_and_runs -- --ignored --nocapture`: passes. It does 13, 14, 17 and 18 by itself, with the repository's crates.
13. `framebind -v build windows`: `ok cargo`, `ok program`, `size:`, `APP:`, exit 0, and `target\desktop\windows\debug` holds `hello.exe` alone. If `link.exe` refuses the `.res` (LNK1181, LNK1123) or finds two manifests (CVT1100), the question of answer 3 goes back to the maintainer. A second run links nothing again: cargo prints `Finished` at once.
14. `framebind build windows release`: also `ok archive` and `ARCHIVE:`, no warning about a path. `tar.exe -tvf` on the `.zip` lists `hello-0.1.0-windows-x86_64/` and `hello.exe` in it, with the owner 0. Explorer unpacks it. Record both sizes.
15. `dumpbin /dependents /loadconfig /headers` on both programs: each DLL is one of `WINDOWS_SYSTEM_DLLS` (record the list, also on ARM64; one that is not on it gives a warning with its name), `Dependent Load Flags` is 0800, the release's subsystem is `Windows GUI`, and the debug directory names `hello.pdb` with no folder.
16. `hello.exe` in Explorer: the icon in every size, and under Properties, Details the title "Hello App" and the version. Task Manager shows the title.
17. `framebind run windows --check` and `framebind run windows release --check`: `presented=` with 1 or more, `rest_frames=0 rest_cpu_ticks=0`, `ok check`, exit 0. Without a Vulkan driver: "no Vulkan device draws here", exit 1.
18. A file with any text, named `dwrite.dll`, beside `hello.exe`: the app starts. The same with `/DEPENDENTLOADFLAG:0` in the app's `build.rs`, built with cargo: it does not (error 0xC000007B).
19. `framebind run windows`, then Ctrl-C: the window goes. `framebind run windows release`: the log's lines come; Ctrl-C ends the tool and the window stays. End `framebind.exe` alone in Task Manager, with each: the window stays.
20. With the app open, `framebind build windows`: one of two. Either after about two seconds "target/desktop/windows/debug cannot be written: close the app if it still runs ...", exit 1, and the old folder is whole. Or the build works: then which program runs, does the note name a `.debug.*.framebind-tmp` that cannot be removed, and what is left in `target\desktop\windows`? The same with the app started from Explorer, and with a terminal standing in the folder. Close the app: the build works. Then 20 builds in a row with Windows' virus scanner on, and two at once: none fails.
21. `framebind build windows --allow-screenshots`: the window shows in a screenshot and the log says `screenshots=allowed`. After a plain `framebind build windows` it does not show.

From the review of SD5b:

22. Every DLL the app really loads, not three: `Get-Process hello | Select -Expand Modules` of the running app; those from `System32` that are not under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\KnownDLLs`, each as a text file beside `hello.exe`; start it. It starts as before. This covers forwarders and what the system's DLLs import.
23. A program linked with `/DELAYLOAD:dwmapi.dll delayimp.lib` and the flag 0x800, beside a false `dwmapi.dll`: does it load? The build refuses such a program either way.
24. `[IO.File]::Open(<the .zip>, 'Open', 'Read', 'None')` in PowerShell, then `framebind build windows release`: the error's number (32?), and "the archive of an earlier build cannot be replaced". A scanner that opens the new `.zip`: the build waits up to two seconds.
25. An app under a path with a space, `&`, `%` and `é`; on a UNC share; from a `\\?\` folder (does `link.exe` take the `.res` by such a path?); and with more than 260 characters.
26. `framebind run windows` with an app that calls `println!` on a click: end the tool alone, click. The app panics, or what does it do?
27. Point 14 with the `tar.exe` of Windows 10 version 1809: `-a` with `.zip`, `--uid`, `--gid`.
28. A release with `features = ["allow-screenshots"]` on `framebind-desktop` in the app's `Cargo.toml`: the window stays out of a capture, and the log does not say `screenshots=allowed`.
29. An app that imports `bcrypt.dll`: one warning, exit 0, and it starts. One that needs a DLL which is not in `System32`: exit 1 with its name.
30. `hello.exe.local` as an empty folder beside `hello.exe`, with a false `dwrite.dll` in it: the app starts, as it has a manifest.
31. `set LINK=/SUBSYSTEM:CONSOLE`, then `framebind build windows release`: a note names `LINK`, and the build passes.
