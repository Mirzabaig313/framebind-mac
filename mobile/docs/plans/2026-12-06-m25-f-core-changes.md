# Milestone 2.5, part F: the `memento-core` changes (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `memento-core` keeps a session through a lost refresh answer (one retry at once, inside the server's 30 s grace), has a `NetworkError::Cancelled` for a request the app stopped, which it never retries and never falls back from, and takes its time from a clock the app supplies, so token expiry and the 5-minute second-factor window count the time the phone slept. The framework gains one function for that clock, `framebind_android::boot_time()`. No encrypted format, key derivation or wire format changes.

**Architecture:** Inside `memento-core`'s API client (`src/api/`). The refresh code moves to a child module `api/client/refresh.rs`, where `send_refresh` gains the retry. `NetworkError` gains `Cancelled` (the enum is `#[non_exhaustive]`, so the addition is not breaking). The private `Clock` (returns `Instant`) becomes a public trait that returns a `Duration` since an arbitrary origin, and `ApiClient::with_clock` becomes public; the app passes a clock over `framebind_android::boot_time()`, which reads `CLOCK_BOOTTIME` through `ndk-sys` (part G builds that clock, `BootClock`, in `memento-app-android`).

**Tech stack:** Rust 1.100.0 (`mobile/rust-toolchain.toml`, `framebind/rust-toolchain.toml`). No new dependency: `ndk-sys` 0.6.0 is already an Android-only dependency of `framebind-android`.

**Spec:** [`../../../framebind/docs/specs/2026-11-17-milestone-2-5-first-real-slice.md`](../../../framebind/docs/specs/2026-11-17-milestone-2-5-first-real-slice.md) §9 (part F), §7.2 (the error mapping that `Cancelled` serves), §16.2 (harness S and its rows), §18 decisions 9, 10 and 11. Section numbers below are the spec's. The protocol: [`../specs/2026-11-09-rust-core-api-protocol.md`](../specs/2026-11-09-rust-core-api-protocol.md) §1.4. Where the spec and the code disagree, this plan follows the code and says so.

**Where the work stands (keep this line current):** 2026-12-11: tasks 1 to 6 done, not committed (ledger `.superpowers/sdd/2026-12-06-m25-f-core-changes/progress.md`): tasks 1 to 5 built and reviewed, the app workspace checks pass, `scripts/e2e-local.sh` passes (22 tests), and the documents of task 6 are updated. The final review of the whole part is done (2026-12-11, "Ready to commit"), and task 7 (probe T3) passed on 2026-12-12 on indirect evidence (see Execution notes): part F is complete; tasks 1 to 6 and the final review's fixes are committed (43d38299, 03b60ea7); task 7's records are not. 2026-12-06: written; nothing built. Decision 9 is answered (a) (2026-11-21). On 2026-12-06 the maintainer answered F1, F2 and F3, every recommendation accepted: decision 10 (a), decision 11's `Cancelled` half (a), and the moves of task 1 first (a). No question blocks a task now. Decision 11's `Debug` half is built (open-items sweep O-160, 2026-11-19; `signed_in_user_debug_hides_the_email`, now in `src/api/auth/tests.rs`).

---

## What changed since the spec was written

Checked on 2026-12-06 against the files.

