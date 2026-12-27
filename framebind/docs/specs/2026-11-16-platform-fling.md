# The platform's fling on Android (design)

**Date:** 2026-11-16
**Status:** built, and proven on the phone with debug builds (2026-11-17): the device proof (§10.3, plan task 7) passed its three measured steps ([results](../../benchmarks/results/android/2026-11-17-platform-fling.md)); the look by eye is to do. The release-against-release comparison is open (R-DX-7), so by AGENTS.md rule 17 it is not done. The Rust side (plan tasks 2 to 5) is committed (`6c242467`); the Kotlin host (plan task 6) is committed (`0348632e`, 2026-11-17). It designs decision D-ANIM-06 (taken by the maintainer on 2026-11-16); the three decisions of §12 were taken by the controller as recommended (plan, "Execution notes"). Where the code differs from the design, the "As built" notes say so.
**Surfaces:** `framebind-core` (a host-set fling curve and host-run flings), `framebind-widgets` (the scroll view follows a host-run fling), `framebind-android` and the Kotlin host (run `android.widget.OverScroller` and report it each frame). iOS in outline only.
**Read first:** [`../architecture.md`](../architecture.md) §8 (frame scheduling) and §9 (pointer and gestures), [`../host-contract.md`](../host-contract.md) §3 and §7, and in [`../decisions.md`](../decisions.md) D-ANIM-01, D-ANIM-03, D-ANIM-06, D-IOS-10 and D-PERF-04. The plan is [`../plans/2026-11-16-platform-fling.md`](../plans/2026-11-16-platform-fling.md).

Paths are relative to `framebind/`. Names marked **(proposed)** did not exist on 2026-11-16; every other code name was checked with `grep` that day. On 2026-11-17 every proposed name exists in the code except `FlingCurve::Decay` (§9) and the `fling` scenario of `compare.sh` (§10.3); where a built name or file differs from the design, the "As built" notes say so (checked with `grep` on 2026-11-17). **Measured** means read on the test phone on 2026-11-16 (Xiaomi 2511FPC34I, Android 16, density 3.25, debug builds). **AOSP** means read in the Android Open Source Project's source on 2026-11-16 (§13); a maker may change it, so each AOSP fact this design relies on is also marked **(to verify)** on the test phone, and the plan's first task checks it. **(inference)** marks a reading of measurements that no source confirms.

## Summary

The Kotlin host owns one `OverScroller` per running fling. A release in the scroll view asks the host to start one (a new platform request, drained right after the touch call). In every Choreographer frame, before `nativeFrame`, Kotlin steps each scroller and hands the positions to Rust in one JNI call; the scroll view's ticker reads its fling's latest position in that frame. The scroll view keeps its own edges (it detects the crossing and hands the speed to its spring). When the host runs no flings (tests, other hosts), the in-tree spline runs exactly as today.

## 1. Why

| Measured on the test phone | Distance | Duration |
| --- | --- | --- |
| Gallery, release 4,240 dp/s | 2,353 dp | 1.65 s (last frame) |
| Stock spline at 4,240 dp/s (`fling_extent` in `crates/framebind-widgets/src/scroll.rs`) | 2,387 dp | 1.61 s |
| Twin `ListView`, the same swipe | 1,944 and 1,940 dp | about 3.3 s (last frame, scrollbars on) |
| Public `OverScroller`, 13,780 px/s (4,240 dp/s) | 6,386 px = 1,965 dp | at `finalY` by 2.64 s (still moving at 2.54 s); `computeScrollOffset` false at 2.74 s (read every 100 ms) |
| Gallery, release 2,120 dp/s | 699 dp | 1.0 s |
| Twin `ListView`, the same swipe | 950 dp | 2.97 s |
| Public `OverScroller`, 6,890 px/s (2,120 dp/s) | 3,181 px = 979 dp | at `finalY` by 2.34 s (moving at 2.23 s); false at 2.44 s |

On this phone the maker replaced the fling inside `android.widget.OverScroller`: the distance is about 0.46 s times the release speed at every speed (`finalY / v` from 0.457 to 0.464 s between 3,000 and 26,000 px/s), and the speed decays by about 2.15 per second. `ViewConfiguration.getScrollFriction()` still reads the stock 0.015, so the tuning cannot be read from a constant. Only running the platform's scroller reproduces it. D-ANIM-06 records the decision; this spec designs it.

Two readings of the probe matter to the design:

- **The finish times are upper bounds.** The probe read the scroller every 100 ms. In AOSP, the call of `computeScrollOffset` in which the fling's time runs out moves the position to `finalY` (`finish()`) and still returns true; only the next call returns false. So the probe's last "true" line at `finalY`, with the speed unchanged from the line before, is that call, and the fling really ended between 2.54 and 2.64 s at 13,780 px/s and between 2.23 and 2.34 s at 6,890 px/s (inference from the source; **to verify** frame by frame, probe P4). Called every frame, the scroller reaches `finalY` and says "finished" one frame apart.
- **The twin's 3.3 s and 2.97 s probably include a scrollbar fade (inference).** Both are about 0.7 s (0.63 to 0.76 s) after the probe's real ends above, the same gap at both speeds, and the twin build of that day still drew scrollbars (twin spec §5.2 row 20), which fade out some time after a list stops (stock delay and fade 300 + 250 ms; **to verify** on this phone). The device proof (§10.3) compares against the twin without scrollbars, and probe P5 measures that twin first.

## 2. Goal and non-goals

### 2.1 Goal, in measurable terms

1. On Android, a fling released at a given speed travels the distance and lasts the time of the phone's own `OverScroller`: within 5% of the native twin's fling distance and within 100 ms of its last frame, at three release speeds (§10.3).
2. Where no host runs flings (unit tests, a host that sets nothing), the scroll view behaves exactly as today: the same offsets frame by frame (a pinned trajectory, §10.1).
3. Nothing new at rest: no frame requested, no JNI call, no Kotlin callback while nothing flings.
4. A frame during a fling does no more UI-thread heap operations than a frame of today's fling (§8).
5. The frame budget in `AGENTS.md` holds: List fling at `frames=120` with `ui_avg_us` under 1,000, settled memory within 3 MB of 102 MB PSS and 82 MB GPU memory.

### 2.2 Non-goals

- The platform's edge effect. Android 12 and later stretch a list at its ends; the scroll view bounces (§6). Out of scope; named so it is not mistaken for a defect of this work.
- The platform's release velocity (`android.view.VelocityTracker`). The release speed still comes from the framework's tracker (§7.1; decision 2).
- The `AbsListView` "flywheel" (a second fling during a fling adds the two speeds). Not built (§5; decision 1).
- iOS and desktop beyond the outline of §9.
- The text field's own scrolling: it only follows the caret (`follow` in `crates/framebind-widgets/src/field.rs`) and never flings. Unchanged.
- Snapping, paging scroll views, and programmatic animated scrolls (`smoothScrollTo`-like). None exists today.

## 3. The mechanism

### 3.1 The options

| | (a) The host runs the scroller and reports each frame | (b) The core asks the host each frame | (c) Sample the scroller once, fit a curve | (d) Copy this maker's curve |
| --- | --- | --- | --- | --- |
| How | Kotlin owns an `OverScroller` per running fling. Rust asks for a start or a stop through the platform-request queue (drained after every native call). Kotlin steps every running scroller at the top of `doFrame` and passes the positions to Rust in one call, before `nativeFrame`. | The scroll view's ticker calls a host trait during `App::frame`; on Android that is a JNI call from Rust into Kotlin per fling per frame (`computeScrollOffset`, `getCurrY`). | At start-up (or first fling) the host flings a hidden scroller at a few speeds, reads `finalY` and the finish time, and the core fits a model it then runs in tree. | A third in-tree curve (exponential decay, 2.15 per second) chosen for this phone. |
| Fidelity | Exact: it is the phone's scroller, whatever the maker did. | Exact. | Only as good as the model. Stock Android's curve is a spline whose distance grows faster than the speed; this phone's is linear in the speed; a third maker's may be neither, and the fit cannot tell. A system update can change the tuning after the fit. Where the fling ends and when the scroller says so is not captured. | Right on one maker's phones, wrong on every other (D-ANIM-06, "Rejected"). |
| Direction of calls | Kotlin calls Rust, Rust queues requests: the way every host call works today (`drainRequests`, `nativeTakeRequest`). | Rust calls Java in the middle of `App::frame`, from inside a ticker: a `JNIEnv` must be reachable there (a thread-local set by every JNI export, new `unsafe`), and a Java exception in the middle of user code has to be cleared and turned into something. The only Rust-to-Java call today is `system_locale` in `crates/framebind-android/src/lib.rs`, once at start. | No per-frame crossing. | None. |
| Per-frame cost | One JNI call per frame while any fling runs, whatever the number of flings; none at rest. | One JNI round trip per fling per frame. | None. | None. |
| Testability | The core sees reports; tests feed fake reports. | A fake trait in tests. | Pure functions. | Pure functions. |
| Time | The scroller reads `AnimationUtils.currentAnimationTimeMillis()`, which is pinned to the frame's time inside `doFrame` (§4). | The same, but the call happens inside `nativeFrame`, still inside `doFrame`. | Any time, any resolution. | Any time. |

