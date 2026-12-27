# Milestone 2.5, part D: the HTTPS transport plugin and the network security config (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The first-party app reaches its API over the platform's HTTPS stack. `memento-core`'s `Transport` is implemented by a plugin of the app's own: a Rust half that encodes each request, sends it on a sensitive channel with the session's cancel token and decodes the reply strictly, and a Kotlin half that runs it over `HttpsURLConnection` with no redirects, no caches, a 10 s connect bound, a 32 MiB body cap and one allowed host. The app requests `INTERNET` and ships a network security config that refuses cleartext and user-installed CAs, in debug builds too. Nothing is logged on either side.

**Architecture:** Both halves live in `mobile/` (the transport carries tokens: D-PLUGIN-08, D-REUSE-04). The Rust half is the crate `mobile/crates/memento-app-transport` (a plugin crate with `[package.metadata.framebind]`, `#![forbid(unsafe_code)]`), whose `PluginTransport` implements `memento_core::api::Transport` over `BlockingChannel::call_with` (part B). The Kotlin half is `HttpsTransportPlugin` in the app module (`mobile/app/android/app/src/main/java/me/mementosite/app/transport/`), a background plugin with `concurrency = 1`, behind a small `Connector` seam so its JVM tests use no network. One file of shared vectors holds both halves to one wire layout, as `framebind/plugins/live-update/wire-vectors.txt` does for the Live Updates plugin.

**Tech stack:** Rust 1.100.0; Kotlin through AGP 9.5.1 and `java.net`/`javax.net.ssl` only; JUnit 4.13.2 and `:host`'s test fixtures (decision 23, built in part B task 7). No new dependency.

**Spec:** [`../../../framebind/docs/specs/2026-11-17-milestone-2-5-first-real-slice.md`](../../../framebind/docs/specs/2026-11-17-milestone-2-5-first-real-slice.md) §7 (part D), §4.2 and §4.3 (where the crate and its metadata go), §14.2 and §14.3 (what crosses and what stays), §15.2 (D is app work; probe T4), §16.3 (probes T1, T2, T4, T7 to T9, T11), §18 decisions 5, 22, 24 and 25. Section numbers below are the spec's. The `Transport` contract is `mobile/crates/memento-core/src/api/transport.rs`. Where the spec and the code disagree, this plan follows the code and says so.

**Replaced (2026-12-11, D-PLUGIN-18):** this plan is replaced for the framework half by [`../../../framebind/docs/plans/2026-12-11-https-plugin.md`](../../../framebind/docs/plans/2026-12-11-https-plugin.md); its app half moves there too (tasks M1 to M4), and its decided items and answers D1 to D8 stand except where that plan's section 1 departs.

**Where the work stands (keep this line current):** 2026-12-11: replaced by the HTTPS plugin's plan, [`../../../framebind/docs/plans/2026-12-11-https-plugin.md`](../../../framebind/docs/plans/2026-12-11-https-plugin.md) ([D-PLUGIN-18](../../../framebind/docs/decisions.md#d-plugin-18)): the transport is the framework plugin `framebind-plugin-https`, and this plan's app tasks are that plan's M1 to M4 (see "Execution notes"). This plan stays the record of decided items 1 to 7 and the answers D1 to D8, except where that plan's departures DP1 to DP20 differ. 2026-12-06: written; nothing built. Decision 5 (`INTERNET`, HTTPS only, system CAs only) and decision 25 (the two recorded deviations) are answered. On 2026-12-06 the maintainer answered decision 24 and the network-trust points D1 to D8, every recommendation accepted. No question blocks a task now. Task 4 needs part F task 2 (`NetworkError::Cancelled`); tasks 6 to 9 build on part A tasks 4 and 6 (built, in review).

---

## What changed since the spec was written

Checked on 2026-12-06 against the files.

