# AGENTS.md: start here

The map, the commands and the rules for `mobile/`. The repository-wide rules in the root [`CLAUDE.md`](../CLAUDE.md) apply here too.

## What is here

- `mobile/` holds the first-party Memento app's own code: the two app crates (below) and `crates/memento-core`, Memento's client core, with the encrypted formats (byte-identical to the website's) and the HTTP API client. It is private and has no licence.
- The UI framework the app is built on, **Framebind**, is a separate Cargo workspace in [`../framebind/`](../framebind/AGENTS.md), with its own commands and rules. Read [`../framebind/AGENTS.md`](../framebind/AGENTS.md) for anything about the framework, the gallery or the Android host.
- Three app crates exist: `crates/memento-app`, the app's views (today one proof screen that shows the server's answer to `GET /health`), `crates/memento-app-android`, the Android library (`cdylib`, `libmemento_app_android.so`) that links the framework's host `framebind-android`, and `crates/memento-app-transport`, `memento-core`'s `Transport` over the framework's HTTPS plugin `framebind-plugin-https`. They depend on the framework's crates by path (`../framebind/crates/...`, `../framebind/plugins/https/rust`). `Cargo.toml` repeats the framework's profiles (they apply only from the root workspace).
- The documents in `docs/` are dated records: until 2026-11-16 this folder also held the framework, under the placeholder name `ui`, and they use the names and paths of their date.

| Path | What it is |
| --- | --- |
| `crates/memento-core` | Crypto formats and API client. No dependency on the framework |
| `crates/memento-app` | The app's views, built on the framework: today one proof screen (`src/health.rs`) that sends `GET /health` through `memento-app-transport` from a worker thread, started at the first `ui_channel` delivery, and shows the status as fixed text |
| `crates/memento-app-transport` | `PluginTransport` (`PluginTransport::new(https, &ApiConfig, token)`): `memento_core::api::Transport` over the framework's HTTPS plugin (`framebind-plugin-https`), with the app's `User-Agent`, the strict parse of `Retry-After` and `Idempotent-Replayed`, and the mapping of `HttpsError` to `ApiError`; `TransportControl` switches the session's cancel token and deadline. It keeps nothing of a request past the call and logs nothing |
| `crates/memento-app-android` | The app as an Android library (`cdylib`): one `framebind_android::app!` line over `memento-app` |
| `app/framebind-app.properties` | The app's manifest, read by the Gradle plugin `dev.framebind.app` (`../framebind/android/build-logic`): application id `me.mementosite.app`, the Rust crate, `app.allow-screenshots = false`, the API host `app.env.API_HOST = api.mementosite.me` (read by the Rust build and by Kotlin as `BuildConfig.API_HOST`), the HTTPS plugin's entry (`plugin.framebind-plugin-https.module = :plugin-https` and its `.class`) and the one permission, `INTERNET` |
| `app/android/` | The app's own Gradle root (`:app`, and `:host` and `:plugin-https` included from `../framebind/android/host` and `../framebind/plugins/https/android`, their build folders inside `app/android/build/`), built with the framework's wrapper. `:app`'s `MainActivity` lists `HttpsPlugin(setOf(BuildConfig.API_HOST), concurrency = 2)`; its network security config trusts system CAs only and refuses clear text, in debug builds too (`NetworkSecurityConfigTest`); a release build fails unless `app.env.API_HOST` is the production host (`checkReleaseHost`). Its dependencies are not covered by `../framebind/android/gradle/verification-metadata.xml`, which belongs to the framework's root |
| `scripts/e2e-local.sh`, `scripts/e2e-backend.ts` | `memento-core`'s integration tests against a local backend |
| `docs/specs/` | The core's crypto formats and API protocol |
| `docs/plans/` | The core's milestone plans (M1a, M1b, M1c) |

## Commands

Run from `mobile/`. Prefix cargo commands with `CARGO_INCREMENTAL=0`, which keeps `target/` from growing by several GB of incremental cache.

| Task | Command |
| --- | --- |
| Format | `cargo fmt` (check only: `cargo fmt --check`) |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Lint `memento-core` features | `cargo clippy -p memento-core --all-targets --features loopback-http -- -D warnings` and `cargo clippy -p memento-core --all-targets --features loopback-http,http-ureq -- -D warnings` |
| Lint Android-only code | `ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p memento-app-android --all-targets -- -D warnings` (the only check that compiles the app's `cfg(target_os = "android")` code) |
| Test | `cargo test --workspace` |
| Licences, bans, advisories | `cargo deny check` (cargo-deny 0.20.2, config `deny.toml`; advisories need the network) |
| Script syntax | `bash -n scripts/*.sh` |
| Build the app's debug APK | From `mobile/app`: `../../framebind/scripts/build-android.sh debug --app .` (`release` for the release APK; needs `ANDROID_HOME`, and `CARGO_TARGET_DIR` set to the absolute path of `../framebind/target` shares the framework's compiled crates; one build at a time, see the framework's `AGENTS.md`). The APK is `app/android/app/build/outputs/apk/<type>/app-<type>.apk` |
| The app's Kotlin unit tests | `(cd app/android && ../../../framebind/android/gradlew --offline :app:testDebugUnitTest)` |
| `memento-core` against a local backend | `scripts/e2e-local.sh` (needs `bun` and `bun install` at the repo root) |

`memento-core`'s `tests/e2e_*.rs` talk to a real backend and are not built by a plain `cargo test` (each has `required-features = ["loopback-http", "http-ureq"]`). `scripts/e2e-local.sh` starts the backend on a free loopback port against an in-memory MongoDB, then runs `cargo test -p memento-core --features loopback-http,http-ureq -- --ignored`; arguments are passed on as a test filter. `loopback-http` is the only way `memento-core` accepts an `http://` URL; app builds never enable it.

## Rules

1. Commit only when the maintainer asks, or has given a go-ahead for the work at hand, and show what changed first. Never push or stash. Otherwise list the changed files.
2. No AI attribution in commit messages or PR descriptions, ever.
3. No new dependency without asking first.
4. **Ask first** before you touch cryptography, key handling, encrypted formats, or build, CI or release configuration. Most of `memento-core` is crypto, key handling or encrypted formats, so ask before changing it.
5. Tests first; never weaken, ignore or delete a test to make it pass.
6. Never log user text, payloads, keys, tokens or secrets.

## Verify a change

From `mobile/`: `cargo fmt --check`, both feature clippy lines, the workspace clippy line and the NDK clippy line, `cargo test --workspace`, `cargo deny check`, `bash -n scripts/*.sh`. Delete the temporary files your work created.

**`cat` is aliased to `bat`** in this machine's shell: `cat > file <<EOF` writes nothing. Write files with the editor tools or `command cat`.