**Recommended: (a).** It is the only option that is exact on every maker's phone and keeps the host's one direction of calls. (b) buys nothing over (a) except reading the position a few microseconds later in the same frame, and costs `unsafe` upcalls in the middle of user code. (c) and (d) are fragile across makers for the reasons in the table; (c) would also need its own start-up probe with frames nobody sees.

### 3.2 The abstraction (D-IOS-10)

D-IOS-10 says "the host tells the framework which fling curve to use". There are two shapes of that:

- **The host names a curve the framework runs in tree.** iOS: `UIScrollView`'s deceleration is a documented constant (`UIScrollView.DecelerationRate.normal`, 0.998 per ms) and there is no public object that runs it headless (§9). The stock Android spline is the same shape with nothing supplied.
- **The host runs each fling itself and reports where it is.** Android (this spec).

Both are one host-set value in `framebind-core`, read by the scroll view at each release:

```rust
// crates/framebind-core/src/fling.rs (proposed module, re-exported at the crate root)

/// How a scroll view's fling moves, as the host says (D-ANIM-06, D-IOS-10). Read by a scroll
/// view at each release from `Env::fling`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlingConfig {                       // (proposed)
    /// The curve.
    pub curve: FlingCurve,
    /// A release slower than this (dp/s) does not fling.
    pub min_speed: f32,
    /// Release speeds are capped at this (dp/s).
    pub max_speed: f32,
}

impl Default for FlingConfig {                 // today's values: spline, 20, 8,000
    fn default() -> Self { /* … */ }
}

/// Which motion a fling follows.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlingCurve {                          // (proposed)
    /// Stock Android's `OverScroller` spline, run in tree (D-ANIM-03). The default.
    Spline,
    /// The host runs each fling with its platform's scroller and reports it every frame
    /// (`host_fling`, `App::report_fling`).
    Host,
}
```

- `Env::fling: Signal<FlingConfig>` **(proposed)**, written by `App::set_fling_config(FlingConfig)` **(proposed)** (only a change writes it, as `App::set_power_saving` does). The iOS spec §5.6 proposed exactly an `Env` value for the curve; this is that value. `FlingCurve` is `#[non_exhaustive]` so the iOS host can add a decay curve without breaking an outside crate that matches it; a scroll view treats a curve it does not know as `Spline`.
- **The fallback** is the default: a host that never calls `set_fling_config` gets today's spline with today's limits (20 and 8,000 dp/s). Every existing test keeps passing unchanged, and the host tests in `crates/framebind-android/src/host.rs` keep running the spline (Kotlin is not there to answer).
- The spline stays in `crates/framebind-widgets/src/scroll.rs` (`fling_extent`, `spline`, `spline_time_at`), unmoved: moving it into the core would be churn with no gain, and D-ANIM-03's note that it is an Android piece left in `framebind-widgets` until the open-source split stays true.

### 3.3 Host-run flings in `framebind-core`

A widget asks for host-run flings through a handle, made like a `Ticker` at build time and owned by the scope that made it:

```rust
/// A fling run by the host's platform scroller. `Copy`; it dies with the scope that made it,
/// and a fling it was running is stopped then. (proposed)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostFling { /* key into the runtime's fling table, as `Ticker` */ }

/// A host-fling handle owned by the current scope. (proposed)
pub fn host_fling() -> HostFling;

impl HostFling {
    /// Starts a fling at `speed` dp/s along `axis` (finite, above 0; the caller keeps the direction) when
    /// `Env::fling` says `FlingCurve::Host` and a slot is free; a fling this handle was running
    /// is stopped first. Queues `PlatformRequest::FlingStart`. False when the host runs no
    /// flings or all `MAX_HOST_FLINGS` slots are busy: the caller runs its in-tree curve.
    pub fn start(self, speed: f32, axis: FlingAxis) -> bool;
    /// The host's latest report on the running fling; `None` before the first one.
    pub fn sample(self) -> Option<FlingSample>;
    /// Stops it (queues `PlatformRequest::FlingStop`). The caller keeps the position it shows.
    pub fn stop(self);
    /// Whether a fling of this handle runs (started, not finished, stopped or dropped).
    pub fn is_running(self) -> bool;
}

/// What the host reported for one frame. (proposed)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlingSample {
    /// dp travelled since the start, along the fling; never decreases.
    pub travelled: f32,
    /// The speed now, dp/s, never negative.
    pub speed: f32,
    /// The frame time it is for (ns, the frame clock).
    pub time_ns: i64,
    /// Moving, finished (`travelled` is final), or dropped by the host (stop where shown).
    pub state: FlingState,
}

/// (proposed)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlingState { Moving, Finished, Dropped }

/// Names one host-run fling on the platform-request queue; below 2^24, so it is exact in the
/// `f32` array the Android host passes (§3.6). (proposed)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FlingId(u32);
```

**As built (plan task 3, 2026-11-16), where it differs from the sketch above:**

