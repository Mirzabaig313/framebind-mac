# Plugin halves on Apple, Windows and Linux (implementation plan)

**Status:** written on 2026-12-23 (claude3), revised on 2026-12-24: fix round 1 folds in the review (`.superpowers/sdd/2026-12-15-essentials-platform/plugin-halves-plan-review.md`) and the maintainer's answers of 2026-12-23 and 2026-12-24 (section "Decided"). It builds the design [`../specs/2026-12-23-plugin-halves-apple-desktop.md`](../specs/2026-12-23-plugin-halves-apple-desktop.md) ("the spec"): the maintainer's decision of 2026-12-23 ("All, Live Updates too"; "libcurl via dlopen"; "This session"; "Now, part of 0.1.0"), which gives the five plugins of that day their Apple, Windows and Linux halves before 0.1.0.

**Goal:** an app built on Framebind 0.1.0 registers, with one line per plugin and platform, the halves that make connectivity, the file picker, Live Updates and the demo plugin answer on an iPhone, Mac Catalyst, a native Mac, Windows and Linux, and HTTPS answer on Windows and Linux, on each plugin's existing channel, wire and vectors, with nothing published changing (D-PLUGIN-19).

**Scope:** nine new crates (spec §3.1: `framebind-plugin-https-desktop`; `framebind-plugin-{connectivity,file-picker,live-update,demo}-{apple,desktop}`), a public `platform` module in four existing Rust half crates (spec §3.2), a test driver for halves in `framebind-test`, the Live Updates shim and widget extension in Swift with their runs on Firebase Test Lab iPhones, one app built outside this repository from the packaged crates, and the records. Host changes are other sessions' edits ("Edits for the coordinator"). The plugins other lanes add for 0.1.0 (`plugins/notifications`, `plugins/secure-store`) get their Apple and desktop halves in their own plans.

