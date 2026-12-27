# The first frames of a push and a pop on the Poco: diagnosis and fix design

**Date:** 2026-12-08. Analysis of files on disk only: no code changed, no `adb`, no Test Lab, no `gcloud`. Every command below is **not run**. Labels: **measured** (a results file and its numbers), **read** (code or a header, with its path), **inferred** (reasoning given; claims about HWUI, Compose and the vendor's display policy come from published AOSP behaviour and are not read in this repository).

## 1. The problem

- **The feel.** On 2026-12-06, light mode, release builds, the maintainer found the Compose twin's push and pop of S7 "a bit smoother" by eye (`benchmarks/results/android/2026-12-06-poco-session.md`, F4). On 2026-12-05 the maintainer could not tell a difference either way (`2026-12-05-pixel8-probe9-dim.md`, "The look on the Poco: not judged").
- **The one measure** (`raw/2026-12-05-compose-page-transition.tsv`, one run a side, 20 bursts each, `--runs 1`):

| Row | Gallery | Compose twin |
| --- | --- | --- |
| frames, intervals | 879, 859 | 911, 891 |
| missed_refreshes, missed_vsyncs | 9, 9 | 7, 9 |
| slow_at_burst_start | 9 | 2 |
| present_p99_ms, present_max_ms | 16.53, 16.62 | 8.50, 24.92 |
| rest_gaps, rest_ms_max | 19, 1,773.6 | 19, 1,732.1 |
| period_min_ns, period_max_ns | 8,333,333, 16,666,667 | the same |
| cpu_ms_per_frame | 4.49 | 6.80 |

- **What the count is (read, `scripts/compare.sh`, `present_stats`).** `slow_at_burst_start` counts intervals over 1.5 periods among the first 8 intervals of a burst that follows a rest of 1 s or more. The period is the one the `--latency` poll printed (polls every 0.5 s), not the panel's period when that frame was shown. The script's own comment says the panel "may still be at its resting rate there". `2026-11-16-first-readings.md` says the same: a 16.6 ms interval at 60 Hz cannot be told from a missed refresh at 120 Hz with this source. The first frame's own delay after the tap is not in the count at all: it falls inside the rest gap.
- **Measured, from the rows:** all 9 gallery misses are burst-start ones, each one refresh long (`missed_vsyncs` = `missed` = 9, max 16.62 ms). The twin has 2 at a burst start and 5 inside bursts (one of 24.9 ms, three refreshes). Missed vsyncs over the window are equal, 9 and 9.
- **The p99 is a rank effect (read, `present_stats`: index `int((nv × 99 + 99) / 100)`).** With 859 intervals the index is 851, the smallest of the gallery's 9 misses; with 8 misses it would read about 8.5 ms. The twin's 7 misses sit above index 883 of 891.
- **No verdict exists.** `compare.sh summarise` gives "fewer than 3 runs a side", and with 3 runs the p99 and miss rows get "design differs: rest length" when `slow_at_burst_start` differs.
- **Strength.** 9 of 20 against 2 of 20 gives a Fisher exact p of 0.031 (two-sided), but bursts of one run are not independent samples (one launch, one thermal state). This is a lead, not a defect by itself. Nothing on disk links the eye's "a bit smoother" to these 9 intervals.
- **The Pixel contrast does not test this effect (measured).** In `docs/plans/2026-12-04-gpu-gap-compose.md` §12.1, the Pixel 8's `present2present` histogram holds 429 to 430 intervals at 16 ms, 19 at 1,000 ms or more and none at 33 ms: that accounts for every interval of the window. Its push presents 23 frames from 154 to 519 ms after the slot, 16.6 ms apart, and the rest dump reads 60 Hz. The Test Lab Pixel ran at 60 Hz in motion and at rest: it has no 60-to-120 Hz switch and twice the Poco's frame budget. "Late on the Poco, not on the Pixel" is no evidence for a MediaTek CPU or ADPF cause.

## 2. Candidate causes, ranked

**C1. The panel's switch from 60 to 120 Hz at a burst start.** Rank 1.
- For, measured: the Poco rests at 60 Hz about 1.1 s after the last frame (SurfaceFlinger idle timer `interval=1100 ms`, `ContentDetection=false`, `touchTimer=3000 ms`; `docs/specs/2026-11-16-frame-rate-hint.md` §1 and §5.3). Every rest in the run lasts longer (mean 1,627 ms, max 1,774 ms). Both apps' polls saw a 16.67 ms period. The gallery's misses are all one refresh long and all at burst starts, which is how a first interval on the 60 Hz grid reads. The gallery's 2026-11-16 Motion page showed 8 such intervals, all within the first 7 frames of a burst.
- Against, measured: on 2026-12-05 the gallery's island dialog read 8.1 to 8.5 ms on every interval of one open and one close (`2026-12-05-poco-session.md`); the rest before it is not recorded, so it may have been under 1.1 s. Against, inferred: both apps rest the same time and get the same input. Why the switch would land later in the gallery's frames is not measured. Three readings, all inferred:
  - (a) The gallery's frames come earlier after the input. On the Pixel its first present is 3 ms (push) and 10 ms (pop) ahead of the twin's (§12.1). More of its first frames then fall before the switch, and the count penalises speed.
  - (b) The twin's window gets a boost the gallery's does not. On Android 15 and later `ViewRootImpl` votes frame-rate categories on touch and during transitions. The gallery's one view never draws (`HostActivity.kt`, `Window.takeSurface`, `hardwareAccelerated="false"`). Probe R3 of the spec, which asks whether those boosts land on our layer, is not run.
  - (c) HyperOS's own refresh policy keys on the toolkit (`is_smart_fps=1`, measured; how it decides is not known).
- The pop is sent as `input keyevent BACK` 2 s after the tap, the push as a tap (read, `compare.sh`, `input_transition`). The Back falls inside SurfaceFlinger's 3 s touch timer, so whether a touch boost covers pops is not known: the push and pop split does not decide C1. The panel's period per frame (M2, M3) does.

**C2. The push's motion counts from the finger's `Up`, the twin's from its first frame.** Rank 2, for the feel; it adds no missed refresh.
- Read: `Navigator::push` starts its ticker inside the tap's handler (`crates/framebind-widgets/src/navigator/mod.rs`). A ticker started in `App::pointer` gets "the time since the event's time" on its first call, capped at 64 ms (`crates/framebind-core/src/animation/mod.rs`, `ticker`).
- Computed (inferred size): the spring is stiffness 700, ratio 1 (ω = 26.5 per s). A first frame 16 ms after the `Up` already shows the page 7% in, 30 ms after it 19% (about 240 px of 1,268), and the 64 ms cap 50%.
- Inferred: Compose's `AnimatedContent` starts its clock at the first frame that runs it, so its first visible step is about 2% (8.3 ms). A large first step reads as a jump, which matches "rushed" on the island dialog (2026-12-05) and "less smooth" here. The `Up`-to-frame time on the Poco is not measured.
- A pop started from Back has no event time, so its first call gets 0 (read, same doc).

**C3. CPU clock and placement after a rest, with no performance hint.** Rank 3.
- Read: no `APerformanceHint`, `PerformanceHintManager` or ADPF anywhere in `crates/`, `android/` or `framebind/` (grep, 2026-12-08). The UI thread is Android's main thread, driven by `Choreographer.postFrameCallback` (`HostActivity.kt`, `requestFrame`). The render thread `framebind-render` sleeps on a condvar between packets (`crates/framebind-host/src/render_thread/mod.rs`, `wait_for_work`).
- Inferred: HWUI opens a hint session for the UI thread and RenderThread, reports each frame's work against the period, and sends a load reset when a frame follows an idle gap. After 1.6 s asleep, our threads start their first frames with decayed utilisation, possibly on a small core at a low clock. With a budget of 8.3 ms a few slow frames read as misses; on a 60 Hz Pixel they do not.
- Against, measured: the gallery spends less CPU per frame (4.49 against 6.80 ms over the window). Against, inferred: MediaTek's power HAL boosts the CPU on touch for every app; how long that boost lasts, and so whether it reaches the pop 2 s later, is not known.

**C4. Work done on a push's first frame only.** Rank 4.
- Read: each push makes a new screen id and builds its page in a new scope, so the text page's elements and layout are built on the first frame of every push. New glyphs and uploads come only on the first push, and the scenes are recycled (`RenderThread::take_spare_scene`). A pop builds nothing.
- Against: a slow first frame delays itself, which the rest gap hides. It shows as a miss only if it delays the next frames too. Cost on the Poco is not measured. Predicts misses at pushes only.

**C5. A frame inside the first 8 that submits no packet.** Rank 5.
- Read, the precedent: `docs/status.md` ("Baseline defect: one slow frame at a fling burst start", 2026-11-19) found that an `Up` handled after a vsync's timestamp but before its `doFrame` gave that frame no motion, so `App::frame` returned nothing and `draw_frame` submitted no packet (`crates/framebind-host/src/host/mod.rs`, the `None` branch). The fix counts the fling from the `Up` (D-ANIM-06, update of 2026-11-20).
- Here: a push whose `Up` lands after the vsync's timestamp gets a first step of 0 (the step is never negative), and a pop's first step is 0 by design. A hole needs a presented frame before it (a press shown at `Down`, for example), so it is possible, not shown.
- Against, measured: those misses were 24.7 to 24.8 ms, three refreshes, after a drag; these are 16.6 ms, one refresh, after a tap or a key.

**C6. The GPU clock ramping up from idle (Mali on MT6899).** Rank 6. Inferred only. Both apps pay it; the twin's per-frame GPU work is not known on the Poco. Inferred: HWUI's session also reports GPU work on recent Android, so its GPU clock may be raised sooner; F4's `gpu` flag (API 36) is the matching call. Whether the phone exposes a GPU frequency to a shell trace is not known (the Pixel's batterystats `GPU-DVFS` lines read 0).

