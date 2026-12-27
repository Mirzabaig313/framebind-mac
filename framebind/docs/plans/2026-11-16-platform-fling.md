# The platform's fling on Android (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** On Android a scroll view's fling takes its motion from the platform's own `OverScroller`, run by the Kotlin host and reported to the core every frame, so a list glides as that phone's own lists do. Without a host that runs flings, the in-tree spline runs exactly as today.

**Architecture:** `framebind-core` gains a host-set `FlingConfig` (`Env::fling`) and host-run flings (`host_fling`, `HostFling`, `App::report_fling`, two `PlatformRequest` variants). The scroll view in `framebind-widgets` follows a host-run fling when the config says so, and keeps its own edges. The Android host starts and stops `OverScroller`s on request and reports their positions in `doFrame`, before `nativeFrame`, in one JNI call.

**Tech stack:** Rust 1.99.0, Kotlin (AGP 9.5.1), JUnit 4.13.2 (already in `:host`). No new dependency.

**Spec:** [`../specs/2026-11-16-platform-fling.md`](../specs/2026-11-16-platform-fling.md). Read it with this plan; section numbers below are the spec's.

## Global Constraints

- All paths are relative to `framebind/`.
- **Never commit, stage or stash.** Each task ends by listing the changed files.
- **No `adb` in any implementer task.** Tasks marked **(controller, device)** are the controller's, run only after the maintainer says the phone is free; every input is preceded by the focus check (`adb shell dumpsys window | grep mCurrentFocus`).
- Tests first (AGENTS.md rule 6): write the test, run it, see it fail for the expected reason, then implement. A pinned value recorded from today's code (task 4) must pass on today's code first.
- No new Rust, Gradle or npm dependency; no Robolectric. Kotlin logic that needs testing lives in plain classes behind an interface.
- No logging on either side. No `unsafe` outside `crates/framebind-android/src/lib.rs`; each new `unsafe` block has a `// SAFETY:` comment like its neighbours'.
- Every new public item has a doc comment. A task that changes a public item regenerates and reviews `docs/public-api/*.txt` (the regeneration line in AGENTS.md "Commands").
- Do not edit `scripts/compare.sh` or `scripts/compare-test.sh` (another piece of work owns them; spec §10.3).
- Names follow AGENTS.md rule 10. Names the spec marks **(proposed)** are the ones to use; a better name found during the work is fine if the spec and this plan are updated in the same task.
- Framework checks after every code task, from `framebind/` (all must pass; report failures exactly as printed):
  ```sh
  CARGO_INCREMENTAL=0 cargo fmt --check
  CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings
  CARGO_INCREMENTAL=0 cargo test --workspace
  ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" CARGO_INCREMENTAL=0 \
    cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings
  RUSTDOCFLAGS='-D warnings' CARGO_INCREMENTAL=0 cargo doc --workspace --no-deps
  cargo deny check
  bash -n scripts/*.sh && scripts/measure-test.sh && scripts/check-size.sh
  (cd android && ./gradlew :host:testDebugUnitTest)
  scripts/build-android.sh debug
  ```
  A task that touches only `docs/` may skip them and must say so.
- Disk: check `df -h /System/Volumes/Data` before builds; stop under 3 GB free. Never delete `target/` or build outputs.
- This shell aliases `cat` to `bat`: write files with the editor tools or `command cat`.
- Clean up scratch files; `git status` shows only the task's intended changes (other work is in the tree: touch nothing else).

## Model tiers

Each task names one: **mechanical** (the plan says exactly what to write), **prose or several files** (clear behaviour, spread over files or written from prose), **needs design judgment** (the task decides structure the spec leaves open). Device tasks are the controller's. Sizes: small (under about 150 changed lines), medium (150 to 400), large (over 400, tests included); each task's diff stays readable in one review.

## Review Focus

1. **The fallback is untouched.** With the default `FlingConfig` every existing test passes unchanged and the pinned spline trajectory (task 4) holds. No existing test is edited to pass.
2. **Every stop path stops the host fling.** Touch, jump, reveal, page, resize out of range, edge, scope disposal, background, density change, the watchdog (spec §5).
3. **No frame at rest, no new heap operation per fling frame** (spec §8.1): the allocation tests of tasks 3 and 5.
4. **Units and signs.** dp in the core, px only in `framebind-android` and Kotlin; Kotlin always flings forwards from 0 along the request's axis (X for a horizontal scroll view, Y for a vertical one: the platform's curve differs by axis on the test phone, probe P3); the direction stays in Rust (spec §3.6).
5. **Input checks at the JNI boundary** (spec §3.6): every float of `nativeFlingSamples` checked; the count clamped; ids validated.

---

