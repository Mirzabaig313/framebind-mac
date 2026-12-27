# Memento mobile

The first-party Memento app's own Rust code: the app crates below, and `crates/memento-core`, the client core with the encrypted formats (byte-identical to the website's) and the HTTP API client. It is private and carries no licence.

The UI framework the app is built on, Framebind, is its own Cargo workspace in [`../framebind/`](../framebind/README.md). Three app crates depend on the framework's crates by path: `crates/memento-app` (the app's views: today one proof screen that shows the server's answer to `GET /health`), `crates/memento-app-android` (the Android library) and `crates/memento-app-transport` (`memento-core`'s `Transport` over the framework's HTTPS plugin, `framebind-plugin-https`). The app's manifest is [`app/framebind-app.properties`](app/framebind-app.properties) and its Gradle project is [`app/android/`](app/android/); `../framebind/scripts/build-android.sh debug --app app` (from `mobile/`) builds the APK.

## Checks

From `mobile/`, with `CARGO_INCREMENTAL=0`:

```sh
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cargo clippy -p memento-core --all-targets --features loopback-http -- -D warnings
cargo clippy -p memento-core --all-targets --features loopback-http,http-ureq -- -D warnings
ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p memento-app-android --all-targets -- -D warnings
cargo deny check
bash -n scripts/*.sh
```

## Integration tests against a local backend

`memento-core`'s `tests/e2e_*.rs` talk to a real backend and are not built by a plain `cargo test`. Run them from the repository root (the script finds its own folder):

```sh
mobile/scripts/e2e-local.sh                # all of them
mobile/scripts/e2e-local.sh health_is_ok   # a filter, passed to the test binaries
```

It needs `bun` and the backend's dependencies (`bun install` at the repo root). The script starts `scripts/e2e-backend.ts`, which runs `backend/src/server.ts` on a free loopback port against a one-node in-memory MongoDB replica set, with random secrets and no mail, OAuth, storage or cloud credentials, in an empty temporary directory with `--no-env-file`. It then runs `cargo test -p memento-core --features loopback-http,http-ureq -- --ignored` and stops the backend and MongoDB afterwards, also on Ctrl-C.

The tests read `MEMENTO_E2E_API` and `MEMENTO_E2E_DEV_SECRET` from the harness and fail, rather than pass, when either is missing. Each `tests/e2e_*.rs` has a `[[test]]` entry in `crates/memento-core/Cargo.toml` with `required-features = ["loopback-http", "http-ureq"]`.

`http-ureq` is the `UreqTransport` (ureq on rustls with `ring`, the OS trust store) for desktop, the CLI and these tests. It is off by default and the Android app does not enable it: the app's `Transport` is `memento-app-transport`'s `PluginTransport`, over the framework's HTTPS plugin, which uses the platform HTTPS stack. `loopback-http` is the only way `memento-core` accepts an `http://` URL (to `127.0.0.1`, `[::1]` or `localhost`); app builds never enable it.

## Documents

- [`docs/specs/2026-11-09-rust-core-crypto-formats.md`](docs/specs/2026-11-09-rust-core-crypto-formats.md): the encrypted formats.
- [`docs/specs/2026-11-09-rust-core-api-protocol.md`](docs/specs/2026-11-09-rust-core-api-protocol.md): the API protocol.
- [`docs/plans/`](docs/plans/): the core's milestone plans (M1a, M1b, M1c).
- The overall client design, which covers both the app and the framework, is in [`../framebind/docs/specs/2026-11-09-rust-native-clients-design.md`](../framebind/docs/specs/2026-11-09-rust-native-clients-design.md).