**Inputs:** the spec; [`../../AGENTS.md`](../../AGENTS.md) (rules 1 to 21, guidelines 22 to 96, "Verify a change", "Common traps"); `plugins/https/apple/` as the pattern of a half crate (an engine behind a session seam, `unsafe` in one module, a fake session in the tests, an ignored loopback test); `.superpowers/sdd/2026-12-15-https-apple/design-apple-native-side.md` (part A: `PlatformHalf`, `Halves`, the wake); each plugin's Kotlin half as its behaviour's reference; [`2026-12-15-essentials-platform.md`](2026-12-15-essentials-platform.md) (the plugins' Rust halves); [`2026-12-11-windows-linux-hosts.md`](2026-12-11-windows-linux-hosts.md) (task D1, the Linux machines); [`2026-12-14-apple-release.md`](2026-12-14-apple-release.md) (AR16); [`../guides/testing.md`](../guides/testing.md) §8, §15, §18.

**Where the work stands (keep this line current):** (2026-12-26) the five plugins' halves are built and committed in `488140379`, with the host changes, the galleries' registrations, the build scripts and the SwiftUI twin's page. Open: three more Test Lab runs of the Live Activity, the app outside this repository, rule 17's checks with the "built, not measured" list, and the checks that take a person. What ran where is in [`../status.md`](../status.md), "The plugins on Apple, Linux and Windows".

## Global Constraints

The essentials platform plan's Global Constraints hold here where they apply: never commit, stage, stash or push; read `git diff` of each file before editing it and record foreign changes; no workspace-wide `cargo fmt`, only `rustfmt --edition 2024 <file>` on the task's own files; no file swaps (copy a file to the task's scratch folder to see a test fail); tests first, each with one recorded break (rule 65); docs in the same change; plain words (guidelines 62, 63); `command cat` and `command grep`. Added:

- **Where each command runs.** Every `cargo`, `swift` and build-script command on this Mac goes through `.superpowers/sdd/one-at-a-time.sh` (at most two builds at a time), with `CARGO_INCREMENTAL=0`: for example `.superpowers/sdd/one-at-a-time.sh env CARGO_INCREMENTAL=0 cargo test -p framebind-plugin-connectivity-apple`. Linux builds and tests go to the Linux machines from the repository root: `.superpowers/sdd/on-box.sh framebind cargo test -p framebind-plugin-https-desktop` (instabox, one command at a time; it has `bun`, `openssl`, `dbus-run-session` and libcurl, checked on 2026-12-24; no task is placed on Daytona, which was not checked for them), `with_display` for the gallery's `--check`. Windows code is linted on this Mac with step 4b's Windows lines, run by hand with `-p` for each new crate (through `one-at-a-time.sh`); `scripts/build-desktop.sh windows` holds a fixed list of crates that none of the new ones is on (Q17), so it proves nothing about them, and its machine tests run on GitHub's Windows machine through the public test repository (D-TEST-15), arranged with claude4, who runs the Windows host's. Apple builds use `scripts/build-apple.sh` (claude1's script). The Live Activity runs on Firebase Test Lab iPhones (PH-T1, PH-T2), with the maintainer's own `gcloud` sign-in and project, whose names no script prints. No `adb`, no phone.
- **New crates only.** No edit inside `framebind-windows`, `framebind-linux`, `framebind-apple`, `apple/`, `scripts/build-apple.sh`, `framebind-gallery-apple`, `framebind-gallery-desktop`, `framebind-cli` or `benchmarks/apple-swiftui`: each is another session's, and the tasks that need them (PH-A6, PH-A7, PH-D7) run in that session or with its word. Each new crate is a workspace member: a root `Cargo.toml` line, which the coordinator adds with the crate's skeleton before the task starts, through the release ledger (`.superpowers/sdd/2026-12-11-first-release/progress.md`).
- **No new third-party crate in `Cargo.lock`** (rule 3); the lock gains the nine crates' own entries. The new crates use only crates the lock holds (spec §3.1), with the uses and features approved under Q2. A task that finds it needs another crate or another feature stops and asks.
- **Rule 9.** Each new crate is `#![deny(unsafe_code)]` at its root and allows `unsafe` only on the modules spec §3.5 names, with `#[expect(unsafe_code, reason = "...")]`; every `unsafe` block has a `// SAFETY:` comment naming its duty and the code that keeps it (guideline 58, rule 95); every hand-written foreign declaration names its header or page and line. The `platform` modules live in crates that keep `forbid(unsafe_code)`.
- **Target dependencies** (D-SCOPE-11): Apple crates under `cfg(target_vendor = "apple")` (iOS-only ones under `cfg(target_os = "ios")`), Windows under `cfg(target_os = "windows")`, Linux under `cfg(target_os = "linux")`. `scripts/check-target-deps.sh` passes unchanged after every task.
- **Hostile input.** Everything a platform hands a half (a path, a URI, a D-Bus value, a registry string, a COM string, a curl header line, a callback's arguments) is checked in Rust before it reaches the reply: length, type, range, UTF-8 (guidelines 38, 45). Every refusal has a negative test (rule 69).
- **Secrets and logs.** No URL, header value, body, file name, file byte, path, live update text or device text in a log or a `Debug`: `Debug` prints lengths and counts (rule 7). Each crate has the no-logging scan (`framebind_test::plugin::assert_no_logging`). Buffers that hold a sensitive channel's bytes wipe themselves on drop and on growth (rule 8, guideline 37); a sensitive call's payload is wiped as `HalfCall` says.
- **Order and hooks.** A half whose calls must keep their order runs at concurrency 1 (Live Updates, connectivity). A hook only signals: no D-Bus, COM or cross-process call and no wait on the control thread, with the two bounded exceptions of spec §3.4; each half has a test that its `cancel` and its `close` return while the fake platform blocks.
- **Threads.** Only the threads spec §3.4 lists, and none from a half's `new`. Each has a name, a bound and an end; none is joined on the UI thread or the control thread; every entry and every OS callback runs in `catch_unwind` and drops a panic payload with `framebind_text::unwind::drop_panic_payload` (guidelines 29, 36, 53). A new thread or limit gets its row in `docs/architecture.md` §2 or §14 in the same task.
- **Public API.** A task that adds a public name regenerates its record (`UPDATE_PUBLIC_API=1 CARGO_INCREMENTAL=0 cargo test -p <crate> --test public_api`) and reads the diff; each of the five published new crates gets its own `public_api` test and record (rule 12); `#![warn(missing_docs)]` in each new crate.
- **Function and file limits.** Rules 18, 19 and 96; step 4a's lines, and step 4b's for Windows and Linux code.
- **`CHANGELOG.md`:** one "Added, not breaking" entry per task that adds a public name; the coordinator writes the lines into the file ("Shared files").
- **Agents.** Three to four at a time across all lanes; one review and one fix round per task, the coordinator verifying the fixes. Scratch folders: `.superpowers/sdd/scratch/halves-<task>/`, deleted at the task's end.

### Shared files, and the lanes that run beside

| Running lane | Its files | This plan |
| --- | --- | --- |
| claude4, the desktop hosts | `framebind-windows`, `framebind-linux`, `framebind-desktop`, `framebind-gallery-desktop`, `framebind-host`'s desktop driver | Edits none. PH-D7 lists claude4's three edits (spec §13.1). |
| claude1, the Apple host | `framebind-apple`, `apple/`, `scripts/build-apple.sh`, `framebind-gallery-apple`, `benchmarks/apple-swiftui` | Edits none. PH-A6 and PH-A7 list claude1's edits (spec §13.2). |
| claude2, the SDK | `crates/framebind-cli` | Edits none (spec §13.3, "Edits for the coordinator"). |
| Part A (claude1) | `framebind-host/src/plugin_halves/`, `framebind-core/src/plugin/` | Reads only. The bounded close wait (Q8) is a change in `plugin_halves/` that the coordinator assigns. |
| E13 (essentials notifications) | `plugins/live-update`, for its task E13-0, which moves `LockScreen` and the text rules into `framebind-core` | PH-3 edits the same folder. **PH-3 goes first:** it uses the crate's own checks and does not need the move, and E13-0 waits for other lanes. E13-0 then re-reads the folder and moves what it finds. The two never run at once. |
| E6 (essentials platform) | `plugins/connectivity`, `plugins/file-picker`, `plugins/demo` | PH-1, PH-2 and PH-4 add a `platform` module and rewrite the "Where no half is registered" docs by added and changed lines, one agent per crate at a time. |

**Files several tasks of this plan touch, and their one writer.** Tasks that run at the same time never edit one file. The coordinator is the only writer, in every round, of: the root `Cargo.toml` and `Cargo.lock` (each new member with its skeleton), `CHANGELOG.md`, `docs/architecture.md` (§2, §14, §15), `docs/README.md`, `AGENTS.md`, and `docs/guides/writing-a-plugin.md` while two tasks need it. A task returns its lines for them in its report, and the coordinator adds them before the task's checks run. `fuzz/Cargo.toml`, `fuzz/Cargo.lock` and `fuzz/fuzz_targets/` have one task at a time: PH-2, then PH-3. `scripts/build-apple.sh` has PH-A6 alone. A crate's folder has one task at a time: PH-D1 then PH-D2, PH-D4L then PH-D4W, PH-D5L then PH-D5W.

## Review Focus

1. **The wire is unchanged.** Every half reads and writes its plugin's `wire-vectors.txt` byte for byte (the demo by round trips through its Rust half), and no vector line changes.
2. **`unsafe` is where spec §3.5 says, and sound.** Each foreign declaration against its header or page; each callback's context outlives every call the platform can make (the WinHTTP `HANDLE_CLOSING` rule, the `nw_path_monitor` cancel, the curl handle's callbacks, the shim's completion called once); C-variadic `curl_easy_setopt` called with each option's documented type.
3. **Bounds and ends.** Every wait has its bound or its documented reason for none (a pick waits for the user); every thread and every OS registration ends on `unlisten`, `close` or the call's end.
4. **What leaves the app.** HTTPS: the allowed hosts only, checked again in the half; Live Updates: the table of spec §7.4, a `Hidden` post first; the file picker: one file, read in place, capped while it reads, no copy written.
5. **Nothing stays on screen after an end.** No order of `show`, `end` and `end-all`, no late completion and no close leaves a notification, an icon, a progress bar or an activity behind (spec §3.2, §7.2).
6. **No new `fstat` caller on the iPhone** (spec §2, fact 11): `nm -u` of the `ipa` build's executable shows no new required-reason symbol from the halves.

## Tasks

Sizes: S (a day or less of agent work), M (a task with tests and docs), L (several files across crates). Tiers: **mechanical**, **several files**, **design judgment**, as in the essentials plans; each task also names the model and effort of `~/.claude/model-tiers.md`.

The steps every task shares, in this order (written once here):

1. **Re-read and settle.** Read the spec's sections the task names and every file it lists; `git diff` each and record foreign changes. Read the primary pages the spec marks "unchecked" for this task, and record each fact with its source in the execution note. Return to the coordinator before code with the final names (rules 79 to 91) and any departure from the spec.
2. **Failing tests first**, in the task's test files: run them and record what they print (they first fail to build, then fail on the assertion named in "Fails first").
3. **Code.**
4. **Run** the crate's tests where the task says (this Mac, a Linux machine, GitHub's Windows machine); regenerate the public-API record and read the diff; record each break in place, restored and compared with `cmp` against the scratch copy.
5. **Verify:** "Verify a change" steps 1 to 3, 5, 6, 7 and 7a, with `rustfmt --edition 2024` on the task's files only; step 4a; for Apple code the Apple clippy lines (`aarch64-apple-ios-macabi`, `aarch64-apple-ios`) with the new crates added, and for the native Mac `--target aarch64-apple-darwin`; for desktop code step 4b's lines with `-p` for the new crates; for a task that changes a crate the Android gallery builds (PH-1 to PH-4, which change the Rust halves of connectivity, the file picker, Live Updates and the demo), steps 4, 8 and 9 too (the NDK line, the Kotlin unit tests, whose twin tests may read a moved constant, and `scripts/build-android.sh debug`); step 4 is not needed for a crate Android does not build.
6. **Docs:** the crate's README and crate docs; the lines for `CHANGELOG.md` and `docs/architecture.md` (§2, §14, §15: a new thread, limit or place to change), which the coordinator adds; the task's records of spec §12.
7. **List the changed and new files** and write the task's execution note under "Execution notes".

### Task PH-0: A test driver for platform halves (size: S; tier: design judgment; opus, low)

**Files:** `crates/framebind-test/src/plugin/half.rs` (new; `framebind_test::plugin::half`), `crates/framebind-test/src/plugin/mod.rs`, its tests in `crates/framebind-test/src/plugin/tests/` (or the crate's test folder, as the crate keeps them), `docs/public-api/framebind-test.txt`, `docs/reference/framebind-test.md`, `docs/guides/testing.md` §8, and one test in `plugins/https/apple/src/tests/half.rs` (the proof below).

**What it adds:** a driver that runs one `PlatformHalf` with no host: `call(method, payload) -> CallTicket` (a `HalfCall` with a recording `HalfReply`), `cancel(ticket)`, `listen() -> EventLog` (a `HalfEvents` that records), `unlisten()`, `close()`, and bounded waits for an answer or an event (`recv_timeout` as a hang guard only, guideline 66). It drives the half from threads it names, so a test sees the same threads a host gives (`call` on one thread, the hooks on another). The nine crates and the four `platform` engines use it (rule 94: defined once).

**Fails first:** a test that a fake half's answer arrives through the driver, and one that a cancel before the answer drops it; both fail to build without the module. **Checks:** `cargo test -p framebind-test` on this Mac; the public-API record. **Done when:** the driver drives `plugins/https/apple`'s fake-session half in one new test as its proof.

### Task PH-1: The connectivity plugin's `platform` module (size: M; tier: design judgment; opus, low)

**After** PH-0. **Files:** `plugins/connectivity/rust/src/platform/` (new: `mod.rs`, `engine.rs`, tests in `platform/tests.rs`), `src/lib.rs` (the module and the docs' "Where no half is registered", which names the halves and each host's answer, and drops "The Windows host starts no app"), `tests/public_api.rs`, `docs/public-api/framebind-plugin-connectivity.txt`, the crate README.

**What it adds** (spec §3.2): the method and event numbers, `read_state_request`, `write_state`, and the engine over a `NetworkSource` trait (read, start with a change callback, stop), which answers `state`, starts on the first listen, stops on the last unlisten and on close, and sends `changed` only on a change. The engine calls the source's `start` and `stop` with no lock held, since a platform's stop can wait for a callback that takes the engine's lock (spec §3.2, §5.3), and the trait's doc says so.

**Fails first:** the vectors test (`state-reply` and `changed` lines written by `write_state`, the invalid `state` request refused) and the engine tests (a change while unwatched sends no event; two equal snapshots send one event; close stops the source; a fake source whose `stop` waits for a change callback in flight, which takes the engine's lock, returns from `unlisten` and from `close`; an event sent after the stop is dropped) fail to build. **Checks:** `cargo test -p framebind-plugin-connectivity` on this Mac; the public-API record.

### Task PH-2: The file picker plugin's `platform` module (size: L; tier: design judgment; opus, low)

**After** PH-0. **Files:** `plugins/file-picker/rust/src/platform/` (new: `mod.rs`, `request.rs`, `reply.rs`, `read.rs`, `engine.rs`, tests), `src/lib.rs` (the module; "Where no half is registered" rewritten as in PH-1), `src/fuzz_entry.rs` and `fuzz/` (a `file_picker_request` target for the new reader, approved), `tests/public_api.rs`, `docs/public-api/framebind-plugin-file-picker.txt`, the README.

**What it adds** (spec §3.2, §6): the request reader with the type grammar (code 3), the reply writer (the name cut at a character boundary, the type rule), the codes 1 to 5, the capped read straight into the reply's own buffer (chunks of `READ_CHUNK_BYTES`; the two length fields filled in last; the source's size hint, held to the cap, as the first capacity only; a growing buffer wipes its old block; code 1 past the cap, code 5 on cancel, code 2 on an error; it never asks a file's size itself), and the engine over a `PickerSource` trait with one pick at a time (code 4).

**Fails first:** every `pick` and `pick-reply` vector, valid and invalid, through the reader and writer; the read at the cap and one byte past it; a size hint that is absent, right, too small, too large and past the cap; one allocation of the file's size with a right hint (counted); a cancel between chunks; a second call during a pick answers code 4; `free_spy` sees no unwiped copy of the bytes after growth and after drop. **Checks:** `cargo test -p framebind-plugin-file-picker` on this Mac; `RUSTFLAGS="--cfg fuzzing" CARGO_TARGET_DIR=<scratch> cargo check -p framebind-plugin-file-picker`; a 60 s run of the new fuzz target with no finding; the public-API record.

### Task PH-3: The Live Updates plugin's `platform` module, and the lock-screen promise (size: L; tier: design judgment; opus, low, then xhigh review)

**After** PH-0, and before lane E13's E13-0 ("Shared files"). **Files:** `plugins/live-update/rust/src/platform/` (new: `mod.rs`, `decode.rs`, `reply.rs`, `engine.rs`, tests), `src/status.rs`, `src/content.rs` and `src/lib.rs` (docs only: below), `src/tests/` (the vectors read by the new decoder), `fuzz/` (a `live_update_show` target for the new decoder, approved; after PH-2 has left `fuzz/`), `crates/framebind-gallery/src/plugins/live_update/mod.rs` (the module doc's lock-screen sentence), `docs/framework.md:131`, `docs/security.md:151`.

**What it adds** (spec §3.2, "The Live Updates engine keeps the Kotlin half's order"): the decoder of `show`, `end` and `set-channel-name` (the Kotlin half's `LiveWire.kt` as reference, the vectors' invalid section as its refusals), the reply writers of all seven methods, and the engine over a `LiveSurface` trait: concurrency 1 and arrival order; the kept `HalfReply` of each `show`, answered `MIN_UPDATE_INTERVAL_MS` after its post by the one thread `framebind-live-pace`; an `end` and an `end-all` that answer the held shows they ended; ids mapped to slots 0 to 3, a fifth live update refused; the undo of a post whose live update ended or whose half closed meanwhile; the removals at `close`, bounded by `MAX_CLOSE_REMOVAL_MS`; the sweep of the four slots at the first call; and the lock-screen rule in one place (`keeps_off_lock_screen`: at `Hidden` a surface that answers false gets the title and the progress only).

**The promise, corrected** (spec §7.4): `LockScreen::Hidden`, `LiveContent::lock_screen` and the crate's "Text leaves the app" say that the default hides on Android, and that a platform which cannot hide shows the title. The lines that name Windows, the iPhone, the Mac and Linux land with those halves (PH-A4, PH-A5, PH-D5L, PH-D5W), with the final wording spec §7.4 gives. `platform_level` is "Android's API level; 0 on other platforms"; `Promotion` and `PromotionAccess` per platform as spec §7.1. No type, variant or wire byte changes.

**Fails first:**
- **The order:** a `show` held on a seam at its post, with an `end` of its id behind it, and again with an `end-all` behind it: when the seam opens, no surface item remains, and the held show is answered. With the concurrency set to 2 this test fails (the recorded break).
- A held `show` is answered at the interval on the fake clock seam (guideline 67) and not before; an `end` is answered while a `show` waits for its interval; close drops a held answer.
- A start after five earlier starts posts in a slot from 0 to 3; a fifth live update at once is refused; a freed slot is used again.
- A post that completes after its live update ended is removed.
- **`Hidden`** on a surface that cannot hide: the content the surface gets holds the title and the progress, and no text, chip text or countdown; on one that can, and for the other two values, everything.
- `close` returns within its bound while the surface blocks; `cancel` returns at once.
- Every vector line decoded and re-encoded; each invalid line refused.

**Checks:** `cargo test -p framebind-plugin-live-update` and `-p framebind-gallery live_update` on this Mac; the fuzzing check and a 60 s run; `command grep -rn -i "lock screen" plugins/live-update/rust/src crates/framebind-gallery/src/plugins docs/framework.md docs/security.md` read for a sentence that still promises for every platform.

### Task PH-4: The demo plugin's `platform` module (size: M; tier: several files; opus, low)

**After** PH-0. **Files:** `plugins/demo/rust/src/platform/` (new, with tests), `src/lib.rs` (the method and event numbers public through `platform`; the docs name the halves), `docs/guides/writing-a-plugin.md` (a short section: the demo's halves as the example of a Rust half crate).

**What it adds:** the reply writers and readers of every method, and the engine over a `DemoSource` trait: `fail` and `slow` (a wait on the cancel with `MAX_SLOW_MILLIS`, no sleep) answered by the engine, the tick thread `framebind-demo-tick` (spec §3.4) started by the first listen and woken to its end by unlisten or close, or taken over, its count back at 0, by a listen that finds it still alive, so one exists at most, and each `device_info` string cut to 256 bytes at a character boundary.

**Fails first:** each reply round-trips through the Rust half's decoders; a cancelled `slow` answers nothing; no tick comes after unlisten (on the fake clock seam); listen, unlisten and listen within one interval leave one tick thread, whose count starts at 0 again; a 300-byte model is cut, not refused. **Checks:** `cargo test -p framebind-plugin-demo` on this Mac.

### Task PH-T1: The Test Lab probe for a Live Activity (size: M; tier: design judgment; opus, low)

**Can start now.** Before PH-A5, whose design rests on its answers (spec §7.9). **Files:** `plugins/live-update/apple/lab/probe/` (new: a small UIKit app that asks for one Live Activity, updates it and ends it with direct ActivityKit calls, its widget extension, their `Info.plist`s), `plugins/live-update/apple/lab/LiveActivityLab.swift` (the UI test), `scripts/lab-live-activity.sh` and `scripts/lab-live-activity-test.sh` with its fixtures, `benchmarks/results/apple/2026-12-NN-testlab-live-activity-probe.md`, `benchmarks/README.md` (a section beside "GPU energy on a Pixel through Firebase Test Lab").

**What it builds:** the script, with no Xcode project: `swiftc` for the app, the extension and the test bundle; the runner from Xcode's `XCTRunner.app` with XCTest's frameworks; `Debug-iphoneos/` with the app and the runner, signed ad hoc from the inside out (extension, app, test bundle, runner); the `.xctestrun` file (format version 2, `plutil -lint`); the zip; and the `gcloud firebase test ios run` command for `iphone16pro` on 18.3 and `iphonese3` on 26.3, `--timeout 5m`, which it prints, and runs with `--run`, as `scripts/lab-energy.sh` does. It prints no project, account or identity. The probe holds no framework code and no user data.

**What the run answers,** one line each in the results file:
1. Does Test Lab take a hand-built runner and `.xctestrun`?
2. Does an ad-hoc signature pass, and what does the re-signed app carry (its bundle id, its team, whether the extension is re-signed with it)?
3. Does a bundle built with Xcode 27.0 beta run under its Xcode 26.2?
4. Is `areActivitiesEnabled` true in a freshly installed app, and does `Activity.request` succeed?
5. Which entry point starts the widget extension: the linker's default, or `_NSExtensionMain`? (Two builds of the extension, one per device or one per run.)
6. Does the home screen's element tree (`com.apple.springboard`) hold the activity's texts, in the Dynamic Island on the iPhone 16 Pro and as a banner on the iPhone SE?
7. Does Notification Center, pulled down from the top edge, show the Lock Screen view, in the tree and on the screenshot?
8. Do an update and an `.immediate` end show there within 5 s?
9. How long do the runs take, and do they count against the daily free runs?

**A refusal** is an answer: one change at a time is tried (the signature last), and a run that needs the maintainer's development identity, an Apple developer account or another Xcode stops there and goes to Q16. **Fails first:** the script's test on stub `xcrun`, `codesign`, `gcloud`, `ditto` and `zip`: the folder layout, the signing order, the `.xctestrun` keys, a bad `--device` refused, the command printed and not run without `--run`, no project or account in the output. **Checks:** `scripts/lab-live-activity-test.sh`, `shellcheck`, `codesign --verify --deep` on the app and the runner, then the run on both phones. **Done when:** the nine lines are answered, each from the run's files.

### Task PH-A1: `framebind-plugin-connectivity-apple` (size: M; tier: design judgment; opus, low)

**After** PH-1. **Files:** `plugins/connectivity/apple/` (new crate: `Cargo.toml`, `src/lib.rs`, `src/half.rs`, `src/path/` (the `unsafe` module), tests, `tests/public_api.rs`, README, licence files), `docs/public-api/framebind-plugin-connectivity-apple.txt`.

**What it builds** (spec §5.1): `ConnectivityHalf::new()` (concurrency 1), a `NetworkSource` over `nw_path_monitor_*` on a serial queue of its own, the path's mapping to the three values, the bounded first read for an unwatched `state` (no path in time: `Missing`), `nw_path_monitor_cancel` and `nw_release` at stop. The crate links `Network` itself only through the app's link (spec §2, fact 10; PH-A6), and its manifest names it in `[package.metadata.framebind.apple]` for the SDK (spec §13.3).

**Also, in claude3's own crate:** `framebind-plugin-https-apple` exports `HttpsHalf`, `DEFAULT_CONCURRENCY`, `MAX_CONCURRENCY` and `ALLOWED_HOSTS_INFO_KEY` on every target (spec §3.1): off Apple `new` and `from_info_plist` make a half with no session that answers every call `PluginError::Missing`, so `framebind-gallery-apple`'s line compiles in a Linux `--workspace` run. Its crate docs drop "Off Apple systems the crate builds and exports nothing"; its public-API record is regenerated (the names are the same on every target, so the record does not depend on the machine). Fails first: a test off Apple (on the Linux machine) that the half answers `Missing`.

**Fails first:** the mapping of each path status and interface type (a pure function over the values the source reads, tested on every host); the half's channel equals the Rust half's; an ignored test that starts a real monitor on this Mac and gets one path within the bound. **Checks:** `cargo test -p framebind-plugin-connectivity-apple` (darwin), the Apple clippy lines with the crate, the ignored test once by hand, `scripts/check-target-deps.sh`.

### Task PH-A2: `framebind-plugin-file-picker-apple` (size: L; tier: design judgment; opus, low, then xhigh review)

**After** PH-2. **Files:** `plugins/file-picker/apple/` (new crate; `src/picker/` the `unsafe` module: the delegate class, the UIKit picker, the hand-declared `NSOpenPanel`, `NSWindow` and `UTType` messages, `NSFileCoordinator`, the main-queue blocks; `tests/panel/main.rs`, a `harness = false` binary), its public-API record, `[package.metadata.framebind.apple]` with `UniformTypeIdentifiers`.

**What it builds** (spec §6.1): `FilePickerHalf::new()`, a `PickerSource` that presents the document picker (iPhone, Catalyst) or the open panel as a sheet (the Mac) on the main thread through `NSOperationQueue.mainQueue`, keeps the picker's delegate until the pick ends (the picker holds it weakly), takes a swiped-away sheet as "closed" (`presentationControllerDidDismiss:`), maps the types to `UTType`s, dismisses on cancel, and opens the picked URL under its security scope inside a coordinated read, read by the shared capped read with `NSURLFileSizeKey` as its hint and with no `fs::metadata` and no `File::read_to_end`.

**Fails first:** the MIME-to-`UTType` table (exact, the four wildcards, `*/*`, a type with no match, all types with no match); the name and type rules on a picked item from a fake source; each of the picker's three ends (picked, cancelled, dismissed by a swipe) answers once, whatever order they come in; a cancel before, during and after the pick. The real panel is opened by `tests/panel/main.rs`, which runs `NSApplication` on the main thread for the person at the keyboard, as `crates/framebind-apple/tests/mac_elements/` runs its own; `cargo test`'s threads have no run loop for it, so it is not an ignored test. **Checks:** darwin tests; the Apple clippy lines; the panel binary by hand once, its result recorded. The `ipa` route's check for a new `fstat` caller is PH-A6's.

### Task PH-A3: `framebind-plugin-demo-apple` (size: S; tier: several files; opus, low)

**After** PH-4. **Files:** `plugins/demo/apple/` (new crate, not published; `src/info/` the `unsafe` module: `sysctlbyname`, the UserNotifications authorization calls).

**What it builds** (spec §8): `DemoHalf::new()` over a `DemoSource`: `hw.product`, else `hw.machine` (an iPhone) or `hw.model` (the Mac and Catalyst), `NSProcessInfo`'s OS version, the bundle's short version, and the notification authorization mapped to `PermissionState` (not determined `Denied`, denied `Blocked`, authorized, provisional and ephemeral `Granted`). The tests never call `UNUserNotificationCenter` (a test binary has no bundle): the mapping is a pure function, tested alone.

**Fails first:** the status-to-state table for all five statuses; the model's fallback with a fake reader that lacks `hw.product`; a model past 256 bytes cut. **Checks:** darwin tests; the Apple clippy lines.

### Task PH-A4: `framebind-plugin-live-update-apple`, the Rust half (size: L; tier: design judgment; opus, low, then xhigh review)

**After** PH-3. **Files:** `plugins/live-update/apple/` (new crate, not published; `src/notices/` (UserNotifications and the delegate, every Apple target), `src/shim/` (iPhone only: the shim's C functions declared, the completion callback), `src/surface.rs` (which surface answers: ActivityKit through the shim when the iPhone's Live Activities are on and iOS is 16.2 or later, else the notification), tests with a fake shim and a fake notification center), the Mac's, Catalyst's and the iPhone's lines of the lock-screen docs in `plugins/live-update/rust/src/` (spec §7.4).

**What it builds** (spec §7.1, §7.2, §7.4, §7.5): `LiveUpdateHalf::new()`; the field table of spec §7.1; `keeps_off_lock_screen` false on every Apple surface; notifications named by the engine's slot; the passive updates; the notification center's delegate, read and set on the main thread when none is set, with its two answers; the bounded waits (`MAX_NOTICE_WAIT_MS`, `MAX_SHIM_WAIT_MS`), each completion owning its half of an `Arc`. The C interface of the shim is written here, in one file the Swift side of PH-A5 implements (names settled in step 1).

**Fails first:** each method's reply for each surface (fake shim enabled, disabled, unsupported; fake center authorized and not); **what a `Hidden` post holds,** once for the notification request and once for the values the shim gets: the title, the progress for the shim alone, and none of the text, the chip text or the countdown; `ShownUnlessUserHidesContent` gives the shim both forms; a completion that never comes answers as refused after the bound; a completion after the bound, with the waiter gone, writes nothing it does not own (run under Miri or the address sanitizer where the toolchain has one, else argued in its `SAFETY` comment and reviewed) and its late post is removed; the sweep runs once, over four names; the delegate is left alone when the app set one, and answers a foreign notification with no options; a `request-notifications` whose dialog is open does not hold back an `end-all`. **Checks:** darwin and macabi tests (the shim module is not built for either); `cargo check --target aarch64-apple-ios -p framebind-plugin-live-update-apple` (the shim module); the Apple clippy lines.

### Task PH-A5: The ActivityKit shim and the widget extension (size: L; tier: design judgment; opus, low, then xhigh review)

**After** PH-A4's C interface and PH-T1's answers. **Files:** `plugins/live-update/apple/swift/LiveActivityShim.swift`, `LiveAttributes.swift`; `plugins/live-update/apple/extension/LiveActivityWidget.swift`, `Info.plist`; their `Package.swift`, which only the tests read; the shim's and the extension's build lines as functions PH-A6 takes into `scripts/build-apple.sh`.

**What it builds** (spec §7.2, §7.4): the four `@_cdecl` functions over ActivityKit behind `if #available(iOS 16.2, *)`, on one serial task that keeps the order of the calls, each completion called once; the 4 KB check; the state streams; `_end_all` over every activity of the attributes' type, an earlier run's included; the extension's views for each `lock` value of spec §7.4's iPhone row; the entry point PH-T1 found.

**Fails first:** a Swift test target (`swift test`, as the SwiftUI twin's) of the attributes' encoded size at the channel's limit and past 4 KB, of the choice of views (at `Hidden` no view has a text, a chip or a countdown to draw; for `ShownUnlessUserHidesContent` the Lock Screen view has the public form and no progress), and of the serial task's order with a fake activity store (an `end` queued behind a slow `show` leaves nothing). **Checks:** `swift test`; the three parts built with `swiftc` for `arm64-apple-ios16.1` (the extension) and `arm64-apple-ios16.0` (the shim in a stand-in app), the `.appex` linted and signed ad hoc, `otool -l` showing ActivityKit loaded weakly and neither WidgetKit nor SwiftUI in the stand-in app. The run on a phone is PH-T2's.

### Task PH-A6: The Apple build and wiring (claude1's files) (size: M; tier: several files; opus, low)

**After** PH-A1 to PH-A5; claude1's word. **Files (claude1's):** `scripts/build-apple.sh` and `scripts/build-apple-test.sh` with their fixtures (spec §13.2 item 2), `crates/framebind-apple/src/host.rs` (`ShellPlugins::None`, part A's A3, with its test), `crates/framebind-gallery-apple/` (the halves in its `app!` line and `Cargo.toml`), `apple/Gallery/Info.plist` (no key: the route adds `NSSupportsLiveActivities` on the iPhone routes).

**Fails first:** `build-apple-test.sh` cases for the new frameworks on each route, the extension's build, embed and signing order, the plist key, `-weak_framework ActivityKit` for the app and `WidgetKit` and `SwiftUI` for the extension alone, and a launch check that the `ipa` and `sim` executables load ActivityKit weakly (`LC_LOAD_WEAK_DYLIB` in `otool -l`; a strong load fails the route, as `check_launch_symbols` fails one for UIKit's newer names) and load neither WidgetKit nor SwiftUI, on stub tools; the Apple host's test that a call on a channel with no half answers `Missing`. **Checks:** `scripts/build-apple-test.sh`; `scripts/build-apple.sh catalyst --check` and `mac --check` (exit 0) with the halves registered, and the gallery's Platform and Live update cards opened by eye on both; `scripts/build-apple.sh ipa` and `sim` (they build; neither runs), with `nm -u` of the executable and of the extension read against the required-reason list for every half (Review Focus 6; PH-A2's file read above all).

### Task PH-A7: The SwiftUI twin's Platform page (claude1's folder) (size: M; tier: several files; opus, low)

**After** PH-A1 to PH-A3 (their values settled); claude1's word. **Files (claude1's):** `benchmarks/apple-swiftui/Sources/PlatformPage.swift` (new) and its strings, `OpenArgument.swift` (`--open platform`), the page tables and their `swift test` tests, the README.

**What it builds** (spec §9): `NWPathMonitor`, the document picker with a capped read, the notification authorization status, and a Live update card that posts, updates in place and removes one notification through `UNUserNotificationCenter` (the twin of spec §7.5's stand-in), the twins of the gallery's Platform and Live update cards. **Fails first:** `swift test` cases for the page's plain parts (the path's mapping to the three values, the capped read at and past the cap, the `--open platform` parsing, the page's rows against the gallery's card titles), which fail before the page exists. **Checks:** `swift test` and `scripts/build-apple.sh twin` and `twin-mac`; the comparison by hand recorded in PH-M1.

### Task PH-T2: The gallery's Live Activity on Test Lab iPhones (size: M; tier: several files; opus, low)

**After** PH-T1 and PH-A6. **Files:** `plugins/live-update/apple/lab/LiveActivityLab.swift` (the gallery's cases beside the probe's), `scripts/lab-live-activity.sh` (`--app gallery`, over the `.app` of `build-apple.sh ipa`) and its test, `benchmarks/results/apple/2026-12-NN-live-activity.md`, `benchmarks/README.md`.

**What it runs,** on the iPhone 16 Pro (18.3) and the iPhone SE (26.3), through the gallery's Live update card and the system's notification dialog: a start at each lock choice, the default first; "Advance" (the update in place); "End"; two live updates and "End all"; a start while Live Activities are refused is not reachable there and stays with the notification stand-in's tests. The probe app runs the same steps with direct ActivityKit calls in the same run, as the native twin of rule 17.

**What it records:** for each step what Notification Center and the home screen show, from the element tree and a screenshot, against spec §7.4's iPhone row: at `Hidden` the title and the progress, and not the text; nothing left after an end; the gallery's views beside the probe's. It is "built, not measured": no times. **Fails first:** the script's test for `--app gallery`; each check of the UI test fails against a build of the gallery with that step's rule broken (one recorded break: the `Hidden` text put back). **Done when:** every row of the table is checked on both phones, or named as not reachable with the reason.

### Task PH-D1: `framebind-plugin-https-desktop`, Linux (size: L; tier: design judgment; opus, medium, then xhigh review)

**Can start now:** it needs no new `platform` module (`framebind_plugin_https::platform` exists). **Files:** `plugins/https/desktop/` (new crate: `src/half.rs`, `src/engine/` (the blocking call over a `Transfer` seam, platform-free, tested on every host), `src/curl/` (Linux, the `unsafe` module of spec §3.5), `src/lab_anchor.rs` (behind `lab-anchor`: `CURLOPT_CAINFO_BLOB` trusting one certificate for one host and port, for the loopback tests), tests, `tests/loopback/` (ignored by default; a TLS server on the loopback with a throwaway certificate; the server, its script and the cases every half shares are `plugins/https/loopback/`), `tests/public_api.rs`, README, licences), the public-API record.

**What it builds** (spec §4.1): the load in `HttpsHalf::new`, in its four steps, with one outcome for the half's life: `SSLKEYLOGFILE` read before anything is loaded (set: code 7 for every call, libcurl never loaded), and again before each call's I/O; the two library names; without the thread-safe bit, no init while `/proc/self/task` lists more than one thread; `curl_global_init` once. Then the kept easy handles, the option table with libcurl's own `Accept`, form `Content-Type` and `Expect` removed, the error mapping, and the Apple half's checks of the hosts and the concurrency. `HttpsHalf::new`'s doc says that it belongs in the `app!` closure before the app starts a thread.

**Step 1 settles:** the curl pages the spec lists as not read (the write and header callbacks, `CURLOPT_EXPECT_100_TIMEOUT_MS`, the error codes), the oldest libcurl the options allow, whether GnuTLS reads `SSLKEYLOGFILE` at its own load, and whether a C-variadic `curl_easy_setopt` pointer from `dlsym` type-checks and calls right on both Linux targets (a test per option type: long, pointer, `curl_off_t`). **Fails first:** every `request-` and `reply-` vector through the engine with a fake transfer; every refusal before any I/O; the error table; the cap with a short write; a cancel through the progress callback; the load with a fake loader, thread count and environment (no library; a function missing; the variable set at the load refuses for good, and unsetting it changes nothing; the variable set after the load refuses each call while it is set, and calls work again once it is unset; no thread-safe bit with one thread and with two); the headers a request really sends, read by the loopback server: none of libcurl's own but `Host`, `Content-Length` and `Accept-Encoding`, and a body over 1 MiB with no wait for a 100; `free_spy` over the reply and the request copies; the loopback tests (status, kept headers, a body at and past the cap, a 3xx not followed, a 401 with its body, an untrusted certificate code 3 without `lab-anchor`). **Checks:** on instabox, which has `bun`, `openssl` and libcurl 8.14.1, `cargo test -p framebind-plugin-https-desktop` and `cargo test -p framebind-plugin-https-desktop --features lab-anchor --test loopback -- --ignored`; on this Mac the tests that build off Linux and step 4b's Linux clippy line; `check-target-deps.sh`.

### Task PH-D2: `framebind-plugin-https-desktop`, Windows (size: L; tier: design judgment; opus, medium, then xhigh review)

**After** PH-D1 (the crate and the engine). **Files:** `plugins/https/desktop/src/winhttp/` (the `unsafe` module), its tests, the crate's docs.

**What it builds** (spec §4.2): the async session with its session options, the options each request handle takes after `WinHttpOpenRequest` (features off, the logon policy, decompression only where the request names no `Accept-Encoding`), the request sequence over the engine's `Transfer` seam, the handle's context kept until `HANDLE_CLOSING`, cancel and deadline by closing the request handle, the error mapping. **Step 1 settles:** the minimum builds the option page leaves out (TLS 1.3 on 1809 above all), whether `bun` and `openssl` are on GitHub's Windows machine, and how `lab-anchor` trusts the loopback server's certificate on Windows (or that the loopback tests use a server certificate the test installs for the current user only and removes after; the choice recorded). **Fails first:** the error table and the option list as pure functions (every host); the loopback tests (ignored by default) on GitHub's Windows machine. **Checks:** step 4b's Windows lines with `-p framebind-plugin-https-desktop` on this Mac; the Windows tests through the public test repository (arranged with claude4).

### Task PH-D3: `framebind-plugin-connectivity-desktop` (size: M; tier: design judgment; opus, low)

**After** PH-1. **Files:** `plugins/connectivity/desktop/` (new crate: `src/half.rs`, `src/portal/` (Linux, safe: `zbus` with `internal_executor(false)` inside `zbus::block_on` on the thread that uses the connection, every wait racing a stop, as `framebind-linux/src/dbus/` does), `src/hint/` (Windows, the `unsafe` module), tests, public API, README, licences).

**What it builds** (spec §5.2, §5.3): `ConnectivityHalf::new()` (concurrency 1); on Linux `GetStatus` (version 2's three calls as fallback), the `changed` signal on `framebind-connectivity`, which a listen takes over when it finds it still alive, the strict decode, `MAX_STATUS_CALL_MS`; on Windows the three functions found with `GetProcAddress` (none: `Missing` and the half's `limit=connectivity_hint` reason in its docs), the level and cost mapping, the interface type of the default route.

**Fails first:** the portal values' mapping (each connectivity value, `available` false, a wrong type refused) and the hint mapping (each level and cost, the data-limit flags) as pure functions; the Linux half against a fake portal (Q13) for `state`, a `changed` signal, a stop during a wait, and listen, unlisten and listen at once (one thread, one connection); `unlisten` and `close` returning while the portal does not answer; no executor thread of `zbus`'s (`/proc/self/task`); the Windows lookup with a fake loader that lacks the functions; a Windows stop while a callback runs, on GitHub's Windows machine. **Checks:** instabox tests (`cargo test -p framebind-plugin-connectivity-desktop`); step 4b's lines on this Mac; the Windows read on GitHub's Windows machine.

### Task PH-D4L: `framebind-plugin-file-picker-desktop`, Linux (size: M; tier: design judgment; opus, low, then xhigh review)

**After** PH-2. **Files:** `plugins/file-picker/desktop/` (new crate: `src/half.rs`, `src/portal/` (Linux, safe), `src/mime/` (the bounded `globs2` reader), tests, public API, README, licences).

**What it builds** (spec §6.2): `FilePickerHalf::new()`; `OpenFile` with the request path subscribed first through a proxy that takes a signal from the portal's owner only; the filters as MIME types; a `cancel` that fires a stop, whose pool thread then sends `Request.Close()`; the URI's checks; a regular file only, opened without blocking; the shared capped read with the file's length as its hint; one connection per pick.

**Fails first:** the URI checks (`file://` only, no host, percent-decoding, a relative path, a NUL); a name that is not UTF-8, read and shown with U+FFFD; a FIFO, a device and a folder refused with code 2 without a wait; a `Response` with no URI and with two; one from another sender ignored; the `globs2` reader (bounds, a malformed line, weights); the half against a fake portal (success, cancel 1, other 2, a close during the wait, a `Close()` the portal never answers); `cancel` and `close` returning while the portal blocks. **Checks:** instabox tests under `dbus-run-session`; step 4b's Linux line.

### Task PH-D4W: `framebind-plugin-file-picker-desktop`, Windows (size: M; tier: design judgment; opus, low, then xhigh review)

**After** PH-D4L (the crate). **Files:** `plugins/file-picker/desktop/src/dialog/` (the `unsafe` module), its tests, the crate's docs.

**What it builds** (spec §6.3): the dialog in the pool thread's apartment with the five options, the owner window, the MIME-to-extension filters from the registry, the shared capped read. **Step 1 settles:** the registry keys and their bounds, and what Microsoft's pages say about an owner window of another thread.

**Fails first:** the filter mapping as a pure function (every host); a name with an unpaired surrogate, shown with U+FFFD, and its file read; a path that is not a regular file refused; the dialog's results through a fake shell seam (picked, cancelled, an error). **Checks:** step 4b's Windows lines with the crate; its machine tests on GitHub's Windows machine; by hand on the Windows PC when it exists, else recorded as not run: the dialog over the app's window, the window disabled while it shows and enabled after it (`WM_ENABLE` in the host), a dialog opened while the UI thread is busy, and a cancel, which leaves the dialog up. The crate's docs say that the Linux dialog leaves the app usable and the Windows one does not.

### Task PH-D5L: `framebind-plugin-live-update-desktop`, Linux (size: M; tier: design judgment; opus, low, then xhigh review)

**After** PH-3. **Files:** `plugins/live-update/desktop/` (new crate, not published: `src/half.rs`, `src/portal/` (Linux, safe), tests, README), Linux's line of the lock-screen docs in `plugins/live-update/rust/src/` (spec §7.4).

**What it builds** (spec §7.1, §7.4, §7.7): `LiveUpdateHalf::new()`; `AddNotification` and `RemoveNotification` under the four slot names; `keeps_off_lock_screen` false, the `hide-on-lock-screen` hint still set at `Hidden`; the sweep at the first call; outcome 1 with no portal; one connection from the first call to `close`, driven by the thread that calls.

**Fails first:** **what a `Hidden` post holds:** the dictionary of `AddNotification` has the title and the hint, and no `body`; the dictionaries of the other two values; the half against a fake portal (show, update, end, the sweep of four names, no portal, a portal that does not answer within `MAX_NOTIFY_CALL_MS`); an `end-all` behind a slow `show` leaves nothing at the fake portal; the removals at `close` within the bound while the portal blocks. **Checks:** instabox tests under `dbus-run-session`; step 4b's Linux line.

### Task PH-D5W: `framebind-plugin-live-update-desktop`, Windows (size: M; tier: design judgment; opus, low, then xhigh review)

**After** PH-D5L (the crate). **Files:** `plugins/live-update/desktop/src/tray/` (the `unsafe` module), its tests, the crate's docs, Windows' line of the lock-screen docs (spec §7.4).

**What it builds** (spec §7.1, §7.4, §7.6): the notification-area icon (a balloon on a first show, the tooltip after it, `NIM_DELETE` at the last end); the taskbar progress, its COM object made per call in an apartment of the calling thread, a failed `HRESULT` read as "no progress"; `keeps_off_lock_screen` true; both removed at `close` by `framebind-live-pace`.

**Fails first:** **what a `Hidden` post holds:** no `NIF_INFO` and empty `szInfo` and `szInfoTitle`, the title in `szTip`; the public form for `ShownUnlessUserHidesContent`; the cut of each text to its field at a character boundary; the calls' order with a fake shell seam (a first show raises a balloon, a later one does not, the last end and `close` delete the icon and clear the progress, each inside an apartment); `close` returning within its bound while the shell blocks. **Checks:** step 4b's Windows lines with the crate; its machine tests on GitHub's Windows machine; the run by hand recorded or "not run".

### Task PH-D6: `framebind-plugin-demo-desktop` (size: S; tier: several files; opus, low)

**After** PH-4. **Files:** `plugins/demo/desktop/` (new crate, not published: `src/linux.rs` (files under `/etc` and `/sys`, bounded reads), `src/registry/` (Windows, the `unsafe` module), tests, README).

**What it builds** (spec §8): `DemoHalf::new(app_version)`, the three values per platform, `Granted` for both access methods. **Fails first:** the `os-release` parse (quoted, unquoted, missing, a line past the bound) and the cut of each value; no `product_name` file (instabox has none) gives an empty model; the registry read's handling of a missing value with a fake reader. **Checks:** instabox tests; step 4b's lines with the crate.

### Task PH-D7: The desktop wiring (claude4's files) (size: M; tier: several files; opus, low)

**After** PH-D1 to PH-D6; claude4's word. **Files (claude4's):** `crates/framebind-windows/src/start/win32.rs`, `crates/framebind-linux/src/wayland/client.rs` (`ShellPlugins::None`, with a test each), `crates/framebind-gallery-desktop/` (the five halves; the HTTPS half allows the gallery's `MEASURE_HOST` only in a measure build), the bounded close wait (`framebind-host/src/plugin_halves/` and `driver/mod.rs`, by the owners the coordinator names) and its `docs/architecture.md` §2 entry.

**Fails first:** a call on a channel with no half answers `Missing` on each desktop host (the driver's fixture); a half whose `close` takes 100 ms has run it before the driver's close returns, and one that never returns is left after `MAX_HALF_CLOSE_WAIT_MS`. **Checks:** `.superpowers/sdd/on-box.sh framebind with_display scripts/build-desktop.sh linux --check` (exit 0, `presented=` and `ok check`, the counters at zero with the halves registered); `scripts/build-desktop.sh windows` (with Q17's yes it lints the five new crates too, and `scripts/build-desktop-test.sh` covers the list); claude4's Windows `--check` run.

### Task PH-X1: An app outside this repository, from the packages (size: M; tier: design judgment; opus, low)

**After** PH-A1, PH-A2, PH-D2, PH-D3 and PH-D4W (the five published crates); claude2's word for the SDK's files. **Files:** each published half crate's `Cargo.toml` (lane D's metadata, the licence files, `[package.metadata.framebind.apple]` where it needs a framework); claude2's: `crates/framebind-cli/src/apple/routes.rs` and its tests, `src/add/` (spec §13.3); the release plan's task X (through the coordinator). The outside app lives in a scratch folder and is deleted.

**What it does:**
1. **The packages.** `cargo package --list`, then `cargo package` with verification, for `framebind-plugin-https-desktop`, `-connectivity-apple`, `-connectivity-desktop`, `-file-picker-apple` and `-file-picker-desktop`: the `-apple` ones on this Mac, the `-desktop` ones on instabox, so each family's own code compiles from its package. A verified package builds the machine's target only, so the extracted packages are also checked with `cargo check --target` for `aarch64-apple-ios` and `x86_64-pc-windows-msvc`.
2. **The SDK's framework list** from the crates' manifests, a name of any other form refused.
3. **The app.** `framebind create` in the scratch folder, the crates taken from the packages through a directory source, as the release plan's task X does, with no path into this repository; one `platform_half` line per plugin and platform (spec §3.3). It builds and links for the Mac and Catalyst or the simulator (`framebind build mac`, `ios-sim`) and, on instabox, for Linux (`framebind build linux`, which waits for the SDK's desktop tasks; until they exist, `cargo build` of the app's desktop crate).

**Fails first:** the app's link on Apple before the SDK reads the table: undefined `nw_*` symbols and the `UTType` class, the error the task is for; the SDK's tests of the table (one crate, two crates with one name in common, no table, a name with a space, a name over 64 characters). It also shows whether an SDK app links without ImageIO and CoreGraphics, which the SDK's lists leave out (spec §2, fact 10). **Done when:** the app links on the three systems, and the release plan's exit test holds the same steps.

### Task PH-M1: Rule 17's checks and the "built, not measured" list (size: M; tier: several files; opus, low)

**After** PH-A6, PH-A7, PH-T2, PH-D7. **Files:** `benchmarks/results/apple/2026-12-NN-plugin-halves.md` and `benchmarks/results/desktop/2026-12-NN-plugin-halves.md` (new; dates when run), `benchmarks/README.md`, the release plan's "built, not measured" list (through the coordinator).

**What it records:** on Catalyst and the Mac, the gallery's Platform cards against the twin's page (connectivity in two network states, the picked file's name, type, size and byte sum, the authorization state) and the Live Updates notification by eye; on Linux (instabox) and Windows (GitHub's machine) the service tests of Q11: the portal's `GetStatus` and the hint read against the halves' answers, and libcurl's and WinHTTP's own request to the loopback server against the halves' (status, headers, body, time over 20 requests at 1 MiB and 32 MiB), and the resident memory and start time of the desktop gallery with and without the HTTPS half, which loads libcurl at every start; the iPhone Live Activity as PH-T2 recorded it, with no times, the desktop file dialogs and the desktop Live Updates stand-ins listed as "built, not measured", each with its reason.

### Task PH-R1: Records (size: M; tier: several files; opus, low)

**Lines of `docs/decisions.md` it edits** (found on 2026-12-24; the numbers move): 499 (the other users of `async-io`), 1994, 1998, 2016, 2386, 2433 ("plugin crates keep using core only"), 2434 (`ureq` on Linux), 2675, 2678 and 3555 (the published set, which grows by six crates).

**After** every other task. **Files:** the record edits of spec §12, each as an edit of an existing line (`docs/decisions.md` lines 1994, 1998, 2016, 2386, 2675 and 2678 as numbered on 2026-12-24; `docs/status.md:289` and the plugins' lines; `docs/roadmap.md` R-IOS-13 and R-DESK-6, and R-OFF-3, R-OFF-4 and R-OFF-9 where they name a platform; the desktop spec's question 30 line; the Apple release spec's question 6 line; the essentials platform plan's execution notes; `docs/desktop-parity.md` rows 110, 114, 422, 450 through claude4); `docs/architecture.md` §12's plugin paragraphs (each plugin's halves), §15's rows; `docs/host-contract.md` §12 (what a host answers with no half, after A3 and PH-D7); `docs/guides/writing-a-plugin.md` (a Rust half's crate for Apple and desktop); `docs/README.md`; `CHANGELOG.md`; `AGENTS.md` through the coordinator (the map rows, rule 9's list, rule 12's list, guideline 22's sentence, the public-API Commands row, step 4b's and the Apple clippy line's package lists). **Checks:** `scripts/check-doc-facts.sh` and its test; every sentence that says where a live update hides, read against spec §7.4's table and the halves' tests; every changed doc sentence checked against the code (guideline 62); then the whole "Verify a change" list once on the finished tree (steps 1 to 12, with 9a and 9b on this Mac and 9c on instabox), its failures reported as printed.

## Order and parallel work

| Task | What | Size | Tier | Model | Starts after | Waits for | Machine |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PH-0 | Half test driver | S | design | opus low | running | none | Mac |
| PH-1 | Connectivity `platform` | M | design | opus low | PH-0 (same agent) | none | Mac |
| PH-2 | File picker `platform` | L | design | opus low | PH-0 | none | Mac |
| PH-3 | Live Updates `platform`, the lock-screen promise | L | design | opus low, xhigh review | PH-0; PH-2 for `fuzz/` | E13-0 not running | Mac |
| PH-4 | Demo `platform` | M | several files | opus low | PH-0 | none | Mac |
| PH-T1 | Test Lab probe | M | design | opus low | now | none | Mac, Test Lab |
| PH-A1 | Connectivity, Apple | M | design | opus low | PH-1 | none | Mac, instabox (the off-Apple test) |
| PH-A2 | File picker, Apple | L | design | opus low, xhigh review | PH-2 | none | Mac |
| PH-A3 | Demo, Apple | S | several files | opus low | PH-4 | none | Mac |
| PH-A4 | Live Updates, Apple (Rust) | L | design | opus low, xhigh review | PH-3 | none | Mac |
| PH-A5 | Shim and widget extension | L | design | opus low, xhigh review | PH-A4's C interface, PH-T1 | Q16 if PH-T1 is refused | Mac |
| PH-A6 | Apple build and wiring | M | several files | opus low | PH-A1 to PH-A5 | claude1's word | Mac |
| PH-A7 | SwiftUI twin Platform page | M | several files | opus low | PH-A1 to PH-A3 | claude1's word | Mac |
| PH-T2 | The gallery's Live Activity on Test Lab | M | several files | opus low | PH-T1, PH-A6 | none | Mac, Test Lab |
| PH-D1 | HTTPS, Linux | L | design | opus medium, xhigh review | now | none | instabox |
| PH-D2 | HTTPS, Windows | L | design | opus medium, xhigh review | PH-D1 | none | Mac (clippy), GitHub Windows |
| PH-D3 | Connectivity, desktop | M | design | opus low | PH-1 | none | instabox, GitHub Windows |
| PH-D4L | File picker, Linux | M | design | opus low, xhigh review | PH-2 | none | instabox |
| PH-D4W | File picker, Windows | M | design | opus low, xhigh review | PH-D4L | none | Mac (clippy), GitHub Windows |
| PH-D5L | Live Updates, Linux | M | design | opus low, xhigh review | PH-3 | none | instabox |
| PH-D5W | Live Updates, Windows | M | design | opus low, xhigh review | PH-D5L | none | Mac (clippy), GitHub Windows |
| PH-D6 | Demo, desktop | S | several files | opus low | PH-4 | none | instabox |
| PH-D7 | Desktop wiring | M | several files | opus low | PH-D1 to PH-D6 | claude4's word; Q17 | instabox, GitHub Windows |
| PH-X1 | An app outside this repository | M | design | opus low | PH-A1, PH-A2, PH-D2, PH-D3, PH-D4W | claude2's word | Mac, instabox |
| PH-M1 | Rule 17 checks | M | several files | opus low | PH-A6, PH-A7, PH-T2, PH-D7 | none | Mac, instabox, GitHub Windows |
| PH-R1 | Records | M | several files | opus low | all | none | none |

**Can run now:** PH-0 with PH-1 (running), PH-T1 and PH-D1. PH-2 and PH-4 start when PH-0 is in; PH-3 when PH-0 is in and PH-2 has left `fuzz/`. They share no file but the ones the coordinator writes ("Shared files").

**Lanes inside the plan:**
- **Apple lane (this Mac, two build slots):** PH-T1 beside everything; PH-A1, PH-A2, PH-A3 and PH-A4 in parallel as their `platform` modules land, then PH-A5, then PH-A6 and PH-A7 in claude1's session or with its word, then PH-T2.
- **Desktop lane (instabox, one command at a time; GitHub's Windows machine):** PH-D1 then PH-D2; PH-D3, PH-D4L then PH-D4W, PH-D5L then PH-D5W, and PH-D6 in parallel as their `platform` modules land; then PH-D7 in claude4's session or with its word.
- **Closing:** PH-X1 once the five published crates exist, PH-M1, then PH-R1. Each task writes its own records as it goes (step 6); PH-R1 makes the shared-record edits.

**At most three to four agents at a time** across this plan and the other lanes (the maintainer's batch rule), and at most two builds at a time on this Mac.

**Task count:** 26 tasks (21 before fix round 1; PH-D4 and PH-D5 split by operating system, PH-T1, PH-T2 and PH-X1 added).

## Decided

The maintainer's answers are quoted; the rest are the coordinator's rulings of 2026-12-23 and 2026-12-24, each the plan's recommendation with the review's change where one is named.

- **Q1. Nine new crates, five of them published.** "Yes, all". One `-apple` and one `-desktop` crate per plugin (spec §3.1): `https-desktop`, `connectivity-apple`, `connectivity-desktop`, `file-picker-apple` and `file-picker-desktop` are published with 0.1.0; the Live Updates and demo halves are not, as their Rust halves are not.
- **Q2. The crates' dependencies (rule 3).** "Yes, all": new uses of locked crates, no new third-party crate. In the `-apple` crates `objc2`, `objc2-foundation` (features beyond the HTTPS Apple half's list: `NSFileCoordinator`, `NSProcessInfo`, `NSDictionary`, `NSEnumerator`, `NSSet`), `block2` and, on iOS, `objc2-ui-kit` (new features: `UIApplication`, `UIScene`, `UIWindowScene`, `UIWindow`, `UIViewController`, `UIView`, `UIDocumentPickerViewController`, `UIResponder`); in the `-desktop` crates `windows` 0.62.2 with the new features `Win32_Networking_WinHttp`, `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_NetworkManagement_IpHelper`, `Win32_NetworkManagement_Ndis`, `Win32_Networking_WinSock` and `Win32_System_Registry` beside the host's; in the Linux halves `zbus`, `futures-lite` and `async-io` with the host's features. AppKit, UniformTypeIdentifiers, UserNotifications and Network.framework are declared by hand. Any other feature comes back as its own ask.
- **Q3. The build edits (rule 4).** "Yes, all": the nine workspace members; the fuzz targets `file_picker_request` and `live_update_show`; `scripts/build-apple.sh` and its test (the frameworks `Network`, `UniformTypeIdentifiers` and `UserNotifications` on every gallery route; on `ipa` and `sim` the shim, the widget extension, `NSSupportsLiveActivities` and ActivityKit), in claude1's session; the SDK's Apple framework list (claude2). The review narrows it: `WidgetKit` and `SwiftUI` go into the extension alone, and ActivityKit is linked weakly.
- **Q4. Where the iPhone's Live Activity runs.** "we going to use firbase testlab": tasks PH-T1 (the probe) and PH-T2 (the gallery), spec §7.9.
- **Q5. A live update at `LockScreen::Hidden` where the system cannot hide it.** "Show it, document it" (2026-12-24), in place of the "redact" this plan recommended. On the iPhone, the Mac and Linux it is posted with its title, on a Live Activity also its progress, and nothing more; the Linux hint is still set; `ShownUnlessUserHidesContent` keeps its contract (the public form, no progress); the docs name the platforms where the default hides, Android and Windows (spec §7.4). PH-3 corrects the promise, and each half's task has a test of what a `Hidden` post holds.
- **Q6. Desktop notifications with no app identity.** The stand-ins: on Windows the notification area with the taskbar button's progress, toasts after packaging (P1); on Linux the portal as it is, with no `Registry.Register` call.
- **Q7. Connectivity on Windows 10 1809 to 1909:** `Missing` ("not known"), found at run time, and named in the release notes.
- **Q8. Cleanup at a desktop app's exit:** the desktop close path waits at most 500 ms (`MAX_HALF_CLOSE_WAIT_MS`) for the halves' `close`, a UI-thread wait listed in architecture §2; the Live Updates half's `close` waits at most `MAX_CLOSE_REMOVAL_MS` inside it; and the sweep of the four slot names at the next run's first call. The review's change: the names are slots, so the sweep is complete.
- **Q9. D-Bus:** each Linux half has its own session connection. The review's change: made with `internal_executor(false)` and driven by the thread that uses it (spec §3.4).
- **Q10. The window of a dialog, an icon or a progress bar:** on Windows the process's own visible top-level window; on Linux `""`.
- **Q11. Rule 17 on desktop:** connectivity and HTTPS tested against a direct call of the same OS API, with times for HTTPS (PH-M1); the file dialogs and the Live Updates stand-ins ship "built, not measured".
- **Q12. libcurl's environment:** code 7 while `SSLKEYLOGFILE` is set; the proxy variables stay in force. The review's change: the variable is read before libcurl is loaded, and set then it refuses every call for the half's life; each call reads it again and is refused while it is set.
- **Q13. The Linux portal alone:** no NetworkManager (the network kind reads `Other`) and no `org.freedesktop.Notifications`; the tests serve a fake portal under `dbus-run-session`.
- **Q14. When libcurl is loaded:** in `HttpsHalf::new`, inside the app's `app!` closure, so Ubuntu 22.04's 7.81.0 works. The review's change: a libcurl without the thread-safe bit is initialised only while the process has one thread, checked at run time; else the half answers `Missing`. Every start of an app that registers the half loads libcurl and the libraries it links (33 lines of `ldd`, about 21 MB of files on Debian 13).
- **Q15. A Mac or Catalyst live update while the app is in front:** the half sets the notification center's delegate when none is set. The review's changes: on the main thread; a response's completion handler called at once; the taps an app loses by it are in the crate's docs (spec §7.5).
- **The scope of "All"** (the review's I5). "The five first": `plugins/notifications` and `plugins/secure-store` get their Apple and desktop halves in their own plans, for 0.1.0 too.
- **The Live Updates engine's order** (the review's C1): concurrency 1 and arrival order, as the Kotlin half.

## Open questions

- **Q16. If Test Lab refuses the hand-built bundle:** not asked. PH-T1 showed on 2026-12-24 that the ad-hoc signature and the bundle built with Xcode 27 beta pass (spec §7.9); no signing identity, Apple account or other Xcode is needed.
- **Q17. `scripts/build-desktop.sh windows` and the new crates (rule 4).** The script lints a fixed list, `windows_crates` (`:47-49`), so a later change that breaks a half's Windows code passes it. Recommended yes: the five `-desktop` crates join the list and its test, in PH-D7, in claude4's session. Cost: a longer Windows lint. Until then each task runs step 4b's lines by hand.

## Edits for the coordinator

These follow from this plan and are not made by it:

1. **claude4** (spec §13.1): `ShellPlugins::None` in the two desktop hosts; the close wait; with Q17's yes, the list in `scripts/build-desktop.sh` and its test; the five halves in `framebind-gallery-desktop`; the records in claude4's files (`desktop-parity.md` rows 110, 114, 422, 450; the host plan's task D1, whose trait part is part A's and whose dialog halves are this plan's; the desktop spec's §15.1, §15.2 (question 30's Linux answer replaced), §15.4); the Windows machine runs of PH-D2, PH-D3, PH-D4W, PH-D5W and PH-M1.
2. **claude1** (spec §13.2): part A's A3 (`ShellPlugins::None` on Apple); `build-apple.sh` and its test (approved, Q3); the halves in `framebind-gallery-apple`; the SwiftUI twin's Platform page; the Apple release plan's AR16 notes and question 6's line.
3. **claude2** (spec §13.3): the SDK's Apple framework list, read from each half crate's manifest; `framebind add` for the `-apple` and `-desktop` crates; and a finding of this round, whatever comes of the halves: `IOS_FRAMEWORKS` and `MAC_FRAMEWORKS` (`crates/framebind-cli/src/apple/routes.rs:52-53`) name neither ImageIO nor CoreGraphics, which `scripts/build-apple.sh` links because the Rust library's image decoder calls them. PH-X1 shows whether an SDK app links without them.
4. **The release plan:** a lane row for this plan; task X's outside app gains the half crates (PH-X1's steps); the published set gains the five published crates (each after its Rust half crate in the upload order); the release notes' "built, not measured" list gains PH-M1's lines and Q7's Windows limit.
5. **`AGENTS.md`:** the map rows for the nine crates and the four `platform` modules; rule 9's list (spec §3.5); rule 12's list and the public-API Commands row (the five published crates); guideline 22's sentence on a plugin's half crate (it uses core, its plugin's Rust half crate and `framebind-text`); step 4b's and the Apple clippy line's package lists.
6. **`docs/decisions.md`** (past its line cap): the six line edits of spec §12, D-SEC-19's among them, by PH-R1.
7. **The essentials platform plan:** an execution note that its W3 and X10 rows' "Apple in 0.1.0" and "Desktop" cells and "Other platforms" are replaced by this plan.
8. **The essentials notifications plan (E13) and the storage plan:** each gains the Apple and desktop halves of its plugin, for 0.1.0 (spec §13.4), and drops "Android only on Apple in 0.1.0". E13-0 waits for PH-3, re-reads `plugins/live-update/`, and keeps platform names out of `LockScreen`'s doc in core; the default its notifications take from `Hidden` follows spec §7.4, and one of the two plugins owns the notification center's delegate.
9. **PH-1, which is running:** no rework. Its engine calls `start` and `stop` with no lock held and tests a stop that waits for a callback, as this plan now asks (read in the working tree on 2026-12-24).

## Execution notes

### Fix round 1 of the plan (2026-12-24, claude3)

- **Changed tasks among those that may be running:** PH-0 (its file list names the test in `plugins/https/apple` that its "Done when" always asked for), PH-1 (the lock rule and its test, which its code already has), PH-2 (the read goes straight into the reply's buffer, with a size hint), PH-4 (a listen takes over a tick thread that is still alive).
- **Checked with a tool in this round, no test run:** Test Lab's iPhones, versions and Xcode (`gcloud ... list`); a widget extension, an app with a weakly loaded ActivityKit and a UI test bundle, each built with `swiftc` from throwaway files and deleted; instabox's tools and libcurl's dependencies.

### What was done differently (2026-12-24 to 2026-12-26)

**The scope**

- **A tenth crate, `framebind-portal`, published with the five.** The three portal halves and the Linux host repeated the same connection code, so it has one place (rule 20). The Linux host sets the app id there and the half tells the portal (`Registry.Register`), where Q6 said no such call: GNOME Shell drops the notifications of a program it does not know. A Linux app installs a `.desktop` file for the same reason, and `build-desktop.sh linux` writes the gallery's. Cost: one more crate edge.
- **The host wiring was made by this plan,** not by the sessions "Edits for the coordinator" names: no other session worked on those files then, and the maintainer said yes (2026-12-25).
- **The Windows checks ran on GitHub's machines** (Windows Server 2022 and 2025), with the code copied to the public test repository on the maintainer's word. Windows 10 is not covered.
- **The end of a Windows session closes the halves too** (`WM_ENDSESSION`), which the plan left out: a killed app leaves its last title in the registry.
- **An ordinary desktop gallery registers four halves.** The HTTPS half needs an allowed host, so it is in a measure build only.
- **`build-apple.sh` refuses an app that holds a folder path of its builder,** added on the maintainer's word: a release library held 111 such lines.

**HTTPS**

- **On Linux every method but `GET` goes over HTTP/1.1 on a new connection that is closed after.** libcurl sends a request again when a kept connection is dead, and over HTTP/2 when the server asks for HTTP/1.1. Cost: no HTTP/2 and one TLS connection for each write.
- **The header `Expect` is refused on every platform,** Android included: a 417 makes a client send the body again.
- **`SSLKEYLOGFILE` is looked at when libcurl loads and at each call,** since GnuTLS reads it at the first secret.
- **On Windows a `GET` goes out once more on a new connection** when a kept one was closed with no answer. Windows Server 2025 reports that where Server 2022 sends the request again by itself. A probe of 40 runs on each showed no write sent twice, and no write has a second try.
- **On Windows an answer counts as the server's only when WinHTTP says that it is no proxy's,** and TLS is Windows' own secure defaults, else TLS 1.2, in place of a forced TLS 1.3.

**Connectivity and the file picker**

- **Windows has a second registration, for route changes:** the hint's callback does not fire when only the kind of network changes.
- **A file whose reported size is over the cap is refused before a byte is read,** as in the Kotlin half. Cost: a source that reports too much refuses a valid file.
- **On Apple a pick waits until the picker before it has left the screen,** at most 2 s, and one type the system does not know makes the picker offer every file, since a file the user cannot choose is worse than a longer list.
- **A stalled network read on Windows holds the pick** until it ends: a cancel does not reach it.

**Live Updates**

- **An end is owed until it is answered,** and sent again after growing waits, on Android too. The plan gave up after a few tries, which could leave a text on screen.
- **The engine enforces `stale_after_ms`** where the system does not, as the docs promise. On an iPhone stale content is hidden while the app does not run, from 2 minutes after the last update at the earliest: ActivityKit plans no shorter time.
- **The first live update of a run on an iPhone comes about 1 s late:** the half waits that long before it believes an empty list of activities. Four watched starts are too few to shorten a wait that serves privacy.
- **On Windows a balloon shows on Windows 11 only,** and holds the public title or the app's name. On Windows 10 a balloon stays in the Notification Center after its end. The icon's tooltip starts and ends with the program's name, since Windows keeps both in the registry.
- **On KDE Plasma every notification has low priority and the old one is removed before each show,** else a title stays in Plasma's history. Cost: each update pops up anew.
- **A Linux connection lasts while something may be on screen,** not until the close, and the thread `framebind-live-late` waits for a post that the portal answers late.
- **The SwiftUI twin's page has the four cards of the design and no more** ("Advance every second", "End all" and "Promotion settings" are left out): it is an ordinary app, not a second plugin.
