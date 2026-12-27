# Components and plugins for the UI framework: design

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

Date: 2026-11-13. Status: approved by the maintainer on 2026-11-13.

Parent spec: `2026-11-09-rust-native-clients-design.md` (§3 architecture, §5 the framework model, §9 milestones).

## 1. Intent

The maintainer wants the UI framework to become a general alternative to Flutter. Other developers must be able to build their own apps with it. That needs two things the framework doesn't have yet:

- **Components:** a widget library people use, and a clear way to write and share their own widgets.
- **Plugins:** packages that add phone features the framework doesn't have (biometrics, secure storage, share sheet, camera). Each has a Rust side and a native side: Kotlin now, Swift later.

There is no open-source release until the Memento app fully works. So this work must serve Memento first: Memento's own platform features become the first plugins, and Memento's screens are the first users of the new widgets. That proves the design before anyone outside depends on it.

## 2. What existed on 2026-11-13, before P1

(P1 and P2 have since changed most of this; the current state is in `docs/architecture.md`.)

- **Widgets.** A widget is any `View`: a function or a builder struct that builds elements through `ui_core::BuildCx`. `ui-widgets` has about 12 (text, row, column, card, button, spacer, divider, text fields, scroll view, virtual list, swipe row, navigator) and the theme. They use only `ui-core`'s public API, so an outside crate can already write a widget the same way.
- **Drawing.** An element is a styled box or a run of text. The renderer draws quads (rounded rects), shadows and glyphs. There is no custom-drawing hook, no icons and no images.
- **Platform features.** `ui-core` has a closed enum, `PlatformRequest`, with 7 requests (keyboard, selection, clipboard). `platform-android` turns each into a number, and `MainActivity.handleRequest` matches the numbers by hand. Answers come back through fixed JNI functions (`nativePaste`, `nativeCopied`). Outside code can't add a feature.
- **The host.** `platform-android`'s `Host` owns a `ui_gallery::Gallery` and calls its setters (system dark, stats line, colour emoji, safe area). The crate is the app's `cdylib`. The Kotlin shell is one Gradle module, `:gallery`, in package `me.mementosite.app`. No other app can run on this host.

## 3. Goals, non-goals, anti-goals

**Goals**
1. An app is "a root view plus a list of plugins". The gallery and Memento are two apps on the same generic host.
2. A plugin author writes safe Rust and plain Kotlin. No JNI, no `unsafe`, no changes to the framework.
3. A plugin can be tested on the development machine, with no device.
4. An outside crate can write any widget `ui-widgets` can, using only public API, including custom drawing.
5. The widget set covers what Memento's screens need (milestones 2.5 and 3).
6. The security rules of the root `CLAUDE.md` §7 hold across the plugin boundary: nothing secret is logged, native input is treated as hostile, and an app ships only the native code and permissions it lists.

**Not in this work (planned for later; the plan for each is in `2026-11-13-components-plugins-future.md`)**
- Embedded native views (WebView, maps, video) inside the GPU-drawn screen.
- Images (decoding, textures, memory budget, wiping). Icons are in scope; images are not.
- The Swift side. The design stays platform-neutral, but only Kotlin is built.
- A code generator for plugin interfaces. It can sit on top of the channel later.
- A package registry or website. Crates.io and Maven are enough.
- Moving the keyboard (IME) path onto the plugin channel. It is a hot, tightly coupled path that works; it stays a built-in host contract.
- Payments, push notifications, maps, camera.
- Choosing the framework's public name. It comes later and will not be "Memento". Until then new framework code uses the neutral placeholder `ui` (packages `ui.host`, `ui.plugin.<name>`, channels `ui.<name>`) and never the Memento name, so the later rename is mechanical.

**Anti-goals**
- Automatic plugin discovery. An app that pulls in native code or a permission without listing it is a failure for a security app.
- A plugin API that needs `unsafe` or JNI in plugin code.
- A widget that takes raw colours or sizes instead of theme roles, or that has no accessibility role.

## 4. Approaches considered

**The plugin channel**