- **Part B is built** as the spec's "As built" note in §5 says: `BlockingChannel::call_with(method, payload, timeout, &CancelToken)` (`framebind/crates/framebind-core/src/plugin/blocking.rs`), `Plugin.concurrency`, `PluginHost.schedule(delayMs, block): Future<*>`, `PluginCall.isCancelled`, and the test fixtures `PluginTesting` and `TestPluginHost` (with `runScheduled()`) in `framebind/android/host/src/testFixtures/`.
- **`PluginError::Busy`** ([D-PLUGIN-14](../../../framebind/docs/decisions.md#d-plugin-14)) is a variant the spec's §7.2 table does not have: a queue in front of the plugin was full and the call never reached it. This plan maps it (decided item 1).
- **The Kotlin queues are bounded** (D-PLUGIN-12): 1,024 calls and 16 MiB of queued payload per plugin (`MAX_QUEUED_CALLS`, `MAX_QUEUED_BYTES` in `PluginExecutors.kt`; Rust twins in `plugin_native.rs`), a lone call admitted up to `maxMessage`. JNI copies at most 64 MiB (`MAX_JNI_PAYLOAD`). A 32 MiB + 64 KiB reply fits; requests are at most the backend's 5 MB bodies.
- **The merged-manifest check is built** (part A task 2e, `MergedManifestRules.java`): an app that requests `INTERNET` must reference `android:networkSecurityConfig` and set `android:usesCleartextTraffic="false"`. It does not read the config file's content; part A's departure 1 left that to part D.
- **`app.env.*` is built** (part A task 2b): each `app.env.<NAME>` reaches Cargo as an environment variable and Kotlin as a `BuildConfig` string (`AndroidSettings.java`, `BuildRustLibraryTask.java`).
- **Built, in review, and needed here:** part A task 4 (the generated plugin metadata constants, `GeneratePluginMetadataTask.java`) and task 6 (the app's Gradle project, `mobile/app/`); both are built and uncommitted. Tasks 6 to 9 build on them.
- **Decision 1 is (b) and decision 8 is (c)** (D-SCOPE-21, D-SCOPE-22). Neither changes the transport; the session's teardown requests of §10.5 remain (a `logout()` with a token of their own), so the transport's token and deadline can be changed during a session (decided item 2).

---

## Global Constraints

- Paths start at the repository root (`mobile/…`, `framebind/…`).
- **Never commit, stage or stash.** The controller snapshots the tree before each task; the review reads the change since. An implementer lists the files it changed, untracked ones included.
- **No `adb` in any implementer task.** Tasks 1 (its phone half) and 11 are the controller's, only when the maintainer says the phone is free, with the focus check before every input.
- **Tests first** (rule 6 of `framebind/AGENTS.md`, rule 5 of `mobile/AGENTS.md`): the failing test, then the code. Every rejection has a negative test (guideline 69): bad base, host, port, path, header or method; a cookie handler or cache set; the body cap; a malformed reply; a closed or cancelled call.
- **No logging** on either side (rule 7, guidelines 70 and 73): Kotlin never logs, the Rust half has no `println!`, `eprintln!`, `dbg!` or `log::`; a plugin error carries a fixed message, never an exception's text (it may hold a URL). `Debug` of every new Rust type shows lengths or the channel name only. A source check in each half's tests fails on a logging call.
- **Wipe on every path** (rule 8, guideline 73): the channel is sensitive; every Kotlin array that held a request, a body or a reply is zero-filled once handed on, on success, error, cancel and a refused executor. Kotlin keeps no field holding a token or a body.
- **No `unsafe`** in `memento-app-transport` (`#![forbid(unsafe_code)]`).
- **No new dependency.** Build edits are only those listed in "Needs the maintainer's word" (D4, D6) and in decisions 4, 5 and 23.
- **Sizes:** in `mobile/` the root `CLAUDE.md` limits bind: 500 lines a source file (Rust or Kotlin), 1,000 a test file, 60 a function; Kotlin lines at most 100 columns (guideline of `framebind/AGENTS.md`, Kotlin part).
- **App workspace checks** after every task that touches Rust in `mobile/` (as part F's plan lists them, from `mobile/`), plus, from task 5 on, from `mobile/app/android`: `../../../framebind/android/gradlew --offline :app:testDebugUnitTest` and `../../../framebind/scripts/build-android.sh debug --app ..` (from `mobile/app`: `--app .`), with `ANDROID_HOME` set. A task that touches only documents skips them and says so.
- `cat` is aliased to `bat`: write files with the editor tools. Delete scratch files.

## Model tiers

**mechanical**, **prose or several files**, **needs design judgment**, as in the other 2.5 plans. Sizes: small (under about 150 changed lines), medium (150 to 400, tests included), large (over 400). The transport carries tokens, so no task runs on the cheapest model. Tasks 1 (its phone half) and 11 are the controller's.

## Review Focus

1. **One host, HTTPS only, nothing followed.** Every call's base is `https://<allowed host>` with no user info, port, path, query or fragment; the built `URL`'s host and port are checked again; a 3xx comes back as a status; no cookie handler or response cache can store a token.
2. **The strict decoder.** Exactly version 1; status 100 to 599 refused otherwise (never cast); no trailing byte; the body cap checked again in Rust; a retry-after over a day refused; any failure is `Network(Io)` with the payload wiped.
3. **Cancel and deadline.** A cancelled token ends a parked call at once and Kotlin disconnects that connection; a call made with a cancelled token sends nothing; the 30 s deadline is Rust's and the 10 s connect bound is Kotlin's watchdog; a late reply is ignored and wiped.
4. **Nothing logged, everything wiped,** on both sides, on every path.
5. **The two halves agree:** the request and reply layouts by the shared vectors; the channel, `maxMessage` and `sensitive` by the metadata test.

---

## Decided in this plan

1. **`PluginError::Busy` maps to `Network(Connect)`.** The call never reached the plugin, so nothing was sent; the user's message is the connection line (§10.7), and part F's refresh retry treats it as a connect failure, whose retry is an ordinary refresh.
2. **The token and the deadline can change during a session.** `PluginTransport::new(channel: BlockingChannel, token: CancelToken) -> (PluginTransport, TransportControl)`; `TransportControl::use_token(&self, token: CancelToken, deadline: Duration)` (`Send + Sync`, one `Mutex` read per call, never held across the call). The session's calls use the session's token and `REQUEST_DEADLINE` (30 s); part G's teardown (§10.5) switches to a fresh token and 10 s after the worker dropped its keys, so a sign-out's `logout()` goes out while every earlier call of the session ends `Cancelled`.
3. **The `User-Agent`** is `Memento/android/<CARGO_PKG_VERSION>` of `memento-app-transport`, which is the workspace version every app crate shares (`version.workspace = true`); a test pins that it equals `memento-app`'s version.
4. **The vectors file** is `mobile/crates/memento-app-transport/wire-vectors.txt`. The Kotlin tests read a copy that a Gradle task puts into the app module's test resources, as `framebind/plugins/live-update/android/build.gradle.kts` does (D6, answered 2026-12-06).
5. **The base URL from the build value.** `memento-app-android` reads `option_env!("API_HOST")` and hands `https://<host>` to `memento-app`'s root. A Cargo build outside Gradle (the NDK clippy line) has none; the root then shows a fixed line ("This build has no server set") and builds no transport. The Kotlin half takes `BuildConfig.API_HOST` as its constructor argument. Both come from one line, `app.env.API_HOST`, in `mobile/app/framebind-app.properties` (D3, answered 2026-12-06).
6. **Error codes and messages** (Kotlin to Rust): 1 connect, 2 timeout, 3 TLS, 4 I/O, 5 too large, 6 refused request, 7 refused storage, each with one fixed English message; `onCall` that throws is code -1 (the bridge's), mapped to `Network(Io)`.
7. **The proof screen** (§7.10) calls `GET /health` on the allowed host; `/health` is public and carries no account, token or body.

---

## File Structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `mobile/Cargo.toml` | Third member `crates/memento-app-transport` (decision 4) | 2 |
| `mobile/crates/memento-app-transport/Cargo.toml` (new) | The crate, its metadata (`kind`, `channel`, `sensitive`, `max-message`); `framebind-core`, `memento-core`, `zeroize`; dev `framebind-test` | 2 |
| `mobile/crates/memento-app-transport/src/lib.rs` (new) | The channel, `TRANSPORT_MAX_MESSAGE_BYTES`, `PluginTransport`, `TransportControl`, `Debug` | 2, 5 |
| `src/wire.rs`, `src/wire/tests.rs` (new) | The request encoder, the strict reply decoder, the error mapping | 3, 4 |
| `src/tests.rs` (new) | `PluginTransport` over `TestNative`; the logging source check | 5 |
| `mobile/crates/memento-app-transport/wire-vectors.txt` (new) | Shared vectors | 3, 4, 6, 7 |
| `mobile/app/android/app/src/main/java/me/mementosite/app/transport/HttpsTransportPlugin.kt`, `Connector.kt`, `RequestCheck.kt`, `CappedBody.kt` (new) | The Kotlin half | 6, 7 |
| `mobile/app/android/app/src/test/java/me/mementosite/app/transport/*Test.kt` (new) | JVM tests | 6, 7, 8 |
| `mobile/app/android/app/build.gradle.kts` | `testFixtures(project(":host"))`; the vectors copy task; the release-host check (D4) | 6, 8 |
| `mobile/app/android/app/src/main/AndroidManifest.xml`, `res/xml/network_security_config.xml` (new) | `INTERNET`, the config, `usesCleartextTraffic="false"` | 8 |
| `mobile/app/framebind-app.properties` | `app.env.API_HOST`, the plugin entry, `permission.android.permission.INTERNET` | 8 |
| `mobile/app/android/app/src/main/java/me/mementosite/app/MainActivity.kt` | `plugins` lists the transport | 8 |
| `mobile/crates/memento-app-android/Cargo.toml`, `src/lib.rs`; `mobile/crates/memento-app/Cargo.toml`, `src/lib.rs`, `src/health.rs` (new, removed in part G) | The base URL; the proof screen | 8, 9 |
| Documents of task 10 | Docs | 10 |

---

### Task 1: Desk checks, and the probes the design rests on (controller; size: small) **Not blocked**; the phone half only when the phone is free

Spec §16.3: a probe that disagrees stops the plan, and the design changes first.

- [ ] **Desk (no phone), recorded in "Execution notes" with the source read:** T7, which buffers of the platform's `HttpURLConnection` implementation and its TLS layer keep request and response bytes and for how long (AOSP `external/okhttp` as Android ships it, and Conscrypt); T8, whether ART's collector can move a small `byte[]` before Kotlin zero-fills it; the documented parts of T2 (whether `connectTimeout` covers DNS and the TLS handshake; whether `"PATCH"` is an accepted method; whether a fixed-length POST is re-sent after a connection failure; transparent gzip); T11's documented default (no `CookieHandler`, no `ResponseCache`).
- [ ] **Phone (controller):** a throwaway probe build (never committed) with the same `HttpsURLConnection` setup as task 7. T1: `disconnect()` from another thread ends a blocked read at once and stops a POST body mid-write (a slow local server reached through `adb reverse`, plain HTTP in the probe build only; that covers a plain read only, so the same case is run once against an HTTPS server that holds its answer, and the plan records which of the two ran if the HTTPS one cannot be set up). T2's run-time parts. T11: `CookieHandler.getDefault()` and `ResponseCache.getDefault()` are null in an app process. T9 is task 11's (D7: the maintainer names the proxy tool when it runs). Restore every phone setting changed and check each.
- [ ] Record each result; a disagreement stops tasks 6 and 7 until the design is changed.

**Done when:** T1, T2, T7, T8 and T11 are recorded.

---

### Task 2: The crate and its channel (tier: prose or several files; size: small) (D1 answered 2026-12-06: the limit is 32 MiB + 64 KiB)

**Files:** `mobile/Cargo.toml`, `mobile/Cargo.lock`, `mobile/crates/memento-app-transport/Cargo.toml`, `src/lib.rs`, `src/tests.rs`.

**Behaviour:** `pub const TRANSPORT_CHANNEL: Channel = Channel::new("me.mementosite.app.https").sensitive().max_message(TRANSPORT_MAX_MESSAGE_BYTES)` (`Channel::new`, `sensitive` and `max_message` are `const fn`, `channel.rs`); `pub const TRANSPORT_MAX_MESSAGE_BYTES: usize = 33_619_968` (32 MiB + 64 KiB, decision 24), with a doc that names its Kotlin twin. `[package.metadata.framebind]`: `kind = "plugin"`, `channel = "me.mementosite.app.https"`, `sensitive = true`, `max-message` the same number. The crate's version is the workspace's. Lock versions copied from the framework's lock as part A task 5 did (no fresh resolve).

- [ ] **Step 1: Tests first:** `the_channel_is_sensitive_with_its_limit` (through a `TestNative` call over the limit: `TooLarge`, nothing sent); `the_metadata_matches_the_channel` (reads `Cargo.toml`'s metadata at test time with `include_str!` and compares the three values; a mismatch fails). Run: compile errors naming the constants.
- [ ] **Step 2: Implement.** Run the app workspace checks; `cargo deny check` passes with no new licence. List the changed files.

**Done when:** both tests pass and `cargo metadata` lists the crate with its metadata.

---

### Task 3: The request encoder and the shared vectors (tier: needs design judgment; size: medium) (after task 2)

**Files:** `src/wire.rs`, `src/wire/tests.rs`, `wire-vectors.txt`.

**Behaviour (spec §7.2, request):** method `SEND = 0`; `Writer::sensitive()`; version `u8` 1; base URL `str`; method `u8` (0 GET, 1 POST, 2 PUT, 3 PATCH, 4 DELETE, from `memento_core::api::Method`); path and query `str`; headers `list_len` then per header `str` name and `bytes` value; body `option` then `bytes`. The `User-Agent` header is added here (decided item 3). Header values are written from their `Zeroizing<String>` bytes, never copied to a new `String`. `wire-vectors.txt` gets a header that states the format in words and a line per case: name, then the hex of the message (the live-update file's form).

- [ ] **Step 1: Tests first:** each vector encodes to its hex (GET with no body; POST with a JSON body and a bearer header; each method byte; an empty header list; a body of 0 bytes, which differs from no body); `the_encoded_request_is_wiped_when_dropped` (the `Payload`'s sensitive flag); `user_agent_is_the_app_version` (equals `memento-app`'s `CARGO_PKG_VERSION`, read from its `Cargo.toml` through the workspace version). Run: they fail.
- [ ] **Step 2: Implement.** Run the checks. List the changed files.

**Done when:** every request vector round-trips and the file states its format.

---

### Task 4: The strict reply decoder and the error mapping (tier: needs design judgment; size: medium) (after task 3) **Needs part F task 2** (the `Cancelled` variant; F2 answered 2026-12-06)

**Files:** `src/wire.rs`, `src/wire/tests.rs`, `wire-vectors.txt`.

**Behaviour (spec §7.2, reply and failures):** version `u8` exactly 1; status `u32` in 100..=599, refused otherwise; retry-after `option` then `u32` seconds, refused above 86,400; replayed `bool`; body `bytes`, refused above 32 MiB (the contract's cap, `transport.rs`); `Reader::finish`. Any decode failure is `ApiError::Network(NetworkError::Io)`, the payload wiped. The mapping, as §7.2's table plus decided item 1:

| From the channel | To |
| --- | --- |
| a reply that decodes | `Ok(HttpResponse)` |
| a reply that does not | `Network(Io)` |
| `Plugin { code: 1 }` | `Network(Connect)` |
| `Plugin { code: 2 }`, `TimedOut` | `Network(Timeout)` |
| `Plugin { code: 3 }`, `Plugin { code: 7 }` | `Network(Tls)` |
| `Plugin { code: 4 }` | `Network(Io)` |
| `Plugin { code: 5 }`, `TooLarge` | `Network(TooLarge)` |
| `Plugin { code: 6 }` | `InvalidInput("request")` |
| `Cancelled`, `HostGone` | `Network(Cancelled)` (part F task 2) |
| `Busy` | `Network(Connect)` (decided item 1) |
| `Missing`, `UnknownMethod`, `BadMessage`, any other code (-1 included) | `Network(Io)` |

`PluginError` is `#[non_exhaustive]`: the match has a wildcard arm that maps to `Network(Io)`, with a test.

- [ ] **Step 1: Tests first:** each reply vector decodes; one refusal vector each: version 0 and 2, status 0, 99, 600 and `u32::MAX`, a trailing byte, a body over 32 MiB inside the channel limit (the vector states the length and the test builds the bytes), a retry-after of 86,401, a truncated message; `every_error_maps_as_the_table_says` (one assertion per row); `a_refused_reply_is_wiped`. Run: they fail.
- [ ] **Step 2: Implement.** Run the checks. List the changed files.

**Done when:** every vector and every row passes.

---

### Task 5: `PluginTransport` over `call_with` (tier: needs design judgment; size: medium) (after task 4)

**Files:** `src/lib.rs`, `src/tests.rs`.

**Behaviour:** `impl Transport for PluginTransport`: encode, `call_with(SEND, payload, deadline, &token)` with the control's current token and deadline (decided item 2; `REQUEST_DEADLINE = 30 s`), decode or map. `Send + Sync`. Never called on the UI thread (`BlockingChannel` debug-asserts it). `Debug` prints the channel name only. `TransportControl`'s `Debug` prints the deadline only.

- [ ] **Step 1: Tests first** (`TestNative` as the native side; the call runs on a test thread):
  - `a_reply_comes_back_as_a_response`;
  - `the_deadline_ends_the_call_with_a_timeout_and_a_cancel` (a native side that never answers, a short deadline set through the control: `Network(Timeout)`, and the native side sees the `Cancel` after the `Call`);
  - `cancelling_the_token_ends_a_waiting_call` (`Network(Cancelled)` at once, a `Cancel` sent);
  - `a_call_with_a_cancelled_token_sends_nothing`;
  - `use_token_switches_later_calls_only` (the old token cancelled, `use_token` with a fresh one: the next call goes out with the new deadline);
  - `a_closed_bridge_is_cancelled` (`HostGone` maps to `Network(Cancelled)`);
  - `debug_shows_no_header_or_body` (a request with a bearer header and a body: neither appears in any `Debug` of the transport, the control, or the encoded payload);
  - `no_logging_call_in_the_crate` (reads every `src/**.rs` with `include_str!` and finds no `println!`, `eprintln!`, `dbg!`, `print!` or `log::`; the check itself fails when a line is added on purpose).
  Run: they fail.
- [ ] **Step 2: Implement.** Run the checks. List the changed files.

**Done when:** the eight tests pass.

---

### Task 6: The Kotlin half: refusals before any I/O (tier: needs design judgment; size: medium) **Needs part A tasks 4 and 6** (built, in review); D3 and D6 answered 2026-12-06 (after task 4; task 1's desk results read)

**Files:** `HttpsTransportPlugin.kt`, `Connector.kt`, `RequestCheck.kt`, their tests, `mobile/app/android/app/build.gradle.kts` (test fixtures and the vectors copy).

**Behaviour:** `class HttpsTransportPlugin(allowedHost: String, connector: Connector = PlatformConnector) : Plugin` with `channel = "me.mementosite.app.https"`, `runsOnMain = false`, `concurrency = 1`, `sensitive = true`, `maxMessage` = the Rust value (a KDoc line names the Rust twin). The class declares the plugin contract's companion constants `CHANNEL`, `MAX_MESSAGE_BYTES` and `SENSITIVE` (framework `d36e29a9`, renamed on 2026-12-06), which the generated metadata check reads without building the plugin, and sets `channel`, `maxMessage` and `sensitive` from them. `onCall` reads the request with `MessageReader` and refuses with code 6, before any connection: a version other than 1; a base other than `https://<allowedHost>` (no user info, port, path, query or fragment; ASCII case-insensitive); a path that does not start with a single `/` or holds whitespace, a control character, `#` or `\`; a header name that is not an HTTP token; a value with CR or LF; `Host`, `Content-Length`, `Transfer-Encoding`, `Connection`; a method byte above 4; trailing bytes. Code 7 when `CookieHandler.getDefault()` or `ResponseCache.getDefault()` is not null. `Connector` is the seam: `fun open(url: URL): HttpsURLConnection`-like, defined so a JVM fake can stand in (the implementer settles its shape; it has no network in tests). `allowedHost` is checked at construction (non-empty, a host name only). It is the one host of `app.env.API_HOST`, and Kotlin checks every call's base against it (spec §7.8 (a), D3). The app module's build gets `testImplementation(testFixtures(project(":host")))` and a task that copies `wire-vectors.txt` into the unit tests' resources (D6).

- [ ] **Step 1: Tests first** (JUnit 4, `PluginTesting.forTest`, `TestPluginHost`; the vectors read from the copied resource): every request vector decodes to its fields; one test per refusal above, each asserting code 6 or 7 and that the fake connector was never asked; `the_cookie_handler_test_restores_the_default`; `the_plugin_matches_its_rust_half` (`channel`, `maxMessage`, `sensitive` against `FramebindPluginMetadata`'s constants from part A task 4); `no_logging_call_in_the_transport_sources` (no `android.util.Log`, `println`, `printStackTrace` in `transport/`). Run: they fail.
- [ ] **Step 2: Implement.** Run the checks. List the changed files.

**Done when:** every refusal is tested and none reaches the connector.

---

### Task 7: The Kotlin half: the connection, the cap, cancel and wipes (tier: needs design judgment; size: medium to large) (after task 6)

**Files:** `HttpsTransportPlugin.kt`, `CappedBody.kt`, their tests, `wire-vectors.txt` (reply vectors written by Kotlin are compared with Rust's).

**Behaviour (spec §7.4, §7.5):** per call: `instanceFollowRedirects = false`, `useCaches = false`, `connectTimeout = 10_000`, `readTimeout = 30_000`; the method set; headers through `setRequestProperty`; a body with `setFixedLengthStreamingMode(size)` and `doOutput`; the connection registered for `onCancel`, then `call.isCancelled` checked (part B's rule); a watchdog `host.schedule(10_000)` before an explicit `connect()`, cancelled when `connect()` returns; on firing it answers code 2 and calls `disconnect()`. The body is read from `inputStream`, or `errorStream` for a status of 400 and above (a missing error stream is an empty body), through `CappedBody`: counts the bytes read (after the platform undoes gzip), refuses past 32 MiB with code 5 whatever `Content-Length` says, grows its array by copy and zero-fills the old one. `Retry-After` of digits only (at most 10) becomes seconds, else none; `Idempotent-Replayed: true` is true. The reply is written with `MessageWriter` (it zero-fills what it replaces). Exceptions map: `UnknownHostException`, `ConnectException`, `NoRouteToHostException` to 1; `SocketTimeoutException` to 2; `SSLException` and subclasses to 3; any other `IOException` to 4. `onCancel(callId)` disconnects that call's connection. The plugin sets no `SSLSocketFactory`, `HostnameVerifier` or trust manager and calls no `setDefault*` on `HttpsURLConnection`: the platform's defaults check certificates against the trust store the network security config allows (spec §7.6; the contract's certificate line). Every array that held the request, the body or the reply is zero-filled on every path. `PATCH`: if task 1 found the platform refuses it, the call answers code 6 and the gap is recorded.

- [ ] **Step 1: Tests first** (a fake `Connector` whose connection records its settings and plays a script): the settings above for a GET and a POST; `the_platform_trust_is_left_as_it_is` (the fake connection records any call to `setSSLSocketFactory` or `setHostnameVerifier` and the test finds none; a source check finds no `TrustManager`, `setDefaultSSLSocketFactory` or `setDefaultHostnameVerifier` in `transport/`); `a_302_comes_back_as_a_status`; `exactly_32_mib_is_a_reply` and `one_byte_more_is_code_5`, also with a lying `Content-Length` and through a gzip stream; `an_error_status_reads_the_error_stream` and `a_missing_error_stream_is_an_empty_body`; `retry_after_digits_and_a_date`; `replayed_is_read`; one test per exception class; `the_watchdog_answers_code_2_and_disconnects` (a fake `connect()` that blocks; `TestPluginHost.runScheduled()` fires the block); `a_connect_that_returns_cancels_the_watchdog`; `a_cancel_during_a_read_disconnects_and_the_late_answer_is_ignored`; `every_buffer_is_zero_filled` on success, error, cancel and a refused executor (the fake keeps references to the arrays it was given and saw written); each reply vector encodes to its hex. Run: they fail.
- [ ] **Step 2: Implement.** No function over 60 lines; `HttpsTransportPlugin.kt` under 500 lines (the reader, the cap and the checks are their own files). Run the checks. List the changed files.

**Done when:** every test passes and the reply vectors agree with Rust's.

---

### Task 8: The app requests the network: manifest, config, registration (tier: prose or several files; size: medium) D2 to D6 answered 2026-12-06 (after task 7)

**Files:** `mobile/app/framebind-app.properties`, `AndroidManifest.xml`, `res/xml/network_security_config.xml` (new), `MainActivity.kt`, `app/build.gradle.kts` (D4), `mobile/crates/memento-app-android/Cargo.toml` and `src/lib.rs`, `mobile/crates/memento-app/src/lib.rs` (the root takes its base URL), a config test (new).

**Behaviour:**
- The manifest file gains `app.env.API_HOST = api.mementosite.me`, `plugin.memento-app-transport.module = :app`, `plugin.memento-app-transport.class = me.mementosite.app.transport.HttpsTransportPlugin`, `permission.android.permission.INTERNET = true`, each with a comment line giving its reason.
- `AndroidManifest.xml`: `<uses-permission android:name="android.permission.INTERNET"/>`; on `<application>`, `android:networkSecurityConfig="@xml/network_security_config"` beside `usesCleartextTraffic="false"`, which part A task 6 writes.
- `network_security_config.xml` (D2): `<base-config cleartextTrafficPermitted="false">` with `<trust-anchors><certificates src="system"/></trust-anchors>`; no `<domain-config>`, no `<debug-overrides>`, so a debug build trusts no user CA either. No `<pin-set>` (D5: no certificate pinning in 2.5).
- `MainActivity.plugins = listOf(HttpsTransportPlugin(BuildConfig.API_HOST))`.
- `memento-app-android` depends on `memento-app-transport`; the base URL as decided item 5.
- The release-host check (D4): a release build whose `app.env.API_HOST` is not `api.mementosite.me` fails, checked in the app's own `app/build.gradle.kts` (the framework's plugin cannot hold the app's host, rule 10).
- The config's content is checked by this task's unit test (D8). A rule in the framework's Gradle plugin for every app that requests `INTERNET` belongs to the seized-phone design's piece 4 and is not part of 2.5.

- [ ] **Step 1: Tests first:** `the_config_refuses_cleartext_and_user_cas` (a JVM test that parses the resource XML: the base config, one anchor `system`, no `domain-config`, no `debug-overrides`; it fails on a copy with `<certificates src="user"/>`); the release-host check's own test (a release build with another host fails with a message naming the key, not the value); part A's merged-manifest and permission checks pass for the app (a build); the generated metadata test passes (`HttpsTransportPluginExistsAndIsAPlugin`; the plugin has a constructor parameter, so task 6's test compares the values). Run: they fail.
- [ ] **Step 2: Implement.** `../../framebind/scripts/build-android.sh debug --app .` and `release --app .` from `mobile/app`. `aapt2 dump permissions` lists `INTERNET` only. Run the checks. List the changed files.

**Done when:** both builds pass every check of part A's plugin, and the config test fails on the user-CA copy.

---

### Task 9: The proof screen (tier: prose or several files; size: small) (after task 8)

**Files:** `mobile/crates/memento-app/src/health.rs` (new), `src/lib.rs`, its test. Removed by part G.

**Behaviour (spec §7.10):** the root makes the `BlockingChannel` on the UI thread (`TRANSPORT_CHANNEL.blocking()`), a worker thread sends `GET /health` through `PluginTransport` with a token of its own, and the status (or the error's fixed message) reaches the screen through `ui_channel` (part C). A test with `TestNative` answering 200 shows "Server: 200"; an error shows the connection line; no frame at rest after the value arrives.

- [ ] Tests first, implement, run the checks, list the files.

**Done when:** the test passes; on the phone the screen shows 200 (task 11).

---

### Task 10: Documentation (tier: prose or several files; size: medium) (after task 9)

- [ ] `mobile/AGENTS.md` and `mobile/README.md`: the map gains `crates/memento-app-transport`, the vectors file, the Kotlin half's folder, the Gradle test command.
- [ ] The 2.5 spec: an "As built" note at the end of §7 (decided items 1 to 7; `Busy`), §18 decisions 24 and the answers to D1 to D8; with D1 (a), the recorded "32 MiB limit" in CD §5.3 (`framebind/docs/specs/2026-11-13-components-plugins-design.md`), D-REUSE-04 and roadmap R-APP-1 becomes "32 MiB + 64 KiB". The spec's §14.3 row on the HTTP stack's buffers gets task 1's T7 and T8 findings.
- [ ] `framebind/docs/decisions.md`: one entry for part D (the next free D-PLUGIN id): the mapping, the control, the vectors file, the allowed host, the deviations of decision 25 restated with T7 and T8. `framebind/docs/status.md`: part D's line.
- [ ] This plan's "Where the work stands" and "Execution notes". List the changed files.

**Done when:** no document says the transport is unbuilt or names a limit other than D1's answer, and every changed sentence is checked against the code.

---

### Task 11: The probes and the overhead on the phone (controller, device; size: medium) (after task 9; when the phone is free)

- [ ] Install the app's debug build (test account only, decision 22; this task signs in to nothing). Focus check before every input. The proof screen shows 200.
- [ ] T9 (D7): with an intercepting proxy (the maintainer names the tool and its version when the probe runs) and a user CA on the phone, the app answers the TLS line; then remove the CA and the proxy setting and check both are gone.
- [ ] T4 (rule 17's line for app work, spec §15.2): a 1 MiB and a 32 MiB reply through the transport against a direct Kotlin `HttpsURLConnection` call in the probe build, release builds: latency (median of 10) and peak PSS. Recorded in `framebind/benchmarks/results/android/<date>-transport.md`; nothing personal in it.
- [ ] Restore every phone setting changed and check each; uninstall the probe build.

**Done when:** T4 and T9 are recorded and agree with the design, or the disagreement is written up for the maintainer.

---

## Rule 17: the native comparison

Spec §15.2 classes the transport as app work, not a framework feature: it is the app's plugin on the framework's channel. Its overhead against a direct Kotlin `HttpsURLConnection` call (latency and peak memory for a 1 MiB and a 32 MiB reply) is measured once, task 11 (probe T4). The channel's own native comparison is part B's (its task 8).

## Needs the maintainer's word

Answered 2026-12-06: every recommendation of D1 to D8 is accepted. Each row starts with its answer.

| # | Question | Recommendation | Was blocking |
| --- | --- | --- | --- |
| D1 | **Answered 2026-12-06: (a), 33,619,968 bytes.** **Decision 24, the channel's limit.** (a) 32 MiB + 64 KiB (33,619,968 bytes): the contract's 32 MiB body cap plus room for the status and headers; the recorded "32 MiB" in CD §5.3, D-REUSE-04 and R-APP-1 is amended. (b) Exactly 32 MiB, with the body cap lowered by the framing | (a): the body cap every client shares stays 32 MiB | Task 2 |
| D2 | **Answered 2026-12-06: (a), as written.** **The network security config's content** (network trust). Decision 5 approved HTTPS only and system CAs only; confirm the file: cleartext refused in the base config, system anchors only, no `domain-config` and no `debug-overrides`, so a debug build trusts no user CA either. (a) As written. (b) The same, with a `debug-overrides` block that trusts user CAs in debug builds (for inspecting traffic during development) | (a): decision 5 said "in debug builds too", and a debug build signs in to the test account only (decision 22) | Task 8 |
| D3 | **Answered 2026-12-06: (a), one allowed host from `app.env.API_HOST`, checked in Kotlin (spec §7.8 (a)).** **The allowed host** (network trust). One host, `api.mementosite.me`, from `app.env.API_HOST`: compiled into the Rust base URL and passed to the Kotlin half, which refuses any other base; nothing overrides it at run time; debug builds use the same host (decision 22 decides the account they use). The spec's options (§7.8): (a) the base sent with every call and checked by Kotlin against the one host it was built with; (b) the host fixed in Kotlin only, Rust sending paths; (c) the base sent once at start | (a): one build value, both halves refuse another host, no state across activity recreation | Tasks 6, 8 |
| D4 | **Answered 2026-12-06: yes, in the app's build file.** **A release build checks its host** (a build-configuration edit in the app's own Gradle project, `mobile/app/android/app/build.gradle.kts`; the framework's plugin cannot hold the app's host, rule 10): a release build whose `app.env.API_HOST` is not `api.mementosite.me` fails | Yes, in the app's build file | Task 8 |
| D5 | **Answered 2026-12-06: (a), no pinning in 2.5.** **Certificate pinning:** none in 2.5 (spec §2.2; milestone 4's open decision). A CA the platform trusts that misissues for the API's host stays an accepted risk (§14.4). (a) No pinning in 2.5. (b) Pin the API's certificate keys in the network security config now (`<pin-set>` with a backup pin and an expiry), which needs a key-rotation plan for the server | (a): pinning without a rotation plan can lock every installed build out of the API | Nothing |
| D6 | **Answered 2026-12-06: (a), both.** **The app module's other build edits:** `testImplementation(testFixtures(project(":host")))` (decision 23's form) and a task that copies `wire-vectors.txt` into the unit tests' resources (the live-update module's pattern). (a) Both. (b) No copy task: the Kotlin tests hold their own copy of the vectors, kept equal to the Rust file by a check | (a): one file, as `plugins/live-update` does | Tasks 6, 7 |
| D7 | **Answered 2026-12-06: (a), an intercepting proxy and a user CA on the phone; the maintainer names the tool when the probe runs.** **How probe T9 is run** (the phone's trust store, a tool): (a) an intercepting proxy (a new tool on the Mac, rule 3) and a user CA installed on the phone for the probe, both removed after; (b) no T9: rely on the config test of task 8 and the platform's documented rule that a base config with system anchors trusts no user CA | (a): the only proof on a real phone that a user CA is refused; the tool and its version for the maintainer to name | Task 11's T9 |
| D8 | **Answered 2026-12-06: (a) now; (b) belongs to seized-phone piece 4.** **Where the config's content is checked:** (a) the app's own unit test (task 8); (b) also a rule in the framework's Gradle plugin for every app that requests `INTERNET` (a framework build edit, and a policy for every Framebind app: no user CAs, no debug overrides), which fits the seized-phone design's piece 4 ("manifest facts checked by the build") | (a) now; (b) proposed for piece 4 | Nothing in this plan |

## Order and dependencies

```
Task 1 (desk now; phone when free)
D1 ─► Task 2 ─► Task 3 ─► Task 4 (part F task 2) ─► Task 5 ─┐
part A tasks 4, 6 + D3, D6 ───────────────► Task 6 ─► Task 7 ┴─► Task 8 (D2 to D6) ─► Task 9 ─► Task 10
                                                                                        └─► Task 11 (phone, D7)
```

- **Needs:** part B (built), part C (built; task 9's `ui_channel`), part F task 2 (`NetworkError::Cancelled`, for task 4's mapping), part A tasks 4 and 6 (built, in review: the metadata constants and the app's Gradle project).
- **Rust and Kotlin run side by side:** tasks 2 to 5 (Rust, `mobile/crates`) and tasks 6 and 7 (Kotlin, `mobile/app`) touch no common file except `wire-vectors.txt`: task 3 writes the request vectors before task 6 reads them, and task 4 the reply vectors before task 7 compares.
- **Part G follows part D** (and A, C, E, F, H, I1a, K): it removes task 9's screen and builds the session on `PluginTransport` and `TransportControl`.
- Other sessions edit `framebind/`: this plan edits nothing there except documents in task 10, each re-read first.

## Execution notes

**2026-12-11: replaced.** The maintainer made the transport a framework plugin ([D-PLUGIN-18](../../../framebind/docs/decisions.md#d-plugin-18)), so this plan's tasks moved to [the HTTPS plugin's plan](../../../framebind/docs/plans/2026-12-11-https-plugin.md): tasks 2 to 7 (the crate, the encoder, the decoder, the client over `call_with`, the Kotlin half) are replaced by its framework tasks N1 to N7, task 8 is M2, task 9 is M3, task 11's T9 is M4, task 11's T4 is N12 (now rule 17's measure in the gallery against the Compose twin), task 1 is N0 and N13, and task 10 is part of N14. What that plan changed against this one is its section 1 (DP1 to DP20) and the decision entry [D-PLUGIN-20](../../../framebind/docs/decisions.md#d-plugin-20).

**2026-12-12: what exists.** Built and reviewed: `framebind-plugin-https` and `:plugin-https` (committed in `55e75a5d`); the adapter `crates/memento-app-transport` (`PluginTransport::new(https, &ApiConfig, token)`, `TransportControl`, the `User-Agent`, the strict parse of `Retry-After` and `Idempotent-Replayed`, the mapping to `ApiError`); the app's plugin entry and `INTERNET` key, `app.env.API_HOST`, the release-host check, the network security config (system CAs only, no `debug-overrides`) with `NetworkSecurityConfigTest`; and the proof screen (`crates/memento-app/src/health.rs`: `GET /health` from a worker thread started at the first `ui_channel` delivery, the answer shown through a `ui_channel`). Desk probes T2, T7, T8 and T11 are recorded in that plan's "Execution notes" (N0). On the phone since: the app's `GET /health` (M4's first part, 2026-12-12, "Server: 200"), the measure (N12, 2026-12-12) and the probes (N13, 2026-12-14), recorded in that plan's "Execution notes"; M4's second part (T9) is not run. The adapter's `is_valid_path` restates `memento-core`'s private path check, for part G to merge when `memento-core` is next changed.
