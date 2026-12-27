# The HTTPS plugin, `framebind-plugin-https`, for 0.1.0 (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Status:** written on 2026-12-11 under [D-PLUGIN-18](../decisions.md#d-plugin-18); built on 2026-12-11 and 2026-12-12, the phone tasks N12 and N13 run on 2026-12-12 and 2026-12-14, except M4's second part and the later halves (N15, N16); the plugin as built is [D-PLUGIN-20](../decisions.md#d-plugin-20). Lane N ("network") of [`2026-12-11-first-public-release.md`](2026-12-11-first-public-release.md).

**Where the work stands (keep this line current):** 2026-12-14: built, reviewed, verified and committed: N0 to N4, N5a, N6, N7, M1 to M3 in `55e75a5d`; N5b, N8, N9, N10, N11 and N14 in `0ae1fc11`; N12 and N13, run on the phone, in `fca6a9a8`. N12 ([results](../../benchmarks/results/android/2026-12-12-https-plugin.md)): latency level at 1 MiB and 32 MiB, peak memory level at 32 MiB and behind at 1 MiB, the gallery's launch-window memory, which the maintainer accepted as a recorded exception on 2026-12-14. N13 agrees with N0's reading, so N7 stays closed. M4's first part passed ("Server: 200"). N17 (more than one call at a time, the maintainer's choice of 2026-12-14 after N13's DNS stall) in `cd564acb`: a default of 2, 1 to 8. The final lane review (2026-12-14): ready for 0.1.0 with fixes; its fix wave done and re-reviewed (not committed). N17's step 3 ran on the phone on 2026-12-14 ([results](../../benchmarks/results/android/2026-12-14-https-plugin.md)): every judged measure level. Lane N's tasks for 0.1.0 are done. After 0.1.0: M4's second part (T9, an intercepting proxy the maintainer names; the maintainer, 2026-12-14: the Memento app's tasks wait until 0.1.0 is released), N15 (Apple half) and N16 (Windows and Linux half) after 0.1.0. Ledger: `.superpowers/sdd/2026-12-11-https-plugin/progress.md`.

**Goal:** Framebind 0.1.0 ships a hardened HTTPS client as a framework plugin. An app on the framework sends a request from a worker thread with a cancel token and gets back a status, the response headers it asked for and a body, over Android's platform stack: HTTPS only, to hosts the app allows, no redirects, no caches, no cookies, a connect bound, a whole-request deadline, a body cap, a sensitive channel, nothing logged. The crate is published on crates.io and its Kotlin half on Maven Central as `dev.framebind:plugin-https`. The first-party Memento app reaches its API through it, keeping only its own configuration and the adapter that implements `memento-core`'s `Transport`.

**Architecture:** the shape of [D-PLUGIN-08](../decisions.md#d-plugin-08) for framework plugins, as `plugins/live-update/` has it.

| Half | Where | What |
| --- | --- | --- |
| Rust | `plugins/https/rust`, crate `framebind-plugin-https` (`#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`) | The request and response types, the configuration with the app's allowed hosts and limits, the limits as named public constants, the strict request checks, the encoder, the strict reply decoder, the error type, `Https::send` over `BlockingChannel::call_with` with the caller's `CancelToken` |
| Kotlin | `plugins/https/android`, Gradle module `:plugin-https`, package `dev.framebind.plugin.https` | `HttpsPlugin`: a background plugin (`runsOnMain = false`, `concurrency = 1` (N17: `DEFAULT_CONCURRENCY` 2, 1 to `MAX_CONCURRENCY` 8, by the constructor), `sensitive = true`) that runs each call over `HttpsURLConnection` behind an internal `Connector` seam; its manifest declares `INTERNET` |
| Shared | `plugins/https/wire-vectors.txt` | The request and reply layouts as hex vectors, read by both test suites (the `plugins/live-update/wire-vectors.txt` pattern), with the neutral host `api.example.com` (RFC 2606) |

**What stays the Memento app's** (`mobile/`, private): the adapter crate `mobile/crates/memento-app-transport` (`PluginTransport` implements `memento_core::api::Transport` over `Https`; `TransportControl` switches the token and deadline; the `User-Agent`; the parse of `Retry-After` and `Idempotent-Replayed`; the mapping to `NetworkError`), the allowed host (`app.env.API_HOST = api.mementosite.me`), the release-host check in the app's own build file, the network security config and its unit test, the plugin entry and `INTERNET` key in `mobile/app/framebind-app.properties`, and the proof screen. No framework file names the app or its host (rule 10).

**What an app configures, and how:** the allowed hosts (each `host` or `host:port`, at most `MAX_ALLOWED_HOSTS`) on both halves: in Rust through `HttpsConfig`, in Kotlin through `HttpsPlugin(allowedHosts)` or the manifest's `<meta-data>` (question Q1); a lower body cap, connect bound and deadline through `HttpsConfig`, each refused above the framework's cap. The channel's name, its limit and its `sensitive` flag are fixed constants: the generated metadata test reads them off the Kotlin class and compares them with the crate's `[package.metadata.framebind]`, so they cannot vary per app.

**Which side (D-PLUGIN-15):** the request runs in the Kotlin half over the platform stack, the recorded size exception of [D-REUSE-04](../decisions.md#d-reuse-04) (rustls with `ring` measured +1.50 MiB on the arm64 library). Everything that decides (the checks, the limits, the parse of headers an app asked for) stays in Rust.

**Tech stack:** Rust 1.100.0; `framebind-core` and `zeroize` (already workspace dependencies); Kotlin through AGP 9.5.1 with `java.net` and `javax.net.ssl` only; JUnit 4.13.2 and `:host`'s test fixtures. No new dependency.

**Inputs:** [D-PLUGIN-18](../decisions.md#d-plugin-18), D-PLUGIN-06, D-PLUGIN-08, D-PLUGIN-15, D-REUSE-04, D-DESKTOP-03, D-OSS-17 to D-OSS-19, D-SCOPE-25; the finished design this plan reworks, [`../../../mobile/docs/plans/2026-12-06-m25-d-https-transport.md`](../../../mobile/docs/plans/2026-12-06-m25-d-https-transport.md) ("the Part D plan": its hardening, decided items 1 to 7, the answers D1 to D8, probes T1, T2, T4, T7 to T9, T11); the 2.5 spec [`../specs/2026-11-17-milestone-2-5-first-real-slice.md`](../specs/2026-11-17-milestone-2-5-first-real-slice.md) §7, §4.2, §4.3, §14.2, §14.3, §15.2, §16.3, §18 decisions 5, 22, 24, 25; [`../../AGENTS.md`](../../AGENTS.md); [`../guides/writing-a-plugin.md`](../guides/writing-a-plugin.md); `plugins/live-update/`; the release plan (lanes, section 9 on lane E, task X); the SDK plan [`2026-12-11-framebind-sdk.md`](2026-12-11-framebind-sdk.md) (task S4); `mobile/crates/memento-core/src/api/transport.rs`; `mobile/AGENTS.md`. Code facts were read on 2026-12-11; other agents edit the tree, so each task reads its files again first.

---

## 1. The split, and what departs from the Part D plan

The Part D plan's hardening is kept as designed: `HttpsURLConnection`, `instanceFollowRedirects = false`, `useCaches = false`, a 10 s connect bound with the watchdog on `PluginHost.schedule`, `connectTimeout` and `readTimeout` set, fixed-length streaming for a body, no `SSLSocketFactory`, `HostnameVerifier` or trust manager of its own, the refusal (code 7) when `CookieHandler.getDefault()` or `ResponseCache.getDefault()` is set, the 32 MiB body cap counted after the platform undoes gzip and never trusting `Content-Length`, the 33,619,968-byte channel (D1), `concurrency = 1`, the sensitive channel, the `Connector` seam, the error codes 1 to 7 with fixed messages, the shared vectors, no logging and a source check for it on both sides, every array zero-filled on every path. The answered decisions stay answered: 5 (`INTERNET`, HTTPS only, system CAs only), 22 (debug builds sign in to the test account only), 24 (D1), 25 (the recorded deviations), D2 to D8.

What changes, and why (each is the plan's; the review checks against this list):

| # | Departure from the Part D plan | Reason |
| --- | --- | --- |
| DP1 | Channel `framebind.https`, crate `framebind-plugin-https`, Kotlin `dev.framebind.plugin.https.HttpsPlugin` (was `me.mementosite.app.https`, `memento-app-transport` as a plugin crate, `HttpsTransportPlugin`) | D-PLUGIN-18; rule 10 |
| DP2 | A set of allowed hosts, each `host` or `host:port` (was one host, port 443 only) | A framework serves apps with several hosts and APIs on another port; the rule-17 measure's local server needs a port (section 5) |
| DP3 | A request carries a full `https://` URL that Rust parses strictly and sends as host, port and path (was base URL plus path) | Generic; the adapter joins `ApiConfig::base_url` and `path_and_query` |
| DP4 | The reply carries the values of the response headers the request named (at most `MAX_KEPT_HEADERS`, each at most `MAX_KEPT_VALUE_BYTES`), not `retry_after` and `replayed` | `Idempotent-Replayed` and the meaning of `Retry-After` belong to the Memento backend; the strict parse of both moves to the adapter, in Rust, so Kotlin decides less (D-ANDROID-01) |
| DP5 | The `User-Agent` is the adapter's header (Part D decided item 3), not the plugin's | Rule 10; the plugin adds no header |
| DP6 | The connect bound, the deadline and the body cap travel in each request, set by the app within the framework's caps, and each half checks them against its own caps | "Limits within the framework's caps" can only be these three: the channel limit and `sensitive` are fixed (above) |
| DP7 | A framework error type, `HttpsError`, with one variant per distinction of Part D task 4's table; the adapter maps it to `NetworkError` (section 2.4) | The framework knows no `ApiError` |
| DP8 | Kotlin builds the reply in one array (prefix, then the body read into the same array, then its length written in place) and Rust moves the body out of the reply in place | Rule 17 now binds in full (section 5): fewer live copies of a 32 MiB reply |
| DP9 | The adapter crate is a plain crate with no `[package.metadata.framebind]`; the app's manifest entry is `plugin.framebind-plugin-https.*` | The plugin crate is the framework's |
| DP10 | Rule 17 in full: a gallery arm against a Compose twin page, release builds, a results file (was "app work, measured once", spec §15.2) | D-PLUGIN-18 makes it a framework feature |
| DP11 | The vectors use `api.example.com`; no test or vector of the framework names the app's host | Rule 10 |

Added after task N0's desk probes (2026-12-11; sources in "Execution notes"):

| # | Departure | Reason |
| --- | --- | --- |
| DP12 | A body on a `GET` is refused (`RequestFault::Body`; Kotlin code 6) | The platform turns a `GET` with `doOutput` into a `POST` (`HttpURLConnectionImpl.initHttpEngine`) |
| DP13 | A request with a body, an empty one included, must carry `Content-Type` (`RequestFault::Header`; Kotlin code 6) | The platform adds `Content-Type: application/x-www-form-urlencoded` to a body-permitting method that names none; refusing keeps DP5 (the plugin adds no header) and leaves the choice with the app. A `POST`, `PUT`, `PATCH` or `DELETE` with no body still gets that default from the platform, with `Content-Length: 0`: recorded, as are the platform's `User-Agent` (from `http.agent`: the device's model and build) and `Accept-Encoding: gzip` when the request names none |
| DP14 | Every method but `GET` is sent with `doOutput` and `setFixedLengthStreamingMode(n)`, `n = 0` with no body | Without a fixed length the platform buffers the body in a `RetryableSink` and can re-send it whole after a failure on a reused connection; with one, even 0, the body sink streams and is never re-sent (read in `newHttpEngine` and `HttpEngine.sendRequest`) |
| DP15 | The whole-request deadline is Rust's `call_with` timeout: on timeout the bridge sends a Cancel (`wait_for_answer`) that reaches `onCancel`, which calls `disconnect()`. `readTimeout`, set to the deadline, bounds each read only. The Kotlin watchdog bounds `connect()` (DNS, TCP, TLS and the request headers); after `connect()` returns, and after the body write, Kotlin checks its fired flag and `isCancelled` and answers once | `connectTimeout` bounds one TCP connect per address, DNS has no bound and `disconnect()` cannot cut it short, a cancel can land before the socket exists, and writes have no bound |
| DP16 | The cookie-handler and response-cache check runs before `openConnection()` (N6) and again after it, before `connect()` (N7) | Both are captured at `openConnection()` |
| DP17 | `onDetach` disconnects every registered connection | The bridge answers pending calls "host gone" on detach but does not interrupt a running `onCall` (`Plugin.kt`) |
| DP18 | The reply buffer never holds fewer than 16 KiB | ART never moves an array of 12 KiB or more (its large-object space); a trimmed reply under 12 KiB may move before its zero-fill, recorded with T8 |
| DP19 | Keep-alive stays (no `Connection: close`) and `concurrency = 1` stays; N13 measures a DNS stall (the maintainer, 2026-12-11, after N0). After N13's stall the maintainer chose more than one call at a time before 0.1.0 (2026-12-14, task N17) | Latency must read level with the twin (Q6), and DP14 already stops body re-sends; the pooled connections' TLS buffers join the recorded deviations, and raising the concurrency later is additive |
| DP20 | A kept response header's value holds printable ASCII and tab only, like a request header's value: Rust's decoder refuses any other byte (`HttpsError::Malformed`), and the platform half answers code 4 for such a value, as for one over `MAX_KEPT_VALUE_BYTES` (the controller, 2026-12-11, at N3's report) | "Not ASCII" let CR, LF and NUL through to the app; one character rule for header text on both sides |

---

## 2. The public API

### 2.1 Rust: `framebind-plugin-https`

Every item has its doc line as written here (rule 12, guideline 41: each Kotlin twin is named in the doc).

| Item | Doc line |
| --- | --- |
| `pub const CHANNEL: Channel` | The plugin's channel: `framebind.https`, sensitive, with `MAX_MESSAGE_BYTES` as its limit; every platform half declares the same three (on Android `HttpsPlugin`). |
| `pub const MAX_MESSAGE_BYTES: usize = 33_619_968` | The largest message either way: `MAX_BODY_BYTES` plus 64 KiB for the URL, the headers and the framing. Kotlin twin `HttpsPlugin.MAX_MESSAGE_BYTES`. |
| `pub const MAX_BODY_BYTES: usize = 33_554_432` | The largest request or response body, 32 MiB; a response over it is `HttpsError::TooLarge`, counted after decompression, never trusting `Content-Length`. Kotlin twin `HttpsPlugin.MAX_BODY_BYTES`. |
| `pub const DEFAULT_CONNECT_TIMEOUT_MS: u32 = 10_000` | The connect bound when the configuration sets none: DNS, TCP and the TLS handshake. |
| `pub const MAX_CONNECT_TIMEOUT_MS: u32 = 30_000` | The longest connect bound an app may set. Kotlin twin `HttpsPlugin.MAX_CONNECT_TIMEOUT_MS`. |
| `pub const DEFAULT_DEADLINE_MS: u32 = 30_000` | The whole-request deadline when the configuration sets none, to the last byte of the body. |
| `pub const MAX_DEADLINE_MS: u32 = 300_000` | The longest deadline an app may set. Kotlin twin `HttpsPlugin.MAX_DEADLINE_MS` (its `readTimeout` cap). |
| `pub const MAX_ALLOWED_HOSTS: usize = 16` | The most entries in an allowed-host list. Kotlin twin `HttpsPlugin.MAX_ALLOWED_HOSTS`. |
| `pub const MAX_URL_BYTES: usize = 8_192` | The longest URL. Kotlin twin `HttpsPlugin.MAX_URL_BYTES`. |
| `pub const MAX_HEADERS: usize = 64` | The most request headers. Kotlin twin `HttpsPlugin.MAX_HEADERS`. |
| `pub const MAX_HEADER_BYTES: usize = 32_768` | The most bytes of request header names and values together. Kotlin twin `HttpsPlugin.MAX_HEADER_BYTES`. |
| `pub const MAX_KEPT_HEADERS: usize = 8` | The most response headers a request may ask for. Kotlin twin `HttpsPlugin.MAX_KEPT_HEADERS`. |
| `pub const MAX_KEPT_VALUE_BYTES: usize = 1_024` | The longest value of a kept response header; a longer one is `HttpsError::Io`. Kotlin twin `HttpsPlugin.MAX_KEPT_VALUE_BYTES`. |
| `pub enum Method { Get, Post, Put, Patch, Delete }` (`#[non_exhaustive]`, `Copy`) | An HTTP method the plugin sends. |
| `pub struct HttpsConfig { pub allowed_hosts: Vec<String>, pub connect_timeout_ms: u32, pub deadline_ms: u32, pub max_body_bytes: usize }` with `Default` (the defaults above, no host) | What an app allows and the limits it sets, each at most the framework's cap; checked by `Https::new`. A field-bag struct (D-API-01, rule 14). |
| `pub struct Https` (`Clone`, `Send`, `Sync`) | The client: a blocking channel to the plugin and the checked configuration. |
| `pub fn Https::new(config: HttpsConfig) -> Result<Https, ConfigError>` | UI thread, inside the runtime: checks the configuration and makes the blocking channel. `# Panics` outside `Runtime::enter`. |
| `pub fn Https::send(&self, request: Request, cancel: &CancelToken) -> Result<Response, HttpsError>` | Any thread but the UI thread: checks the request, sends it, and returns any status, or the error; a cancelled token ends the call at once and closes its connection. |
| `pub struct Request` (private fields; wiped on drop) | One request: method, URL, headers, the response headers to keep, an optional body. |
| `pub fn Request::new(method: Method, url: Zeroizing<String>) -> Request` | A request with no header and no body; the URL is checked by `Https::send`. |
| `pub fn Request::header(self, name: &str, value: Zeroizing<String>) -> Request` | Adds a request header. |
| `pub fn Request::body(self, body: Zeroizing<Vec<u8>>) -> Request` | Sets the body; an empty body differs from none. |
| `pub fn Request::keep_header(self, name: &str) -> Request` | Names a response header whose value the response carries. |
| `pub fn Request::deadline(self, deadline: Duration) -> Request` | Sets this request's whole-request deadline in place of the configuration's; 0 or over `MAX_DEADLINE_MS` is refused by `Https::send` (`RequestFault::Limits`). |
| `pub struct Response` (private fields; wiped on drop) | Any status, the kept headers and the body. |
| `pub fn Response::status(&self) -> u16` | The status, 100 to 599. |
| `pub fn Response::header(&self, name: &str) -> Option<&str>` | The value of a kept header (ASCII case-insensitive), the last the server sent; `None` when it sent none or the request did not keep it. |
| `pub fn Response::body(&self) -> &[u8]` and `pub fn Response::into_body(self) -> Zeroizing<Vec<u8>>` | The body. |
| `pub enum HttpsError` (`#[non_exhaustive]`, `Display` fixed sentences, `std::error::Error`) | Why a request got no complete answer (section 2.4); its variants below. |
| `pub enum RequestFault` (`#[non_exhaustive]`) | Which part of a request was refused before any I/O; its variants below. |
| `pub enum ConfigError` (`#[non_exhaustive]`) | Why a configuration is refused; its variants below. |

The variants and their doc lines:

| Variant | Doc line |
| --- | --- |
| `HttpsError::Refused(RequestFault)` | The request was refused before any I/O, by this crate's checks or by the platform half; nothing was sent. |
| `HttpsError::Connect` | DNS failed, or the connection was refused or dropped while connecting. |
| `HttpsError::Busy` | A queue on the way to the plugin was full; the call never reached it and nothing was sent. |
| `HttpsError::Timeout` | The connect bound or the deadline ran out. |
| `HttpsError::Tls` | The TLS handshake failed, an untrusted certificate included. |
| `HttpsError::PlatformStores` | The platform's HTTP stack is set up to store cookies or responses (on Android, a process-wide cookie handler or response cache), so the call was refused before any I/O. |
| `HttpsError::Io` | The connection failed mid-request, a kept header was over its cap, or the platform half failed in another way. |
| `HttpsError::TooLarge` | The response body is over the cap; it is not truncated. |
| `HttpsError::Malformed` | The reply does not decode; it is wiped. |
| `HttpsError::Mismatch` | The halves disagree on a method or a message: they are of different versions. |
| `HttpsError::Cancelled` | The caller's token was cancelled; the request may have reached the server. |
| `HttpsError::Closed` | The host went away with the call pending or before it was sent. |
| `HttpsError::Unavailable` | No platform half is registered on the channel: the app did not list one, or its platform has none. |
| `RequestFault::Url`, `Host`, `Path`, `Header`, `KeptHeader`, `Body`, `Limits` | The URL's form; a host or port outside the allowed list; the path; a request header, or a body with no `Content-Type`; a kept header name; a body over the cap or on a `GET`; a deadline of 0 or over its cap. |
| `RequestFault::PlatformHalf` | The platform half refused the request (code 6). |
| `ConfigError::NoHost`, `TooManyHosts`, `BadHost` | The allowed-host list is empty, over `MAX_ALLOWED_HOSTS`, or holds an entry that is not `host` or `host:port`. |
| `ConfigError::ConnectTimeout`, `Deadline`, `BodyLimit` | That limit is 0 or over its cap. |

`Debug` of `Https` prints the channel name and the host count; of `Request` the method, the URL's host, the path's length, the header names' count and the body's length; of `Response` the status, the kept-header count and the body's length. No URL path, query, header value or body appears in any `Debug` or `Display` (rule 7). `CancelToken` is `framebind_core::plugin::CancelToken`, which apps already reach.

**The strict checks in Rust, before any I/O** (`HttpsError::Refused(fault)`, nothing sent): scheme exactly `https://`; no user info, no fragment; a host of ASCII letter-digit-hyphen labels (1 to 63 bytes, 253 at most), compared in lower case, and IP literals refused; a port in 1 to 65535 only when the allowed entry names it, else 443; the host and port in the allowed list exactly (no wildcard, no subdomain); a path that starts with a single `/` and holds no whitespace, control character, `#`, `\` or non-ASCII byte; the whole URL at most `MAX_URL_BYTES`; header names HTTP tokens, values printable ASCII and tab, no duplicate name (ASCII case-insensitive), `Host`, `Content-Length`, `Transfer-Encoding` and `Connection` refused, at most `MAX_HEADERS` and `MAX_HEADER_BYTES`; kept names HTTP tokens of at most 64 bytes, at most `MAX_KEPT_HEADERS`, no duplicate; a body at most the configured cap, none on a `GET` (DP12), and a `Content-Type` header on every request with a body, an empty one included (DP13).

**The message budget (DP6, D1's 64 KiB):** the largest request beside a full body is 1 (version) + 4 + 253 (host) + 4 (port) + 1 (method) + 4 + 8,192 (path) + 4 + 64 × 8 + 32,768 (headers) + 4 + 8 × (4 + 64) (kept names) + 12 (three limits) + 1 + 4 (body framing) = 42,308 bytes; the largest reply beside a full body is 1 + 4 + 4 (the kept list's count) + 8 × (1 + 4 + 1,024) + 4 = 8,245 bytes. Both fit 65,536. A `const` assertion in the crate holds `MAX_BODY_BYTES` plus each sum under `MAX_MESSAGE_BYTES`.

### 2.2 The wire, version 1

One method, `SEND = 0`. Request, written with `Writer::sensitive()`: `u8` version 1; `str` host; `u32` port; `u8` method (0 GET, 1 POST, 2 PUT, 3 PATCH, 4 DELETE); `str` path and query; `list_len` then per header `str` name and `bytes` value (the Rust side never makes a `String` of a value it did not get as one); `list_len` then per kept name `str`; `u32` connect bound in ms; `u32` deadline in ms (the request's, else the configuration's: Rust's `call_with` timeout, the whole-request bound, whose Cancel ends the Kotlin call; Kotlin's `readTimeout`, a bound on each read, DP15); `u32` body cap; `option` then `bytes` body, last.

Reply: `u8` version 1; `u32` status; `list_len` then one entry per kept name, in the request's order, each `option` then `str`; `bytes` body, last. Rust refuses (`HttpsError::Malformed`, the payload wiped): a version other than 1; a status outside 100 to 599 (never cast); an entry count other than the request's; a kept value over `MAX_KEPT_VALUE_BYTES` or with a byte outside printable ASCII and tab (0x20 to 0x7E, 0x09: the set of a request header's value, DP20); a body over the request's cap; any byte after the body (`Reader::finish`). The body stays in the reply's own buffer: `Payload::into_vec`, then `copy_within` to the front, the tail zero-filled, `truncate` (DP8).

The platform half's error codes, the same for every half (on Android through `PluginCall.error`, one fixed English message each): 1 connect, 2 timeout, 3 TLS, 4 I/O, 5 too large, 6 refused request, 7 the platform is set up to store responses or cookies; -1 is the bridge's (`onCall` threw).

### 2.3 Kotlin: `:plugin-https`

| Item | KDoc line |
| --- | --- |
| `class HttpsPlugin(allowedHosts: Set<String>) : Plugin` | The HTTPS plugin's Kotlin half; refuses at construction (an `IllegalArgumentException` with a fixed message) a set that is empty, over `MAX_ALLOWED_HOSTS` or holds an entry that is not `host` or `host:port`. Its Rust twin is `framebind_plugin_https`. |
| `constructor()` | Reads the allowed hosts from the app's manifest, `<meta-data android:name="dev.framebind.plugin.https.ALLOWED_HOSTS" android:value="a.example,b.example:8443"/>`, in `onAttach`; with none or a bad one, every call answers code 6 (question Q1) |
| `internal constructor(allowedHosts: Set<String>, connector: Connector)` | The seam the JVM tests use; not public |
| `override val channel`, `runsOnMain = false`, `concurrency = CONCURRENCY`, `maxMessage`, `sensitive` | Set from the companion constants |
| `companion object`: `CHANNEL = "framebind.https"`, `MAX_MESSAGE_BYTES = 33_619_968`, `SENSITIVE = true`, `MAX_BODY_BYTES`, `MAX_CONNECT_TIMEOUT_MS`, `MAX_DEADLINE_MS`, `MAX_ALLOWED_HOSTS`, `MAX_URL_BYTES`, `MAX_HEADERS`, `MAX_HEADER_BYTES`, `MAX_KEPT_HEADERS`, `MAX_KEPT_VALUE_BYTES`, `CONCURRENCY = 1` (N17: `DEFAULT_CONCURRENCY = 2` and `MAX_CONCURRENCY = 8`), `ALLOWED_HOSTS_META_DATA` | Each names its Rust twin (guideline 90); the first three are what the generated metadata test reads |

`Connector`, the request reader, the checks, the capped reply buffer and the exception mapping are `internal`. Kotlin repeats every check of section 2.1 against its own allowed set and caps (code 6), builds the `URL` and checks its host and port again, and keeps no field that holds a request, a header value or a body (guideline 73).

### 2.4 Errors, and the Memento adapter's mapping

| From the channel or Kotlin | `HttpsError` | Memento adapter: `ApiError` |
| --- | --- | --- |
| A reply that decodes | `Ok(Response)` | `Ok(HttpResponse)`, with `retry_after` and `idempotent_replayed` parsed from the kept headers (below) |
| A reply that does not decode | `Malformed` | `Network(Io)` |
| Rust's checks, or code 6 | `Refused(RequestFault)` | `InvalidInput("request")` |
| Code 1 | `Connect` | `Network(Connect)` |
| `PluginError::Busy` | `Busy` | `Network(Connect)` (Part D decided item 1; D-SCOPE-25 item 3) |
| Code 2, `PluginError::TimedOut` | `Timeout` | `Network(Timeout)` |
| Code 3 | `Tls` | `Network(Tls)` |
| Code 7 | `PlatformStores` | `Network(Tls)` |
| Code 4 | `Io` | `Network(Io)` |
| Code 5, `PluginError::TooLarge` | `TooLarge` | `Network(TooLarge)` |
| `PluginError::Cancelled` | `Cancelled` | `Network(Cancelled)` (D-SCOPE-25) |
| `PluginError::HostGone` | `Closed` | `Network(Cancelled)` |
| `PluginError::Missing` | `Unavailable` | `Network(Io)` |
| `UnknownMethod`, `BadMessage` | `Mismatch` (the halves are of different versions) | `Network(Io)` |
| Any other code (-1 included), any other `PluginError` (the wildcard arm, `PluginError` is `#[non_exhaustive]`) | `Io` | `Network(Io)` |

The adapter's own strict parse (in Rust, DP4): it keeps `Retry-After` and `Idempotent-Replayed`; a `Retry-After` of 1 to 10 ASCII digits is seconds, refused above 86,400 as `Network(Io)`, any other form (an HTTP date) is none; `Idempotent-Replayed` is true only for `true`.

### 2.5 How an app registers the plugin

1. The views crate depends on `framebind-plugin-https` (by path in this repository, by version once published).
2. The app module depends on the Kotlin half: `implementation(project(":plugin-https"))` with `include` and `projectDir` in its settings, or `implementation("dev.framebind:plugin-https:<version>")` once published.
3. `framebind-app.properties`: `plugin.framebind-plugin-https.module` (a Gradle path such as `:plugin-https`, or after task N9 a Maven `group:name`, `dev.framebind:plugin-https`), `plugin.framebind-plugin-https.class = dev.framebind.plugin.https.HttpsPlugin`, `permission.android.permission.INTERNET = true` (the module's manifest declares it, so `checkPermissions<Variant>` refuses the app without the key).
4. The app's manifest: `android:networkSecurityConfig` and `android:usesCleartextTraffic="false"`, which `MergedManifestRules` requires today of an app that requests `INTERNET`; the config's content is checked by task N10 (section 3.4).
5. The activity's `plugins` list `HttpsPlugin(...)`.

The Gradle plugin's checks then hold the halves together: `checkPluginList` matches the crate (found in `cargo metadata` whether it comes by path or from a registry, `CargoMetadata.java`) with the entry; the generated unit test reads `CHANNEL`, `MAX_MESSAGE_BYTES` and `SENSITIVE` off `HttpsPlugin` without building it and compares them with the crate's metadata (`channel = "framebind.https"`, `sensitive = true`, `max-message = 33619968`).

---

## 3. Security

### 3.1 What crosses, and what stays

| Crossing | What | Form |
| --- | --- | --- |
| Rust to Kotlin, the sensitive channel | Host, port, path and query, headers (bearer tokens), kept names, limits, the body (an auth hash, a refresh token) | One encoded message, wiped on both sides after use |
| Kotlin to Rust | Status, kept header values, the body (tokens, ciphertext) | One reply array, zero-filled by Kotlin once handed on; wiped in Rust on drop |
| Never crosses | Keys, passwords, decrypted content: nothing of the app but the request | |

Kotlin keeps no field that holds a request, a header value or a body; the connection is held per call in a thread-safe map for `onCancel` only, and removed on every path.

### 3.2 Wiping (rule 8, guideline 73)

Rust: `Request` holds `Zeroizing` URL, values and body; the encoded request is a sensitive `Writer`'s output; a reply that fails to decode is wiped; `Response` wipes on drop. Kotlin zero-fills the request array once read, the body array once written to the connection, every array the reply buffer outgrows, and the reply array once handed to `PluginCall.reply` (task N7 reads the bridge first and records whether it already wipes a sensitive reply), on success, error, cancel and a refused executor. Not wipeable, recorded (decision 25, spec §14.3): header values and the URL become Java `String`s; the platform stack's I/O and TLS buffers (T7: okio's process-wide segment pool, the zlib window, Conscrypt's plaintext buffers kept with a pooled connection for up to 5 minutes, BoringSSL's read buffer freed unzeroed); the collector may move an array under 12 KiB before its zero-fill, leaving a copy until the end of that collection (T8; DP18 keeps the reply buffer out of reach of it).

### 3.3 No logging, hostile replies

No logging on either side (rule 7, guideline 70): no `println!`, `eprintln!`, `dbg!`, `print!` or `log::` in the crate; no `android.util.Log`, `println` or `printStackTrace` in the module; each half has a source check that fails on one (and is shown to fail when a line is added). A plugin error carries a fixed message, never an exception's text, which may hold a URL. The reply is hostile input (rule 38, guideline 45): decoded strictly as section 2.2 says, each refusal a negative test with a shared vector (guideline 69): versions 0 and 2, status 0, 99, 600 and `u32::MAX`, a missing or an extra kept entry, a kept value over its cap or not ASCII, a body over the request's cap inside the channel limit, a trailing byte, a truncated message; and on the Kotlin side every refused request (section 2.1's list), a cookie handler or cache set, the body cap with a lying `Content-Length` and through gzip, a closed or cancelled call.

### 3.4 The network security config: the Gradle plugin's check

Today `MergedManifestRules` requires of an app that requests `INTERNET` (its own or a library's, as the merged manifest holds it) that `<application>` sets `usesCleartextTraffic="false"` and names a `networkSecurityConfig`; it does not read the config. The Part D plan's D8 put a content check in the app's own test and left (b), a rule for every app, to the seized-phone design's piece 4, whose table lists `usesCleartextTraffic` and `networkSecurityConfig` as "Checked, unchanged" (`specs/2026-11-22-seized-phone-design.md` §8).

**Recommendation: (b) now, in 0.1.0, as task N10** (question Q3). A framework that ships an HTTPS client as its default (D-PLUGIN-18, pillar 1) then lets no app built with the published Gradle plugin trust user-installed CAs or allow cleartext through a config file nobody reads. The check:

- reads the config file the variant's **merged resources** resolve (`res/xml/<name>.xml` of the merged resource folder of that variant), never `src/main/res`, so a debug overlay or a library resource is what is checked;
- refuses `cleartextTrafficPermitted="true"` on `base-config` and on any `domain-config`;
- refuses `<certificates src="user"/>` in `base-config` and any `domain-config`;
- refuses `src="user"` inside `debug-overrides` unless the manifest carries a new named line `security.off.user-ca-in-debug = <reason>` (a manifest-only switch, a second kind beside `SecurityOptOut`'s Rust-marker kind, following the seized-phone design's named-line model), and only for a debuggable variant;
- accepts a bundled anchor (`src="@raw/..."`) in a `domain-config`, which is narrower than the system store;
- fails through `FailureMessage.of(file, key, what)` naming the file and the element, never a value (rule 76), with a TestKit test per refusal.

It is a build-logic change (rule 4) and a policy for every Framebind app: the maintainer's word. With (a) only, the published plugin of 0.1.0 checks nothing of the file, and a published version cannot change; the check would come in a 0.x minor.

---

## 4. Publishing for 0.1.0

**The crate.** Lane D's pattern, applied to this crate (task N5; re-read lane D's result first): `description`, `repository = "https://github.com/Framebind/Framebind"`, `readme = "README.md"` (a short crate README with the section 2.5 steps), `keywords` and `categories`, the crate's own `publish` (lane D moves `publish = false` from the workspace to the unpublished crates), `LICENSE-MIT` and `LICENSE-APACHE` copied into `plugins/https/rust/`, `license.workspace = true`. `cargo package -p framebind-plugin-https --list` shows the licence files and the README. The tests read `../wire-vectors.txt`, outside the package: like the other crates' tests, they do not travel (release plan §2.2, accepted). It depends on `framebind-core` only, so it publishes right after `framebind-core` in step 12.

**The Kotlin half on Maven Central, `dev.framebind:plugin-https`, through lane E's `android/gradle/publishing.gradle.kts`** (task N8). What it must add:

1. `:plugin-https` applies `maven-publish` and `signing`, `singleVariant("release") { withSourcesJar() }`, a publication `release` with `artifactId = "plugin-https"`, a POM `name` and `description`, and `apply(from = "../../../android/gradle/publishing.gradle.kts")`.
2. **The version lookup:** the script reads `../../Cargo.toml` and states that both projects applying it sit two folders below `framebind/`; `plugins/https/android` sits three below. The script finds `framebind/Cargo.toml` by a path that does not depend on the applying project's depth (the task chooses the mechanism), with a `PublishingScriptTest` fixture three folders deep.
3. **No copy of `:host`'s publishing parts (rule 20):** the empty javadoc JAR and the emptied file repositories `staging` and `unitTest` move from `android/host/build.gradle.kts` into the shared script (or a second shared script beside it), used by both modules; `:host`'s `ReleasePublicationTest` still passes unchanged.
4. The POM depends on `dev.framebind:host` at the same version (from `api(project(":host"))`); a `ReleasePublicationTest` of the module checks the listing (AAR, sources JAR, javadoc JAR, POM, module file, checksums), the POM's dependency and licences, and that no test-fixture artifact is published.
5. `android/gradle/verification-metadata.xml` regenerated as `AGENTS.md` says; any new entry is a finding.
6. The signed check of release plan §9 is repeated for `plugins/https/android/build/staging-repo/dev/framebind/plugin-https/<version>`.

**Edits for the release plan (made by task N14, the docs task, after re-reading it; this plan adds only the lane row):** the published set gains `framebind-plugin-https` and `dev.framebind:plugin-https`; section 7 step 9 uploads both `dev.framebind:host` and `dev.framebind:plugin-https` in one held deployment; step 11 publishes it; step 12 adds `framebind-plugin-https` after `framebind-core`; question 8's "plugins unpublished" is replaced for this plugin (D-PLUGIN-18 says so); task X gains the steps below.

**Exit test X gains:** `cargo package` includes `framebind-plugin-https`; `:plugin-https:publishToMavenLocal` into the scratch `maven.repo.local`; the outside app depends on `framebind-plugin-https` by version and on `dev.framebind:plugin-https:0.1.0`, names `plugin.framebind-plugin-https.module = dev.framebind:plugin-https` (needs task N9), requests `INTERNET` with a network security config (task N10's check passes), lists `HttpsPlugin(setOf("api.example.com"))`; its generated metadata test passes against the AAR's class; `assembleDebug` and `assembleRelease` pass; the APK's `classes.dex` holds `dev.framebind.plugin.https.HttpsPlugin`.

**A request to the SDK plan, task S4 (lane S writes it; this plan edits nothing of it):** S4 takes a local plugin folder, writes `implementation(project(...))` and no `permission.*` key, and rewrites `FramebindPlugins.kt` from the `plugin.<crate>.class` keys alone (SDK spec §2.3 step 4), so it can write only a call with no argument (inferred: the spec does not show the file's lines). Its spec also records that the framework's own plugins are not addable from outside at 0.1.0; D-PLUGIN-18 changes that for this one. For a published framework plugin it needs a second form, recommended as task **S4b** after S4: `framebind add --plugin https` (a name, not a folder) looks the plugin up in a table compiled into the tool (one row in 0.1.0: crate `framebind-plugin-https`, Maven `dev.framebind:plugin-https`, class `dev.framebind.plugin.https.HttpsPlugin`, permission `INTERNET`), runs `cargo add framebind-plugin-https@=<version>`, writes `implementation("dev.framebind:plugin-https:<version>")` between the markers, `plugin.framebind-plugin-https.module = dev.framebind:plugin-https` (task N9) and `.class`, rewrites `FramebindPlugins.kt` with `HttpsPlugin()` (the no-argument form, question Q1), and prints the lines to review: the `INTERNET` key it does not write, and the `<meta-data>` line for the allowed hosts. The template ships `res/xml/network_security_config.xml` (cleartext refused, system anchors) and references it, so an app that adds the plugin passes the merged-manifest check and task N10's check with no manifest edit beyond the meta-data line (question Q5).

---

## 5. Rule 17: the comparison against a direct Kotlin call

The Part D plan's T4, now a framework measure: the gallery calls the plugin; the Compose twin's page makes the same request with a direct `HttpsURLConnection` call into a `ByteArray`. Release builds both, a 1 MiB and a 32 MiB reply, 10 runs each, ABAB order: latency from the call to the bytes in the caller's hands (Rust `Response` for the gallery, the `ByteArray` for the twin), median and spread; peak PSS during the call (`dumpsys meminfo` sampled, as `compare.sh` reads it) and settled PSS after.

**The server:** the request must be HTTPS to an allowed host. Recommended (question Q7): a Bun TLS server on the Mac (`Bun.serve` with `tls`, Bun is in the toolchain) on `localhost:8443`, reached through `adb reverse tcp:8443 tcp:8443`, with a throwaway certificate made per run with the Mac's `openssl`; the measure builds trust it through a `domain-config` for `localhost` with that certificate as a bundled anchor, added only when a build flag passes its path (`scripts/build-android.sh release --lab-https-ca <pem>` and the twin's Gradle property of the same name; a build-script change, rule 4). No normal build carries the anchor. The allowed host list of the measure is `localhost:8443` (DP2).

**The copies of a 32 MiB reply in this design** (DP8), counted in the plan and checked by the measure: the platform's stream buffers (small); Kotlin's reply buffer, pre-sized from `Content-Length` when present and at most the cap, grown by copy otherwise (old and new live during a growth); the JNI copy into a Rust `Vec` (one, `PluginBridge`'s reply path; task N7 confirms the bridge makes no other); Rust's decode moves the body in place (no copy). `PluginCall.reply` takes a whole `ByteArray`, so a buffer larger than the reply needs one trim copy (task N7; a `reply(bytes, length)` form on `PluginCall` would avoid it and is a `:host` API change outside this plan's files, question Q6). So with an exact length (a `Content-Length` and no transparent gzip, which hides it) at most two full copies are live at once (Kotlin's array during the JNI copy, then Rust's); without one, up to three during the last growth or the trim. The direct call holds one, plus its own growth. Peak memory therefore reads behind native by one copy with a known length and up to two without.

**When it reads behind** (rule 17: an open defect until level or a recorded exception): recommended (question Q6) that the maintainer accepts a recorded exception for peak memory of the extra copies counted above (one with a known length, up to two without), with a chunked reply (the body as several replies or events, each wiped) recorded as a roadmap item, and that latency must read level (within the run's spread) or the plan optimises first (the reply buffer, the pre-size, the JNI path). A result outside that is written up for the maintainer before task N14 records anything as done.

**Where the results go:** `benchmarks/results/android/<date>-https-plugin.md` (release builds, the phone, each run's numbers, nothing personal, no host but `localhost`), linked from the plugin's row in `docs/status.md`. The iOS half of rule 17 comes with the iOS half of the plugin (URLSession), after 0.1.0, recorded in the decisions entry of task N14.

The gallery needs `INTERNET` and the plugin for this (question Q6): a Plugins-page card "HTTPS" that sends one `GET` to the measure server in measure builds and shows the status, and a Lab arm (`open=https` in the lab property) that runs the measure's request on a button, both reading the host from the lab property, never a constant of the framework.

---

## 6. Tasks

### Global constraints

- Paths are relative to `framebind/`, except those starting `../mobile/` or `mobile/`.
- **Never commit, stage or stash** (rule 1). The controller snapshots the tree (`git status --short`) before each task; the review reads the change since. Each implementer lists the files it changed, untracked ones included.
- **No `adb`, no phone** in any implementer task. Tasks N12, N13 and M4 are the controller's, only when the maintainer says the phone is free, with the focus check before every input (rule 16), and every changed phone setting restored and checked.
- **Tests first** (rule 6): each task names the failing output its first run shows; see it, then implement. Every rejection has a negative test (guideline 69).
- **No logging, wipe on every path, no `unsafe`** (section 3).
- **No new dependency** (rule 3). Build edits are only those each task lists, and each waits for the maintainer's word where the task says so (rule 4).
- **Sizes:** in `framebind/`, rules 18, 19 and 96 (3,500 lines a file, a source file aiming at 1,500; 100 lines a non-test function; 4 levels, 7 arguments, complexity 25), rule 84 (a module with children is a folder; tests in their own file), rule 88 (test names of at most 8 words). In `mobile/`, the root `CLAUDE.md`'s 500 lines a source file, 1,000 a test file, 60 a function. Kotlin lines at most 100 columns.
- **Checks.** Rust tasks in `framebind/` ("the crate checks"): `cargo fmt --check`; `cargo clippy -p framebind-plugin-https --all-targets -- -D warnings`; `cargo test -p framebind-plugin-https`; the function-limits line with `-p framebind-plugin-https`; `RUSTDOCFLAGS='-D warnings' cargo doc -p framebind-plugin-https --no-deps`; `scripts/check-size.sh`; `scripts/check-doc-facts.sh` when an `architecture.md` §14 row changed; `cargo deny check` when a `Cargo.toml` changed. Kotlin tasks: `(cd android && ./gradlew :plugin-https:testDebugUnitTest)`, then "Verify a change" step 8 and `scripts/build-android.sh debug`. Build-logic tasks: `(cd android && ./gradlew --offline :build-logic:compileJava :build-logic:test --rerun)`, step 8, `scripts/build-android.sh debug`; one Gradle build of one root at a time, never `./gradlew --stop` in a shared session. The whole "Verify a change" list runs at each commit point the controller chooses. `mobile/` tasks: `mobile/AGENTS.md`'s "Verify a change", plus from task M2 on `(cd mobile/app/android && ../../../framebind/android/gradlew --offline :app:testDebugUnitTest)` and `../../framebind/scripts/build-android.sh debug --app .` from `mobile/app` (with `ANDROID_HOME`). Every cargo line starts with `CARGO_INCREMENTAL=0`.
- `cat` is aliased to `bat`: write files with the editor tools. Delete scratch files. Docs and comments follow guidelines 62 and 63.

### Tiers

**mechanical**, **prose or several files**, **design judgment**, as in the release plan; sizes small (under about 150 changed lines), medium (150 to 400, tests included), large (over 400). The plugin carries tokens: no task runs on the cheapest model, and no reviewer either. N0, N12, N13 and M4 are the controller's.

### Task N0: Desk probes (controller; small; no phone) **Not blocked**

- [ ] Record in this plan's "Execution notes", with the source read: T7 (which buffers of AOSP's `HttpURLConnection` implementation, `external/okhttp` as Android ships it, and Conscrypt keep request and response bytes, and how long); T8 (whether ART's collector can move a small `byte[]` before Kotlin zero-fills it); T2's documented parts (`connectTimeout` and DNS and the TLS handshake; `"PATCH"` accepted; a fixed-length POST re-sent after a connection failure; transparent gzip); T11's documented default (no `CookieHandler`, no `ResponseCache`).

**Done when:** each is recorded with its source; a result that disagrees with section 1's hardening stops N6 and N7 until the design changes.

### Task N1: The crate, its channel, limits and configuration (design judgment; medium) **Not blocked**

**Files:** `plugins/https/rust/Cargo.toml` (new: metadata `kind = "plugin"`, `channel = "framebind.https"`, `sensitive = true`, `max-message = 33619968`; `framebind-core` by path and version, `zeroize.workspace`; dev `framebind-test`; `[lints] workspace = true`), `src/lib.rs`, `src/limits.rs`, `src/config/mod.rs`, `src/error.rs`, `src/tests/{mod,channel,config}.rs`; the root `Cargo.toml` `members` line and `Cargo.lock` (the controller's edit: section 7); `docs/architecture.md` §14 rows for each constant (guideline 36).

**Behaviour:** section 2.1's constants, `CHANNEL`, `HttpsConfig` with `Default`, `ConfigError`, `Https::new`'s configuration check (an empty list, more than `MAX_ALLOWED_HOSTS`, an entry that is not a lower-cased `host` or `host:port` as section 2.1 defines, an IP literal, a duplicate, a limit of 0 or over its cap), the `const` message-budget assertion. `Https` holds the checked configuration and a `BlockingChannel` (`send` arrives in N4).

- [ ] **Step 1: Tests first:** `the_channel_is_sensitive_with_its_limit` (a `TestNative` blocking call over the limit is `TooLarge`, nothing sent); `the_metadata_matches_the_channel` (`include_str!` of `Cargo.toml`, the three values); one test per `ConfigError` case; `limits_over_the_caps_are_refused`; `a_port_is_kept_only_when_named`. Run: compile errors naming `CHANNEL`, `HttpsConfig` and `ConfigError`.
- [ ] **Step 2: Implement.** The crate checks. List the changed files.

**Done when:** every test passes, `cargo metadata` lists the crate with its metadata, and `scripts/check-doc-facts.sh` passes with the new rows.

### Task N2: Requests, their checks and the encoder (design judgment; medium) **After N1**

**Files:** `src/request.rs`, `src/wire/mod.rs` (encoder), `src/tests/{request,vectors}.rs`, `plugins/https/wire-vectors.txt` (new: a header that states the format in words, as the live-update file does; one line per case, name then hex).

**Behaviour:** `Method`, `Request` and its builder (`deadline` included), `RequestFault`, section 2.1's URL, header, kept-name, body and deadline checks (all before any encoding), the encoder of section 2.2. Header values are written from their `Zeroizing<String>` bytes, never copied to a new `String`.

- [ ] **Step 1: Tests first:** each request vector encodes to its hex (a GET with no body; a POST with a JSON body and a bearer header; each method byte; a port; kept names; an empty header list; a body of 0 bytes, which differs from none); one refusal test per check, each asserting the `RequestFault` and that nothing was encoded, `a_body_on_a_get_is_refused` (DP12) and `a_body_without_a_content_type_is_refused` (an empty body too, DP13) among them; `debug_of_a_request_shows_no_secret`; `the_encoded_request_is_sensitive`. Run: compile errors naming `Request` and `Method`.
- [ ] **Step 2: Implement.** The crate checks. List the changed files.

**Done when:** every request vector matches and every check has its negative test.

### Task N3: Responses, the strict decoder and the error type (design judgment; medium) **After N2**

**Files:** `src/response.rs`, `src/wire/mod.rs` (decoder; split into `wire/decode.rs` if it passes one subject), `src/error.rs`, `src/tests/{decode,errors}.rs`, `wire-vectors.txt` (reply and refusal vectors).

**Behaviour:** section 2.2's reply and refusals; the in-place body move; `Response`; `HttpsError` and its `From`-style mapping of section 2.4's first two columns, a wildcard arm for `PluginError`.

- [ ] **Step 1: Tests first:** each reply vector decodes; one refusal vector each (section 3.3's list), the over-cap body built by the test from a length the vector states; `every_error_maps_as_the_table_says` (one assertion per row); `a_refused_reply_is_wiped`; `the_body_moves_without_a_copy` (the `Response`'s buffer is the reply's, by its capacity and address). Run: compile errors naming `Response` and `HttpsError`.
- [ ] **Step 2: Implement.** The crate checks. List the changed files.

**Done when:** every vector and every row passes.

### Task N4: `Https::send` (design judgment; medium) **After N3**

**Files:** `src/client.rs`, `src/tests/{client,logging}.rs`.

**Behaviour:** check, encode, `call_with(SEND, payload, deadline, cancel)` with the request's deadline from the configuration, decode or map. Never on the UI thread (`BlockingChannel` debug-asserts it).

- [ ] **Step 1: Tests first** (`TestNative` as the Kotlin side, the call on a test thread): `a_reply_comes_back_as_a_response`; `the_deadline_ends_the_call_and_sends_cancel`; `cancelling_the_token_ends_a_waiting_call`; `a_cancelled_token_sends_nothing`; `a_closed_bridge_is_closed`; `a_refused_request_sends_nothing`; `debug_shows_no_header_or_body` (`Https`, `Request`, `Response`, the encoded payload); `no_logging_call_in_the_crate` (every `src/**.rs` by `include_str!`; shown failing with a line added). Run: compile error naming `Https::send`.
- [ ] **Step 2: Implement.** The crate checks, then the whole "Verify a change" list once (the controller's commit point for N1 to N4). List the changed files.

The crate checks include `CARGO_INCREMENTAL=0 cargo check -p framebind-plugin-https --target aarch64-apple-ios` and `--target aarch64-apple-ios-macabi` (section 9).

**Done when:** the tests pass and `examples/` is untouched (no example needed: the crate docs carry one `no_run` example of section 2.5's Rust use).

### Task N5: Public-API record, fuzz target, publish metadata (prose or several files; small) **After N4; the metadata after lane D's pattern is reviewed**

**Files:** `plugins/https/rust/tests/public_api.rs` (the `framebind-widgets` pattern through `framebind-core/tests/surface`), `docs/public-api/framebind-plugin-https.txt`; `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/https_reply.rs` and a `#[cfg(fuzzing)] pub mod fuzz_entry` in the crate (the reply decoder is a decoder of outside input, D-TEST-11); `plugins/https/rust/{README.md,LICENSE-MIT,LICENSE-APACHE}` and the `Cargo.toml` publish fields (section 4).

- [ ] **Step 1: Tests first:** the public-API test fails until the record is written (`UPDATE_PUBLIC_API=1` writes it); `RUSTFLAGS="--cfg fuzzing" CARGO_TARGET_DIR=<scratch> cargo check -p framebind-plugin-https` fails until the entry exists.
- [ ] **Step 2: Implement.** The crate checks; `(cd fuzz && cargo fuzz run https_reply -- -max_total_time=600 -timeout=30)` once, then delete `fuzz/corpus`, `fuzz/artifacts`, `fuzz/target` and the scratch target; `cargo package -p framebind-plugin-https --list` in a scratch copy shows the licence files and the README. List the changed files.

**Done when:** the record is reviewed, the fuzz run finds nothing, the package list is right.

### Task N6: The Kotlin module and its refusals (design judgment; medium) **After N2 and N0; the build edits need the maintainer's word (question Q8)**

**Files:** `plugins/https/android/build.gradle.kts`, `src/main/AndroidManifest.xml` (`INTERNET`), `src/main/java/dev/framebind/plugin/https/{HttpsPlugin,Connector,RequestReader,RequestCheck,AllowedHosts}.kt`, `src/test/java/dev/framebind/plugin/https/{RequestRefusalTest,AllowedHostsTest,WireVectorsTest,NoLoggingSourceTest,FakeConnector}.kt`; `android/settings.gradle.kts` (`include(":plugin-https")` and its `projectDir`); the shared vectors-copy script `android/gradle/wire-vectors.gradle.kts`, applied by `:plugin-live-update` and `:plugin-https` in place of a second copy of `WireVectors` (rule 20; D-PLUGIN-16 recorded the first copy).

**Behaviour:** section 2.3; `onCall` reads the request with `MessageReader` and answers code 6 before any connection for every check of section 2.1 against its own set and caps, and for a version other than 1, a method byte above 4 and trailing bytes (DP12's body on a `GET` and DP13's body without `Content-Type` included); code 7 when a cookie handler or response cache is set, checked here before `openConnection()` (task N7 checks again after it, DP16); the meta-data form reads its line in `onAttach`.

- [ ] **Step 1: Tests first** (JUnit 4, `PluginTesting.forTest`, `TestPluginHost`, vectors from the copied resource): every request vector decodes to its fields; one test per refusal, each asserting code 6 or 7 and that `FakeConnector` was never asked; `the_cookie_handler_test_restores_the_default`; both constructors' refusals; `the_meta_data_form_reads_its_hosts` (a fake `Activity`'s application info through `TestPluginHost`, or the parse function alone if the fixture has no activity: the task records which); `no_logging_call_in_the_sources`. Run: compile errors naming `HttpsPlugin`.
- [ ] **Step 2: Implement.** The Kotlin checks; `:plugin-live-update:testDebugUnitTest` still passes on the shared script. List the changed files.

**Done when:** every refusal is tested and none reaches the connector.

### Task N7: The connection, the reply buffer, cancel and wipes (design judgment; large) **After N6 and N3**

**Files:** `HttpsPlugin.kt`, `ReplyBuffer.kt`, `Exceptions.kt` (the mapping to codes), their tests (`ConnectionTest`, `ReplyBufferTest`, `CancelTest`, `WipeTest`), `wire-vectors.txt` (Kotlin's reply vectors compared with Rust's); the §14 rows of the Kotlin twins.

**Behaviour:** the Part D plan's task 7 as written, with DP8: the settings (`instanceFollowRedirects = false`, `useCaches = false`, `connectTimeout` and `readTimeout` from the request, method, headers through `setRequestProperty`, a body with `setFixedLengthStreamingMode` and `doOutput`); the connection registered for `onCancel`, then `call.isCancelled` checked; the watchdog through `host.schedule(connectTimeout)` before an explicit `connect()`, cancelled when it returns, answering code 2 and calling `disconnect()` when it fires; `inputStream`, or `errorStream` from 400 up (a missing error stream is an empty body); `ReplyBuffer` writes version, status and the kept values, then reads the body into the same array (pre-sized from `Content-Length`, at most the request's cap, grown by copy with the old array zero-filled), refuses past the cap with code 5, and writes the body's length in place, trimming with one copy (the old array zero-filled) only when the array is larger than the reply; the exception mapping (`UnknownHostException`, `ConnectException`, `NoRouteToHostException` to 1; `SocketTimeoutException` to 2; `SSLException` and subclasses to 3; other `IOException` to 4); no `SSLSocketFactory`, `HostnameVerifier`, trust manager or `setDefault*`. The host already wipes a sensitive reply array once Rust has copied it, an ignored answer's array included (`PluginCall.answer`, read 2026-12-11): the plugin does not wipe it a second time. After N0 (DP14 to DP18): every method but `GET` sets `doOutput` and `setFixedLengthStreamingMode(n)`, `n = 0` with no body, and opens and closes the body stream; the cookie-handler and response-cache check runs again after `openConnection()` and before `connect()`, answering code 7 and disconnecting with nothing sent; after `connect()` returns, and after the body write, the watchdog's fired flag and `call.isCancelled` are checked, and a fired watchdog answers code 2 even when `connect()` succeeded; `onDetach` disconnects every registered connection; `ReplyBuffer` never holds fewer than 16 KiB; the input or error stream is always closed.

- [ ] **Step 1: Tests first** (the fake connection records its settings and plays a script): the settings for a GET and a POST; `the_platform_trust_is_left_alone` (no call to `setSSLSocketFactory` or `setHostnameVerifier`; a source check finds no `TrustManager`, `setDefaultSSLSocketFactory` or `setDefaultHostnameVerifier`); `a_302_comes_back_as_a_status`; `exactly_the_cap_is_a_reply` and `one_byte_more_is_code_5`, also with a lying `Content-Length` and through a gzip stream; the error stream and its absence; each kept header, absent, over its cap, and with a byte outside printable ASCII and tab (code 4, DP20); one test per exception class; `the_watchdog_answers_code_2_and_disconnects` (`runScheduled()`); `a_returned_connect_cancels_the_watchdog`; `a_cancel_mid_read_disconnects_and_ignores_the_answer`; `every_buffer_is_zero_filled` on success, error, cancel and a refused executor; `the_reply_is_built_in_one_array`; each reply vector encodes to its hex; after N0: `every_non_get_uses_a_fixed_length` (0 with no body), `a_handler_set_during_open_is_refused` (opened, never connected, disconnected), `a_late_connect_answers_code_2_once`, `a_cancel_after_connect_sends_no_body`, `detach_disconnects_every_connection`, `the_reply_buffer_starts_at_16_kib`. Run: the tests fail on the missing connection code (compile errors naming `ReplyBuffer`).
- [ ] **Step 2: Implement.** The Kotlin checks. List the changed files.

**Done when:** every test passes, the reply vectors agree with Rust's, and N13's results (when run) agree; a disagreement reopens this task.

### Task N8: Maven publishing for `:plugin-https` (design judgment; medium) **After lane E is reviewed and committed, and N7**

**Files:** `plugins/https/android/build.gradle.kts`, `android/gradle/publishing.gradle.kts`, `android/host/build.gradle.kts` (the shared parts moved out), the build-logic `PublishingScriptTest` fixture, `plugins/https/android/src/test/.../ReleasePublicationTest.kt`, `android/gradle/verification-metadata.xml`.

**Behaviour:** section 4's six points.

- [ ] **Step 1: Tests first:** the new `ReleasePublicationTest` fails (no publication); the three-deep `PublishingScriptTest` fixture fails on the version lookup. Run: both fail with those messages.
- [ ] **Step 2: Implement.** The Gradle plugin tests; step 8 (with `:plugin-https:testDebugUnitTest` added); `./gradlew :plugin-https:publishToMavenLocal -Dmaven.repo.local=<scratch>`, read the POM, delete the scratch folder. List the changed files.

**Done when:** both modules' publication tests pass and `:host`'s listing is unchanged.

### Task N9: A plugin entry may name a published Kotlin half (prose or several files; small) **After lane S's S5a and S5b and lane E are committed (same module); the maintainer's word (question Q4)**

**Files:** `android/build-logic/src/main/java/dev/framebind/gradle/ManifestValidator.java` (`plugin.<crate>.module` accepts a Gradle path or a Maven `group:name`, each part of the coordinate a Maven id of letters, digits, `.`, `-`, `_`), its tests, `docs/guides/writing-a-plugin.md` §5.4 step 6 (one added sentence).

- [ ] **Step 1: Tests first:** `aMavenCoordinateNamesAModule`, `aCoordinateWithAVersionIsRefused`, `aCoordinateWithThreePartsIsRefused`, `aCoordinateWithASpaceIsRefused`. Run: the first fails with "not a Gradle project path such as :plugin-demo".
- [ ] **Step 2: Implement.** The build-logic checks. List the changed files.

**Done when:** both forms pass and every malformed value is refused naming the key.

### Task N10: The network security config check (design judgment; medium) **After N9; the maintainer's word (question Q3)**

**Files:** a new task class in `android/build-logic` (`CheckNetworkConfigTask.java` or a rule in `MergedManifestRules`, chosen by the implementer and stated), its registration in `FramebindAppPlugin.java`, `ManifestValidator.java` (the `security.off.user-ca-in-debug` key), TestKit fixtures and tests, `docs/reference/framebind-android.md` "Manifest requirements".

**Behaviour:** section 3.4.

- [ ] **Step 1: Tests first:** one TestKit case per refusal (cleartext on the base and on a domain, a user anchor on the base and on a domain, a user anchor in `debug-overrides` without the key, the key on a release variant), one per acceptance (system anchors only; a bundled anchor for one domain; the key with `debug-overrides` in debug), and `aDebugOverlayIsChecked` (a `src/debug/res/xml` file that differs from `src/main`). Run: every refusal case builds (no check yet).
- [ ] **Step 2: Implement.** The build-logic checks; the gallery still builds, with or without N11's `INTERNET` and config. List the changed files.

**Done when:** every case passes and each failure names the file and the element, never a value.

### Task N11: The gallery card, the Lab arm and the Compose twin page (prose or several files; medium) **After N7; the maintainer's word (questions Q6 and Q7)**

**Files:** `crates/framebind-gallery` (the Plugins-page card and the Lab arm, their tests with `TestNative`), `crates/framebind-gallery/Cargo.toml` (the plugin), `android/gallery/{build.gradle.kts,framebind-app.properties,src/main/AndroidManifest.xml,src/main/res/xml/network_security_config.xml,MainActivity.kt}`, `scripts/build-android.sh` and `scripts/build-android-test.sh` (the `--lab-https-ca` flag), `benchmarks/android-compose` (the `--es open https` page: a direct `HttpsURLConnection` call into a `ByteArray`, and its unit test of the URL it builds), `scripts/compare.sh` and `compare-test.sh` (a `page:https` scenario with fixtures), `benchmarks/README.md`.

- [ ] **Step 1: Tests first:** the card shows the status from a `TestNative` answer and a fixed line for an error; the lab arm runs N requests and reports their times through the frame report's lines; `build-android-test.sh` cases for the flag (a missing file, a path with a space); `compare-test.sh` parses the new scenario's fixture. Run: each fails on the missing code.
- [ ] **Step 2: Implement.** "Verify a change" in full (the gallery changed), and the Compose twin's line. List the changed files.

**Done when:** the gallery's release build passes every Gradle check with `INTERNET`, and no normal build carries the lab anchor.

### Task N12: The rule 17 measure on the phone (controller; medium) **After N11; the maintainer's word and the phone**

- [ ] Section 5's runs; the results file; restore the phone (the `adb reverse` rule removed, any setting changed) and delete the throwaway key and certificate.

**Done when:** the results file is written and the verdict is level, or the write-up is with the maintainer (question Q6).

### Task N13: Probes on the phone (controller; small) **When the phone is free; before N7 is called done**

- [ ] A throwaway probe build (never committed) with N7's connection setup: T1 (`disconnect()` from another thread ends a blocked read at once and stops a POST body mid-write; against the measure server of section 5, which also covers HTTPS), T2's run-time parts, `PATCH` sent through the real stack (accepted by implementation only), a DNS stall (how long `connect()` blocks when the resolver gets no answer, and that the Rust deadline still answers on time, DP19), whether `disconnect()` before `connect()` stops nothing (the Kotlin half checks `isCancelled` just before `connect()` for that reason), whether `disconnect()` from `plugin-control` returns at once during a Conscrypt handshake, the bound of a connect still running at shutdown (the watchdog does not run then; `onDetach` ends it after the bridge's wait), T11 (both defaults null in an app process). Record each; restore the phone.

**Done when:** T1, T2 and T11 are recorded and agree, or the disagreement reopens N7.

### Task M1: The Memento adapter crate (design judgment; medium) **After N4** (in `mobile/`)

**Files:** `mobile/Cargo.toml` (member `crates/memento-app-transport`), `mobile/Cargo.lock` (by hand: framework crates at the framework lock's versions, AGENTS.md "Common traps"), `mobile/crates/memento-app-transport/{Cargo.toml,src/lib.rs,src/control.rs,src/map.rs,src/tests.rs}` (or folders where a module has tests, rule 84 is the framework's; `mobile/` follows its own layout).

**Behaviour:** `PluginTransport::new(https: Https, token: CancelToken) -> (PluginTransport, TransportControl)` (Part D decided item 2: `TransportControl::use_token(&self, token, deadline)`, one `Mutex` read per call, never held across it; each request carries the current deadline through `Request::deadline`); `impl Transport`: the URL from `ApiConfig::base_url` and `path_and_query` as a `Zeroizing<String>`, the method, the headers, `User-Agent: Memento/android/<CARGO_PKG_VERSION>` (decided item 3), `keep_header("Retry-After")` and `keep_header("Idempotent-Replayed")`, the body; section 2.4's last column and the adapter's parse; `Debug` prints nothing of a request.

- [ ] **Step 1: Tests first** (`TestNative`; `framebind-test` as a dev-dependency): every row of section 2.4's last column; the `Retry-After` cases (`5`, `86400`, `86401` refused, an HTTP date, 11 digits); `Idempotent-Replayed`; `use_token_switches_later_calls_only`; `user_agent_is_the_app_version`; the logging source check. Run: compile errors naming `PluginTransport`.
- [ ] **Step 2: Implement.** The `mobile/` checks (the NDK clippy line included). List the changed files.

**Done when:** every row and case passes.

### Task M2: The app requests the network (prose or several files; medium) **After M1 and N7; D2 to D6 answered 2026-12-06**

**Files:** `mobile/app/framebind-app.properties` (`app.env.API_HOST = api.mementosite.me`, `plugin.framebind-plugin-https.module = :plugin-https`, `.class`, `permission.android.permission.INTERNET = true`, a reason comment each), `mobile/app/android/settings.gradle.kts` (`:plugin-https` from `../../../framebind/plugins/https/android`, its build folder moved inside the app's root as `:host`'s is), `mobile/app/android/app/build.gradle.kts` (the dependency; the release-host check, D4), `AndroidManifest.xml` (`networkSecurityConfig`), `res/xml/network_security_config.xml` (D2: base config, cleartext refused, system anchors, no `domain-config`, no `debug-overrides`, no `pin-set`, D5), `MainActivity.kt` (`HttpsPlugin(setOf(BuildConfig.API_HOST))`), `memento-app-android` and `memento-app` (the base URL from `option_env!("API_HOST")`, Part D decided item 5), the config's unit test.

- [ ] **Step 1: Tests first:** `theConfigRefusesCleartextAndUserCas` (parses the resource; fails on a copy with `<certificates src="user"/>`); the release-host check's test (a release build with another host fails naming the key, not the value); the generated metadata test for the entry. Run: each fails.
- [ ] **Step 2: Implement.** The `mobile/` checks, the app's Kotlin tests, the debug and release builds (`aapt2 dump permissions` lists `INTERNET` only). List the changed files.

**Done when:** both builds pass every check of the Gradle plugin (N10's too, when it has landed) and the config test fails on the user-CA copy.

### Task M3: The proof screen (prose or several files; small) **After M2**

**Files:** `mobile/crates/memento-app/src/health.rs` (new; removed by part G), `src/lib.rs`, its test.

**Behaviour:** Part D task 9 as written: the root makes the `Https` on the UI thread, a worker sends `GET /health` through `PluginTransport` with a token of its own, and the status (or the error's fixed line) reaches the screen through `ui_channel`.

- [ ] **Step 1: Tests first:** `the_screen_shows_the_status` (`TestNative` answers 200: "Server: 200"); `an_error_shows_the_connection_line`; `no_frame_at_rest_after_the_value`. Run: compile error naming the `health` module.
- [ ] **Step 2: Implement.** The `mobile/` checks and the debug build. List the changed files.

**Done when:** the three tests pass; the phone half is M4.

### Task M4: On the phone (controller; small) **After M3; the maintainer's word and the phone**

- [ ] The app's debug build (no sign-in; decision 22): the proof screen shows 200. T9 (D7): an intercepting proxy the maintainer names, with a user CA on the phone: the screen shows the TLS line; then remove the CA and the proxy setting and check both are gone.

### Task N14: Documents (prose or several files; medium) **After N1 to N11 and M1 to M3**

Each file re-read first (other agents edit them): `AGENTS.md` (map rows for `plugins/https/rust`, `plugins/https/android`, `plugins/https/wire-vectors.txt`; rule 9's list gains the crate; Commands and "Verify a change" step 8 gain `:plugin-https:testDebugUnitTest`; the public-API regenerate line gains the crate); `docs/guides/writing-a-plugin.md` (a published framework plugin's registration); `docs/reference/framebind-android.md`; `docs/architecture.md` (§12 plugins, §14 rows checked); `docs/decisions.md` (one entry, the next free D-PLUGIN id: this plan's departures DP1 to DP19, the answers of section 8, the T7 and T8 findings restated as recorded deviations; D-PLUGIN-08's and D-REUSE-04's status lines point to it); `docs/status.md`; `docs/roadmap.md` (R-APP-1's limit as D1 says; the iOS half and the desktop route of D-DESKTOP-03 as rows); `CHANGELOG.md` ("Added, not breaking"); the release plan's edits of section 4; `docs/README.md`'s row; `mobile/AGENTS.md` and `mobile/README.md` (the adapter crate); the 2.5 spec's "As built" note at the end of §7; the Part D plan's "Execution notes"; this plan's "Where the work stands". `scripts/check-doc-facts.sh` passes.

**Done when:** no document says the transport is the app's plugin or names another limit, and each changed sentence is checked against the code.

### Task N17: More than one call at a time (design judgment; medium) **After N13; before 0.1.0; after Q10 and Q11 are answered**

The maintainer, 2026-12-14, after N13's DNS stall: with `concurrency = 1` a lookup that waits on the resolver (4.2 s with the phone's Private DNS cut off; a resolver that drops packets can take longer) holds every later call, and `disconnect()` does not end it (T2a). This replaces DP19's `concurrency = 1` and Q9's answer.

**Files:** `plugins/https/android` (`HttpsPlugin`: `concurrency` from a constructor argument with Q10's default and bound as named constants; `Connector`, whose map of running calls is keyed by call id, checked under several calls; their tests), `plugins/https/rust` (the docs that say one call at a time; a test with two calls in flight), `docs/architecture.md` §2 and §14 (the plugin's pool and the bound's row), `AGENTS.md` (the map row's "one call at a time"), `CHANGELOG.md` ("Added, not breaking": the constructor argument), D-PLUGIN-20 and this plan's DP19 row.

- [ ] **Step 1: Tests first.** Kotlin: two calls in flight, the first held in a stalled connect (the fake connection's script) while the second completes and answers; a cancel of one leaves the other running; `onDetach` disconnects every running call; each call keeps its own watchdog; a value outside Q10's bound refused at construction. Rust (`TestNative`): two worker threads each get their own reply, and the deadline of one ends only that call. Run: they fail on `concurrency = 1`.
- [ ] **Step 2: Implement**, with Q11's memory rule; the module's checks (Kotlin unit tests, the no-logging source check, `:gallery`'s plugin metadata tests).
- [ ] **Step 3: On the phone** (the maintainer's word): `page:https` again, which sends one call at a time and must still read level. The stalled lookup with two calls is covered by the JVM test of step 1: on the phone it needs a second allowed host in the measure build, a build change (rule 4) this task does not make.

**Done when:** fewer stalled calls than the concurrency no longer hold the next one (as many stalled lookups as the concurrency still do, and `disconnect()` still cannot end one), the tests show it, and `page:https` still reads level.

---

## 7. Order and lanes

```
N0 (desk) ─┐
N1 ─► N2 ─┬─► N3 ─► N4 ─┬─► N5
          └─► N6 ─► N7 ─┼─► N8 (after lane E committed)
                        ├─► N11 ─► N12 (phone)
                        └─► M2 ─► M3 ─► M4 (phone)
          N4 ─► M1 ─────────┘
lane S S5a, S5b + lane E ─► N9 ─► N10
N13 (phone, any time) ─► closes N7
N13 ─► N17 (the maintainer, 2026-12-14; before 0.1.0)
everything ─► N14
```

**Beside the font move (lane A) and the SDK (lane S), without touching their files** (N0 to N5 and M1 now; N6, N7 and N11 once the maintainer's word on their build edits is given): N0 to N7 (only `plugins/https/`, plus N6's `android/settings.gradle.kts` and the new shared vectors script and `:plugin-live-update`'s build file, which lanes A and S do not edit), N5's `fuzz/` files and `docs/public-api/` record (lane A changes `framebind-text`, whose fuzz targets live in the same `fuzz/Cargo.lock`: N5's fuzz edit waits for lane A's lock change to land, or the controller does both), N11 (the gallery and the Compose twin; lane A changes no gallery file), M1 to M3 (`mobile/` only).

**Shared files, named per task:**
- The root `Cargo.toml` `members` line and `Cargo.lock` (N1): lanes A, D, F and lane S's S1a edit them too. The controller makes N1's edit itself at a moment no other edit of those two files is in flight, and tells the lane A, D and S controllers. The crate adds no external dependency, so the lock gains one entry.
- `android/build-logic` (N9, N10): lane E's module and lane S's S5a and S5b. N9 and N10 start after those are reviewed and committed, one Gradle build at a time.
- `android/gradle/publishing.gradle.kts` and `verification-metadata.xml` (N8): lane E's files, uncommitted on 2026-12-11. N8 starts after lane E's commit.
- `AGENTS.md` (N14): lane S's S6a edits it too; N14 re-reads it and adds lines only.
- `docs/architecture.md` §14 (N1, N7): other lanes add rows; each task re-reads before its edit.
- `mobile/Cargo.lock` (M1): updated by hand from the framework lock's versions.

**Needs the phone and the maintainer's word:** N12, N13, M4. **Needs the maintainer's word before it starts:** N6's build edits (Q8), N9 (Q4), N10 (Q3), N11 (Q6, Q7), N17 (Q10, Q11).

---

## 8. The Part D plan, and open questions

**What changes in the Part D plan.** It is replaced by this plan for the framework half (its tasks 2 to 7, the crate, encoder, decoder, `PluginTransport` over `call_with` as a plugin crate, and the Kotlin half). Its app half moves here too, as tasks M1 to M4, because every app task now builds on N4 and N7 and one plan keeps the order in one place: its task 8 is M2, task 9 is M3, task 11's T9 is M4, task 11's T4 is N12 (now rule 17's measure), task 1 is N0 and N13, task 10 is part of N14. It stays the record of decided items 1 to 7 and the answers D1 to D8, which hold except where section 1's DP list departs. Its "Where the work stands" gains one line pointing here (made with this plan).

**Open questions, each with a recommendation:**

| # | Question | Recommendation | Blocks |
| --- | --- | --- | --- |
| Q1 | How the Kotlin half gets its allowed hosts: (a) the constructor only, `HttpsPlugin(allowedHosts)`; (b) also a no-argument constructor that reads `<meta-data android:name="dev.framebind.plugin.https.ALLOWED_HOSTS">` in `onAttach` | (b): the SDK rewrites `FramebindPlugins.kt` from the `plugin.<crate>.class` keys alone (SDK spec §2.3 step 4), so it can write only a no-argument call (inferred), and the meta-data keeps the hosts in the app's own files; the Memento app uses the constructor with `BuildConfig.API_HOST` (D3) | N6 |
| Q2 | Allowed entries with a port (`host:port`), refused unless named | Yes (DP2): a framework serves APIs on other ports, and section 5's measure needs `localhost:8443`; port 443 stays the default | N1 |
| Q3 | The Gradle plugin checks the network security config's content for every app that requests `INTERNET` (section 3.4), with the named line `security.off.user-ca-in-debug` for `debug-overrides` | Yes, in 0.1.0 (task N10): a published plugin version cannot change, and the check is the default a security-first framework ships; the old D8 (b) moves here from seized-phone piece 4 | N10 |
| Q4 | `plugin.<crate>.module` accepts a Maven `group:name` | Yes (task N9): without it no app outside this repository can name the published Kotlin half (release plan question 8's reason), so exit test X fails | N9, X |
| Q5 | The SDK gains `framebind add --plugin https` (task S4b, a table compiled into the tool) and its template ships a network security config | Yes, as a request to lane S's plan; a descriptor read from the published crate needs `cargo metadata`'s JSON, which the tool does not parse | S4b |
| Q6 | The gallery requests `INTERNET` and lists the plugin (the card and the Lab arm of section 5); and the verdict rule if peak memory reads behind by the copies section 5 counts; and whether `PluginCall` gains `reply(bytes, length)` to drop the trim copy | Yes to `INTERNET` (the gallery is not released to a store, and the plugin needs a page in it, rule 17); accept a recorded exception for the extra copies section 5 counts, with a chunked reply as a roadmap item, and require latency level; `reply(bytes, length)` only if the measure shows the trim copy matters | N11, N12 |
| Q7 | The measure's server: a Bun TLS server on the Mac through `adb reverse`, a throwaway certificate per run, trusted only by builds made with `--lab-https-ca <pem>` (a build-script and twin build change) | Yes: no third-party service, no host outside the machine, no anchor in a normal build | N11, N12 |
| Q8 | N6's build edits: `:plugin-https` in `android/settings.gradle.kts`, the module's build file, and one shared vectors-copy script for both plugin modules | Yes: the shared script removes the copy D-PLUGIN-16 recorded instead of making a third | N6 |
| Q9 | `concurrency = 1` in 0.1.0 | Yes, as the Part D plan and spec §7.1 decided; a higher value is additive (a constructor argument) when an app needs parallel requests or T2 shows long DNS stalls; changed on 2026-12-14 after N13's DNS stall: more than one call at a time before 0.1.0 (task N17) | Nothing |
| Q10 | The default and the bound of `concurrency` (task N17) | A default of 4 and a constructor argument from 1 to 8 (`MAX_CONCURRENCY`), near the 5 idle connections the platform's pool keeps (T7); an app that wants one call at a time passes 1. **Answered 2026-12-14: a default of 2 and the argument 1 to 8**, after the controller showed the worst case of the recommended 4 (four 32 MiB replies can need 128 to 256 MB of Java heap, against the test phone's 256 MB per-app limit); 2 is the number the spec's risk table named for long DNS stalls, and the Memento app passes 2 explicitly | N17 |
| Q11 | Peak memory with several calls in flight (task N17): each call can hold a reply up to the body cap, so the bound grows with the concurrency | (a) No shared budget in 0.1.0: the docs state that the concurrency times the body cap bounds the reply buffers, and an app that raises one lowers the other; or (b) a shared budget of in-flight reply bytes, a reply that would pass it refused with code 5. Recommended: (a), since (b) can be added later without a breaking change. **Answered 2026-12-14: (a)** (the maintainer's "start now" after this recommendation) | N17 |

**Answered (the maintainer, 2026-12-11):** Q1 both forms (the constructor and the no-argument meta-data form); Q2 yes, `host` or `host:port`; Q3 yes, task N10 in 0.1.0; Q4 yes, task N9; Q5 yes, the S4b request sent to lane S through the release ledger; Q6 yes to `INTERNET` and the plugin in the gallery, a recorded exception for the extra copies section 5 counts (a chunked reply as a roadmap item), latency must read level, `reply(bytes, length)` only if the measure shows the trim copy matters; Q7 yes; Q8 yes to all three build edits. Q9 was not asked: it blocks nothing and stands as the Part D plan decided.

## 9. Every platform (the maintainer, 2026-12-11)

The maintainer: "plugin should support other platform so we dont recreate or update", and the rule holds for every framework plugin ([D-PLUGIN-19](../decisions.md#d-plugin-19)). 0.1.0 publishes the Android half; adding the Apple half or a desktop half later adds a half and changes nothing published: not the crate's public API, not the wire, not the vectors, not the error codes.

What this plan does now so:

- **One contract for every half.** The wire of section 2.2, the platform half's error codes 1 to 7 and `plugins/https/wire-vectors.txt` are the contract every half implements and every half's tests read. The vectors' header says so.
- **Platform-neutral words in the crate.** A public doc line names "the platform half" for the role, and names each platform's twin where guideline 41 asks (`HttpsPlugin` on Android). No public name, variant or configuration field of the crate is Android's; what is Android's (the manifest meta-data form, DP14 to DP18, the network security config check of N10) lives in the Kotlin half and the Gradle plugin.
- **Builds everywhere.** The crate depends on `framebind-core` and `zeroize` only and builds for every target in `rust-toolchain.toml`; task N4 adds `CARGO_INCREMENTAL=0 cargo check -p framebind-plugin-https --target aarch64-apple-ios` and `--target aarch64-apple-ios-macabi` to its checks. Where no half is registered, `Https::send` answers `HttpsError::Unavailable`.
- **Room for the other direction.** A desktop half in this crate decodes requests and encodes replies; the `wire` module is shaped so those functions are added beside the encoder and the decoder, and the vectors already hold both directions.

The later halves, not in 0.1.0, each built when its host carries plugins:

| Task | Half | Depends on | What |
| --- | --- | --- | --- |
| N15 | Apple (iPhone and Mac Catalyst; later macOS) | R-IOS-5, the Swift half of plugins | A Swift class over `URLSession` with an ephemeral configuration (no cookie store, no cache), no redirects (`willPerformHTTPRedirection` answers nil), the same checks, caps, codes and vectors; the allowed hosts from its initializer or an `Info.plist` key; App Transport Security left on. Rule 17 against the SwiftUI twin. Its own plan, from this section |
| N16 | Windows and Linux | the desktop hosts' plugin support (`DesktopPlugin`, desktop spec §15) | A Rust half in this crate under `cfg(any(target_os = "windows", target_os = "linux"))`, registered with the desktop host on the same channel. The HTTP stack it uses (`ureq` on rustls, D-DESKTOP-03, or each system's own) is decided in the Windows and Linux host spec (the maintainer, 2026-12-11). Rule 17 against the desktop twins |

## Execution notes

**N0, the desk probes (2026-12-11).** Read from android.googlesource.com at `refs/heads/main` (okhttp `05b3c271`, conscrypt `0cb74b5a`, boringssl `ff82e866`, art `6484611f`, libcore `de876a01`), the cited parts checked against `android-16.0.0_r4`. okhttp ships in the ART APEX and Conscrypt is its own Mainline module, so a device can run a newer or older build of these files. File paths are those of `external/okhttp` (`okhttp/src/main/java/com/squareup/okhttp/...`, repackaged on the device as `com.android.okhttp`).

- **T2a.** `connectTimeout` bounds one TCP connect per address (`RealConnection.connectSocket` 137-143; the documented "multiple timeouts" warning of `URLConnection.setConnectTimeout`). DNS has no okhttp bound (`RouteSelector` 175, before any timeout). The TLS handshake is bounded only by `readTimeout` per read (`RealConnection` 139, 181-192; `ConscryptEngineSocket` 548-550 ignores a handshake timeout). `readTimeout` bounds each read, not the request (`StreamAllocation` 101-104). Writes have no bound (`HttpHandler` 84-86: write timeout 0, no setter). `disconnect()` during DNS only sets a flag, checked when DNS returns (`StreamAllocation.findConnection` 181); a cancel between `this.connection = newConnection` and the raw socket's creation closes nothing and the connect goes on.
- **T2b.** `"PATCH"` is accepted by implementation (`HttpURLConnectionImpl.METHODS` 83-84, 621-626), not in the documented list. A body-permitting method (POST, PUT, PATCH, DELETE, OPTIONS) gets `Content-Type: application/x-www-form-urlencoded` when the caller sets none (367-370). `doOutput = true` on a GET turns it into a POST (323-327).
- **T2c.** With `setFixedLengthStreamingMode` the body sink is a streaming sink, never re-sent after it exists (`StreamAllocation.recover` 345-350); a header write that fails on a reused pooled connection is re-sent before any body byte. A body-permitting method without the fixed length gets a `RetryableSink` and can be re-sent whole after a failure on a reused connection, even while reading the response (`HttpURLConnectionImpl` 363-365, `HttpEngine` 243-248).
- **T2d.** The stack adds `Accept-Encoding: gzip` unless the caller sets it, decompresses, and removes `Content-Encoding` and `Content-Length` (`HttpEngine` 452-481, 529-532; documented in `HttpURLConnection`, "Performance"), error bodies included.
- **T7.** Copies the plugin cannot reach or wipe: okio's process-wide `SegmentPool` (64 KiB of 8 KiB segments, recycled unzeroed); headers and the request line as `String`s; the zlib window (whether `inflateEnd` zeroes it: not read); the connection pool (5 idle connections for 5 minutes); `ConscryptEngineSocket` (the default socket) and its ~16 KiB plaintext buffers (`allocateDirect` is a non-moving Java-heap `byte[]` on Android), never cleared, kept with a pooled connection; BoringSSL's read buffer, decrypted in place and freed with plain `free` ("avoid zeroing on free", `ssl_buffer.cc`).
- **T8.** Android 16 runs CMC when `ro.dalvik.vm.enable_uffd_gc` (or its server flag) is set and the kernel supports it, else CC (`mark_compact.cc` `SysPropSaysUffdGc`); which one the test phone runs is not known. Both move an array under 12 KiB (`heap.h` `kMinLargeObjectThreshold = 12 * KB`, header included); the old copy lasts until the end of that cycle (CMC releases from-space, CC zeroes it). Larger arrays sit in the large-object space and never move.
- **T11.** Both `CookieHandler.getDefault()` and `ResponseCache.getDefault()` start null (libcore `CookieHandler.java` 60-78, `ResponseCache.java` 70-90; no framework code sets them). Both are read at `openConnection()` (`HttpHandler` 111-114; `OkUrlFactory.open` 57-64 through `copyWithDefaults`). `useCaches = false` removes an installed cache (`HttpURLConnectionImpl` 378-383); nothing per connection removes a global cookie handler, which receives every request's cookies and every response header (`HttpEngine` 534-545, 875-880).
- Not found: whether zlib zeroes its window; the `security.properties` line that puts Conscrypt first; where a large `allocateDirect` array lands; the phone's collector.

**M4, part 1 (2026-12-12, the phone).** The Memento app's debug build (built from the tree after M3, `API_HOST = api.mementosite.me`) on the test phone (Poco X8 Pro, over wireless debugging) showed "Server: 200": `GET /health` went through `PluginTransport`, the plugin and the platform's TLS to the API and back. Read from the accessibility tree (`uiautomator dump`; the build sets `FLAG_SECURE`), no input sent. The app was not installed before; it was uninstalled after and the phone returned to its home screen, both checked. Part 2 (T9, an intercepting proxy with a user CA) waits for the maintainer's choice of tool.

**N12 (2026-12-12, the phone).** [Results](../../benchmarks/results/android/2026-12-12-https-plugin.md): 10 runs, release builds of both apps from a clean checkout of `827569a9`, the server reached over wireless debugging. Latency reads level at both sizes (1 MiB 164.9 against 149.0 ms, 32 MiB 3,435.7 against 3,230.0 ms by medians, inside the spread). Peak memory reads level at 32 MiB (the gallery 30 MB lower) and behind at 1 MiB by 18.5 MB; three launches with no request show the gallery at the same peak on that screen (123.4 to 128.6 MB), so the 1 MiB reading is its launch-window memory, not the plugin's copies, and Q6's exception for the copies does not cover it. The maintainer, 2026-12-14: the 1 MiB reading is a recorded exception (the gallery's launch-window memory on this screen), Q6's exception for the copies and its chunked-reply item stay, and more than one call at a time comes before 0.1.0 (task N17). Section 5 expected the 32 MiB peak to read behind by one or two copies; the sampled peak does not show them (`dumpsys meminfo` samples a few hundred milliseconds apart). Departures: `compare.sh`'s `page:https` read both buttons' places before the first run, and the finished 1 MiB line wraps and moves "Run 32 MiB" down, so each tap now reads its button from a dump taken just before it (`compare-test.sh` covers it); the run moved to the phone's mDNS link after the link added by IP address dropped, and `compare.sh`, `measure.sh` and `build-android.sh` read a serial with a space as no device until each split `adb devices` at the tab (each with a test; `build-android.sh` on the maintainer's rule 4 word); an `adb reverse` rule of a dropped link stays listed but leads nowhere, so each rule was proved by a connection from the phone before a run.

**N13 (2026-12-14, the phone).** A throwaway probe app (never committed; platform classes only) with N7's connection settings, against a Bun server on the Mac: HTTPS on one port and a port that accepts and never sends. Each item, with what it confirms:

- **T1.** `disconnect()` from another thread during a blocked read returned in 2 ms, and the read threw 1 ms later; during a blocked fixed-length `POST` body (31,326,208 of 33,554,432 bytes written) it returned in 1 ms and the write threw at once. Agrees.
- **T2, its run-time parts.** A handshake: `disconnect()` 1 s into `connect()` against the port that never answers returned in 1 ms, and `connect()` threw 1 ms later, so a disconnect from another thread (`plugin-control` in the plugin) ends a Conscrypt handshake at once. `"PATCH"`: sent through the real stack, the server saw `PATCH` and answered 200 (T2b). Transparent gzip: the stack decompressed a gzip body (65,536 bytes) and reported no `Content-Encoding` and a `Content-Length` of -1 (T2d). T2c, the re-send of a body, was not probed; it stays the source reading.
- **The DNS stall** (on the maintainer's word, 2026-12-14). The phone's Private DNS (strict mode) host name was set to `dns-stall.invalid` for about 15 s, then the maintainer's own values were put back and checked (a real name resolved after). With the phone's normal DNS a random `example.com` name failed in 74 to 288 ms. With the resolver cut off, `InetAddress.getAllByName` blocked 4,225 ms and `connect()` with the plugin's settings (a 10 s `connectTimeout`) 4,228 ms, both ending in `UnknownHostException`; `disconnect()` 1 s into that `connect()` returned in 1 ms and did not end it (`connect()` threw 3,221 ms later). That agrees with T2a's reading that a disconnect during DNS only sets a flag. Whether `connectTimeout` bounds DNS the probe does not show, since the lookup ended at 4.2 s, under the 10 s timeout; T2a's source reading says it does not. The 4.2 s is the resolver's own failure time with a Private DNS host that cannot resolve; a resolver that drops packets was not measured and can take longer. With `concurrency = 1` a stalled lookup holds the next call for that time (DP19); the Rust deadline ends the caller's call on time without the Kotlin half (`the_deadline_ends_the_call_and_sends_cancel`, device-free), which was not run again on the phone.
- **`disconnect()` before `connect()`.** The request still reached the server and `connect()` did not throw: a disconnect before connect stops nothing, which is why the Kotlin half checks `isCancelled` just before `connect()` (`Connector.kt`).
- **A connect still running at shutdown.** Not probed on its own. What `onDetach` does, a `disconnect()` during `connect()`, ends a handshake in 1 ms (above) and does not end a DNS wait, so a connect waiting on DNS at shutdown runs until the resolver returns (4.2 s in the setup above).
- **T11.** `CookieHandler.getDefault()` and `ResponseCache.getDefault()` are both null in an app process. Agrees.

T1, T2 and T11 agree with N0's reading, so N7 stays closed.

**N17 (2026-12-14).** `HttpsPlugin` takes `concurrency` on both public forms (`@JvmOverloads`, so `HttpsPlugin()` and `HttpsPlugin(Set)` keep their JVM signatures), `DEFAULT_CONCURRENCY = 2` and `MAX_CONCURRENCY = 8` replace `CONCURRENCY = 1`, and a value outside 1 to 8 throws at construction; the Memento app passes 2 explicitly. `HttpsConnector`'s shared state was already per call (a `ConcurrentHashMap` of connections by call id, removed with the two-argument `remove`), so only its KDoc changed. `ConcurrencyTest` drives the real connector on a pool shaped like the bridge's, with latches: two calls with their own bodies and kept headers, a wipe, a cancel and a watchdog of one call leaving the other alone, and up to 8 replies of 33,562,677 bytes in flight, each checked byte for byte. The worst case of one call, as the docs now state on the maintainer's word (2026-12-14): its request payload, the copy of the request body and two reply arrays during the last growth or the trim, about 4 times the body cap (about 134 MB for a 32 MiB `POST` answered by 32 MiB of unknown length; a `GET` with a 32 MiB reply about 67 MB), times the concurrency. When `ReplyBuffer` cannot allocate, it zero-fills what it holds, the call is answered plugin error -1 and the `OutOfMemoryError` is rethrown (guideline 71). Departure: step 3's two-call stalled lookup is covered by the JVM test, not the phone (a second allowed host in the measure build would be a build change). Step 3 (2026-12-14, [results](../../benchmarks/results/android/2026-12-14-https-plugin.md)): `page:https` on release builds of `219ec01a` reads level on every judged measure; the gallery is faster at 32 MiB (1,785.0 against 1,890.3 ms by medians) and its 1 MiB peak memory, the launch-window reading, reads level inside this run's spread.

**The final lane review (2026-12-14).** Over the four lane commits: no Critical finding and no defect in the wire, the checks, cancel, deadline or the wipes across the two halves and the bridge. Fixed in one wave and re-reviewed: the process-wide TLS defaults and an installed `java.net.Authenticator` decide the plugin's trust (the platform copies them into each connection), recorded in the crate docs, the KDoc, `docs/security.md` and D-PLUGIN-20, with no code change (a per-connection socket factory: the maintainer, 2026-12-14, a phone probe after 0.1.0, then a decision); the published docs now state the platform's own headers, the system proxy, the DNS stall, one call's memory worst case and when a call is answered `Busy`; `.` and `..` path segments, and their percent-encoded forms, are refused on both halves with shared vectors (the platform's URL handling resolves them, so the path sent could differ from the path checked); `detach()` disconnects every connection even when one throws; `HttpsError::Connect`'s doc matches what maps to code 1 (a reset in `connect()` is code 4, as `connect()` can already have sent the headers); `MAX_KEPT_NAME_BYTES` is public. Parked until after 0.1.0: a test that sends several calls through the real `PluginBridge`.

**N11 (2026-12-12).** The measure host is not text in the lab property: `open=https` selects the Lab arm, and the gallery's Android app crate supplies `localhost:8443` (`MEASURE_HOST`, after N11's fix round a public constant of `crates/framebind-gallery` that `crates/framebind-gallery-android` imports and passes to `https_lab`), so no framework crate names a host; the Kotlin half allows it only in a build made with `--lab-https-ca` (`LAB_HTTPS_HOST`), and a normal build's `HttpsPlugin()` allows no host and refuses every call (code 6). The Plugins-page card sends on a button: the status in a lab build, the refusal line in a normal one.

**M1 (2026-12-11).** `PluginTransport::new` takes the app's `ApiConfig` as well: `PluginTransport::new(https: Https, config: &ApiConfig, token: CancelToken) -> (PluginTransport, TransportControl)`, as `UreqTransport::new(&ApiConfig)` does, because `Transport::send` receives only the path and query; the adapter keeps only the base URL. Tasks M3 and part G pass the configuration. The adapter also checks the path before joining it to the base (`InvalidInput("path")`), so a path such as `//host` behind a base with a prefix never reaches the plugin. A path the plugin itself refuses still maps to `InvalidInput("request")` (section 2.4). The adapter's `is_valid_path` restates `memento-core`'s private check (`api/http.rs`, behind its `ureq` feature) plus a non-ASCII rule; sharing one needs a public helper in `memento-core`, outside this plan's files, so the two copies stay until `memento-core` is next changed (recorded for part G).

**N14 (2026-12-12).** The decision entry is [D-PLUGIN-20](../decisions.md#d-plugin-20) (D-PLUGIN-19 already held the every-platform rule); D-PLUGIN-08's and D-REUSE-04's status lines point to it. N15 and N16 are roadmap rows R-IOS-13 and R-DESK-6, and R-OFF-5 reads "Partial" (the HTTPS client built, network images not). The chunked reply of Q6 is not a roadmap row: it belongs to the recorded exception for peak memory, which needs N12's numbers first. `flutter-parity.md`'s "HTTP client" row keeps its status and the map's counts; its text cells now name the plugin, and its recount is left for the maintainer. Section 5's "reading the host from the lab property" is as N11 records it: the host is the gallery's `MEASURE_HOST`.

**The Apple half and the desktop half (2026-12-26).** Section 9 describes both in the form of 2026-12-11 and after 0.1.0. They are built, part of 0.1.0, and crates of their own beside this one, so this crate keeps `#![forbid(unsafe_code)]`. The Apple half is `framebind-plugin-https-apple` (`plugins/https/apple`), Rust over `NSURLSession` for the iPhone, Mac Catalyst and the Mac, not a Swift class (`fa1ab5e52`, 2026-12-19). The desktop half is `framebind-plugin-https-desktop` (`plugins/https/desktop`), over WinHTTP on Windows and the system's libcurl, loaded at run time, on Linux, not `ureq` (`488140379`; [spec](../specs/2026-12-23-plugin-halves-apple-desktop.md) §4). What the two share is this crate's public module `platform`. A half is registered with `AppConfig::platform_half`. The channel, the wire and the codes 1 to 7 are as section 9 fixes them; since then every half refuses the request header `Expect`. Rule 17 is open for both halves.