- `FlingAxis { Horizontal, Vertical }` is a new public enum, exhaustive on purpose: a host must handle every axis, as it must handle every `PlatformRequest`. The core's layout `Axis` has `Both` and did not fit.
- `HostFling::start_time_ns()` gives the time the fling counts from (the event's, the frame's, or the next frame's), which a follower needs for the edge hand-over of §6. A start is refused while the app is in the background.
- `FlingSample` and `FlingState` are `#[non_exhaustive]`; `FlingSample::new` builds one; a follower treats a state it does not know as `Dropped`. A `Dropped` made by the core keeps the last reported distance, which the view has already passed: the view ends where it shows, it does not move to `travelled`.
- `FlingId::new(raw) -> Option<FlingId>` and `FlingId::get()` let a host in another crate carry ids; an id packs the slot and a 21-bit generation.
- `FlingConfig::checked()` is public: `Env::fling` is a public signal, so a reader takes the limits through it.
- A slot is freed as soon as its fling ends (finished, dropped or stopped), not when its handle next starts: otherwise eight finished views would starve a ninth. The handle keeps the final sample until its next start or stop.
- `start` stops a fling the handle was running even when it then returns false. `report_fling` ignores values that are not finite, turns a negative speed into 0 and keeps the time non-decreasing.
- The code is in `crates/framebind-core/src/fling.rs` (the config), `fling/host.rs` (the handle and its types) and `fling/table.rs` (the runtime's table).

The host side, on `App` (each **(proposed)**):

| Item | The host calls it | When |
| --- | --- | --- |
| `App::set_fling_config(FlingConfig)` | start and each configuration change | before the first fling |
| `PlatformRequest::FlingStart { id: FlingId, speed: f32, axis }` | taken with `App::take_requests` | start a platform fling at `speed` dp/s, positive, along `axis` (horizontal or vertical: the platform's curve can differ by axis, probe P3, §10.2) |
| `PlatformRequest::FlingStop { id: FlingId }` | taken with `App::take_requests` | stop it where it is; send no more reports for it |
| `App::report_fling(id, travelled, speed, state, time_ns)` | each frame, before `App::frame`, once per running fling | dp and dp/s; an unknown or stale id is ignored |
| `App::drop_host_flings()` | the app goes to the background; the display density changes | every running host fling becomes `Dropped` and a `FlingStop` is queued for each |

The table of host flings is a runtime extension like the clock (`animation.rs`: `Clock`): a fixed array of `MAX_HOST_FLINGS` (8, proposed) slots, each with a generation, so a report for a fling that was stopped and whose slot was reused is ignored. Eight covers a nested strip and its list flinging at once with room to spare; a ninth fling at once falls back to the spline (`start` returns false).

**New variants of `PlatformRequest`, not a separate queue.** `PlatformRequest` is the core's one "something the platform must do" queue, drained after every call into the app, a frame included, and it is exhaustive on purpose ("a new case must be handled by every host", host contract §7). A fling start or stop is exactly that, and the Android host already carries it to Kotlin with `nativeTakeRequest` (kind plus four numbers), so no new JNI call is needed for it. A separate queue would need a second drain on every host for two messages. The cost is that every host's `match` gains two arms; a host that never sets `FlingCurve::Host` never receives them.

**A watchdog.** A running host fling that gets no report for `MISSED_REPORTS` (3, proposed) frames in a row becomes `Dropped`, and a `FlingStop` is queued. It guards against a host that claims `FlingCurve::Host` and never answers, or a Kotlin bug: the content then stops where it shows after three frames instead of asking for frames for ever. Frames are counted, not time, so a stalled main thread (one late frame) does not trip it. A start made inside a frame (§3.4, the bounce's throw-back) is drained after `nativeFrame` in that `doFrame`, and the next frame reports it (§4.4), so no report is missed (as built: `PlatformFlings.start` records that frame's pinned ms, and the next frame's `sample` finds its pinned ms after it).

**`Env::foreground` and density.** `App::set_foreground(false)` calls `drop_host_flings` (proposed): a fling does not run on in the background (§5). The Android host calls it when the density changes (§5).

### 3.4 The scroll view (`framebind-widgets`)

Inside `crates/framebind-widgets/src/scroll.rs` (all private):

- `Motion` gains `Gliding(Glide)` **(proposed)**: following a host-run fling. `Glide` holds `from` (the offset at the release), `dir` (±1), the start speed and time (dp/s, ns), and the last report used (`travelled`, `speed`, `time_ns`).
- `Scroll` stays free of signals and of the runtime: the view's ticker reads `HostFling::sample` and feeds it to `Scroll::follow(sample)` **(proposed)**, so the physics stays testable on its own as today (`scroll_at` in `scroll/tests.rs`).
- `Scroll::release(finger_v)` reads `min_speed` and `max_speed` from the `FlingConfig` the view passes in (read untracked from `Env::fling` in the pan handler) instead of `MIN_FLING_SPEED` and `MAX_FLING_SPEED`, whose values become `FlingConfig::default()`'s.
- In range, a release with `FlingCurve::Host` calls `HostFling::start(min(|v|, max_speed), axis)` (the view's axis; as built, plan tasks 3 and 4). If it returns true the motion is `Gliding`; otherwise the spline `Fling` as today.
- The throw-back in `Scroll::step` (`Settling` pushed back over its edge into the content, which calls `Scroll::fling`) does the same: it starts a host fling inside a frame (§4.4).
- Each frame of `Gliding`: offset = `from + dir × travelled`, after the edge check of §6. `Finished` ends the motion at that offset; `Dropped` ends it where it shows. With no new report this frame (a frame not from `doFrame`; as built, the frame after an in-frame start carries a report, §4.4), the content moves on at the last known speed for that frame's time, and `travelled` never goes back when the next report comes (§4.4).
- Every path that ends a motion today also stops the host fling: `Scroll::down` (a touch), `jump` (an outside write of the offset signal, a caret reveal), `page` (an accessibility page), `set_sizes` clamping out of range, and the edge crossing. One helper in the view, called after each `Scroll` mutation, stops the host fling whenever the motion is no longer `Gliding`, so no path can forget it. The handle's scope stops it when the view goes.

**As built (plan task 4, 2026-11-16), where it differs from the list above:**

- `scroll.rs` was first split, as a pure move, into `scroll.rs` (the public view and its builders), `scroll/spline.rs` (Android's spline), `scroll/physics.rs` (`Scroll` and its motions) and `scroll/view.rs` (the view's wiring), for the 500-line limit (D-PROC-07); the glide is in `scroll/glide.rs`.
- The glide does not use `HostFling::start_time_ns()`. A frame's time comes from the ticker's interval, capped at an edge by distance over mean speed: the platform starts 1 to 14 ms after the release (probe P2), so counting from the release would add that delay.
- A report is new when the whole sample differs from the last one used, not only its time: a `Dropped` the core makes carries the previous frame's time.
- `Finished` ends at the larger of the distance shown and the final distance: "never moves back" wins when a frame with no report had moved past the end.
- A first report of 0 holds the content for that frame, as a platform list does; a frame with no report at all moves on at the last speed. So the host sends a report of 0 and the start speed in the frame of the start, it does not skip it (§3.6).
- The host is passed into `Scroll` as a closure at the release and at the throw-back, so `Scroll` holds no signal and no runtime handle; the entry points are `release_with`, `fling_with` and `advance`. A release under `Spline` still asks `HostFling::start`, which answers false and queues nothing.
- The throw-back reuses the limits of the last release, and the speed it hands to a host start is capped at `max_speed`.
- One helper, `Shared::change`, wraps every change to the scroll and stops the host fling whenever the content is no longer gliding.
- The spline path is pinned bit for bit by `the_spline_fallback_matches_its_record` (the plain fling, the fling into an end with its bounce, and the throw-back).
- §10.1's two "at rest" reruns were replaced by an at-rest assertion in each new test (the rerun named there has no scroll view).

Nothing in `framebind-widgets` names Android, `OverScroller` or JNI.

### 3.5 Data flow, end to end

```
Release (outside a frame, in onTouchEvent):
  HostActivity.onTouchEvent(UP) ─► RustBridge.nativeTouch ─► Host::touch ─► App::pointer
    ─► Arena: PanPhase::End with the tracker's velocity ─► scroll view's on_pan handler
    ─► Scroll::release_with(v, Env::fling) ─► HostFling::start(speed, axis)
    ─► Outbox: FlingStart{id, speed dp/s, axis}
  ◄─ wanted = true
  HostActivity.scheduleFrame ─► requestFrame; drainRequests ─► nativeTakeRequest
    ─► Host::take_request ─► ime::encode: REQUEST_FLING_START, [id, speed px/s, axis, 0]
  HostActivity.handleRequest ─► PlatformFlings.start(id, speedPx, axis, releaseNs)   (reads MsClock first: startMs)
    ─► FlingScroller.stop(); FlingScroller.fling(speedPx, horizontal)
    ─► OverScroller.fling(0, 0, 0, speedPx, 0, 0, 0, Int.MAX_VALUE)        (vertical: reads Y)
       or OverScroller.fling(0, 0, speedPx, 0, 0, Int.MAX_VALUE, 0, 0)    (horizontal: reads X)

Each frame:
  Choreographer ─► HostActivity.doFrame(frameTimeNanos)       (animation clock pinned to this frame)
    ─► PlatformFlings.sample(frameTimeNanos, flingOut), while PlatformFlings.active: per fling
         pinned ms not after startMs: the start speed's travel from the Up, or 0 without one (no step, §4.3);
         else step() (computeScrollOffset); travelled = position (+ sub-ms correction, §4.2);
         speed = speed (getCurrVelocity); Finished when step() is false or position == finalPosition
    ─► RustBridge.nativeFlingSamples(host, frameTimeNanos, flingOut, n)   (only when n > 0)
         ─► Host::fling_samples: checks, px → dp ─► App::report_fling per fling
    ─► RustBridge.nativeFrame ─► App::frame (the watchdog counts reports) ─► scroll view's ticker
         ─► HostFling::sample ─► Scroll::advance ─► Scroll::follow ─► Shared::publish (the offset signal)
    ─► scheduleFrame ─► drainRequests (a FlingStop after an edge, a FlingStart after a throw-back)

Stop (a touch, a jump, a page, an edge, the view removed, the background, the density, the watchdog):
  … ─► HostFling::stop (or the core's drop) ─► Outbox: FlingStop{id} ─► drainRequests
    ─► PlatformFlings.stop(id) ─► FlingScroller.stop(): OverScroller.forceFinished(true); the slot is free
```

### 3.6 The Android host

**Rust (`crates/framebind-android`).**

- `ime.rs`: `REQUEST_FLING_START` (7) and `REQUEST_FLING_STOP` (8) **(proposed)**, mirrored in `HostActivity`'s companion as the other `REQUEST_*`. `ime::encode` gains the density as a parameter (`Host::take_request` passes `self.density`) and encodes `FlingStart` as args `[id, speed_px, axis, 0]`, the speed rounded to whole px/s and clamped to `1..=i32::MAX`, the axis `FLING_AXIS_VERTICAL` (0) or `FLING_AXIS_HORIZONTAL` (1). `FlingStop`: `[id, 0, 0, 0]`.
- `Host::fling_config(enabled, min_px, max_px)` **(proposed)**: converts with the density and calls `App::set_fling_config`. Non-positive or out-of-order limits keep the defaults.
- `Host::fling_samples(time_ns, &[f32])` **(proposed)**: four floats per fling, `[id, travelled_px, speed_px_s, state]`, state 0 moving, 1 finished, 2 dropped. Each value is checked: an id that is not a whole number below 2^24, a value that is not finite, a negative distance or speed, or an unknown state drops that one entry. px to dp with the density; then `App::report_fling`. The time is `touch_time`-checked like an event time.
- `Host::config`: when the density changes, `App::drop_host_flings()` (a fling's px would be read at the wrong scale).
- `lib.rs`: two exports **(proposed)**, each in `guarded`, each with a `// SAFETY:` comment like its neighbours:
  - `Java_dev_framebind_host_RustBridge_nativeFlingConfig(host, enabled: jboolean, min_px: jint, max_px: jint) -> jboolean` (wanted).
  - `Java_dev_framebind_host_RustBridge_nativeFlingSamples(host, frame_time_nanos: jlong, data: JFloatArray, count: jint)`: copies at most `4 × MAX_HOST_FLINGS` (32) floats with one array-region read into a stack array (no heap), clamps `count` to the array's length / 4, then `Host::fling_samples`.

**As built (plan task 5, 2026-11-16), where it differs from the list above:** the request kinds and their encoding are in `ime/request.rs` (re-exported by `ime.rs`), the two `Host` methods and `rescale_host_flings` (the density drop, which also converts the limits again) in `host/fling.rs`, and the two exports in `jni_exports/fling.rs`, a module of `lib.rs`'s `jni_exports`, so JNI `unsafe` now also lives in that file. `nativeFlingSamples` also clamps `count` to `MAX_HOST_FLINGS` (8) entries, and reads nothing from a null array. `Host::fling_samples` checks the time against the last frame's time (`touch_time`), not the last touch's. `Host::fling_config` returns true whenever the px limits Kotlin sends differ from the last ones.

**Kotlin (`android/host/src/main/java/dev/framebind/host/`).**

- `FlingScroller`: an interface over the platform scroller, so the bookkeeping is testable with JUnit alone (the `:host` module has no Robolectric, and adding it is a new dependency, AGENTS.md rule 3): `fling(speedPx: Int, horizontal: Boolean)`, `step(): Boolean` (`computeScrollOffset`), `position: Int` and `finalPosition: Int` along the flung axis, `speed: Float` (`getCurrVelocity`), `stop()` (`forceFinished(true)`).
- `OverScrollerFlingScroller(context)`: the real one, `OverScroller(context)`. The sign and the fractional start offset stay in Rust; Kotlin flings forwards from 0 along the request's axis: a vertical fling as the probe (`fling(0, 0, 0, speedPx, 0, 0, 0, Int.MAX_VALUE)`, reading `currY`), a horizontal one along X (`fling(0, 0, speedPx, 0, 0, Int.MAX_VALUE, 0, 0)`, reading `currX`). **Measured (P3, 2026-11-16):** on the test phone the two axes are different curves: at 13,780 px/s `finalY` is 6,386 px (the maker's tuned curve) and `finalX` is 7,756 px (stock Android's spline). The maker tunes vertical flings only, so a horizontal scroll view must use the X axis to glide as that phone's horizontal lists do. (The first version of this design flung along Y for both; the probe corrected it.)
- `PlatformFlings`: up to 8 entries `{ id, scroller, startMs, lastTravelled }`, scrollers pooled (made on first use, reused, force-finished before every fling, never more than 8). `start(id, speedPx, axis)` reads the clock, then flings (so `startMs` is never after the scroller's own start time); an axis that is neither 0 nor 1, an id or speed out of range, or no free slot starts nothing (the core's watchdog drops the fling); `stop(id)`; `stopAll()`; `active`; `sample(frameTimeNanos, out: FloatArray): Int` (§4). The clock is a constructor parameter, a `fun interface MsClock` with a primitive `Long` return so reading it boxes nothing (`AnimationUtils::currentAnimationTimeMillis` in the app, a fake in tests).
- `HostActivity`: holds a `PlatformFlings` (its first scroller is made at the first fling); `applyConfig` calls `nativeFlingConfig(host, true, vc.scaledMinimumFlingVelocity, vc.scaledMaximumFlingVelocity)` after `nativeConfig` (`vc = ViewConfiguration.get(this)`); `handleRequest` maps `REQUEST_FLING_START` (id, speed, axis) and `REQUEST_FLING_STOP` (id) before its early returns; `doFrame` samples and calls `nativeFlingSamples` before `nativeFrame` when `active`; `onDestroy` stops all. A preallocated `FloatArray(32)` carries the samples. Kotlin never asks for a frame for a scroller: frames come from the scroll view's ticker, as for every animation, so a scroller left running by mistake costs nothing at rest and is dropped when it finishes.
- `RustBridge.kt`: the two `external fun`s, with KDoc that states the contract (units, the array layout, when each is called).
- `ManifestCheck`: `HostActivity`'s debuggable-build manifest check, moved to its own file unchanged so `HostActivity.kt` (over the file-length limit, D-PROC-07) does not grow.

### 3.7 What crosses JNI, and when

| Call | Direction | When | Payload |
| --- | --- | --- | --- |
| `nativeFlingConfig` | Kotlin → Rust | `applyConfig` (start, each configuration change) | enabled, min and max fling speed in px/s |
| `nativeTakeRequest` (existing) | Rust → Kotlin, pulled | after every native call (`drainRequests`) | `REQUEST_FLING_START` [id, speed px/s, axis] or `REQUEST_FLING_STOP` [id] |
| `nativeFlingSamples` | Kotlin → Rust | in `doFrame` before `nativeFrame`, only while a scroller runs | frame time; up to 8 × [id, travelled px, speed px/s, state] |

Nothing crosses at rest. During a fling: one extra JNI call per frame.

## 4. Time

### 4.1 Which time a frame's position is for

`App::frame(now_ns)` gets `doFrame`'s `frameTimeNanos` (host contract §3). Inside `doFrame`, Choreographer pins the animation clock: `AnimationUtils.lockAnimationClock(frameTimeNanos / NANOS_PER_MS, …)` before the input callbacks, unlocked after the commit callbacks (AOSP). So `computeScrollOffset` in `doFrame` returns the scroller's position at `floor(frameTimeNanos / 1 ms)`, the same frame time as ours, cut to whole milliseconds. Whether the `frameTimeNanos` a `FrameCallback` receives is the value locked, when Choreographer has re-synced a late frame first, is **to verify** (probe P1); §4.2 makes the design independent of it.

### 4.2 The 1 ms resolution, and the correction

`OverScroller` keeps its start and its "now" in whole ms (`SplineOverScroller.fling` sets `mStartTime = AnimationUtils.currentAnimationTimeMillis()`, AOSP). At 120 Hz the frames are 8.33 ms apart, so the scroller sees steps of 8, 8 and 9 ms in turn. At 4,240 dp/s a frame's step is 35.3 dp by the arithmetic and shows as 33.9 or 38.2 dp; at 8,000 dp/s 66.7 dp shows as 64 or 72 dp. Each position is off the exact curve by up to 1 ms of travel (4.2 dp at 4,240 dp/s, 8 dp at 8,000 dp/s, about 26 px). Every platform list on the phone has this.

**Decided here: correct it, in Kotlin.** In `doFrame`, `PlatformFlings.sample` reads `AnimationUtils.currentAnimationTimeMillis()` once (the pinned ms) and computes `fracNs = frameTimeNanos − pinnedMs × 1,000,000`. When `fracNs` is in `[0, 1,000,000)` it reports `travelled = position + currVelocity × fracNs / 10⁹`, clamped to at most the final position and to at least the last report; otherwise (the clock was not pinned as expected) the position alone. Here the position and the final position are along the flung axis: `currY` and `finalY` for a vertical fling, `currX` and `finalX` for a horizontal one (`FlingScroller.position`, `finalPosition`). That removes the uneven steps for free: the remaining error is the speed's change within 1 ms (under 0.01 px). It does not change the distance (the final report is the final position) or the duration. It makes our fling smoother than a platform list at high speed, which is "the same as native, or better" (D-PERF-02). The start's own sub-ms offset is a constant shift of the whole curve and is not visible.

Positions are whole px (`getCurrY` and `getCurrX` are `int`s) and the start speed is a whole px/s (`fling` takes `int`s): 1 px is 0.31 dp at density 3.25, as on every platform list.

### 4.3 The first frame after the release

Today the fling counts from the `Up`'s event time: `Ticker::start` in a pointer handler counts from the dispatch time (`animation.rs`: `dispatch_ns`). The platform scroller cannot be given a start time (no public method sets it), so it counts from the moment Kotlin calls `fling`: right after `nativeTouch` returns for that `Up`, in the same `onTouchEvent`. The gap from the event's time to that moment is the input delivery delay (**to verify**, probe P2; expected a few ms). Platform lists count from the same point: `RecyclerView` and `ListView` call `fling` from their `onTouchEvent` too (**to verify**: not read in their source today). The distance does not change; the curve starts a few ms later than today's. Whether the `Up` reaches `onTouchEvent` inside a Choreographer frame (then the start is that frame's pinned time) is also probe P2; either way the start is never after the first `doFrame` that samples it.

A frame whose pinned ms is not after `startMs` reports `travelled` 0 and the start speed without calling `computeScrollOffset`. Reason: AOSP's `SplineOverScroller.update` has no guard for a negative elapsed time; its spline index would go negative (inference from the source). This keeps the call away from that case on every maker's build.

**Amended 2026-11-20: the fling counts from the `Up`'s event time.** The rule above made a frame report 0 when the `Up` was handled after a vsync's time but before its frame callback (the clock, locked by Choreographer, then reads the start's ms: `AnimationUtils.currentAnimationTimeMillis` returns the larger of the vsync ms and the last unlocked read). The content held still for that frame, `App::frame` drew nothing, and after a drag paced at two refreshes the screen showed three refreshes between frames (set b and set c of the release baselines). The platform's own list has the same gap: `AbsListView.FlingRunnable.start` calls `OverScroller.fling`, which takes its start from the same clock when the `Up` is handled, and the first `run` in that frame finds an elapsed time of 0, a delta of 0 and nothing to draw (Android 36 sources); the twin shows the slow frame in 2 of 5 runs. Now `Host::take_request` sends, with a fling start taken after an `Up` and before the next frame, that `Up`'s time, checked against the last frame's time (`fling_release_time`: at most 100 ms before it, 500 ms after it); `PlatformFlings.start` uses it when it is 0 to 50 ms before `startMs` (`MAX_START_LEAD_NS`). A frame not after `startMs` then reports the start speed's travel from the `Up` to the frame time, and every later report adds the speed times that lead. The scroller is still never stepped before its start, and the reports stay capped at its final position, so the distance does not change. A 0 report still holds the content (`a_first_report_of_zero_and_a_repeated_final_position`); it now comes only without a usable `Up` time. A fling started in a frame (the throw-back, §4.4) has no `Up` time and starts as before.

### 4.4 A fling started inside a frame, and frames with no report

The bounce's throw-back starts a fling inside `App::frame`. `drainRequests` runs after `nativeFrame` in the same `doFrame`, so the scroller starts at this frame's pinned ms and the first report comes with the next frame. Two other frames carry no report: `handOver` (`surfaceRedrawNeeded`, which calls `nativeFrame` with `System.nanoTime()`) and `Host::foreground(false)` (which draws one frame at the last frame's time).

In a frame with no new report, the scroll view moves on from the last report (or the start) at the last known speed for the frame's time, and the next report is never allowed to move it back (`travelled` only grows). The error is the speed's decay over one frame (under 2% of a frame's step at 120 Hz). Holding still for that frame instead would show a visible hitch at the start of a throw-back.

### 4.5 A late frame

The scroller is a function of time: a frame that comes 50 ms late shows the position 50 ms on, a jump, as a platform list does. Today's ticker caps a step at 64 ms (`MAX_STEP_NS`), so a stalled frame makes today's fling lag and run longer. **Decided here: follow the platform** (there is no way to ask the scroller for an earlier time). The spline fallback keeps the cap. This changes three sentences that say time comes only from frames and events: the `scroll.rs` module doc, architecture §8 ("Time comes only from frame and event times") and the testing guide §1 ("There is no wall clock"); each gains "except a host-run fling, which follows the platform's clock". In tests there is still no wall clock: reports are fake.

## 5. Life cycle

| Case | What happens | Why |
| --- | --- | --- |
| Touch down during a fling | `Scroll::down` stops it, the content stays where it shows, the touch does not tap (as today). `FlingStop` → `forceFinished(true)`. | `forceFinished` keeps the scroller's position; `abortAnimation` jumps it to `finalY` (AOSP: `finish()` sets the position to the final one; **to verify**). We never read a stopped scroller anyway: the content stays at the last position shown. `RecyclerView` stops its fling on `ACTION_DOWN` the same way (**to verify**: not read in its source today). |
| A new fling during a fling | Cannot happen without a touch, which stops the first. The new release starts a new fling from 0 at the new speed. No flywheel. | `OverScroller`'s flywheel adds the old speed only when `fling` is called on an unfinished scroller (`if (mFlywheel && !isFinished())`, AOSP); ours is always finished or new. `AbsListView` (the twin's `ListView`) keeps a fling alive for a short window after a touch to allow it; `RecyclerView`, `ScrollView` and Compose's lists do not (**to verify**: not read in their source today). Decision 1. |
| Outside write of the offset, caret reveal, accessibility page | Jump, stop the fling (`FlingStop`), as today. | Unchanged behaviour. |
| Content or viewport resized mid-fling | In range: the fling goes on. Out of the new range: clamped, stopped, as today (`set_sizes`). The edge check (§6) uses the new range from the next frame. | Unchanged. |
| The scroll view removed mid-fling | Its scope disposes the `HostFling`, which queues `FlingStop`. | No orphaned scroller. A scroller that misses its stop still ends by itself and costs no frame (§3.6). |
| Several scroll views flinging | One slot each, up to 8; each reports independently in the same `nativeFlingSamples` call. A ninth falls back to the spline. | Bounded memory; nothing lost. |
| Nested scroll views (a strip in a list) | Only the innermost pan that claims flings (`Arena`, architecture §9). A strip and its list can fling at once after two gestures: two slots. | Unchanged arena. |
| Horizontal scroll view | The same path along x; the request carries the axis and Kotlin flings along X (the platform's curve differs by axis on the test phone, P3). | §3.6. |
| The text field's own scrolling | Unaffected: no fling. | §2.2. |
| The app goes to the background | `App::set_foreground(false)` drops every host fling (they end where they show; `FlingStop` for each, drained after `nativeForeground`). On return nothing jumps. | Today's ticker effectively pauses in the background (no frames, then a step of at most 64 ms). A platform scroller would run on in real time and jump to its end on return. Stopping matches what users see today and needs no frames while stopped. |
| The surface goes without `onStop` (multi-window) | No frames, so no reports; the scrollers run on. On the next frame the reports jump to where the scrollers are (or finished). | As a platform list. Rare. |
| The density changes mid-fling | `Host::config` drops host flings. | A report's px would be converted at the wrong scale. |
| Config change while flinging (`FlingCurve` switched) | A running fling finishes on its curve; the next release reads the new config. | Simplest; never seen in practice. |

## 6. Edges

Today an edge crossing hands the fling's exact speed at the crossing to the overscroll spring (`Scroll::step_fling` with `spline_time_at`). With the platform's scroller, two choices:

| | Run it unbounded and detect the crossing ourselves | Give the scroller bounds and use its edge behaviour |
| --- | --- | --- |
| How | `fling(…, 0, Int.MAX_VALUE)`; the scroll view checks each report against `0..=max`. | `fling(…, minY, maxY, 0, overY)`: the scroller stops at the bound (or overshoots by `overY` and springs back with its own curve). |
| What the content does | Our bounce: the speed at the crossing goes to the `SpringConfig::SNAPPY` spring, at most 25% of the viewport past the edge, as today and as a drag's overscroll. | Stops dead at the edge, or the scroller's own overfling and spring-back, which no current platform list shows (they show the edge effect). |
| Range changes mid-fling | Read every frame. | The bounds are fixed at the start; a list that grows would need a restart. |
| Proven by the probe | Yes: the probe flung with bounds `0..Int.MAX_VALUE`. | No. |

**Recommended and decided here: run it unbounded.** At the first report past an edge, with the previous report `(d0, v0, t0)` and this one `(d1, v1, t1)` (for the first report, `d0 = 0`, `v0` the start speed, `t0` the start time), the crossing is placed by linear interpolation: `f = (distance to the edge − d0) / (d1 − d0)`, the speed there `v0 + f × (v1 − v0)`, and the time left `(1 − f) × (t1 − t0)`. The content goes to the edge, the spring takes that speed (`Scroll::settle`, which caps an outward speed so the bounce stays within the cap) and steps the time left, and the host fling stops. Over one 8.3 ms frame the speed changes by under 2% (the decay is 2.15 per second here), so the interpolated speed is within that of the exact one. The bounce's throw-back into the content starts a new host fling (§4.4).

What a user sees at an edge: the list overshoots and springs back, as today. Android 12 and later stretch the content instead (`EdgeEffect`'s stretch). That difference is out of scope for this work (§2.2), and the device proof keeps its flings away from the ends (twin spec §5.2 row 21).

## 7. The release velocity and the speed limits

### 7.1 The release velocity

The framework's tracker (`crates/framebind-core/src/gesture/velocity.rs`: `VelocityTracker`) fits a straight line to the last 100 ms of samples (at most 64) and gives no velocity when the newest sample is more than 40 ms older than the `Up`. Android's `VelocityTracker` for touch x and y fits a quadratic over its last 100 ms by default (AOSP's `VelocityTracker.cpp` default strategy "lsq2"; **to verify** for Android 16) and reads the slope at the newest sample.

- **A constant-speed swipe** (what `adb shell input swipe` sends): both give the swipe's speed. Measured: the gallery's 2,353 dp matches the spline for exactly 4,240 dp/s within 1.5%, and the probe's `finalY` for 4,240 dp/s (1,965 dp) is within 1.1% of the twin's 1,944 dp; at 2,120 dp/s, 979 dp against the twin's 950 dp (3%). So for scripted swipes our tracker is good enough for the proof's 5% tolerance (inference: the 1–3% may be the twin's tracker reading a little lower).
- **A real finger** speeds up or slows down at the lift. A line over 100 ms gives the mean speed of the window, about 50 ms before the lift; a quadratic gives the speed at the lift. A finger that accelerates into the lift (the usual flick) gets a lower speed from ours, so the same gesture would fling shorter in our app than in a platform list (inference; not measured: scripted input cannot show it).

**Recommended: keep our tracker in this work; take the platform's in a follow-up of its own** (decision 2). Reasons: it changes the feel of every pan release (swipe-to-dismiss, the gestures card), not just flings; it needs real-finger recordings to prove (`adb shell getevent` recorded once and replayed into both apps with `sendevent` would give identical real-finger input; not designed here); and it is independent of this design. The follow-up would have Kotlin feed every `MotionEvent` to a platform `VelocityTracker` and send its velocity with the `Up`.

### 7.2 Minimum and maximum fling speed

**Decided here: from `ViewConfiguration`, through the host.** The probe read `scaledMinimumFlingVelocity` 163 px/s (50 dp/s at 3.25) and `scaledMaximumFlingVelocity` 26,000 px/s (8,000 dp/s) on this phone. Today's constants are 20 and 8,000 dp/s. Platform lists use these two values (`RecyclerView` and `ListView` read them; **to verify**: not read in their source today), and a maker may tune them like the scroller, so the Android host sends them with `nativeFlingConfig`. A release between 20 and 50 dp/s, which flings today, will not fling on this phone, as in its own lists. The defaults stay 20 and 8,000 for tests and other hosts.

## 8. The framework's rules

### 8.1 Rules that bind the change

| Rule | How this design keeps it |
| --- | --- |
| Zero UI-thread heap operations per steady frame (D-PERF-04) | A fling frame is not a steady frame (it writes the offset signal, which allocates today, architecture §8). What is new adds nothing: `nativeFlingSamples` reads the array into a stack buffer, `Host::fling_samples` and `App::report_fling` write into fixed slots, `HostFling::sample` copies a value. A host test pins that a host-fling frame does no more UI-thread heap operations than a spline-fling frame, and that `Host::fling_samples` alone does none (§10.1). On the Kotlin side: one preallocated `FloatArray`, pooled scrollers, no boxing in `sample` (inspected in review; the JVM side is not counted by the Rust allocator). A fling start allocates (the request queue), as a key or a copy does today. |
| No frame at rest (D-ANIM-01) | Frames come only from the scroll view's ticker, which stops at `Finished`, `Dropped`, a stop or an edge hand-over. Kotlin never posts a frame for a scroller, and calls nothing when no scroller runs. The watchdog ends a fling the host stopped answering. Tests: the existing `idle_after_settle_wants_no_frames` with host flings on, and a new test that a finished host fling wants no frame and leaves no deadline. |
| No logging | No new log line on either side. Kotlin never logs. A dropped report entry is ignored silently: it carries no user data, and a broken host shows as a fling that stops (the watchdog). |
| `unsafe` only where it lives | The two new exports in `crates/framebind-android/src/lib.rs`, each with a `// SAFETY:` comment like `nativeFrame`'s. Nothing in the `forbid(unsafe_code)` crates. |
| Public API recorded and documented | `framebind-core` gains `FlingConfig` (with `new` and `checked`), `FlingCurve`, `FlingAxis`, `FlingState`, `FlingSample` (with `new`), `FlingId` (with `new` and `get`), `HostFling` (with `start_time_ns`), `host_fling`, `MAX_HOST_FLINGS`, `Env::fling`, `App::set_fling_config`, `App::report_fling`, `App::drop_host_flings`, and two `PlatformRequest` variants: `docs/public-api/framebind-core.txt` regenerated, every item with a doc comment. `framebind-widgets`' public API does not change. |
| Building the config | `FlingConfig::new(FlingCurve::Host, min, max)` in the host: the struct is `#[non_exhaustive]` (the house pattern), so another crate cannot use struct-update syntax on it. |

### 8.2 The frames of a fling's tail

The call of `computeScrollOffset` that ends a fling still returns true, with the position at `finalY`; only the next returns false (§1, read on vertical flings). Kotlin reports `Finished` as soon as the position along the flung axis is the final position (`finalY` for a vertical fling, `finalX` for a horizontal one), so the scroll view stops drawing in the frame the content stops, not one frame later.

Below 1 px per frame (under 120 px/s at 120 Hz, the last 0.4 s or so of a fling here) a platform list draws a frame only when its whole-px position changes, while the scroll view draws every frame (a running ticker always draws its frame, and with the sub-ms correction the offset changes a fraction of a px each frame). Today's spline fling does the same, so this is not new, but the platform fling's tail is longer. Estimated from the probe (inference): about 55 frames of the tail against about 42 that change a whole px, some 13 extra frames in about 320. The device proof counts frames per fling for both apps (§10.3). If ours reads behind the twin's, AGENTS.md rule 17 makes it an open defect: plan task 9 then rounds a fling's shown offset to whole device px below 1 px per frame and lets the scroll view's ticker draw only when it wrote the offset (a core change to `Ticker`, designed in that task). Measured on 2026-11-17 ([results](../../benchmarks/results/android/2026-11-17-platform-fling.md)): the extra tail frames did not show: in ten flings in 30 s the gallery presents 3,198 frames against the twin's 3,227 (the three runs do not overlap), and after one release 277, 316 and 337 against 279, 319 and 341 (medians of three runs, a gap inside the release's placement), so task 9 did not run.

### 8.3 The cost of the per-frame host call

Per frame while flinging: in Kotlin, `computeScrollOffset` and three reads per scroller and a few float operations; one JNI call with one array-region copy of at most 32 floats; in Rust, at most 8 checked entries. The order of a microsecond in all (inference; not measured). `ui_avg_us` times `Host::frame` only, so it does not see the Kotlin part: the device proof reads CPU per presented frame from `/proc/<pid>/stat` as well (`compare.sh`, twin spec §5.4).

## 9. Other hosts

**iOS (outline).** UIKit has no public object that runs `UIScrollView`'s deceleration headless; the deceleration is a documented rate, `UIScrollView.DecelerationRate.normal` (0.998 per ms; iOS spec §5.6). So the iOS host takes the other shape of §3.2: it sets `FlingConfig { curve: FlingCurve::Decay { per_ms: 0.998 } … }` (a new variant, proposed in the iOS milestone, run in tree in `scroll.rs` next to the spline) and never receives a fling request. If a later iOS release adds a headless scroller, or the iOS host embeds a hidden `UIScrollView` to borrow its physics, it would use `FlingCurve::Host` and this spec's protocol unchanged.

**Desktop (one line).** Desktop platforms send their own momentum as scroll events (a trackpad's momentum phase), so a desktop host feeds those as input and sets no fling curve; a touch screen on desktop uses the in-tree spline.

## 10. Proof

### 10.1 Unit tests on the development machine

`framebind-core` (`src/fling/tests.rs`):
- `host_fling_needs_the_host_curve`: `start` is false under the default config, true under `FlingCurve::Host`, and queues `FlingStart` with the speed.
- `reports_reach_the_running_fling_only`: a report for a stopped fling, or for an older generation of the same slot, is ignored; `travelled` never decreases.
- `stop_queues_a_stop_once`; `the_scope_going_stops_its_fling`.
- `a_ninth_fling_falls_back`: 8 running, the ninth `start` is false.
- `a_silent_host_drops_the_fling_after_three_frames`, with a `FlingStop` queued and no frame wanted after.
- `the_background_drops_host_flings`; `drop_host_flings_stops_every_one`.
- `set_fling_config_writes_only_a_change`.

`framebind-widgets` (as built: `src/scroll/view/tests.rs` and `src/scroll/view/tests/glide.rs`), with a fake host: the test sets `FlingCurve::Host`, takes `FlingStart` from `App::take_requests`, and before each `App::frame` reports positions from a fake curve (exponential decay at 2.15 per second, `finalY = 0.46 × v`, so the numbers look like this phone's):
- `the_spline_fallback_matches_its_record`: a fixed flick, the offsets of every frame pinned from today's code before any change (a pinned value, testing guide §9); it must pass on today's code and after.
- `a_host_fling_follows_the_reports`: offset = start + reported distance, in both directions, vertical and horizontal; the queued `FlingStart` carries the scroll view's axis.
- `a_host_fling_ends_on_finished_and_wants_no_frame`.
- `a_host_fling_with_no_report_moves_on_at_its_speed` (the throw-back case and a frame with no report), never moving back.
- `touch_stops_a_host_fling_without_tap` (as `touch_stops_fling_without_tap`), with `FlingStop` queued.
- `jump_page_and_reveal_stop_a_host_fling` (as `external_offset_mid_fling_jumps_and_stops` and `scroll_page_stops_a_fling`).
- `content_shrinking_mid_host_fling` (as `content_shrinking_mid_fling_and_mid_bounce`).
- `host_fling_hands_its_speed_to_edge_spring`: the crossing placed by interpolation between two reports; the spring's start speed within 1% of the fake curve's exact speed there; `FlingStop` queued.
- `the_throw_back_starts_a_host_fling`.
- `dropped_stops_where_shown`.
- `the_limits_come_from_the_config`: 30 dp/s flings under the default and not under a config with 50; 9,000 dp/s is capped at the config's maximum.
- `idle_after_settle_wants_no_frames` and `the_widgets_ask_for_nothing_at_rest` rerun with host flings on.

`framebind-android` (as built: `src/host/tests/fling.rs`):
- `fling_requests_encode_in_px`: `FlingStart` at 4,240 dp/s and density 3.25 encodes as 13,780 px/s with its axis; `FlingStop` as its id.
- `fling_samples_reach_the_app_in_dp`, and `bad_fling_samples_are_ignored` (NaN, negative, an id over 2^24, an unknown state, a count longer than the array).
- `the_density_changing_drops_host_flings`; `going_to_the_background_drops_host_flings`.
- `fling_samples_touch_no_heap` (the step-pinning method, testing guide §5), and `a_host_fling_frame_costs_no_more_heap_than_a_spline_fling_frame`.
- The existing host tests keep the spline (no `nativeFlingConfig` in them) and pass unchanged.

Kotlin (`android/host/src/test/java/dev/framebind/host/PlatformFlingsTest.kt`, JUnit 4 with a fake `FlingScroller` and a fake clock):
- a start flings the fake with the speed and records `startMs` before the fling; a horizontal start flings along X; a bad axis, id or speed starts nothing;
- a frame not after `startMs` reports 0 and the start speed without stepping the scroller when no `Up` time came with the start; with one, the start speed's travel from the `Up` (2026-11-20), and the lead added to every later report;
- the sub-ms correction: `travelled = position + speed × frac`, clamped to `finalPosition` and never below the last report; no correction when the pinned ms is not within 1 ms of the frame time;
- `Finished` at `position == finalPosition` even while `step()` is true, and the entry freed;
- stop, stop of an unknown id, `stopAll`; at most 8 entries; scrollers reused, not remade;
- the array layout matches `Host::fling_samples` (the same four-float layout written down once in `RustBridge`'s KDoc and asserted on both sides).

### 10.2 Probes before code relies on them (plan task 1)

| # | What | How (a throwaway probe app, not kept, as the probe of 2026-11-16) |
| --- | --- | --- |
| P1 | Inside `doFrame`, `AnimationUtils.currentAnimationTimeMillis()` equals `frameTimeNanos / 1,000,000` | log both for 200 frames of a running animation, count mismatches |
| P2 | Where the `Up` is handled: inside a frame or not, and the delay from `getEventTimeNanos` to `onTouchEvent` | in `onTouchEvent(UP)`: event time, `SystemClock.uptimeMillis()`, `currentAnimationTimeMillis()`, 20 swipes |
| P3 | `forceFinished(true)` keeps `currY`; `getCurrVelocity()` is never negative; a pooled scroller flung after `forceFinished` gives the same `finalY` and curve as a new one; X and Y give the same curve | fling, read, compare |
| P4 | `computeScrollOffset` on the start's own ms returns true and does not move; read every frame, the last call that returns true has `currY == finalY`, and the next returns false (the real end of the fling, §1) | read at once after `fling`; then in a `FrameCallback` every frame to the end |
| P5 | The twin's `ListView` fling with scrollbars off: last frame after the release at 2,120, 4,240 and 6,360 dp/s | `compare.sh`'s frame polls, as the first readings |

A probe that disagrees with the design stops the plan at that point; the design changes before code is written against it.

**Results (2026-11-16, the test phone; a temporary probe in the twin, removed afterwards):**

| # | Result | Effect on the design |
| --- | --- | --- |
| P1 | 199 of 200 frames: the animation clock equals the frame's time in whole ms. The one mismatch (8 ms) was a late frame. With nothing drawn, frame callbacks came at 60 Hz, the panel's resting rate. | As designed. Nothing may assume a fixed frame interval. |
| P2 | 21 injected swipes: the `Up` is handled 1.1 to 13.8 ms after its event time (median 1.6 ms), outside a frame callback (the animation clock is not pinned then). A real finger's events are batched to frames and were not probed. | As designed (§4.3): the first report belongs to the first frame after the release. |
| P3 | `forceFinished(true)` keeps `currY` (3,133 before and after); `computeScrollOffset()` then returns false. A reused scroller gives the same `finalY` and the same trace as a new one, sample for sample. `getCurrVelocity()` was never negative. **X and Y are different curves:** `finalX` 7,756 px against `finalY` 6,386 px at 13,780 px/s. | The axis is part of the start request (§3.3, §3.6). Pooling scrollers is safe. |
| P4 | The first read right after `fling` returns true with a small position (23 px). The call where the time runs out returns true with `currY == finalY` and `isFinished()` already true; the next call returns false. At 13,780 px/s that call came 2.59 s after the start; the speed stops near 51 px/s, it does not reach 0. | As designed: "finished" is reported when the position reaches `finalY`. |
| P5 | The twin's `ListView` without scrollbars: 212 dp in 0.1 s flings 982 dp, last frame 2.32 s after the release; 424 dp: 1,974 dp, 2.63 s; 636 dp: 2,906 dp, 2.83 s. No gap over 100 ms inside a fling. | Confirms §1's inference: the 3.3 s and 2.97 s of the first readings included the scrollbar's fade. These are the numbers task 7 compares against. |

### 10.3 The device proof (plan task 7)

Only when the maintainer says the phone is free; every input after the focus check (AGENTS.md rule 16).

1. **Fling distance and duration.** One fling in the gallery and one in the native twin (`benchmarks/android-views`, with its review fixes: no scrollbars) at three release speeds: 212, 424 and 636 dp in 100 ms (2,120, 4,240 and 6,360 dp/s; `adb shell input swipe` along the List page's middle, as the first readings did). The scroll position is read from the screen's row labels before and after ("Row n" in both apps, 72 dp rows: the offset is n × 72 dp minus the row's top from the dump's bounds, divided by the density), outside any measured window; the fling distance is the change less the swipe's own length. The last frame's time after the release comes from `dumpsys SurfaceFlinger --latency` polls and the input clock (twin spec §5.4). Three runs a side, interleaved. **Pass:** at each speed, the gallery's median fling distance within 5% of the twin's, and its last frame within 100 ms of the twin's. Recorded beside the scroller probe's `finalY` for the same speeds.
2. **The budget** (AGENTS.md "Verify", debug APK, `scripts/measure.sh debug`): List fling at `frames=120`, `ui_avg_us` under 1,000; settled memory within 3 MB of 102 MB PSS and 82 MB GPU memory.
3. **CPU and frames against the twin** (`scripts/compare.sh run page:list --apps gallery,twin`): CPU per presented frame, frames per fling (the tail, §8.2), and frames dropped. The gallery's CPU over the 30 s window will rise against the first readings because its flings now last as long as the twin's: compare per presented frame (twin spec §5.4).
4. **The look:** a fling up and down, a fling into each end (the bounce), a touch during a fling, a horizontal strip, an accessibility page during a fling; by eye, no hitch at the start or at the end.

Release-build comparisons follow R-DX-7's method once release baselines exist; these are debug readings like the budget's.

**Results (2026-11-17, debug builds, [results file](../../benchmarks/results/android/2026-11-17-platform-fling.md)):**

1. **Fling distance and duration: pass.** Medians of three runs, gallery against twin: 212 dp swipe 959.6 against 969.6 dp, last frame 2,310 against 2,318 ms after the release; 424 dp, 1,931.0 against 1,917.3 dp, 2,635 against 2,645 ms; 636 dp, 2,900.0 against 2,939.7 dp, 2,806 against 2,830 ms. Within 1.4% and 24 ms at every speed, each release placed within 30 to 40 ms.
2. **The budget: pass.** `frames=120`, `ui_avg_us` 501 to 946; settled 102.5 MB PSS and 82.4 MiB GPU memory.
3. **CPU and frames against the twin: pass.** Ten flings in 30 s: 3,198 frames against 3,227, no dropped frames on either side, CPU per presented frame 6.18 ms against 8.64 ms; frames per fling do not read behind the twin's, so plan task 9 did not run.
4. **The look: not done by eye.** Scripted only: a fling into the top end returns to the start position, a touch during a fling stops it without a tap, no crash. Not checked: a fling into the bottom end, a horizontal strip (the X-axis path has run only in unit tests), an accessibility page during a fling, a real finger's release. The maintainer's look is to do.

**A `compare.sh` scenario: recommended, later, by the script's owner.** The check above is worth repeating on every phone and every change to scrolling. The script is being changed by another piece of work, so this plan does not edit it; the proof is run by hand with its existing pieces, and the scenario to add is named here: `fling` (proposed): for each app and each of the three swipes, open the List page, read the first row label and its bounds from a dump, swipe (focus check first), poll `--latency` until quiet, read the label and bounds again; raw columns `swipe_dp`, `swipe_ms`, `offset_before_dp`, `offset_after_dp`, `fling_dp`, `last_frame_after_up_ms`, `frames`; `summarise` gives the median fling distance and duration per app and speed and a "level" verdict within 5% and 100 ms of the twin. Its parser (row label and bounds to an offset) gets a `compare-test.sh` case from a recorded dump. Decision 3.

## 11. Risks and open questions

| Risk or question | Effect | Handling |
| --- | --- | --- |
| A maker changes `OverScroller` so that a negative or zero elapsed time, or a reused scroller, behaves differently | A wrong first frame, or an exception in `doFrame` | Kotlin never steps a scroller before its start ms (§4.3); P3 and P4; pooled scrollers are force-finished before reuse |
| The `Up` is handled late (long input delay) | The fling starts later than today's | Platform lists have the same start; P2 measures it |
| `frameTimeNanos` and the pinned ms disagree after a re-sync | The sub-ms correction would be wrong | The correction applies only within 1 ms (§4.2); P1 |
| The release speed from our tracker differs from the platform's for real fingers | Flings shorter (or longer) than native for the same gesture | Decision 2; the scripted proof cannot see it |
| Frames in the tail | About 13 extra frames per fling against the twin (estimate) | §8.2; plan task 9 if the proof reads behind. Measured 2026-11-17: frames per fling do not read behind the twin's (3,198 against 3,227 frames in ten flings); task 9 did not run |
| A Kotlin bug leaves a scroller unreported | A fling that stops after three frames | The watchdog; Kotlin tests |
| A host fling and a late frame | A visible jump after a stall | As native (§4.5) |
| `FlingCurve::Host` on a host without the Kotlin side (an outside host built on `framebind-android`) | Flings stop after three frames | `nativeFlingConfig` is called only by `HostActivity`; an app that subclasses it gets the whole path |
| The JNI call's cost is not seen by `ui_avg_us` | A cost hidden from the budget line | CPU per presented frame in the proof (§10.3) |
| The edge effect differs from the platform's stretch | A visible difference at the ends | Out of scope (§2.2); recorded in the twin's fairness table (row 21) |

Open questions the probes answer: P1 to P5. Not answered here: how other makers tune `OverScroller` and the two `ViewConfiguration` speeds (this design runs whatever they ship; it is checked on one phone).

## 12. Decisions for the maintainer

Decided in this spec without the maintainer, each with its reason in the section named: option (a) (§3.1); the core abstraction and the fallback (§3.2); new `PlatformRequest` variants (§3.3); the watchdog of three frames (§3.3); the sub-ms correction (§4.2); following the platform's clock on late frames (§4.5); stopping flings in the background (§5); the edges run unbounded with our bounce (§6); the speed limits from `ViewConfiguration` (§7.2); the finish at `finalY` (§8.2).

1. **The flywheel.** The twin's `ListView` (an `AbsListView`) adds a second fling's speed to a running one when the user flings again within its flywheel window; `RecyclerView`, `ScrollView` and Compose's lists stop the fling on touch and start afresh, as the scroll view does today. **Recommended: no flywheel now.** It is not part of `OverScroller`'s curve, the modern platform lists do not do it, and the proof's single flings do not touch it. It can be added later in the scroll view alone (keep the fling running for a short window after a touch, as `AbsListView` does) if the maintainer wants repeated flings to speed up.
2. **The platform's release velocity.** **Recommended: a follow-up of its own**, after this work, with real-finger input replayed into both apps as its proof (§7.1). This work keeps the framework's tracker.
3. **A `fling` scenario in `scripts/compare.sh`.** **Recommended: yes, added by the script's owner after this work lands**, as named in §10.3; the proof of this work is run by hand meanwhile.

## 13. Sources

Checked on 2026-11-16.

- AOSP `OverScroller.java`, `main` (the flywheel condition in `fling`; `abortAnimation` calls `finish()`, `forceFinished` sets only the finished flag; `getCurrVelocity` is `Math.hypot` of the two axes; `SplineOverScroller.fling` sets `mStartTime = AnimationUtils.currentAnimationTimeMillis()`; `update` returns `mDuration > 0` at an elapsed time of 0 and has no guard for a negative one): <https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/java/android/widget/OverScroller.java>
- AOSP `Choreographer.java`, `main` (`doFrame` calls `AnimationUtils.lockAnimationClock(frameTimeNanos / TimeUtils.NANOS_PER_MS, …)` before the input callbacks and unlocks after the commit callbacks; a late frame can re-sync `frameTimeNanos` first): <https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/java/android/view/Choreographer.java>
- `android.widget.OverScroller` and `android.view.ViewConfiguration` references (the public methods named in §3.6 and §7.2): <https://developer.android.com/reference/android/widget/OverScroller>, <https://developer.android.com/reference/android/view/ViewConfiguration>
- The test phone, 2026-11-16: the scroller probe (`fling(0, 0, 0, v, 0, 0, 0, Int.MAX_VALUE)`, `computeScrollOffset` every 100 ms, at 3,000, 6,890, 13,780 and 26,000 px/s; `ViewConfiguration` read the same run) and the first readings against the twin ([`../../benchmarks/results/android/2026-11-16-first-readings.md`](../../benchmarks/results/android/2026-11-16-first-readings.md), "One fling, distance and duration").
- iOS: [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) §5.6 and its sources.