**C7. The frame path itself.** Rank 7.
- Read: no other first-frame-only work was found in the path: input (`onTouchEvent` to `nativeTouch`), `HostCore::frame`, `RenderThread::submit`, a FIFO swapchain (`vulkan/swapchain.rs`), and fence wait, acquire and present (`vulkan/frame.rs`).
- The idle-gap rule of partial redraw (`vulkan/partial/mod.rs`, 50 ms) runs only with the lab stage on.
- The parked render thread's wake is part of C3.

## 3. Measurements on the Poco

Release builds of one commit for both apps, battery above 20%, as `compare.sh` checks. Every step needs the maintainer's word that the phone is free (rule 16). Before the session record `settings get system min_refresh_rate`, `peak_refresh_rate`, `is_smart_fps`, the animation scales and `debug.framebind.renderer`.

**M0, no phone (do first).**
- (a) `compare.sh` keeps no per-frame presents and no per-burst rows (read). The change: an option that writes each window's joined presents with a burst index to a file beside the raw TSV. For `page:transition` it also prints `slow_at_burst_start` for odd bursts (push) and even bursts (pop). Tests in `scripts/compare-test.sh` on a handmade fixture.
  - 2026-12-08: built (the maintainer approved it the same day). `page:transition` writes `<raw>-frames-<invocation start>-<app>-run<N>.tsv` (a row per presented frame: burst, push or pop by the burst's number, frame in the burst, present time, interval to the frame before, the poll's refresh period, long or not, counted in `slow_at_burst_start` or not) and one summary line per app and run in `<raw>-bursts.txt` (first interval of a push and of a pop, median and 90th percentile; the intervals over 1.5 periods in each; and `slow_at_burst_start` split into push and pop, which sums to the raw row's). It is always on for that scenario, not an option. The period is the 0.5 s poll's, so the file separates a 60 Hz interval from a skipped 120 Hz refresh only as well as that poll does, and a panel that changes rate between two polls is not caught. Tests: `scripts/compare-test.sh`, fixtures `handmade-bursts-*.txt`. Not run on the phone.
- (b) A `framebind-test` test: tap "Open" with the fake clock, first frame 16 ms after the `Up`, assert the page's offset. This gives C2's first step exactly, device-free.
- (c) A host test for C5 on `framebind_host::testing`'s fake backend: a tap ("Open") and a Back, each with the `Up` or key placed before and after a vsync's timestamp, and with and without a frame drawn at `Down`; once a burst has presented, every one of its first 8 frames submits a packet.

**M1, three interleaved runs, settings as found (about 12 min).** `scripts/compare.sh run page:transition --apps gallery,compose --runs 3`, then `scripts/compare.sh summarise <raw.tsv>`.

**M2, the panel held at 120 Hz (about 15 min).**
1. Record the values listed above.
2. `adb shell settings put system min_refresh_rate 120.0`.
3. Check at rest that `adb shell dumpsys SurfaceFlinger | grep -i -E 'activeMode|refresh'` reads 120 Hz.
4. Run `scripts/compare.sh run page:transition --apps gallery,compose --runs 3 --raw benchmarks/results/android/raw/2026-12-XX-compose-page-transition-120.tsv`.
5. Restore: `adb shell settings delete system min_refresh_rate` (it was unset on 2026-11-16; put back the recorded value if it was set), read it back, and check that the panel reads 60 Hz at rest again.

If HyperOS ignores the setting, the maintainer sets Settings, Display, refresh rate to 120 Hz by hand and back to the recorded choice afterwards.

**M3, a Perfetto trace across one run of each app (about 10 min, plus reading).**
- The config is probe 4's (`android/lab-energy/src/androidTest/assets/probe4-0-sched-config.sh`) with these changes:
  - ftrace adds `sched/sched_waking` and `power/gpu_frequency`, and atrace categories `gfx`, `view`, `input` and `freq` with `atrace_apps: "dev.framebind.gallery"` and `"dev.framebind.composetwin"`;
  - data source `android.surfaceflinger.frametimeline`;
  - buffer 0 of 131,072 KB with `write_into_file: true`, `file_write_period_ms: 2500` and `duration_ms: 420000`.
- Saved as `<scratch>/first-frame.pbtx`.
- Commands:
  1. `adb shell 'perfetto --background --txt -c - -o /data/misc/perfetto-traces/fb-first-frame.perfetto-trace' < <scratch>/first-frame.pbtx`
  2. `scripts/compare.sh run page:transition --apps gallery,compose --runs 1`
  3. `adb shell killall -INT perfetto` (or wait the 7 minutes)
  4. `adb pull /data/misc/perfetto-traces/fb-first-frame.perfetto-trace <scratch>/`
  5. `adb shell rm /data/misc/perfetto-traces/fb-first-frame.perfetto-trace`
- Reading, per burst, frames 1 to 8:
  - the panel's period at each present, from SurfaceFlinger's vsync counter tracks in `gfx` (inferred source; confirm on the first trace);
  - the gallery's main thread inside `Choreographer#doFrame` (the `view` slices wrap `nativeFrame`) and the `framebind-render` thread; the twin's main thread and `RenderThread`;
  - for each: CPU number, clock, the time from waking to running, and the running time;
  - the GPU clock if the event exists.
- The gallery's layer has no frame timeline (`totalTimelineFrames = 0`, §12.2) and it writes no trace sections (read), so its frames are placed by thread slices and SurfaceFlinger's display frames.
- The reader extends the Perfetto decoder of `scripts/lab-energy-cpu.ts` (bun, tests on traces built by `lab-energy-test-support.ts`). The Perfetto UI is a new tool and needs the maintainer's word.

**Restoring the phone.**
- `scripts/phone-restore.sh` (renderer property, timestats, stay-awake, apps stopped).
- The refresh setting as in M2, read back, and the trace file deleted.
- Each recorded value read back and compared, as in the 2026-12-06 session.

**What each cause predicts:**

| Cause | M1 push / pop split | M2 at 120 Hz | M3 |
| --- | --- | --- | --- |
| C1 (a), gallery earlier | not known | gallery's count falls to the twin's | late intervals are 60 Hz periods; the gallery's frame 1 comes earlier after the input |
| C1 (b), (c), toolkit boost | not known | as (a) | the panel reaches 120 Hz earlier in the twin's burst |
| C2, first step | no effect on the count | no effect | none; only M0 (b) and by eye |
| C3, CPU | both | count stays | gallery threads on small cores or low clock for frames 1 to 8, the twin's not |
| C4, page build | pushes only | count stays | long first `doFrame` of pushes only |
| C5, no packet | M0 (c) fails | count stays | a `doFrame` with no `framebind-render` work inside a burst |
| C6, GPU | both | count stays | GPU clock low at frames 1 to 3 in the gallery only |

## 4. Fixes, ranked by what the measurements show

**F1, the measure (always; small).**
- The M0 (a) change, so that `slow_at_burst_start` splits push from pop and keeps the frames.
- If M2 shows C1 (a), the 60 Hz starts are a design difference of the panel, not a defect. Record it as such, with the maintainer's word, and read the transition's frames from M2 runs.
- No public name, no Gradle change, no dependency. Tests: `compare-test.sh` fixtures.

**F2, a frame-rate vote on `Down`, if C1 (b) or (c) (medium).** Dropped (2026-12-08): M3 shows the touch boost starts the switch 0.1 to 7.3 ms after the input, and the gallery's window already votes at `Down` (section "M3, read"), so a vote starts nothing earlier.
- `ANativeWindow_setFrameRate` (API 30, so callable directly through `ndk-sys` at minSdk 30), from Rust on the window `framebind-android` already holds (`src/lib.rs`, `Window(ndk::native_window::NativeWindow)`), cleared at rest. The call runs inside the touch's JNI call, on the main thread.
- This departs from the frame-rate spec's route A (§5.1: Kotlin's `Surface.setFrameRate` through the request queue), for D-PLUGIN-15 (Rust first). It keeps the spec's open question (§5.2, "Thread"): whether a vote is safe while the render thread presents into the same surface is not documented.
- Measured limit: this phone ignores `DEFAULT` and `AT_LEAST`, and obeys `FIXED_SOURCE` (spec §5.3; 120 itself not tried). How fast a vote moves the panel is probe R2, not run. If it is no faster than the touch, this fix gains nothing.
- It pulls part of R-CORE-1 (D-ANIM-05, planned for phase 3) forward: the maintainer's word. No new public name (Android host only), no Gradle change, no dependency.
- Tests: host tests with `framebind_host::testing` that the vote is sent at `Down` and cleared at rest, nothing per steady frame (heap count 0, rule 11).
- Measured as M1 against the twin, 3 runs.

