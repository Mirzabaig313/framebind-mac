# A frame-rate hint for the display (design)

**Date:** 2026-11-16 (revised the same day with the first phone probes, §8)
**Status:** design, not approved, not built. Moved later by the maintainer on 2026-11-16 (roadmap phase 3, with the rest of Android v1; D-ANIM-05): the decisions of §11 are not taken. Roadmap item R-CORE-1 (roadmap 11 in [`2026-11-13-components-plugins-future.md`](2026-11-13-components-plugins-future.md); D-ANIM-05).
**Surfaces:** `framebind-core` (a new reported value), `framebind-widgets` (the progress indicators declare their step rate), `framebind-android` and the Kotlin host (pass the value to Android). iOS in outline only.
**Read first:** [`../architecture.md`](../architecture.md) §8 (frame scheduling), [`../host-contract.md`](../host-contract.md) §3, D-ANIM-04 and D-ANIM-05 in [`../decisions.md`](../decisions.md), and "Task 8: proof on the phone (2026-11-15)" in [`../plans/2026-11-14-p2-component-foundations.md`](../plans/2026-11-14-p2-component-foundations.md).

Paths are relative to `framebind/`. Names marked **(proposed)** do not exist; every other code name was checked with `grep` on 2026-11-16. **Measured** means read on the test phone on 2026-11-16 (§8.1). A statement marked **(to verify)** is neither documented nor measured; a remaining probe (§8.2) or the plan checks it before code relies on it. **(inference)** marks a reading of the measurements that no source confirms. The pages used are listed at the end. The maintainer's decisions are in §11, each with a recommendation.

## 1. Why

P2 made stepped animations ask for a frame only when their picture changes (`Ticker::sleep`, D-ANIM-04). On the test phone that cut a showing spinner from 516 to 66 CPU ticks in 10 s. But the panel did not slow down with it.

The test phone (Xiaomi 2511FPC34I, 1268 × 2756, Android 16, API 36) has four fixed display modes, 30, 60, 90 and 120 Hz (`vrrConfig=N/A`: no variable refresh). Measured on 2026-11-16 with no hint:

