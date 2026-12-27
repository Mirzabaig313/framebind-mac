# iOS and the Mac in 0.1.0: the Apple release work and the native Mac host (spec)

**Status:** written on 2026-12-14 for [D-OSS-20](../decisions.md#d-oss-20). A design: nothing in it is built, published or signed. Section 12 holds the questions for the maintainer; [the plan](../plans/2026-12-14-apple-release.md) holds the tasks.

**The decision this spec follows.** D-OSS-20 (2026-12-14, the maintainer): 0.1.0 supports Android, iOS (iPhone) and the Mac, the Mac as a native AppKit app. The maintainer first chose "Android + iOS + Mac", then "i dont want to Mac Catalyst" and "Native Mac in 0.1.0". Catalyst is not a shipped platform. D-OSS-20 amends part (1) of [D-OSS-17](../decisions.md#d-oss-17); the rest of D-OSS-17 stands (released on its own, everything published, after the font-crate move). The text of D-OSS-20 on disk was read at the end of this work and says the same.

**Evidence base.** HEAD `219ec01a` (branch `redesign`) and the working tree of 2026-12-14, with other sessions' uncommitted work in it (the accessibility slice's task 4, the SwiftUI twin's Fields files, the essentials lanes). Read: `AGENTS.md`, the root `CLAUDE.md`; `decisions.md` D-OSS-16 to D-OSS-20, D-IOS-01 to D-IOS-21, D-RENDER-23 to D-RENDER-25, D-SCOPE-27 to D-SCOPE-29; `status.md` (the Metal and Apple sections); the iOS host design, the Metal window, text input, accessibility and look designs and plans; the release plan, the SDK spec, the forge plan, the font-move plan and the glass-pass plan; the three Apple ledgers in `.superpowers/sdd/2026-12-08-apple-*/`; `crates/framebind-apple`, `crates/framebind-gallery-apple`, `apple/`, `scripts/build-apple.sh`, `benchmarks/apple-swiftui`, `crates/framebind-cli`.

**What was verified, and how.** Each fact below about the code comes from a file read or a command run on 2026-12-14; each is marked where it was inferred. Commands run: `cargo tree --target aarch64-apple-darwin -p framebind-gallery-apple`, `nm -u` and `otool -l` on the installed Catalyst gallery, the crates.io API for `accesskit_macos`. No build, test or device run was made for this spec. Outside facts carry their source and the date read in section 13; a fact whose source could not be read is marked unverified.

## 1. What 0.1.0 ships on Apple platforms

| Platform | Host | Shell part | Rust target | Status today |
| --- | --- | --- | --- | --- |
| iPhone (iOS 16 and later, question 4) | `framebind-apple` over `HostCore`, UIKit | `apple/FramebindHost/Sources/FramebindHost/Common/` and `iOS/` | `aarch64-apple-ios` | Built and checked through Catalyst and real-target builds; never run on an iPhone (D-IOS-14) |
| iOS Simulator (for developers) | the same | the same | `aarch64-apple-ios-sim`, `x86_64-apple-ios` | Built (`build-apple.sh sim`); run once on a cloud simulator by the maintainer (status, "The simulator's font folder") |
| Mac (native AppKit app) | `framebind-apple` over `HostCore`, AppKit | `Common/` and a new `macOS/` part (reserved, not created) | `aarch64-apple-darwin` (question 3) | Not built: no AppKit file, no route, no app |
| Mac Catalyst | the iPhone's | `Common/` and `iOS/` | `aarch64-apple-ios-macabi` | Built and run (`build-apple.sh catalyst --check`). **Not shipped** (D-OSS-20). Kept as the device-free check of the UIKit shell (section 6.6) |

The Mac host is the largest single item of this work: it is a second shell, written from nothing, beside a Rust half that is mostly shared (section 6).

## 2. What exists today (read in the code)

- **Rust host.** `crates/framebind-apple` (`rlib`): 33 C functions `framebind_host_*` (`src/ffi/mod.rs`, declared by hand in `apple/FramebindHost/Sources/FramebindHostFFI/include/framebind_host.h`, compared by `tests/header.rs`), `ABI_VERSION = 1` (compared by the shell at start), the `app!` macro with the three `ZeroOnFree` forms, the key rule (`keys`), the text input connection (`ime`), touch, scroll, back and trackpad Back, hover and cursor, the font entries and chain (`fonts`), the C log sink, Darwin's page lock, and the accessibility mapping and glue (`accessibility/`, tasks 1 to 4 of its plan). The modules compile for `cfg(target_vendor = "apple")`; only the UIKit element classes and their crates (`objc2-ui-kit`) are `target_os = "ios"` (`Cargo.toml`). So `cargo test` on this Mac already compiles and runs the Rust half as macOS code.
- **Gallery library.** `crates/framebind-gallery-apple` (`staticlib`): one `app!` line with Glass at start, the Glass page colours, and `RendererConfig::new().with_frame_report(true)`. Its comment says the Apple host has no switch to turn the frame report off, and none was found in `host.rs` or `ffi/mod.rs`; no lab start (`open=`) reaches the Apple host.
- **Swift shell.** 2,249 lines: `Common/` (`HostLog`, `FontDiscovery`, `HostSession`) and 12 `iOS/` files. Every type is `internal` (no `public` or `open`): the shell is compiled into the app's own module (`build-apple.sh`'s `compile_gallery` passes the shell's files and `apple/Gallery/Gallery/*.swift` to one `swiftc` call, `-module-name Gallery`).
- **Build routes.** `scripts/build-apple.sh` (528 lines): `catalyst [--check]`, `ipa` (an ad-hoc-signed `.ipa` for PlayCover), `sim` (a universal simulator `.app` in a zip), `twin` (the SwiftUI twin, Catalyst) and `twin-mac` (the twin as a macOS 13 app). `swiftc`, `actool`, `plutil`, `codesign --sign -`, `otool -l` and `nm` checks; no Xcode project, no `Package.swift` for the shell (D-IOS-18).
- **SwiftUI twin.** `benchmarks/apple-swiftui`: Home, List, Fields and Text pages in a `NavigationSplitView` with ten sidebar rows; `swift test` on its plain parts; built for Catalyst and macOS only (no iPhone route). No comparison is recorded (`benchmarks/results/apple/` does not exist).
- **Plugins.** No plugin bridge on Apple: the header has no `framebind_plugin_*` function and the shell no plugin type. Every plugin (`plugins/demo`, `live-update`, `https`) has a Rust half and a Kotlin half only.
- **Platform requests.** The Swift drain (`iOS/RequestDrain.swift`) carries out start and restart of input, show and hide of the keyboard and the selection change. It does not carry out copy, clear or paste (text-input task 9 is open). `PlatformRequest` (core, exhaustive) has nine variants; the built-in actions of D-SCOPE-28 (2) (open a link, share, haptics) are not in it on this date.
- **The Mac tree today.** `cargo tree --target aarch64-apple-darwin -p framebind-gallery-apple` lists `ash` 0.38.0 and `libloading` 0.8.9 beside the `objc2` 0.6.5 family: `framebind-render` gates Vulkan on `not(target_os = "ios")`, which a native Mac build passes. `scripts/check-target-deps.sh` checks no `aarch64-apple-darwin` tree.
- **The SDK.** `crates/framebind-cli` exists (tasks S1a to S3a of its plan committed): `doctor`, `create` (12 template files, none of them Apple's), `build` for Android. No Apple command, row or template.

## 3. How the Apple host reaches an app developer

An Apple app on Framebind has three parts: the app's Rust `staticlib` (its own crate with the `app!` line, built from crates.io's `framebind-apple` and the other framework crates), the Swift shell, and the app's own few Swift lines (an app delegate, a scene delegate, `Info.plist`, an asset catalog, a privacy manifest). The Rust half reaches the developer through crates.io; the shell needs a route.

### 3.1 The options

| Option | What the developer gets | Ties the shell to the crate version by | Cost and limits |
| --- | --- | --- | --- |
| **A. A Swift package** in the public repository (`Package.swift` with products `FramebindHost` and the C module `FramebindHostFFI`) | An Xcode project or a `Package.swift` of the app names the repository at tag `0.1.0`; Xcode builds the shell; the app's build links the Rust archive through a build phase or a linker flag | The git tag equals the crate version; `ABI_VERSION` at start | Every shell type the app names becomes `public` or `open` (today all are `internal`); the app's Rust archive enters Xcode's link through a script phase the app owns; SwiftPM reads the manifest at the repository's root (unverified, from SwiftPM's convention), so the public repository carries a root `Package.swift`; the developer works in Xcode |
| **B. `framebind create` writes the shell into the app**, from a copy embedded in `framebind-cli` | `apple/FramebindHost/` in the new app, marked as the tool's, compiled with the app's Swift files into one module, exactly as `build-apple.sh` builds the gallery today | The tool's version is the framework's (D-OSS-19); `create` writes a stamp `apple/FramebindHost/VERSION`; `framebind build` refuses a stamp other than its own version (exit 2, as its crate version check); `ABI_VERSION` at start | No access-level change; no Xcode project (the tool builds with `swiftc`, as today); an upgrade rewrites the folder (by hand in 0.1.0, as the SDK spec's section 2.6 says for every pin); a drift test keeps the embedded copy byte-equal to `apple/FramebindHost/` (the pattern of the Gradle wrapper JAR, D-OSS-19 (3)) |
| **C. An Xcode project template** | A `.xcodeproj` (or an XcodeGen `project.yml`, D-IOS-09) with the shell and a Rust build phase | A stamp in the template | `project.pbxproj` written from a template is hard to review and to keep valid across Xcode versions (D-IOS-09's reason); XcodeGen is a tool the developer installs (rule 3) |
| **D. A prebuilt XCFramework of the shell** | A binary of the shell's module | The binary's version | It cannot hold the app's Rust library: the shell calls C functions that only the app's archive defines, so the framework links with undefined symbols, needs a stable Swift module (library evolution) and, as a binary dependency, a signature (Apple's SDK signature rule; section 13) |

### 3.2 Recommendation: B for 0.1.0, A after it

B reuses what is built and proven: `build-apple.sh` already compiles the shell into the app's module with `swiftc`, so the shell needs no `public` API, and the tool already embeds its templates and refuses a project of another version. The SDK's Android half works the same way (the template carries the app's files; the tool and the plugin check the version). The version tie is the tool's version, the stamp and `ABI_VERSION`, so a shell of 0.1.0 never builds against a 0.1.1 crate.

The cost is that the developer does not get an Xcode project. Debugging in Xcode, Instruments' launch from Xcode, and an App Store upload from Xcode's Organizer need one. Whether App Store Connect accepts an `.ipa` the tool builds and signs with `swiftc` and `codesign` is **unverified** (question 1): the plan's task AR24 is a TestFlight upload of the gallery on a paid account. The maintainer has no paid account for now (question 8, "Not now"), so AR24 does not run before 0.1.0: B ships, and the guides and the release notes state that a store upload of a tool-built `.ipa` is untested. If AR24 later shows App Store Connect refuses it, C (a project the tool generates) becomes the route in a 0.1.x.

A Swift package (A) follows in a 0.1.x for developers who keep their own Xcode project: it needs the `public` pass over the shell and a documented link step.

### 3.3 The published set

`framebind-apple` joins D-OSS-18's published set (the release plan's question 8 left it out because the release was Android only). Its package holds the Rust half only. Two of its tests read files outside the crate (`tests/header.rs` reads the header, `tests/page_colors.rs` the Swift files); they run in the repository and in CI, not from the tarball, as the release plan already accepts for other tests. `framebind-gallery-apple` stays unpublished, as the other gallery crates.

## 4. iOS and the Mac in the SDK

Every Apple command needs macOS, Xcode and the Apple SDKs. On Linux and Windows the tool prints the Apple rows of `doctor` as "not applicable on this OS", `create` still writes the Apple files (text files a Mac builds later), and `build` or `run` with an Apple platform exits 2 with "Apple builds need a Mac with Xcode".

### 4.1 `create`

`framebind create <folder>` writes the Android files of SDK spec §2.5 and, beside them:

```
crates/<app>-apple/          Cargo.toml (staticlib <app>_apple; framebind-apple =0.1.0, <app>),
                             src/lib.rs (the one app! line)
apple/FramebindHost/         the shell (Common/, iOS/, macOS/, FramebindHostFFI/), the tool's copy,
                             and VERSION (0.1.0); a README line says the folder is the tool's
apple/App/iOS/               AppDelegate.swift, SceneDelegate.swift (a HostSceneDelegate), Info.plist
apple/App/macOS/             AppDelegate.swift (the AppKit entry), Info.plist
apple/App/PrivacyInfo.xcprivacy   the framework's declarations (section 5.3)
apple/App/Assets.xcassets    AppIcon with a placeholder image
framebind-apple.properties   apple.platforms (ios, mac or ios,mac), apple.id (default: the Android
                             id with each `_` as `-`), apple.name (the label), apple.team (empty; with `--profile`, a set value must be one of the profile's `TeamIdentifier` entries, decided 2026-12-21),
                             apple.crate = <app>-apple
```

The app's views crate is shared by Android and Apple; only the host crates differ, as `framebind-gallery-android` and `framebind-gallery-apple` share `framebind-gallery`. `rust-toolchain.toml` lists the Apple targets the tool builds (`aarch64-apple-ios`, `aarch64-apple-ios-sim`, `aarch64-apple-darwin`). `--platforms android,ios,mac` (all three by default) leaves out what the developer does not want. The Apple settings are their own file, `framebind-apple.properties` in the app's root, which only the Rust tool reads (D-IOS-23, decided 2026-12-18). `framebind-app.properties` stays the Android manifest, with no Apple key, and the Gradle plugin never reads Apple settings. An app has the platforms its files give: android when `framebind-app.properties` is there, ios and mac from `apple.platforms`; `--platforms` decides which files `create` writes, and an Apple-only app has no `framebind-app.properties` and no Android folder. The tool checks every Apple value where it reads it, naming the file and the key. The bundle identifier is the application id with each `_` as `-` (decided 2026-12-18, SA1 fix round 1): Apple's identifiers hold letters, digits, hyphens and periods only, so an Android id such as `com.example.hello_app` would give an identifier Apple refuses. The Android id and its checks do not change.

### 4.2 `build` and `run`

| Command | What it does | Signing | Checked |
| --- | --- | --- | --- |
| `framebind build ios [debug\|release]` | `cargo build` of the Apple crate for `aarch64-apple-ios` (deployment 16.0), the `nm` check of every header function, `swiftc -target arm64-apple-ios16.0` over the shell and `apple/App/iOS`, `actool`, the `Info.plist` keys of the `ipa` route, the bundle and the `.ipa` | ad hoc by default (as the `ipa` route); with `--sign <identity> --profile <file>` the identity's name and a provisioning profile file: `codesign` with the profile's entitlements and `embedded.mobileprovision` copied in. The entitlements come from `security cms -D -i <profile>` and `plutil -extract Entitlements`, the only `security` call the tool makes; the decoded profile and the entitlements go in files for their owner alone (mode 0600) that are removed after use, on every way out, and nothing read from the profile is printed. The profile's application identifier must be `apple.id`'s bundle identifier, or a wildcard that covers it (written in its place, as Xcode does); another one is exit 2 before the build starts. When `apple.team` is set, it must be one of the decoded profile's `TeamIdentifier` entries (read with `plutil`, at most 8 entries, never taken from the identifier's prefix), or the build stops before `codesign` with exit 2 and a fixed sentence that quotes no team id; an empty `apple.team` is not checked (2026-12-21; tested with stand-in tools only). The team part of the application identifier is 10 capital letters and digits, as a team id is everywhere. `--sign=-` with `--profile` is refused (fix round 1 of SA2, 2026-12-19; not proven with a real identity and an iPhone) | `otool -l` platform 2 and the minimum; `codesign --verify` |
| `framebind build ios-sim` | the `sim` route, one `arm64` slice for `aarch64-apple-ios-sim` (the Mac build is Apple silicon only too; no `x86_64-apple-ios` target, no `lipo`; decided 2026-12-19 by the maintainer) | ad hoc | platform 7 |
| `framebind build mac` | the new `mac` route of section 6.5 | ad hoc by default; `--sign <Developer ID identity>` signs with the hardened runtime (`codesign --options runtime`) | platform 1 and the minimum |
| `framebind run ios --device <name or identifier> --sign <identity> --profile <file>` | build, install the signed bundle on the named iPhone, launch it with the console attached | needs `--sign` and `--profile` (a device refuses an ad-hoc app: exit 2 with the fix line before anything runs); the device is always named, since `devicectl list devices` has no stable text output and its JSON is not read | `xcrun devicectl device install app --device <id> <bundle>`, then `xcrun devicectl device process launch --device <id> --terminate-existing --console <bundle id>` (the subcommands are read from `devicectl --help` on Xcode 27 beta and not run against a device; `--console` carries the app's standard output and error, and the shell's `os_log` lines do not reach the Mac through `devicectl`, so there is no log to follow) |
| `framebind run ios-sim [--device <udid>]` | refuse when no simulator is booted (it boots nothing), build, install in the one booted simulator, launch it, follow its log | ad hoc | `xcrun simctl list devices booted` first; then `simctl install <udid> <bundle>`, `simctl launch --terminate-running-process <udid> <bundle id>` and `simctl spawn <udid> log stream ...` (the shell logs through `os_log`, which `launch --console` does not carry); the simulator is named by its UDID in every call, and only the iOS sections of the list count (a booted Watch, TV or Vision simulator is no target); no runtime is installed on this Mac (D-IOS-14), so this command is proved by stub tests only |
| `framebind run mac` | build, start the executable, follow its log | ad hoc | `log stream --level info --style compact --predicate 'subsystem == "dev.framebind.host" AND process == "<executable>"'` (the shell's `Logger` subsystem, `HostLog.swift`, and the app's own process, so another Framebind app running at once adds no lines), started before the app, until the app ends (the log is stopped) or Ctrl-C (both are stopped, also when the signal reaches only the tool); a log that ends first stops the app |

Notes on the three `run` rows (SA3, decided by the maintainer's side on 2026-12-21):

- **Every run builds.** A run never reuses an earlier bundle: the route empties and writes its folder, cargo does nothing when nothing changed, and a currency test of a bundle would be a guess that could start an old app. The cost is a few seconds of the developer's machine on each run (swiftc, actool, codesign and the checks run again); it is no cost to the app's size, memory, CPU or battery (pillar 2 is the app's), and it removes a trap (pillar 4).
- **Limits of `run ios` in 0.1.0.** (1) It has no host log: no `devicectl` subcommand reads a device's `os_log`, and `--console` carries only the app's standard output and error, so the shell's log lines are not followed. (2) It always needs `--device <name or identifier>`: `devicectl list devices` has no stable text output and its JSON shape is not read, so the tool does not pick the one connected iPhone; the refusal without `--device` names `xcrun devicectl list devices` as the fix. Both are proved by stubs only.
- **Ctrl-C and a lone signal.** The tool has no signal handler. Each followed tool runs in a process group of its own, and a guard process, in another group, stops those groups when the tool ends in any way (so a signal to the tool alone stops them, and a terminal's Ctrl-C, which reaches only the tool's group, does too). This holds for `run mac`'s app and log, `run ios-sim`'s log and `run ios`'s launch with the console.
- **The log's predicate** holds the app's process name besides the shell's subsystem, so another Framebind app running at once adds no lines.

The tool never reads a private key, a password or a certificate's content: it passes an identity's name to `codesign`, which finds the key in the Keychain, and a profile's path. Notarisation is the developer's step with Apple's `notarytool` and their own credentials; the tool runs no notarisation step, prints no command and stores nothing, and the signing guide lists Apple's steps, which were not run (section 5.2; corrected 2026-12-21: no code prints the command).

### 4.3 `doctor` rows

| Check | How | Fails when | Fix it prints | `--fix` |
| --- | --- | --- | --- | --- |
| Xcode | `DEVELOPER_DIR`, else `xcode-select -p` (read only; the tool never runs `xcode-select -s`) | no developer folder, or only the Command Line Tools | "Install Xcode from the App Store, then run Xcode once" | no |
| Xcode version | `xcodebuild -version` | below the version App Store Connect requires (Xcode 26 since 2026-04-28, iOS host design §13.4; unverified on this date) | the same | no |
| Command-line tools | `xcrun --find swiftc`, `actool`, `codesign`, `lipo` | one missing | "Run Xcode once to install its components" | no |
| Apple SDKs | `xcrun --sdk iphoneos --show-sdk-path`, `iphonesimulator`, `macosx` | one missing | the platform to add in Xcode's settings | no |
| Apple targets in rustup | `rustup target list --installed --toolchain <pin>` | `aarch64-apple-ios`, `aarch64-apple-ios-sim` or `aarch64-apple-darwin` missing | `rustup target add --toolchain <pin> ...` | yes |
| Signing identities | `security find-identity -v -p codesigning` | none (a warning: ad-hoc builds work, a device or a store build needs one) | "Sign in with your Apple ID in Xcode's Accounts settings" | no |
| Simulator runtimes | `xcrun simctl list runtimes` | none (a warning) | "Add an iOS Simulator runtime in Xcode's settings" | no |

| Simulator runtimes | `xcrun simctl list runtimes` | none (a warning) | "Add an iOS Simulator runtime in Xcode's settings" | no |

The identity row prints counts by kind ("Apple Development: 1, Developer ID Application: 0"), never a name, a hash or a team id: an identity's name holds the developer's name, and the row needs only presence. On Linux and Windows each row prints "not applicable on this OS".

## 5. Signing, provisioning, privacy and the stores

### 5.1 What the framework does

Nothing secret is in the repository, the template or the tool: no certificate, profile, team id, Apple ID, password or notary credential. The gallery and every generated app sign ad hoc unless the developer passes an identity. The framework ships no entitlements file: the gallery needs none, and a plugin that needs one documents it (as a Kotlin half documents its manifest permissions).

### 5.2 What the guide tells a developer

- **iPhone, development.** A free Apple ID (Personal Team) runs an app on the developer's own iPhone with a profile that lasts 7 days (iOS host design §13.3; unverified on this date). The paid Apple Developer Program adds TestFlight, the App Store and year-long profiles.
- **iPhone, App Store.** A distribution identity and an App Store profile; the upload route is question 1. `ITSAppUsesNonExemptEncryption` is the app's own answer (false for the gallery; the first-party app uses encryption and answers for itself).
- **Mac, outside the App Store.** A Developer ID Application identity, the hardened runtime, notarisation with `notarytool`, and the ticket stapled. Apple's page: Developer ID software built after 2019-06-01 "must be notarized", notarisation needs the hardened runtime, and `altool` is no longer accepted (section 13).
- **Mac App Store.** The App Sandbox is required (section 13). Under the sandbox, whether the host's reads stay allowed is **unverified** and the plan checks each: the font folders (`/System/Library/Fonts`, the `FontServices` folder), `mlock` of secret pages, and `ZeroOnFree`.

### 5.3 The privacy manifest (`PrivacyInfo.xcprivacy`)

Apple's page (read 2026-12-14): required-reason APIs are declared by apps and SDKs "on iOS, iPadOS, tvOS, visionOS, or watchOS"; macOS is not in the list. Since 2024-05-01 App Store Connect refuses an app that uses one without a reason. "For each executable or dynamic library in an app that uses a required reason API, the bundle that includes the executable or dynamic library needs to include a privacy manifest file." The same page also says: "If you use the API in your third-party SDK's code, then you need to report the API in your third-party SDK's privacy manifest file. Your third-party SDK can't rely on the privacy manifest files for apps that link the third-party SDK." The two sentences meet in a statically linked SDK with no bundle of its own, which is what option B gives: the Rust `staticlib` and the shell link into the app's own executable. This spec's reading is that **the app's bundle carries the manifest**, and `create` writes it with the framework's entries (the framework's part marked as such), beside which the app adds its own; a reading, not a quote. Apple's page "Adding a privacy manifest to your app or third-party SDK" was not read here; AR24's upload is the check, and with option A (a Swift package) the package carries a manifest resource of its own.

What the framework calls is not settled. `nm -u` on the installed Catalyst gallery (a debug build of the working tree, 2026-12-14 19:17, platform 6) lists `_stat`, `_fstat`, `_fstatat`, `_lstat` (the file timestamp category), `_clock_gettime` (not in a category) and `_sysctlbyname` (not in a category); `_mach_absolute_time` is not listed. A Catalyst debug build is not an iPhone release build, so the plan's task AR0 reads the `ipa` route's release executable. Apple's file timestamp reasons fit files inside the app's container (`C617.1`) or files the user chose (`3B52.1`), not system font files; the system boot time reason for elapsed time between in-app events is `35F9.1`. Which reason fits a read of system fonts is **unverified**, so the host avoids `stat` on iOS (it takes a font's size with `lseek`, iOS design §8.1) and AR0 finds the callers of the rest. The plan adds a check to the `ipa` route (the iOS design's §13.4 planned it; it is not built): the build fails on a required-reason symbol the manifest does not declare.

### 5.4 Other App Store points the design keeps

From the iOS host design §13.4: public APIs only (no private selector, no secure-layer trick); the app ships all its code. The Metal backend compiles its MSL text when a device opens (D-RENDER-23); whether review treats that as downloaded code is not stated in any page read here, and the text is part of the binary. A `.metallib` compiled offline (status, Metal open items) removes the question and the start-up compile; it needs the Metal Toolchain download (question 7).

## 6. The native Mac host

### 6.1 What it shares with the iOS host (read in the code)

| Part | Shared as is | Notes |
| --- | --- | --- |
| `HostCore`, the render thread, the plugin queue, `AppConfig`, `ZeroOnFree`, the page lock | yes | `framebind-host`; the page lock is `any(target_os = "android", target_vendor = "apple")` |
| `MetalBackend` on a `CAMetalLayer` | yes | `framebind-render`, `target_vendor = "apple"`; the layer exists on macOS; `mathMode` from macOS 15, the older branch below it (status, slice 1) |
| The C functions and `ABI_VERSION` | yes, with additions | the AppKit shell calls the same exports; additions are listed in 6.2 |
| `keys` (the key table and the route), `ime` (the editor traits and the check of every edit), `scroll`, `back` (the trackpad swipe rule), hover and cursor, density | yes | the Swift side maps `NSEvent` to the same codes |
| The font chain (`FontDiscovery.swift` in `Common/`, CoreText; `fonts/mod.rs`) | yes | the allowed folders are Catalyst's list; whether a native process sees the same paths is checked in AR2 |
| The accessibility mapping and glue (`accessibility/mapping`, `shared.rs`) | the glue's tree handling, on the own-adapter route only (6.3) | the mapping writes UIKit's terms (traits, containers); AppKit's are roles and subroles |
| `Common/*.swift` | yes | imports CoreText, `os` and the FFI module only |
| The Glass look's `Compact` density | yes | the Mac's sizes (D-IOS-17 step 2; look plan task 8 sends `Compact` for the Mac idiom) |

### 6.2 What is new

- **The `macOS/` shell part** (AppKit, each file inside `#if os(macOS)`): an `NSApplicationDelegate` entry, an `NSWindow` with a layer-backed `NSView` whose layer is the `CAMetalLayer`; frames from `NSView.displayLink(target:selector:)` (macOS 14, section 13; `CVDisplayLink` is deprecated from macOS 15), paused at rest as `FrameDriver` is; resize, live resize and full screen; a backing scale or screen change sends `framebind_host_config` again (the iOS shell sends it once: status, slice B open item 4); occlusion and miniaturise as `framebind_host_foreground(false)`; the three display settings from `NSWorkspace`; mouse buttons as `FRAMEBIND_POINTER_MOUSE` touches (the code exists in the header), hover through a tracking area and `NSCursor` from `framebind_host_cursor`; the wheel and the trackpad from `scrollWheel(with:)` with its phases, momentum events dropped because Rust runs the decay (D-IOS-10); the two-finger Back through `framebind_host_trackpad_back`; keys from `keyDown`, `keyUp` and `flagsChanged`, with `isARepeat` as the repeat flag (on the Mac the key repeat item of D-IOS-20 is closed by the system's own repeat events); text input through an `NSTextInputClient` view over the same `ime` exports; Secure Event Input while a secret field holds the focus (the text-input design's decision 6 asked for it on Catalyst; the call is `EnableSecureEventInput`, unverified here); the clipboard through `NSPasteboard`; the menu bar.
- **The menu bar.** The app menu (About, Hide, Hide Others, Show All, Quit), Edit (Undo, Redo, Cut, Copy, Paste, Select All, routed to the focused field as `MenuAction`s), Window (Minimize, Zoom, Enter Full Screen) and Help. A secondary click has no code today: AR4 decides between the long-press path and a new export (an ABI addition).
- **Rust.** No new crate. `framebind-apple` gains `cfg(target_os = "macos")` branches where the iOS code differs (the font folders if AR2 finds them different; the accessibility adapter); the gallery's `staticlib` builds for `aarch64-apple-darwin`.
- **Vulkan in the Mac build.** `framebind-render` declares `ash` for `not(target_os = "ios")`, so a Mac app's tree holds it today (section 2). The Mac is both the development host and a shipped target, so no target `cfg` can drop it: `framebind-android` names `framebind_render::vulkan` (`src/lib.rs`, `vulkan_surface/mod.rs`) and compiles on this Mac in `cargo test --workspace` (`AGENTS.md`, Common traps), and a `cfg(test)` or a dev-dependency of `framebind-render` reaches only that crate's own tests. Two routes (question 7): (i) read first whether the link drops it: `ash` with its `loaded` feature opens the Vulkan library only when called, so an `nm` and `strings` read of the release Mac app for Vulkan's symbols and library name shows whether any of it is linked; (ii) a Cargo feature `vulkan` on `framebind-render`, on by default and left off by `framebind-apple`'s dependency line, so a build of an Apple app crate alone (`-p`) has no `ash` while the workspace build keeps it. AR1 runs (i) and does (ii) only if (i) finds Vulkan in the app. `check-target-deps.sh` gains an `aarch64-apple-darwin` row scoped to `-p framebind-gallery-apple` (the whole workspace's darwin tree holds `framebind-android`, which needs `ash`).
- **The gallery as a Mac app**: `apple/Gallery/macOS/` (the AppKit delegate) and `Info-mac.plist`, bundle id `dev.framebind.gallery.mac` (the Catalyst gallery and the Mac gallery then install side by side, as the twin's two builds do), and `ax-dump`'s bundle-id list gains it.

### 6.3 Accessibility on the Mac

The maintainer named AccessKit's macOS adapter. Read on crates.io (2026-12-14): `accesskit_macos` 0.27.3 (2026-12-06) depends on `accesskit ^0.25.2`, `accesskit_consumer ^0.39.3`, `objc2 ^0.5.1`, `objc2-app-kit ^0.2.0` and `objc2-foundation ^0.2.0`. The workspace pins `accesskit_consumer =0.39.2` and the `objc2` 0.6.5 family. [D-IOS-21](../decisions.md#d-ios-21) chose an own iOS adapter over `accesskit_ios` for this same reason (a second `objc2` family and a second consumer pin). The two routes are question 2: the crate as published (a second `objc2` family on the Mac target only, the consumer moved to `=0.39.3` workspace-wide), or an own NSAccessibility adapter on `objc2` 0.6 and `objc2-app-kit` 0.3.2 over the shared glue. Either adds a dependency (rule 3). On the first route the crate takes the tree updates itself, so the shared glue (`shared.rs`, the pacing in `framebind-host`) does not carry over beyond the pacing: the "shared" row of 6.1 holds for the second route only. D-IOS-21 found four gaps in the iOS sibling as shipped (a text-only scroll view as one unlabelled leaf, a row's extra actions not reachable, zero-size announcement elements listed, a dialog not modal); whether `accesskit_macos` has them is unverified, so AR7 starts with a probe of the gallery's trees through it.

### 6.4 Minimum macOS and processors

`NSView.displayLink` needs macOS 14 (Apple's documentation, read 2026-12-14); the SwiftUI twin's Mac build targets 13.0 for its own API reasons (its README). A 13.0 floor needs a `CVDisplayLink` branch that is deprecated from macOS 15. The Glass look's base is macOS 27 (look design L32). Question 3 recommends macOS 14 and Apple silicon only (`aarch64-apple-darwin`): this project has no Intel Mac to run a build on.

### 6.5 The `mac` build route

`scripts/build-apple.sh mac [--check] [--release]`: `cargo build -p framebind-gallery-apple --target aarch64-apple-darwin` with `MACOSX_DEPLOYMENT_TARGET=14.0`, the `nm` check, `swiftc -target arm64-apple-macos14.0` against the macOS SDK over `Common/`, `macOS/` and the gallery's Mac files, `actool` for the Mac icon, the bundle `target/apple/macos/Framebind Gallery.app` (beside the twin's bundle in that folder; each route clears only its own), an ad-hoc signature, `otool -l` platform 1 and minimum 14.0, and `--check` as the Catalyst route's (a frame submitted and presented, the log lines `fonts=` and `metal=apple`). `build-apple-test.sh` covers it on stub tools.

### 6.6 The Catalyst route stays, as a check

`build-apple.sh catalyst --check` stays: it is the only run of the UIKit shell on this Mac (D-IOS-14), "Verify a change" step 9a uses it, the forge plan's task 4 builds it, and the twin's Catalyst build is the iPhone stand-in in day-to-day work. It is not shipped, not in the SDK, and its numbers are a development check only (D-IOS-16). `AGENTS.md`'s map rows that call `framebind-apple` "iPhone and Mac Catalyst" change in the records task.

## 7. Rule 17 on iOS and the Mac

### 7.1 What is compared

The SwiftUI twin has Home, List, Fields and Text; the glass-pass plan adds a glass page (its task 12). The gallery since the redesign (2026-12-10) is a tab shell (Home, Pages, Fields, Lab) in the Soft layout and has a Glass layout on Apple; the twin is a sidebar app, which collapses to one column on an iPhone. AR19 brings the twin's shell to the gallery's Glass layout on the iPhone (a `TabView`) and keeps the sidebar on the Mac, with its parity table updated.

Measured pages on Apple for 0.1.0: Home at rest, the List scroll, Fields typing (text-input task 14 and 14b), Text, and the glass page when the glass pass lands. Every other widget and page ships "built, not measured on iOS and the Mac" in the release notes, as D-SCOPE-28 (3) states for what is not measured (question 5).

Measures, release against release, the frame report off in the gallery (AR9 builds the switch):

| Measure | Gallery | Twin | Where |
| --- | --- | --- | --- |
| CPU time over a scripted scenario and at rest | the host's lab line (`getrusage`, from Rust) | the same call from Swift, in the twin's measure file | iPhone and Mac |
| Memory, settled | `phys_footprint` from `task_info` in the lab line | the same | iPhone and Mac |
| Frames: count, the longest interval, intervals over a refresh | the frame report and the display link's timestamps | the twin's display link timestamps | iPhone and Mac |
| App size | the release `.ipa` and the Mac bundle | the same | local build |
| GPU time | the frame report's `gpu_ns` | Instruments' Metal trace of both processes (glass-pass design R10) | the Mac only |
| Accessibility tree | `ax-dump` and `ax-compare.ts` | the same | the Mac only |

Both apps report through the same calls, so a self-reported number compares like with like; a scripted scenario (a lab start that runs a fixed fling, and the twin's matching `--open` argument) replaces a person's input where no farm drives input.

### 7.2 The Mac

On this Mac, the Mac gallery (`mac --release`) against the twin's Mac build (`twin-mac --release`): the table above, `top`'s energy impact (two samples, the first dropped, as the glass-pass plan's task 12), and the tree comparison. A quiet machine is recorded with `uptime`. Results go to `benchmarks/results/apple/`.

### 7.3 The iPhone: routes and what each measures

The maintainer's test phone is Android (a Poco). Three routes:

| Route | What it can measure | Limits (with source) |
| --- | --- | --- |
| **Firebase Test Lab's iOS devices** (the maintainer's Firebase project and `gcloud` sign-in) | What the apps write themselves, if a run returns the device log: the lab lines above. Whether an iOS run returns a syslog is **unverified**: the three pages read (get started, XCTest, devices) name videos, screenshots, "test logs and app failure details" and no CPU, memory or frame numbers | Test types: XCTest, Robo, Game Loop; 45 minutes a run on physical devices; Test Lab re-signs the app; an XCTest is built with `xcodebuild build-for-testing` (which needs a project or package, so a Game Loop or Robo run of the `.ipa` is the route without one); "iOS 18+ devices don't support videos"; the iOS 16.6 devices left the catalogue on 2026-11-23; 5 physical runs a day on the no-cost plan; Test Lab shuts down on 2027-09-30 (section 13). The models the accessibility design lists (`iphonese3` with iOS 18.4 and 26.3, `iphone16pro` with 18.3) are unverified: `gcloud firebase test ios models list` decides |
| **The device farms of [D-IOS-16](../decisions.md#d-ios-16)** (LambdaTest, AWS Device Farm; decided 2026-11-16) | Each service's own CPU, memory and frame readings, unchecked (D-IOS-16 lists them as "to verify") | A build leaves the machine (D-IOS-16's constraints: the gallery and the twin only) |
| **An iPhone of the maintainer's** (none exists today) | Instruments (Time Profiler, Allocations, the Metal trace), `xcrun xctrace`, the battery over hours | Needs the device and a free or paid Apple ID |

Recommendation (question 5): a Test Lab probe first (the plan's AR0b: the models, whether an ad-hoc `.ipa` is accepted, whether the device log returns); if it returns the log, the iPhone measures run there through Game Loop or Robo with the lab lines; if not, D-IOS-16's farms. The devices page lists four iOS 16.6 models scheduled for removal on 2026-11-23; whether any Test Lab model runs iOS 16 or 17 now is unverified until AR0b's models list. If none does, the iOS 16 floor and the strict-math fallback branch (status, Metal slice 1) stay unrun unless a farm or a device has them (question 4).

## 8. The gaps between today and a release

"Blocks" means 0.1.0 does not ship without it. Owners: claude1 owns the Apple lane's files (`apple/`, `crates/framebind-apple`, `crates/framebind-gallery-apple`, `scripts/build-apple.sh`, `benchmarks/apple-swiftui`); claude2 the SDK and the release records; claude3 the HTTPS plugin; claude4 the desktop hosts and the renderer's glass and image work.

| Gap | Source | Platform | Blocks | Where it is done |
| --- | --- | --- | --- | --- |
| The native Mac host: the `macOS/` shell part, input, text input, menus, the Mac gallery, the `mac` route | D-OSS-20 | Mac | yes | plan AR1 to AR8 |
| Vulkan (`ash`, `libloading`) in a Mac app's tree; no `aarch64-apple-darwin` check | `cargo tree` (section 2) | Mac | unverified: yes if AR1's read finds Vulkan linked into the app, no if the link drops it | AR1 |
| Mac accessibility | D-OSS-20; question 2 | Mac | yes | AR7 |
| Text input: queries and geometry through the exports (task 7), secure entry and the secret audit (8, and 8b if needed), the clipboard (9), the keyboard's overlap with the safe area (10), the comparison (14, 14b), the closing (15) | text-input plan | iPhone | 7 to 10 yes; 14 and 14b are rule 17 (yes for the measured pages) | text-input plan, claude1 |
| Key repeat of a held hardware key on the iPhone | D-IOS-20, update of 2026-12-09 | iPhone | no (a hardware keyboard on an iPhone; recorded in the release notes) | text-input design 5.9 |
| Accessibility: element classes (task 5), exports and shell (6), the Catalyst test (7), the walk (8), text fields (9), the comparison (11), the closing (12), the Robo run (12b) | accessibility plan; items 17 and 18 wait for the maintainer | iPhone | 5, 6, 8, 9 yes (VoiceOver and Test Lab's Robo read the tree); 7, 11, 12, 12b with them | accessibility plan, claude1 |
| The background detach: the shell hides the app without detaching the layer; an iPhone allows no GPU work in the background | status, slice B open item 1; iOS design §11.1 | iPhone | yes | AR11 |
| `framebind_host_config` sent once, so a scale change converts with the old density | status, slice B open item 4 | iPhone, Mac | yes (the Mac moves between screens) | AR12, and AR3 for the Mac |
| The iPhone's font folders are not known (Catalyst's list is used) | D-IOS-18 cost; status, font chain | iPhone | yes | AR0b reads them, AR14 sets them |
| No build has run on an iPhone | D-IOS-14 | iPhone | yes (one run at least) | AR0b, AR22 |
| Required-reason APIs: callers unknown, no manifest, no check | section 5.3 | iPhone | yes (App Store Connect refuses) | AR0, AR13 |
| No lab start and no frame-report switch on the Apple host | `framebind-gallery-apple` comment; section 2 | both | yes (rule 17 needs the report off) | AR9 |
| The twin has no iPhone route and a sidebar shell; no Apple results file | section 2, 7.1 | both | yes for the measured pages | AR19 to AR22 |
| No plugin bridge and no Apple half of the HTTPS plugin, which 0.1.0 publishes | section 2; D-PLUGIN-18; D-IOS-06 | both | the maintainer's call (question 6) | AR16 |
| The platform requests of D-SCOPE-28 (2) (open a link, share, haptics) and copy, clear, paste in the Apple drains | D-SCOPE-28; section 2 | both | yes once the requests exist (the enum is exhaustive) | AR15, text-input task 9, AR5 |
| Pictures through ImageIO (E5-13b) and Metal's picture path | images plan | both | as the images lane | images plan (claude4), with claude1 for `framebind-apple` |
| The glass pass on Metal and its Apple twin page | glass-pass plan | both | no (the Glass tokens paint their opaque fallback until it lands) | glass-pass plan |
| Metal: the clamped set, the opaque path in runs and with depth, partial redraw, a `.metallib` | status, slice 1 "Open"; D-RENDER-25 | both | no, unless a rule 17 measure reads behind (then it is an open defect) | Metal design §8 |
| The iOS 16 and 17 strict-math branch has never run | D-RENDER-23 cost | iPhone | no (question 4 states the tested versions) | a farm or a device |
| The shell's reach to developers, `framebind-apple` published, the SDK's Apple commands | sections 3, 4 | both | yes | AR17, AR18, SA1 to SA5 |
| Signing, notarisation and store guides; the store upload route | section 5 | both | yes (the guide); the upload probe | SA5, AR24 |
| A FLAG_SECURE twin: none on Apple. On iOS no public API blocks a screenshot (iOS design §13.4 rules the secure-layer trick out); on the Mac `NSWindow.SharingType.none` is "a legacy constant that macOS no longer uses" (section 13) | section 9 | both | no (a recorded limit in the release notes and `security.md`) | SA5, AR23 |

## 9. Threat model

**What is touched.** Secret field text, revealed or masked; the glyph atlas and laid-out text; the clipboard; the accessibility tree; the host's log; the Metal drawables; the app switcher's snapshot on the iPhone and window captures on the Mac; the signing material on the developer's machine; builds sent to a device farm.

**What stays where.**
- Secret text stays in Rust, masked by default and wiped on drop and replace (rules 7, 8; D-SEC-20, D-SEC-22, D-SEC-23). The Mac's `NSTextInputClient` view, like `KeyInputView`, holds no text: it asks Rust for each range and hands each edit on in the same call. A secret field's rects carry no width (`ime_rect`'s rule, text-input task 4).
- The log carries fixed words and numbers (`HostLog`; rule 7); the lab lines of AR9 hold counts and times only.
- The accessibility tree reads a masked secret as bullets and a revealed one as its text (D-SEC-23 (a)); the Mac adapter keeps the same rule, and AR7's tests cover a masked and a revealed field.
- The tool never reads keys or credentials (section 4.2); the repository holds none (section 5.1).
- A device-farm build is the gallery or the twin only, with no account or secret typed (D-IOS-16).

**Who may reach it.** Other apps: through the clipboard (a sensitive copy is cleared after 60 s on Android; the Apple drains clear it the same way: on the iPhone through `UIPasteboard`'s expiry option, unverified here, and on the Mac by a timer the shell runs; text-input task 9 and AR5), through accessibility clients (the user's choice), through screen capture (no block on Apple: a recorded limit), and on the Mac through a keyboard event tap while a secret field holds the focus (Secure Event Input closes it, AR5). The system: the app switcher's snapshot, taken when the app leaves the foreground, shows what the last frame drew; the background detach of AR11 runs the purge's masked frame first, as Android's (D-SEC-10), and the order is checked on a device in AR22.

**How it fails.** A shell of another version: the stamp check refuses the build, and `ABI_VERSION` refuses the start. A bad value from the shell: every export checks ids, ranges and enum values (guideline 38), and AppKit's values go through the same checks. A font outside the allowed folders: skipped and counted (`fonts_skipped=`). A panic: caught at the export (`guarded`), the host poisoned. A Mac sandbox that refuses a font folder or `mlock`: the host logs the fixed line and runs without that part (AR2 and AR8 check which).

**What is new to the threat surface.** The Mac shell (a second hostile-input surface, same checks); the lab launch argument of AR9, read in release builds too (decoded strictly, bounded as Android's renderer property, unknown keys refused, numbers only in its lines); a second accessibility adapter; the signing commands the tool runs (they take a name and a path, and print no value); the privacy manifest (wrong declarations fail at upload, not at run).

## 10. How this joins the other lanes

- **Font move (lane A, claude2's coordination).** Its tasks 1, 3, 5 and 8 run step 9a (Catalyst) for Apple's fonts; with the Mac host they also run `build-apple.sh mac --check` once AR3 lands. The heap pins it moves in `framebind-apple` stay its own. No file in common with this plan.
- **Forge (task 4).** Edits `build-apple.sh` and its test; AR3's `mac` route edits the same files. Order: forge task 4 first or AR3 first, never both open; the `mac` route's target (`aarch64-apple-darwin`) is not a forge triple, so it stays on LLVM unless the forge plan adds it.
- **The SDK (lane S, claude2).** SA1 to SA5 extend `create`, `build`, `run` and `doctor` after S2b, S3b and S4 land; AR18 puts the shell's copy into the tool's templates with the drift test. The SDK spec's section 5 row "iOS ... Later" is replaced by these tasks.
- **The essentials lanes (E1, E4, E5, E10, E12).** Every widget meets the component contract in both looks; on Apple each new widget is drawn in the Glass look by its gallery page and checked by `catalyst --check` and `mac --check`, and ships "built, not measured on iOS and the Mac" unless its page is one of section 7.1's. The images lane's ImageIO decoder (E5-13b) and the drawing lane's Metal paths are theirs; each edit of `framebind-apple` is coordinated with claude1.
- **The HTTPS plugin (claude3).** Question 6 decides its Apple half; the wire vectors (`plugins/https/wire-vectors.txt`) are the contract an Apple half implements.
- **The glass pass.** Its Metal tasks are in `framebind-render` (claude4); its twin page and iPhone measure are in this plan's rule 17 tasks.
- **The release plan.** Its title, goal, published set (question 8 there), lane D's metadata for `framebind-apple`, the exit test X (adds `framebind build ios`, `ios-sim` and `mac --check` from a generated app) and the scrub list change in AR23. Lane K's public CI gains a macOS runner for the Apple builds and the Swift tests (rule 4; CI files only in the public repository).
- **claude1.** Every task that edits claude1's files is claude1's or runs with claude1's word on the file and the moment (the coordination notes in the Apple ledgers). Claude1's open queue (text-input 7 to 10, accessibility 5 to 9) comes first in the plan's order: the iPhone host is not releasable without it, and the Mac shell reuses its exports.

## 11. Records this work changes (not edited by this spec)

Stale on 2026-12-14 against D-OSS-20: `AGENTS.md` "What this is" ("0.1.0 (Android only)") and the map rows of `framebind-apple` and `apple/` ("iPhone and Mac Catalyst"; the `macOS/` part "reserved"); `status.md` "Next, in order" item 4 ("Android only"); the release plan's title and goal; the SDK spec's section 5 row for iOS; the essentials inventory's section 3.5 ("iOS and desktop hosts" not in 0.1.0); `host-contract.md` (no Mac section); the roadmap's R-IOS rows. AR23 updates them with the maintainer's answers.

## 12. Questions for the maintainer

**Answered 2026-12-14 (the maintainer):** questions 1 to 7 and 9 "Accept all": as recommended. Question 8: "Not now" (no paid Apple Developer Program for now). So 0.1.0 ships without a TestFlight upload (AR24) and without a notarised Mac gallery (AR8's Developer ID step); both are recorded as limits in the release notes and the signing guide, and run once a paid account exists.

1. **How the shell reaches an app, and the store upload.** B (the tool writes the shell into the app, from its embedded copy, tied by the tool's version, a stamp and `ABI_VERSION`), A (a Swift package), C (a generated Xcode project) or D (a prebuilt XCFramework). Recommended: B for 0.1.0, with a TestFlight upload of the gallery (AR24) to prove App Store Connect accepts a `swiftc`-built `.ipa`; C if it does not; A in a 0.1.x.
2. **Mac accessibility.** `accesskit_macos` 0.27.3 as published (the maintainer's named route; a second `objc2` family, 0.5 with `objc2-app-kit` 0.2, on the Mac target only, and `accesskit_consumer` moved to `=0.39.3` for every target) or an own adapter on `objc2` 0.6 and `objc2-app-kit` 0.3.2 (D-IOS-21's route on iOS; more code to own). Recommended: `accesskit_macos` for 0.1.0, its size measured in AR7, and the own adapter recorded as the follow-up if the second family costs more than D-IOS-15's 3 to 5 KB estimate.
3. **Minimum macOS and processors.** macOS 14 (`NSView.displayLink`) or 13 (a `CVDisplayLink` branch, deprecated from 15); Apple silicon only or universal. Recommended: macOS 14, Apple silicon only.
4. **Minimum iOS.** Keep iOS 16 (D-IOS-02) and state in the release notes the versions it ran on, or raise it to the lowest version a test device runs (unverified until AR0b's models list; the accessibility design lists 18.3 as the lowest, also unverified). Recommended: keep 16, state the tested versions, and record the strict-math branch as not run if no device below iOS 18 runs it.
5. **Rule 17 on Apple: the route and the scope.** The iPhone route (Test Lab probe first, then D-IOS-16's farms, or an iPhone) and the measured pages (Home, List, Fields, Text, the glass page), with every other widget "built, not measured on iOS and the Mac". Recommended: as written.
6. **Plugins on Apple in 0.1.0.** (a) The HTTPS plugin's Apple half in Rust over `NSURLSession` through `objc2-foundation` (D-PLUGIN-15: straight from Rust where possible; `block2` for its completion handler, a dependency under rule 3), with no Swift plugin bridge in 0.1.0 and every other plugin Android only. `framebind-plugin-https` forbids `unsafe` (`#![forbid(unsafe_code)]`, rule 9) and an `objc2` delegate class and many of its message sends need `unsafe`, so the Apple half is a crate of its own (`plugins/https/apple`, a native side in Rust that the Apple host registers; no such registration path exists today, so AR16 designs it) and joins rule 9's list. (b) The Swift plugin bridge (D-IOS-06) and Swift halves. (c) No plugin on Apple in 0.1.0. Recommended: (a). Answered (the maintainer, 2026-12-15): (a); `block2` approved under rule 3. Changed (the maintainer, 2026-12-23): the HTTPS, connectivity, file picker, Live Updates and demo plugins each have an Apple half in 0.1.0, in Rust ([spec](2026-12-23-plugin-halves-apple-desktop.md)); there is still no Swift plugin bridge.
7. **The build changes (rule 4) and the `.metallib`.** a `vulkan` feature on `framebind-render` if AR1's read finds Vulkan linked into the Mac app (route (ii) of section 6.2), `check-target-deps.sh`'s darwin row, `rust-toolchain.toml`'s Apple targets, the `mac` route in `build-apple.sh`, the required-reason check in the `ipa` route, and a macOS runner in the public CI; the `.metallib` with the Metal Toolchain download after 0.1.0. Recommended: yes to the list; the `.metallib` after 0.1.0.
8. **The paid Apple Developer Program.** TestFlight, the App Store, Developer ID and notarisation need it; whether the maintainer holds it is not recorded. Recommended: join before AR24, since the upload probe and the notarisation guide need one run each. Answered: "Not now"; AR24 and AR8's Developer ID step wait for an account, after 0.1.0.
9. **Screen capture on Apple.** No public block exists (section 8). UIKit reports a screen recording or mirroring (`UIScreen.isCaptured`, and a scene's capture state on newer iOS) and a screenshot after it is taken; with those the host could mask revealed secrets while a capture runs (detect and mask, not block; the API names and versions are unverified here). Recommended: record the limit in `security.md` and the release notes, beside Android's `FLAG_SECURE`, and take detect-and-mask on the iPhone as a 0.1.x item.

## 13. Sources (read 2026-12-14)

- Apple, "Describing use of required reason API" (`developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api`, read through its JSON form): the platforms list, the 2024-05-01 date, the bundle rule, SDK manifests.
- Apple, `NSPrivacyAccessedAPIType` (same site, JSON form): the file timestamp APIs and reasons (`DDA9.1`, `C617.1`, `3B52.1`, `0A2A.1`), the system boot time APIs (`systemUptime`, `mach_absolute_time()`) and `35F9.1`.
- Apple, "Upcoming third-party SDK requirements" (`developer.apple.com/support/third-party-SDK-requirements/`): privacy manifests for listed SDKs, signatures "where the listed SDKs are used as binary dependencies"; Framebind is not on the list.
- Apple, "Notarizing macOS software before distribution" (JSON form): Developer ID software must be notarised, the hardened runtime, `notarytool`, no notarisation for the Mac App Store.
- Apple, "App Sandbox" (JSON form): required for the Mac App Store.
- Apple, `NSView.displayLink(target:selector:)` (macOS 14.0) and `CVDisplayLinkCreateWithActiveCGDisplays` (deprecated macOS 15.0), from the documentation's JSON metadata.
- Apple, `NSWindow.SharingType.none` (JSON form): "A legacy constant that macOS no longer uses ... Don't use this value to hide or omit content from being captured."
- Firebase, "Get started with iOS tests" (`firebase.google.com/docs/test-lab/ios/get-started`): XCTest, Robo, Game Loop; 45 minutes; result contents.
- Firebase, "Run an XCTest" (`.../ios/run-xctest`): `build-for-testing`, signing, "Test Lab re-signs your app".
- Firebase, "Available devices" (`.../ios/available-testing-devices`): the 16.6 devices removed 2026-11-23; no videos on iOS 18 and later.
- Firebase, "Migrate" (`.../test-lab/migrate`): shut down on 2027-09-30.
- Firebase quota (5 physical runs a day) and Robo for iOS: as quoted in the accessibility design's section 4.5, not read again here.
- crates.io API, `accesskit_macos` 0.27.3 and its dependencies.
- Unverified (no page read): SwiftPM's root-manifest rule, `xcrun devicectl`'s subcommands, `EnableSecureEventInput`, App Store Connect's handling of a `swiftc`-built `.ipa`, the Personal Team's 7-day profiles, the Xcode version App Store Connect requires on this date, Test Lab's iOS models and its device log.