- **Decision 9 is answered (a)** (`.superpowers/sdd/milestone-2-5-decisions.md`, 2026-11-21): retry once, at once, within 20 s of the first send. The backend's grace is `REFRESH_REUSE_GRACE_MS = 30 * 1000` (`backend/src/modules/identity/auth/AuthenticationManager.ts`).
- **Decision 8 is answered (c)** ([D-SCOPE-22](../../../framebind/docs/decisions.md#d-scope-22)): there is no lock timeout in 2.5. The spec's main reason for decision 10 ("the lock needs the clock") is gone. What the clock still serves: the access token's expiry (`Access::expires_at`) and the second-factor window (`SECOND_FACTOR_TTL`, 5 minutes). The window is checked only inside `login_second_factor` (`src/api/auth.rs`); nothing drops `PendingLogin` by time, so it, and the login hash (`AuthHash`) in it, lives as long as its holder keeps it. With `Instant`, both stop while the phone is in deep sleep: after a long sleep the client sends an old token once (a 401, a refresh, a retry), and it sends a code past 5 minutes of real time, which the server accepts, since it does not check the window (protocol §1.3). With a boot-time clock the client refuses that code and the app's worker drops `PendingLogin` and asks for a new sign-in, as the extension does.
- **`Instant` on Android follows `CLOCK_MONOTONIC` on the pinned toolchain** (spec §9.2 "to verify"): `library/std/src/sys/time/unix.rs` in the 1.100.0 toolchain sets `Instant::CLOCK_ID` to `libc::CLOCK_MONOTONIC` for every non-Apple Unix target. `CLOCK_MONOTONIC` stops in suspend on Linux; probe T3 confirms it on the phone (task 7).
- **`ndk-sys` is an Android-only dependency of `framebind-android`** (`[target.'cfg(target_os = "android")'.dependencies]`), so `boot_time()` exists only on Android and the spec's host test ("agrees with `CLOCK_BOOTTIME` read directly", §9.5) cannot run on the Mac. Task 5 tests the conversion and the never-back rule on the host and leaves the call itself to the NDK clippy line and probe T3. `ndk-sys` 0.6.0 has `CLOCK_BOOTTIME` (7) and `clock_gettime` (`src/ffi_aarch64.rs`, checked).
- **`PluginError::Busy`** ([D-PLUGIN-14](../../../framebind/docs/decisions.md#d-plugin-14)) is newer than the spec. Part D maps it to `Network(Connect)` (the call never left the phone), so the refresh retry of task 3 treats it as a connect failure.
- **The `Debug` half of decision 11 is built** (O-160): `SignedInUser`'s `Debug` prints the lengths of the id and the email. `LoginOutcome` derives `Debug` over it. Task 2 adds one pin for `LoginOutcome`.
- **File sizes.** In `mobile/` the root `CLAUDE.md` limits bind new and changed code: 500 lines a source file, 1,000 a test file, 60 lines a function. `memento-core` keeps its tests in inline `mod tests` blocks. The files part F changes are over 500: `src/api/client.rs` 1,271 lines (tests from line 540), `src/api/auth.rs` 801 (tests from line 235), `src/api/error.rs` 989 (tests from line 554; source 553). Task 1 makes room by pure moves before anything changes.

---

## Global Constraints

- Paths start at the repository root (`mobile/…`, `framebind/…`). `src/` alone means `mobile/crates/memento-core/src/`.
- **Never commit, stage or stash** (`mobile/AGENTS.md` rule 1). The controller snapshots the tree before each task (`git status --short`, copies of the files the task lists); the review reads the change between that snapshot and the tree after it. An implementer lists the files it changed.
- **Ask first** (`mobile/AGENTS.md` rule 4): every task here changes `memento-core`, which is auth and key-handling code. A task starts only once its question in "Needs the maintainer's word" is answered; F1 to F3 were answered on 2026-12-06.
- **Tests first** (`mobile/AGENTS.md` rule 5): write the test, run it, see it fail for the expected reason (a missing item is a compile error: name it), then implement. A pin (a test that holds on today's code) runs green before any change. Never weaken, ignore or delete a test to make it pass.
- **Tests are deterministic.** Harness S only: `ScriptedTransport`, `Step::during`, `MemorySink`, `TestClock` (`src/api/mock.rs`). No sleep, no wall clock, no network.
- **No logging** of tokens, hashes, emails or bodies (`mobile/AGENTS.md` rule 6, root `CLAUDE.md` §7). New error variants carry fixed text.
- **No new dependency**, no Cargo feature, no build-file edit.
- **Sizes** (root `CLAUDE.md` §5): a new or changed source file at most 500 lines, a test file 1,000, a function 60. Task 1's moves are what make the changed files fit.
- **App workspace checks** after every task that touches `mobile/`, from `mobile/`:
  ```sh
  df -h /System/Volumes/Data   # stop under 3 GB free
  export CARGO_INCREMENTAL=0
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo clippy -p memento-core --all-targets --features loopback-http -- -D warnings
  cargo clippy -p memento-core --all-targets --features loopback-http,http-ureq -- -D warnings
  cargo test --workspace
  ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" \
    cargo ndk -t arm64-v8a clippy -p memento-app-android --all-targets -- -D warnings
  cargo deny check
  bash -n scripts/*.sh
  ```
- **Framework checks** after task 5 (the one framework task), from `framebind/`, as `framebind/AGENTS.md` "Commands" and "Verify a change" list them: `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; the NDK clippy line for `framebind-android`; the function-limit clippy lines; `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`; `cargo deny check`; `scripts/check-size.sh`. Every cargo line with `CARGO_INCREMENTAL=0`.
- `cat` is aliased to `bat`: write files with the editor tools. Delete scratch files.

## Model tiers

Each task names one: **mechanical** (the plan says exactly what to move or write), **prose or several files** (clear behaviour over several files), **needs design judgment** (settles what the spec leaves open, within the decisions written in the task). Sizes: small (under about 150 changed lines), medium (150 to 400, tests included), large (over 400, pure moves counted). Every task here touches auth code, so none runs on the cheapest model, mechanical ones included (the maintainer's agent rules). Task 7 is the controller's.

## Review Focus

1. **One retry, never more, never for the wrong failure.** Only `Network(Connect | Io | Timeout)` from the first send, and only while less than `REFRESH_RETRY_WINDOW` has passed on the client's clock. Never `Cancelled`, `Tls`, `TooLarge`, a status answer, or a second failure. The retry sends the same refresh token. Single flight holds: callers that waited get the retried result, and nobody sends a third request.
2. **`Cancelled` ends things.** It is never retried, `fresh_access` never falls back to the old access token on it, and a cancelled refresh keeps the refresh token (the session is not ended by a cancel; the app ends it itself).
3. **The clock is the app's.** Every read of time in the client goes through `ApiClient::clock`; no `Instant::now()` is left in `src/api/` outside `SystemClock`. A clock that jumps forward (sleep) expires tokens and the second-factor window; one that does not move keeps them.
4. **No key, token or email in any new `Debug` or `Display`.**
5. **`boot_time()` never goes back** and has one `unsafe` block with a `// SAFETY:` comment that states the duty it keeps.

---

## Decided in this plan

1. **Where the retry lives.** In `send_refresh`, the one place that sends `POST /api/auth/refresh`, so the proactive refresh (`fresh_access`) and the refresh after a 401 (`send_authorized`) both get it, and single flight is unchanged (the retry happens under the refresh lock).
2. **What "since the first send" means.** The client reads its clock once before the first send and once after it fails; the retry runs when the difference is under `REFRESH_RETRY_WINDOW` (20 s, decision 9). A first send that ran into the 30 s whole-request deadline is outside the window, as spec §9.1 says. A connect watchdog's 10 s timeout (part D) is inside it, and a connect failure never reached the server, so its retry is an ordinary refresh.
3. **`Network(Connect)` includes part D's `Busy`.** Part D maps `PluginError::Busy` to `Network(Connect)`; the retry set needs no fourth variant.
4. **The clock's shape** (decision 10 (a), answered 2026-12-06): `pub trait Clock: Send + Sync { fn now(&self) -> Duration; }`, time since an arbitrary origin that never goes back. `Instant` cannot be built from a boot-time reading, so the trait returns a `Duration`. The client compares with `saturating_sub`, so a clock that did go back cannot extend a token or a window.
5. **`boot_time()` on a failed call.** `clock_gettime` on `CLOCK_BOOTTIME` does not fail on Android 11 and later (the clock exists since Linux 2.6.39), but the code does not assume it: on a nonzero return or a reading out of range, `boot_time()` returns the last value it returned (kept in one `AtomicU64` of nanoseconds), so it never goes back and never panics.
6. **`SystemClock` stays** the default of `ApiClient::new` (desktop, CLI, tests): `Instant` since a fixed origin, as a `Duration`.

---

## File Structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `src/api/client/mod.rs` (was `client.rs`) | Loses its test module and its refresh code (pure moves); `fresh_access` does not fall back on `Cancelled`; `with_clock` and `resume_with_clock` public | 1, 2, 4 |
| `src/api/client/refresh.rs` (new) | `refresh` and `send_refresh` (moved), then the retry | 1, 3 |
| `src/api/client/tests/mod.rs` (new), `client/tests/retry.rs` (new), `client/tests/clock.rs` (new) | `client.rs`'s tests (moved), then the `Cancelled` tests; the retry tests of task 3 in `retry.rs`; the client clock tests of task 4 in `clock.rs` | 1, 2, 3, 4 |
| `src/api/auth/mod.rs` (was `auth.rs`), `src/api/auth/tests.rs` (new) | Tests moved out; `PendingLogin.created` on the new clock | 1, 4 |
| `src/api/error/mod.rs` (was `error.rs`), `src/api/error/body.rs` (new), `src/api/error/tests.rs` (new) | The error-body reader (lines 252 to 473 today) and the tests moved out; `NetworkError::Cancelled` and its text | 1, 2 |
| `src/api/session.rs` | `Clock` public, `Duration`-based; `Access::expires_at` | 4 |
| `src/api/mock.rs` | `TestClock` returns a `Duration` | 4 |
| `src/api/mod.rs` | Re-exports `Clock` | 4 |
| `framebind/crates/framebind-android/src/boot_time/mod.rs` (new), `boot_time/tests.rs` (new), `src/lib.rs` | `boot_time()` | 5 |
| `framebind/docs/reference/framebind-android.md` | `boot_time()` | 5 |
| Documents of task 6 | Docs | 6 |

Checked and unchanged: `src/api/http.rs` (`UreqTransport` never produces `Cancelled`; its timeouts are its own), `src/crypto/**`, `src/items/**`, `tests/**` (the e2e tests use `ApiClient::new`, whose behaviour is unchanged).

---

### Task 1: Make room: pure moves (tier: mechanical; size: large, moves only) (F3 answered 2026-12-06: the moves come first)

**Files:** `src/api/client.rs`, `client/refresh.rs` (new), `client/tests.rs` (new); `src/api/auth.rs`, `auth/tests.rs` (new); `src/api/error.rs`, `error/body.rs` (new), `error/tests.rs` (new).

- [ ] **Step 1:** Count the tests before: `cargo test -p memento-core --lib -- --list | wc -l`.
- [ ] **Step 2: `client.rs`.** Move the body of `#[cfg(test)] mod tests { … }` (from line 539) to `client/tests.rs`, leaving `#[cfg(test)] mod tests;`. Move `ApiClient::refresh` and `ApiClient::send_refresh` (lines 338 to 408, with their doc comments) into `client/refresh.rs` as `impl ApiClient { … }`, declared by `mod refresh;`. A child module sees `client.rs`'s private `State`, `Seen`, `lock` and the fields; no visibility changes. `client.rs` ends near 470 lines.
- [ ] **Step 3: `auth.rs`.** Move its test module (from line 235) to `auth/tests.rs`.
- [ ] **Step 4: `error.rs`.** Move its test module (from line 554) to `error/tests.rs`, and the error-body reader (the `Deserialize` helpers from line 252 to line 473: the body struct, `skip_seq`, `skip_map`, `LenientStr`, `DetailPaths`, `DetailPath`, `kept_path`, `is_thing_not_found`, `kept_code`, `kept_id`) to `error/body.rs`, with `pub(super)` only where `ApiError::from_response` needs a name. `error.rs` ends near 330 lines.
- [ ] **Step 5:** The test count equals step 1's; every test passes unedited. `wc -l` on each changed file: sources at most 500, tests at most 1,000.
- [ ] **Step 6:** Run the app workspace checks. List the changed files.

**Done when:** the diff is moves, `mod` lines, `use` lines and the narrowest visibility the moves need; no behaviour change.

---

### Task 2: `NetworkError::Cancelled` (tier: prose or several files; size: small) (F2 answered 2026-12-06: `Cancelled`) (after task 1)

**Files:** `src/api/error.rs`, `error/tests.rs`, `src/api/client.rs` (`fresh_access`), `client/tests.rs`, `auth/tests.rs`.

**Behaviour (spec §9.4):** `NetworkError::Cancelled`, doc "The app stopped the request (it ended the session); it may have reached the server. Never retried." `ApiError`'s `Display` gives "the request was cancelled". `fresh_access`'s fallback arm (`Err(err @ (ApiError::Network(_) | ApiError::ServiceBusy { .. } | ApiError::Decode))`) excludes `Network(Cancelled)`, so a cancelled proactive refresh returns `Cancelled` and sends nothing more. `send_authorized` already returns a transport error without a retry; a pin keeps it so.

- [ ] **Step 1: Pins first, green on today's code:** `login_outcome_debug_hides_the_email` (`auth/tests.rs`: `format!("{:?}", LoginOutcome::SignedIn(user))` has no `@` and no part of the email); `a_network_error_on_an_authorized_request_is_not_retried` (one send, the error returned).
- [ ] **Step 2: Tests first** (`client/tests.rs`, `error/tests.rs`): `a_cancelled_proactive_refresh_does_not_fall_back_to_the_old_token` (access token 30 s from expiry, the refresh answers `Cancelled`: the call returns `Network(Cancelled)` and no request carries the old token); `a_cancelled_refresh_keeps_the_refresh_token` (the session holds, the sink is not cleared, the next call refreshes with the same token); `a_cancelled_request_is_returned_not_retried`; `cancelled_has_fixed_text` (`Display` is the fixed sentence). Run: a compile error naming `NetworkError::Cancelled`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4:** Run the app workspace checks. List the changed files.

**Done when:** the four tests and both pins pass; every other test passes unedited.

---

### Task 3: Retry a lost refresh answer (decision 9 (a)) (tier: needs design judgment; size: medium) (after task 2)

**Files:** `src/api/client/refresh.rs`, `client/tests.rs`.

**Behaviour:** `const REFRESH_RETRY_WINDOW: Duration = Duration::from_secs(20)` (private, its doc names the backend's 30 s `REFRESH_REUSE_GRACE_MS` and why 20 leaves room for the retry's own trip). In `send_refresh`: read the clock, send; on `Err(ApiError::Network(NetworkError::Connect | NetworkError::Io | NetworkError::Timeout))`, read the clock again; if less than the window passed, send once more with the same token and return that result, whatever it is; otherwise return the first error. A status answer (503, 401, anything) is never retried; a 401 `Invalid refresh token` still ends the session; a 503 still keeps the token (`refresh_503_keeps_token` pins it). Decided in this plan, items 1 to 3.

- [ ] **Step 1: Tests first** (each scripts the transport with `Step`s; `Step::during` advances the `TestClock` inside a send):
  - `a_lost_refresh_answer_is_retried_once_and_the_session_survives` (`Io`, then 200: the call succeeds; two refresh requests with the same `refreshToken`; the sink holds the new token);
  - `a_connect_failure_is_retried_once`; `a_timeout_inside_the_window_is_retried` (the first send advances the clock 10 s);
  - `a_failure_after_the_window_is_not_retried` (the first send advances 21 s, then `Io`: one request, the error returned, the token kept);
  - `a_second_failure_is_not_retried_again` (`Io`, `Io`: two requests, the error returned);
  - `a_cancelled_refresh_is_not_retried` (one request);
  - `tls_and_too_large_are_not_retried`;
  - `a_rejected_token_on_the_retry_ends_the_session` (`Io`, then 401 `Invalid refresh token`: `SessionEnded`, the sink cleared);
  - `callers_that_waited_share_the_retried_answer` (two threads hit an expired token; one refresh plus its one retry are sent; both calls succeed with the new token; the existing single-flight pattern of `client/tests.rs`);
  - `the_proactive_refresh_retries_too` (the token 30 s from expiry, `Io`, then 200).
  Run: they fail (one request where two are expected).
- [ ] **Step 2: Implement.** `send_refresh` stays under 60 lines: the retry decision is its own function (for example `worth_a_retry(&err, elapsed)`).
- [ ] **Step 3:** Run the app workspace checks. List the changed files.

**Done when:** the ten tests pass, and every earlier refresh test passes unedited.

---

### Task 4: A public clock (decision 10 (a)) (tier: needs design judgment; size: medium) (F1 answered 2026-12-06: the public clock) (after task 3: both edit `client/tests.rs`)

**Files:** `src/api/session.rs`, `mod.rs`, `client.rs`, `client/tests.rs`, `auth.rs`, `auth/tests.rs`, `mock.rs`.

**Behaviour:** `pub trait Clock: Send + Sync { fn now(&self) -> Duration; }` with a doc that states the contract (time since an arbitrary origin; never goes back; on Android, pass a clock that counts deep sleep, `CLOCK_BOOTTIME`) and is re-exported from `api`. `SystemClock` (private) keeps an `Instant` origin and returns the time since it. `pub fn ApiClient::with_clock(config, transport, sink, clock: Arc<dyn Clock>) -> Self` with a doc line. `Access::expires_at: Option<Duration>`; `PendingLogin.created: Duration`; every comparison is `saturating_sub`. `TestClock::now` returns a `Duration`. `resume_with_clock` stays test-only. A doctest shows a clock passed in.

- [ ] **Step 1: Tests first:** `time_asleep_expires_the_access_token` (signed in with `expiresIn` 900; the clock advances 15 minutes with no request: the next call refreshes first, and no request goes out with the expired token); `time_asleep_ends_the_second_factor_window` (password step, the clock advances 5 minutes: `InvalidInput("second factor expired")`, nothing sent); `a_clock_that_goes_back_extends_nothing` (a test clock set back: the token is not treated as valid longer, the window not reopened); a doctest that an outside crate implements `Clock` and passes it to `with_clock`. Run: compile errors naming `Clock` (private) and `with_clock` (private).
- [ ] **Step 2: Implement.** `grep -n "Instant" src/api` shows `SystemClock` only.
- [ ] **Step 3:** Run the app workspace checks. List the changed files.

**Done when:** the three tests and the doctest pass; every test that used `TestClock` passes with only its type changed.

---

### Task 5: `framebind_android::boot_time()` (framework; tier: prose or several files; size: small) (F1 answered 2026-12-06) (parallel with tasks 1 to 4: other workspace)

**Files:** `framebind/crates/framebind-android/src/boot_time.rs` (new), `src/boot_time/tests.rs` (new), `src/lib.rs` (one `mod` line and one `pub use`), `framebind/docs/reference/framebind-android.md`.

**Behaviour:** `pub fn boot_time() -> Duration`, `#[cfg(target_os = "android")]`: `ndk_sys::clock_gettime(CLOCK_BOOTTIME, &mut ts)` in one `unsafe` block whose `// SAFETY:` comment names the duty (a valid, writable `timespec` the call fills; no other memory is touched). The reading goes through a pure function `fn to_duration(sec: i64, nsec: i64) -> Option<Duration>` (refuses a negative second, a nanosecond count outside 0..1,000,000,000) and a never-back keeper (one `AtomicU64` of nanoseconds updated with `fetch_max`; decided in this plan, item 5). Both are compiled on every target, so their tests run on the host; only the call is Android-only. Off Android nothing but the tests calls them, so each carries `#[cfg_attr(not(any(target_os = "android", test)), expect(dead_code, reason = "only boot_time calls it, and boot_time is Android-only"))]` (guideline 57; `test` is in the gate because the tests use them, and an unmet `expect` fails `-D warnings`), and clippy passes on the host, with `--all-targets`, and with the NDK line. Doc: the clock counts deep sleep, unlike `std::time::Instant` on Android, which follows `CLOCK_MONOTONIC` (Rust 1.100.0, `library/std/src/sys/time/unix.rs`); its native twin is `SystemClock.elapsedRealtimeNanos()`. No framework crate's API list covers `framebind-android` (an R-PKG-6 item), so the reference page records it.

- [ ] **Step 1: Tests first** (`boot_time/tests.rs`): `a_negative_second_is_refused`, `a_nanosecond_count_out_of_range_is_refused`, `a_reading_converts_exactly`, `the_keeper_never_goes_back` (a later, smaller reading returns the larger one), `a_refused_reading_returns_the_last_value`. Run: a compile error naming `to_duration` and the keeper.
- [ ] **Step 2: Implement.**
- [ ] **Step 3:** Run the framework checks (the NDK clippy line compiles the Android call). List the changed files.

**Done when:** the five tests pass on the host; the NDK clippy line passes; the reference page names the function, its clock and its limit (no host reading of `CLOCK_BOOTTIME`).

---

### Task 6: The local backend, and documentation (tier: prose or several files; size: medium) (after tasks 2 to 5)

**Files:** none of code. The documents below; each re-read before editing (other sessions edit some).

- [ ] **Step 1:** `mobile/scripts/e2e-local.sh` passes (spec §9.5): the e2e tests use `ApiClient::new` and `UreqTransport`, and nothing in them changes.
- [ ] **Step 2:** `src/api/session.rs`, `client.rs`, `error.rs` module docs say what the code does (guideline 62 of `framebind/AGENTS.md`, root `CLAUDE.md` §5).
- [ ] **Step 3:** [`../specs/2026-11-09-rust-core-api-protocol.md`](../specs/2026-11-09-rust-core-api-protocol.md) §1.4: the client's one retry inside the grace (a dated note, as the folder's records are dated).
- [ ] **Step 4:** The 2.5 spec: an "As built" note at the end of §9, and §18 decisions 10 and 11 marked with their answers. `framebind/docs/decisions.md`: one entry recording decisions 9 to 11 as built (the next free id in "Scope"), with this plan's decided items 1 to 6. `framebind/docs/status.md`: part F's line.
- [ ] **Step 5:** This plan's "Where the work stands" and "Execution notes". List the changed files.

**Done when:** every changed sentence is checked against the code.

---

### Task 7: Probe T3 on the phone (controller, device; size: small) **F1 is (a), so it runs; only when the maintainer says the phone is free**

A throwaway build of the app shell (never committed) shows `boot_time()` and `SystemClock.elapsedRealtimeNanos()` side by side, and a `CLOCK_MONOTONIC` reading.

- [ ] **Step 1:** Focus check (`adb shell dumpsys window | grep mCurrentFocus`) before any input. Read the three values; screen off; `adb shell dumpsys deviceidle force-idle`; wait 5 minutes; `adb shell dumpsys deviceidle unforce`; screen on; read again.
- [ ] **Step 2:** Pass when `boot_time()` and `elapsedRealtimeNanos` advance by the same amount (within 50 ms), and `CLOCK_MONOTONIC` advances by less. That is also `boot_time()`'s native comparison (rule 17): the two read the same kernel clock.
- [ ] **Step 3:** Restore every phone setting the probe changed and check each (the maintainer's phone rule); uninstall the throwaway build. Record the result in "Execution notes" and `framebind/docs/status.md`.

**Done when:** T3 is recorded. A failure stops part G's use of the clock until the design changes.

---

## Rule 17: the native comparison

`memento-core` is app work (spec §15.2), so tasks 1 to 4 have no twin. `boot_time()` is a framework function with a native counterpart, `SystemClock.elapsedRealtimeNanos()`, which reads the same clock; task 7 compares the two readings on the phone. It has no user-facing behaviour to measure further.

## Needs the maintainer's word

Answered 2026-12-06: every recommendation of F1 to F3 is accepted. Each row starts with its answer.

| # | Question | Recommendation | Was blocking |
| --- | --- | --- | --- |
| F1 | **Answered 2026-12-06: (a).** **Decision 10, the clock** (spec §9.2; a `memento-core` API change and a framework function). (a) `Clock` public and `Duration`-based, `ApiClient::with_clock` public, `framebind_android::boot_time()` over `CLOCK_BOOTTIME`, the clock passed from `memento-app-android`. (b) The same, with the clock as an `Env` value every host sets. (c) No change: after deep sleep, one wasted request (a 401, a refresh, a retry), and the 5-minute second-factor window runs long by the time slept, so a code is accepted after a long sleep and the worker keeps the login hash for it. | (a). With decision 8 (c) the lock no longer needs the clock; what is left is that the 5-minute window holds in real time, so the app can drop the login hash when it ends, for one small framework function, no dependency and no macro change | Tasks 4, 5, 7; part G's `BootClock` |
| F2 | **Answered 2026-12-06: (a), `NetworkError::Cancelled`, never retried, no fallback to the old token.** **Decision 11, its `Cancelled` half** (spec §9.4). (a) `NetworkError::Cancelled`, never retried, no fallback to the old token. (b) Map a cancel to `Network(Io)`. | (a): with (b), task 3 retries a refresh the app cancelled and `fresh_access` falls back to the old token after a sign-out | Tasks 2, 3 |
| F3 | **Answered 2026-12-06: (a), the moves first.** **The moves of task 1 in `memento-core`** (`mobile/AGENTS.md` rule 4): the inline tests of `client.rs`, `auth.rs` and `error.rs` to files of their own, `refresh` and `send_refresh` to `client/refresh.rs`, the error-body reader to `error/body.rs`, all pure moves. (a) Make the moves first. (b) No moves: change the three files as they are, over the root `CLAUDE.md` limit, with the exception recorded | (a): the root `CLAUDE.md` limits bind changed files, the three are over 500 lines, and the moves change no behaviour | Task 1, and so every later task |

## Order and dependencies

```
F3 ─► Task 1 ─► Task 2 (F2) ─► Task 3 ─► Task 4 (F1) ─┐
F1 ─► Task 5 (framework) ──────────────────────────────┼─► Task 6 (docs)
                                                       └─► Task 7 (phone, controller)
```

- Tasks 1 to 4 are serial: they share `client.rs` and its tests.
- Task 5 runs beside them (another workspace, another file set).
- **Part F depends on no other part.** Part D needs `NetworkError::Cancelled` (task 2) for its mapping, and the retry set of task 3 reads part D's `Busy` row (`Network(Connect)`). Part G needs tasks 2 to 5 (and task 7's result before it relies on the clock).
- Work in progress elsewhere: other sessions edit `framebind/`; task 5 touches `framebind-android`'s `lib.rs` by one `mod` and one `pub use` line and re-reads the file first.

## Execution notes

- **2026-12-11, file layout (the controller's rulings R1 to R3, ledger `.superpowers/sdd/2026-12-06-m25-f-core-changes/progress.md`).** A module with children is a folder with `mod.rs`, as `memento-core`'s `api/mod.rs` already is and as `framebind/AGENTS.md` rule 84 requires (2026-12-07, later than this plan): `client/mod.rs`, `auth/mod.rs`, `error/mod.rs` in place of `client.rs`, `auth.rs`, `error.rs` beside their folders, and `framebind-android/src/boot_time/mod.rs` in place of `boot_time.rs`. The task texts below keep the old file names; read `client.rs` as `client/mod.rs`, and so on. Client's tests move to `client/tests/mod.rs`, and task 3's retry tests go in `client/tests/retry.rs`, since one file would pass the 1,000-line limit.
- **2026-12-11, task 5's start (ruling R4, revised the same day).** Task 5 started beside task 1, not after the phone measures of task 16d (the maintainer: start the framework task in parallel). `compare.sh` marks a row `-dirty` for any uncommitted change under `framebind/`, and other sessions' doc edits already made that day's rows dirty; no check of task 5 builds a release APK.
- **2026-12-11, the tests' files (rulings R2 and R7).** Task 3's eleven retry tests are in `client/tests/retry.rs` (the ten the plan lists, and `callers_that_waited_share_the_failed_retry`, added in review), and task 4's two client clock tests in `client/tests/clock.rs`; task 4's second-factor tests are in `auth/tests.rs`. The helpers of `client/tests/mod.rs` stay private, since a child module sees them; `retry.rs` and `clock.rs` define their own small step builders; the refresh answer with new tokens both use, `renewed`, is defined once in `client/tests/mod.rs` (the controller merged the two copies after task 6). `client/tests/mod.rs` is 882 lines.
- **2026-12-11, one older test changed on purpose (ruling R6; plan defect).** `failed_proactive_refresh_uses_unexpired_token` scripted a refresh `Timeout` that took no time, which task 3 puts inside the window and retries, so the script ran out. A `Timeout` is the 30 s whole-request deadline running out (decided item 2), so its `Timeout` step now advances the `TestClock` 30 s (`Step::during`), its only change; the token keeps 20 s, so all three cases still fall back to `a1`. Task 3's "every earlier refresh test passes unedited" did not foresee it.
- **2026-12-11, `ApiError`'s `Display` split (task 2).** `Display::fmt` was about 75 lines before task 2 and gained one; its 403 and 409 arms moved to `forbidden_text` and `conflict_text`, which return `&'static str`, so `fmt` is 47 lines. Every text is unchanged; the one new text is "the request was cancelled".
- **2026-12-11, `NeverBack` (task 4; a departure from decided item 4).** `saturating_sub` alone does not stop a clock that goes back from reopening the second-factor window or extending a token: an earlier reading makes the time passed smaller. Each client reads its clock through a private `NeverBack` in `session.rs` (one `AtomicU64` of nanoseconds, `fetch_max`), which returns the latest reading so far, so a clock that goes back reads as stopped. The `Clock` doc states the limit: a jump forward and back between two reads is not caught, and one client never sees another's readings. `SystemClock` has one origin per process (`OnceLock`).
- **2026-12-11, `ApiClient::resume_with_clock` is public (ruling R8; plan defect).** Task 4 said it stays test-only, but part G resumes a stored session with its boot clock, the same need as `with_clock`. The `Clock` doctest builds a client with `with_clock` and resumes one with `resume_with_clock`.
- **2026-12-11, the second factor's issuer (task 4's review).** Each `ApiClient` takes an id from a process-wide counter (`NEXT_CLIENT_ID`) in `with_clock`, which every constructor goes through, and a `PendingLogin` carries the id of the client that issued it. `login_second_factor` on any other client returns `InvalidInput("second factor expired")` and sends nothing (`a_pending_login_from_another_client_is_refused`; both clients share one clock, so only the issuer check refuses). Without it, a `PendingLogin` taken to another client is timed on that client's clock, and the login hash in it can be kept past the 5 minutes.
- **2026-12-11, `serde` and `serde_json` pins in `mobile/Cargo.toml` (the maintainer: "update serde_json", then "yes").** A build-file edit this plan's constraints exclude, made by the controller on the maintainer's word: `serde_json` `=1.0.154` to `=1.0.157` (RUSTSEC-2026-0649 and RUSTSEC-2026-0650; `memento-core` uses the `raw_value` feature the first is about) and `serde` `=1.0.229` to `=1.0.230` (1.0.229 was yanked). In `mobile/Cargo.lock` only `serde`, `serde_core`, `serde_derive` and `serde_json` moved. `cargo deny check` passes in `mobile/` with them. `desktop/src-tauri/Cargo.lock` moved `serde_json` 1.0.149 to 1.0.157 the same day (its `Cargo.toml` allows it); `cargo check` there passes.
- **2026-12-11, `mobile/Cargo.lock` refresh (ruling R5).** The first cargo run of task 1 added `dispatch2` 0.3.1, `objc2-core-foundation` 0.3.2 and `objc2-quartz-core` 0.3.2, the versions of `framebind/Cargo.lock`, and removed nothing: the app's lock had been stale since the framework's Metal work, and part G's Gradle build runs cargo with `--locked`. It is a lock refresh of its own, apart from part F's code.
- **2026-12-11, task 6.** `scripts/e2e-local.sh` passes (22 tests against the local backend; the e2e tests are unchanged). The module docs of `session.rs`, `client/mod.rs` and `error/mod.rs` state the code as built; `client/mod.rs` is 500 lines. The 2.5 spec's §9 has an "As built" note and §18 decisions 10 and 11 their built state; protocol §1.4 has a dated note on the retry.
- **2026-12-11, the final review and its fix round.** The final review of the whole part (ledger `.superpowers/sdd/2026-12-06-m25-f-core-changes/final-review.md`) found no Critical and no Important issue and ends "Ready to commit", with six Minors. The fix round closed them: the `Clock` doc, the spec's §9 and §18 and D-SCOPE-25 name the refresh retry's 20 s window as the clock's third use; `boot_time()`'s doc says a failed or out-of-range reading returns the last value; `architecture.md` §13 lists `boot_time/mod.rs`; this plan's stale lines are corrected; the `Clock` doc says `now` is called while the client holds its state lock and must not block or call the client (and `fresh_access` reads the clock before it takes the lock); the commit-scope note (stage part F's hunks of `framebind/AGENTS.md` and `CHANGELOG.md` only; the deletions of `auth.rs`, `client.rs` and `error.rs` go in the same commit as their new folders) is for the commit. D-SCOPE-25 is recorded and D-SCOPE-24's status updated. Left: probe T3 (task 7).
- **2026-12-12, task 7:** Probe T3 (task 7), 2026-12-11 23:00 to 23:31, Poco X8 Pro (Android 16) over Wi-Fi debugging, a throwaway shell binary (never committed; source and readings in `.superpowers/sdd/2026-12-06-m25-f-core-changes/t3/`) printing `framebind_android::boot_time()`, a raw `CLOCK_BOOTTIME` read and `CLOCK_MONOTONIC`, with `dumpsys alarm`'s `nowELAPSED` (`SystemClock.elapsedRealtime()`) read between two probe runs. Same clock: pass. In both readings `boot_time()` equals the raw `CLOCK_BOOTTIME` (231 ns and 0 ns apart) and `elapsedRealtime` lies inside the probe bracket; over the 31-minute window `boot_time()` advanced 1,866,930.1 ms and `elapsedRealtime` 1,866,934 ms (3.9 ms apart, under the 50 ms limit). Counts deep sleep: not observed live: `CLOCK_MONOTONIC` advanced by the same amount, so the phone did not suspend in the window (it was charging, 65% to 79%, after `deviceidle force-idle`). Recorded as passed on indirect evidence (the maintainer, 2026-12-12: "record it as passing on this indirect evidence"): on this phone `CLOCK_BOOTTIME` minus `CLOCK_MONOTONIC` is 644,057.8 s (7.45 days of suspend since boot), and `boot_time()` reads `CLOCK_BOOTTIME` exactly. A live suspend in a probe window is not observed. Settings restored (forced idle ended, `mForceIdle=false`); the probe file `/data/local/tmp/t3probe` stays on the phone until the next phone session deletes it.