| State | Panel mode (measured) |
| --- | --- |
| At rest, nothing drawn | **60 Hz**, about a second after the last frame (SurfaceFlinger's idle timer: `interval=1100 ms, controller=Platform`) |
| List fling | 120 Hz; the fling really presents 120 frames a second (§8.1) |
| Spinner showing (8 frames a second) | **120 Hz** |
| Indeterminate bar sweeping (32 frames a second) | **120 Hz** |
| A few seconds after the spinner or bar stops | back to 60 Hz |

An earlier note (2026-11-15) said the panel "stayed at 120 Hz at rest". That was wrong, or read while something still drew: the panel drops to 60 Hz at rest by itself. What holds is the part that matters here: **while a stepped animation shows, the panel runs at 120 Hz**, for a picture that changes 8 or 32 times a second. The likely reason: any frame resets the 1.1 s idle timer, and the spinner draws every 125 ms (inference).

The CPU figures from Task 8 (debug APK, 10 s):

| Measured on 2026-11-15 | CPU ticks in 10 s | Frames a second |
| --- | --- | --- |
| Spinner, one step per vsync (before P2's fix) | 516 | 120 |
| Spinner, `Ticker::sleep` | 66 | 8 |
| Indeterminate bar at 30 a second | 240 | 30 |
| Indeterminate bar at 32 a second (`SWEEP_FPS`) | 241 | 32 |
| Indeterminate bar, battery saver on (`SLOW_SWEEP_FPS`) | 87 | 16 |
| Home screen at rest | 0 (0–1 in 20 s) | 0 |

The CPU side is done. What is left is the panel while a loading indicator shows. The fix is to tell Android the rate the picture really changes at.

## 2. Goal and non-goals

### 2.1 Goal, in measurable terms

1. While only a stepped animation moves (the spinner, the indeterminate bar), the display's **active mode** drops below 120 Hz on the test phone, read from the system (§8, §9). **Measured reachable: 60 Hz**, with a `FIXED_SOURCE` vote of a rate in the 30 family (§5.3). No vote reached the 30 Hz mode.
2. The full rate is requested inside the main-thread turn that handles a `Down`, before the frame that `Down` asks for. The panel itself switches a little later (§4.5); the time from a `Down` to its first frame is measured against a bound (§9.1).
3. A short animation causes no mode switch: a lower rate is requested only after it has held for a set time (1 s proposed, §4.4).
4. The hint costs nothing per frame. No heap operation, no new JNI crossing, no extra frame and no extra deadline. The platform is called only when the vote changes.
5. CPU ticks and frame counts stay at the Task 8 numbers (66, 241, 87) or below, for the step rates decided (decision 3). The CPU at 60 Hz against 120 Hz is not measured (probe R1).
6. The native comparison (D-TEST-09) is recorded: which mode the panel takes while a native app shows the platform's indeterminate `ProgressBar` (§9.3).

### 2.2 Non-goals

- Variable-refresh (LTPO) tuning, Android's adaptive refresh rate (ARR, Android 15 QPR1 and later), and `View`-level frame-rate categories. The host's views never draw, so the category API does not apply (§5.4). On an ARR device the host chooses its compatibility differently (decision 7), and that is all.
- A frame-rate cap on touch, scrolling or flings. Those keep the display's full rate.
- Lowering the panel at rest. The phone already drops to 60 Hz after about a second (§1); decision 4.
- Feeding the display's refresh rate or modes into the core. R-CORE-6 lists "the display's refresh rate fed into the power-saving decision" and says it depends on R-CORE-1. This item does **not** deliver that input. It records the modes on the phone (§8) for R-CORE-6 to use. R-CORE-6 adds its own `Env` input.
- Changing what animations show without a decision. The step rates stay as they are unless the maintainer decides otherwise (decision 3).
- Panel power figures. Real panel power cannot be read over USB (§9.1).

## 3. How it works, in one table

| What drives frames now | Core reports | Android host asks for | iOS host (outline, §6) |
| --- | --- | --- | --- |
| Nothing (no frame wanted) | `Rest` | no preference (rate 0), decision 4 | link paused |
| A pointer down, a back gesture, a spring or tween, a fling, any ticker without a declared rate | `Full` | no preference (rate 0), decision 5 | full range |
| Only tickers with a declared step rate, held for 1 s | `Steps(hz)` | `hz`, with the compatibility the device calls for (§5.2, decision 7) | `hz` range |
| A lower `Steps` rate, held for less than 1 s | the previous value, or `Full` | unchanged | unchanged |

## 4. What `framebind-core` reports

The probes changed nothing in this section: the core reports what drives frames, and the host decides how to vote.

### 4.1 The API

```rust
/// How often the picture changes, for the host to pass to the display (proposed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ContentRate {
    /// Nothing is moving and no frame is wanted.
    Rest,
    /// Only stepped motion: the picture changes about this many times a second (finite, > 0,
    /// below `STEPS_MAX_HZ`).
    Steps(f32),
    /// Touch, a gesture, or motion that wants every frame.
    Full,
}

impl App {
    /// The rate to pass to the display now, after hysteresis (proposed). Touches no heap.
    pub fn content_rate(&self) -> ContentRate;
}

impl Ticker {
    /// Declares that, while running, this ticker changes the picture at most `hz` times a
    /// second, on steps counted on the frame clock (proposed). 0, NaN or negative removes the
    /// declaration. Touches no heap.
    pub fn set_step_rate(self, hz: f32);
}
```

The shape is the one the iOS spec already proposed (`App::content_rate() -> ContentRate { Rest, Full, Steps(hz) }`, iOS spec §4.4 and §15.2; D-IOS-12). `ContentRate` is a host-facing enum, so it stays exhaustive, as the other host-facing enums do (P2 notes): a host must handle a new case.

It is a method, not a field of `FrameOutput`. The value must change on a touch, which draws no frame (`App::pointer` returns only "wanted"). A getter covers every call path in one place. `FrameOutput` is unchanged.

`Steps` carries an `f32` because a step rate need not be a whole number (7.5 a second in decision 3). Equality is exact: the value comes from the same constants every time.

### 4.2 Where the rate comes from

The core already knows what drives frames (`App::wants_frame`, `Clock::wants_frame`). The raw rate is worked out from the same state:

| Source | Raw rate | Where it is read |
| --- | --- | --- |
| A pointer is down (a finger resting still included) | `Full` | the gesture arena: a new query, "a gesture is open" (proposed). `Arena::active` is not it: a resting finger wants no frames (`Arena::drew`), yet the next move must not wait for a mode switch |
| A back gesture between `Started` and `Invoked` or `Cancelled` | `Full` | a flag set by `App::back` (proposed) |
| An active spring or tween | `Full` | `ClockState::anims`, `active` |
| A running ticker with no declared rate, awake or asleep | `Full` | `ClockState::tickers` (a fling is such a ticker) |
| Running tickers that all declared a rate | `Steps(combined)`, §4.3 | the declared rates in `TickerSlot` (a new field, proposed) |
| None of these | `Rest` | — |

What does **not** raise the rate:

- A dirty tree from a single change (a tap that changes a label, a plugin reply, a key that types a letter). That is one frame. It is drawn at the next vsync, whatever the panel's mode: at 60 Hz at most 17 ms later. A touch has already asked for `Full` (§4.5).
- An `after` timer (a caret blink, a snackbar timeout). Its frames are one-off frames. The caret blinks on a timer, not a ticker (`caret_blinks_on_a_timer_without_continuous_frames` in `framebind-widgets`), so a focused field does not hold `Full`.

Every ticker in the workspace today, and what it would report:

| Ticker | File | Declares a rate | Reports |
| --- | --- | --- | --- |
| `PaintedClock`'s motion (spinner, indeterminate bar) | `framebind-widgets/src/progress.rs` | yes (proposed) | `Steps` |
| The fling | `framebind-widgets/src/scroll.rs` | no | `Full` |
| The swipe's motion | `framebind-widgets/src/swipe.rs` | no | `Full` |
| The navigator's transition | `framebind-widgets/src/navigator.rs` | no | `Full` |
| The polling example (replaced) | `docs/guides/extending.md` §8.3 | no ticker | None: the pattern was replaced by `ui_channel` and `spawn` (R-CORE-2, milestone 2.5 part C), which wake the host through `App::set_wake` and run no ticker |
| Two test tickers | `framebind-android/src/host/tests/` (the host's tests, moved out of `host.rs` on 2026-11-18) | no | `Full` |

**Why a declared rate, not one read from the sleeps.** `PaintedClock` passes `Ticker::sleep` the time to the next step boundary (`Steps::at`), which varies: the first sleep after a start is a partial step. Reading the rate from sleep lengths would guess high on the first step and needs history. A ticker that sleeps for another reason (such as the polling pattern the extending guide showed before `ui_channel`) would be read as a slow animation. A declaration is exact, costs one store, and an undeclared ticker stays `Full`, which is today's behaviour. Decision 6.

`PaintedClock` declares its rate when it starts and at each step, so a change of power-saving mode reaches the declaration at the same step the sweep slows down. The spinner declares 8, the bar 32, or 16 while `Env::power_saving` is true (or the rates of decision 3).

### 4.3 Mixed sources

`Full` wins over everything. A fling plus a spinner is `Full`. When the fling ends, the spinner's `Steps` must hold for the hold time again (§4.4) before it is requested.

Several declared rates combine as follows. Let `r_max` be the highest:

- A rate that divides `r_max` (the ratio is a whole number, within 0.1%) adds nothing. Its steps fall on `r_max`'s steps when both count from frame time 0, as `PaintedClock` does. A bar at 32 and a spinner at 8 report `Steps(32)`; today's code already makes them share frames (the `steps_per_sweep` assertions in `progress.rs`).
- A rate that does not divide `r_max` is added to it. Its steps fall between `r_max`'s, so the frames a second can be up to the sum. 8 and 10 report `Steps(18)` (the true count is 16 when both start at 0). This bound is cheap and never too low.
- If the result reaches `STEPS_MAX_HZ` (60, proposed), the report is `Full`. A rate that high gains little from a hint: on the test phone 60 is already the lowest mode a vote reaches.

The rule assumes steps counted on the frame clock. A ticker that steps from its own start time gets the rate it declares; frames that fall between are drawn at the next vsync of whatever mode the panel is in. The doc comment of `set_step_rate` says so.

Computing it is one pass over the clock's slots with no allocation, the same kind of pass `Clock::wants_frame` already makes.

### 4.4 Hysteresis

Going up is immediate. Going down waits.

| From → to | When the report changes |
| --- | --- |
| anything → `Full` | at once |
| anything → `Rest` | at once (nothing is drawn, so a mode switch shows nothing) |
| `Steps(a)` → `Steps(b)`, b > a | at once |
| `Full` or `Rest` → `Steps(r)` | once the raw rate has been `Steps` (any rate) for `CONTENT_RATE_HOLD_NS` (1 s, proposed) without a break. Until then the report is `Full` |
| `Steps(a)` → `Steps(b)`, b < a | once the raw rate has stayed at or below `a` for the hold time; it then reports the highest rate seen during the hold |

So a spinner shown for under a second never reports `Steps`. On Android both `Full` and `Rest` map to "no preference" (decisions 4 and 5), so such a spinner never causes a platform call at all.

**Where the hold is evaluated.** On reads only, with the latest frame or event time the clock knows (`ClockState::latest_ns`). The hold needs no frame of its own. A stepped animation is drawn at its step rate anyway, and the host reads the rate after each of those frames, so the drop happens at the first step frame after the hold has passed: at most one step late (125 ms for the spinner). The hint adds no frame, no timer and no entry to `App::next_deadline_ns`. Roadmap S1 ("no frames requested by the hint itself") holds, and a test pins it (§9.2).

The state is three values in `Cell`s on `App`: the reported rate, when the current raw run started, and the highest `Steps` rate seen in it. `content_rate` takes `&self`.

**Why 1 s.** The roadmap asks for "no mode switch for a one-second animation". Android's guide asks apps not to change the rate "every frame or multiple times per second", because a switch may drop a frame. The cost of a longer hold is time at the full rate at the start of every loading indicator. 1 s is the shortest value that meets the roadmap's wording, and it is close to the phone's own idle timer (1.1 s). The iOS spec §4.4 proposed 500 ms; this spec replaces that value for both hosts (decision 2).

### 4.5 The full rate before the first frame of a touch

`App::pointer` with a `Down` opens a gesture, so the raw rate is `Full` as soon as it returns, and the report goes up at once (§4.4). The host reads the rate after every call into the app (§5.1), so the request for the full rate (clearing the vote) is issued in the same main-thread turn as the `Down`, before the vsync callback that draws the `Down`'s frame runs.

What this cannot promise: that the panel has switched by then. Android applies the vote in a transaction, and the mode changes at a later vsync. Votes "may result in changes to Choreographer callback timings" (`Surface.setFrameRate` reference). The first frame after a `Down` can still come on the old mode's vsync grid: up to 17 ms at 60 Hz against 8.3 ms at 120 Hz. Measured: clearing the vote with the spinner showing returned the panel to 120 Hz (read 3.5–4 s later; how fast is not measured). The switch time is probe R2 and a "done" measure (§9.1).

Why the host must do this itself: whether the system boosts to 120 Hz under a finger while our vote is active is not measured on this phone (R2). SurfaceFlinger has a touch timer (`touchTimer=3000 ms`, measured). In AOSP's selector, the early touch boost applies only when no layer has an explicit vote, and the late touch boost is off whenever a layer has an explicit `DEFAULT` vote; a `FIXED_SOURCE` vote does not turn the late boost off (`RefreshRateSelector.cpp`, AOSP `main`, §12). This phone runs with `ContentDetection=false` (measured), so AOSP's layer scoring may not be what decides here (inference). Clearing the vote on `Down` is the one guarantee that does not depend on the vendor.

## 5. The Android host

### 5.1 Where the call is made

Two routes work. Decision 1 picks one.

**A. Kotlin, through the request queue (recommended).** The host already drains platform requests after every native call: `HostActivity.scheduleFrame` calls `drainRequests`, which calls `nativeTakeRequest` until it says `REQUEST_NONE`. That JNI crossing happens today after every touch and every frame. So:

- `Host::take_request` first maps `App::content_rate()` to the **vote** it means on Android, in milli-hertz: 0 for `Rest` and `Full` (decisions 4 and 5), `hz × 1000` rounded for `Steps(hz)`. It compares that vote, not the `ContentRate`, with the vote last sent. So a tap (`Rest` → `Full` → `Rest`) maps to 0 throughout and causes no platform call. On a change, while a surface is drawing, it hands Kotlin a request of a new Android kind, `REQUEST_FRAME_RATE` (7, proposed), with the vote in `args[0]`, before any request already queued.
- The request is **Android-only**. It is not a new `PlatformRequest` variant: `PlatformRequest` is a core enum every host must handle, and the iOS host reads `content_rate` directly (§6). `Host` keeps the vote last sent and a pending vote in two plain fields beside its `requests: VecDeque<PlatformRequest>`, and `take_request` encodes the pending vote as a `Request` (the struct `ime::encode` returns) without touching the queue. Nothing is allocated.
- Kotlin handles it in `handleRequest`: `surface.setFrameRate(hz, compatibility)` on the window's surface (§5.2), which `HostActivity` keeps from `surfaceCreated` and `surfaceChanged`. It skips the call with no surface. The compatibility is chosen once, at start, from the device's capabilities (§5.2).
- One read point covers every call path: touch, back, keys, the keyboard, accessibility actions, plugin delivery, power saving, foreground, and frames, including a frame that returns `None`.
- No new JNI function, no build change, no `unsafe`, and the device checks stay in Kotlin, where `Build.VERSION.SDK_INT` and `Display` are.

**B. Rust, through the NDK.** `ANativeWindow_setFrameRate` (API 30) on the window `SurfaceSlot` already holds, called from the UI thread in `Host`. It needs no JNI at all, but:

- `ndk` 0.9.0 exposes `NativeWindow::set_frame_rate` only with its `nativewindow` and `api-level-30` features. The workspace pins `ndk` with default features off and enables neither (`Cargo.toml`).
- cargo-ndk links for platform 21 by default (`cargo ndk --help`: "default: 21"), and `scripts/build-android.sh` passes no `-P`. The app crates link with `-Wl,--no-undefined`, so an API-30 symbol needs the build raised to platform 30 (our `minSdk`) or a `dlsym` lookup. That is a build-configuration change, which AGENTS rule 4 says to ask about first. Whether the link then succeeds was not checked: this spec runs no build.
- `Display.hasArrSupport` (decision 7) has no NDK form, so Kotlin would still have to pass it in.

The probes used route A's call (`Surface.setFrameRate` from Kotlin on the window's surface), and the votes reached the layer (§8.1).

### 5.2 Which API, which compatibility

The app's `minSdk` is 30 (`android/host/build.gradle.kts`, `android/gallery/build.gradle.kts`).

| Use | Call (route A) | Notes |
| --- | --- | --- |
| A `Steps` vote, API 30 and later | `Surface.setFrameRate(hz, compat)` | `compat` per decision 7. The two-argument form is seamless: "Any switching of refresh rates is most probably going to be seamless" |
| No preference (`Rest`, `Full`), any level | `Surface.setFrameRate(0f, FRAME_RATE_COMPATIBILITY_DEFAULT)` | compatibility "is ignored when `frameRate` is 0". Measured: clearing returns the panel to 120 Hz with the spinner showing |

`Surface.clearFrameRate()` exists only from API 34; a rate of 0 does the same on every level ("equivalent to calling `setFrameRate` using 0").

**Compatibility: what the documentation says, and what the phone does.**

| Value | Documented for | On the test phone (measured, spinner showing) |
| --- | --- | --- |
| `FRAME_RATE_COMPATIBILITY_DEFAULT` (0, API 30) | "game content, UIs, and anything that isn't video" (from Android 16 the reference names it for games) | ignored: 120 Hz for every rate tried |
| `FRAME_RATE_COMPATIBILITY_AT_LEAST` (2, API 36) | "UIs, animations, scrolling and fling, and anything that is not a game or video" | ignored: 120 Hz for 30 and 60 (8 and 32 not tried) |
| `FRAME_RATE_COMPATIBILITY_FIXED_SOURCE` (1, API 30) | "content with an inherently fixed frame rate, e.g. a video"; the guide: "intended only for video apps" | **obeyed**: the lowest of 60, 90 and 120 that is a whole multiple of the vote, else 120 (§5.3) |

So on this phone only `FIXED_SOURCE` moves the mode. Using it for a stepped animation, weighed honestly:

- **For it.** A stepped animation is content with a fixed source rate: the spinner shows exactly 8 (or 7.5) new pictures a second, as a video shows 24. The vote states that truthfully. It is the only value this phone obeys. In AOSP's selector, a `FIXED_SOURCE` vote leaves the late touch boost on, where a `DEFAULT` vote turns it off (§4.5).
- **Against it.** Android documents it for video and says so twice. A system may treat the layer as video:
  - It is scored as "exact or multiple": the system picks a mode that is a whole multiple of the vote. For 8, 16, 24 and 32 that is 120 Hz on this phone (measured), so it only helps with rates from the 30 family (decision 3).
  - Mode switches. We pass the seamless two-argument form, and the system is documented not to make non-seamless switches without the user's and the app's opt-in ("By default the Android framework doesn't switch modes" non-seamlessly). Whether a vendor's video path keeps to that is **to verify** (probe R7 watches for a flash).
  - Rank. A `FIXED_SOURCE` vote may win over other layers' heuristics (the status bar's own animation, another app in split screen), pulling the panel to a multiple of our rate while they animate. Accepted for the seconds a loading indicator shows; the vote clears on any touch.
  - Video processing. A vendor may apply video-only picture processing to a layer it thinks is video. Not seen in the probe dumps; **to verify** by eye (R7).
  - Frame-rate override. Where a device paces an app's Choreographer at its vote (`frameRateOverrideConfig`; measured `Disabled` on this phone), a `FIXED_SOURCE` vote of 7.5 would pace our frames at 7.5 a second. Harmless for the steps themselves; the clear on `Down` ends it before a touch frame.
  - Other vendors and ARR devices. On a device with Android's adaptive refresh rate, `AT_LEAST` is the value the platform designed for UI, and `FIXED_SOURCE` may pin a cadence the panel could have lowered further. On a device whose SurfaceFlinger runs AOSP's content detection, `DEFAULT` and `AT_LEAST` are predicted to work too (§5.3), and `FIXED_SOURCE` with a 30-family rate is predicted to give 30 Hz.

**Choosing by capability.** The host can pick the value per device instead of fixing one:

| Way to choose | Cost | Verdict |
| --- | --- | --- |
| One fixed value everywhere | none | `DEFAULT` or `AT_LEAST` do nothing on this phone; `FIXED_SOURCE` everywhere ignores ARR devices |
| By API level | one `SDK_INT` check | API level does not predict this phone: it is API 36 and ignores `AT_LEAST` |
| By `Display.hasArrSupport()` (API 36) | one call at start | Separates ARR devices, for which the platform designed `AT_LEAST`, from the rest |
| A probe at start (vote, watch `DisplayManager.DisplayListener` for the refresh rate, fall back) | a visible mode change at each start, a listener, timing logic | Rejected: costly and fragile |
| A device list | upkeep | Rejected |

The recommendation (decision 7): **`FIXED_SOURCE` for `Steps` votes, except `AT_LEAST` on devices where `Display.hasArrSupport()` is true.** Seamless only (decision 8).

**Thread.** The main thread, inside `drainRequests`, never the render thread. The render thread may be presenting into the same surface at that moment. Whether `Surface.setFrameRate` is safe against a concurrent present is not stated in the reference (**to verify**; it is a libgui call on a lock-protected `Surface`). The probes called it on the main thread while the spinner drew, with no visible problem.

**A new surface.** A vote belongs to a surface. When `nativeSurfaceCreated` or `nativeSurfaceChanged` reattaches to another window (`Changed::Reattached` in `surface.rs`), the host forgets the vote last sent, so the next read sends the current one again if it is `Steps`. While no surface draws, nothing is queued. Going to the background needs no clear: the guide says clearing "isn't necessary when destroying the surface, or when the surface is hidden because the user switches to a different app". Whether the vote survives a touch, the keyboard and a return from home is probe R3.

### 5.3 What the phone does with each vote

Measured with the spinner showing, the active physical mode read 3.5–4 s after each vote (§8.1). "Predicted" is from AOSP `main`'s selector (`RefreshRateSelector.cpp`) for the four modes, computed before the probe with a short script; it assumed AOSP's layer scoring, which this phone does not appear to use (`ContentDetection=false`). "—" means not tried.

| Vote (Hz) | `DEFAULT` predicted | `DEFAULT` measured | `AT_LEAST` predicted | `AT_LEAST` measured | `FIXED_SOURCE` measured |
| --- | --- | --- | --- | --- | --- |
| 7.5 | 30 | 120 | 30 | — | **60** |
| 8 | 120 | 120 | 30 | — | 120 |
| 10 | — | — | — | — | **60** |
| 15 | 30 | 120 | 30 | — | **60** |
| 16 | 30 | 120 | 30 | — | 120 |
| 20 | — | — | — | — | **60** |
| 24 | — | — | — | — | 120 |
| 30 | 30 | 120 | 30 | 120 | **60** |
| 32 | 30 | 120 | 60 | — | 120 |
| 45 | — | — | — | — | **90** |
| 60 | — | 120 | — | 120 | **60** |
| 90 | — | — | — | — | **90** |
| 0 (cleared) | — | 120 | — | — | — |

What the measurements say:

- **The votes reach the layer.** The compositor's layer tree showed `requestedFrameRate: {30.00 Hz FrameRateCompatibility::Default FrameRateCategory::NoPreference}` on our window's layer while voting 30 with `DEFAULT`. A vote that is ignored is ignored by policy, not lost on the way.
- **`DEFAULT` and `AT_LEAST` are ignored** on this phone: 120 Hz for every rate tried.
- **`FIXED_SOURCE` follows one rule** over all twelve rates: the lowest of 60, 90 and 120 that is a whole multiple of the vote; when none is (8 against 60 and 90, 16, 24, 32), 120.
- **The 30 Hz mode was never selected** by any vote. The compositor's time-in-mode record since boot lists 120 Hz (1 day 12 h), 60 Hz (21 h 44 min) and 90 Hz (4 min) and no time at 30 Hz at all: the system appears never to use that mode (inference).
- **The scheduler's state** (read while the spinner showed): `ContentDetection=false`, `KernelIdleTimer=false`, `touchTimer=3000 ms`, idle timer `interval=1100 ms, controller=Platform`, `frameRateOverrideConfig=Disabled`, `FrameRateOverrides=none`, `displayManagerPolicy={defaultModeId=2, primaryRanges={physical=[0, inf], render=[0, 120]}, appRequestRanges={same}}`, active mode `id=2` (120 Hz). Settings: `peak_refresh_rate=120`, `is_smart_fps=1`, `min_refresh_rate` unset.
- **Reading (inference).** With content detection off, SurfaceFlinger does not choose the mode from layer votes in general. The mode follows the display manager's policy and the timers: activity gives the default mode (120), 1.1 s without a frame gives 60. A separate path, likely the vendor's video matching, honours `FIXED_SOURCE` votes, at 60 Hz or above. That fits every row above, and it also predicts that the window-level request (`preferredDisplayModeId`, `preferredRefreshRate`), which goes through the display manager's policy instead of the layer vote, may be honoured where `DEFAULT` was not. Probe R6 tests it (§5.4).

### 5.4 Other layers and other APIs

Our surface is the window's own (`Window.takeSurface`), not a `SurfaceView`. On Android 15 and later, `ViewRootImpl` can vote frame-rate categories on the window's surface for its views (the adaptive-refresh-rate guide: views "vote when drawn or updated", touch boost on `ACTION_DOWN`, boosts during "app launches, window initialization, and window transitions"). Our one view, `HostView`, never draws (`setWillNotDraw(true)`). Measured: the layer's category read `FrameRateCategory::NoPreference` while we voted. Whether the window's own boosts land on the same layer during a touch is **to verify** (probe R3).

**The window-level request.** `WindowManager.LayoutParams.preferredDisplayModeId` and `preferredRefreshRate`, set on the activity's window. They go to the display manager as the app's request and change its policy (`appRequestRanges` in the dump), instead of adding a vote to the layer. On this phone that may be the path the vendor honours (§5.3, inference). What it would change in the design, against the surface vote:

| | Surface vote (`setFrameRate`) | Window request (`preferredDisplayModeId` / `preferredRefreshRate`) |
| --- | --- | --- |
| Scope | one layer, combined with other layers' votes | the whole window; while our window is focused, it steers the display's policy |
| Who owns it | the content's producer (our renderer's surface) | the app's window attributes |
| What it names | a content rate; the system picks a mode | a mode (`preferredDisplayModeId`, a `Display.Mode` id) or a refresh rate |
| Switch | seamless only, by our choice | the guide: "the platform will only switch display modes in response to a call to `setFrameRate()` if the mode switch is lightweight"; a window request is not limited that way, so a switch **may be visible** |
| Cost of a change | one call on the surface | a window-attributes update (`window.attributes = …`), which goes through the window manager: more work per change, and Kotlin objects allocated (**to verify** how much) |
| Touch | the vote is cleared on `Down` (§4.5) | the request must be cleared on `Down` too; whether the touch timer can lift the mode while the request stands is unknown |
| Interaction | — | the guide: `preferredRefreshRate` "is ignored for Surfaces that use `setFrameRate()`": the two cannot be mixed on our one surface |
| Reaches 30 Hz on this phone | no (measured) | unknown (R6) |