**F3, the push counts from its first frame, if the feel is the target (small).**
- The navigator starts its spring so the first frame shows step 0, as Compose does. It changes no fling.
- Caveat: a first step of 0 is the shape of the 2026-11-19 hole (C5), which D-ANIM-06's update of 2026-11-20 closed for flings by counting from the `Up`. The first frame must still submit a packet (the new page is built in it), or it must be the burst's first present.
- No new public name if the start moves inside the navigator; a `Ticker` option would be a new name in `framebind-core` (public-API list).
- Tests: M0 (b) turned around: the first frame after a tap shows the page at the edge. M0 (c): every frame of the burst submits a packet. The existing navigator tests keep their timings from the second frame.
- Measured by eye beside the twin, and by a slow-motion camera filming both screens (`FLAG_SECURE` blocks a screen recording of the gallery).
- Needs the maintainer's word: it changes motion timing.

**F4, a performance hint session, if M3 shows C3 (medium to large).**
- Calls, by API level:
  - `APerformanceHint_getManager`, `createSession`, `updateTargetWorkDuration` and `reportActualWorkDuration` (API 33);
  - `setThreads` (34);
  - `reportActualWorkDuration2` with CPU and GPU time (35);
  - `notifyWorkloadReset(cpu, gpu)` (36) at the first frame after a rest, or at `Down`.