## File Structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `crates/framebind-core/src/fling.rs` (new), `src/fling/tests.rs` (new) | `FlingConfig`, `FlingCurve`, the host-fling table, `host_fling`, `HostFling`, `FlingSample`, `FlingState`, `FlingId`, `MAX_HOST_FLINGS`, the watchdog | 2, 3 |
| `crates/framebind-core/src/view.rs` | `Env::fling` | 2 |
| `crates/framebind-core/src/app.rs` | `App::set_fling_config`, `App::report_fling`, `App::drop_host_flings`, the watchdog's per-frame count, `set_foreground(false)` drops flings | 2, 3 |
| `crates/framebind-core/src/text_input.rs` | `PlatformRequest::FlingStart`, `FlingStop` and their `Debug` | 3 |
| `crates/framebind-core/src/lib.rs` | re-exports | 2, 3 |
| `docs/public-api/framebind-core.txt` | regenerated | 2, 3 |
| `crates/framebind-widgets/src/scroll.rs`, `src/scroll/tests.rs` | `Motion::Gliding`, `Glide`, `Scroll::follow`, limits from the config, the edge hand-over from reports, stop paths | 4 |
| `crates/framebind-android/src/ime.rs` | `REQUEST_FLING_START`, `REQUEST_FLING_STOP`, encoding | 3 |
| `crates/framebind-android/src/host.rs` | `Host::take_request` converts the speed, `Host::fling_config`, `Host::fling_samples`, density drop; tests | 3, 5 |
| `crates/framebind-android/src/lib.rs` | exports `nativeFlingConfig`, `nativeFlingSamples` | 5 |
| `android/host/src/main/java/dev/framebind/host/{FlingScroller,PlatformFlings}.kt` (new) | the scroller seam, the real scroller, the bookkeeping and the sub-ms correction | 6 |
| `android/host/src/main/java/dev/framebind/host/{HostActivity,NativeBridge}.kt` | wiring, request kinds, the two `external fun`s | 6 |
| `android/host/src/test/java/dev/framebind/host/PlatformFlingsTest.kt` (new) | JUnit tests | 6 |
| `docs/…` (list in task 8), `benchmarks/README.md` | documentation | 8 |

---

### Task 1: Phone probes **(controller, device; size: small)**

**Files:** none in the repository. A throwaway probe app outside the repository (as the scroller probe of 2026-11-16); outputs to a scratch folder, deleted at the end except what is copied into "Execution notes".

The probes of spec §10.2. Each answers a **to verify** the design relies on.

