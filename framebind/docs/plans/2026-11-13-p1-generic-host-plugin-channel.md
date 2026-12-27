# P1: Generic Host and Plugin Channel Implementation Plan

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Any app is "a root view plus a list of plugins" on one generic Android host, and a plugin is safe Rust plus plain Kotlin talking over a named message channel.

**Architecture:** `platform-android` becomes an app-agnostic library; each app is a tiny `cdylib` crate plus a thin Gradle module on top of a `:host` library module. `ui_core::plugin` holds a thread-safe bridge with two front ends (UI callbacks, blocking calls from other threads) and a `NativeSide` trait; the Android host implements `NativeSide` as a queue that one Kotlin pump thread drains through JNI.

**Tech Stack:** Rust 2024 (workspace crates, `jni`, `zeroize`), Kotlin, Gradle, cargo-ndk. No new Rust dependency. JUnit 4 as a `testImplementation` in `:host` (approved in the spec, §7).

**Spec:** `mobile/docs/specs/2026-11-13-components-plugins-design.md` (§5.1, §5.2, §5.3 demo plugin, §5.5, §6 P1, §7). Read it with this plan.

## Global Constraints

- All paths are under `/Users/mirza/Documents/Memento-/mobile/`.
- **Never commit, stage or stash.** Each task ends by listing the changed files.
- No new Rust dependency. `zeroize` is already a dependency of `ui-core`.
- `ui-core` stays `#![forbid(unsafe_code)]`, with no JNI and no Android types. `unsafe` is allowed only in `platform-android` and in the one macro expansion of Task 2.
- A payload is never logged, on either side. `Debug` for anything holding a payload prints the channel, the method and the length only.
- On a **sensitive** channel, every Rust buffer that held a payload is zeroized after delivery or cancel, and the Kotlin bridge zero-fills its `ByteArray`s after handing them over. A sensitive payload is never written to disk.
- Decoding never panics and never trusts a length. Native input is hostile to Rust; calls are hostile to Kotlin.
- Default message limit 1 MiB (`1 << 20`); a channel may raise it. Over the limit is refused on both sides.
- The IME / `PlatformRequest` path (`nativeTakeRequest`, `nativePaste`, `nativeCopied`) is not changed.
- Kotlin never logs. The base activity keeps `FLAG_SECURE` and every current behaviour.
- **No `memento` in framework names** (maintainer, 2026-11-13): the framework gets its own name later. Everything generic uses the neutral placeholder `ui`: Kotlin packages `ui.host` and `ui.plugin.<name>`, channel names `ui.<name>`, crates `platform-android`, `gallery-android`, `plugin-<name>`. No new framework file, type, symbol, doc or log line contains `memento` or `mementosite`. Only the gallery app's own id (`me.mementosite.app`, its `MainActivity` and manifest) keeps it, because that is an app, not the framework.
- Checks after every task (from `mobile/`), all must pass:
  ```sh
  cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
  ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" \
    cargo ndk -t arm64-v8a clippy -p platform-android -p ui-render --all-targets -- -D warnings
  RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps
  cargo deny check
  ```
  From Task 2 on, add `-p gallery-android` to the NDK clippy line (and update the README's copy of it). Tasks that touch Kotlin also run `scripts/build-android.sh debug`, and from Task 6 on `(cd android && ./gradlew :host:testDebugUnitTest)`.
- This shell aliases `cat` to `bat`: write files with the editor tools or `command cat`, never a bare `cat` heredoc.

## Review Focus

1. **A plugin replies twice, or never.** The second reply is ignored and wiped. A call never answered stays pending until its scope ends (UI) or its timeout (blocking); nothing leaks after `close`. Tests: Task 4.
2. **A reply or event for an id or channel Rust doesn't know** (already cancelled, timed out, or forged). Ignored and wiped, no panic. Tests: Task 4.
3. **The activity is destroyed with calls pending** (rotation is handled in place today, but finish and process teardown are not). Every pending call ends with `HostGone`, a parked blocking caller wakes, the pump thread exits, the bridge handle is released once. Tests: Tasks 4, 5 and 6.
4. **A Kotlin plugin throws inside `onCall`.** The call is answered with a plugin error (code `-1`, message = the exception's class name only, never its message), the app does not crash, nothing is logged. Tests: Task 6.
5. **Events arrive faster than the UI thread drains them.** The UI inbox holds at most 1,024 events; beyond that the oldest is dropped (wiped if sensitive) and one `Warning` is raised. Tests: Task 4.

---

## File Structure

| Path | Responsibility |
| --- | --- |
| `crates/ui-core/src/view.rs`, `app.rs` | `Env` gains host-fed signals (Task 1) |
| `crates/ui-core/src/plugin.rs` | module root, re-exports |
| `crates/ui-core/src/plugin/codec.rs` | `Writer`, `Reader`, `DecodeError` (Task 3) |
| `crates/ui-core/src/plugin/bridge.rs` | `PluginBridge`, `NativeSide`, `Outgoing`, `PluginError` (Task 4) |
| `crates/ui-core/src/plugin/channel.rs` | `Channel`, `BlockingChannel`, `CallHandle` (Task 4) |
| `crates/ui-core/src/plugin/testing.rs` | `TestNative`, a fake native side (Task 4) |
| `plugins/codec-vectors.txt` | shared codec vectors, read by Rust and Kotlin tests (Task 3) |
| `crates/platform-android/src/app_spec.rs` | `AppSpec`, the `app!` macro (Task 2) |
| `crates/platform-android/src/plugin_native.rs` | `AndroidNative`: the queue the pump waits on, wire encoding of `Outgoing` (Task 5) |
| `crates/gallery-android/` | the gallery's `cdylib` (Task 2) |
| `android/host/` | Gradle library `:host`, package `ui.host` (Tasks 2, 6) |
| `android/host/src/main/java/ui/host/plugin/` | `Plugin.kt`, `PluginHost.kt`, `PluginCall.kt`, `PluginBridge.kt`, `MessageWriter.kt`, `MessageReader.kt` (Task 6) |
| `plugins/demo/rust/` | crate `plugin-demo` (Task 7) |
| `plugins/demo/android/` | Gradle library `:plugin-demo` (Task 7) |
| `crates/ui-gallery/src/plugins.rs` | the gallery's Plugins page (Task 7) |

---

### Task 1: Host-fed state moves into `Env`

The gallery stops being special: what the host told it through `Gallery` setters becomes signals every app reads.

**Files:**
- Modify: `crates/ui-core/src/view.rs` (`Env`), `crates/ui-core/src/app.rs`, `crates/ui-core/src/lib.rs`
- Modify: `crates/ui-gallery/src/lib.rs` and the pages that read the four values
- Modify: `crates/platform-android/src/host.rs` (call `App` setters instead of `Gallery` setters)
- Test: `crates/ui-core/src/tests.rs` (or the nearest existing test module), `crates/ui-gallery` tests, `host.rs` tests

**Interfaces:**
- Produces, on `Env` (all `pub`):
  - `system_dark: Signal<bool>`: the platform's dark setting, false at start.
  - `dark_override: Signal<Option<bool>>`: the app's own choice, `None` at start. `Env.dark` is always `dark_override.unwrap_or(system_dark)` once either has been set through the API below.
  - `safe_area: Signal<Edges>`: space the system bars cover, in dp, `Edges::ZERO` at start.
  - `color_emoji: Signal<Option<bool>>`: whether emoji draw in colour; `None` until the host has drawn one.
  - `frame_stats: Signal<String>`: the host's statistics line, empty at start.
- Produces, on `App`: `set_system_dark(&mut self, dark: bool)`, `set_safe_area(&mut self, area: Edges)` (NaN, infinite and negative sides become 0, as `Gallery::set_safe_area` does today), `set_color_emoji(&mut self, color: bool)`, `set_frame_stats(&mut self, line: String)`. Each writes its signal only when the value changed, then flushes like `set_dark`.
- `App::set_dark` stays and keeps its behaviour (it writes `Env.dark` directly; tests use it).
- Produces: `ui_gallery::gallery() -> impl View` (no handle). `Gallery::set_system_dark`, `set_stats`, `set_color_emoji`, `set_safe_area` are removed. The theme switch on the page writes `Env.dark_override` (`System` → `None`). The footer shows `"no frames yet"`-style text (today's `NO_STATS`) while `frame_stats` is empty.
- `Env` is `#[non_exhaustive]` if it is not already, so later fields are not breaking.

- [ ] **Step 1: Write failing tests in ui-core**

```rust
#[test]
fn dark_follows_the_system_until_the_app_overrides() {
    let mut app = test_app();               // the suite's existing helper
    let env = app.update(env);              // however the suite reads Env today
    app.set_system_dark(true);
    assert!(app.update(|| env.dark.get_untracked()));
    app.update(|| env.dark_override.set(Some(false)));
    assert!(!app.update(|| env.dark.get_untracked()));
    app.set_system_dark(false);
    app.update(|| env.dark_override.set(None));
    assert!(!app.update(|| env.dark.get_untracked()));
    app.set_system_dark(true);
    assert!(app.update(|| env.dark.get_untracked()));
}

#[test]
fn safe_area_drops_bad_sides() {
    let mut app = test_app();
    app.set_safe_area(Edges { top: f32::NAN, right: -4.0, bottom: f32::INFINITY, left: 8.0 });
    let got = app.update(|| env().safe_area.get_untracked());
    assert_eq!(got, Edges { top: 0.0, right: 0.0, bottom: 0.0, left: 8.0 });
}

#[test]
fn setting_the_same_host_value_requests_no_frame() {
    // set_frame_stats / set_color_emoji / set_safe_area with the current value:
    // App::next_deadline_ns() and the dirty state are unchanged.
}
```

- [ ] **Step 2: Run** `cargo test -p ui-core` **and see them fail** (missing fields and methods).
- [ ] **Step 3: Implement the `Env` fields and the four `App` setters.** `dark` is kept in step by an effect made with the `Env`, reading `dark_override` and `system_dark`.
- [ ] **Step 4: Move the gallery onto `Env`.** Keep every existing gallery test's meaning: tests that called `Gallery` setters call the `App` setters instead.
- [ ] **Step 5: Update `Host`** to call `App::set_system_dark`, `set_safe_area`, `set_color_emoji`, `set_frame_stats`. `Host` no longer stores a `Gallery`; it still builds `ui_gallery::gallery()` as its root (Task 2 removes that).
- [ ] **Step 6: Run the global checks.** All pass; `platform-android`'s 124 tests keep passing.
- [ ] **Step 7: List the changed files.**

---

### Task 2: Split the host from the app (Rust and Kotlin)

**Files:**
- Create: `crates/platform-android/src/app_spec.rs`
- Create: `crates/gallery-android/Cargo.toml`, `crates/gallery-android/src/lib.rs`
- Modify: `crates/platform-android/Cargo.toml` (`crate-type = ["rlib"]`, lib name `platform_android`, drop the `ui-gallery` dependency; it becomes a dev-dependency for tests), `src/lib.rs`, `src/host.rs`, `src/test_support.rs`
- Modify: workspace `Cargo.toml` (member), `scripts/build-android.sh`, `scripts/measure.sh` if it names the crate, `README.md`
- Create: `android/host/build.gradle.kts`, `android/host/src/main/AndroidManifest.xml`
- Move: `android/app/src/main/java/me/mementosite/app/{NativeBridge,UiSurfaceView,RustInputConnection,Clipboard}.kt` → `android/host/src/main/java/ui/host/`
- Create: `android/host/src/main/java/ui/host/HostActivity.kt` (the body of today's `MainActivity`)
- Modify: `android/app/src/main/java/me/mementosite/app/MainActivity.kt`, `android/app/build.gradle.kts`, `android/settings.gradle.kts`
- Check: `vendor/accesskit_android` for any class path it expects from the app.

**Interfaces:**
- Produces (Rust):
  ```rust
  // platform-android/src/app_spec.rs
  /// What an app gives the host. `#[non_exhaustive]`; build with `AppSpec::new`.
  pub struct AppSpec { /* root builder */ }
  impl AppSpec {
      pub fn new<V: View + 'static>(root: impl FnOnce() -> V + 'static) -> AppSpec;
  }
  /// Declares the app. Use once, in the app's cdylib crate:
  /// `platform_android::app!(|| platform_android::AppSpec::new(ui_gallery::gallery));`
  #[macro_export] macro_rules! app { ... }
  ```
  The macro expands to one exported function, `#[unsafe(no_mangle)] pub extern "Rust" fn __platform_android_app() -> $crate::AppSpec`. `platform-android` declares it in an `extern "Rust"` block and calls it in `nativeCreate`; both sit under `cfg(target_os = "android")`, so host test binaries (which have no app) never reference the symbol. This is the only `unsafe` an app crate carries, and the app author writes none by hand; say so in the macro's doc.
  ```rust
  // host.rs
  impl Host { pub fn new(fonts: FontCollection, log: Log, spec: AppSpec) -> Host; }
  ```
- JNI symbols are renamed from `Java_me_mementosite_app_NativeBridge_*` to `Java_ui_host_NativeBridge_*`. They stay in `platform-android` (an `rlib`); the app's `cdylib` exports them because it links the crate. Verify with `nm -D` (Step 6).
- Produces (Kotlin):
  ```kotlin
  package ui.host
  abstract class HostActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
      /** The app's native library, without `lib` and `.so`. */
      protected abstract val nativeLibrary: String
  }
  ```
  `HostActivity` loads `nativeLibrary` before its first `NativeBridge` call (today's `System.loadLibrary` site moves; it can no longer sit in a `companion object` initialiser).
- `:app`'s `MainActivity` becomes `class MainActivity : HostActivity() { override val nativeLibrary = "gallery_android" }`.
- (Execution, Task 2) `HostActivity` also has `protected open val allowScreenshots: Boolean get() = false`: `:host` cannot see the app's `BuildConfig.ALLOW_SCREENSHOTS`, so `FLAG_SECURE` is on unless the app overrides it; `MainActivity` overrides it from its `BuildConfig`.
- (Execution, Task 2) The host's logcat tag is `UiHost` and its render thread is named `ui-render` (renamed from the Memento names under the no-`memento` rule). Each app crate carries a `build.rs` that links with `-Wl,--no-undefined` on Android, so a missing `app!` is a link error.
- `crates/gallery-android`: `crate-type = ["cdylib"]`, lib name `gallery_android`, dependencies `platform-android` and `ui-gallery`, body = the one `app!` line.
- `scripts/build-android.sh` builds `-p gallery-android`; `jniLibs` stays under `android/app/src/main/jniLibs`. Delete the old `libmemento_android.so` files from `jniLibs` so no stale library ships.

- [ ] **Step 1: Write the failing host test** in `host.rs`:

```rust
#[test]
fn the_host_runs_any_root_view() {
    // A root that is not the gallery: one labelled button.
    let spec = AppSpec::new(|| button("Only me"));
    let (mut host, probe, _) = attached_with(spec);      // extend the existing `attached()` helper
    draw(&mut host, &probe, 0);
    let tree = host.app.accessibility_tree();
    assert!(node_labelled(&tree, "Only me").is_some());
    assert!(node_labelled(&tree, "Widget gallery").is_none());
}
```
(`ui-widgets` is already a dev-dependency of `platform-android`.)

- [ ] **Step 2: Run** `cargo test -p platform-android the_host_runs_any_root_view` **and see it fail.**
- [ ] **Step 3: Implement `AppSpec`, the macro, and `Host::new(fonts, log, spec)`.** The existing `attached()` test helper passes `AppSpec::new(ui_gallery::gallery)`, so the other tests are unchanged.
- [ ] **Step 4: Create `gallery-android`, switch `platform-android` to an `rlib`, rename the JNI symbols, update the build script and README** (the crate list, the build notes, the NDK clippy line).
- [ ] **Step 5: Create the `:host` Gradle module and move the Kotlin files.** `:host` is an Android library (`namespace = "ui.host"`, same `minSdk` and `compileSdk` as `:app`). `:app` depends on `project(":host")`. Whatever `:app`'s manifest declares for the activity (theme, `configChanges`, `windowSoftInputMode`) stays on `:app`'s activity entry.
- [ ] **Step 6: Build and verify.**
  - `scripts/build-android.sh debug` succeeds.
  - `nm -D android/app/src/main/jniLibs/arm64-v8a/libgallery_android.so | grep -c Java_ui_host_NativeBridge_` equals the number of `external fun` lines in `NativeBridge.kt`.
  - `unzip -l android/app/build/outputs/apk/debug/app-debug.apk | grep '\.so'` lists `libgallery_android.so` and no `libmemento_android.so`.
- [ ] **Step 7: Run the global checks.**
- [ ] **Step 8: List the changed files.** State that the on-device run is Task 8's.

---

### Task 3: The message codec (Rust) and the shared vectors

**Files:**
- Create: `crates/ui-core/src/plugin.rs`, `crates/ui-core/src/plugin/codec.rs`
- Create: `plugins/codec-vectors.txt`
- Modify: `crates/ui-core/src/lib.rs` (`pub mod plugin;`)

**Interfaces:**
- Wire layout (fixed here so Kotlin matches): little-endian. `u8`, `u32`, `u64`, `i64`, `f64` fixed width. `bool` = one byte, 0 or 1; anything else is an error. `bytes` and `str` = `u32` length then the data; `str` must be valid UTF-8. `list` = `u32` count, then the items. `option` = one byte, 0 (none) or 1 (some, value follows).
- Produces:
  ```rust
  pub struct Writer { /* Vec<u8>, sensitive: bool */ }
  impl Writer {
      pub fn new() -> Writer;
      /// The buffer is zeroized on drop and when it regrows.
      pub fn sensitive() -> Writer;
      pub fn u8(&mut self, v: u8) -> &mut Writer;      // and u32, u64, i64, f64, bool
      pub fn bytes(&mut self, v: &[u8]) -> &mut Writer;
      pub fn str(&mut self, v: &str) -> &mut Writer;
      pub fn list_len(&mut self, n: u32) -> &mut Writer;
      pub fn none(&mut self) -> &mut Writer;
      pub fn some(&mut self) -> &mut Writer;
      pub fn finish(self) -> Vec<u8>;
  }
  pub struct Reader<'a> { /* &'a [u8], position */ }
  impl<'a> Reader<'a> {
      pub fn new(bytes: &'a [u8]) -> Reader<'a>;
      pub fn u8(&mut self) -> Result<u8, DecodeError>;   // and u32, u64, i64, f64, bool
      pub fn bytes(&mut self) -> Result<&'a [u8], DecodeError>;
      pub fn str(&mut self) -> Result<&'a str, DecodeError>;
      /// The count, refused when `count * min_item_bytes` exceeds what is left.
      pub fn list_len(&mut self, min_item_bytes: usize) -> Result<u32, DecodeError>;
      /// Whether a value follows.
      pub fn option(&mut self) -> Result<bool, DecodeError>;
      /// Errors with `Trailing` when bytes are left.
      pub fn finish(self) -> Result<(), DecodeError>;
  }
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  #[non_exhaustive]
  pub enum DecodeError { Truncated, BadBool, BadTag, BadUtf8, TooLong, Trailing }
  ```
- `plugins/codec-vectors.txt`: one vector per line, `#` comments allowed, format `ops => hex`. `ops` is a comma-separated list of `kind=value`: `u8=7`, `u32=4294967295`, `u64=…`, `i64=-1`, `f64=1.5`, `bool=1`, `bytes=0a0b` (hex), `str=héllo ☃` (no comma or `=>` inside; one vector uses `str=` empty), `list=3`, `none`, `some`. At least 16 vectors: every kind at its minimum and maximum, an empty string, an empty byte string, a 4-byte UTF-8 character, a nested `some` + `list` + items, and one long mixed message.
- A second section after a line `# invalid` lists hex strings that must fail, as `read-ops => hex => Error`: truncated integer, length past the end, bool 2, option tag 2, invalid UTF-8, list count larger than the remaining bytes, trailing byte.

- [ ] **Step 1: Write the vectors file and the failing tests**

```rust
#[test] fn every_vector_encodes_to_its_hex_and_decodes_back() { /* parse the file, run Writer, compare, run Reader, compare */ }
#[test] fn every_invalid_vector_fails_with_its_error() { /* never a panic */ }
#[test] fn no_prefix_of_a_valid_message_panics() {
    // For each valid vector and each cut 0..len: reading its ops returns Ok or Err, never panics.
}
#[test] fn a_huge_length_does_not_allocate() {
    let mut r = Reader::new(&[0xff, 0xff, 0xff, 0xff, 1, 2, 3]);
    assert_eq!(r.bytes(), Err(DecodeError::Truncated));
    let mut r = Reader::new(&[0xff, 0xff, 0xff, 0xff]);
    assert_eq!(r.list_len(1), Err(DecodeError::TooLong));
}
#[test] fn a_sensitive_writer_wipes_what_it_held() { /* the counting pattern of ui-text atlas.rs `wiped_by` */ }
```
The tests find the file with `concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugins/codec-vectors.txt")`.

- [ ] **Step 2: Run** `cargo test -p ui-core plugin::codec` **and see them fail.**
- [ ] **Step 3: Implement `Writer` and `Reader`.**
- [ ] **Step 4: Run the tests, then the global checks.**
- [ ] **Step 5: List the changed files.**

---

### Task 4: The channel core in `ui-core`

**Files:**
- Create: `crates/ui-core/src/plugin/bridge.rs`, `channel.rs`, `testing.rs`
- Modify: `crates/ui-core/src/plugin.rs`, `crates/ui-core/src/app.rs`, `crates/ui-core/src/warnings.rs` (one new `Warning` variant, `PluginEventsDropped { channel: String }`)
- Test: `crates/ui-core/src/plugin/tests.rs`

**Interfaces:**
- Consumes: `codec` from Task 3; the runtime's `extension::<T>()`, `on_cleanup`, `signal` (existing).
- Produces:
  ```rust
  #[derive(Debug, Clone, PartialEq, Eq)]
  #[non_exhaustive]
  pub enum PluginError {
      /// No native side is registered under the channel's name.
      Missing,
      UnknownMethod,
      BadMessage,
      /// The message is over the channel's limit.
      TooLarge,
      /// The plugin's own failure.
      Plugin { code: i32, message: String },
      Cancelled,
      TimedOut,
      /// The host went away with the call pending.
      HostGone,
  }

  /// What Rust sends to the native side. `Debug` prints lengths, never payloads.
  #[non_exhaustive]
  pub enum Outgoing {
      Call { id: u64, channel: &'static str, method: u32, sensitive: bool, payload: Vec<u8> },
      Cancel { id: u64, channel: &'static str },
      Listen { channel: &'static str },
      Unlisten { channel: &'static str },
  }

  /// The native end of every channel. The Android host forwards to Kotlin; tests use `TestNative`.
  pub trait NativeSide: Send + Sync {
      fn send(&self, message: Outgoing);
  }

  /// Thread-safe. One per `App`; `Clone` shares it.
  #[derive(Clone)]
  pub struct PluginBridge { /* Arc */ }
  impl PluginBridge {
      pub fn set_native(&self, native: Arc<dyn NativeSide>);
      /// Any thread. Unknown, cancelled or already-answered ids are ignored (and wiped).
      /// Returns true when a UI callback is now waiting for `App::deliver_plugin`.
      pub fn reply(&self, id: u64, result: Result<Vec<u8>, PluginError>) -> bool;
      /// Any thread. Dropped when nobody listens. Returns true when queued for the UI thread.
      pub fn event(&self, channel: &str, event: u32, payload: Vec<u8>) -> bool;
      /// Ends every pending call with `HostGone`, wakes blocked callers, refuses new calls.
      pub fn close(&self);
  }

  /// A plugin's channel. `Copy`; declare it as a `const` in the plugin crate.
  #[derive(Clone, Copy, Debug)]
  pub struct Channel { /* name, sensitive, max_message */ }
  impl Channel {
      pub const fn new(name: &'static str) -> Channel;          // not sensitive, 1 MiB
      pub const fn sensitive(self) -> Channel;
      pub const fn max_message(self, bytes: usize) -> Channel;
      pub const fn name(&self) -> &'static str;

      /// UI thread, inside the runtime. `on_reply` runs once on the UI thread, in
      /// `App::deliver_plugin`, unless the calling scope ends first: then the native side
      /// gets `Outgoing::Cancel` and `on_reply` never runs.
      pub fn call(&self, method: u32, payload: Vec<u8>,
                  on_reply: impl FnOnce(Result<Vec<u8>, PluginError>) + 'static) -> CallHandle;
      /// `None` while pending, then the result.
      pub fn call_signal(&self, method: u32, payload: Vec<u8>)
          -> Signal<Option<Result<Vec<u8>, PluginError>>>;
      /// UI thread. `on_event` runs for each event while the calling scope lives. The first
      /// listener on a channel sends `Outgoing::Listen`; the last one leaving sends `Unlisten`.
      pub fn listen(&self, on_event: impl FnMut(u32, &[u8]) + 'static);
      /// UI thread, inside the runtime: a handle other threads may use.
      pub fn blocking(&self) -> BlockingChannel;
  }
  pub struct CallHandle { /* id */ }
  impl CallHandle { pub fn cancel(self); }

  /// `Send + Sync + Clone`.
  pub struct BlockingChannel { /* bridge, channel */ }
  impl BlockingChannel {
      /// Parks the calling thread until the reply, `timeout`, or `close`. Never call it on
      /// the UI thread (a debug assertion; the bridge records the UI thread's id).
      /// On timeout the native side gets `Outgoing::Cancel`.
      pub fn call(&self, method: u32, payload: Vec<u8>, timeout: Duration)
          -> Result<Vec<u8>, PluginError>;
  }

  // plugin/testing.rs: always compiled, for plugin crates' and apps' tests.
  /// A fake native side: records what Rust sent and lets the test answer.
  pub struct TestNative { /* Mutex<Vec<Outgoing>> */ }
  impl TestNative {
      pub fn install(app: &mut App) -> Arc<TestNative>;       // set_native on the app's bridge
      pub fn take(&self) -> Vec<Outgoing>;                     // sent since the last take
      /// Answers every later `Call` on `channel` at once with `f(method, payload)`.
      pub fn answer(&self, channel: &'static str,
                    f: impl Fn(u32, &[u8]) -> Result<Vec<u8>, PluginError> + Send + Sync + 'static);
  }
  ```
- Produces, on `App`:
  ```rust
  pub fn plugin_bridge(&self) -> PluginBridge;
  /// Runs waiting reply callbacks and event listeners. Returns whether any ran.
  pub fn deliver_plugin(&mut self) -> bool;
  /// Whether `deliver_plugin` has work.
  pub fn plugin_work_pending(&self) -> bool;
  ```
  `App::frame` calls `deliver_plugin` first, so a host that only draws frames still delivers. Dropping the `App` calls `close()`.
- (Execution, Task 4 review) Replies are handed over as `ui_core::plugin::Payload`, not `Vec<u8>`: it derefs to `[u8]`, zeroizes on drop when its channel is sensitive, prints only its length in `Debug`, and has an explicit `into_vec()` opt-out. So `on_reply` takes `Result<Payload, PluginError>`, `call_signal` returns `Signal<Option<Result<Payload, PluginError>>>`, and `BlockingChannel::call` returns `Result<Payload, PluginError>`. `PluginBridge::reply` and `TestNative::answer` still take `Vec<u8>`. `Warning` is a `Copy` struct with a kind and a count, so dropped events are the kind `"PluginEventsDropped"` without the channel name.
- Rules the tests pin:
  - A call after `close` is answered `HostGone` through the normal delivery path (never synchronously inside `call`). (Execution, revised after the Task 5 review:) a UI call made before the first native side is set is not answered `Missing` at once but held, up to 256 (`MAX_HELD_CALLS`), and `set_native` sends the held calls after the replayed `Listen`s; a delivery while no native side was ever set answers them `Missing`, through the same delivery path, and so is a UI call past the 256th held one. A blocking call is never held: with no native side it fails `Missing` at once. See "Execution notes".
  - A payload over `max_message` is refused in `call` (`TooLarge`, delivered the same way) and nothing is sent. A reply over the limit becomes `TooLarge`.
  - Call ids start at 1 and only grow; the UI and blocking front ends share the counter.
  - Sensitive channel: the payload in a delivered or discarded reply or event is zeroized after the callback returns; `Outgoing::Call.payload` is zeroized by whoever consumes it (`TestNative::take` hands it over, so tests see it; `Drop for Outgoing` wipes a sensitive one).
  - The UI inbox holds at most 1,024 events (`MAX_PENDING_EVENTS`); see Review Focus 5.

- [ ] **Step 1: Write the failing tests** in `plugin/tests.rs` (names are the contract; each uses `TestNative` and a real `App` from the suite's helper):

```rust
const ECHO: Channel = Channel::new("test.echo");
const SECRET: Channel = Channel::new("test.secret").sensitive();

#[test] fn a_call_is_sent_and_its_reply_runs_the_callback_once()
// take() == [Call{id:1, channel:"test.echo", method:7, sensitive:false, payload:[1,2]}];
// bridge.reply(1, Ok(vec![9])) returns true; callback not yet run; app.deliver_plugin() == true;
// callback saw Ok([9]); a second reply(1, ..) returns false and deliver_plugin() == false.
#[test] fn a_call_without_a_native_side_fails_with_missing_on_delivery()
#[test] fn an_oversized_payload_is_refused_and_not_sent()          // Channel::new("t").max_message(4), 5 bytes → TooLarge, take() empty
#[test] fn an_oversized_reply_becomes_too_large()
#[test] fn ending_the_scope_cancels_the_call_and_tells_the_native_side()
// dispose the scope → take() ends with Cancel{id:1,..}; reply(1, Ok(..)) returns false; callback never ran.
#[test] fn call_handle_cancel_does_the_same()
#[test] fn call_signal_goes_from_none_to_the_result()
#[test] fn the_first_listener_sends_listen_and_the_last_leaving_sends_unlisten()
// two listeners in two scopes: one Listen; drop one scope: nothing; drop the other: one Unlisten.
#[test] fn events_reach_every_listener_in_order_and_none_without_listeners()
// event() with no listener returns false.
#[test] fn a_reply_for_an_unknown_id_is_ignored()
#[test] fn more_than_1024_pending_events_drop_the_oldest_and_warn_once()
// 1,030 events before a delivery → listener sees events 6..1030 in order; app.take_warnings() has exactly one PluginEventsDropped.
#[test] fn a_blocking_call_from_another_thread_gets_its_reply()
// spawn a thread that calls; main thread loops take() until the Call appears, then reply; join == Ok(..).
#[test] fn a_blocking_call_times_out_and_cancels()                  // 20 ms timeout → Err(TimedOut); take() has Call then Cancel
#[test] fn close_ends_ui_and_blocking_calls_with_host_gone()
#[test] fn dropping_the_app_closes_the_bridge()
#[test] fn sensitive_payloads_are_wiped_after_delivery_and_after_cancel()   // counting pattern, both paths
#[test] fn debug_output_never_shows_a_payload()
// format!("{:?}", Outgoing::Call{payload: b"hunter2".to_vec(), ..}) contains "len: 7" and not "hunter2" nor its bytes.
#[test] fn answer_replies_through_the_normal_path()                 // TestNative::answer
```
Blocking-call tests use real threads and a reply, never a sleep longer than the 20 ms timeout case.

- [ ] **Step 2: Run** `cargo test -p ui-core plugin::` **and see them fail.**
- [ ] **Step 3: Implement `bridge.rs`** (`Mutex` + `Condvar`; pending-call table keyed by id with either a UI slot or a blocking slot; the UI inbox).
- [ ] **Step 4: Implement `channel.rs` and the `App` methods.** The UI-thread callback table is a runtime extension (as `Outbox` is), keyed by call id; `on_cleanup` of the calling scope cancels.
- [ ] **Step 5: Implement `testing.rs`.**
- [ ] **Step 6: Run the tests, then the global checks.** Also `cargo test -p ui-core plugin:: -- --test-threads=1` and with the default threads, three times each: the blocking tests must not flake.
- [ ] **Step 7: List the changed files.**

---

### Task 5: The Android native side and its JNI

**Files:**
- Create: `crates/platform-android/src/plugin_native.rs`
- Modify: `crates/platform-android/src/lib.rs` (JNI functions), `src/host.rs`
- Test: in `plugin_native.rs` and `host.rs`

**Interfaces:**
- Consumes: `PluginBridge`, `NativeSide`, `Outgoing`, `PluginError`, `Writer`, `Reader` (Tasks 3, 4).
- Produces:
  ```rust
  /// The queue Kotlin's pump thread waits on. Not Android-only: its tests run on the host.
  pub struct AndroidNative { /* Mutex<VecDeque<Outgoing>>, Condvar, closed, bridge */ }
  impl AndroidNative {
      pub fn new(bridge: PluginBridge) -> Arc<AndroidNative>;
      /// Blocks until a message is queued; `None` once closed. The bytes are `encode(message)`.
      pub fn wait(&self) -> Option<Vec<u8>>;
      pub fn close(&self);                 // wakes `wait`, then `bridge.close()`
      pub fn bridge(&self) -> &PluginBridge;
  }
  impl NativeSide for AndroidNative { fn send(&self, message: Outgoing); }
  /// Wire form of an `Outgoing`, with the Task 3 codec:
  /// u8 kind (0 call, 1 cancel, 2 listen, 3 unlisten), then
  /// call: u64 id, str channel, u32 method, bool sensitive, bytes payload;
  /// cancel: u64 id, str channel;  listen / unlisten: str channel.
  pub fn encode(message: &Outgoing) -> Vec<u8>;

  /// Reply status codes shared with Kotlin.
  pub const REPLY_OK: i32 = 0;
  pub const REPLY_UNKNOWN_METHOD: i32 = 1;
  pub const REPLY_BAD_MESSAGE: i32 = 2;
  pub const REPLY_PLUGIN_ERROR: i32 = 3;
  pub const REPLY_MISSING: i32 = 4;
  pub const REPLY_HOST_GONE: i32 = 5;
  /// Added in the final-review fix wave (see "Execution notes"): Kotlin refused a reply or a
  /// call over the plugin's `maxMessage`.
  pub const REPLY_TOO_LARGE: i32 = 6;
  /// Any other status is `BadMessage`. `message` is cut to 256 chars.
  pub fn reply_result(status: i32, code: i32, message: Option<String>, payload: Option<Vec<u8>>)
      -> Result<Vec<u8>, PluginError>;
  ```
- `Host` makes one `AndroidNative` in `Host::new`, sets it on the app's bridge, and exposes `pub fn plugin_native(&self) -> Arc<AndroidNative>`. `Host::frame` already delivers through `App::frame`. Where the host today turns "the app wants a frame" into `frame_due`, it also treats `app.plugin_work_pending()` as wanting one.
- JNI (in `NativeBridge`, all through `guarded`):
  ```kotlin
  /** Main thread. A handle for the functions below; release it with nativePluginRelease. */
  @JvmStatic external fun nativePluginBridge(host: Long): Long
  /** Pump thread. Blocks; null once closed. */
  @JvmStatic external fun nativePluginWait(bridge: Long): ByteArray?
  /** Any thread. True when the main thread must call nativePluginDeliver. */
  @JvmStatic external fun nativePluginReply(bridge: Long, id: Long, status: Int, code: Int, message: String?, payload: ByteArray?): Boolean
  /** Any thread. True when the main thread must call nativePluginDeliver. */
  @JvmStatic external fun nativePluginEvent(bridge: Long, channel: String, event: Int, payload: ByteArray): Boolean
  /** Main thread. True when a frame is wanted. */
  @JvmStatic external fun nativePluginDeliver(host: Long): Boolean
  /** Main thread. Wakes the pump (nativePluginWait returns null) and fails pending calls. */
  @JvmStatic external fun nativePluginClose(bridge: Long)
  /** After the pump thread has ended. Frees the handle; using it again is a bug. */
  @JvmStatic external fun nativePluginRelease(bridge: Long)
  ```
  The `bridge` handle is `Arc::into_raw` of an `Arc<AndroidNative>` (a clone; the host keeps its own). `nativePluginWait`, `Reply`, `Event` and `Close` never touch `Host`: the pump thread must not reach UI-thread state. Incoming `payload` arrays are copied into a `Vec` that the bridge wipes for sensitive channels; `nativePluginWait`'s outgoing bytes for a sensitive call are zeroized in Rust after the copy into the Java array.
  A payload longer than the largest limit any channel declared cannot be known here, so JNI refuses only arrays over 64 MiB (`MAX_JNI_PAYLOAD`), and the bridge applies the channel's limit.

- [ ] **Step 1: Write the failing tests**

```rust
// plugin_native.rs
#[test] fn encode_matches_the_wire_layout()
// Call{id:1, channel:"a.b", method:7, sensitive:true, payload:[9]} ==
// [0, 1,0,0,0,0,0,0,0, 3,0,0,0,b'a',b'.',b'b', 7,0,0,0, 1, 1,0,0,0,9]; one assertion per kind.
#[test] fn wait_returns_messages_in_order_then_none_after_close()   // a thread waits; send twice; close
#[test] fn close_wakes_a_waiting_thread()
#[test] fn reply_result_maps_every_status()
// (0,_,_,Some(p)) → Ok(p); (0,_,_,None) → Ok(vec![]); 1 → UnknownMethod; 2 → BadMessage;
// (3, 42, Some("no")) → Plugin{code:42,message:"no"}; 4 → Missing; 5 → HostGone; 99 → BadMessage;
// a 1,000-char message is cut to 256 chars.
// host.rs
#[test] fn a_plugin_call_from_the_app_reaches_the_native_queue_and_its_reply_wants_a_frame()
// root view makes a Channel call in its builder; host.plugin_native().wait() yields the encoded Call;
// bridge().reply(1, Ok(..)) == true; host.frame(..) runs the callback (a signal the test reads).
#[test] fn destroying_the_host_closes_the_native_side()             // drop(host) → wait() == None
```

- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement `plugin_native.rs` and the `Host` wiring.**
- [ ] **Step 4: Implement the seven JNI functions**, following `guarded` and the existing exception-clearing pattern. Add the `external fun` declarations to `NativeBridge.kt` now (unused until Task 6) so the `nm` count of Task 2 stays equal.
- [ ] **Step 5: Run the tests, the global checks (NDK clippy matters here), and `scripts/build-android.sh debug`.**
- [ ] **Step 6: List the changed files.**

---

### Task 6: The Kotlin plugin bridge

**Files:**
- Create: `android/host/src/main/java/ui/host/plugin/{Plugin,PluginHost,PluginCall,PluginBridge,MessageWriter,MessageReader}.kt`
- Modify: `android/host/src/main/java/ui/host/HostActivity.kt`, `android/host/build.gradle.kts` (JUnit 4 `testImplementation`, pinned to an exact version; the vectors file as a test resource: `sourceSets["test"].resources.srcDir("../../plugins")`)
- Test: `android/host/src/test/java/ui/host/plugin/{CodecTest,PluginBridgeTest}.kt`

**Interfaces:**
- Consumes: the JNI functions and status codes of Task 5; the wire layouts of Tasks 3 and 5.
- Produces:
  ```kotlin
  package ui.host.plugin

  interface Plugin {
      /** The channel name; the Rust side's `Channel::new` uses the same string. */
      val channel: String
      /** True: calls run on the main thread. False: on the bridge's background executor. */
      val runsOnMain: Boolean get() = true
      fun onAttach(host: PluginHost) {}
      fun onDetach() {}
      fun onForeground(foreground: Boolean) {}
      fun onCall(call: PluginCall)
      fun onCancel(callId: Long) {}
      fun onListen() {}
      fun onUnlisten() {}
  }

  /** One call. Exactly one of the reply methods takes effect; later ones are ignored. Thread-safe. */
  class PluginCall internal constructor(val id: Long, val method: Int, val payload: ByteArray, val sensitive: Boolean) {
      fun reply(payload: ByteArray = EMPTY)
      fun error(code: Int, message: String)
      fun unknownMethod()
      fun badMessage()
  }

  interface PluginHost {
      val activity: Activity
      /** Any thread. Dropped while Rust is not listening. */
      fun emit(event: Int, payload: ByteArray)
      fun requestPermission(permission: String, result: (granted: Boolean) -> Unit)
      fun startForResult(intent: Intent, result: (resultCode: Int, data: Intent?) -> Unit)
  }

  class MessageWriter { fun u8(v: Int); fun u32(v: Long); fun u64(v: Long); fun i64(v: Long); fun f64(v: Double); fun bool(v: Boolean); fun bytes(v: ByteArray); fun str(v: String); fun listLen(n: Int); fun none(); fun some(); fun finish(): ByteArray }
  class MessageReader(bytes: ByteArray) { /* same names, each throws DecodeException(kind) */ fun finish() }
  class DecodeException(val kind: Kind) : Exception() { enum class Kind { Truncated, BadBool, BadTag, BadUtf8, TooLong, Trailing } }
  ```
  Each writer method returns `this`. `u64` is carried in a `Long` (its bit pattern).
- `HostActivity` gains `protected open val plugins: List<Plugin> get() = emptyList()`.
- `PluginBridge` (internal to `:host`), behaviour the tests pin:
  - Built in `HostActivity` after `nativeCreate`: takes the bridge handle (`nativePluginBridge`), calls `onAttach` on each plugin in list order, starts one pump thread named `plugin-pump`.
  - Two plugins with one `channel`, or an empty channel name, throw `IllegalStateException` at start-up, before the pump starts.
  - The pump loops on `nativePluginWait`, decodes with `MessageReader`, and dispatches to the plugin's thread (main `Handler`, or a single background executor). A message that fails to decode is dropped; a `Call` for an unregistered channel is answered `REPLY_MISSING`.
  - A plugin that throws in `onCall` gets the call answered with `REPLY_PLUGIN_ERROR`, code `-1`, message = the exception's class simple name. Throws in the other hooks are swallowed. Nothing is logged.
  - `PluginCall`'s reply methods call `nativePluginReply`; when it returns true, the bridge posts to the main thread: `if (NativeBridge.nativePluginDeliver(host)) scheduleFrame()`, using the activity's existing frame-scheduling function. `emit` does the same with `nativePluginEvent`, and is a no-op unless the plugin is between `onListen` and `onUnlisten`.
  - For a sensitive call, the bridge zero-fills the reply `ByteArray` after `nativePluginReply` returns and the call's `payload` after `onCall` returns for a main-thread plugin, or after the reply for a background one.
  - `onForeground` is forwarded from where the activity calls `nativeForeground`.
  - Shutdown, from the activity's destroy path, before `nativeDestroy`: `nativePluginClose` → join the pump (at most 2 s) → `onDetach` on each plugin in reverse order → `nativePluginRelease`. After close, late `reply` and `emit` calls are no-ops and never touch the released handle.
  - `requestPermission` and `startForResult` route through `HostActivity.onRequestPermissionsResult` / `onActivityResult` with request codes the bridge allocates from 0x7000 upward.
- To be testable on the JVM, `PluginBridge` talks to native code through an internal interface (`internal interface NativePlugin { wait, reply, event, deliver, close, release }`); production passes one that forwards to `NativeBridge`, tests pass a fake with a queue.

- [ ] **Step 1: Write the failing JVM tests**

```kotlin
// CodecTest
@Test fun everyVectorEncodesToItsHexAndDecodesBack()        // reads /codec-vectors.txt from resources
@Test fun everyInvalidVectorFailsWithItsKind()
@Test fun noPrefixOfAValidMessageThrowsAnythingButDecodeException()
// PluginBridgeTest (fake NativePlugin, plugins run "on main" through an injected direct executor)
@Test fun aCallReachesItsPluginAndTheReplyGoesBackOnce()     // second reply() is ignored: fake saw one reply
@Test fun aCallForAnUnknownChannelIsAnsweredMissing()        // status 4
@Test fun aPluginThatThrowsIsAnsweredWithItsClassNameOnly()  // status 3, code -1, message "IllegalStateException"
@Test fun cancelListenAndUnlistenReachThePlugin()
@Test fun emitIsDroppedUnlessListening()
@Test fun duplicateChannelNamesFailAtStartUp()
@Test fun anUndecodableMessageIsDroppedAndThePumpKeepsRunning()
@Test fun sensitivePayloadsAreZeroFilledAfterUse()           // the arrays the test handed in are all zero afterwards
@Test fun shutdownClosesJoinsDetachesInReverseAndReleasesOnce()
@Test fun repliesAfterShutdownDoNotTouchNative()
```

- [ ] **Step 2: Run** `(cd android && ./gradlew :host:testDebugUnitTest)` **and see them fail.**
- [ ] **Step 3: Implement the codec classes**, then the bridge, then wire it into `HostActivity`.
- [ ] **Step 4: Run the JVM tests, `scripts/build-android.sh debug`, and the global checks.**
- [ ] **Step 5: Update `README.md`:** the `:host` test command in the Checks section, and a short "Plugins" section (what a plugin is, the two halves, how an app lists one).
- [ ] **Step 6: List the changed files.**

---

### Task 7: The demo plugin, the gallery page, and the permission allowlist

**Files:**
- Create: `plugins/demo/rust/Cargo.toml`, `plugins/demo/rust/src/lib.rs` (crate `plugin-demo`, `#![forbid(unsafe_code)]`, depends on `ui-core` only, licence fields from the workspace)
- Create: `plugins/demo/android/build.gradle.kts`, `plugins/demo/android/src/main/AndroidManifest.xml`, `plugins/demo/android/src/main/java/ui/plugin/demo/DemoPlugin.kt` (module `:plugin-demo`, depends on `:host`, declares no permission)
- Create: `crates/ui-gallery/src/plugins.rs`; modify the gallery's home page list and `Cargo.toml`
- Modify: workspace `Cargo.toml`, `android/settings.gradle.kts`, `android/app/build.gradle.kts`, `android/app/src/main/java/me/mementosite/app/MainActivity.kt`
- Create: `android/app/permissions.allowlist` and a Gradle task in `android/app/build.gradle.kts`
- Modify: `README.md`, `deny.toml` only if `cargo deny check` asks for it

**Interfaces:**
- Consumes: `Channel`, `PluginError`, `Writer`, `Reader`, `TestNative` (Tasks 3, 4); `Plugin`, `PluginCall`, `PluginHost`, `MessageWriter`, `MessageReader` (Task 6).
- Produces (Rust, `plugin-demo`):
  ```rust
  pub const CHANNEL: Channel = Channel::new("ui.demo");
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct DeviceInfo { pub model: String, pub os_version: String, pub app_version: String }
  /// Method 1. Reply: str model, str os_version, str app_version.
  pub fn device_info(on_reply: impl FnOnce(Result<DeviceInfo, PluginError>) + 'static) -> CallHandle;
  /// Method 2. Always fails with `Plugin { code: 7, message: "demo failure" }`.
  pub fn fail(on_reply: impl FnOnce(Result<(), PluginError>) + 'static) -> CallHandle;
  /// Method 3. Replies after `millis` (0..=10_000; outside → the plugin answers bad message). For showing cancel.
  pub fn slow(millis: u32, on_reply: impl FnOnce(Result<(), PluginError>) + 'static) -> CallHandle;
  /// Event 1, u64 seconds since listening began, once a second while listened to.
  pub fn on_tick(on_tick: impl FnMut(u64) + 'static);
  ```
  A reply that doesn't decode (including a string over 256 bytes in `DeviceInfo`) is `PluginError::BadMessage`.
- `DemoPlugin` (Kotlin): `channel = "ui.demo"`, `runsOnMain = true`. Method 1 answers `Build.MODEL`, `Build.VERSION.RELEASE`, and the app's `versionName` from `PackageManager`. Method 2 → `error(7, "demo failure")`. Method 3 posts a delayed reply on the main `Handler` and removes it in `onCancel`. `onListen` starts a 1 s `Handler` tick; `onUnlisten` and `onDetach` stop it. Unknown method → `unknownMethod()`.
- `:app`'s `MainActivity` adds `override val plugins = listOf(DemoPlugin())`.
- Gallery page "Plugins" (in the home page's list, after "Fields"), built only from `ui-widgets` and `plugin-demo`:
  - "Device info" button → shows the three strings, or the error's `Debug` text.
  - "Fail" button → shows `Plugin { code: 7, message: "demo failure" }`.
  - "Slow (5 s)" button → shows "waiting…", with a "Cancel" button that calls `CallHandle::cancel` and shows "cancelled".
  - A line "Ticks: N" fed by `on_tick`, which stops counting when the page is left (its scope ends) and restarts from 0 on return.
  - Every label and result line has an accessibility label, like the other pages.
- Permission allowlist: `android/app/permissions.allowlist` lists one permission per line (today's merged set, taken from the built APK with `aapt2 dump permissions` or the merged manifest; it may be empty apart from what the build tools inject, such as `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`). A Gradle task `checkPermissions<Variant>` reads the variant's merged manifest, fails the build naming each `uses-permission` not on the list, and is wired to run with `assemble<Variant>`.

- [ ] **Step 1: Write the failing Rust tests**

```rust
// plugins/demo/rust/src/lib.rs
#[test] fn device_info_decodes_the_reply()
// TestNative::answer(CHANNEL.name(), |m, _| { assert_eq!(m, 1); Ok(Writer of "Pixel","16","1.0") });
// after app.deliver_plugin(): callback saw Ok(DeviceInfo{model:"Pixel", os_version:"16", app_version:"1.0"}).
#[test] fn a_truncated_or_oversized_device_info_is_a_bad_message()
#[test] fn fail_surfaces_the_plugin_error()
#[test] fn slow_sends_its_duration_and_cancel_reaches_the_native_side()
#[test] fn ticks_arrive_only_while_listening()
// ui-gallery
#[test] fn the_plugins_page_shows_device_info_and_errors()      // with TestNative::answer; asserts on accessibility labels
#[test] fn leaving_the_plugins_page_stops_listening()           // navigator back → native.take() ends with Unlisten
#[test] fn the_plugins_page_reports_a_missing_native_side()     // no TestNative installed → the line shows "Missing"
```

- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement `plugin-demo` and the gallery page.**
- [ ] **Step 4: Implement `DemoPlugin.kt`, register it, add the Gradle module.** Add a JVM test in `:plugin-demo` only if it needs no Android classes; otherwise the device run in Task 8 covers it.
- [ ] **Step 5: Add the permission allowlist check.** Prove it works: temporarily add `<uses-permission android:name="android.permission.INTERNET"/>` to `plugins/demo/android`'s manifest, run `scripts/build-android.sh debug`, see the build fail naming `android.permission.INTERNET`, then remove the line and see it pass.
- [ ] **Step 6: Run every check** (global, `:host` tests, the build). Update the README: the Plugins section points to `plugins/demo` as the example, and the Checks section mentions the allowlist.
- [ ] **Step 7: List the changed files.**

---

### Task 8: Proof on the phone

Needs the maintainer's phone on USB (Xiaomi 2511FPC34I, USB debugging on). Run by the controller, not a subagent. If no device is attached, stop and report; do not mark this task done.

- [ ] **Step 1: Install and launch.** `scripts/build-android.sh debug`, `adb install -r android/app/build/outputs/apk/debug/app-debug.apk`, `adb logcat -c`, `adb shell am start -W -n me.mementosite.app/.MainActivity`. The app's log (`adb logcat -d --pid=$(adb shell pidof me.mementosite.app)`, tag `UiHost`) has `fonts=system`, a `vulkan=` line, no `hiddenapi` line, no `panic=` line and no `FATAL`.
- [ ] **Step 2: Frame times.** Open the List page (find its bounds with `adb shell uiautomator dump`), fling it as on 2026-11-13 (`adb shell input swipe 634 2200 634 600 100` and back, 20 times), read the `frames=` lines. Pass: `frames=120`, `ui_avg_us` under 1,000, `ui_p99_us` under 2,500 (baseline about 800 and 1,900), with the Xiaomi accessibility service bound (`adb shell dumpsys accessibility | grep -c 'Bound services:{Service'` is 1).
- [ ] **Step 3: The Plugins page**, driven with `adb shell input tap` on bounds from `uiautomator dump`, read back from the dump's `content-desc` values:
  - Device info shows a model (expect `2511FPC34I`), an OS version and an app version.
  - Fail shows `code: 7` and `demo failure`.
  - Slow then Cancel shows "cancelled", and after 6 s it still does (the late reply was discarded).
  - Ticks grows by about 1 per second; after Back and reopening the page it restarts near 0.
- [ ] **Step 4: Teardown.** Press Back out of the app until the activity finishes, relaunch, repeat Step 3's device-info check. The log has no `panic=` and no crash; `adb shell dumpsys meminfo me.mementosite.app` is not needed.

> Note (2026-11-15): the gallery's id is now `ui.gallery`. To repeat these steps, use `ui.gallery/.MainActivity` and `pidof ui.gallery` in place of `me.mementosite.app`.
- [ ] **Step 5: Record the numbers** in this plan under "Execution notes" (date, frame stats, what each check showed), and remove any files left on the phone or in the scratchpad.

---

## Execution notes

### Changes approved during execution (2026-11-13)

- **Held calls (Task 4, ruled after the Task 5 review).** The root view's build runs inside `App::new`, before a host can set its native side, and the spec's "an app is a root view plus plugins" needs start-up calls to work. So a UI call made before the first `PluginBridge::set_native` is held, up to 256 (`MAX_HELD_CALLS`), not answered `Missing` at once. The first `set_native` sends the held calls, with their ids and in call order, after the replayed `Listen`s (sorted by channel name). A delivery (`App::deliver_plugin`, or a frame) while no native side was ever set answers them `Missing`, so an app with no native side at all sees `Missing` on its first delivery; a UI call past the 256th held one is answered `Missing` the same way. `set_native` must run on the UI thread (a debug assertion checks it): from another thread, a UI call made meanwhile could reach the native side before the held calls or the replayed `Listen`s, and its `Cancel` before its `Call`. A `send` that panics during the replay ends the unsent held calls with `HostGone`, then propagates.
- **A bounded native queue (Task 5).** At most 1,024 messages (`plugin_native::MAX_QUEUED`) wait for Kotlin's pump. A call past that is not queued but answered `HostGone` (its payload wiped). A cancel, listen or unlisten is always queued: each is a few bytes, and dropping one would leave the native side out of step.
- **Waking the UI for plugin work (Task 5, fix round 2).** `Host::next_deadline_ns` reports "now" while plugin work waits for the UI thread (`App::plugin_work_pending`), so a call into the app that is not a frame (a tap, a key, a back) and that queued a reply or an event (a refusal, say) gets a frame, which delivers it. It reports nothing while nothing is drawn, and each delivery empties what it reports, so it cannot loop. `nativeNextDeadlineNanos`'s KDoc says so (final-review fix wave).
- **`tonal.last()` (Task 7, controller).** Two `host.rs` tests found the Dark button as `tonal[9]`; the new Plugins button on the home screen shifted that index, so both now use `tonal.last()`, the same button. The tests keep their meaning.
- **One shared background thread (Task 6), accepted for P1 only.** Every plugin with `runsOnMain = false` runs on the bridge's one background thread, in order. Two facts the 2.5 plan needs:
  - A per-plugin executor is required for the HTTPS transport: on one shared thread, a slow request holds back every other background plugin.
  - `onCancel`, `onListen` and `onUnlisten` run on the same thread as `onCall`, so a background plugin blocked in `onCall` cannot be cancelled until `onCall` returns. A per-plugin executor alone does not fix that: cancel needs its own path, off the thread that runs the plugin's calls.

  Both are item 10 of `docs/specs/2026-11-13-components-plugins-future.md` and an entry in the 2.5 section of `docs/plans/2026-11-11-mobile-review-backlog.md`.

### Final-review fix wave (2026-11-14)

The final whole-change review found 0 Critical, 3 Important and 9 Minor issues; all were fixed:

- **The message limit on the Kotlin side.** `Plugin.maxMessage` (default 1 MiB, `1 shl 20`) must equal the Rust `Channel`'s `max_message`, so both sides refuse what is over the limit. The Kotlin bridge answers a call over it with the new reply status `REPLY_TOO_LARGE = 6` without calling `onCall`, sends status 6 instead of a reply over it, and drops an event over it, before anything is copied into Rust. Rust's `plugin_native::reply_result` maps 6 to `PluginError::TooLarge`; any other unknown status is still `BadMessage`. A negative `maxMessage` fails start-up.
- **`Plugin.sensitive`** (must match the Rust `Channel`'s `sensitive()`): the bridge zero-fills each call's payload and reply when the plugin or the call's own `sensitive` bit says so, and every array given to `PluginHost.emit`, sent or dropped.
- **`Env::show_frame_stats`** (false at start): the host formats and sets `Env::frame_stats` only while it is true, reading it untracked, so the read wants no frame. The gallery's footer turns it on. The logcat `frames=` line that `scripts/measure.sh` reads is not affected.
- **Dropping the `App`** closes the bridge, then drops what still waits for the UI thread, so a queued sensitive reply or event is wiped even while another clone of the bridge (a blocking channel on a core thread, a leaked JNI handle) outlives the app.
- **No surface:** `HostActivity` posts one plugin delivery (`PluginBridge.deliverSoon`, coalesced) after a call into the app, because no frame comes to deliver what the call queued; a delivery that ran nothing posts no other, so this cannot loop.
- `NativeBridgePlugin` zeroes its handle on release, and every use checks it. The permission check also gates `package<Variant>` and `install<Variant>`. `platform-android` and `gallery-android` carry `license.workspace = true`, applying the maintainer's 2026-11-11 decision that the open-source framework includes the generic Android layer; only `memento-core` stays unlicensed and private.

### Device proof (Task 8, 2026-11-13 23:50–23:56)

Measured by the controller on the Xiaomi 2511FPC34I, debug APK built with the `android-dev` profile, with the Xiaomi accessibility service bound:

- Launch: log tag `UiHost` has `fonts=system` and `vulkan=1.3`; no `hiddenapi`, `FATAL`, `panic=` or `UnsatisfiedLinkError` line.
- Plugins page: Device info showed `2511FPC34I · 16 · 0.1.0`; Fail showed `Plugin { code: 7, message: "demo failure" }`; Slow then Cancel showed "cancelled" and still did 6 s later; Ticks counted up (3 → 36) and restarted after Back and reopening (4, then 10).
- Frame times on the List page, with the same swipe pattern as the pre-P1 check: `frames=120`, `ui_avg_us` 722 / 712 / 719, `ui_p99_us` 1481 / 1405 / 2024 (pass marks: under 1,000 and under 2,500; baseline about 800 and 1,900). A heavier one-way deep fling, which has no baseline, gave `ui_avg_us` 950–986 and `ui_p99_us` 1963–2545.
- Teardown: Back out of the app to the launcher with no crash; relaunch, and Device info works again.

The device run is to be repeated after the final-review fix wave (the controller does it).

**Device run repeated after the final-review fix wave (2026-11-14 00:17, same phone and build type).** Launch clean (`UiHost`: `fonts=system`, `vulkan=1.3`; no error lines). Plugins page: Device info `2511FPC34I · 16 · 0.1.0`; Fail `Plugin { code: 7, message: "demo failure" }`; Slow then Cancel "cancelled"; Ticks counting. A Slow call left pending while the app was sent to the background: 0 CPU ticks in 8 s in the background, and "done" shown on return. List page: `frames=120`, `ui_avg_us` 692 / 718, `ui_p99_us` 1881 / 1807.

**Resources measured the same night (debug build, before the fix wave).** Memory: 127 MB PSS at idle in the foreground (graphics 56 MB, native heap 11 MB), 78 MB in the background; GPU memory 116.5 MB in the foreground, 6.6 MB in the background. CPU: 0% idle, 1% of one core with the Plugins page ticking, 61% of one core while flinging the list. Battery estimate for one minute of flinging plus one minute idle: 0.94 mAh for the app's CPU. Memory is the next piece of work.