- The `notifyWorkload*` calls are the ones that act before a frame, and they exist on API 36 only. On 33 to 35 the reports only react after slow frames.
- Reaching API 33 with minSdk 30: a call through `ndk-sys` leaves a strong undefined symbol, and bionic resolves symbols when it loads the library, so the library would not load on API 30 to 32 (inferred). Check it device-free: `llvm-nm -D --undefined-only` on the built `.so` must list no `APerformanceHint_*` symbol. Instead, `dlsym` from `libandroid.so` behind `android_get_device_api_level()`, declared by hand as `prctl` is: `unsafe` in `framebind-android`, and rule 9's text gains it.
- Where it lives: the render thread is in platform-free `framebind-host` (rules 23 to 25). So `framebind-host` gets a small port (thread start with its id, frame start and end, rest ended), and `framebind-android` implements it; Apple is a no-op.
- Names and dependencies: no name in the six checked crates; new items in `framebind-host` and `framebind-android` only. No Gradle change, no new dependency.
- Nothing is sent at rest; the `AWorkDuration` is made once (rule 11). Heap-count and at-rest tests on the fake backend.
- A lab key in `debug.framebind.renderer` turns it off, for an A/B in one APK (as `dim=blend` does). Measured by M1 runs with the key on and off against the twin, and by M3's clocks.