| | How | Trade-off |
| --- | --- | --- |
| **A. Named message channel (chosen)** | A plugin has a name. Rust sends a small binary message; the native side registered under that name answers and may send events. Flutter's model. | One bridge for all plugins; no JNI in plugins. Messages are encoded by hand, hidden behind a typed Rust API. |
| B. Per-plugin JNI | Each plugin calls Java from Rust itself. | Fast and flexible, but every plugin has `unsafe` code and is written twice per platform. |
| C. Code generator | An interface file generates both sides. | Best types, but a tool to build and maintain. Possible later on top of A. |

The maintainer left the choice to the designer; A was chosen because it is the only one that meets goals 2 and 3 now.

**Including a plugin:** an explicit list in the app (chosen) over automatic discovery (anti-goal 1).

**Sharing components:** plain Rust crates that depend on `ui-core` and `ui-widgets` (chosen). No separate component system; the work is closing the public-API gaps.

**The host:** split `platform-android` into a generic host library and a per-app crate (chosen). The alternative, keeping one host per app, would mean every app copies 8,000 lines.

## 5. Design

### 5.1 The generic host

**Rust**
- `platform-android` becomes a library (`rlib`) with no knowledge of any app. `Host` is built from the fonts, a log sink, and a root builder: a function that returns the app's root `View`.
- What the host told the gallery through setters becomes framework state every app can read, as signals in `ui-core`'s `Env` (or beside it): system dark (already there), safe-area insets, and whether emoji draw in colour. The stats line is a debug overlay the host offers; the gallery turns it on.
- Each app has a small `cdylib` crate that names its root. The gallery's is new (`gallery-android`); Memento's comes with milestone 2.5. How the JNI entry points reach the app's library (a macro in `platform-android`, or exported symbols from the dependency) is the builder's choice; it must need no `unsafe` in the app crate.