The earlier recommendation was never to fall back to the window request. With `DEFAULT` ignored and `FIXED_SOURCE` reaching only 60 Hz, that is reopened as decision 9: probe R6 first. If the window request reaches 30 Hz seamlessly and clears fast on a `Down`, it is a real option for this vendor; if it reaches only 60 Hz, the surface vote does the same with less risk.

Other APIs considered and not used:

| API | Level | Why not |
| --- | --- | --- |
| `SurfaceControl.Transaction.setFrameRate` | 30 (strategy form 31) | Needs the window's `SurfaceControl`, which a taken surface does not hand us. `Surface.setFrameRate` reaches the same layer (measured: the vote showed on it) |
| `View.setRequestedFrameRate`, `REQUESTED_FRAME_RATE_CATEGORY_*` | 35 (from a secondary source, the .NET binding; **to verify** on the Android reference) | A view votes only while it is drawn or invalidated; `HostView` never draws |
| `Window.setFrameRateBoostOnTouchEnabled`, `setFrameRatePowerSavingsBalanced` | 35 | Window-wide switches for the system's own policy. The defaults stay |
| `Display.getSupportedModes`, `Display.getMode` | 23 | Not needed for a surface vote: the vote need not be a mode. `preferredDisplayModeId` (R6, decision 9) would need them |
| `Display.hasArrSupport` | 36 | Used: it chooses the compatibility (decision 7) |