**F5, a cheaper first frame of a push, if M3 shows C4.** Cost not known until M3 gives the first `doFrame`'s length and what fills it. No design before that. Test: a heap and time budget for building the text page in `framebind-gallery`'s tests. Measure: M1 with the push and pop split against the twin.

**F6, the missing packet, if M0 (c) fails (small).** The frame draws what it built even with a step of 0, as the 2026-11-20 fling fix did. No public name. Test: M0 (c). Measure: M1, 3 runs.

**Recommended:** F1 and M0 (b) and (c) now (no phone), then one session of about 40 minutes with M1, M2 and M3. Choose among F2 to F6 from the results.

## 5. Questions for the maintainer

1. Is the phone free for about 40 minutes, release builds, with the refresh setting changed for M2 and restored after?
2. May `compare.sh` write per-frame presents and split pushes from pops (F1)?
3. Is the feel judged with the panel held at 120 Hz, or as the phone ships (60 Hz at rest)?
4. If C1 (b) holds: pull the `Down` vote of R-CORE-1 forward (F2)?
5. F3 makes a push count from its first frame rather than the `Up`: acceptable for the navigator?
6. F4 adds `dlsym` and `unsafe` to `framebind-android` and a port to `framebind-host`: acceptable if M3 shows cold clocks?

## M3, read (2026-12-08)

Desk work on the recorded trace only: no `adb`, no phone. Labels as in §1.

