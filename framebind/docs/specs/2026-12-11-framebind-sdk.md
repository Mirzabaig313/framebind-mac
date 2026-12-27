# The Framebind SDK for 0.1.0: the `framebind` tool, the app template and the setup check (spec)

**Status:** written on 2026-12-11. Not approved, not built. A design: no crate, template, file outside this spec or registry entry exists for it. This spec is lane S of [`../plans/2026-12-11-first-public-release.md`](../plans/2026-12-11-first-public-release.md), which [D-OSS-18](../decisions.md#d-oss-18) put on the release's critical path ("framebind SDK like flutter", the maintainer, 2026-12-11).

**Decisions it follows:** [D-OSS-16](../decisions.md#d-oss-16) (the SDK is one product: framework crates, the Android host artifact, the Gradle plugin, the command-line tool, templates and samples, docs; one version; one install step; a setup check, `framebind doctor`; "the tool installs the pinned versions from their own hosts" in its Rejected line); [D-OSS-17](../decisions.md#d-oss-17) (0.1.0, Android only, on crates.io, Maven Central and the Gradle Plugin Portal); [D-OSS-18](../decisions.md#d-oss-18) (the SDK in 0.1.0; the published set; the plugin keeps AGP as `implementation`); [D-SCOPE-23](../decisions.md#d-scope-23) pillar 4 (one-step setup without configuration traps, sensible defaults, device-free tests, build-time checks); [D-PLUGIN-09](../decisions.md#d-plugin-09) (one manifest per app); D-API-12 (one version for every part). The brief also names "every D-PKG and D-DX entry": `decisions.md` holds none on 2026-12-11 (`grep -c 'D-PKG\|D-DX'` gives 0), so the package and tooling decisions in force are the roadmap rows R-PKG-2, R-PKG-3, R-PKG-7, R-PKG-9, R-PKG-10 and R-DX-4 and the D-OSS entries above.

**Inputs read:** `AGENTS.md` (pillar 4, the map, rules 3, 4, 7, 10, 16, guidelines 63, 74 to 77); `docs/roadmap.md` rows R-PKG-2, R-PKG-3, R-PKG-7, R-PKG-9, R-PKG-10, R-DX-4; `docs/guides/extending.md` §13; `docs/guides/building-an-app.md` §1; the release plan; `scripts/build-android.sh` and `scripts/build-android-test.sh`; `android/build-logic` (`FramebindAppPlugin`, `Executables`, `NdkVersionCheck`, `AndroidSettings`, `ManifestValidator`, `BuildRustLibraryTask`, `CheckPluginListTask`, `build.gradle.kts`); `android/gallery/framebind-app.properties`; `android/settings.gradle.kts`, `android/gradle/wrapper/`; `android/host/build.gradle.kts`; `plugins/*/android/build.gradle.kts`; `../mobile/` (`Cargo.toml`, `app/framebind-app.properties`, `app/android/**`, `crates/memento-app*`).

## 1. What other SDKs do, from their docs

Pages read on 2026-12-11. Quotation marks mark text checked against the page with `curl | grep`; the rest is paraphrase of the page. "Unchecked" marks what no page read here states.

### 1.1 Flutter

| Step | What the docs say | Source |
| --- | --- | --- |
| Install, editor route | The VS Code Flutter extension offers "Download SDK", clones the SDK into a chosen folder and offers "Add SDK to PATH"; then `flutter doctor` | [install/quick](https://docs.flutter.dev/install/quick) |
| Install, manual route | One prebuilt bundle per platform: a `.zip` for Windows, a `.zip` per processor for macOS (Apple Silicon or Intel, Intel deprecated), a `.tar.xz` for Linux. "download the latest bundle from the SDK archive", then extract it (to `~/develop` suggested), add its `bin` to `PATH`, then `flutter --version`, `dart --version`, `flutter doctor`. Git is a prerequisite. The page does not state the bundle's size or that it holds the Dart SDK (it puts `dart` on `PATH`; unchecked) | [install/manual](https://docs.flutter.dev/install/manual) |
| Android setup | Android Studio's SDK Manager: the API 36 platform, Build-Tools, Command-line Tools, Emulator, Platform-Tools, CMake, NDK (side by side); `flutter doctor --android-licenses` accepts the SDK licences; `flutter devices` lists a device or emulator; doctor reports problems under "Android toolchain" and under Android Studio | [platform-integration/android/setup](https://docs.flutter.dev/platform-integration/android/setup) |
| Commands | `doctor` (information about the installed tooling), `create`, `run`, `build <target>`, `pub` (packages), `upgrade`, `channel`, `devices`, `clean` | [reference/flutter-cli](https://docs.flutter.dev/reference/flutter-cli) |
| `create` | Makes the folder, bootstraps the project's file structure and fetches dependencies; `--empty` gives a minimal `main.dart`. The page lists neither the generated files nor `--org`, `--platforms` or `--template` (unchecked here) | [reference/create-new-app](https://docs.flutter.dev/reference/create-new-app) |
| `pub add` | Adds a dependency to `pubspec.yaml`; the lock file holds the resolved version. A package with platform code needs a full restart: "Hot reload and hot restart only update the Dart code" | [using-packages](https://docs.flutter.dev/packages-and-plugins/using-packages) |
| `upgrade`, channels | `flutter upgrade` gets the "most recent version of the Flutter SDK" on the current channel. Channels: stable (about every three months, the one for new users and releases), beta (monthly), main (not recommended). `flutter channel beta` then `flutter upgrade` switches; a specific version is a `git checkout` in the SDK folder | [release/upgrade](https://docs.flutter.dev/release/upgrade) |

What Flutter does that Framebind cannot copy: it ships its language runtime and tool as one bundle. A Framebind app is Rust, so Rust (rustup) is a prerequisite the developer installs from rustup.rs, and D-OSS-16 rejected a bundle carrying Rust and the NDK.

### 1.2 Rust mobile tools

| Tool | Install | Commands | Setup it needs | Source |
| --- | --- | --- | --- | --- |
| `cargo-mobile2` | `cargo install --git https://github.com/tauri-apps/cargo-mobile2` (the README gives the git form; a crates.io release not checked); `cargo mobile update` | `cargo mobile init` (template packs: bevy, bevy-demo, dioxus, egui, wgpu, winit, wry), `cargo android run` (build, install, run, follow the device log), `cargo android open` (Android Studio), the `cargo apple` twins | Android SDK and NDK; no doctor command (diagnostics listed as future work); maintained mainly for Tauri | [README](https://github.com/tauri-apps/cargo-mobile2) |
| Dioxus `dx` (0.7) | An install script (`curl ... install.sh`), `cargo binstall dioxus-cli --force` (prebuilt), or `cargo install dioxus-cli` (the page says up to 10 minutes) | `dx new` (templates), `dx serve`, `dx bundle`, `dx doctor` ("see if dx can properly understand your install"). `dx serve --platform android` and `dx bundle --platform android` come from a search summary of the 0.7 bundle guide, whose page returned 404 here: unchecked | rustup's four Android targets; Android Studio with the SDK, command-line tools, NDK and CMake; `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME` with the NDK version in the path, the emulator and platform-tools on `PATH` | [getting started](https://dioxuslabs.com/learn/0.7/getting_started/), [mobile guide](https://dioxuslabs.com/learn/0.7/guides/platforms/mobile), [CLI README 0.7.10](https://docs.rs/crate/dioxus-cli/0.7.10/source/README.md) |
| Tauri 2 CLI | npm (`@tauri-apps/cli`) or `cargo install tauri-cli --version "^2.0.0" --locked` | `tauri android init`, `android dev`, `android build` (APKs and AABs), `android run`; `tauri info` (the environment's versions and configuration) | `JAVA_HOME` (Android Studio's JBR), `ANDROID_HOME`, `NDK_HOME` set to whatever `ls $ANDROID_HOME/ndk` prints; SDK Platform, Platform-Tools, NDK, Build-Tools, Command-line Tools; four rustup targets | [prerequisites](https://v2.tauri.app/start/prerequisites/), [CLI reference](https://v2.tauri.app/reference/cli/) |
| `cargo-ndk` | `cargo binstall cargo-ndk` (prebuilt, suggested for CI) or `cargo install cargo-ndk` | `cargo ndk -t <abi> -o <jniLibs> build`: `-t` the targets (Android ABI names or triples), `-o` the output in the layout Android expects | Picks the most recent NDK in Android Studio's default folder; `ANDROID_NDK_HOME` overrides | [README](https://github.com/bbqsrc/cargo-ndk) |

### 1.3 What this means for Framebind

- **Install through Cargo is the Rust norm**, with prebuilt binaries (`cargo binstall`, an install script) added for speed. Every tool above that has a prebuilt route also keeps `cargo install`.
- **Every tool asks for the same environment by hand**: `JAVA_HOME`, `ANDROID_HOME`, an NDK variable, rustup targets, SDK packages through Android Studio. Only `dx doctor` and `flutter doctor` check it.
- **None pins the NDK.** `cargo-ndk` takes the newest NDK, Tauri's page sets `NDK_HOME` to whatever folder `ls` prints. Framebind pins one NDK (`FramebindAppPlugin.NDK_VERSION`, 30.0.16248370), and the plugin refuses another (`NdkVersionCheck`). A developer with a different NDK meets a build failure the other tools never raise; `doctor` must find it first and print the one `sdkmanager` line that fixes it. This is the trap pillar 4 names.
- **Run means build, install, start and follow the log** (`flutter run`, `cargo android run`).
- **Adding a package with native code needs a rebuild** in every tool; Flutter says so in its docs.

## 2. Framebind's SDK for 0.1.0

### 2.1 The parts and their one version

| Part | Where it comes from | Version |
| --- | --- | --- |
| Framework crates (`framebind-render`, `-layout`, `-text`, `-core`, `-widgets`, `-test`, `-look-glass`, `-host`, `-android`, `framebind-accesskit-android`) | crates.io (D-OSS-18's set) | 0.1.0 |
| Kotlin host `dev.framebind:host` | Maven Central | 0.1.0 |
| Gradle plugin `dev.framebind.app` | Gradle Plugin Portal and, since 2026-12-27, Maven Central | 0.1.0 |
| Command-line tool, crate `framebind-cli`, binary `framebind` (question 2) | crates.io | 0.1.0 |
| Samples | the public repository: the gallery (`crates/framebind-gallery`, `android/gallery`) and `examples/widget-pack`, as source to read and build; the tool installs none, and `create` writes the counter app of section 2.5 | the release's tag |
| App template | inside the tool's binary | the tool's version |
| Docs | the public repository (R-OSS-7) | the release's tag |

The tool takes its version from the workspace (`version.workspace = true`), and the template names every other part at exactly that version: `framebind-core = "=0.1.0"` and the other crates with `=`, `id("dev.framebind.app") version "0.1.0"`, `implementation("dev.framebind:host:0.1.0")`. The pins are exact because the Rust host (`framebind-android`) and the Kotlin host (`dev.framebind:host`) meet at 45 JNI functions, and the Gradle plugin checks one of them (`checkNativeLibrary` looks for `Java_dev_framebind_host_RustBridge_nativeCreate`): a `framebind-android` 0.1.1 beside a host 0.1.0 can build and then fail at start. Task S5 closes that at build time (the plugin compares the two). `framebind --version` prints the tool's version and its pins (section 2.6).

### 2.2 Install, per operating system

The install path for 0.1.0 (question 1):

1. Rust through rustup, from rustup.rs (the developer's step; the tool never runs a downloaded installer script).
2. `cargo install framebind-cli --version 0.1.0 --locked`. This is the one install step of D-OSS-16. With no third-party dependency (section 4.2) the build compiles one crate; its time is not measured here.
3. `framebind doctor`, then `framebind doctor --fix` for what it can install (section 2.4), and the printed steps for the rest (a JDK, the Android SDK's command-line tools, the licences).

| OS | 0.1.0 | Needs | Cost |
| --- | --- | --- | --- |
| macOS (Apple Silicon and Intel) | Supported | rustup, a JDK 17, the Android SDK command-line tools (Android Studio, or Homebrew's command-line tools package, whose name is unchecked; `sdkmanager --sdk_root` as `README.md` says) | Apple Silicon is the maintainer's machine (`arm64`), where the framework is built and run today; an Intel Mac is not run (unchecked) |
| Linux (x86_64) | Supported, proved by CI | the same | No Linux machine in this project; the public CI (lane K) runs the tool's tests and one `create` plus `build` on Linux. Until that run is green, Linux is stated as "built by CI, not run on a device" |
| Windows | Not in 0.1.0 (question 1) | | The Gradle plugin finds `cargo` and `cargo-ndk` by their Unix names only (`Executables`: "There is no cargo.exe lookup: the framework builds Android on macOS and Linux"); `gradlew.bat`, the `.exe` lookups and a Windows CI job are work of their own. WSL2 is not checked |

Prebuilt binaries on GitHub releases (and with them `cargo binstall framebind-cli`) need a release workflow per OS, checksums and, on macOS, signing and notarisation for Gatekeeper; they follow 0.1.0 (question 1). Rust is needed anyway to build an app, so `cargo install` asks for nothing more than the app does.

### 2.3 The commands of 0.1.0

`framebind <command> [options]`. Every command runs on macOS and Linux, prints fixed sentences that name files, keys, tools and versions, and quotes no value from a properties or Gradle file. The tool keeps no log file and sends nothing anywhere except through the tools it runs. A tool's own output (cargo's compiler errors, Gradle's failures, the plugin's `FailureMessage`s) streams to the terminal unchanged, as guideline 76 requires for `cargo ndk build`, since those errors are what the developer needs. `-v` prints each command line before it runs.

**Exit codes** (every command): 0 done; 1 a step failed (a tool it ran exited with an error, the APK check failed, the install or launch failed); 2 setup (a required tool, file or version is missing or wrong, the folder is not a Framebind app, the project's Framebind version differs from the tool's); 64 bad arguments (as `build-apple.sh`; `build-android.sh` uses 2 for both, which the tool splits so a script can tell a typo from a missing tool).

**Finding the app.** `build`, `run` and `add` walk up from the current folder to the first `framebind-app.properties` and read four keys, as `build-android.sh` does: `app.android.project`, `app.android.module` (default `:app`), `app.rust.workspace`, `app.android.id`. The plugin reads and checks the whole file at build time; the tool reads only what it needs before Gradle runs. Not found: exit 2, "no framebind-app.properties in this folder or above; run framebind create <folder> to start an app".

**Version check.** `build`, `run` and `add` read the project's Framebind version once the lock exists and its crates are fetched (`cargo pkgid` needs both, the Cargo book's `cargo-pkgid` page; its `url#name@version` output gives the version), with `cargo pkgid framebind-android` in the app's workspace and the plugin's version on the `id("dev.framebind.app")` line of `android/build.gradle.kts`. A version other than the tool's: exit 2, "this app uses Framebind <v>; this tool is <w>: install the matching tool with cargo install framebind-cli --version <v> --locked". Before 1.0 a minor version may break the API (D-API-12), so the tool never drives an app of another version.

#### `framebind doctor [--fix] [--offline]`

Checks the machine (and, inside an app's folder, the app). Section 2.4 lists every check. Prints one line per check, `ok`, `warn` or `fail`, with what it found, and under each `fail` the fix as a command or a step. Exit 0 when no check fails (warnings allowed), 2 otherwise. `--offline` skips the registry checks. `--fix` prints the commands it is about to run (only the three kinds in section 2.4), asks once (`y` to run), runs them in order, then runs the checks again; it never accepts a licence for the developer and never installs a JDK or the SDK's command-line tools (question 3).

Calls: `rustup`, `cargo`, `cargo ndk --version`, `java -version`, `adb devices`, `adb -s <serial> shell getprop ...`, `curl --head` (registry checks), and with `--fix`: `rustup toolchain install`, `rustup target add`, `cargo install cargo-ndk`, `sdkmanager`.

#### `framebind create <folder> [--id <application id>] [--name <label>] [--offline]`

Writes a new app from the template (section 2.5) into `<folder>`, which must not exist or be empty (exit 2 otherwise; there is no `--force`). The crate name is the folder's last part (`[a-z][a-z0-9_-]{0,39}`, not starting with `framebind`, the framework's prefix: rule 10); the library is `<crate>-android`. `--id` defaults to `com.example.<crate with - as _>`, and `create` prints that a store refuses `com.example` ids; an id is checked with the plugin's own rule (the `bad-id.properties` fixture of `android/build-logic` is read by the tool's test too), and an id in `dev.framebind` (the framework's) or equal to a reserved first-party id is refused. Each id segment that is a Kotlin or Java keyword is refused, since the id is also the Kotlin package. `--name` (default: the crate name) is the launcher label written to `strings.xml`; it is 1 to 50 printable characters with no `<`, `>`, `&`, quote or backslash and no leading `@` or `?`, so it needs no XML escaping.

After writing: `chmod +x android/gradlew`, then `cargo generate-lockfile` in the new workspace, which fetches the crates.io index and writes `Cargo.lock` (the Gradle plugin runs cargo with `--locked --offline` and fails without a lock). With `--offline` the lock is left for the first `build`. Then it prints the next steps: `cd <folder>`, `framebind doctor`, `framebind run`. It does not run `git init`.

Exit 0 written; 64 a refused name, id or label (a bad argument); 2 the folder exists and is not empty; 1 `cargo generate-lockfile` failed (the files stay, and the message says `framebind build` makes the lock).

#### `framebind build [debug|release] [--abi arm64-v8a|x86_64|all|device] [--allow-screenshots] [-- <Gradle arguments>]`

Builds the APK, as `build-android.sh` does for an app root:

1. Find the app. Resolve the SDK: `sdk.dir` from the Gradle root's `local.properties` (that one key; no other line of the file is read), else `ANDROID_HOME`; none: exit 2 with the fix.
2. The ABIs: one of `arm64-v8a` (default), `x86_64`, both, or `device` (the one attached device's `ro.product.cpu.abi`; not one device: exit 2).
3. No `Cargo.lock`: `cargo generate-lockfile`. Then `cargo fetch --locked` in the workspace (the build's cargo runs are offline), then the version check (above).
4. `<root>/gradlew [-Pframebind.allowScreenshots=true] -Pframebind.abis=<list> <arguments after --> assembleDebug|assembleRelease`, run in `<root>` (P4), with the app's own wrapper; the order of the `-P` options is the script's and does not matter to Gradle (amended 2026-12-12, S3a's review). Everything the plugin checks (the manifest, the merged and final manifests, permissions, the plugin list, the JNI entry point, 16 KB `LOAD` segments, the NDK version) runs in this step and fails it with the plugin's own message.
5. `zipalign -c -P 16 -v 4 <apk>` from `build-tools/36.0.0` (the APK's own 16 KB alignment, as the script checks), then print `APK: <path>`.

There is no lock folder: `build-android.sh` holds one because every root compiles the included `build-logic`, and an app on the published plugin compiles nothing of it. The arguments after `--` reach Gradle unchanged (`--offline`, `--stacktrace`, `--init-script <file>`); the exit test uses the last (section 6, task S6).

#### `framebind run [debug|release] [--device <serial>]`

Build, install, start and follow the log, as `flutter run` and `cargo android run` do:

1. The device: `--device`, else `ANDROID_SERIAL`, else the one device `adb devices` lists in state `device` (none or several: exit 2, naming `--device`; `unauthorized`: exit 2, "allow USB debugging on the device"). `adb` is `$ANDROID_HOME/platform-tools/adb`, else the first absolute `PATH` entry that has it.
2. `build` for that device's ABI (`adb -s <serial> shell getprop ro.product.cpu.abi`), so several attached devices are no error once one is chosen.
3. `adb -s <serial> install -r <apk>` (a phone may ask on its screen to confirm; the tool prints that line before it waits).
4. The launcher activity from `adb shell cmd package resolve-activity --brief -c android.intent.category.LAUNCHER <id>` (the plugin allows exactly one launcher, so the answer is unique; the command's output form is unchecked), then `adb shell am start -n <component>`.
5. The app's process id from `adb shell pidof <id>` (`ps -A -o PID,NAME` where `pidof` is missing), tried up to 20 times, 250 ms apart, after `am start`; then `adb logcat --pid=<pid> -s Framebind` until Ctrl-C (`logcat --pid` does not end when the process does, so the log stays open after the app exits or crashes; amended 2026-12-18, S3b's review). The framework writes no user text to that tag (rule 7); what an app writes under its own tags is not shown.

It never taps, swipes or changes a device setting. No hot reload (section 5).

#### `framebind add <crate> [cargo add options]` and `framebind add --plugin <folder>`

A Rust package (a widget or logic crate from crates.io, a git URL or a path): `cargo add <crate> [options]` in the app's views crate (`crates/<app>`, the crate `create` named after the folder; `add` makes the lock first, as `build` step 3 does, when there is none), so Cargo writes the dependency and the lock. If the build later finds a plugin crate in the tree with no manifest entry, `checkPluginList` fails naming it; the tool's message after `add` says to use `--plugin` for a plugin package.

A plugin package (a Rust crate and a Kotlin Gradle module) from a local folder, laid out as `plugins/demo` is (`<folder>/rust/`, `<folder>/android/`), with a descriptor `<folder>/framebind-plugin.properties` (question 5):

```properties
plugin.crate = star-rating
plugin.rust = rust
plugin.android = android
plugin.class = org.example.starrating.StarRatingPlugin
```

`add --plugin` then:

1. `cargo add --path <folder>/rust` in the views crate.
2. In `android/settings.gradle.kts`, between the template's `// framebind add: plugins begin` and `end` lines, `include(":plugin-<crate>")` and its `projectDir`; in `android/app/build.gradle.kts`, between the same markers, `implementation(project(":plugin-<crate>"))`. The tool rewrites only the text between its markers; markers missing: exit 2, naming the file.
3. In `framebind-app.properties`, `plugin.<crate>.module = :plugin-<crate>` and `plugin.<crate>.class = <class>` (the keys `ManifestValidator.checkPlugin` accepts: a Gradle project path and a top-level class).
4. Rewrites `FramebindPlugins.kt`, a file the template marks as the tool's (`// Written by framebind add; edit with framebind add.`), whose list `MainActivity` passes as its `plugins`.
5. Writes no `permission.*` key. The build's `checkPermissions<Variant>` names each permission the plugin's manifest requests; the tool prints that the developer reviews and adds each, since that file change is the review point the plugin's check exists for (the comment in `android/gallery/framebind-app.properties`).

Limit at 0.1.0: the plugin's Kotlin half must depend on the host by coordinates (`api("dev.framebind:host:0.1.0")`). The framework's own plugins (`plugins/demo`, `plugins/live-update`) depend on `project(":host")` and are not published (D-OSS-18), so they are not addable from outside at 0.1.0. A plugin's own JVM tests use `:host`'s test fixtures (`testFixtures(project(":host"))`); whether lane E's publication carries the test-fixtures variant for an outside plugin is unchecked and goes to lane E.

### 2.4 `doctor`'s checks

Each lookup mirrors the Gradle plugin's, so `doctor` passing means the plugin finds the same tools: `cargo` from the absolute `PATH` entries, then `~/.cargo/bin` (`Executables.cargo`); `cargo-ndk` in `cargo`'s folder (`Executables.cargoNdk`); the NDK at exactly `NDK_VERSION`; `RUSTUP_AUTO_INSTALL=0` on every `cargo` and `rustup` probe, as the plugin sets for its runs, so a probe never downloads a toolchain.

| Check | How | Fails when | Fix it prints | `--fix` runs it |
| --- | --- | --- | --- | --- |
| rustup | `rustup --version` | not found | "Install Rust from https://rustup.rs, then open a new terminal" | no |
| Rust toolchain | `rustup toolchain list`; the app's `rust-toolchain.toml` channel inside an app, else the tool's pin (1.100.0) | missing | `rustup toolchain install 1.100.0` | yes |
| Android targets | `rustup target list --installed --toolchain 1.100.0` | `aarch64-linux-android` or `x86_64-linux-android` missing | `rustup target add --toolchain 1.100.0 aarch64-linux-android x86_64-linux-android` | yes |
| cargo | the plugin's lookup | not found | "cargo is not in PATH or ~/.cargo/bin: open a new terminal after installing Rust" | no |
| cargo-ndk | in cargo's folder; `cargo ndk --version` (output form unchecked) | missing or not 4.1.2 | `cargo install cargo-ndk --version 4.1.2 --locked` | yes |
| JDK | `JAVA_HOME/bin/java`, else `java` on `PATH`; `java -version` major | missing, or major below 17 | per OS: macOS `brew install openjdk@17` and `JAVA_HOME`; Linux the distribution's OpenJDK 17 package; or Android Studio's bundled JBR folder | no |
| Android SDK | `sdk.dir` (inside an app), else `ANDROID_HOME`; the folder exists | unset or no folder | per OS: the default folder (`~/Library/Android/sdk`, `~/Android/Sdk`) and the `export ANDROID_HOME=...` line | no |
| SDK command-line tools | `<sdk>/cmdline-tools/latest/bin/sdkmanager` | missing (a warning unless a fix needs it) | "Install the Android SDK Command-line Tools (Android Studio's SDK Manager, or the command-line tools zip)" | no |
| SDK packages | each folder's `source.properties` `Pkg.Revision` (read with and without spaces around `=`: the NDK's file has them, build-tools' has not, on this Mac's SDK): `platforms/android-36`, `build-tools/36.0.0`, `platform-tools`, `ndk/30.0.16248370` | a folder missing or another revision | `sdkmanager --sdk_root=<sdk> "platforms;android-36" "build-tools;36.0.0" "platform-tools" "ndk;30.0.16248370"` (only the missing ones) | yes |
| SDK licences | `<sdk>/licenses/android-sdk-license` exists | missing | `sdkmanager --sdk_root=<sdk> --licenses` (the developer reads and accepts) | no |
| Device | `adb devices`; for each `device`: `getprop ro.product.cpu.abi` and `ro.build.version.sdk` | none (a warning: only `run` needs one), `unauthorized`, an ABI other than `arm64-v8a` or `x86_64`, API below 30 (the template's `minSdk`) | "Connect a phone with USB debugging on, or start an x86_64 emulator image of API 30 or later"; "Allow USB debugging on the device" | no |
| Registries | `curl --head --fail --max-time 10`: the crates.io sparse index entry of `framebind-core`, the host's POM on Maven Central, the plugin marker's POM on the Plugin Portal, at the tool's version (the three URL forms are unchecked; the exit test cannot check them, since nothing is published then) | not reachable (a warning: a proxy or offline machine) | "Gradle and Cargo need to reach <host>; check the proxy settings of both" | no |
| The app (inside one) | the version check of section 2.3; the four manifest keys; `android/gradlew` executable | a mismatch or a missing file | the matching `cargo install` line, or the key at fault | no |

The SDK layout these rows read (`cmdline-tools/latest/bin`, `licenses/android-sdk-license`, `source.properties`) is the one of this Mac's SDK on 2026-12-11; a Linux SDK's is unchecked. Not checked: whether the device has Vulkan 1.1 (the template's manifest requires it, so the Play Store filters; a sideloaded install on a phone without it fails at start; a `pm has-feature` probe is unchecked and left out), disk space, and the Gradle distribution (the wrapper downloads and checks it against `distributionSha256Sum`).

### 2.5 The template

`framebind create hello` writes:

```
hello/
  Cargo.toml                 workspace: the two crates; [profile.android-dev] and [profile.release] copied
                             from framebind/Cargo.toml (the plugin builds debug variants with
                             --profile android-dev, and profiles apply from the root workspace only)
  rust-toolchain.toml        channel 1.100.0, targets aarch64-linux-android and x86_64-linux-android
  framebind-app.properties   app.android.id, app.android.project = android, app.android.module = :app,
                             app.rust.workspace = ., app.rust.crate = hello-android,
                             app.allow-screenshots = false; no plugin, no permission
  README.md, .gitignore      the commands; target/, android/build/, android/.gradle/, local.properties
  crates/hello/              the views: Cargo.toml (framebind-core, framebind-widgets at =0.1.0;
                             dev: framebind-test), src/lib.rs (#![forbid(unsafe_code)], pub fn app()),
                             src/tests.rs
  crates/hello-android/      Cargo.toml (cdylib hello_android; framebind-android =0.1.0, hello),
                             src/lib.rs (the one app! line), build.rs (-Wl,--no-undefined on Android)
  android/                   the app's own Gradle root
    settings.gradle.kts      pluginManagement { repositories { google() for Google's groups; mavenCentral();
                             gradlePluginPortal() } },
                             dependencyResolutionManagement (FAIL_ON_PROJECT_REPOS; google(), mavenCentral()),
                             include(":app"), the plugin markers of framebind add
    build.gradle.kts         plugins { id("dev.framebind.app") version "0.1.0" apply false }
    gradle.properties        org.gradle.jvmargs, kotlin.code.style (as mobile/app/android)
    gradlew, gradle/wrapper/ gradle-wrapper.jar and gradle-wrapper.properties (9.9.0 with its
                             distributionSha256Sum), copied from framebind/android (question 4)
    app/build.gradle.kts     id("dev.framebind.app"); framebindApp { manifest.set(file("../../framebind-app.properties")) };
                             namespace from the id, compileSdk 36, minSdk 30, targetSdk 36, the
                             framebindMemtag placeholder (sync in debug, async in release), release
                             minified and signed with the debug key (a comment says a store build
                             needs the developer's own signing; R-APP-4), Java 17;
                             implementation("dev.framebind:host:0.1.0"), testImplementation junit 4.13.2,
                             the dependency markers of framebind add
    app/proguard-rules.pro   empty but for the comment that the host ships its keep rule
    app/src/main/AndroidManifest.xml   mobile/app's: the Vulkan 1.1 feature, allowBackup false,
                             dataExtractionRules, memtagMode, usesCleartextTraffic false, the activity
                             with hardwareAccelerated false and the configChanges the host needs
    app/src/main/res/        strings.xml (the label), themes.xml, xml/data_extraction_rules.xml
    app/src/main/java/<id path>/MainActivity.kt, FramebindPlugins.kt
```

The first screen is a counter: a large title with the app's name, a text bound to a `Signal<u32>`, and a button "Add one", in the default look. The test in `crates/hello/src/tests.rs` builds the root with `framebind_test::TestApp::new`, taps the button found with `Finder::label("Add one")`, and reads the new count from the accessibility tree (`TestApp::shows`); it runs with `cargo test` on the development machine, no device. The test file stands in its own file, as rule 18 asks of the framework, so the template shows the framework's own layout.

Every security default of the gallery and the first-party app holds: `FLAG_SECURE` on (`allowScreenshots` from `BuildConfig`, `app.allow-screenshots = false`), memory tagging, no backup, no clear text, the `ZeroOnFree` allocator through `app!`. The template has no `[patch]` section: from 0.1.0 `framebind-android` depends on `framebind-accesskit-android` (lane F), so an app needs no patch entry (the exit test proves it).

The template's Gradle root has no `verification-metadata.xml`: the checksums of the published host and plugin exist only once they are published. Such a file for generated apps follows 0.1.0 (section 5).

### 2.6 Keeping versions and pins in step

The tool holds one table of pins in `src/pins.rs`: Rust 1.100.0 and the two Android targets, NDK 30.0.16248370, cargo-ndk 4.1.2, build-tools 36.0.0, platform 36, `minSdk` 30, JDK 17, Gradle 9.9.0, AGP 9.5.1 (printed by `--version` only), and the framework version. Each also lives in a file of the framework, so a drift test (`tests/pins.rs`, task S1) reads each source and fails naming the file when they differ: `rust-toolchain.toml`; `FramebindAppPlugin.NDK_VERSION`; the `cargo install cargo-ndk --locked --version 4.1.2` line in `Executables.java`; `zipalign="$sdk_dir/build-tools/36.0.0/zipalign"` in `build-android.sh`; `compileSdk` and `minSdk` in `android/host/build.gradle.kts`; `distributionUrl` in `android/gradle/wrapper/gradle-wrapper.properties`; AGP's line in `android/build-logic/build.gradle.kts`; `[workspace.package] version`; and the plugin and host version source lane E creates. The same test compares the template's profiles with `framebind/Cargo.toml`'s and the template's wrapper files byte for byte with `android/gradle/wrapper/`. These files are not part of the published crate, so the test runs in the repository (and in CI), not from the crate's tarball, as the release plan already accepts for other tests (section 2.2 there).

Upgrades at 0.1.0 are by hand: install the new tool, then change the one version in the app's files (the `=` pins, the plugin line, the host line). `framebind upgrade` and channels follow (section 5).

## 3. What exists to reuse

| Command | Existing code | Moves into the tool | Stays where it is |
| --- | --- | --- | --- |
| `build` | `scripts/build-android.sh`: `manifest_value`, the SDK lookup (`sdk.dir`, then `ANDROID_HOME`), the ABI choice with `device`, `cargo fetch --locked`, the `gradlew -p` call with `-Pframebind.abis` and `-Pframebind.allowScreenshots`, the zipalign check, the APK path | All of these, in Rust | The script, for the gallery and the framework's own roots (they include `build-logic` and need its lock folder), until task S6's fold (section 6) |
| `build`, in Gradle | `FramebindAppPlugin` and its tasks: manifest checks, merged and final manifest rules, permissions, the plugin list against `cargo metadata`, `cargo ndk` with `--locked --offline` and the `android-dev` profile, the JNI entry point, 16 KB `LOAD` segments, the NDK version, ABI filters, generated plugin metadata tests | Nothing: every check stays in Gradle, so a plain `./gradlew assembleDebug` checks as much as `framebind build` | All |
| `doctor` | `Executables` (where `cargo` and `cargo-ndk` are looked up, `RUSTUP_AUTO_INSTALL=0`), `NdkVersionCheck`, `AndroidSettings` (ABIs), `README.md`'s toolchain list | The same lookups, ported to Rust and named in its comments; the pins (section 2.6) | The plugin's own lookups and failures |
| `run` | `build-android.sh --abi device` (one device, `getprop ro.product.cpu.abi`); `measure.sh`'s device rule (`ANDROID_SERIAL`, else exactly one device) | The device choice, install and launch | `measure.sh` and `compare.sh`, gallery tools that tap and swipe |
| `create` | `building-an-app.md` §1.6 (an app in a folder of its own), `mobile/` (`app/framebind-app.properties`, `app/android/**`, the two crates, the profiles), `crates/framebind-gallery-android/build.rs` | The files, as the template | The guide, which then describes what `create` writes |
| `add` | `extending.md` §13.2 steps 1, 3 and 4 by hand; `ManifestValidator.checkPlugin` (the key forms) | The edits of steps 1, 3 and 4 | The checks: `checkPluginList`, `checkPermissions`, the generated metadata tests |

## 4. Where it lives

### 4.1 The crate

`crates/framebind-cli` in the framework's workspace: package `framebind-cli`, `[[bin]] name = "framebind"`, `#![forbid(unsafe_code)]`, `version`, `edition`, `rust-version` and `license` from the workspace, and lane D's publish metadata. Modules, each one subject (guideline 60): `main.rs` (arguments, exit codes), `pins.rs`, `project.rs` (finding the app, the properties reader), `system.rs` (the port: run a tool, read a variable, read a file), `doctor/`, `create/` (its templates in `create/templates/`, read by `include_str!` and `include_bytes!`), `apk.rs` (the `build` command; a module named `build.rs` reads as a build script), `run.rs`, `add.rs`, `device.rs`. The templates are embedded because `cargo install` installs the binary only, no data files.

It is not a framework crate in rule 22's graph: it depends on no `framebind-*` crate and none depends on it, so it adds no edge. It goes in the release plan's published set as an amendment to D-OSS-18 (question 2), and publishes last, after the crates, the host and the plugin are live, since `create`'s output names them.

### 4.2 Dependencies (rule 3)

None, at runtime or for tests. What each need is met by:

- Arguments: a hand-written parser (five commands, under twenty options).
- TOML: never parsed. Versions come from `cargo pkgid`; a dependency is added with `cargo add`; the template is plain text with placeholders.
- Properties: a reader of `key = value` lines that refuses a continuation line and keeps the last value of a key, read against the Gradle plugin's fixtures in `android/build-logic/src/test/resources/manifests/` so both readers agree.
- JSON: never parsed (no `cargo metadata` in the tool; the plugin reads it).
- HTTPS: the system `curl` for the registry checks only; without `curl` they print "not checked".
- Temporary folders in tests: `std::env::temp_dir()` with a unique name, removed by a drop guard.

`toml_edit` and `toml_parser` are in the lock (through `proc-macro-crate`, a build-time crate) and would make a TOML-based plugin descriptor possible; question 5 recommends the properties form instead, so the tool keeps no dependency.

### 4.3 Tests without a device

- **Unit tests** through the `System` port with a fake that records each command and answers from a table: the argument parser and every exit code; `doctor`'s checks against fake SDK trees (folders and `source.properties` files written in a temporary folder) and fake tool answers, one test per `fail` row of section 2.4 that asserts the fix line; `create`'s rendering (the file list, no placeholder left, the id and label rules with their negative cases, the reserved prefixes); `add`'s rewrites of the marked blocks and the properties lines, with a missing marker refused; `build`'s and `run`'s command sequence (the Gradle line, the ABI from a fake device, one device rule, `ANDROID_SERIAL`).
- **Stub-tool tests** (Unix): a folder of shell stubs for `cargo`, `gradlew`, `zipalign`, `adb`, `rustup`, `java`, `sdkmanager` that log their arguments and exit with a status the test sets, on a `PATH` the test controls, as `scripts/build-android-test.sh` does; they run the real binary end to end.
- **The drift test** of section 2.6.
- **The template builds** (`#[ignore]`, run by "Verify a change" when the template changes, and by CI): `create` into a temporary folder, then `cargo test` and `cargo ndk -t arm64-v8a build` of the generated workspace against the framework's crates from this repository through `--config 'patch.crates-io.<crate>.path="..."'` arguments (whether `[patch]` given through `--config` works for every crate here is unchecked; a `.cargo/config.toml` in the temporary folder's parent is the fallback). The Gradle half is proved by the exit test (task S6), since it needs lane E's local Maven repository.

Nothing in these tests calls `adb` against a device, reaches the network or writes outside its temporary folder.

### 4.4 Checks a change runs

"Verify a change" steps 1 to 7a cover the crate as a workspace member (fmt, clippy, the function limits, tests, docs, `cargo deny`, the size check). New: the ignored template test when `crates/framebind-cli/src/create/templates/` changes. The `AGENTS.md` Commands table and map gain one row each in task S6.

## 5. Scope: 0.1.0 and later

**In 0.1.0** (the smallest SDK that meets D-OSS-16 and makes `create` then `run` work for a new developer on macOS or Linux): the crate and binary; `doctor` with `--fix` for the rustup toolchain and targets, cargo-ndk and the SDK packages; `create` with the one app template; `build`; `run`; `add` for Rust packages and for local plugin packages; the Gradle plugin's version tie (task S5); the docs.

**Later**, each with its reason:

| Item | Why it waits |
| --- | --- |
| Prebuilt binaries, `cargo binstall`, an install script | A release workflow per OS, signing and notarisation; `cargo install` works wherever an app builds (question 1) |
| Windows | The plugin's tool lookup is Unix only (question 1) |
| `framebind upgrade`, channels (stable, beta) | One version exists at 0.1.0; upgrading is changing one version in four places by hand (section 2.6) |
| iOS (`create` with an Apple shell, `run` on a simulator) | The release is Android only (D-OSS-17); the Apple host is not published |
| Hot reload and fast restart (R-DX-4) | After a feasibility spike, on the roadmap after R-PKG-3 |
| The plugin generator (R-PKG-7) and `create --template plugin` | Not needed to create and run an app; the generator waits for the 1d and 3 plugins (roadmap §5) |
| Adding the framework's own plugins and published plugins | They are unpublished at 0.1.0 and name `project(":host")` (section 2.3) |
| `verification-metadata.xml` in the template | The checksums of the published host and plugin exist only after publishing; a 0.1.x adds it from them |
| `framebind devices`, `clean`, `test`, `doctor -v` | Conveniences over `adb devices`, `cargo clean` and `cargo test` |
| The zipalign check inside the Gradle plugin | So that a plain `./gradlew assembleRelease` checks the APK too; a plugin change of its own |
| An app bundle (AAB) and store signing (R-APP-4) | Not built in the framework today |
| `build-android.sh` calls `framebind build` for app roots, and `mobile/` builds with the tool, merging the steps the script and the tool both hold (rule 20) | Starts after lane M moves `mobile/` off the framework's paths; a build-script change (rule 4); off the critical path, before or after publishing |

## 6. Plan-ready tasks

Every task: tests first (rule 6), "Verify a change" steps for what it touches, no commit (rule 1), no `adb` against a device (rule 16). Tiers as the release plan uses them.

| Task | What | Files | Tests and checks | Tier | Size | Starts |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | The crate, the arguments, exit codes, `--version`, `pins.rs` and its drift test, the project reader, the `System` port, and `doctor` (every check of section 2.4, `--fix`, `--offline`) | `crates/framebind-cli/{Cargo.toml,src/main.rs,pins.rs,project.rs,system.rs,doctor/*}`, `tests/pins.rs`; root `Cargo.toml` `members` (rule 4: build configuration) | the fake-system tests per `fail` row and fix line; the stub-tool tests; the drift test; steps 1 to 7a | design judgment | large (the plan splits it: S1a the crate, arguments, pins, reader and port; S1b `doctor`) | now (the version-source pin waits for lane E; it is added then) |
| S2 | `create` and the template (section 2.5), the id, crate and label rules, the embedded wrapper | `src/create/*`, `src/create/templates/**` | the rendering tests with negative cases; the ignored template-builds test; the drift test's template rows | design judgment | medium | after S1 (question 4 for the jar) |
| S3 | `build` and `run`: section 2.3's steps, the device choice, install, launch, log | `src/apk.rs`, `src/run.rs`, `src/device.rs` | the fake-system sequence tests; stub `gradlew`, `zipalign`, `adb` end to end; every exit code | prose or several files | medium | after S1 |
| S4 | `add`: `cargo add` for Rust packages; `--plugin` with the descriptor, the marked blocks, the properties lines, `FramebindPlugins.kt`; a fixture plugin package under `tests/fixtures/` | `src/add.rs`, the template's markers (with S2) | the rewrite tests, a missing marker, a second `add` of the same plugin refused, a descriptor with an unknown key refused | design judgment | medium | after S2 |
| S5 | The Gradle plugin ties the versions: it adds `dev.framebind:host` at its own version (or fails a module that names another), and `checkPluginList`'s `cargo metadata` run also compares `framebind-android`'s version with its own, failing with `FailureMessage` (rule 4; lane E owns the version source) | `android/build-logic` (the plugin, a check, TestKit fixtures) | JUnit and TestKit: matching versions pass, each mismatch fails naming the file and key; `:build-logic:test`; the Kotlin unit tests | design judgment | small | after lane E (question 6) |
| S6 | Docs and records, and the exit test on the tool: `README.md`'s install section; `building-an-app.md` §1 starts with `framebind create` and keeps the manual steps as what the tool writes; `extending.md` §13.2 and §13.5 rows; `AGENTS.md` map and Commands rows; the roadmap rows R-PKG-3 and R-PKG-10; a decision entry for the answers to section 7; the release plan's task X runs `framebind create` and `framebind build debug` and `release` against the scratch sources (Cargo through a `.cargo/config.toml` source replacement in the parent folder, Gradle through `-- --init-script <file>` adding the scratch Maven folder to the plugin and dependency repositories; that an init script can add them beside the template's `FAIL_ON_PROJECT_REPOS` is unchecked), so the template needs no test-only branch | the guides, `README.md`, `AGENTS.md`, `roadmap.md`, `decisions.md`, the release plan | the wording check of guideline 63; the exit test's pass line | prose or several files | medium | after S1 to S5 |

**How lane S joins the critical path.** S1 starts now, beside lane A (the font move, the longest lane); S2 and S3 follow S1, S4 follows S2. None waits for the font move. S5 waits for lane E (Gradle publishing). The exit test X waits for S2, S3 and S5 as well as for its current lanes, and runs on the tool (S6). Publishing (P) adds one step at the end: `cargo publish -p framebind-cli` after the crates, the host and the plugin are live. As long as S1 to S5 finish before lane A, the release date does not move.

## 7. Open questions for the maintainer

**Answered 2026-12-11 ([D-OSS-19](../decisions.md#d-oss-19)):** install with `cargo install framebind-cli` on macOS, Linux **and Windows** in 0.1.0 (prebuilt binaries in a 0.1.x); `doctor --fix` yes, after one confirmation; the Gradle wrapper JAR embedded; the properties descriptor and the tool-owned Kotlin file; the Gradle plugin's version check in 0.1.0. Windows adds work to S1 to S4, a `cargo.exe` lookup in the Gradle plugin, and a Windows runner in lane K.

1. **Install route and platforms.** `cargo install framebind-cli --locked` only, or also prebuilt binaries from GitHub releases; and whether Windows is in 0.1.0. Recommended: `cargo install` only (Rust is needed to build an app anyway; no release workflow, signing or notarisation on the critical path), on macOS and Linux (Linux proved by the public CI); binaries, `cargo binstall` and Windows (`.exe` lookups in the plugin, `gradlew.bat`, a Windows CI job) in a 0.1.x.
2. **Name and published set.** Crate `framebind-cli` with binary `framebind` (as `dioxus-cli` gives `dx`), or the crate named `framebind`. Recommended: `framebind-cli`, keeping `framebind` free for a later library that re-exports the framework (a crates.io name cannot be renamed); and add `framebind-cli` to D-OSS-18's published set, published last.
3. **`doctor --fix`.** Recommended: yes, as D-OSS-16 says, for three kinds only (the rustup toolchain and targets, `cargo install cargo-ndk`, `sdkmanager` packages), shown first and run after one `y`; never a licence, a JDK or the SDK's command-line tools.
4. **The Gradle wrapper jar in the template** (46,175 bytes, Gradle's, Apache-2.0; rule 3: a third-party asset in a published crate). Recommended: yes, copied from `android/gradle/wrapper/` and kept byte-equal by the drift test; without it a new app needs an installed Gradle to make its wrapper, the trap pillar 4 names.
5. **The plugin descriptor and the plugin list.** `add --plugin` reads `framebind-plugin.properties` in the package and writes a tool-owned `FramebindPlugins.kt`, or the class goes into `[package.metadata.framebind]` (a TOML reader: `toml_parser`, a new direct dependency) and the Gradle plugin generates the Kotlin list from the manifest's `plugin.<crate>.class` keys. Recommended: the properties descriptor and the tool-owned file for 0.1.0 (no dependency, no plugin change); generating the list in the Gradle plugin is the better end state and follows.
6. **Task S5, the version tie in the published Gradle plugin** (rule 4; a behaviour change of the plugin beyond what D-OSS-18 approved). The plugin adds `dev.framebind:host` at its own version and fails a build whose `framebind-android` is another version; without it the tool's own check (section 2.3) is the only tie, and a plain `./gradlew` build with mixed versions fails at the app's start instead of at build time. Recommended: yes, in 0.1.0, inside lane E's Gradle work, since a published plugin version is permanent and adding the check later leaves 0.1.0 without it.
