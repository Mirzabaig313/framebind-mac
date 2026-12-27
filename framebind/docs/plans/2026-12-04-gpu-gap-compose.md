# The GPU gap to Compose on the feed and the transition: diagnosis and fix design

Date: 2026-12-04. Status: diagnosis and fix design; nothing is built. No renderer, widget or lab code changed. The host experiments ran in a scratch copy of the workspace, which is deleted.

## 1. The problem

On a Pixel 8 in Firebase Test Lab (probe 8, run `matrix-2amvdda7myycu`, [results](../../benchmarks/results/android/2026-12-03-pixel8-feed-rerun.md)), the gallery's GPU rails read above the Compose twin's on two screens, beyond the spread of two arms each:

| Screen | Framebind | Compose | Flutter | Gap to Compose |
| --- | --- | --- | --- | --- |
| Card feed (S2, swipes) | 11.8 mW | 10.1 mW | 14.6 mW | +1.7 mW |
| Page push and pop (S7) | 10.9 mW | 9.3 mW | 14.1 mW | +1.6 mW |

Rule 17 makes this an open defect. The data read here is the run's full download (`.superpowers/sdd/renderer-notes/lab-keep/probe8c/`): the per-arm rail traces, SurfaceFlinger's timestats and `--latency` dumps of each app's layer, the gallery's log lines and the arm metadata.

## 2. Summary

| Screen | Cause | Share of the gap | Status |
| --- | --- | --- | --- |
| Feed | Every second swipe ends its fling at the feed's top edge; when the fling crosses the edge by a fraction of a pixel, the edge spring runs about 20 more frames to a 0.01 dp rest rule | the bounce frames: about 1.2 to 2.0 mW; the net frame surplus: 1.15 of 1.7 mW | The mechanism is confirmed by code and a host replay; the device shows it on one fling (arm 1's last); the number of bounces per arm is inferred |
| Feed | A higher GPU energy per frame (+5%) | about 0.55 of 1.7 mW | Measured; not located |
| Transition | A higher GPU energy per frame (+25%), with fewer frames than Compose | all of 1.6 mW | Measured; not located; the twin draws two layers fewer (section 5.1) |
| Both | The gallery's frame report (two timestamps a frame, an occlusion query a second) runs in every Test Lab arm | unknown | Confirmed by the logs and the code; a confound, not sized |

The working hypothesis of the brief holds in part: the feed's gap is mostly frames, the transition's is all cost per frame. The feed's extra frames are not a longer fling curve: they are the edge bounce's tail. Without the bounces the gallery presents fewer feed frames than Compose (section 4.3), so the frame surplus (1.15 mW net) understates what the bounces cost.

## 3. The floor and the split

The rails are sampled once a second (`S2S_VDD_G3D` and `S8S_VDD_G3D_L2`). Each trace starts about 3 s before its window and ends about 5 s after it, with the app on screen. The quiet seconds there read 1.10 to 1.19 mW in every arm of all three apps (`rails.perfetto-trace`, the seconds before `window_start_ms` and after `window_end_ms`). Not every second outside a window is quiet: the transition arms read 1.9 to 6.2 mW in the first second before the window (the probe's dry push and pop), and arm 1 reads 11.8 mW in the second after it (its last swipe's tail). The GPU floor is therefore about **1.13 mW**, the same for each app. Probe 4's floor arm is not needed for this.

Presented frames, from SurfaceFlinger's timestats of each app's own layer (`totalFrames`, 40 s windows):

| Arm pair | Framebind | Compose |
| --- | --- | --- |
| Feed, pass 1 (arms 1, 2) | 577 | 503 |
| Feed, pass 2 (arms 12, 11) | 535 | 483 |
| Transition, pass 1 (arms 4, 5) | 451 | 471 |
| Transition, pass 2 (arms 9, 8) | 450 | 473 |

GPU energy per presented frame above the floor, `(mW − 1.13) × 40 s / frames`:

| Screen | Framebind | Compose | Flutter | Framebind against Compose |
| --- | --- | --- | --- | --- |
| Feed | 0.768 mJ | 0.728 mJ | 0.954 mJ | +5% |
| Feed, pass 2 only | 0.745 mJ | 0.718 mJ | | +4% |
| Transition | 0.867 mJ | 0.692 mJ | 0.855 mJ | +25% |

The split of each gap, at the floor of 1.13 mW:

- **Feed:** 63 more frames at Compose's 0.728 mJ is **1.15 mW**; 556 frames at 0.040 mJ more each is **0.56 mW**. Sum 1.71 mW.
- **Transition:** 21.5 fewer frames is **−0.37 mW**; 450.5 frames at 0.175 mJ more each is **1.97 mW**. Sum 1.60 mW.

A floor of 0 moves under 0.15 mW between the two parts of each split: the floor is small against the burst power (20 to 47 mW in the seconds with a swipe).

## 4. The feed: the edge bounce's tail

### 4.1 Where the extra frames are

SurfaceFlinger's present-to-present histograms of each app's layer split every swipe into two parts:

| Arm | 33 ms intervals | 16 ms intervals | 1,000 ms and over |
| --- | --- | --- | --- |
| Framebind feed, arm 1 | 322 | 242 | 13 |
| Framebind feed, arm 12 | 320 | 201 | 13 |
| Compose feed, arm 2 | 329 | 160 | 13 |
| Compose feed, arm 11 | 324 | 144 | 13 |
| Flutter feed, arm 3 | 29 | 506 | 13 |

- **The drag is equal.** The probe injects each of the swipe's 27 events with `sync = true` (`ProbeInput.fling`), so each move waits for the app to finish it: the "300 ms" swipe takes about 0.75 s on the device and draws about 23 frames at 33 ms in both apps. Flutter draws its drag at 16 ms (its touch handling is not examined here).
- **The surplus is after the release:** 14.4 to 17.3 frames a swipe at 16 ms for the gallery, 10.3 to 11.4 for Compose. Compose's count holds two 16 ms intervals at the start of some drags (arms 2 and 11 in `--latency`); the gallery's drags have none.
- **The surplus is bimodal.** The `--latency` dumps keep the last 63 frames, which cover the last two swipes of each arm. After the release the gallery draws 10 frames (arm 12, up), 9 (arm 12, down) and **31** (arm 1, down); Compose draws 9 and 7 (arm 11), 8 and 7 (arm 2). The device evidence of a bounce is that one fling; the dumps hold no other down fling with one.

### 4.2 Why: the bounce at the top edge

The feed workload flings up from the feed's top, then down. Both drags are 480 px with the same touch slop, and both flings have the same speed, so every down fling ends at the top edge: within a pixel of offset 0.