**The reader.** `scripts/first-frame-trace.ts` (tests `scripts/first-frame-trace.test.ts`, 18, on traces built in the test file from `lab-energy-test-support.ts`'s writers). `bun scripts/first-frame-trace.ts <trace> <gallery frames.tsv> <compose frames.tsv>`.
- It reads the file one packet at a time through a 16 MiB buffer, in two passes: a census of processes and threads, then the two apps' events, SurfaceFlinger's prints, the input dispatcher's events, the clocks and the frame timeline. Measured on the 357 MB trace: 9 to 61 s, peak resident set 242 to 363 MB (`/usr/bin/time -l`, three runs).
- Alignment, measured: boot minus monotonic clock 516,649,488,403,390 ns from 79 clock snapshots (spread 1.2 µs); bursts matched by their rest gaps (largest difference 8.9 ms gallery, 12.4 ms twin); every present of the frames files lies within 0.5 ms of the end of an actual display frame of the frame timeline (873 of 873 gallery, 911 of 911 twin).

**The panel was not held at 120 Hz (measured).** SurfaceFlinger's `ActiveModeFps` counter reads 60 at the input of 17 of 20 gallery bursts and 18 of 20 twin bursts. In each, its policy prints `120.00 Hz (Touch Boost)` 0.1 to 7.3 ms after the input dispatcher published a Down, Up or Back key event of the burst, then a pending mode, `period confirmed` (16 to 50 ms before the first present), `finalizeDisplayModeChange` and `setRenderRate 120.00 Hz` (6 to 39 ms before it). The M2 files hold 25 ms intervals at frame 2 (gallery 2, twin 5), which this switch produces: inferred, M2's panel rested at 60 Hz too. The 60 Hz trace, as contrast: no switch, no long interval, no early frame.

**The 9 long intervals of the gallery's pushes, by cause (measured; frames 1 to 8 of each burst; "slow" in `compare.sh` also counts frame 9, which held none here):**

| Cause | Gallery push | Gallery pop | Twin push | Twin pop |
| --- | --- | --- | --- | --- |
| A. The app's vsync callbacks stop during the switch | 4 (bursts 1, 3, 7, 9) | 0 | 1 | 1 |
| A'. Frame 2 shown a refresh after its expected time, during the switch | 1 (burst 17) | 0 | 0 | 0 |
| B. A run of early presents ends | 4 (bursts 9, 11, 13, 19) | 0 | 0 | 0 |
| The frame queued late (`app late`) | 0 | 0 | 0 | 0 |

**A. A gap in the vsync callbacks during the mode switch: both apps.**
- Measured, gallery burst 1: its first callback runs 20.1 ms before the first present, at render rate 60. At `period confirmed` SurfaceFlinger moves the pending app vsync 5.26 ms later (its `schedule nextVsyncTime-app` prints before and after). The next callback runs 22.3 ms after the first, with no callback between, and frame 2 is shown 24.7 ms after frame 1. Bursts 3 and 7 are the same (moves of +4.77 and +4.61 ms).
- Measured: the move is later in exactly the four bursts with this 22 ms gap (gallery 1, 3, 7; twin push 1, +2.11 ms) and earlier in the other 31 bursts with a switch (by 8.5 to 11.8 ms, one by 0.4 ms). Bursts 9 and 17: the callback after the early one aims at the 60 Hz grid (16.7 ms on), and `setRenderRate 120` 7 ms before the present does not move it. In burst 9 that is the long interval; in burst 17 frame 2, drawn for the early callback, is shown 8.5 ms after its expected time, and the long interval comes before the gap.
- Inferred: the choice of the vsync is SurfaceFlinger's (AOSP code, not read here), and the app has no part in it. Gallery 4 of 10 pushes against twin 1 of 10 (5 with burst 17) is one run (Fisher p 0.30; 0.14 with burst 17), not shown to differ.
- Measured, why the twin hides the gap more often (frames chained by the twin's `DrawFrames <vsync id>` slices): its frame 1 queues 7.6 to 17.3 ms after its callback (the gallery's 1.9 to 5.6), so it is often shown late. In 6 twin pops a callback gap of 12.8 to 15.3 ms falls between frames 1 and 2 with no long interval: frame 1 is shown 6.3 to 17.2 ms after its expected time and frame 2 late as well, so the presents stay 8.3 ms apart. In 2 twin pushes (5, 15) the first callback after the input is shown in no frame, and a gap of 13.9 and 15.7 ms falls before the first present, where `slow_at_burst_start` does not look. The gallery's first present comes from its first callback in 20 of 20 bursts. This is C1 (a): the gallery's quick first frame leaves the switch's gap visible.

**B. Early presents: the gallery only.**
- Measured: 16 of 80 gallery push frames are shown 8.0 to 8.4 ms (one refresh) before the expected presentation time that SurfaceFlinger's `postEvent` gave their vsync id. They form 4 runs, each from frame 1, and each run ends with a frame shown at its expected time; that interval is 16.5 to 16.6 ms. Twin: 0 of 80 push frames and 0 of 80 pop frames. Gallery pops in M3: 0 of 80.
- Measured: the early frames queued 0.9 to 2.5 ms after their vsync callback (one at 3.2); the four frames that ended a run queued 2.8 to 3.3 ms after it. The runs came in the four pushes whose first frame ran at render rate 120.
- Another reading, not ruled out: the twin's frames queue later after their callback (frames 2 to 8: mean 3.5 ms in pushes and 3.9 ms in pops, the gallery's 2.2 and 2.1), so they may rarely be ready for the earlier composition. F7 below does not depend on which reading holds.
- Measured: the frame timeline holds 1,020 surface frames for the twin's window layer and none for the gallery's (20 for its splash screen).
- Inferred (AOSP behaviour, not read here): HWUI tags each buffer with its vsync id, and SurfaceFlinger holds such a buffer until its expected presentation time. The gallery's Vulkan buffers carry neither a vsync id nor a desired present time, so SurfaceFlinger shows each at the first composition after it is ready. A frame ready early enough is shown a refresh early. Once one frame misses that composition, the queue holds a buffer and the frames after it stay on time, so a burst has at most one such step, at any frame.
- Inferred, M1 and M2 (positions in the frames files): gallery slow intervals at frames 4 to 9: M1 push 9 and pop 8, M2 push 4 and pop 8; the twin's are all at frames 2 and 3 in every run. Cause A gives frame 2 or 3, so B is the likely cause of most of the gallery's pop starts, which M3 did not show.

**Ruled out for M3 (measured, frames 1 to 8, slow against normal push bursts).**
- C3: wake to run 0.10 against 0.08 ms (median, main thread), 0.13 against 0.09 ms (render thread); run time 0.78 against 0.69 ms and 1.26 against 1.26 ms; clock 1,500 against 1,700 MHz and 1,200 against 1,100 MHz; every push frame ran on the clusters whose top is 3,000 or 3,250 MHz.
- C4: no frame queued more than a period after its callback; the gallery's main thread runs 1.3 to 2.2 ms on frame 1 of a push.
- C5: every present chains to a queued buffer, and the gaps of A have no callback inside them.
- C6: the GPU read 26 or 260 MHz at frame 1 in slow and normal bursts alike.
- C1 (b), corrected: the gallery's window does vote (`ViewRootImpl#setFrameRateCategory high hint, reason touch` at each Down), and the touch boost covers the Back key too (8 of 10 gallery pops start a switch).

**Causes, ranked.** 1. B, early presents, the gallery only: 4 of the 9 M3 push intervals and, inferred, most of M1's and M2's. 2. A and A', the mode switch: SurfaceFlinger's vsync gap, both apps, 5 of the 9; the twin's late first frame hides it more often.

