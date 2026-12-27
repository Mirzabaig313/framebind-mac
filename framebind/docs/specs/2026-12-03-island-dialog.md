# An island motion for the dialog (design)

**Status:** built and committed (2026-12-04: `fab48389`, `656b0291`, `4d9e1f5f`, `84a13133`; the closing fix round of the plan's task 9 is uncommitted), on the switch of the platform motion to Android's Material dialog motion (`6f53c0d0`). Decided by the maintainer on 2026-12-03 (§16 lists each decision). Where the code differs from this design, a "Superseded" note says so in place, and the plan's Execution notes give the reasons. The plan is [`../plans/2026-12-03-island-dialog.md`](../plans/2026-12-03-island-dialog.md). On 2026-12-05 the maintainer changed the default spring, the content's fades and the shape's fade, and added `Dialog::island_spring` (plan, last Execution note); the numbers below that say otherwise carry a "Superseded (2026-12-05)" note.

**Decision ids (labels, proposed):** D-API-20 (the public names of the motion choice), D-VIEW-13 (the island is drawn by a canvas behind content that is never scaled or moved). The scale design already claims D-API-19 and D-RENDER-21, so these take the next free numbers.

**Code facts read on 2026-12-03** (each task of the plan reads its files again; code is cited by name, not by line, because the dialog files change often):

- `framebind-widgets/src/dialog.rs`, as read before the switch: `Dialog` has `open`, `title`, `body`, `actions`, `dismissible` and `animated` (true by default). `View for Dialog` builds a `layer` (the dialog's own box, pass-through), an `overlay` (on top, pass-through, one opacity binding from the motion's opacity, semantics `hidden` while `leaving`), the `scrim` (`inset(-SCRIM_REACH)`, a tap closes when `dismissible`, passes touches while `leaving`), the `center` box (padded by `Env::safe_area` plus `SPACE.l`, centres the card), a box round the card (`build_scaler` today: the card's box, `max_width` 560 dp, carrying the motion's transform) and the `card` (`build_card`: column, `SPACE.xl` padding, `surface` background, `RADIUS.l` radii, `raised_shadow_style`, role `Dialog`, `modal`, and a `shield` over its parts that takes touches while `leaving`). `bind_opening` opens and closes from `open`, moves the focus to the card, announces the title, reads `!animated || reduce_motion.get_untracked()`, and ends another dialog's exit through `overlay_warnings`. The buttons are `button(..)` widgets.
- The switch to the Material motion (another builder, 2026-12-03, with its own tests): the enter is opacity 0 to 1 and a slide from 20 dp below to its place over 220 ms along cubic-bezier(0.2, 0, 0, 1); the exit is opacity 1 to 0 and a slide 10 dp up over 150 ms along cubic-bezier(0.3, 0, 1, 1); no scale. It removes `MIN_SCALE`, `Fade::scale` and the scale binding, renames `build_scaler` and `FADE_MS` as their names require, and renames `Dialog::fade(bool)` to `Dialog::animated(bool)` with a CHANGELOG entry. S3's settled golden stays unchanged; S8 stays a scale scene built with `Transform::scale` directly, not through the dialog. This design names the box round the card "the card's box" and refers to `Dialog::animated` only.
- `framebind-widgets/src/dialog/motion.rs`, before the switch: the private `Fade` (signals `level`, `leaving`, `gone`; `Cell`s `time`, `entering`, `on_screen`), `MIN_OPACITY = 0.001` (an element at opacity 0 leaves the accessibility tree), the decelerate and accelerate quint curves `entering_opacity` and `leaving_opacity` and their closed-form inverse `time_of`, and `Fade::open`, `close`, `end_exit`, `step`.
- `framebind-core/src/animation.rs`: `SpringConfig` (unit mass, `stiffness`, `damping_ratio`, `const fn new`, presets `SNAPPY` 700/1.0, `GENTLE` 300/0.85, `BOUNCY` 400/0.6; `step(displacement, velocity, dt_ms)` is the exact closed form; stiffness clamped to 25..=1e6, ratio to 0.05..=10). `Easing::Standard` is cubic-bezier(0.2, 0, 0, 1); the solver behind it (`animation/cubic_bezier.rs`) is private to core. `ticker(f)` calls `f(dt_ms)` each frame while it runs, with `dt_ms` at most 64; `Ticker::start`, `stop`.
- `framebind-widgets/src/navigator.rs`: `spring_to` settles a spring once it is under `SETTLE_PX = 0.5` physical px from its target and a frame of `dt` moves it under 0.5 px, then snaps to the target.
- `framebind-core/src/canvas.rs`: a canvas callback runs in the paint walk, clipped to the canvas's box; a signal it reads asks for a repaint, "never a relayout, a rebuild or an accessibility update". Every paint collects its reads again (`Canvas::paint` runs the callback inside its tracker). `Painter::fill_rect(rect, radii, color)`, `shadow(rect, radius, style)`, `size()`. The callback may only read signals.
- `framebind-core/src/element.rs`: `Tree::set_transform` calls `changed(false)`, which sets `a11y_dirty`; `Tree::set_visual` sets `a11y_dirty` only when the clip, a shadow's reach, or whether the opacity is 0 changes (colours and other opacities are not an accessibility change); `Tree::set_pass_through` sets neither `a11y_dirty` nor `paint_dirty` (it is read when input is hit tested).
- `framebind-core/src/style.rs`: `Visual::clip` is a hard-edged rectangle on the element's own box; its radii do not round it. `Visual::opacity` does not affect input: an element at opacity 0.001 can still be pressed, and stays in the accessibility tree.
- `framebind-widgets/src/button.rs`: `Button::enabled(impl Into<EnabledValue>)` hands the value to `BuildCx::bind_enabled`, which stops touch, keyboard and accessibility activation, and marks the button `Semantics::disabled`, which takes it out of the focus order and the accessibility actions. Changing the value rebuilds nothing.
- `framebind-widgets/src/theme.rs`: `SPACE` (`s` 8, `l` 16, `xl` 24 dp), `RADIUS` (`l` 16 dp), `theme(dark)`.
- `framebind-core/src/view.rs`: `Env` holds values the platform sets through the `App` (`dark`, `safe_area`, `reduce_motion`, `power_saving`, and others); `BuildCx::frame_signal(e)` gives an element's layout frame as a signal. `Signal::set` marks every dependant dirty whatever the value.
- The Android host's `safe_area` is the union of the system bars and the display cutout (`HostActivity`, `WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout()`); the cutout's own place is not passed to Rust.
- Costs of the platform motion: its heap pins, as re-measured by the switch to the Material motion: 12 heap operations a frame of the motion, 27 the first frame of the enter, 30 the last frame of the exit, 74 a frame of the enter and 187 a frame of the exit with an accessibility service, 0 after (`6f53c0d0`, `crates/framebind-gallery/src/tests/dialog_motion.rs`). A translation still changes the transform every frame, so with an accessibility service active the platform motion rebuilds the accessibility tree every frame of its motion.
- `benchmarks/results/android/2026-12-03-poco-dialog-motion.md`: on the Poco (HyperOS 3, Android 16) a SurfaceFlinger layers trace of the Compose twin's dialog shows an enter of about 230 ms and an exit of about 147 ms, a slide with a fade and no scale, best fit by the two cubic-beziers above. The twin's dialog is a window that the system animates, so the twin draws no frame of its own for that motion: `page:sheets`'s frame counts are its main window's.

## 1. The problem

The maintainer asked for a dialog that opens by growing out of a small rounded pill at the top centre of the screen: the pill's shape stretches into the full card with a springy, slightly bouncy motion, and the card's content fades in once the shape is nearly full size. Closing reverses it: the content goes, the card shrinks back into the pill, and the pill disappears. It is the look of the morph of Apple's iPhone island, offered as a choice.

Android's own dialog motion stays the default (native feel is pillar 3): after the switch of 2026-12-03, the Material motion of a fade and a 20 dp slide up on the enter, and a fade and a 10 dp slide up on the exit. The island is an opt-in an app chooses per dialog: developer-friendly, with sensible defaults and opt-in choices, is pillar 4.

## 2. Goals and non-goals

Goals:

- A pill-to-card morph in which width, height, corner radius and position each change on their own (a uniform scale cannot give a pill's shape to a card's box), driven by a spring that overshoots slightly.
- The content appears only once the shape covers it, and goes before the shape shrinks; nothing in the card can be pressed or activated before it shows.
- At rest an island dialog is drawn exactly as a settled dialog with the platform motion is (S3's settled golden), and asks for no frame.
- No accessibility tree rebuild per frame of the motion, and no more heap operations per frame than the platform motion (rule 11 with its motion exception).
- `Env::reduce_motion` and `Dialog::animated(false)` give a one-frame open and close.
- No change to `framebind-core`, `framebind-render` or `framebind-text`.

Non-goals:

- **Changing the platform motion.** The switch to the Material motion is another builder's work; this design adds a second motion beside it and leaves its code, tests and pins alone.
- **An app-wide default.** Each dialog chooses with `Dialog::motion`; there is no setting for every dialog of an app (the maintainer, 2026-12-03).
- **Aligning the pill with a camera cutout.** The host passes no cutout place (only the safe area), and phones put their cutouts in different places. The pill sits below the safe area's top, centred.
- **Morphing from another element** (a button that grows into the dialog: Material's container transform). The island grows from a fixed place; a morph from an element is a different design.
- **Tuning by apps.** The spring and the pill's size are private constants (rule 39: a small public surface; the maintainer, 2026-12-03).
- **Group opacity.** The island's content fades over an opaque shape, so the card does not show the page through it during the fade; the gap itself (scale spec §15.7) is not addressed here.

## 3. The name

### 3.1 Never "Dynamic Island"

"Dynamic Island" is Apple's product name for a part of the iPhone. Framebind names things by what they do (rule 21), and a framework name carries no other company's product name: it would tie the API to one vendor's marketing, read as a claim of Apple's design or endorsement, and leave the name open to that company's objection. "Island" alone is a plain word for what is drawn: a shape floating on its own at the top of the screen. The docs may say the motion is "in the style of the iPhone's island morph" where a reader needs the reference; no code name, test name, constant or file name carries "dynamic", "apple" or "ios".

### 3.2 Platform, not Android

The default is named for what it is, the platform's own dialog motion, not for Android (rule 23: no platform name in the widgets' API). On Android it is Android's Material dialog motion. No iOS host exists; the values are Android's on every host today, and the doc of `DialogMotion::Platform` says so. Giving `Platform` iOS's alert motion on an iOS host is a question for the iOS host design.

## 4. The public API

### 4.1 Options for the per-dialog choice

| Option | Shape | Verdict |
| --- | --- | --- |
| A. An enum and one option | `DialogMotion { Platform, Island }`, `Dialog::motion(DialogMotion)` | **Chosen** (approved) |
| B. A flag | `Dialog::island()` (rule 82: a flag that is off by default) | Rejected: a third motion (a sheet-style rise, a morph from an element) needs a second flag, and two flags can contradict each other |
| C. A motion trait apps implement | `Dialog::motion(impl DialogTransition)` | Rejected: the motion reaches into the dialog's private parts (the canvas, the shield, the handover); a trait would make them public and fix them in the API |

### 4.2 No app-wide default

The maintainer decided on 2026-12-03 that there is no app-wide default: an app that wants the island on every dialog passes `.motion(DialogMotion::Island)` to each. No `Env` field, theme token, free function or `app_local` state is added.

### 4.3 The names (approved, the maintainer, 2026-12-03)

In `framebind-widgets`, exported from the crate root beside `dialog` and `Dialog`:

- `pub enum DialogMotion`, `#[non_exhaustive]` (guideline 40: every public enum outside its list of eight), deriving `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`:
  - `Platform` (`#[default]`): the platform's dialog motion (Android's Material motion on every host today).
  - `Island`: the card grows out of a pill at the top centre of the safe area with a slight bounce, its content fading in once the shape covers it; an Apple-style option, not Android's.
- `Dialog::motion(self, motion: DialogMotion) -> Self`: this dialog's motion, `Platform` without it. Rule 82: an option named for what it sets, taking a value type.

### 4.4 When the choice is read

The motion is fixed when the dialog is built. A dialog with the platform motion builds no canvas and pays nothing for the island.

### 4.5 `Dialog::animated(false)` and the island

`Dialog::animated(false)` (the switch's rename of `Dialog::fade`) turns off whichever motion the dialog has: it opens and closes in one frame, at its rest look, as under `Env::reduce_motion`. The island's work adds a sentence to its doc naming both motions; the rename and its CHANGELOG entry are the switch's.

## 5. How the shape morphs

### 5.1 Options

| Option | How | Cost | Verdict |
| --- | --- | --- | --- |
| A. A canvas draws the morphing rounded rect (and the scrim) behind the content | One canvas element covers the scrim's box; its callback reads the progress and draws the scrim's fill and the shape's fill and shadow at the rect, radius and alpha of this frame | One signal write and one canvas repaint per frame; no layout, no accessibility update (`canvas.rs`) | **Chosen** |
| B. A clip that grows | The content sits in a clipping element whose box follows the shape | `Visual::clip` is a hard-edged rectangle on the element's own box, so it has no rounded corners, and its box changes only by layout (or by a transform, which scales uniformly) | Rejected: no rounded clip exists (a renderer feature), and the box needs C |
| C. Animated layout size | `bind_layout` on the card reads the progress | A layout pass, a text measure and frame-signal writes every frame; the card's accessibility bounds change every frame | Rejected: rule 11 (layout allocates) and a tree rebuild per frame |
| D. A non-uniform scale on `Transform` | Separate x and y factors in core | A core change the scale design ruled out (its §2: radii stop being circular, so a pill cannot become a card's radius by scaling); text distorts; a transform change rebuilds the accessibility tree each frame | Rejected |

### 5.2 The geometry

All values are in dp in the dialog's own box (the box `build_center` pads by the safe area). The canvas's box is the scrim's, which is the dialog's own box (`inset(0.0)`: the layout cleans a negative inset to 0, so the old `SCRIM_REACH` never reached past the box and is gone since `6f53c0d0`), so a canvas point is a point of the dialog's box with no offset (plan task 1).

- **The pill** (`PILL_WIDTH_DP = 120`, `PILL_HEIGHT_DP = 36`, `PILL_GAP_DP = SPACE.s`, 8; approved, with no hold): its top is `safe_area.top + PILL_GAP_DP`, its centre on the horizontal centre of the safe area (`(safe_area.start + width - safe_area.end) / 2`, the line the card is centred on). Its radius is half its height (a full pill). Its width is at most the card's width, for a narrow window. The size holds no text, so font scale does not change it. The pill starts to grow on the first frame of the open; it does not show on its own first.
- **The card** (the target): the card's box as laid out, read from `frame_signal` of the box round the card, offset by `center`'s place. In island mode that box carries no transform binding. A layout change during the motion (font scale, a keyboard that moves the safe area) moves the target, and the next frame's shape follows it.
- **Progress `p`:** one value, 0 at the pill and 1 at the card, moved by the spring (§6). Each of the four edges is `pill_edge + p * (card_edge - pill_edge)`, so width, height and centre each change at their own rate in dp (the pill's aspect is not the card's).
- **Overshoot:** a spring passes 1. Past the card, each edge's distance beyond its rest place is softened to `MAX_OVERSHOOT_DP * tanh(raw / MAX_OVERSHOOT_DP)` with `MAX_OVERSHOOT_DP = 12` (half the card's `SPACE.xl` padding). The cap is smooth, so the bounce has no flat top, and it keeps two promises: content laid out inside the padding stays inside the shape (§7), and the shape stays inside `build_center`'s 16 dp margin of the window. Every edge moves down or outward from the pill, so past 1 the bottom edge goes below the card's bottom, the side edges outside the card's sides, and the top edge down into the card, by up to 12 dp: the shape lands slightly low and slightly wide, then rises and narrows to the card.
- **Radius:** `PILL_HEIGHT_DP / 2 + clamp(p, 0, 1) * (RADIUS.l - PILL_HEIGHT_DP / 2)`, then at most half the shape's smaller side, so it is always a valid rounded rect.
- **Alpha:** the shape's fill and shadow are drawn at `clamp(p / SHAPE_FADE_PROGRESS, 0, 1)` of their colour's alpha, with `SHAPE_FADE_PROGRESS = 0.1`: the pill appears as it starts to grow and disappears as it shrinks back into the pill's size. The scrim is drawn at `clamp(p, 0, 1)` of the scrim colour's alpha. Neither reads a clock, so a reversal needs no rule of its own. **Superseded (2026-12-05):** `SHAPE_FADE_PROGRESS` is 0.35, for every spring: over a tenth of the travel (about 45 ms) the pill appeared and vanished almost at once, and the motion felt rushed into and out.
- **Look:** the shape is the card's `surface` colour from the first frame, with the card's `raised_shadow_style`, in light and dark (`Env::dark` is read in the callback, so a theme change repaints). Rejected: a dark pill turning into the surface colour (a colour cross-fade reads as two objects, and a black pill imitates a hardware cutout).

Example, the Poco's window of 390 by 848 dp (1268 by 2756 px at 3.25 px per dp, the size `framebind-gallery/src/tests/dialog_fade.rs` uses), a card 358 dp wide and, as an assumed height, 200 dp: the shape's bottom edge travels about 440 dp, its top edge about 280 dp, its width grows by 238 dp.

### 5.3 The handover at rest

While the dialog moves, the canvas draws the scrim and the shape, and the scrim and card elements draw no background and no shadow of their own. At rest (settled open), the canvas draws nothing and the scrim and card draw their own `Visual`, exactly the platform dialog's. One `settled` signal, written only when it changes, switches both in the same frame: at the end of the enter, and at the first frame of an exit.

The requirement is that a settled island dialog's scene equals S3's settled dialog frame, which the switch to the Material motion keeps unchanged (its golden is pinned). At rest the platform motion's slide is at an offset of exactly 0 and its opacity is full; the island's card has no transform binding at all and its opacity is full. Plan task 4 reads what the switched platform motion leaves bound at rest (a translation binding at exactly 0, drawn by the walk's unscaled arithmetic, or none) once it lands, and compares the two scenes byte for byte. The canvas's shape at `p = 1` matches the card's own quad within 0.01 px, so the swap frame shows no jump; the plan pins that too.

## 6. The spring

### 6.1 Values (named places)

In a new private module `dialog/island.rs`, apart from the platform motion's constants:

- `ISLAND_SPRING: SpringConfig = SpringConfig::new(ISLAND_STIFFNESS, ISLAND_DAMPING_RATIO)`, with `ISLAND_STIFFNESS = 600.0` and `ISLAND_DAMPING_RATIO = 0.7`. Underdamped at 0.7, a step overshoots by `exp(-0.7 * pi / sqrt(1 - 0.49))`, about 4.6% of its travel: "slightly bouncy". At ω = √600 ≈ 24.5 rad/s the shape first reaches the card's size at about 0.13 s and peaks at about 0.18 s. Rejected: `SpringConfig::BOUNCY` (0.6, about 9.5% overshoot, a visible wobble, and its 400 makes the enter longer) and `GENTLE` (0.85, under 1%, which reads as no bounce). **Tuned to 100 on the phone, 2026-12-04** (the maintainer: 600 "just too fast", 160 "better but still fast", 100 "good now"; the damping ratio stays 0.7): at ω = √100 = 10 rad/s the shape first reaches the card's size at 0.33 s and peaks at 0.44 s (1.046), the enter of the example ends after 1.1 s and an exit takes 0.42 s. The 600 above is the first proposal, kept as written. **Superseded (2026-12-05):** the default is stiffness 60 and damping ratio 0.7, and an app sets another spring with `Dialog::island_spring(SpringConfig)`; `ISLAND_SPRING` is the default only.
- `CONTENT_IN_MS: u32 = 150` and `CONTENT_OUT_MS: u32 = 90` (rule 86): the content's fade in and out.
- `CONTENT_GAP_DP = SPACE.xl` (24) and `CORNER_INSET = 1 - 1 / √2` (about 0.293, a fraction with no unit): see §7.2.

`SETTLE_PX = 0.5` is the navigator's, moved to the crate-private `settle.rs` that both use (§6.3).

**The content's curves.** The content fades in along a decelerate-quint curve and out along an accelerate-quint curve (`1 - (1 - t)^5` and `1 - t^5`), the island's own private functions in `dialog/island.rs`, with their closed-form inverse so a fade that turns round starts its new curve at the opacity it has. They are not shared with the platform motion: after the switch its curves are cubic-beziers, whose inverse needs a numeric solve, and the solver behind `Easing::Standard` is private to core. If the switch leaves the old quint functions in `dialog/motion.rs` with no user there, plan task 3 moves them to `dialog/island.rs` (one copy, rule 20); otherwise it writes them there.

The spring and the content times are proposals, tuned by eye on the phone in plan task 8 (the maintainer, 2026-12-03). They are not derived from the platform motion's 220 ms and 150 ms or from the twin's measured durations. Each change goes through the island's tests. **Superseded (2026-12-05):** the maintainer's decisions after a session on the Poco: the default spring is (60, 0.7), the content fades are 200 ms in and 150 ms out, and the shape fades over 35% of the travel, for every spring. On the default spring the enter of the example first reaches the card after 425 ms at 120 Hz (433 ms at 60 Hz) and ends after 992 ms at 120 Hz (1,467 ms at 60 Hz); the latch sets after 383 ms at `p` 0.961; an exit takes 567 ms at 120 Hz (583 ms at 60 Hz).

### 6.2 The timeline

- **Open:** the ticker starts; the spring moves `p` from where it is towards 1 with the velocity it has (0 from rest). The content fades in once the shape covers it (§7). The enter ends when the content is at full opacity and the spring has settled (§6.3): `p` is set to exactly 1, `settled` becomes true, and the ticker stops. For the example's 440 dp travel at 3.25 px per dp, the spring settles at about 0.48 s; the last visible movement (under 1 dp) is at about 0.38 s.
- **Close:** `settled` becomes false (the canvas takes over). If the content shows, it fades out over `CONTENT_OUT_MS` while the spring keeps its target of 1 (the shape holds or finishes its settling); then the spring's target becomes 0. The exit ends on the first frame at which `p` is 0 or below, or at which the spring has settled at the pill by the half-pixel rule (§6.3), whichever comes first. With the underdamped spring of §6.1 the first comes first: the shape is fully faded at `p <= 0` (§5.2), so the slight undershoot past the pill is never drawn and needs no settling. The second ends the exit of a spring tuned to a damping ratio of 1 or more, whose `p` never crosses 0. About 0.09 s plus 0.13 s from rest.
- **Superseded (2026-12-04):** on the tuned spring (stiffness 100, §6.1) the enter of the example first reaches the card after 333 ms and ends after 1,125 ms at 120 Hz (1,133 ms at 60 Hz): the step that settles the spring puts `p` at exactly 1 and is drawn by the canvas, and the next step hands over, so the canvas draws the card's place once. An exit from rest takes 417 ms. The spring's rest is judged by `settle::spring_toward`, which the navigator, the scroll view, the swipe row and the snackbar share: it also holds a spring that moves away from its target until its peak is under half a pixel. The exit's end at `p <= 0` is the island's own rule. **Superseded again (2026-12-05):** the numbers of the default spring (60, 0.7) are in §6.1's note above.
- **Reversal:** a spring turns round by changing its target and keeping its position and velocity (`SpringConfig::step` takes both), so the shape never jumps and keeps its momentum. Opening during the content's fade out fades it back in from its level (the curves' inverse); opening while the shape shrinks retargets the spring to 1, and the content shows again once the shape covers it. Closing before the content shows retargets at once; closing while it fades in fades it out from its level.
- **Another dialog opens** during the exit: the exit ends at once (`end_exit`), as for the platform motion.

### 6.3 Settling at half a pixel

The navigator settles a spring once it is under half a physical pixel from its target and moves under half a pixel in one frame (`spring_to`). The island takes the same rule on its largest travel: with `T` the largest of the four edges' travel in dp and `s` the px per dp, it is settled when `|1 - p| * T * s < 0.5` and `|v| * T * s * dt / 1000 < 0.5`. `SpringConfig::is_settled` (0.01 in units of `p`) is not used: for a 440 dp travel it is 4.4 dp, a visible jump. Plan task 2 moves the rule's test and `SETTLE_PX` out of `navigator.rs` into one crate-private function in `settle.rs` that both use (rule 20), as a change of its own.

## 7. The content

### 7.1 Options

| Option | Verdict |
| --- | --- |
| A. The content stays where it is laid out, unscaled, and fades in once the shape covers it | **Chosen** |
| B. The content scales and moves with the shape (`Transform::scale_about` with the smaller of the two size ratios, then a translation to the shape's centre), as the iPhone's island content does | Rejected: a transform that changes each frame rebuilds the accessibility tree each frame, as the platform motion's slide does; scaled text is sampled linearly and softer; the buttons are under 48 dp during the motion |
| C. The content is clipped to the shape | Rejected: no rounded clip (§5.1 B) |

### 7.2 When the content appears

The shape's **gap** is the largest distance by which one of its four edges lies inside the card's laid-out box (0 once the shape covers the box). A content element is laid out at least `CONTENT_GAP_DP` (the card's padding) inside the card's box on every side. Along an edge, a gap of up to `CONTENT_GAP_DP` leaves the content inside the shape; at a corner the shape's rounded corner of radius `r` cuts in further. A point `d` in from both edges of the shape's corner box lies inside the quarter circle when `d >= r * (1 - 1 / √2)`, so a content corner, `CONTENT_GAP_DP` in from both card edges, is inside the shape while `gap <= CONTENT_GAP_DP - CORNER_INSET * r`. That is the threshold, with `r` the shape's radius on that frame: for `RADIUS.l` (16 dp), about 24 - 4.69 = 19.31 dp.

The content starts to fade in on the first frame of an enter at which the gap is at most that threshold. The start is latched for the enter: the spring's undershoot after its peak (about 0.2% of the travel) does not stop the fade.

A fraction of `p` is rejected as the threshold: the pill is at the top, so a tall card's bottom edge, where the actions are, arrives last, and one fraction is too early for a tall card or too late for a short one. With the gap rule the example card shows its content at `p` ≈ 0.956 (the bottom edge decides), a short wide card earlier, and a card as tall as the window at the end of the travel.

The content's opacity is the card element's own `Visual::opacity`, with the `MIN_OPACITY` floor, so its nodes stay in the accessibility tree while it is not shown (an opacity of 0 leaves the tree, `Tree::set_visual`). It changes only while the content fades, and only the card's visual binding reads it.

### 7.3 Nothing is pressed before it shows

Opacity does not stop input (`Visual::opacity`'s doc): a button at opacity 0.001 can still be tapped, and it stays in the accessibility tree and the focus order, so Tab and Enter or an accessibility action could press it. Until the latch, two things guard the card:

- **Pointer touches:** the `shield` over the card's parts takes every pointer touch on the card, as it does during an exit.
- **Keyboard and accessibility activation:** each action button is built with `Button::enabled` bound to the latch: disabled from the open until the content starts to show, enabled after. In island mode only; a dialog with the platform motion builds its buttons as today. `Button::enabled` hands the value to `BuildCx::bind_enabled`, which stops touch, keyboard and accessibility activation, and marks the button `Semantics::disabled`, out of the focus order and the accessibility actions. The latch flips on the frame the content starts to fade in, before any pixel of it shows, so a user never sees a disabled-looking button.

The dialog's `body` is the app's own view: the dialog cannot disable what it holds. The pointer shield covers it; keyboard or accessibility activation of a control in the body before the content shows is possible, and the doc of `DialogMotion::Island` says so. The plan has a negative test for the actions: Tab to a button and Enter, and an accessibility click on it, before the latch, run nothing.

## 8. The scrim

The scrim's alpha follows `clamp(p, 0, 1)`: it darkens as the shape grows and lightens as it shrinks, and its full darkness comes with the shape's first arrival at the card's size. The canvas draws it during the motion; the scrim element draws its own background at rest (§5.3). Rejected: an opacity binding on the scrim element (a second binding re-run per frame), and a scrim that appears at once (the screen darkens in one frame while the pill is still small).

Touches, which the scrim element keeps taking as today (the maintainer, 2026-12-03):

- **During an enter:** a tap on the scrim closes a dismissible dialog, as with the platform motion; the close turns the motion round from where it is (§6.2). A tap on the growing shape where it lies outside the card's box reaches the scrim, so it closes the dialog too. The shield stays over the card's parts, and the actions stay disabled, until the content shows (§7.3).
- **During an exit, as today:** the scrim passes touches to the page, the shield takes touches on the card, the focus, accessibility and Back have left.

## 9. `Env::reduce_motion` and `Dialog::animated(false)`

While `Env::reduce_motion` is true (read untracked at each open and close, as today), or the dialog was built with `.animated(false)`, the island opens and closes in one frame: on open `p = 1`, the content at full opacity, the latch set and `settled` true in the same update, so no pill, shape or partial scrim is ever drawn; on close the overlay goes in the same update. No ticker runs. `Env::power_saving` has no effect on the island (the maintainer, 2026-12-03): only `reduce_motion` and `animated(false)` turn it off. The test of the platform motion's one-frame path is repeated for the island.

## 10. Hit testing, focus and accessibility during the morph

- **Hit testing.** Nothing on the card moves or scales, so every element is hit where it is laid out and drawn; the shield and the scrim rules of §8 decide what a touch does while the content is not shown. Once the content shows, its buttons are full size: 48 dp targets hold for the whole motion (rule 13).
- **The canvas** is pass-through and hidden from accessibility services (`Semantics` as the scrim's), so it takes no touch and adds no node.
- **Focus.** As today: the focus moves to the card when the dialog opens and cannot leave it; it goes back when the close starts. The actions are out of the focus order until the latch (§7.3).
- **The accessibility node.** The card's node is there from the first frame of the enter, with role `Dialog`, `modal`, its title, and its laid-out rest box as bounds (the maintainer, 2026-12-03). It does not follow the drawn shape. The announcement of the title is today's.
- **No rebuild per frame.** A frame of the motion writes the progress signal (read only by the canvas, whose repaint is never an accessibility update), and during the content's fade the card's opacity (above 0, which `Tree::set_visual` does not count as an accessibility change). No transform, layout or clip changes. The shield's pass-through is no accessibility change (`Tree::set_pass_through` sets no dirty flag), and the scrim's and card's background colours are none either. The tree is rebuilt on three frames of an open and close: the latch (the actions' `Semantics::disabled` changes), the end of the enter (the card's shadow appears, and a shadow's reach is an accessibility change) and the first frame of the exit (the shadow goes). The plan pins a frame of the motion with a service active at the same count as without one. **Superseded (2026-12-04):** the code rebuilds the tree on six frames of an open and close, not three: the enter's first frame (the dialog's nodes come in), the latch and the hand-over; the exit's first frame, the latch clearing once the content has faded out, and the exit's last frame (the nodes go). On the tuned spring the enter outlasts the open's announcement (kept 1,000 ms), so a seventh rebuild comes where it expires, on frame 122 of the enter at 120 Hz (`tests/island_heap.rs`: `a_service_rebuilds_the_tree_on_seven_frames`).

## 11. The component contract (rule 13)

- **Theme roles only:** `surface`, `scrim`, `raised_shadow_style`, `RADIUS.l`, `SPACE` steps; the pill's size constants are the island's own geometry, not colours or type.
- **Dark mode:** the canvas and the bindings read `Env::dark`; a switch during the motion repaints with the other theme, with no rebuild.
- **Font scale and bold text:** they change the card's layout; the target follows through `frame_signal`, with no rebuild. The pill holds no text.
- **48 dp targets:** at rest and during the whole motion (§10).
- **Keyboard:** the actions are reached and activated once the content shows (§7.3); Back closes as today.
- **Nothing allocated at rest, no frame at rest:** the ticker stops at the end of the enter and the exit; the canvas reads nothing that changes at rest.
- **Gallery page and tests:** the gallery's Sheets page gains an island variant (plan task 6), with the unit tests of plan tasks 3 to 5. **Superseded (2026-12-04):** the gallery page is the Widgets page, whose "Open island dialog" button sits beside "Open dialog"; the Sheets page has no island variant, and the lab's scene S9 and `open=s9` show S3's sheet with an island dialog.

## 12. Cost per frame and how it is pinned

| Frame | Platform motion | Island (bound) |
| --- | --- | --- |
| Shape-only frame of the enter or the exit | 12 | at most the platform motion's frame: one signal write and one canvas repaint, 9 as plan task 1 measured it with `Signal::update` (11 with `Signal::set`) |
| Frame in which the content also fades | 12 | pinned at its measured count: the above plus the card's visual binding re-run on the progress, 13 as plan task 1 measured it (15 with a separate level signal). One over the platform motion's frame, for the content's fade in and fade out only (150 ms and 90 ms when decided on 2026-12-03, 200 ms and 150 ms since 2026-12-05) |
| The same frames with an accessibility service active | 74 a frame of the enter, 187 a frame of the exit (the tree is rebuilt every frame) | equal to the frame without a service |
| First frame of the enter, last frame of the exit | 27 and 30 | measured and pinned |
| At rest | 0, no frame requested | 0, no frame requested |

The progress signal is written every frame of the motion; the content level, the latch and `settled` only when their value changes (`Signal::set` marks dependants dirty whatever the value). The canvas's repaint cost per frame is not measured anywhere today: plan task 1 measures it in a scratch copy with the callback's real reads, and if a shape-only frame exceeds the platform motion's frame, the plan stops and reports before task 4a builds on it. **Superseded (2026-12-04):** the pins are 8 for a shape-only frame and 12 for a frame in which the content also fades (the card's binding reads the morph only while the content fades), and they live in `framebind-widgets`' `src/tests/island_heap.rs`, on S3's dialog at the Poco's size and 120 Hz, because the gallery cannot reach a crate-private choice before the public names exist (plan task 5). The pins (exact counts, `assert_steady`, `assert_at_rest`) live in a gallery test beside `dialog_fade.rs`, on the S3 page at the Poco's size and 120 Hz, as the platform motion's pins do; the platform motion's pins (12 heap operations a frame of the motion, 27 the first frame of the enter, 30 the last frame of the exit, 74 a frame of the enter and 187 a frame of the exit with an accessibility service, 0 after (`6f53c0d0`, `crates/framebind-gallery/src/tests/dialog_motion.rs`)) do not move.

## 13. The native comparison (rule 17)

Android has no island motion: the motion is an Apple-style option, not Android's, and the docs say so. Rule 17 asks for the same feature built natively, so the comparison has two parts:

1. **The same motion in Compose (the like-for-like twin, which decides "behind").** The Compose twin's Sheets page gains an island variant, opened with `--es open sheets-island`: the same pill, the same geometry and gap rule, the content's fade, and a Compose spring with the same stiffness and damping ratio (`Animatable` with `spring(dampingRatio = 0.7f, stiffness = 600f)`; Compose's spring is a unit-mass spring with these two values, as stated to this project; plan task 1 reads Compose's spring source and records whether the two models match before the constants are copied), drawn in the app's own window with `drawBehind { drawRoundRect(..) }` over a scrim, so its frames are the app's and `compare.sh` counts them. Compose is a dependency of the comparison app only (rule 17).
2. **The platform dialog (context only).** The existing `page:sheets` run of the twin's `Dialog` and the gallery's platform motion. The twin's dialog is a window the system animates, so its own frame counts do not hold that motion (`2026-12-03-poco-dialog-motion.md`); the comparison there is the motion's duration and the gallery's cost per frame.

Measured per open and per close, release against release: frames drawn, the time in motion (from frame timestamps: `motion_ms` per burst), CPU per frame and per open or close (`cpu_ms_per_frame` times the frames, and `cpu_pct` over the window), missed vsyncs and refreshes, the presentation interval's 99th percentile, and the gallery's frame report (`ui_ns`, `gpu_ns`). A measure that reads behind the Compose island twin is an open defect (rule 17). Against the platform dialog the island is longer by design (about 0.48 s to settle on the enter, against the Material motion's 220 ms enter and 150 ms exit), so it draws more frames; those totals are recorded as context, not a verdict (the maintainer, 2026-12-03). **Superseded (2026-12-04):** the spring of both apps is stiffness 100 with damping ratio 0.7 (§6.1), so the enter takes about 1.1 s; the twin's `Animatable` uses `spring(dampingRatio = 0.7f, stiffness = 100f)`.

Rule 17 also asks for iOS. No iOS host exists, so the iOS half of the comparison (a SwiftUI twin) waits for one and is recorded as open in the results file.

## 14. Measurement plan

- **Host:** the island's unit tests (geometry, gap rule, phases, reversal, settling) on plain values; the dialog tests through `TestApp`; the heap pins of §12; a new scene in the scene set (S9, "island dialog half way", approved: S3's page with an island dialog stepped a fixed number of frames at a fixed frame time from its open, so the shape is about half way, so the reference renderer has its image and the cost model its figure), its golden lines new and every other line unchanged.
- **Poco (release, the maintainer's word for the phone):** `scripts/compare.sh run page:sheets-island --apps gallery,compose` (a new scenario: the gallery opened with `open=s9`, approved, on the island variant of S3, the twin with `--es open sheets-island`; tap "Done", 2 s, tap "Close", 2 s, ten times, as `page:sheets`), and `page:sheets` again to show the platform motion's run beside it; `scripts/measure.sh release` for settled memory within the budget of "Verify a change" step 11 (the island adds a canvas and no memory beyond its elements).
- **Test Lab Pixel 8:** `scripts/lab-energy.sh --probe 5` with an island arm beside the sheets arms of the gallery and the Compose twin (CPU per open and close, the current focus since 2026-11-30), and `--probe 8` for the frames each app's layer presents and the compositor's work per frame.
- **By eye on the Poco:** the pill's place against the phone's cutout and status bar, the bounce, the content's arrival, dark mode; the spring and the content times tuned here; with `--allow-screenshots` for a capture.
- **Pass:** no frame over budget in release on the Poco; CPU per open and per close level with or ahead of the Compose island twin; the heap pins of §12; a settled island dialog's scene equal to S3's settled dialog frame; the platform motion's pins (12, 27, 30, 74, 187, 0) and the scene-set goldens unchanged.

## 15. Risks

| Risk | Where it shows | Guard |
| --- | --- | --- |
| A canvas repaint costs more heap operations than a binding re-run | the per-frame bound of §12 | plan task 1 measures it first, with the callback's five reads; the plan stops if a shape-only frame passes the platform motion's |
| The canvas reads the box's `frame_signal` from a scope the debug check does not accept (a canvas may only read what its element outlives) | a debug assertion in the paint walk | plan task 1 checks it; the fallback is a signal of the island's own, written by an effect on the frame signal |
| A swap-frame jump between the canvas's shape and the card's own quad | the end of the enter, the start of the exit | the 0.01 px test of §5.3 |
| The switched platform motion leaves a binding at rest that the island does not have, so the two settled scenes differ | the byte-equality of §5.3 | the requirement is S3's settled golden, which the switch keeps; plan task 4a reads the switched code before it compares |
| Content outside the shape for a frame (a card whose content is laid out in its padding, a custom body with negative margins) | the first frames of the content's fade | the gap rule uses the card's padding and the corner's radius; the doc of `DialogMotion::Island` says a body drawn into the padding can show outside the shape for a few frames |
| A control inside the app's body is activated by keyboard or an accessibility service before the content shows | the first ~0.1 s of an enter | the actions are disabled until the latch; the body's limit is in the doc of `DialogMotion::Island` (§7.3) |
| The overshoot cap is visible as a flattened bounce | the enter's peak | `tanh`, not a hard cap; checked by eye on the phone |
| An Apple-style motion surprises Android users | the look | opt-in only; `Platform` stays the default (pillar 3) |
| The name "Island" is read as Apple's product name | the API | §3.1 |
| The pill sits below a phone's cutout rather than on it, or near a large cutout | the look | the safe area includes the cutout, so the pill is never under it; alignment is a non-goal |
| On an iPhone with Apple's own island, a second pill drawn just below it | an iOS host, which does not exist today | recorded; the iOS host design decides whether `Island` reads a hardware place there |
| Two motions double the dialog's test matrix | test time and upkeep | the island's tests sit in their own files; shared rules (reduce motion, chained dialogs) run once per motion through one helper |
| `dialog.rs` grows past its subject | rule 18 and guideline 60 | the island lives in `dialog/island.rs` (state and geometry) and `dialog/island_paint.rs` if the canvas callback needs a file of its own |
| The tree rebuilds at the latch and the handover | an accessibility service's load | three rebuilds per open and close, pinned (superseded: six, and a seventh where the open's announcement expires; §10) |

## 16. Decided (the maintainer, 2026-12-03)

1. The names: `DialogMotion { Platform (default), Island }`, `#[non_exhaustive]`, and `Dialog::motion(DialogMotion)` (§4.3).
2. No app-wide default (§4.2).
3. The spring (600, 0.7) and the content times (150 ms in, 90 ms out) are proposals, tuned by eye on the phone in plan task 8 (§6.1). Tuned on 2026-12-04: the spring is (100, 0.7); the content times stay. Decided on 2026-12-05: the default spring is (60, 0.7), the content times are 200 ms in and 150 ms out, and `Dialog::island_spring` lets an app set the spring.
4. The pill is 120 by 36 dp, 8 dp below the safe area's top, with no hold before it grows (§5.2).
5. A scrim tap during the enter closes the dialog through the reversal, as the platform motion does; the shield stays over the card's parts, and the actions stay disabled, until the content shows (§7.3, §8).
6. The card's accessibility bounds stay the laid-out rest box during the morph (§10).
7. `Dialog::fade` is renamed `Dialog::animated` by the switch to the Material motion; `animated(false)` turns off either motion (§4.5, §9).
8. The Compose island twin decides "behind"; the platform dialog is context only (§13).
9. S9 and `open=s9` (§14).
10. `Env::power_saving` has no effect on the island; only `reduce_motion` and `animated(false)` turn it off (§9).
11. No public tuning config (§2).