### 5.5 What happens to the step rates on a fixed-mode panel

A stepped frame is drawn at the first vsync after its deadline (`HostActivity.requestDeadlineFrame` posts `postFrameCallbackDelayed`, and Choreographer runs it on a vsync). On a mode the step rate does not divide, steps land unevenly:

| Content rate | 30 Hz mode | 60 Hz mode | 90 Hz mode | 120 Hz mode |
| --- | --- | --- | --- | --- |
| Spinner 8 (125 ms) | 4, 4, 4, 3 vsyncs: 133, 133, 133, 100 ms | 8, 7: 133, 117 ms | 11, 11, 11, 12: 122, 122, 122, 133 ms | 15: even |
| Bar 32 (31.25 ms) | 30 frames a second; 2 steps a second are never shown (a double jump of about 21 dp) | 2 vsyncs, every 16th gap 1 | 3, 3, 3, 2 | 4, 4, 4, 3 |
| Bar 16 (62.5 ms) | 2 vsyncs, every 16th gap 1 | 4, 4, 4, 3 | 6, 6, 6, 5 (rounded) | 8, 7 |
| 7.5, 15 or 30 | even | even | even | even |

On the test phone the votes reach 60, 90 and 120 Hz, never 30 (§5.3). With `FIXED_SOURCE`:

- **8, 16 and 32 keep the panel at 120 Hz** (measured): 120 is the only mode that is a multiple of 8, and none is a multiple of 16 or 32. Today's rates gain nothing from the hint on this phone.
- **7.5, 15 and 30 lower it to 60 Hz** (measured for each), with every step even.

What moving the step rates to the 30 family costs (decision 3):