**Recommended fix, F7: give each present the expected presentation time of its vsync.**
- How: `VK_GOOGLE_display_timing`, a `VkPresentTimesInfoGOOGLE` chained to `vkQueuePresentKHR` beside the fence and region infos already chained in `crates/framebind-render/src/vulkan/frame.rs`, its `desiredPresentTime` the frame's expected presentation time. The time comes from `Choreographer.postVsyncCallback` (`FrameData`, preferred frame timeline, API 33) passed with `nativeFrame`, or from `AChoreographer_postVsyncCallback` and `AChoreographerFrameCallbackData_getFrameTimelineExpectedPresentationTimeNanos` (NDK, API 33). minSdk is 30, so API 30 to 32 keep today's presents (an `SDK_INT` check in Kotlin, or `dlsym` and `unsafe` in `framebind-android` on the Rust route, which D-PLUGIN-15 prefers).
- Cost: small to medium. The frames now shown early (16 of 80 pushes) are shown a refresh later, as the twin's are; no work and no heap operation per frame (one struct on the stack).
- Needs the maintainer's word: a public name (the time travels in `FramePacket`, whose fields are public in `framebind-render`: the public-API list and a breaking change for code that builds it with a struct literal), the Kotlin frame callback change, and the device extension. No Gradle change, no dependency; `unsafe` stays inside the existing present block (plus `dlsym` on the Rust route).
- Not known (inferred risks): whether the Poco's Vulkan device lists `VK_GOOGLE_display_timing` (Android's loader implements it for every driver), and whether SurfaceFlinger holds a buffer with a desired present time as it holds one with a vsync id. One probe on the phone answers both before any build.
  - Answered for the first (read 2026-12-08 by the controller): the Poco's `vkjson` of 2026-11-26 (`benchmarks/results/android/2026-11-26-poco-vkjson.json`) lists `VK_GOOGLE_display_timing` among `devices[0].extensions`. The second stays open: the lab key's A/B on the phone answers it.
- Tests: a host test on `framebind_host::testing`'s fake backend that a frame's expected time reaches its packet and that a frame with none sends none; the backend chains the info only on a device made with the extension; the steady-frame heap count stays 0 (rule 11); a lab key in `debug.framebind.renderer` turns it off for an A/B in one APK.
- Measure: an M3 trace read with this reader: `early_frames` 0 and no `early present ended`; then `compare.sh run page:transition --runs 3`, gallery against the twin, pushes and pops split, with the panel as shipped.

**For A, no app change is recommended.** The touch boost starts the switch 0.1 to 7.3 ms after an input event is published (measured), so a vote at Down (F2) starts nothing earlier (inferred). Keeping the panel at 120 Hz at rest is the only app-side lever and costs power at rest (inferred). F1 applies: record A as SurfaceFlinger behaviour both apps share, and read `slow_at_burst_start` with this split.

## F7, the build (2026-12-08)

The maintainer chose to build F7 and the Rust route (NDK `AChoreographer`, `dlsym` and `unsafe` in `framebind-android`; D-PLUGIN-15) on 2026-12-08. On Android 13 and later this moves the vsync callback that drives frames from Kotlin's `Choreographer.postFrameCallback` to Rust. API 30 to 32 keep today's path.