- [ ] **Step 1: P1.** In a `Choreographer.FrameCallback` that keeps posting itself for 200 frames, record `frameTimeNanos / 1_000_000` and `AnimationUtils.currentAnimationTimeMillis()`. Count mismatches. Expected: none, or only after a late frame.
- [ ] **Step 2: P2.** In `onTouchEvent(ACTION_UP)` record `event.eventTimeNanos`, `SystemClock.uptimeMillis()` and `AnimationUtils.currentAnimationTimeMillis()`, for 20 `adb shell input swipe` flings (focus check before each). Record the delay from the event to the handling, and whether the animation clock was pinned (inside a frame).
- [ ] **Step 3: P3 and P4.** One `OverScroller(context)`: `fling(0, 0, 0, 13780, 0, 0, 0, Int.MAX_VALUE)`; read `computeScrollOffset()` and `currY` at once (P4: true, 0 or a few px); fling again and read it in a `FrameCallback` every frame to the end (P4: the last true call has `currY == finalY`, the next is false; record the frame times); after 300 ms `forceFinished(true)` and read `currY` (P3: unchanged); fling it again at 13,780 and compare `finalY` and a 100 ms trace with a new scroller's (same); `getCurrVelocity()` never negative; one X fling against a Y fling (same trace).
- [ ] **Step 4: P5.** The twin's `ListView` (built from `benchmarks/android`, without scrollbars): one fling at each of 212, 424 and 636 dp in 100 ms; the last frame after the release from `dumpsys SurfaceFlinger --latency` polls, as the first readings did. Expected near the scroller's real ends (2.23 to 2.34 s and 2.54 to 2.64 s for the first two, inference from the probe and the AOSP source, spec §1).
- [ ] **Step 5: Decide.** If a probe disagrees with the spec (for example the pinned ms is not the frame's, or `forceFinished` moves the scroller), stop and change the spec before task 2. Record every reading in "Execution notes". Delete the probe app's build and outputs.

**Done when:** P1 to P5 are recorded and the spec agrees with them.

---

### Task 2: `FlingConfig` and `Env::fling` (tier: prose or several files; size: small)

**Files:** `crates/framebind-core/src/fling.rs` (new), `crates/framebind-core/src/fling/tests.rs` (new), `crates/framebind-core/src/view.rs`, `crates/framebind-core/src/app.rs`, `crates/framebind-core/src/lib.rs`, `docs/public-api/framebind-core.txt`.

**Behaviour (spec §3.2):** `FlingConfig { curve, min_speed, max_speed }` with `Default` = `Spline`, 20, 8,000. `FlingCurve::{Spline, Host}`, `#[non_exhaustive]`, `Clone, Copy, Debug, PartialEq`. `Env::fling: Signal<FlingConfig>` made with the default where `Env` is built in `app.rs`. `App::set_fling_config(c)` writes only a change, then flushes, as `App::set_power_saving`. A config whose limits are not finite, not positive, or out of order is replaced by the default's limits (curve kept).

- [ ] **Step 1: Tests first** in `fling/tests.rs`: `the_default_is_todays_spline` (curve `Spline`, 20, 8,000); `set_fling_config_writes_only_a_change` (an effect reading `Env::fling` runs once for two equal sets); `bad_limits_fall_back` (NaN, negative, min above max).
- [ ] **Step 2: Run** `CARGO_INCREMENTAL=0 cargo test -p framebind-core fling` and see them fail (missing items).
- [ ] **Step 3: Implement.** Doc comments on every item (what each value means, its unit, who sets it).
- [ ] **Step 4: Regenerate** the public-API lists and review the diff: only the new names.
- [ ] **Step 5: Run the framework checks.** List the changed files.

**Done when:** the three tests pass, nothing else changed behaviour.

---

### Task 3: Host-run flings in the core, and their requests (tier: needs design judgment; size: large)

**Files:** `crates/framebind-core/src/fling.rs`, `src/fling/tests.rs`, `src/app.rs`, `src/text_input.rs`, `src/lib.rs`, `docs/public-api/framebind-core.txt`, `crates/framebind-android/src/ime.rs`, `crates/framebind-android/src/host.rs` (`take_request` and tests only).

The two exhaustive `match`es on `PlatformRequest` in the workspace are its `Debug` impl in `text_input.rs` and `ime::encode`; every other use (`a11y.rs`'s test helper `kinds`, the widgets', gallery's and text-input tests) uses `contains`, a wildcard or a slice pattern, and needs no change (checked with `grep` on 2026-11-16; check again). If the diff grows past a readable size, split it: (3a) slots, handle, reports and the two requests; (3b) the watchdog, `drop_host_flings` and the background.

**Behaviour (spec §3.3):**
- A runtime extension holds `MAX_HOST_FLINGS` (8) slots, each with a generation; `FlingId` packs slot and generation below 2^24.
- `host_fling() -> HostFling`, owned by the current scope; its cleanup stops a running fling. `HostFling::start(speed)`: false unless `Env::fling` (read untracked) is `FlingCurve::Host`, the speed is finite and above 0, and a slot is free; it stops a fling this handle ran, takes a slot, queues `PlatformRequest::FlingStart { id, speed }` through the same outbox as the keyboard requests, and records the start time (the dispatch time: the event's or the frame's, as `Ticker::start` does in `anim.rs`). `sample`, `stop` (queues `FlingStop { id }` once), `is_running`.
- `App::report_fling(id, travelled, speed, state, time_ns)`: ignored for an unknown id or an old generation; `travelled` kept non-decreasing; `Finished` and `Dropped` end the slot at once (as built: the slot is freed when its fling ends, so finished views cannot starve a ninth; the handle keeps the final sample until its next start or stop, so the widget always sees the final report).
- The watchdog: in `App::frame`, a running host fling with no report since the previous frame counts a missed report; at `MISSED_REPORTS` (3) it becomes `Dropped` and a `FlingStop` is queued.
- `App::drop_host_flings()`; `App::set_foreground(false)` calls it.
- `PlatformRequest::FlingStart { id: FlingId, speed: f32, axis: FlingAxis }` (the axis added after probe P3) and `FlingStop { id: FlingId }`, documented (the host must start the platform's fling at `speed` dp/s forwards along one axis, and report it each frame; stop it and report no more), with `Debug` arms.
- In `framebind-android`: `ime::REQUEST_FLING_START` (7) and `REQUEST_FLING_STOP` (8); `ime::encode` takes the density (its callers: `Host::take_request` and the test `requests_encode_and_drain_in_order` in `host.rs`) and encodes `FlingStart` as `[id, speed_px, 0, 0]` (speed × density rounded, clamped to `1..=i32::MAX`), `FlingStop` as `[id, 0, 0, 0]`. (As built, in task 5: `FlingStart` is `[id, speed_px, axis, 0]`, the axis `ime::FLING_AXIS_VERTICAL` 0 or `FLING_AXIS_HORIZONTAL` 1, encoded in `crates/framebind-android/src/ime/request.rs`.)

- [ ] **Step 1: Core tests first** (`fling/tests.rs`, spec §10.1, with `app_with`-style apps from `src/anim/tests.rs`): `host_fling_needs_the_host_curve`, `reports_reach_the_running_fling_only`, `stop_queues_a_stop_once`, `the_scope_going_stops_its_fling`, `a_ninth_fling_falls_back`, `a_silent_host_drops_the_fling_after_three_frames` (and no frame wanted after), `the_background_drops_host_flings`, `drop_host_flings_stops_every_one`, `a_finished_report_is_seen_before_the_slot_is_freed`, `the_start_counts_from_the_event` (a start in a pointer handler records the event's time).
- [ ] **Step 2 (moved to task 5, with the `framebind-android` encoding above; task 3 left only a compile fix there): Host test first** (`host.rs`): `fling_requests_encode_in_px` (4,240 dp/s at density 3.25 → 13,780; a stop → its id; the order with a keyboard request kept).
- [ ] **Step 3: Run** them and see them fail.
- [ ] **Step 4: Implement.** No heap operation in `report_fling` or `sample` (fixed slots). Doc comments.
- [ ] **Step 5: Regenerate** the public-API lists; review that only the new names and the two variants appear.
- [ ] **Step 6: Run the framework checks.** List the changed files.

**Done when:** the tests pass; with the default config nothing is queued and no behaviour changes.

---

### Task 4: The scroll view follows a host-run fling (tier: needs design judgment; size: large)

**Files:** `crates/framebind-widgets/src/scroll.rs`, `crates/framebind-widgets/src/scroll/tests.rs`.

**Behaviour (spec §3.4, §4.4, §5, §6, §7.2):**
- The view reads `Env::fling` untracked at each release and passes the config to `Scroll::release`; `MIN_FLING_SPEED` and `MAX_FLING_SPEED` go (their values are the config's defaults).
- In range, under `FlingCurve::Host`, a release (and the throw-back in `Scroll::step`) starts the view's `HostFling` (made once at build, beside the `fling` ticker); true → `Motion::Gliding(Glide)`, false → today's spline `Fling`.
- The ticker, while `Gliding`, feeds the latest `FlingSample` to `Scroll::follow`; with no new report it moves on at the last speed for the frame's time; `travelled` never goes back.
- The edge hand-over from two reports by interpolation (spec §6), then `settle` and the spring's step for the time left, and the host fling stopped.
- `Finished` ends at the final offset; `Dropped` ends where shown.
- One helper after every `Scroll` mutation stops the host fling whenever the motion is not `Gliding` (touch, jump, reveal, page, resize clamp, edge).
- The module doc's sentence on time gains the host-fling exception (spec §4.5).

- [ ] **Step 1: Pin today's spline first.** Write `the_spline_fallback_is_unchanged`: the fixture of `scroll/tests.rs`, one flick (for example 60 dp per 10 ms, then the lift), every frame's offset at 8 ms frames until idle, recorded from today's code into the test as literal values (or bit patterns). Run it on today's code: it must pass. This test never changes afterwards.
- [ ] **Step 2: Tests first** with a fake host (set `FlingCurve::Host` through `App::set_fling_config`; take `FlingStart` from `App::take_requests`; before each `App::frame`, `App::report_fling` from a fake curve: speed `v·e^(−2.15 t)`, distance `v/2.15·(1 − e^(−2.15 t))`, finished when within 1 px of the end): the list of spec §10.1 under `framebind-widgets`.
- [ ] **Step 3: Run** them and see the new ones fail and the pin pass.
- [ ] **Step 4: Implement.** `Scroll` stays free of signals and the runtime.
- [ ] **Step 5: Run the framework checks** (the widgets' public-API list must not change). List the changed files.

**Done when:** every new test passes, the pin passes, and every existing scroll, list, swipe and gallery test passes unedited.

---

### Task 5: The Android host's Rust side (tier: prose or several files; size: medium)

**Files:** `crates/framebind-android/src/host.rs`, `crates/framebind-android/src/lib.rs`.

**Behaviour (spec §3.6, §3.7):**
- `Host::fling_config(enabled, min_px, max_px)`: px/s to dp/s with the density; `App::set_fling_config(FlingConfig { curve: if enabled { Host } else { Spline }, min_speed, max_speed })`, keeping the defaults for bad values; returns whether a frame is wanted.
- `Host::fling_samples(time_ns, samples: &[f32])`: entries of four, each checked (id a whole number below 2^24; finite, non-negative distance and speed; state 0, 1 or 2); px to dp; `App::report_fling`. The time goes through `touch_time`'s rule. No heap.
- `Host::config`: a density change calls `App::drop_host_flings()`.
- `lib.rs`: `Java_dev_framebind_host_NativeBridge_nativeFlingConfig(env, class, host: jlong, enabled: jboolean, min_px: jint, max_px: jint) -> jboolean` and `Java_dev_framebind_host_NativeBridge_nativeFlingSamples(env, class, host: jlong, frame_time_nanos: jlong, data: JFloatArray, count: jint)`, each in `guarded`; the samples read with one array-region copy of at most 32 floats into a stack array, `count` clamped to the array's length / 4 and to 8.

- [ ] **Step 1: Tests first** (`host.rs`): `fling_config_reaches_the_app_in_dp` (163 and 26,000 px/s at 3.25 → about 50 and 8,000 dp/s); `fling_samples_reach_the_app_in_dp`; `bad_fling_samples_are_ignored`; `the_density_changing_drops_host_flings`; `going_to_the_background_drops_host_flings` (through `Host::foreground(false)`); `fling_samples_touch_no_heap` (the step-pinning method of the testing guide §5, `test_support::heap`); `a_host_fling_frame_costs_no_more_heap_than_a_spline_fling_frame` (the gallery's List page, one flick each way, heap operations of one mid-fling frame compared).
- [ ] **Step 2: Run** them and see them fail.
- [ ] **Step 3: Implement**, then the NDK clippy line (the exports compile only there).
- [ ] **Step 4: Run the framework checks.** List the changed files.

**Done when:** the tests pass and the existing host tests (which never call `fling_config`, so they keep the spline) pass unedited.

---

### Task 6: The Kotlin host (tier: prose or several files; size: medium)

**Files:** `android/host/src/main/java/dev/framebind/host/FlingScroller.kt` (new), `PlatformFlings.kt` (new), `ManifestCheck.kt` (new: `HostActivity`'s manifest check, moved out unchanged so `HostActivity.kt`, listed in `scripts/size-baseline.txt`, does not grow), `HostActivity.kt`, `NativeBridge.kt`, `android/host/src/test/java/dev/framebind/host/PlatformFlingsTest.kt` (new); `scripts/size-baseline.txt` (`HostActivity.kt`'s entry lowered).

**Behaviour (spec §3.6, §4.2, §4.3, §8.2):**
- `interface FlingScroller { fun fling(speedPx: Int, horizontal: Boolean); fun step(): Boolean; val position: Int; val finalPosition: Int; val speed: Float; fun stop() }`, the position and final position along the flung axis; `class OverScrollerFlingScroller(context: Context) : FlingScroller` over `android.widget.OverScroller`, flung vertically with `fling(0, 0, 0, speedPx, 0, 0, 0, Int.MAX_VALUE)` (reading `currY`, `finalY`) and horizontally with `fling(0, 0, speedPx, 0, 0, Int.MAX_VALUE, 0, 0)` (reading `currX`, `finalX`), stopped with `forceFinished(true)`.
- `fun interface MsClock { fun nowMs(): Long }` (a primitive return: a `() -> Long` would box a `Long` on every read in `sample`).
- `class PlatformFlings(newScroller: () -> FlingScroller, clock: MsClock)`: at most 8 entries, scrollers pooled; `start(id, speedPx, axis): Boolean` (the request's three numbers as `Long`s; an id outside `0 until 2^24`, a speed outside `1..Int.MAX_VALUE`, an axis that is neither 0 nor 1, or no free slot starts nothing; a start for a running id restarts its own slot; reads the clock first, then force-finishes the scroller and flings it); `stop(id)`; `stopAll()`; `active`; `sample(frameTimeNanos: Long, out: FloatArray): Int`, which reads the clock once and per entry: if the pinned ms `<= startMs`, reports 0 and the start speed without stepping; else steps; `Finished` at the final position when `step()` is false or the position equals it (then the entry is freed); otherwise the sub-ms correction of spec §4.2 (only when the pinned ms is within 1 ms below the frame time), clamped to the final position and to the last report. Layout `[id, travelled_px, speed_px_s, state]`.
- `HostActivity`: `PlatformFlings({ OverScrollerFlingScroller(this) }, MsClock(AnimationUtils::currentAnimationTimeMillis))` as a property (a scroller is made only at the first fling); `handleRequest` returns early when the view or the input-method manager is missing, so the two fling kinds are handled before those returns; `applyConfig` calls `nativeFlingConfig(host, true, vc.scaledMinimumFlingVelocity, vc.scaledMaximumFlingVelocity)` after `nativeConfig` and passes either result to one `scheduleFrame`; companion constants `REQUEST_FLING_START = 7`, `REQUEST_FLING_STOP = 8` beside the others; `handleRequest` maps them (`request[1]` the id, `request[2]` the speed, `request[3]` the axis: 0 vertical, 1 horizontal); `doFrame`, before `nativeFrame`: `if (flings.active) { val n = flings.sample(frameTimeNanos, flingOut); if (n > 0) NativeBridge.nativeFlingSamples(host, frameTimeNanos, flingOut, n) }`; `onDestroy` calls `stopAll()`. `flingOut = FloatArray(32)`, made once.
- `NativeBridge`: the two `external fun`s with KDoc stating units, the layout, and when each is called.
- Nothing logs; nothing posts a frame for a scroller.

- [ ] **Step 1: Tests first** (`PlatformFlingsTest`, JUnit 4, a fake scroller and a fake clock): the list of spec §10.1 under Kotlin.
- [ ] **Step 2: Run** `(cd android && ./gradlew :host:testDebugUnitTest)` and see them fail.
- [ ] **Step 3: Implement.** Review by reading that `sample` allocates nothing (no boxing, no lambdas per call, no collections built per frame).
- [ ] **Step 4: Run the framework checks**, including `scripts/build-android.sh debug` (the build checks the library and packs the APK). List the changed files.

**Done when:** the Kotlin tests pass, the debug APK builds, and the gallery is ready for the device task.

---

### Task 7: The device proof **(controller, device; size: medium)**

**Files:** a results file `benchmarks/results/android/<date of the run>-platform-fling.md` (new) and "Execution notes" below.

Spec §10.3. Debug builds of both apps, as the budget's baselines.

- [ ] **Step 1: Fling distance and duration.** Gallery and twin, swipes of 212, 424 and 636 dp in 100 ms on the List page, three runs a side, interleaved; offsets from the row labels and bounds before and after (outside the frame window), last frame after the release from `--latency` polls and the input clock. Pass: median fling distance within 5% of the twin's and last frame within 100 ms of the twin's, at each speed. Record the scroller probe's `finalY` for each speed beside them.
- [ ] **Step 2: The budget.** `scripts/measure.sh debug`: `frames=120`, `ui_avg_us` under 1,000; settled memory within 3 MB of 102 MB PSS and 82 MB GPU memory.
- [ ] **Step 3: Against the twin.** `scripts/compare.sh run page:list --apps gallery,twin --variant debug --runs 3`: CPU per presented frame, frames per fling, dropped frames. If frames per fling read behind the twin's (the tail, spec §8.2), task 9 runs.
- [ ] **Step 4: The look** (spec §10.3 item 4), by eye: no hitch at a start, an end, an edge or a throw-back.
- [ ] **Step 5: Record** the numbers and conditions (as the first readings record them); delete scratch files and anything written on the phone.

**Done when:** steps 1 to 3 pass, or the miss is recorded and brought to the maintainer with its numbers.

---

### Task 8: Documentation (tier: prose or several files; size: medium)

**Files:** the documents below. No code. The framework checks may be skipped (say so); run `bash -n scripts/*.sh` only if a script was touched (none should be).

- [ ] `docs/architecture.md`: §8 "Inside the app" (the host-run fling and the exception to "time comes only from frame and event times"), §8 "In the Android host" (`doFrame` samples before `nativeFrame`), §9 (the release velocity is still ours), §13 (the new Kotlin files and the two JNI calls), §14 (`MAX_HOST_FLINGS`, `MISSED_REPORTS`).
- [ ] `docs/host-contract.md`: §3 (the fling report before the frame), §7's request table (`FlingStart`, `FlingStop`), §17 (the new host tests), §18 (a checklist line), §19 (`set_fling_config`, `report_fling`, `drop_host_flings`), §20's row "Fling tests and physics that copy Android's `OverScroller`" (the spline is now the fallback; Android hosts run the platform's).
- [ ] `docs/reference/framebind-core.md` (a "Flings run by the host" section; the ticker paragraph's note on time), `docs/reference/framebind-widgets.md` (the scroll view table's Fling row: the platform's scroller on Android, the spline elsewhere; the limits from the host), `docs/reference/framebind-android.md` (the host runs flings).
- [ ] `docs/guides/testing.md` §1 and §6: the fake-host pattern for flings (set `FlingCurve::Host`, take `FlingStart`, report before each frame); "no wall clock" with the host-fling exception.
- [ ] `docs/decisions.md`: D-ANIM-06 status "Built, and proven on the phone with debug builds; the release comparison is open (R-DX-7)" with the proof's numbers and a link to the spec and the results file, and its "Cost" line updated (one JNI call per frame from Kotlin, not a core call into the host; the sub-ms correction); D-ANIM-03 status "In force as the fallback (where no host runs flings, and in tests)" and its cost line; D-IOS-10 an "Update (2026-11-16)" line: Android no longer keeps its in-tree curve, the host runs the platform's (D-ANIM-06).
- [ ] `docs/status.md`: the open item "List fling differs from this phone's own lists" closed with the proof's numbers; the decision's state.
- [ ] `docs/specs/2026-11-16-native-twin-benchmarks.md` §5.2 row 9 (fling physics: both apps now run the phone's `OverScroller`; the same swipe travels the same distance within 5%), and the "Fling physics" row of the fairness table in `benchmarks/README.md`. Re-read both files first: another piece of work edits them.
- [ ] `docs/framework.md`: the Motion row ("fling and overscroll as Android's" → "fling from the platform's scroller on Android").
- [ ] The spec's status line and this plan's "Execution notes".
- [ ] List the changed files.

**Done when:** every document above says what the code does, and every name in them was checked with `grep`.

---

### Task 9 (only if task 7 reads behind on frames per fling): the tail's frames (tier: needs design judgment; size: medium)

**Files:** `crates/framebind-core/src/anim.rs` and its tests, `crates/framebind-widgets/src/scroll.rs` and its tests, `docs/public-api/framebind-core.txt`, docs as task 8.

**Behaviour (spec §8.2):** below 1 px per frame, a host fling's shown offset moves in whole device px; and the fling's ticker draws its frame only when it wrote the offset (a `Ticker` that declares it changes the picture only through signals; designed in this task, with the spinner's `Cell`-based ticker left as it is). Tests first: a fling's tail draws a frame only when its whole-px offset changes; the spinner's frames do not change; the pinned spline trajectory of task 4 still holds. Then task 7's step 3 again.

**Done when:** frames per fling read level with the twin's, or the maintainer accepts a recorded exception (AGENTS.md rule 17).

---

## Order and dependencies

```
Task 1 (device) ─► Task 2 ─► Task 3 ─► Task 4 ─► Task 5 ─► Task 6 ─► Task 7 (device) ─► Task 8
                                                                        └─► Task 9 (if behind) ─► Task 7 step 3
```

Task 5 follows task 4: its heap comparison flings the gallery's List page on a host fling, which needs task 4's scroll view. Task 6 needs task 5's export names. Task 7 needs all of 2 to 6.

## Execution notes

- **Task 1, phone probes (2026-11-16):** run with a temporary probe inside the twin's activity (an update of an installed app needs no tap on this phone; a new app would), removed afterwards; the clean twin was reinstalled and its APK checked for the probe's tag. Results are in spec §10.2. One probe changed the design: the platform's X and Y flings are different curves on the test phone (X is stock Android's spline, Y the maker's), so `FlingStart` carries the axis and Kotlin flings along it. Tasks 3, 5 and 6 take the axis into account; the spec's §3.3, §3.6, §5 and §10.1 were updated.
- **Task 2 (2026-11-16):** done and reviewed ready. `FlingConfig` is `#[non_exhaustive]` with `const fn new` (the house pattern; the spec's snippet did not show it). Review follow-ups moved into task 3: `FlingConfig::checked` becomes public (task 4's scroll view reads `Env::fling` through it: an app can write bad limits into the signal directly, and `f32::clamp` panics on NaN or reversed bounds), two more limit tests, and `FlingCurve::Host`'s doc states what a host promises.
- **Task 3 (2026-11-16):** started before the probes finished (the phone was asleep); the implementer was sent the probe results and the axis change while working. Built in one pass, then split into `fling.rs`, `fling/host.rs` and `fling/table.rs` for the new 500-line limit (D-PROC-07). The JNI encoding of the two requests, its test and the exact heap count for a frame with reports moved to task 5. Differences from the sketch are listed in spec §3.3, "As built". One review (no Critical: test gaps, `FlingAxis` made exhaustive, time kept non-decreasing, no start in the background), one fix round checked by the controller.
- **Task 4 (2026-11-16):** `scroll.rs` split first as a pure move (944 lines into four modules), `View::build` split into 13 named steps, then the glide (`scroll/glide.rs`). Differences from the design are in spec §3.4, "As built". One review (no defect in the code; two untested deviations and small points), one fix round checked by the controller. For task 7: watch the first three frames after a real-finger release in both apps (a possible held frame), the edge hand-over, and the tail's frame count.
- **Making room (2026-11-16):** the fling work had added lines to four listed long files in `framebind-core`; one cohesive piece was moved out of each (`app/host_settings.rs`, `anim/cubic_bezier.rs`, `text_input/key_command.rs`, `view/dispose_on_unwind.rs`), pure moves, so each is shorter than before the fling (`app.rs` 3,256 to 3,103).
- **Task 5 (2026-11-16):** done, not reviewed (the session's budget ran out; the controller ran the workspace tests, clippy, fmt and the size check: 1,417 tests pass). Code in `crates/framebind-android/src/host/fling.rs`, `ime/request.rs`, `jni_exports/fling.rs`, with 8 tests in `host/tests/fling.rs` (an exact heap count of 0 for the samples path; a host-fling frame costs no more heap than a spline-fling frame). Pure moves made room in `host.rs`, `ime.rs` and `lib.rs`. `unsafe` now also lives in `jni_exports/fling.rs` (the size rule decided it). The two exports have never run: no Kotlin declares them yet.
- **Where the work stopped (2026-11-16): tasks 1 to 5 are done; the fling is switched off.** The host sets `FlingCurve::Host` only when Kotlin calls `nativeFlingConfig`, and no Kotlin does, so every scroll view still runs the spline, exactly as before. To finish: task 6 (Kotlin), task 7 (device proof against the twin: P5's numbers in spec §10.2), task 8 (docs), and a review of task 5.
- **The contract task 6 implements (from task 5):**
  - `nativeFlingConfig(host: Long, enabled: Boolean, minPx: Int, maxPx: Int): Boolean`: in `applyConfig`, after `nativeConfig`, with `ViewConfiguration`'s scaled minimum and maximum fling velocity (px/s); true means something changed (schedule a frame).
  - `nativeFlingSamples(host: Long, frameTimeNanos: Long, data: FloatArray, count: Int)`: in `doFrame`, before `nativeFrame`, with the same frame time, only while a scroller runs. `count` entries of `[id, travelled_px, speed_px_per_s, state]`, state 0 moving, 1 finished, 2 dropped; at most 8 entries; a preallocated `FloatArray(32)`. In the frame of a start send `(0, start speed)`, do not skip it.
  - Requests through `nativeTakeRequest`: kind 7 starts a fling (`request[1]` the id, `[2]` the speed in px/s, `[3]` the axis: 0 vertical, read `currY`; 1 horizontal, read `currX`; always forwards from 0); kind 8 stops it (`request[1]` the id). `handleRequest` must handle both before its early returns.
  - Stops arrive by themselves on a density change, on `nativeForeground(false)` and after three silent frames.
- **Decisions taken by the controller from the spec's recommendations:** no flywheel now; the release speed stays from our tracker (the platform's `VelocityTracker` is a follow-up); a `fling` scenario joins `scripts/compare.sh` after this work.
- **Task 5 review (2026-11-17):** read-only review of the `framebind-android` part of `6c242467`: clean (no Critical, no Important); the JNI contract (export names and signatures, the request layout `[id, speed px/s, axis]`, the sample layout, the count clamp) needs no change. Four Minor findings, none fixed: (1) `Host::fling_samples` checks that a value is finite before the px-to-dp division, so a huge finite value at density 0.25 becomes infinite (harmless: `App::report_fling` ignores values that are not finite); (2) `Host::fling_config` returns true whenever the raw px limits differ from the last ones sent, even when the resulting config is equal (one extra frame, only at configuration changes); (3) the samples' time is checked against the last frame's time, not the last touch's (sensible, since the samples belong to a frame; pinned by `fling_samples_reach_the_app_in_dp`); (4) the `// SAFETY:` comment of `nativeFlingConfig` mixes the pointer's precondition with a sentence about the limits that is not about the `unsafe` (the existing pattern; tidiness only).
- **Task 6 (2026-11-17):** built and reviewed clean (no Critical, no Important); committed as `0348632e`. Code in `android/host/src/main/java/dev/framebind/host/`: `FlingScroller.kt` (the interface and `OverScrollerFlingScroller`), `PlatformFlings.kt` (with `MsClock`), `ManifestCheck.kt` (the manifest check moved out of `HostActivity.kt` unchanged, called as `ManifestCheck.verify`), and the wiring in `HostActivity.kt` and `NativeBridge.kt`; tests in `android/host/src/test/java/dev/framebind/host/PlatformFlingsTest.kt`. `HostActivity.kt` shrank and its entry in `scripts/size-baseline.txt` was lowered. The deviations from the first text are recorded in task 6 above and accepted by the review: `MsClock` with a primitive `Long` return instead of `() -> Long` (no boxing in `sample`); `PlatformFlings` a property of `HostActivity`, not made in `onCreate`; `start` takes the request's three numbers as `Long`s and checks their ranges; `position` and `finalPosition` instead of `currY` and `finalY` (one scroller serves both axes, and `final` is a Kotlin modifier). The review's four Minor findings: (2) and (4) were fixed in one fix round on 2026-11-17, checked by a scoped re-review: three tests added for the mutations the tests did not catch (a reused slot's last report not reset, a restarted id's running count, a stop for a finished fling), so `PlatformFlingsTest` has 20 tests and `:host:testDebugUnitTest` runs 58; the `drainRequests` KDoc names flings; the stale spec sections §3.5, §3.6, §3.7 and §10.1 were corrected in task 8. (1) and (3) stay open: (1) a pooled `OverScroller` keeps the density it was made with, so after a display-size change a reused scroller flings with the old coefficient; because the gallery's manifest lists `density` in `configChanges`, the activity is not restarted by that change, so this lasts as long as the activity (not measured on the phone; recorded in `status.md`'s open items); (3) the `handleRequest` mapping of kinds 7 and 8 has no unit test and no cross-check against Rust: the device proof (task 7) exercised the vertical start only; the stop and the horizontal axis agree on both sides by reading (the final review, 2026-11-17). The review could not check on a device: the horizontal speed and finish of the platform's scroller, the animation clock with a real finger, and every device behaviour.
- **Task 7 (2026-11-17):** the device proof, run by the controller with debug builds of both apps (the gallery from `a659f03e` plus the Kotlin host, committed afterwards as `0348632e`; the twin's build of 2026-11-16 without scrollbars), every swipe after the focus check. Results: [`benchmarks/results/android/2026-11-17-platform-fling.md`](../../benchmarks/results/android/2026-11-17-platform-fling.md). Steps 1 to 3 pass, which is this task's "Done when": one fling at 212, 424 and 636 dp swipes is within 1.4% of the twin's distance and within 24 ms of its last frame (medians of three runs; each release placed within 30 to 40 ms); the budget holds (`frames=120`, `ui_avg_us` 501 to 946; settled 102.5 MB PSS, 82.4 MiB GPU memory); on the List page the gallery draws fewer frames than the twin (3,198 against 3,227 in ten flings; the three runs do not overlap), drops none, and uses 6.18 ms of CPU per presented frame against 8.64 ms. The proof used debug builds: the release-against-release comparison of AGENTS.md rule 17 is open (R-DX-7), so the feature is not done by that rule. Step 4, the look by eye, was not done: scripted checks only (a fling into the top end returns to the start position, a touch during a fling stops it without a tap, no crash); the maintainer's look is to do. Not checked: a fling into the bottom end, a horizontal strip (the X-axis path has run only in unit tests), an accessibility page during a fling, a real finger's release. The probe scripts were one-off and are not in the repository; `scripts/compare.sh` was used unedited (`run page:list` and `run settled`).
- **Task 8 (2026-11-17):** done in two parts: first the documents that did not depend on the proof (with one review and one fix round), then, after task 7, the proof's numbers in D-ANIM-06, the status page, this plan, the spec's §8.2, §10.3 and §11, the twin spec's §5.2 row 9 and the "Fling physics" row of `benchmarks/README.md`.
- **Task 9 (2026-11-17): not run.** It runs only if task 7 reads behind on frames per fling; it does not: in ten flings in 30 s the gallery presents 3,198 frames against the twin's 3,227, the three runs not overlapping (after one release, 277, 316 and 337 against 279, 319 and 341, a gap inside the release's placement).
- **Where the work stands (2026-11-17): tasks 1 to 8 are done; task 9 is not needed. The feature is built, and proven on the phone with debug builds; the release-against-release comparison is open (R-DX-7), so by AGENTS.md rule 17 it is not done.** A scroll view on Android glides on the platform's `OverScroller`, except a fling whose start the core refuses (a ninth at once while all `MAX_HOST_FLINGS` slots are busy, or one asked for in the background), which runs the spline. The Rust side is committed (`6c242467`); the Kotlin host is committed (`0348632e`, 2026-11-17). Left: the maintainer's look by eye, the release-against-release comparison (R-DX-7), and the commit.