- **Look.** Spinner at 7.5 a second: one turn takes 1.067 s instead of 1 s. The bar at 30: steps of about 11.2 dp on a 360 dp bar instead of 10.5. At 15 while saving power: about 22.4 dp instead of 21. Both small.
- **CPU.** Task 8 measured the bar at 240 ticks in 10 s at 30 a second against 241 at 32: no difference. The spinner at 7.5 draws about 6% fewer frames. Whether a 60 Hz panel changes the app's CPU (its vsync callbacks come half as often; a frame costs more CPU time when frames are spaced out, D-ANIM-04) is **not measured**: probe R1.
- **Code.** 1/30 s is not a whole number of nanoseconds, so `progress.rs`'s `steps_per_sweep` assertion ("each a whole number of ns") cannot hold. `Steps::at` would count steps as `t × fps / 10⁹` in integer arithmetic instead of a nanosecond step. Spinner and bar steps stay aligned (133.3 ms is 4 bar steps of 33.3 ms). D-ANIM-04 is updated, and the bar and spinner tests are re-recorded.
- **Other panels.** The 30 family divides the common 60, 90 and 120 Hz modes. It does not divide 144 Hz; neither does 32.

## 6. iOS, in outline

The same `App::content_rate()` drives `CADisplayLink.preferredFrameRateRange` (iOS 15 and later), as the iOS spec §4.4 sets out: `Full` → `CAFrameRateRange(minimum: 80, maximum: 120, preferred: 120)` on ProMotion; `Steps(hz)` → a range at `hz`, set before the link is unpaused for a step; `Rest` → link paused. The iOS host reads the rate at the same points as Android: after every `framebind_host_*` call. Nothing in the Android probes applies to iOS: the compatibility question (decision 7) is Android's alone.

Two values in that section change if the maintainer accepts this spec: the hold is 1 s, not 500 ms (decision 2), and the step rates follow decision 3. ProMotion runs at divisors of 120, so 7.5, 15 and 30 are as natural there as on Android. Whether a link left running at `preferred: hz` or the paused-link pattern lets the panel drop lower stays an iOS device measurement (iOS spec §4.4). Low Power Mode capping at 60 Hz is still **to verify** there.

## 7. Power saving

`Env::power_saving` (battery saver, or a low-RAM device) already halves the bar's rate (`SLOW_SWEEP_FPS`). The hint follows that: the bar declares its slow rate, so the report is `Steps(16)` (or 15), and the spinner beside it adds nothing because 8 divides 16.

Nothing more is proposed:

- **No cap on `Full`.** Touch and flings keep the full rate. Android's battery saver may restrict the display itself ("restricted to 60Hz or lower when the device is in low power mode", AOSP's multiple-refresh-rate page); the app does not need to.
- **No shorter hold while saving.** The hold protects against visible switches, which matter as much in battery saver.

What battery saver does to the mode on this phone, with and without a vote, is not measured (probe R5). Decision 10.

## 8. On the phone

### 8.1 What was measured (2026-11-16)

The controller ran the probes on the test phone with a throwaway debug build: an exported runtime receiver in `HostActivity` called `Surface.setFrameRate(rate, compat)` on the window's surface. The source was reverted and never committed; the probe APK must be replaced on the phone by a clean build. Conditions: thermal status 0; a vendor screenshot accessibility service bound, touch exploration off; the gallery run from its APK (not compiled ahead of time).