**Kotlin**
- A Gradle library module, `:host`, holds everything generic: the activity base class, `UiView` (called `UiSurfaceView` until 2026-11-14, when the host began drawing into the window's own surface), `RustInputConnection`, `RustBridge`, `Clipboard`, and the plugin bridge (§5.2).
- `:gallery` (the gallery) shrinks to an activity that extends the base class and lists its plugins. Memento's app module is added in 2.5.
- The base activity keeps every current behaviour: `FLAG_SECURE`, no logging, lifecycle, insets, predictive back, accessibility.

**Unchanged:** threads, the frame pipeline, IME, accessibility, the 2d-3 hardening. This is a move, not a rewrite. Every existing test keeps passing.

### 5.2 The plugin channel

**Shape**
- A **channel** is a name (reverse-DNS style, for example `ui.biometrics`) with three operations:
  - **call:** Rust sends `(method, payload)` and later gets one reply: `Ok(payload)` or an error.
  - **event:** the native side sends `(event, payload)` to Rust at any time, to whoever subscribed.
  - **cancel:** Rust drops interest in a pending call. The native side is told, so it can stop the work (dismiss a prompt, stop a timer). A reply that still comes is discarded and wiped.
  - **listen / unlisten:** events flow only while Rust has at least one subscriber. The native side is told when the first subscriber arrives and when the last one leaves.
- `method` and `event` are small integers each plugin defines. Payloads are bytes.

**Rust side (`ui-core`, platform-neutral, no JNI)**
- A new module, `ui_core::plugin`. A plugin's Rust crate wraps a channel in a typed API: `biometrics::authenticate(prompt, |result| ...)`.
- A call is queued in an outbox the `App` owns, the same way `PlatformRequest`s are queued today. The host drains it after each call into the app.
- A reply runs its callback on the UI thread inside `App::update`, so it can set signals. A callback belongs to the reactive scope that made the call: when the scope ends (the screen is popped), the call is cancelled and the callback never runs.
- A convenience on top returns a signal that goes from "pending" to the result, for the common "show a spinner, then the value" case.
- Errors are a closed, `#[non_exhaustive]` enum: no native side registered under that name, unknown method, bad message, the plugin's own error code with a short message, cancelled, host gone.

**Calls from other threads (designer's call, after review)**
- `memento-core` calls its `Transport` on its own threads, blocking (parent spec §4.1), and Keystore sealing in 1d is core-side work too. So the channel's core is thread-safe, and the UI-thread API above is one of two front ends:
  - **UI front end:** callbacks and signals, as described above.
  - **Blocking front end:** a handle that is `Send + Sync`. `call_blocking(method, payload, timeout)` parks the calling thread until the reply or the timeout. It must never be called on the UI thread; a debug assertion checks that.
- The Rust side never attaches a thread to the Java VM. Instead the Kotlin bridge runs one pump thread that waits inside a JNI call for the next queued plugin call, from either front end, and hands it to the plugin. A plugin says whether its calls run on the main thread (anything that touches the activity) or on a background executor (network, Keystore).
- A reply for a blocking call wakes the parked thread directly. A reply for a UI call is queued for the UI thread, and the bridge posts to the main looper so the host delivers it without waiting for the next frame.
- The existing `PlatformRequest` drain is untouched.

Changed 2026-11-13 (P1, as built; P1 plan, "Execution notes"). The outbox above was not built:
- A UI call goes straight to `NativeSide::send` on the calling thread, outside the bridge's lock (`ui-core/src/plugin/bridge.rs`). The Android `NativeSide` queues it for the Kotlin pump thread (`platform-android/src/plugin_native.rs`, at most 1,024 queued messages).
- Calls are held only before the host's first `PluginBridge::set_native`: the root view is built inside `App::new`, before a host can set its native side. Up to 256 are held (`MAX_HELD_CALLS`); `set_native` sends them in call order after the replayed `Listen`s. A call past the 256th, or any held call when no native side was ever set, is answered `Missing` at the next delivery.
- Replies and events for UI calls wait in the UI thread's inbox; their callbacks run in `App::deliver_plugin` (which `App::frame` also calls first), not in `App::update`.

**Native side in Rust (for tests and pure-Rust plugins)**
- The other end of a channel is a trait (working name `NativeSide`): it receives calls and can emit events. The Android host implements it by forwarding to Kotlin.
- A test registers a fake `NativeSide` in plain Rust. This is how a plugin and the app code that uses it are tested on the development machine (goal 3).
- A plugin that needs no platform code on some target (HTTP on desktop, later) implements `NativeSide` in Rust there. App code doesn't change.

**Kotlin side (`:host`)**
- An interface, `Plugin`: its channel name, where its calls run (main thread or background), `onCall(callId, method, payload, reply)`, `onCancel(callId)`, `onListen()` / `onUnlisten()`, and lifecycle hooks (attached to the activity, detached, foreground changed).
- A plugin gets a `PluginHost` from the bridge: the activity, a way to emit events, a way to ask for a runtime permission, and a way to start an activity for a result. The plugin never touches `RustBridge`.
- `reply` and "emit event" may be called from any thread; the bridge moves them to the main thread. Each call gets exactly one reply; a second reply is ignored, and a plugin that is detached with calls pending has them answered with "host gone".

Changed 2026-11-13 (P1, as built; `android/host/src/main/java/ui/host/plugin/`):
- `onCall` takes one `PluginCall` (`onCall(call: PluginCall)`), which carries the id, method and payload and is answered once with `reply`, `error`, `unknownMethod` or `badMessage`, from any thread.
- The bridge does not move replies and events to the main thread. It calls the native reply and event functions (`nativePluginReply`, `nativePluginEvent`) on the caller's thread, through a gate (an in-flight count that `shutdown` closes, so no call reaches a released handle). Only the delivery is posted to the main thread (`nativePluginDeliver`), when Rust says one is needed.
- The app's activity lists its plugins once: `override val plugins = listOf(BiometricsPlugin(), ...)`. Two plugins with one name is a start-up error.

**JNI**
- New functions beside the existing ones: wait for the next queued message from Rust (a call, a cancel, a listen or an unlisten), deliver a reply, deliver an event, and deliver queued UI replies on the main thread. They follow the existing `guarded` pattern (panics caught, Java exceptions cleared). The existing `nativeTakeRequest` path is untouched.

**The message codec**
- A small in-tree binary codec, written twice (Rust and Kotlin), with no new dependency: fixed-width integers, `f64`, `bool`, byte strings, UTF-8 strings, lists and optional values, all length-prefixed.
- Decoding never panics and never trusts a length: every read is bounded by the remaining bytes. Each channel declares its largest message: 1 MiB by default, and a plugin may raise it (the HTTPS transport needs the 32 MiB its `Transport` contract allows). A message over the channel's limit is refused on both sides. A plugin for large non-secret data (a picked photo) may pass a file path instead; a sensitive channel never writes a payload to disk.
- Shared test vectors (a file both the Rust and the Kotlin tests read) keep the two codecs identical.

**Security rules**
- The channel never logs a payload. `Debug` shows the channel, the method and the length only.
- A channel can be declared **sensitive**. Then every Rust buffer that held a payload is zeroized after delivery or cancel, and the Kotlin bridge fills its `ByteArray`s with zeros after handing them over. Strings are avoided for sensitive payloads on the Kotlin side (a `String` can't be wiped); the codec offers byte strings for that.
- Native replies and events are hostile input to Rust, and calls are hostile input to Kotlin: both sides validate and answer "bad message" instead of crashing.
- A plugin's Android permissions are merged into the app by Gradle. Each app keeps an allowlist of the permissions it expects, and a build check fails when the merged manifest has one that isn't on it.
- Plugins are native code with the app's full rights. Memento ships only first-party plugins.

### 5.3 The first plugins

Built when Memento's milestones need them, each with its own threat model in that milestone's plan. This spec fixes only their shape: one Rust crate and one Kotlin class each, on the channel above.

| Plugin | Needed by | Notes |
| --- | --- | --- |
| A demo plugin in the gallery | this work | Proves call, error, cancel and events on a device. Returns device and app info, and ticks an event once a second while a page is open. No permission. |
| HTTPS transport | 2.5 | `memento-core`'s `Transport` over `HttpsURLConnection`, through the blocking front end, on a sensitive channel with a 32 MiB limit. Lives with the Memento app, not the framework: it carries tokens. |
| Open URL, share text | 3 | Framework plugins. |
| Secure storage (Keystore) and biometrics | 1d | Framework plugins, sensitive channels. Key-storage design needs the maintainer's approval in that milestone (root `CLAUDE.md` §3). |

The built-in clipboard and keyboard requests stay as they are.

### 5.4 Components

**Foundations an outside widget author is missing**
1. **Custom drawing.** A canvas element: a view with a size and a paint callback. The callback gets a small painter (filled and stroked rounded rects, lines, shadows, text runs, clips), in the element's own coordinates, and may read signals so it repaints when they change. It maps onto the scene's existing primitives; a primitive the renderer lacks (lines, strokes) is added to `ui-render` behind the `Backend` trait.
2. **Icons.** An icon is a vector outline rasterised once into the glyph atlas as a mask, then tinted with a theme colour, the same path a glyph takes. `zeno` (already a dependency) fills the outline. An `icon(...)` widget takes an icon and a colour role. Icons follow the atlas's eviction rules. The bundled set is Lucide (§8).
3. **Announcements.** An `announce(text)` call for screen readers (review backlog: "belongs with the component and plugin design"). The snackbar and the dialog need it. It goes through the accessibility path (AccessKit), not the plugin channel.
4. **The public-API pass.** Go through what `ui-widgets` uses from `ui-core` and make sure none of it is `pub(crate)` by accident, `#[doc(hidden)]`, or undocumented. Public structs that may grow are `#[non_exhaustive]` with builders, as `TextStyle` already is.

**The component contract** (a short doc in `mobile/docs/`, checked in review). Every widget in `ui-widgets`:
- takes theme roles (`ColorRole`, `TypeRole`, `Space`, `Radius`), never raw values;
- sets an accessibility role and label by default, and works with the keyboard;
- has a touch target of at least 48 dp;
- follows dark mode, font scale and the bold-text setting with no rebuild;
- allocates nothing per frame at rest;
- applies the one-secret rule (`InputKind::holds_secret`) if it can hold a secret;
- has unit tests and a gallery page.

**The widgets**, in two groups:

| Group | Widgets | When |
| --- | --- | --- |
| Needed for the first real slice | progress indicator (spinner and bar), snackbar, dialog, icon, icon button | before 2.5 |
| Needed for Memento's screens | bottom sheet, app bar, tabs and bottom bar, switch, checkbox, radio, menu / dropdown, chip (tags), search field, pull-to-refresh, empty-state | before 3 |

Later, not in this work: slider, date and time pickers, images.

**The proof that outsiders can do it.** An example crate in the repo, outside `ui-widgets`, that depends only on the public API and builds one custom-drawn widget (a strength meter or a small chart) plus one plugin wrapper. The gallery shows it. If it needs anything non-public, that is a bug in the framework.

### 5.5 Compatibility with the later split

- `ui_core::plugin` has no JNI and no Android types, like the rest of `ui-core`.
- The generic host has no Memento names in its behaviour. Package and crate names are renamed at the split.
- Framework plugins live under `mobile/plugins/<name>/` with a `rust/` crate and an `android/` Gradle module each. Memento-only plugins live with the Memento app.
- Licence headers and `cargo deny` cover the new crates.

## 6. Order of work

Each phase gets its own plan in `mobile/docs/plans/`.

1. **P1: the generic host and the plugin channel.** Split the host; add the channel, the codec, the Kotlin bridge, the test `NativeSide` and the demo plugin. Proof: the gallery runs as before on the phone, and the demo plugin's page shows a call, an error, a cancel and a ticking event.
   Baseline, measured on 2026-11-13 on the maintainer's Xiaomi 2511FPC34I (debug APK, `android-dev` profile, flinging the List page, the Xiaomi accessibility service bound): 120 frames per second, `ui_avg_us` about 800, `ui_p99_us` about 1,900. P1 passes when the same measurement stays at 120 frames per second with `ui_avg_us` under 1,000 and `ui_p99_us` under 2,500.
2. **P2: component foundations.** Canvas, icons, announcements, the public-API pass, the contract doc, the example crate, and the first widget group.
3. **Milestone 2.5** then runs on top: the Memento app crate and module, and the HTTPS transport plugin.
4. **P3: the second widget group**, before milestone 3.

Secure storage and biometrics arrive in 1d; open URL and share in 3.

## 7. Testing

- **Channel:** unit tests in `ui-core` with a fake `NativeSide`: call and reply, each error, cancel on scope end reaching the native side, listen and unlisten, events, blocking calls from another thread with reply and with timeout, ordering, wiping of sensitive buffers (the counting pattern `atlas.rs` uses).
- **Codec:** round-trip tests, truncated and oversized input, and the shared vectors on both sides. Kotlin tests run as JVM unit tests in `:host`.
- **Host split:** the existing `platform-android` suite passes unchanged in behaviour; the NDK clippy line in the README covers the new crates.
- **Widgets:** the existing style in `ui-widgets/src/tests.rs`, plus accessibility-tree assertions for each widget.
- **On the phone:** the gallery's frame stats, and the demo plugin page.

## 8. Decided by the maintainer (2026-11-13)

1. **The icon set:** the framework bundles Lucide (ISC licence). Its licence file ships with the icons, and `cargo deny` / the licence notes cover it. Only the icons a build uses are compiled in.
2. **Order:** P1 (the generic host and the plugin channel) comes before milestone 2.5.

## 9. Left to the builder

- Names of types and functions in `ui_core::plugin`, and whether the reply convenience is a signal or a small resource type.
- How the app crate hands its root builder to the host's JNI entry points.
- The codec's exact wire layout.
- The painter's exact method list, as long as the example crate and the first widget group can be built with it.
- How the permission allowlist check is wired into Gradle.