In the gallery the host's fling is followed by `Glide` (`crates/framebind-widgets/src/scroll/glide.rs`). When the glide's offset crosses the edge, even by a rounding error, `glide_into_edge` hands the remaining speed to the edge spring (`Scroll::settle`). The spring (`SpringConfig::SNAPPY`, stiffness 700, critically damped) is stepped by `step_bounce` in `scroll/physics.rs`, which stops by `SpringConfig::is_settled`: within **0.01 dp** of the edge and slower than **0.01 dp/s**. A spring 0.37 px past the edge takes about 21 frames to meet that rule, every one of them a full redraw that moves the content by under half a pixel. The navigator stopped its own springs this way until commit `dfa6e876` gave it `settle::is_settled_px` (half a physical pixel, and under half a pixel a frame); the scroll view's edge spring still uses the old rule.

On the device, Compose's down flings draw 7 frames after the release (section 4.1), so they end at the edge with no tail. That its `LazyColumn` moves in whole pixels and stops at the edge is inferred from those counts; the Compose source is not read here.

### 4.3 The host replay

A scratch test drove the gallery's S2 through `TestApp` at the Pixel 8's size (1,080 × 2,400 px, density 2.625, 60 Hz), with the probe's swipe (25 moves 19.2 px and 33 ms apart, the `Up` 1 ms after the last), 14 swipes in turn up and down, and a host fling that reproduces AOSP `SplineOverScroller` (its 100-sample spline, `int` duration and distance, `Math.round` positions) reported as `PlatformFlings.sample` reports it (the lead from the `Up`, the frame time's part below the pinned ms, the `Finished` report at the final position).