| Probe (first plan's name) | Result |
| --- | --- |
| P0 baseline | Modes 30, 60, 90, 120 Hz, `vrrConfig=N/A`. No vote: 60 Hz at rest, 120 Hz in a fling and while the spinner or the bar shows, 60 Hz again a few seconds after they stop (§1). Scheduler state and settings in §5.3 |
| P1 `DEFAULT` 30 | 120 Hz. The layer showed the vote |
| P2 `DEFAULT` 8, 16, 32 (and 15, 7.5, 60) | 120 Hz for each |
| P3 `AT_LEAST` 30, 60 (8 and 32 not run) | 120 Hz for each |
| P4 `FIXED_SOURCE`, twelve rates | the §5.3 table: 60, 90 or 120, never 30 |
| Clear (rate 0) | 120 Hz with the spinner showing |
| The compositor's own records on our layer | `--latency` works: line 1 is the refresh period (8,333,333 ns during a fling, 16,666,667 at rest); one fling gave 126 intervals averaging 8.29 ms, none over 12.5 ms. `--timestats` works: a fling gave 218 frames, 0 dropped, present-to-present 8 ms × 213 and 16 ms × 5; it also prints the layer's vote ("SetFrameRate vote for this layer": `frameRate`, `frameRateCompatibility`, `seamlessness`) |
| The layer's name | `dev.framebind.gallery/dev.framebind.gallery.MainActivity#<id>`; the id changes with each launch |

So the list fling really presents 120 frames a second on this phone: the first measurement of it from the compositor.

**Not measured** (the session was cut short by a phone call): CPU at 60 Hz against 120 Hz with the spinner (the two readings taken are invalid); whether a touch brings the panel back to 120 Hz while a vote is active, and how fast; whether the vote survives a touch, the keyboard and a return from home; a vote at rest; battery saver; the window-level request. §8.2 lists these.

### 8.2 The remaining probes

With the maintainer's go-ahead for the phone (AGENTS rule 16), on a throwaway debug build that is never committed; afterwards `git diff` shows nothing from it, the clean build is installed again, and the output files are deleted. The debug build keeps `FLAG_SECURE`, so screenshots and screen recordings come out black: anything "by eye" is the maintainer's eye. On this Xiaomi phone an `adb install` may wait for a tap on the phone.

**The throwaway change**, in `HostActivity` only. It adds the window-level request to the receiver the first probes used:

```kotlin
// THROWAWAY R-CORE-1 probe. Never commit.
private var probeHolder: SurfaceHolder? = null   // set in surfaceCreated and surfaceChanged
private val probeVote = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.hasExtra("rate")) {   // the surface vote; compat 0 DEFAULT, 1 FIXED_SOURCE, 2 AT_LEAST
            probeHolder?.surface?.setFrameRate(intent.getFloatExtra("rate", 0f), intent.getIntExtra("compat", 0))
        }
        if (intent.hasExtra("mode") || intent.hasExtra("refresh")) {   // the window request; 0 = none
            val lp = window.attributes
            lp.preferredDisplayModeId = intent.getIntExtra("mode", 0)
            lp.preferredRefreshRate = intent.getFloatExtra("refresh", 0f)
            window.attributes = lp
        }
    }
}
// onStart: registerReceiver(probeVote, IntentFilter("dev.framebind.probe.VOTE"), Context.RECEIVER_EXPORTED)
// onStop: unregisterReceiver(probeVote)
```

It logs nothing (AGENTS rule 7). `RECEIVER_EXPORTED` is needed because `adb shell` sends the broadcast.

**Shared commands.** Run from the Mac. `OUT` is outside the repository and deleted afterwards.

```sh
PKG=dev.framebind.gallery
OUT=/tmp/fb-rate-probe; mkdir -p "$OUT"
X=634                                        # the middle of the 1268 px wide screen
vote()   { adb shell am broadcast -a dev.framebind.probe.VOTE -p "$PKG" --ef rate "$1" --ei compat "$2"; }
window() { adb shell am broadcast -a dev.framebind.probe.VOTE -p "$PKG" --ei mode "$1" --ef refresh "$2"; }
focus()  { adb shell dumpsys window | grep mCurrentFocus; }   # before every tap, swipe or key: must name $PKG
layer()  { adb shell dumpsys SurfaceFlinger --list | grep "$PKG/$PKG.MainActivity#" | tail -1; }
period() { adb shell dumpsys SurfaceFlinger --latency "$(layer)" | head -1; }   # 8333333 = 120 Hz, 16666667 = 60 Hz
mode()   { adb shell dumpsys SurfaceFlinger | grep -E "activeMode=|displayManagerPolicy=" | head -2; }
votes()  { adb shell dumpsys SurfaceFlinger | grep "$PKG" | grep requestedFrameRate; }
ticks()  { adb shell cat /proc/$(adb shell pidof "$PKG")/stat | awk '{print $14+$15}'; }
```

`layer` takes the last matching line; if `--list` names more than one, read it whole and pick by hand. The window's mode ids for `preferredDisplayModeId` are the display manager's (`Display.Mode` ids), which need not match SurfaceFlinger's `id=` (**to verify**). Read them first:

```sh
adb shell dumpsys display > "$OUT/display.txt"
grep -nE "mSupportedModes|DisplayModeRecord|mMode=|mActiveMode|mDefaultMode" "$OUT/display.txt"
```

Open the gallery's Widgets page (taps after `focus`) and start the spinner, unless a probe says otherwise.

| Probe | Steps | Read | What it decides |
| --- | --- | --- | --- |
| R1 CPU at 60 against 120 Hz | `vote 0 0`; wait 4 s; `period`; `a=$(ticks)`; wait 10 s; `b=$(ticks)`; `echo $((b-a))`; `period` again. Then the same after `vote 30 1` (60 Hz). Three runs each, alternating. Then the bar alone, the same way | ticks in 10 s per state; `period` before and after each run (a run whose period changed is void) | goal 5; decision 3 |
| R2 touch while voted | `vote 30 1`; `period` (expect 16666667). `focus`; `adb shell input swipe $X 1500 $X 1400 3000 &`; after about 1 s, `for i in 1 2 3 4 5; do period; done`. Then the same with the maintainer's finger held still on an empty part of the page for 3 s. Then, with the spinner and `vote 30 1`, `vote 0 0` followed at once by `for i in 1 2 3 4 5 6 7 8 9 10; do period; done` (the host's own restore) | does the panel reach 120 Hz under a finger with the vote standing; how many `adb` round trips the clear takes (one round trip is roughly 0.1 to 0.3 s, **to verify**; this answers "fast or slow", not a frame count) | §4.5; decision 7 |
| R3 vote survival | `vote 30 1`; `votes`. `focus`; tap an empty spot (`adb shell input tap $X 2600`); `votes`; `period`. Open the Text page, tap a field (keyboard shows), `votes`; Back (`adb shell input keyevent KEYCODE_BACK`), `votes`. Home (`adb shell input keyevent KEYCODE_HOME`), wait 2 s, `adb shell am start -n $PKG/.MainActivity`, `votes`; `adb shell dumpsys SurfaceFlinger --timestats -dump \| grep -A3 "SetFrameRate vote"` with timestats enabled as in §9.1 | whether the vote is still on the layer, and the layer's category, after each | §5.2 "A new surface"; §5.4 |
| R4 vote at rest | Gallery home screen, nothing moving. `vote 30 1`; wait 5 s; `period`; `mode`. Then `vote 15 1`, the same | 60 Hz (the system's own) or lower | decision 4 |
| R5 battery saver | The maintainer turns battery saver on (quick settings); the bar sweeps at 16. `vote 0 0`; wait 4 s; `period`; `mode`. `vote 15 1`; wait 4 s; `period`. Battery saver off again | the mode with and without a vote | §7; decision 10 |
| R6 window request | `vote 0 0` first (the guide: `preferredRefreshRate` is ignored on a surface that uses `setFrameRate`). With the spinner: `window <id> 0` for each mode id read above, then `window 0 30`, then `window 0 60`; after each wait 4 s, `period`, `mode` (the policy's ranges change if the request is taken). The maintainer watches for a flash or a stutter at each switch. Then, with the 30 Hz request standing, R2's finger and swipe tests. Then at rest (R4's state) with `window 0 30`. End with `window 0 0` | the mode reached (is 30 Hz possible?), whether the switch is visible, whether a touch lifts it | decision 9 |
| R7 look under `FIXED_SOURCE` | `vote 30 1` and `vote 0 0`, alternating every 10 s while the maintainer watches the spinner and the bar | any visible change: colour, sharpness, a flash at the switch | decision 7 |

Afterwards: `vote 0 0`, `window 0 0`, revert the throwaway change, `scripts/build-android.sh debug`, install the clean build, `rm -r "$OUT"`.

### 8.3 What each outcome means

| Outcome | Meaning | Design change |
| --- | --- | --- |
| R1: no more ticks at 60 Hz than at 120 Hz | The panel's saving comes at no CPU cost | None |
| R1: more ticks at 60 Hz | Frames spaced further apart cost more each (D-ANIM-04's note) | Weigh against the panel's saving; record it; decision 3 may change |
| R2: a finger or swipe lifts the panel to 120 Hz with the vote standing | The system boosts despite our vote | §4.5 is kept anyway: other devices may not |
| R2: the clear takes several round trips | Slow switch back | The first touch frame may come late; measure exactly per §9.1 before accepting |
| R3: the vote is lost after a touch or the keyboard | Something rewrites the layer's vote | The host re-sends after those events, or reads the layer's state; plan task |
| R3: the vote is lost after a return from home | A new surface, as expected | None: §5.2 already re-sends on a new surface |
| R4: a vote at rest gives 30 Hz | A lower mode exists at rest | Decision 4 may change; measure the switch back on a `Down` first |
| R4: 60 Hz either way | The system's idle timer already gives the lowest mode a vote reaches | Decision 4 stays: no vote at rest |
| R5: battery saver caps at 60 Hz by itself | Our vote adds nothing while saving | None |
| R6: the window request reaches 30 Hz seamlessly and a touch clears it fast | A real option for this vendor | Decision 9: consider it for `Steps` on devices that ignore the surface vote |
| R6: 60 Hz only, or a visible switch | No better than the surface vote | Decision 9 stays: no window request |
| R7: any visible change | The vendor treats the layer as video | Decision 7 changes: no `FIXED_SOURCE`; the hint does nothing on this phone |

## 9. How "done" is proven

### 9.1 On the phone

Release build against release build, as D-TEST-09 requires, plus the debug build for comparison with Task 8's numbers. With the maintainer's go-ahead for the phone.

Two system reads carry every "done" measure:

- **The active mode:** `dumpsys SurfaceFlinger` (`activeMode=…vsyncRate=…`, and the policy line), and the first line of `dumpsys SurfaceFlinger --latency <layer>` (the refresh period in ns). Both measured working on our layer.
- **The layer's vote:** `dumpsys SurfaceFlinger --timestats` ("SetFrameRate vote for this layer": `frameRate`, `frameRateCompatibility`, `seamlessness`), and the layer tree's `requestedFrameRate`. Both measured working. Timestats: `adb shell dumpsys SurfaceFlinger --timestats -clear -enable`, the scenario, `adb shell dumpsys SurfaceFlinger --timestats -dump`, `adb shell dumpsys SurfaceFlinger --timestats -disable`.

| Measure | How | Done when (test phone) |
| --- | --- | --- |
| Mode with only the spinner, only the bar, both | the two reads, 10 s each | 60 Hz, if decisions 3 and 7 are taken as recommended; otherwise the mode those decisions give, recorded |
| The vote on the layer in each state | timestats | the decided rate and compatibility while `Steps`; 0 at rest and during touch |
| Mode while a finger drags, and during a fling | the two reads during `input swipe` and a real finger | 120 Hz |
| Mode at rest | `period` 5 s after the last frame | 60 Hz, as without the hint |
| Switch time after a `Down` | 10 taps by a real finger (the maintainer's): `adb shell getevent -lt` records the hardware `Down` time, and `dumpsys SurfaceFlinger --latency "$LAYER"` the present times after it. `getevent` does not see `adb shell input` taps, which are injected, so a scripted tap cannot be timed this way. Whether `getevent` and SurfaceFlinger share a clock is **to verify** | the first frame after a `Down` within one frame at the lowered mode plus one at 120 (about 25 ms from a 60 Hz panel), and recorded |
| Platform calls | the layer's vote read before and after (timestats) | one call per real change; none for a spinner shown under 1 s |
| CPU ticks in 10 s | `/proc/<pid>/stat` | spinner ≤ 66, bar ≤ 241, battery saver ≤ 87 (debug), or the new rates' equivalents |
| Frames presented | timestats `totalFrames` and the present-to-present histogram | unchanged from today for the same step rates |
| Frame budget | `scripts/measure.sh` | List fling `frames=120`, `ui_avg_us` under 1,000; settled memory unchanged |

Panel power cannot be read over USB: the charger feeds the phone, and `batterystats` does not separate the panel. The active mode and its residency are the proxy.

### 9.2 Tests on the development machine

All proposed names. Core tests use the existing fake-clock pattern (frame and event times passed in; `docs/guides/testing.md`).

| Crate | Test | What it pins |
| --- | --- | --- |
| `framebind-core` | `nothing_moving_reports_rest` | `Rest` with no source |
| | `a_stepped_ticker_reports_full_until_its_rate_held_for_a_second` | `Full` at 0.9 s, `Steps(8)` at the first step frame after 1 s |
| | `a_spinner_shown_under_a_second_never_reports_steps` | no `Steps` for 900 ms of steps, then `Rest` |
| | `a_down_reports_full_before_any_frame` | after `App::pointer(Down)` with no `frame` call, `Full` |
| | `a_resting_finger_keeps_full` | `Full` with a pointer down and no frame wanted |
| | `a_back_gesture_reports_full_until_it_ends` | `Full` from `Started` to `Invoked` or `Cancelled` |
| | `full_goes_back_to_steps_only_after_the_hold` | a fling during a spinner: `Full`, then `Steps` 1 s after the fling ends |
| | `a_higher_step_rate_applies_at_once_and_a_lower_one_after_the_hold` | 8 → 32 at once; 32 → 8 after 1 s |
| | `aligned_rates_report_the_highest` | 32 and 8 → `Steps(32)` |
| | `unaligned_rates_add_up_and_cap_at_full` | 8 and 10 → `Steps(18)`; a sum of 60 or more → `Full` |
| | `springs_tweens_and_undeclared_tickers_report_full` | each source alone |
| | `the_hint_asks_for_no_frame_and_no_deadline` | during a hold, `next_deadline_ns` and `wants_next` are what they would be without the hint |
| `framebind-widgets` | `the_progress_indicators_declare_their_step_rates` | spinner 8, bar 32, 16 while saving (or decision 3's) |
| `framebind-android` | `the_rate_is_queued_only_when_it_changes` | 10 s of spinner frames: one `REQUEST_FRAME_RATE`, after 1 s |
| | `a_tap_at_rest_queues_no_rate` | `Rest` → `Full` → `Rest` maps to 0 throughout: no request |
| | `a_down_queues_no_preference_before_its_frame` | the request is taken in the drain after `touch`, before the next `frame` |
| | `a_new_surface_gets_the_rate_again` | after `Changed::Reattached`, the current `Steps` is queued again |
| | `no_surface_queues_no_rate` | nothing queued while no surface draws |
| | `a_rate_change_does_no_ui_heap_operations` | with the counting allocator (`test_support::heap`), steady spinner frames across a change from `Full` to `Steps`: zero UI-thread heap operations, as `a_spinning_spinner_does_no_ui_heap_operations` |
| Kotlin `:host` | `FrameRateHintTest` | in a small pure object, as `PowerSavingTest` tests `PowerSaving.combine`: the compatibility chosen from the capabilities (ARR support → `AT_LEAST`, otherwise `FIXED_SOURCE`, or decision 7's answer), and milli-hertz decoding (0 → no preference) |

The existing heap tests (`a_spinning_spinner_does_no_ui_heap_operations`, `a_sweeping_progress_bar_does_no_ui_heap_operations`) keep passing unchanged.

### 9.3 The native comparison (D-TEST-09)

The native twin's design ([`2026-11-16-native-twin-benchmarks.md`](2026-11-16-native-twin-benchmarks.md), not approved) already gives the Widgets page Android's `ProgressBar` (the small circular indeterminate style for the spinner, the horizontal style for the bar) and a hand-written stepped variant selected with the intent extra `--ez stepped true` (its decision 6, §4). Its results go to `benchmarks/results/android/widgets.md`, and its script runs `page:widgets`. This item needs, beyond that:

1. **Still states that last.** The twin's Widgets script turns the spinner on for 5 s among taps. This item needs each state alone for at least 10 s with no input: circular alone, horizontal alone, both, in the platform and the stepped variants. Each state opened without taps (an intent extra, as `stepped` is), so no injected input boosts the rate during the window.
2. **The two system reads of §9.1 for both apps** in every state: the active mode and its residency, and the layer's vote and category (timestats and the layer tree's `requestedFrameRate`). The twin's script records "refresh rate seen during the window" (its §6); this item needs the vote and category too.
3. **No pinned refresh rate in these runs.** The twin's decision 5 may pin `peak_refresh_rate` and `min_refresh_rate` for the fling comparison. A pinned rate voids this comparison, so these runs leave the settings as the phone ships them.
4. A release build of both apps, as the twin's design has.

Recorded beside ours in the item's results file, with the verdict per measure (ahead, level, behind):

| Measure | Native twin | Framebind |
| --- | --- | --- |
| Active mode and residency, each state | | |
| The layer's vote and category | | |
| CPU ticks in 10 s, each state | | |
| Frames presented (timestats) | | |
| The same with battery saver on | | |

What the comparison must answer:

- **Which mode the panel takes while the platform's `ProgressBar` shows.** On this phone, with content detection off, any app that draws keeps the panel at 120 Hz through the idle timer, so the platform's spinner is expected at 120 Hz like ours today (inference). If it gets 60 Hz, the platform's widgets get a treatment our surface does not, and the comparison must say which: a category vote from the toolkit (Android 15 and later views vote "Normal", "often 60 Hz", per the adaptive-refresh-rate guide), a vendor rule for the platform's widgets, or something else, read from the native layer's `requestedFrameRate` and category.
- **Whether we are ahead.** With the hint as recommended, ours runs at 60 Hz. If the native one runs at 120 Hz, that row is "ahead"; at 60 Hz, "level".

The platform's `ProgressBar` draws every display frame while ours steps; that row's verdict reads "design differs", and the stepped variant is the like-for-like row (the twin's design says so).

## 10. Risks and open questions

| Risk or question | Effect | Handling |
| --- | --- | --- |
| Only `FIXED_SOURCE` works on this phone, and it is documented for video | The system may treat our layer as video (§5.2) | Seamless form only; R7 watches for a visible effect; decision 7 limits it to non-ARR devices |
| `FIXED_SOURCE` reaches only 60 Hz here; the 30 Hz mode is never used | Half the saving hoped for | Measured; R6 tests whether the window request reaches 30 |
| Today's rates (8, 16, 32) keep 120 Hz even with `FIXED_SOURCE` | No gain without decision 3 | Decision 3 |
| CPU at 60 Hz not measured | A CPU cost could offset the panel's saving | R1 before the plan |
| The system's touch behaviour with a vote standing is unknown here | A finger on a lowered panel | The core reports `Full` on `Down` and the host clears the vote (§4.5); R2 |
| The first frame after a `Down` comes on the old vsync grid | Up to one extra 17 ms frame on the first touch after a stepped animation (at 60 Hz) | Measured per §9.1; accepted if within the bound |
| Frame-rate override paces our Choreographer at the vote on other devices | Steps at a 7.5 Hz vsync; touch frames delayed until the vote clears | `Disabled` on this phone (measured); the clear on `Down` ends it elsewhere |
| The window's own category votes on the same layer (Android 15+) | Our vote overridden at times | Measured `NoPreference` while voting; R3 during touch and keyboard |
| `Surface.setFrameRate` against a concurrent present on the render thread | Undefined in the reference | Called on the main thread only; no problem seen in the probes; **to verify** in libgui |
| A seamless switch may drop a frame | A visible hitch at each change | The 1 s hold; seamless only |
| Several apps' layers on screen (split screen, picture-in-picture) | A `FIXED_SOURCE` vote may pull the other app to a multiple of our rate | Accepted for the seconds a loading indicator shows |
| A ticker that steps on its own phase | Its frames fall between declared steps | Documented on `set_step_rate`; the frames are still drawn |
| Other vendors | Their policy may differ from this phone's | Decision 7 chooses by capability; the hint is cheap where it is ignored |

Open questions the remaining probes answer: CPU at 60 Hz (R1); touch with a vote standing, and the clear's speed (R2); the vote's survival (R3); a vote at rest (R4); battery saver (R5); the window request (R6); a visible effect of `FIXED_SOURCE` (R7). Not answered by any probe here: how AOSP-like devices with content detection on treat each value (the §5.3 predictions); whether `AT_LEAST` passes the NDK's API-30 entry (route B only).

## 11. Decisions for the maintainer

The numbers are those of the first version of this spec. The first six do not depend on the remaining probes; the last four are best taken after them (§8.2).

**Decisions the remaining probes cannot change**

1. **Where the host calls Android.**
   **Recommended: route A**, Kotlin's `Surface.setFrameRate` through the existing request queue (`REQUEST_FRAME_RATE`, read in `Host::take_request`). No new JNI crossing, no build change, no `unsafe`; the device checks of decision 7 live in Kotlin anyway. The probes used this call and the votes reached the layer. Route B (the NDK call from Rust) saves the Kotlin step but needs two `ndk` features and the build raised to platform 30 or a `dlsym` lookup (a build-configuration change), and still needs Kotlin for `Display.hasArrSupport` (§5.1).

2. **The hold before a lower rate.**
   **Recommended: 1 s for both hosts**, replacing the iOS spec's 500 ms. It meets "no mode switch for a one-second animation", and it is close to the phone's own 1.1 s idle timer. Alternatives: 500 ms (more time at the low rate, switches for short spinners); 2 s (fewer switches, less gain on short loads).

5. **What the Android host asks for at `Full`.**
   **Recommended: no preference (rate 0)**, not an explicit maximum. Measured: clearing the vote returns the panel to 120 Hz while the spinner shows. It leaves the system's own policies (battery saver caps, touch timers, ARR on phones that have it) in charge whenever the picture may change fast.

6. **Tickers that declare no rate.**
   **Recommended: they count as `Full`.** The step rate is declared with `Ticker::set_step_rate`, not inferred from sleep lengths (§4.2). An undeclared ticker keeps today's behaviour and never lowers the panel by surprise.

8. **Change strategy.**
   **Recommended: seamless only** (the two-argument call). A visible switch for a loading indicator is never worth it. This matters more now that the recommended compatibility is the video one (decision 7).

10. **Power saving.**
   **Recommended: nothing beyond today.** The bar's slower rate flows into the hint; no cap on `Full` and no shorter hold while saving (§7). R5 may show the vote adds nothing while saving; that changes no code.

**Decisions to take after the remaining probes**

7. **Compatibility.** Measured: on this phone `DEFAULT` and `AT_LEAST` are ignored, and only `FIXED_SOURCE` moves the mode (§5.3).
   **Recommended: `FIXED_SOURCE` for `Steps` votes, except `AT_LEAST` where `Display.hasArrSupport()` is true (API 36), chosen once at start**, provided R7 shows no visible effect and R2 shows the clear on `Down` brings 120 Hz back fast. Android documents `FIXED_SOURCE` for video; the case for it is that a stepped animation has a fixed source rate, it is the one value this phone obeys, and in AOSP it leaves the late touch boost on. The risks (video handling, rank over other layers, other vendors) are in §5.2. Alternatives: the documented `AT_LEAST` / `DEFAULT` everywhere (correct by the documentation, no effect on this phone); a start-up probe or a device list (rejected, §5.2). If R7 shows a visible effect: no `FIXED_SOURCE`, and the hint does nothing on this phone.

3. **The step rates.** Measured with `FIXED_SOURCE`: 8, 16 and 32 keep the panel at 120 Hz; 7.5, 15 and 30 lower it to 60 Hz. Three options:
   - **A. Move to 7.5 (spinner), 30 (bar) and 15 (bar while saving).** Buys 120 → 60 Hz while a spinner or a bar shows (measured), with every step even at 60, 90 and 120 Hz, and a truthful vote. Cost: a spinner turn of 1.067 s instead of 1 s, slightly larger bar steps, a rewrite of `Steps::at` and its assertion, and an update to D-ANIM-04. CPU: the bar cost the same at 30 as at 32 in Task 8; the effect of the 60 Hz panel is not measured (R1).
   - **B. Keep 8, 32 and 16, and let the Android host round the vote** to the 30 family (8 and 16 vote 15 or 30; 32 votes 30). Buys the same 60 Hz (a 30 vote gives 60, measured) with no change to the look. But the vote no longer states the content's rate, which matters more for a `FIXED_SOURCE` vote (a device that paces frames at the vote would pace a 32-a-second bar at 30 and drop steps), and the cadence at 60 Hz stays uneven (§5.5).
   - **C. Keep 8, 32 and 16 and vote them as they are.** Buys nothing on this phone: 120 Hz with every compatibility (measured).

   **Recommended: A, if R1 shows no CPU cost at 60 Hz and decision 7 keeps `FIXED_SOURCE`.** If the hint cannot move the mode (decision 7 falls back), keep today's rates (C). Not a silent change either way.

4. **What the Android host asks for at `Rest`.** Measured: the phone drops to 60 Hz by itself about a second after the last frame. A vote at rest could only add a mode below 60, and no vote reached 30 Hz with the spinner showing.
   **Recommended: no preference (rate 0)**, as the roadmap's "nothing at rest" says. Reopen only if R4 shows a vote at rest reaching 30 Hz, and then only after the switch back on a `Down` is measured.

9. **The window-level request** (`preferredDisplayModeId` / `preferredRefreshRate`). The first version recommended never to use it. With `DEFAULT` ignored and the surface vote reaching only 60 Hz, it is reopened: the display manager's policy is a different path, and it may be the one this vendor honours (§5.4).
   **Recommended: run R6 before deciding; adopt it only if it reaches 30 Hz seamlessly, a touch clears it within the §9.1 bound, and it beats the surface vote.** Trade-offs: it is a per-window request the app owns, not a per-layer vote; it names a mode, not a content rate; a change goes through the window manager (more work, allocations in Kotlin); it may cause a visible mode switch; and it cannot be mixed with the surface vote on our one surface. If R6 gives 60 Hz or a visible switch: keep the surface vote only.

## 12. Sources

Checked on 2026-11-16.

- `Surface` reference (`setFrameRate` two- and three-argument forms, API 30 and 31; `clearFrameRate`, API 34; `FRAME_RATE_COMPATIBILITY_DEFAULT` and `FIXED_SOURCE`, API 30; `AT_LEAST`, API 36; `CHANGE_FRAME_RATE_ONLY_IF_SEAMLESS` and `ALWAYS`, API 31; "0 is a special value"; "it's fine to pass 30fps to a device that can only run the display at 60fps"; "may result in changes to Choreographer callback timings"): <https://developer.android.com/reference/android/view/Surface>
- `SurfaceControl.Transaction` reference (`setFrameRate`, API 30 and 31; `clearFrameRate`, API 34): <https://developer.android.com/reference/android/view/SurfaceControl.Transaction>
- Frame rate guide (no guarantee; battery saver restriction; multiples; non-seamless switches only with user and app opt-in; clearing not needed on hide or destroy; avoid calling often; `FIXED_SOURCE` "intended only for video apps"; `preferredDisplayModeId` and `preferredRefreshRate`, and `preferredRefreshRate` ignored for surfaces that use `setFrameRate`): <https://developer.android.com/media/optimize/performance/frame-rate>
- Adaptive refresh rate guide (Android 15 QPR1, `hasArrSupport`, view voting, "Normal" often 60 Hz, touch boost, window switches): <https://developer.android.com/develop/ui/views/animations/adaptive-refresh-rate>
- AOSP multiple refresh rate page (the display manager's policy and range, `preferredDisplayModeId`, content detection, idle and touch timers, low power mode at 60 Hz or lower): <https://source.android.com/docs/core/graphics/multiple-refresh-rate>
- `Window` reference (`setFrameRateBoostOnTouchEnabled` and `setFrameRatePowerSavingsBalanced`, API 35): <https://developer.android.com/reference/android/view/Window>
- `Display` reference (`getSupportedModes` and `getMode`, API 23; `hasArrSupport`, API 36): <https://developer.android.com/reference/android/view/Display>
- `View.REQUESTED_FRAME_RATE_CATEGORY_LOW`, API 35, from the .NET binding (secondary; **to verify** on the Android reference): <https://learn.microsoft.com/dotnet/api/android.views.view.requestedframeratecategorylow>
- SurfaceFlinger's refresh-rate selector, AOSP `main` (the `DEFAULT` score loop, `ExplicitGte`, exact-or-multiple, touch boost conditions, tie order, idle timer): <https://android.googlesource.com/platform/frameworks/native/+/refs/heads/main/services/surfaceflinger/Scheduler/RefreshRateSelector.cpp>
- NDK `native_window.h`, NDK 30.0.16248370 (`ANativeWindow_setFrameRate` API 30, `…WithChangeStrategy` API 31, `ANATIVEWINDOW_FRAME_RATE_COMPATIBILITY_AT_LEAST = 2`), and the `ndk` 0.9.0 crate source (`NativeWindow::set_frame_rate` behind `nativewindow` and `api-level-30`), both on the development machine.
- The test phone, 2026-11-16: the probes of §8.1 (the controller's record and a compositor dump taken while voting 30 with `DEFAULT`).
- iOS: [`2026-11-15-ios-host-design.md`](2026-11-15-ios-host-design.md) §4.3, §4.4 and its sources.