**What SurfaceFlinger does with a wanted present time (read in AOSP `main`, 2026-12-08, by the controller).**
- `vulkan/libvulkan/swapchain.cpp`, `SetSwapchainFrameTimestamp`: a non-zero `VkPresentTimeGOOGLE.desiredPresentTime` becomes `native_window_set_buffers_timestamp`, and the first such present turns on the window's frame timestamps.
- `libs/gui/BLASTBufferQueue.cpp`: a buffer whose timestamp is not automatic carries it as the transaction's `setDesiredPresentTime`.
- `services/surfaceflinger/SurfaceFlinger.cpp`, `transactionReadyTimelineCheck`: a transaction is not ready while `desiredPresentTime >= expectedPresentTime` (and under 1 s ahead). So a frame that sends exactly its vsync's expected time `E` waits for the composition after `E`: one refresh late.
- The same function holds an automatic-timestamp buffer with a vsync id (HWUI's) through `frameIsEarly`: early when its predicted present is at least half the minimum frame period after the composition's.
- **So the time sent is `E − P/2`,** `P` being the vsync period: held at the composition before `E` and ready at `E`. This is the test SurfaceFlinger already applies to the twin's frames. A frame that misses `E` is shown at the next composition, as today.

**Design.**
1. **`framebind-render`.**
   - `Backend` gains a provided method, `draw_at(&mut self, frame: FramePacket, desired_present_ns: Option<u64>)`, whose default calls `draw`. `FramePacket` does not change, so the Metal backend and every packet literal stay as they are (the other session has the Metal files open).
   - `VulkanBackend` asks for `VK_GOOGLE_display_timing` when the device lists it and the stage is on. It chains one `VkPresentTimesInfoGOOGLE` beside the fence and region infos when the frame has a time.
   - A new `RendererStage::PresentTiming`, on by default, is the lab key for an A/B in one APK. The enum is `#[non_exhaustive]`.
2. **`framebind-host`.** `RenderThread::submit_at(packet, desired_present_ns)`, with `submit` calling it with `None`. `HostCore::frame_at(now_ns, accessibility, desired_present_ns)`, with `frame` unchanged for `framebind-apple`. The time travels with its packet through the render thread's channel.
3. **`framebind-android`.**
   - `AChoreographer_getInstance` is linked directly (API 24).
   - `AChoreographer_postVsyncCallback` and the `AChoreographerFrameCallbackData_*` getters are found with `dlsym` once, through `extern "C"` declarations of `dlopen` and `dlsym`, with no new dependency.
   - The callback's `data` is an `Arc` of a vsync slot, from `Arc::into_raw`: no allocation per frame. The callback takes it back with `Arc::from_raw` in every case, because a posted callback cannot be removed.
   - The slot holds the current generation. A cancel (Kotlin's `removeFrameCallback` places) or the host's destroy moves it on, and a callback whose generation is stale does nothing.
   - A current callback works out `E` (the preferred timeline's expected presentation time) and `P` (the next timeline's `E` minus it, or no time when there is no next one). It keeps `E − P/2` for the frame, then calls the activity's frame method through JNI with a method ID cached at create.
   - `nativeFrame` hands the kept time to `HostCore::frame_at` when its frame time matches.
4. **Kotlin.** `HostActivity.requestFrame` posts through Rust on API 33 and later. The delayed (deadline) callback stays on Java's `postFrameCallbackDelayed` and its frame sends no time. A late callback after `onStop` or surface loss draws nothing (D-SEC-10).

**Tests** (first, each seen failing):
- the `E − P/2` function: preferred index, no next timeline, a period change;
- the generation guard: post, cancel, a stale callback, destroy;
- `submit_at` on the fake backend: the time reaches `draw_at`, and a frame without one sends none;
- the steady-frame heap count stays 0 (rule 11);
- the stage key parses and turns the time off.

**Measure** (phone, the maintainer's word):
- an M3 trace read with `scripts/first-frame-trace.ts`: `early_frames` 0 and no `early present ended`, and no frame shown later than its expected time that was on time before;
- then `compare.sh run page:transition --runs 3`, stage on against the twin and stage off against stage on, pushes and pops split, with the panel as found.

**As built (2026-12-08; one review, one fix round; every check passes).**
- All six NDK functions, `AChoreographer_getInstance` included, are found with `dlsym`: cargo-ndk links against the platform 21 stubs, which lack it.
- The upcall is `Choreographer.FrameCallback.doFrame(J)V`, which `HostActivity` implements; `nativeVsyncStart(host, activity)` caches the global ref, the VM and the method ID once.
- No time is sent when the gap to the next timeline is over `MAX_PERIOD_NS` (50 ms).
- From the review:
  - Android's `Surface` keeps the last wanted time for every later buffer (`Surface.cpp`), so a redraw, a purge present or a deadline frame after a timed present would carry the old time. The backend now remembers whether the window's time is set, and the next untimed present sends `AUTO_PRESENT_TIME_NS` (`1 << 63`, which libvulkan's cast makes `NATIVE_WINDOW_TIMESTAMP_AUTO`). `plan_present_time` decides it (12 tests).
  - A callback whose call into Kotlin did not run posts again, so the frames never stop.
  - The post and cancel flags moved to `FrameScheduling.kt` (14 tests).
- `timing=0` turns the extension and the time off, so libvulkan's frame timestamps stay off too; frames still come from the Rust callback on API 33 and later, so the A/B is time on against time off on the same callback.
- Not run on a device: the NDK callback, the call into Kotlin, the Vulkan present with a time, and the reset to automatic.

**Measured on the Poco (2026-12-10, [results](../../benchmarks/results/android/2026-12-10-poco-f7.md)).**
- SurfaceFlinger's trace holds 1,041 `not current desiredPresentTime` slices, one per held gallery frame, the wanted time about 4.15 ms (half a 120 Hz period) after the composition it waits through; none waited twice.
- Late first frames over 3 runs: gallery push 6 and pop 3 of 30, the Compose twin 7 and 3; with `timing=0` the gallery's were 10 and 16.
- CPU per presented frame 3.66 ms with F7 on against 4.16 off (medians), and missed refreshes 3 a run against 10.
- Open: a clean set of 3 runs in one invocation over a cable. (The reader's alignment of the gallery under F7 is fixed, below.)
- Reader, 2026-12-10 (measured on `lab-keep/phone-12-10/fb-f7.perfetto-trace`): the alignment did not fail for lack of `doFrame` slices; the queue bursts do not use them. It failed because the reader ended a queue burst at a 1 s gap and the frames file has rests of 928 ms (bursts 1 and 2) and 878 ms (bursts 11 and 12), so those pairs merged into queue bursts of 88 and 87. The reader now ends a burst at the frames file's shortest rest less 50 ms, at most 1 s: 20 of 20 bursts align (largest rest-gap difference 9.0 ms), 885 of 885 presents lie on a display frame. The 2026-12-08 trace reads the same line for line.
- Reader, same trace, frames 1 to 8 of 20 bursts (160 frames, none chained to a `doFrame`): SurfaceFlinger held 72 of 80 push frames and 69 of 80 pop frames (`not current desiredPresentTime` slices matched by wanted time to the frame's present, none held twice), the hold (wanted minus expected) 0.42 to 5.78 ms, median 4.17 ms. Early presents, vsync gaps and vsync-to-queue times are printed as not measurable for these frames, not as 0.