| Case | Frames after the release, up | Down | Frames that move under 0.5 px, down | 14 swipes |
| --- | --- | --- | --- | --- |
| Host fling, moves 33 ms apart (the device's spacing) | 10 | **31** (crosses the edge by 0.37 px) | 21 | 287 |
| Host fling, moves 28 ms apart | 11 | 11 (ends at the edge, no crossing) | 0 | 154 |
| In-tree spline (`fling=spline`), 33 ms | 12 | 14 (crosses by 0.01 px) | 4 | 182 |
| Compose's curve, whole-pixel frames only (model) | 9 | 9 | | 126 |

A second run varied the move spacing (30 to 35.25 ms in 8 steps) and the swipe's phase against the vsync (4 steps): 32 runs of 14 swipes, 224 down flings.

| Case | Down flings that cross the top | Frames after the release, down | Frames after the release, 14 swipes, mean |
| --- | --- | --- | --- |
| Today's rule (`SpringConfig::is_settled`) | 140 of 224 (62%) | 10 or 11 without a crossing, 29 to 32 with one | 233 |
| `is_settled_px` with the display's frame interval (16.67 ms) for the speed term | 7 of 224, each settled at once | 9 to 11 | 144 |

- The replay's down fling with a crossing draws **31** frames, the count the device shows for arm 1's last swipe.
- Whether a down fling crosses depends on sub-pixel rounding, so on the device some down flings bounce and some do not.
- The bounce count per arm, from the gallery's own 16 ms bucket: a fling with no bounce draws 9 or 10 frames (arm 12), so 14 flings draw about 133; the buckets of 201 and 242 leave 68 and 109 frames, which is 3 to 5 bounces of about 21 frames among the 7 down flings. The replay's 62% is 4.3 of 7. (The gross difference to Compose, 52 to 74 frames, is smaller, as Compose's bucket holds drag-start intervals the gallery's does not.)
- The fling's length is not the cause: an up fling draws 10 frames against the model's 9 for Compose's curve. That Compose's default fling uses the same spline constants as `OverScroller` is inferred, not read in its source.

Status: the bounce and its frame count are confirmed by code and by the replay, which matches the one device fling that shows it. The number of bounces per arm is inferred from the 16 ms buckets.

### 4.4 The rest of the feed gap: 0.56 mW per frame

Not located. The host cost model (`Scene::cost_for` with the depth path, the Poco's weights in `tests/scene_set/weights.rs`) puts 126 of a feed frame's 181 µs in the five card shadows' rims (438,265 px of shadow shader after the depth test). How Compose's card shadows are drawn on the GPU is not examined here. The frame report's GPU work (section 7) is the other candidate. Both are inferences.

## 5. The transition: cost per frame

### 5.1 What each app draws

Frame counts are equal within 5% (the gallery draws fewer), so the transition's gap is all cost per frame.

The gallery's S7 slide frames at 1,080 × 2,400 (scene set, Pixel 6 configuration, which has the Pixel 8's size and density):

| Frame | Quads | Shadows | Glyphs | Blended dim (share of the surface) | Incoming page's opaque background | Hidden by depth | Modelled GPU time (Poco weights, depth path) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Feed at rest | 9 | 5 | 307 | none | none | 1.86 M px | 181 µs |
| Slide frame 3 | 11 | 5 | 586 | alpha 0.067, 87% | 20% | 2.50 M px | 245 µs, of which the blended class 128 µs |
| Slide frame 6 | 11 | 5 | 1,091 | alpha 0.192, 77% | 60% | 3.17 M px | 152 µs, blended 58 µs |
| Slide frame 9 | 11 | 5 | 1,261 | alpha 0.259, 72% | 80% | 3.50 M px | 111 µs, blended 22 µs |

Every frame of a push draws: both pages (the feed's 4 or 5 cards with their shadows and text, and the text page's 1,107 glyphs), the navigator's dim (`navigator.rs`, the shield of the screen below: black at `DIM × cover`, up to 0.3, over the whole page) and the pushed page's own opaque background (`build_screen`: "the page is opaque (the theme background)"). The navigator's container background and the lower page's background equal the clear colour and are dropped (D-RENDER-12).

Over a whole push (24 frames to rest, 60 Hz) the model gives a mean of **120 µs** a frame with the dim and **93 µs** with `DIM` set to 0: the dim is **23%** of the modelled time.

The Compose twin (`benchmarks/android-compose/.../MainActivity.kt`, `Pages`; `TextScreen.kt`) slides two pages in an `AnimatedContent` with the same spring and the same quarter-width shift, and draws:

- **no dim** over the page below;
- **no background on the text page**: `TextScreen` is a scrolling `Column` with no background modifier, so during the slide its text is drawn over the feed's cards, which show through;
- the root `Surface` background once, both pages' content, and the cards' elevation shadows.

So the twin draws two layers fewer than the gallery in every slide frame, and its slide looks different (text over cards). That part of the gap comes from a twin mismatch, not from a renderer cost; its size is not measured (section 10, item 2).

### 5.2 What the model does not explain

The model ranks a transition frame (120 µs mean) below a feed frame (181 µs); the device ranks it above (0.867 against 0.768 mJ). So the area model does not locate the transition's energy. What the model leaves out, and the slide frames carry more of than feed frames:

- the area the depth test rejects: 2.5 to 3.5 M px against the feed's 1.86 M px (weight 0 in the model, a lower bound);
- pass A's flat area, with its depth writes: 2.4 to 3.6 M px against 1.9 M px;
- 2 to 4 times the glyph instances.

Whether the depth path's rejected and flat fragments cost more on the Pixel 8 than the Poco's weights say is not measured. Section 9 gives the property-only arms that test it.

## 6. Ruled out or not applicable

- **Stage 3 (partial redraw).** It does not help either workload: a feed swipe moves the whole scroll viewport and a slide moves both pages, so every frame's damage is the whole surface. On a device with depth the stage also redraws in full unless `opaque=0` or `depth=0` (`lab_property.rs`). It stays paused.
- **Swapchain and render pass** (`vulkan/swapchain.rs`, `select.rs`, `depth.rs`, `pipelines.rs`): FIFO present, `IDENTITY` pre-transform, usage `COLOR_ATTACHMENT` only (no `TRANSFER_SRC` outside the lab's retention check), one sample (no MSAA), colour `CLEAR` and `STORE`, depth D16 `TRANSIENT_ATTACHMENT` in lazily allocated memory with `CLEAR` and `DONT_CARE`. Nothing here differs from what HWUI does in a way that costs a full-surface pass. The sRGB format is unchanged since the 2026-11-21 investigation and is not tested here.
- **Atlas uploads per push** (inferred, not checked). The atlas is 1,024 px square (`atlas=1024` in the log) and evicts only when full; the feed's and the text page's glyphs are likely to fit, so a push likely uploads nothing after the first. Not counted on the device.
- **The render thread** (`crates/framebind-android/src/render_thread.rs`, `run`): one `draw` per packet, then, with the report on, `publish_frame_report` (CPU only); no GPU work beyond the draw.
- **The fling's curve or length.** The up flings draw 10 frames against the model's 9 for Compose (section 4.3); that both use the same spline is inferred for Compose.
- **The gallery's `frames=` lines.** They are not in the probe's logs for the windows: the statistics window is reset at rest (`Host::reset_stats_at_rest`), and every burst is shorter than the one-second line period. Only the first second after each launch is logged.

## 7. The frame report ran in every Test Lab arm

The gallery turns its frame report on itself (`crates/framebind-gallery-android/src/lib.rs`: `with_frame_report(true)`, since `a4907c54`), and the arm probes set only `open=s2` or `open=s7` (`ArmProbe.kt`, the `heavy` arms; `arm-*-meta.txt`: `property=open=s2`). Probe 8c's gallery log confirms it: `vulkan=1.4 gpu=Mali-G715 … occlusion_precise=1` and a `report … gpu_ns=…` line after each launch. So every gallery arm of probes 3 to 8 wrote two GPU timestamps a frame (`vulkan/timing.rs`) and one occlusion query a second (`vulkan/occlusion.rs`), and walked `Scene::cost` on the render thread each frame. `compare.sh` sets `report=0`; the Test Lab probes do not. The results of 2026-12-01 say "the frame report off" for the probe 5 build (`fdde581d`), whose `lib.rs` has `with_frame_report(true)`; that sentence does not match the code.

Its GPU cost is not measured. It is a confound to remove from the next run, not a located cause.

## 8. The fixes, ranked

Ranked by expected saving against cost. Savings are inferred from section 3's energy per frame unless the line says otherwise.

### F1. Settle the scroll view's edge spring by the half-pixel rule (feed)

- **Expected saving:** the bounce tails, 68 to 109 frames an arm (section 4.3): **about 1.2 to 2.0 mW** at Compose's 0.728 mJ a frame. With the cost per frame unchanged, the feed's frames and GPU then read about level with Compose's. Cost: small.
- **Design:** `step_bounce` (`crates/framebind-widgets/src/scroll/physics.rs`) stops the spring with `settle::is_settled_px(d × px, v × px, frame_ms)` in place of `SpringConfig::is_settled(d, v)`, as `navigator::spring_to` does. `frame_ms` is the display's frame interval, the `dt_ms` the view's ticker passes to `advance`, never the remainder of a frame that `glide_into_edge` and `step_fling` hand the spring (`left`): with the remainder, a fling that reaches the edge late in a frame looks slow and snaps to the edge with no bounce. `advance` keeps the frame's interval for the settle test and steps the spring by the remainder. `Scroll` has no pixel scale: it gains a `px` field (physical pixels per dp), set by the view from `cx.env().scale` when it is built and on each change (`scroll/view.rs`), as the navigator's `Stack::set_scale`.
- **Files:** `scroll/physics.rs`, `scroll/view.rs`, `scroll/tests.rs`, `scroll/view/tests.rs`; `crates/framebind-gallery/src/tests/feed_fling.rs` for the device-shaped regression.
- **Tests first (rule 6):** a view test with the probe's swipe at density 2.625 and 60 Hz, a host fling on the in-crate spline (`scroll/spline.rs` mirrors `OverScroller`), a down fling that ends 0.37 px past the top: at most 11 frames after the release, no frame that moves under half a pixel after the bounce starts, and at rest after (the scratch replay of today's gallery draws 31 frames for such a fling). A negative test: a fast fling that crosses the edge less than 1 ms before a frame's end still bounces (its speed is over 30 px/s, so a whole frame moves it more than half a pixel). A bounce from a real overscroll (release 100 dp past the edge) still returns to the edge exactly, and its frame count drops only by frames that move under half a pixel. The allocation and no-frame-at-rest tests stay as they are (rule 11).
- **Risk:** a bounce ends up to half a pixel early, snapped to the edge; nothing visible. A first scratch trial used the lenient form (the remainder as the interval); of the scroll tests (`cargo test -p framebind-widgets --lib scroll`) it failed only `the_spline_fallback_is_unchanged` (its 20-row case: the pinned frame-by-frame offsets of a fling into the end, whose tail is shorter). The frame-interval form was not run against the scroll tests; it shortens the same tail, so the same test changes. That test's doc says it never changes: **this needs the maintainer's word** (section 10).
- **Fallback F1b,** if the pinned test stays: in `glide_into_edge` (`glide.rs`), a host glide that crosses the edge by under half a pixel ends at the edge with no spring. On this workload it removes the same frames (the replay's crossing is 0.37 px; inferred, not run); it leaves the spline path's and a real overscroll's tails as they are. Files: `glide.rs`, `scroll/view/tests.rs`.
- **Device proof:** one probe 8 run (feed arms, `report=0` for every gallery arm). Expected: the gallery's 16 ms bucket falls from 201 to 242 an arm to about 133 to 145 (Compose: 144 to 160), presented frames from 13.9 to about 11.7 a second (Compose 12.3), GPU from 11.8 to about 9.8 to 10.6 mW (Compose 10.1).
- **Decided 2026-12-04:** the maintainer chose "one rule everywhere": the half-pixel rule ends every spring of the scroll view's bounce (a host-run fling, the spline, a release past an edge), the swipe row and the snackbar, and it is built; F1b is not used. After the review, round two of F1 moved the rule into one function.
  - **One helper (`settle.rs`).** `spring_toward(config, x, v, target, (step_ms, rest_ms), scale)` steps a spring and, when it is at rest, snaps it exactly to the target with no speed. The navigator (`spring_to`), the scroll bounce (`step_bounce`), the swipe row (`Swipe::step`) and the snackbar's spring-back (`spring_back`, a ticker that replaced the core `spring` there) call it. At rest means `is_settled_px` over `rest_ms`, and, for a spring that moves away from its target, a peak `|d| + |v|/(ω·e)` under half a pixel (the bound for a critically damped spring); a spring that moves towards its target is not held by it. `valid_scale` is the one scale check (not finite or not above 0 is 1, as `Env::scale`); the navigator, scroll and swipe use it, and the swipe and the scroll view read `Env::scale` in an effect. The swipe row's slide out counts as out within half a physical pixel of the edge (`OUT_DP`, half a dp, is gone). The navigator's tests pass unchanged.
  - **The frame the rest is judged by (`RestFrame`).** A ticker's first call after a start gets the time since the start, which can be about 1 ms, not a display frame. `RestFrame::judge_by(dt)` returns the longer of this call's time and the one before it (a 60 Hz frame before any call), so a short first call is judged by a whole frame. The scroll view also keeps this frame through the hand-overs at an edge (`advance` stores it, `advance_by` runs the leftover), so a fling that reaches an edge late in a frame is never judged by the leftover. A step of no time leaves the scroll bounce as it is.
  - **Frames, measured in a scratch copy at the old rule and at the new** (60 Hz, 2.625 px per dp unless said): scroll, host fling ending 0.37 px past the start, from the `Finished` report: 23 to 1; the same on the gallery's feed at the Poco's 3.25 px per dp and 120 Hz: 34 to 1; scroll bounce from 100 dp out: 36 to 21; a fast crossing late in a frame (100 dp/s): 29 to 12, it still goes 1.4 dp out. Swipe row: spring-back 0.37 px out 19 to 1; 0.3 dp out at 1 px per dp 21 to 1; let go 100 dp out 36 to 21; the same through the view, at 1 and at 2.625 px per dp: 36 and 36 to 18 and 21; slide out to the handler 21 to 23. Snackbar dropped 16 dp and let go: 31 and 31 to 13 and 15 (at 1 and at 2.625). The 14-swipe replay is not rebuilt here; its numbers stay those of section 4.3 (287 frames, 31 after the release for the down fling that crosses; 233 to 144 a run with the frame-interval form), cited from the investigation.
  - **Re-recorded test:** `the_spline_fallback_matches_its_record` (it was `..._is_unchanged`), 20-row case: 96 frames to 60. The first 59 are the old offsets bit for bit; the 60th is the edge (1,200.0). The 37 frames it drops are within 0.5 dp of the edge and each moves under 0.5 dp. `the_rerecorded_end_differs_only_in_the_tail` keeps the old record and asserts this; the 200-row case and `the_spline_throw_back_is_unchanged` pass unchanged.
  - **Tests:** `settle/tests.rs` (the helper: snap, peak, frame, `RestFrame`, `valid_scale`), `scroll/tests/settle.rs` and `scroll/view/tests/settle.rs` (the scroll bounce, the glide, short first ticks outward and inward, 120 Hz, a zero step, a bad scale), `swipe/tests/settle.rs` (spring-back, scale, large swipe, short first ticks, slide out, the view's scale), `tests/snackbar.rs` (spring-back at two densities, a far drag) and `feed_fling.rs` (the Poco feed). Red runs, in a scratch copy: with the old rule back, the count tests of the scroll view (7 of the first round's 10), of the swipe row (5) and of the snackbar (1) fail. One part removed at a time fails: the peak rule (the 120 Hz test and the helper's peak test), `RestFrame` (the two inward short-tick tests; with the peak rule also gone, the outward ones too), `valid_scale` (two tests), the swipe's scale effect (one), the snackbar's scale (two) and the zero step (one).
  - **Audit of the springs and the rest rules in the crates** (searched `spring(`, `SpringConfig`, `is_settled` and `is_settled_px`): the navigator, the scroll bounce, the swipe row and the snackbar use the helper. The island dialog (`dialog/island.rs`, `step_spring`) uses `is_settled_px` itself, with its own step and travel; it is on the rule and not on the helper, and its code is not touched here. In the gallery, `gestures.rs` (a drag demo, BOUNCY) and `motion.rs` (the spring lanes) use core `spring()`, whose 0.01 rule is unchanged. Nothing else in `framebind-widgets` runs a spring.
  - **Open for the maintainer:** core's public `spring()` (`Animated`) and `SpringConfig::is_settled` still stop at 0.01 of their unit, in dp for the gallery's demos and any app that animates dp with them. Moving them to the half-pixel rule is a public API decision (the function has no scale, so it needs a new parameter or an `Env` read) and is not made here.
  - **Not changed:** the scene-set goldens (`scene-set.txt`) and the gallery's tests pass as they were. The device proof above is not done.

### F2. Turn the frame report off in the gallery's Test Lab arms (measurement)

- **Expected saving:** unknown, likely small; it removes a confound from both screens. Cost: one property value per gallery arm.
- **Design:** the arm probes pass `report=0,open=s2` and `report=0,open=s7` (and the same for every gallery arm), as `compare.sh` does. The lab module (`android/lab-energy`) and `scripts/lab-energy*` belong to the builder who is adding the warm-up arm; the change goes to them, not into this work.
- **Risk:** none to the product. Gallery results before and after the change are not like for like unless the run carries both forms once.
- **Tests:** the lab module owner's tests and `scripts/lab-energy-test.sh` (the printed probe).
- **Proof:** one run with a pair of arms on each screen, `report=0` against the default, before F1, sizes the report's share.
- **Decided 2026-12-04:** built. Every gallery arm of `ArmProbe.kt` (`G`, `G0`, `GF`, `GF0`, `rest`, `S6`, `S6r`, `S6p`, `S7`, the `heavy` arms and `Gisland`) starts its property with `report=0` and keeps its other keys (`report=0,open=s2`, `report=0,open=s2,opaque=0`, `report=0,open=s6,depth=0,partial=1`). The warm-up reads the same table, so it is covered. No probe needs the report: none reads `gpu_ns`, and probe 7's `frames=` lines are logged with the report off (their GPU field reads `--`, which `lab-energy-frames.ts` does not read). The longest property is 34 bytes, inside the 91. `scripts/lab-energy-test.sh` checks every gallery arm's property, the 91-byte limit and the kept keys; it failed on 5 cases before the change. The results of probes 3 to 8 carry a dated correction (the gallery's arms ran with the report on; the old numbers are not rewritten), and `benchmarks/README.md` and AGENTS.md say so. The proof run (`report=0` against the default) is not done.

### F3. Make the transition comparison like for like (twin parity)

- **Expected saving:** the part of the 1.97 mW per-frame gap that comes from the two layers the twin does not draw. The model puts the dim at 23% of a push's modelled time; the incoming page's opaque background is flat area plus depth writes. Not measured.
- **Design, one of (maintainer's choice, section 10):**
  - (a) the twin draws what the gallery draws: `TextScreen` gets the theme background (`Modifier.background(AppTheme.colors.background)`, as a `Scaffold` gives a Compose page) and the page below gets a black scrim at `0.3 × cover` while the pushed page slides; or
  - (b) the gallery's navigator drops its dim (`DIM` to 0): a visible change; or
  - (c) both stay, and the gap is recorded as the look's cost.
- **Files:** (a) `benchmarks/android-compose/.../MainActivity.kt` (`Pages`), `TextScreen.kt`, the twin's tests and README; (b) `crates/framebind-widgets/src/navigator.rs`, its tests, the scene set's golden lines.
- **Risk:** (a) changes the twin's look, so earlier twin transition results describe the old twin; the results file says so. (b) is a visible change to every app's push.
- **Tests:** (a) the twin's unit tests (`:app:testDebugUnitTest`, AGENTS.md "Native twin tests and builds"); (b) the navigator's tests (`navigator/tests.rs`: the dim's alpha at each cover) and the scene set's golden lines, regenerated and reviewed.
- **Proof:** the probe's transition arms after the change. For (a), the twin's per-frame energy rises toward the gallery's if the layers are the cause.
- **Decided 2026-12-04:** the maintainer chose (a), "twin matches Framebind", and it is built. Compose twin: `PushLook.kt` (the plain model: `DIM` 0.3, which pages paint a background, which pages can be covered, the dim's alpha in the gallery's 8-bit steps, clamped, a cover that is not a number dims nothing) and `PageLook.kt` (each page of the `Pages` stack: a pushed page, List or the text page, on the theme background; the page below drawn with black over it at 0.3 times a cover that is a float on the `AnimatedContent`'s own transition with the slide's spring, read in the draw phase). The cover is 1 while the page below is out of the way and 0 when it shows, so it follows the slide on a push and a pop; the gallery's cover is the pushed page's visible fraction, which is the same normalised spring. `PushLookTest` (JVM) failed to compile before `PushLook` existed and passes; no test composes the page (the twin has no Compose UI test dependency), so the drawing itself is checked by the build only. Flutter twin: its pushed page already has the theme background (the `Scaffold` takes `scaffoldBackgroundColor`) and its default Android transition (`FadeForwardsPageTransitionsBuilder`) had no black dim, only the theme's surface colour behind the page below while it animates. `lib/push_dim.dart` now wraps the default builder and puts the gallery's dim over the page below, with the route above's own animation as the cover (`test/push_dim_test.dart`: the alpha steps, the dim during a push and a pop, none at rest, none on the pushed page; it failed to compile before `push_dim.dart`). The Flutter slide is still Flutter's own, not the SNAPPY spring. Both READMEs and their parity rows are updated. The twins' transition results before this date describe the old twins. Not measured: the transition arms after the change (item 5 of section 9).

### F4. Draw the dim without blending (transition)

- **Expected saving:** most of the dim's cost with no change in pixels: black at alpha `a` over a colour `c` is `c × (1 − a)` in the linear, premultiplied space the renderer blends in, for fills, glyph coverage and the black shadows alike. The model gives the dim 23% of a push's time; drawn this way, its area moves from the blended class (0.068 ns/px) to the flat class (0.016 ns/px), about a 76% cut of that part. Cost: medium.
- **Design:** a paint-walk factor in `framebind-core` (`paint.rs`) that scales the colours of an element's subtree by `1 − a` and paints the element's own box in the scaled clear colour as an opaque quad, so pass A covers it; the navigator sets it on the screen below in place of the shield's background. It needs a way for a widget to ask for it (a field of `Visual` or a `BuildCx` binding): **a new public name** (section 10). Rule 11 holds: one more float carried down the walk.
- **Files:** `crates/framebind-core/src/paint.rs`, `style.rs` or `view.rs` (the public item), `crates/framebind-widgets/src/navigator.rs`, `docs/public-api/*.txt`, the scene set's golden lines (the dimmed frames' instances change). A reference-renderer test compares the two forms' pixels first.
- **Risk:** sRGB rounding at the last bit; an element in the dimmed subtree that draws with its own alpha (a translucent fill) composes the same way, since the scale applies before blending.
- **Proof:** the reference renderer's pixel comparison on S7's slide frames, then the probe's transition arms; build F4 only if section 9's arms show the dim matters on the device.
- **Built 2026-12-05** ([design](../specs/2026-12-04-dim-without-blending.md), [plan](2026-12-04-dim-without-blending.md), commits `3e18ce5b`, `f23c62c3`, `3c69fae0`, `26bb1b18`): `Visual::darken` carries the dim down the paint walk, the scene applies it to each primitive's colour, and the navigator darkens the page below in place of a blended black shield; the reference renderer's pixels differ from the blended form by 1 level or less in S7's four dimmed frames. Model numbers (the Poco's weights, the Pixel 8's 1,080 by 2,400 px, 24 frames of a push, plan task 6): the mean modelled push time is 130.17 µs before and 131.48 µs after as the model prices it (it prices the page box's whole interior flat, also under the cards and the pushed page), and 110.77 µs before and 81.84 µs after with the hidden part of each kept interior priced at the `hidden` weight; the design expected 99.5 µs. The box's visible flat area is 0.29% to 7.5% of the surface in the four dimmed frames, against 3.8% to 72% for the dim's blended area before. Predicted ratio to the twin on the Pixel 8 (inferred): 1.03 with hidden interiors priced hidden, 1.37 as the model prices them, against 1.36 with the dim and 1.02 without. The device result is task 7 of the plan.
- **Measured 2026-12-05 on the Test Lab Pixel 8** ([results](../../benchmarks/results/android/2026-12-05-pixel8-probe9-dim.md), probe 9, `matrix-10yzvhq4iaw97`): the transition's GPU energy per presented frame is 0.735 mJ against the Compose twin's 0.720 (1.02, level), from 1.36 with the blended dim; GPU power 9.4 against 9.8 mW; CPU ahead (189.0 against 209.2 mW). Level by the agreed rule in one run; the twin read 43% more than on 2026-12-04 and the gallery's ratio to its own `opaque=0` control barely moved, so the gap is not called closed before a confirming run (the results file). The confirming run (`matrix-2o7m8354bpk20`) read 0.591 against 0.497 mJ, 1.19, behind: the gallery's transition now costs what it costs with no dim (0.590 on 2026-12-04), so F4 removed the dim's cost; the gap that remains against the twin is the transition itself and is the maintainer's open item (`docs/status.md`).

### F5. Locate the per-frame gaps before any renderer change (both screens)

- **Expected saving:** none by itself; it decides whether the depth path, the shadows or neither carry the remaining 0.56 mW (feed) and the transition's per-frame cost after F3.
- **Design:** the property-only arms of section 9, and GPU time per frame from the lab page's replay on the maintainer's phone. A shadow change (prior lead 4 of the 2026-11-21 investigation: hollow geometry or a cached shape) is large, and is chosen only if these numbers point to it.
- **Risk:** none to the product; phone time (the replay needs the maintainer's phone).
- **Tests:** none; the replay numbers are read as D-RENDER-13's replay mode gives them.
- **Built 2026-12-04:** the property-only half for the transition is probe 9 of the Test Lab module (`scripts/lab-energy.sh --probe 9`, [benchmarks README](../../benchmarks/README.md), "Probe 9"): the arms `Gtransition` (`report=0,open=s7`), `GtransitionNoDepth` (`depth=0` added), `GtransitionNoOpaque` (`opaque=0` added) and the Compose twin's `Ctransition`, in three passes (the second backwards) of 40 s windows, 12 arms, about 1,070 s with the compile step and the 120 s warm-up (25-minute timeout). It records probe 8's files, and `bun scripts/lab-energy-cpu-report.ts <folder> [--gpu-floor <mW>]` prints the GPU energy per presented frame, `(GPU mW - floor) x window s / presented frames`, per arm label and for each pair against `Gtransition`. `depth` and `opaque` are renderer lab keys that combine with `open=s7` within the 91 bytes. The arms have not run on the device. The replay half (the maintainer's phone) and the feed's property-only arms are not built.

## 9. Device measurements that confirm each cause

All use the existing release APKs; none needs a new build except where it says so.

| Question | Measurement | Expected if the cause holds |
| --- | --- | --- |
| The feed's frames are the edge bounce, per swipe | The probe runs `dumpsys SurfaceFlinger --latency <layer>` after every swipe in place of once after the window (each dump holds the last 60 to 63 frames here, more than one swipe's 33 to 55); or the SurfaceFlinger frame-timeline data source in the rails trace (lab module owner) | Down flings with a bounce show about 31 frames after the release, every other fling 9 to 11 |
| F1 removes them | Probe 8 feed arms, `report=0`, a release build with F1 against the current build | The gallery's 16 ms bucket at or below Compose's; GPU 1.2 to 2.0 mW lower. `fling=spline` is not a test of the cause: its longer curve (12 frames up, 14 down in the replay) offsets most of the bounce frames it saves |
| The frame report's GPU cost | Gallery arms `report=0` against the default, both screens | Its share (no prediction) |
| The depth path's share of the transition | `open=s7,report=0` against `open=s7,report=0,depth=0` (runs) and `open=s7,report=0,opaque=0` | If the rejected and flat fragments cost what section 5.2 suspects, `depth=0` lowers the transition's per-frame energy |
| The dim's and the page background's share | After F3 (a), the twin's transition arms | The twin's per-frame energy rises toward 0.867 mJ |
| GPU time per frame, gallery side | Lab page replay (`replay=32`) on S2 "top" and S7 slide frames 3, 6 and 9, with and without `depth=0`, on the maintainer's phone (needs the phone) | Slide frames above the feed frame on the device, unlike the model; the `depth=0` difference sizes the depth path |
| The floor | Already in every trace: the quiet seconds before and after each window, 1.10 to 1.19 mW | No new floor arm is needed |

Each probe arm list goes to the lab module's owner: this work does not edit `android/lab-energy` or `scripts/lab-energy*`.

## 10. Needs the maintainer's word

1. **F1 changes a test marked as never changing:** `the_spline_fallback_is_unchanged` (`scroll/view/tests.rs`), 20-row case, the pinned offsets of the bounce's tail. Yes to F1 with new pinned offsets, or F1b, which leaves the test as it is.
2. **The transition twin (F3):** (a) the twin's text page gets the theme background and the page below a 0.3 scrim, as the gallery draws; (b) the gallery drops its dim, a visible change; or (c) both stay and the gap is recorded as an accepted exception (rule 17).
3. **F4 adds a public name** for a subtree's dim (a `Visual` field or a `BuildCx` binding), with its public-API list entry and a decision record.
4. **The lab arms of section 9** go to the lab module's owner; the results of 2026-12-01 hold a sentence ("the frame report off") that does not match the build it names.

## 11. How this was checked

- The floor, frame counts and energy per frame: probe 8c's rail traces read with `parseRails` from `scripts/lab-energy-report.ts`, and its `arm-*-sf-timestats.txt`, `arm-*-sf-latency.txt` and `arm-*-meta.txt`.
- The feed replay, the S7 layer list, the depth-path cost by class and the push with and without the dim: throwaway tests in a scratch copy of the workspace (`framebind-gallery` only), deleted after.
- The trial of F1's rule: in the same scratch copy, `step_bounce` with `is_settled_px` at a fixed scale of 2.625. The lenient form (the remainder as the interval) took the replay's down fling from 31 to 10 frames, and `cargo test -p framebind-widgets --lib scroll` failed only `the_spline_fallback_is_unchanged`. The frame-interval form (16.67 ms) ran in the jittered replay of section 4.3: 233 to 144 frames a run of 14 swipes.
- Not run: anything on a device, the lab probes, the Compose twin's build.

## 12. The transition gap after F4 (2026-12-06)

Analysis of data on disk only; no code changed, no run made. Data: probe 9 of 2026-12-06 (`lab-keep/probe9e`, `matrix-g1ky1f9lv4o3a`), and for the across-run checks `probe9`, `probe9b`, `probe9c` and `probe9d`. "Per cycle" below is the GPU energy over the 40 s window above a floor, divided by its 10 push and pop cycles: the same user work in both apps. Labels: **measured** (file and numbers), **inferred** (reasoning given), **not known**.

### 12.1 Where the gallery's 6% of frames go

The probe taps "Open" at a 2 s slot (down, up 50 ms later) and sends Back at the next slot the same way (`ArmProbe.kt`, `runWindow`; `ProbeInput.kt`). `arm-*-sf-latency.txt` keeps the last 60 frames: the last push and pop of each arm. Times are from the slot (`window_start_mono_ns`, the same monotonic clock), means of 3 arms:

| App | Push frames | Push first, last present | Pop frames | Pop first, last present |
| --- | --- | --- | --- | --- |
| Gallery, darkened | 23, 23, 23 | 154 ms, 519 ms | 21, 21, 21 | 153 ms, 485 ms |
| Gallery, `dim=blend` | 23, 23, 23 | 148 ms, 513 ms | 21, 21, 21 | 153 ms, 485 ms |
| Gallery, `opaque=0` | 24, 23, 23 | 146 ms, 518 ms | 21, 21, 21 | 152 ms, 490 ms |
| Compose | 24, 24, 24 | 157 ms, 540 ms | 23, 23, 23 | 163 ms, 529 ms |

- **Measured:** 44 frames a cycle against 47 in the last cycle of every arm. Ten such cycles give 30 fewer; the totals differ by 29 (449 against 478). The other nine cycles are **inferred** from the totals: 440 of the gallery's 449 and 470 of the twin's 478 frames; where the remaining 9 and 8 frames fall is not known.
- **Measured, not late:** the gallery's first present comes 3 ms (push) and 10 ms (pop) before the twin's. Over all 20 bursts of each darkened arm, the layer's `present2present` histogram (`arm-*-sf-timestats.txt`) holds 429 to 430 intervals at 16 ms, 19 at 1,000 ms or more and none at 33 ms: no frame inside a burst skips a refresh (one each in the `opaque=0` arms 6 and 11; none in the twin). The Poco's late starts (`slow_at_burst_start` 9 against 2 in `raw/2026-12-05-compose-page-transition.tsv`) count missed refreshes among the first 8 intervals of a burst (`compare.sh`, `present_stats`), so the empty 33 ms bin answers the same question on the Pixel for all 20 bursts: none.
- **The motion's length (code and a closed-form step of the springs, stiffness 700, ratio 1, 1,080 px):** the gallery's push stops by the half-pixel rule (`settle::spring_toward`) at 381 ms, 22.9 frames, and presents 23. Its pop removes the page at `OUT_DP`, 0.5 dp or 1.31 px from the edge (`navigator.rs`, `step`), at 341 ms, 20.5 frames, and presents 21. The twin's slide (`MainActivity.kt`, `IntOffset.VisibilityThreshold`, 1 px) reaches its threshold at 352 ms and its cover (`PushLook.COVER_THRESHOLD`, 0.001) at 349 ms, 21.1 frames, but it presents 24 and 23. **Measured:** its bursts end 21 ms (push) and 44 ms (pop) after the gallery's. **Not known:** what the twin's 2 to 3 frames beyond its springs draw (a frame of `AnimatedContent`'s start or end is a guess; the Compose source is not read).
- **Verdict (inferred):** the gallery's motion is neither shorter nor late. Its push ends closer to rest than the twin's (0.5 px against 1 px); its pop ends 0.3 px further out, 11 ms earlier by the model, which no eye sees. Fewer frames are less work, not a defect; the per-frame measure counts them against the gallery by ×1.064 (the frame ratio over the 9 darkened and twin arms of 9c, 9d and 9e).

### 12.2 What carries the GPU power gap

**Measured, per cycle, darkened gallery against the twin, by compositor phase** (phase from `clientCompositionFrames`, section 12.3; floor 0.5 mW, the idle seconds after each window; a floor of 1.13 mW moves each ratio by under 1%):

| Run | Phase | Gallery arms, mW | Twin arms, mW | Per cycle | Per presented frame |
| --- | --- | --- | --- | --- | --- |
| 9c (darken, run 1) | high | 8.8, 9.6 | 9.5, 10.3, 9.8 | 0.93 | 0.99 |
| 9d (darken, run 2) | low | 7.8, 7.5, 7.9 | 7.1, 6.8, 7.6 | 1.08 | 1.15 |
| 9e | low | 6.7 | 6.6, 6.5 | 1.03 | 1.09 |
| 9e | high | 8.2, 8.1 | 7.5 | 1.08 | 1.15 |

- **Measured, the noise of one arm:** in the arms whose 1 s rail samples each hold one whole burst (5 arms in each of 9c, 9d and 9e), the GPU energy of identical bursts varies by 16% to 33% (standard deviation over the mean), so the mean of one arm's 20 bursts carries 3.6% to 7.3% standard error.
- **Pooled (inferred from the table and that error, 5% an arm):** the gallery spends 2.6% more GPU energy a cycle, 95% interval −2.3% to +7.8%. The four cells spread more than that error allows (0.93 to 1.08, standard deviation 7%), so the runs differ too; across cells the interval is −8% to +15%. The +2% and +9% of the results file of 2026-12-06 rest on one and two arms a cell; their difference is inside this noise.
- **Ruled out, measured:** frames at rest (no present between bursts in either app's layer: 19 gaps of 1 s or more, no other); GPU at rest (the quiet rail seconds between bursts read 0.80 mW gallery against 0.83 twin in 9e, 0.87 and 1.71 against 0.79 and 0.81 in 9d, 1.32 and 1.35 against 1.31 and 1.36 in 9c; both apps read about 0.5 mW more in the second after a pop than after a push); a late first frame and a catch-up (12.1). Desired-to-present is 28 to 32 ms in both apps' last cycle; over the window the twin's histogram also holds about 48 frames an arm at 40 to 48 ms, and it reports `appBufferStuffingJankyFrames` 50 an arm: it queues ahead at some burst starts. The gallery's layer has no frame timeline (`totalTimelineFrames = 0`), so its own counts are empty, not zero. Whether queuing ahead costs GPU energy is not known.
- **Controls, measured, 9e per cycle:** `dim=blend` reads 1.24 times the darkened arm in the low phase and 1.09 in the high phase; `opaque=0` 2.1 to 2.6 times. The gallery's energy follows its own draw work, but these arms do not locate a residual of 3%.
- **Not known:** the GPU clock. The batterystats `GPU-DVFS.*` lines read 0 in every arm, the `/proc` snapshots hold no GPU frequency, and the rails are sampled once a second. The per-frame work of section 5.2 (rejected depth area, flat area with depth writes, glyph instances): if the 2.6% is real and the twin's extra frames cost what its others cost, a gallery frame costs about 1.09 times a twin frame (inferred, 1.026 × 1.064); nothing on disk places it.

### 12.3 What changed at arm 6

- **Measured (`arm-*-sf-timestats.txt`, the global part):** arms 1 to 5 hold 109 to 121 client composition frames a window, 373 to 400 reused, 39 composition strategy changes and 73 to 82 RenderEngine draws of 1.9 to 2.1 ms on average; arms 6 to 12 hold 305 to 318, 177 to 203, 269 to 286 and 268 to 279 draws of 3.1 to 3.3 ms. Client plus reused equals the total in every arm. The report's "RE ms" (380 to 1,010) is the RenderEngine thread's CPU time from `/proc`.
- **Measured (`arm-05-sf-dump.txt` against `arm-06-sf-dump.txt`, taken at rest after the window):** no difference beyond counters and ids. At rest the panel uses no client composition (`usesClientComposition=false`; the app, status bar and taskbar `DEVICE`, the screen decoration `DISPLAY_DECORATION`; 60 Hz, power on), and the only display with client composition is Test Lab's video recorder, a virtual display `ScreenRecorder` of 540 × 1,200 composed by RenderEngine. That the counters' client frames during the window are the recorder's is **inferred** from that rest state; a rest dump does not show the window. The planner's cached sets (status bar and taskbar, on the panel also the screen decoration) are drawn by RenderEngine too; the counters do not split the two. Both apps' layers carry `(Secure)` (the twin also sets `FLAG_SECURE`), so the recorder draws both black.
- **Measured, the same two states in other runs:** `probe9b` steps up at arm 5 (a twin arm), `probe9c` at arm 2 (a gallery arm); `probe9` and `probe9d` stay low. **Not known:** the trigger; a dump at rest does not show it.
- **Its size, measured within one app and run:** +0.6 to +1.4 mW for about 200 more client composition frames (twin +0.98 in 9e, +0.80 in 9b; gallery +1.41 in 9e, +0.69 in 9b's dim-off build; `dim=blend` +0.62; `opaque=0` −0.37, inside its noise).
- **Bias (inferred):** the extra work is per compositor frame and equal for two black secure layers, so the twin, with 6% more frames, pays about 0.06 mW more of it: about 1% of its power, in the twin's disfavour. Beyond the phase split it biases nothing that matters; mixing the phases in the medians does (1.35 by medians against 1.09 and 1.15 in phase, floor 0.5).

### 12.4 Causes of the per-frame gap, ranked

The pooled per-frame ratio is 1.092 (1.064 × 1.026): the frame count is about 70% of it, the residual about 30%, and the residual's interval includes 0.

1. **The frame count, ×1.064, about 70% of the pooled gap:** the twin presents 3 frames a cycle more (measured); that they come after its springs reach rest, 2 to 3 a push or pop, is computed from Compose's documented thresholds, its rest rule not read (inferred). The gallery's motion is as long and not late. Less work, not a defect.
2. **Phase mixing in the medians** (measured): it takes 1.09 to 1.15 in phase to 1.35 by medians in 9e.
3. **A GPU residual per cycle of +2.6% (−2.3% to +7.8%), about 30% of the pooled gap**: not resolved; inside the noise of one run. Its candidates, the per-frame work of section 5.2 and the GPU clock, are not known.
4. **The compositor's two states** (measured; bias about 1% against the twin, inferred): equal per frame for both apps.

### 12.5 Next steps

- **A run that decides the residual (needs the maintainer's word for a Test Lab run; the change belongs to the lab module's owner, no new public name):** probe 9 with gcloud's `--no-record-video` (recording is on by default) and an arm list of `Gtransition` and `Ctransition` in turn, 6 each. The reader adds GPU energy per cycle with each arm's error from rail-aligned burst seconds, and the client composition count. Expected if the recorder carries the two states: client composition frames near 0, RenderEngine time near 0 and one phase in every arm. If the panel's planner (its cached sets) carries them, the two states stay with video off. If per-frame work carries a gap, the per-cycle ratio stays above 1 with an interval that excludes 1; if not, it straddles 1 and the transition is level per cycle.
- **A reader change, no run (lab owner, small):** print per-cycle energy beside the per-frame energy, and the push and pop frame counts from `--latency`, in `lab-energy-cpu-report.ts`.
- **The measure (needs the maintainer's word):** whether the transition's rule 17 verdict is read per cycle or per presented frame. Per presented frame counts the twin's extra frames against the gallery.
- **Only if the residual stays:** the lab page's replay on the phone (section 9, "GPU time per frame") to place the per-frame work; needs the phone.
- **Optional:** a `--latency` dump per burst (probe change) to show what the twin's extra frames draw.
- No change to the gallery is indicated by this data.
- **2026-12-06, probe 11 is built** (`scripts/lab-energy.sh --probe 11`, [D-PERF-10](../decisions.md#d-perf-10); no run exists): `Gtransition` and `Ctransition` in turn, 6 each, with `--no-record-video`; the reader prints the GPU energy per cycle per label with the standard error of the mean over the arms, and the ratio of the means with a delta-method 95% interval and its verdict. It does not read burst seconds, the client composition count or the push and pop frame counts.

Checked with throwaway scripts outside the tree, on `parseRails` and `parseMeta` from `scripts/lab-energy-report.ts`, and the arms' `sf-latency`, `sf-timestats`, `sf-dump`, `meta`, `bstats-checkin` and rail files. Not readable: the videos (`test_cases/*.mp4`, about 8.5 frames a second at 540 × 1,200, the secure layers black) and the input times (not logged; the slot schedule of `ArmProbe.kt` is used). `lab-keep/probe9c` is the 4:39 PM run of 2026-12-05 (1.02) and `lab-keep/probe9d` the 5:30 PM run (1.19), by their `results-path.txt`; the results file of that day names `probe9c` for the second.
- **2026-12-06, probe 11's run** (`matrix-3g9ywu77xsgea`, [results](../../benchmarks/results/android/2026-12-06-pixel8-probe11-cycle.md)): with the recording off, RenderEngine read 310 to 350 ms in every arm (no shift), and the transition reads **level** per cycle: 18.57 against 18.26 mJ, ratio 1.017, 95% interval 0.965 to 1.069; CPU 13.1% below the twin's. The transition's gap is closed on the Test Lab Pixel 8.
