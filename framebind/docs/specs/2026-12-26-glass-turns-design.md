# Glass that turns light or dark by what lies under it (design)

**Closed on 2026-12-28, do not build.** Apple's glass was measured on macOS 27.3 and does not turn by content, so our bar keeps its side and its dimming ([D-VIEW-16](../decisions.md#d-view-16)). iOS 27 was measured on 2026-12-28 and does not turn ([result](../../benchmarks/results/apple/2026-12-28-tab-bar-ios27.md)). Kept as a record.

**Status:** written on 2026-12-26. Nothing here is built. The plan is [`../plans/2026-12-26-glass-turns.md`](../plans/2026-12-26-glass-turns.md). The three questions are answered (section 10).

**The decision it was written for** (the maintainer, 2026-12-26, taken back the same day after the measuring): the floating glass tab bar switches between light and dark as Apple's does, its labels with it. This was to replace the rule [D-VIEW-16](../decisions.md#d-view-16). The general rule for the Glass look is "whichever is closer to Apple's".

**How facts are marked.** *Documented*: Apple says it in a source linked here. *Seen*: a report or a capture shows it. *Measured*: a number from this repository, with its file. *Computed*: worked out on 2026-12-26 from the tone numbers in `framebind-look-glass/src/model/mod.rs`, with no build. *Estimate*: neither. A provisional number has a task that settles it.

**Words.** *Side*: light or dark. *Home*: the side of the app's theme. *Away*: the other side. *Turn*: the change from one to the other. *Y*: the Rec. 709 luma of sRGB-encoded values, 0 to 1, which the glass's tone curve reads.

## 1. What Apple does

### 1.1 Documented

| Subject | What Apple says | Source |
| --- | --- | --- |
| Which glass turns | "Small elements like navbars and tabbars, constantly adapt their appearance depending on what's behind them. They also flip from light to dark based on the background" | [WWDC25 219](https://developer.apple.com/videos/play/wwdc2025/219/) |
| | "A smaller size is clearer, and switches between light and dark mode automatically, to increase contrast" | [WWDC25 284](https://developer.apple.com/videos/play/wwdc2025/284/) |
| | "For smaller elements like toolbars and tab bars, the system can adapt Liquid Glass between a light and dark appearance in response to the underlying content" | [HIG, Color](https://developer.apple.com/design/human-interface-guidelines/color) |
| Which does not | "Bigger elements, like menus or sidebars also adapt based on context, but they don't flip from light to dark. Their surface area is too big and transitions like these would be distracting" | WWDC25 219 |
| Labels and icons | "symbols and glyphs [...] flip from light to dark and vice versa, mirroring the glass's behavior to maximize contrast. All content placed on the Regular variant will automatically receive this treatment" | WWDC25 219 |
| | "becoming darker when the underlying content is light, and lighter when it's dark" | HIG, Color |
| Regular and Clear | Clear "does not have adaptive behaviors". "It needs a dimming layer to darken the underlying content" | WWDC25 219 |
| | Over bright content "consider adding a dark dimming layer of 35% opacity" | [HIG, Materials](https://developer.apple.com/design/human-interface-guidelines/materials) |
| The trigger | "The toolbar glass will even switch between a light and dark appearance if the scrolled content is especially bright or dark" | [WWDC25 310](https://developer.apple.com/videos/play/wwdc2025/310/) |
| | "As you scroll through content, the glass automatically adapts to the content underneath, changing from light to dark" | [WWDC25 323](https://developer.apple.com/videos/play/wwdc2025/323/) |
| Several surfaces | In a container "the adaptive appearance of the glass is shared across the grouped elements, which ensures that they maintain a uniform appearance" | WWDC25 310 |
| The app's colours | The turn "is communicated to the toolbar's content using the NSAppearance system so any work that you've done to support Dark Mode applies here as well" | WWDC25 310 |
| | "the glass and its content will switch to light or dark mode automatically, when using dynamic colors" | WWDC25 284 |
| A tint | A tint gives "a range of tones that are mapped to content brightness underneath the tinted element" | WWDC25 219 |
| Settings | Reduce Transparency is "frostier and obscures more". Increase Contrast makes elements "predominantly black or white" with a contrasting border. Reduce Motion "decreases the intensity of some effects and disables any elastic properties" | WWDC25 219 |

### 1.2 Seen, not documented

- **It may have changed since.** A developer reports that toolbar glass follows the device's appearance from iOS 26.3 or 26.4 on, and no longer the content ([thread 826356](https://developer.apple.com/forums/thread/826356)). A reply in [thread 832808](https://developer.apple.com/forums/thread/832808) says that there is no way to turn the adaptivity off and that 27.0 flashes less. Both were read through search extracts: the forum refused the pages. Whether the reply is from Apple is not checked.
- **It wants a mostly dark page.** MacRumors wrote of iOS 26 beta 3 that Safari's bar still turns "if the content you're scrolling over is predominantly dark, but there's a higher threshold" ([article](https://www.macrumors.com/guide/ios-26-beta-3-liquid-glass-changes/)).
- **A page change can leave the old side** until the new page scrolls, on iOS 26.5.1 ([thread 834761](https://developer.apple.com/forums/thread/834761), an extract). It is reported as a fault. We do not copy it.
- **Our captures** (`.superpowers/sdd/2026-12-08-apple-look/apple-glass/`, macOS 27.3, SwiftUI's `glassEffect`, no content on it) show no turn. In the dark mode a 44 dp circle over orange (Y 0.63) keeps the dark tone, and so does a 62 dp bar over half white, half black. They settle nothing about a tab bar: no small surface there has only white under it in dark, or only black in light, the glass has no label, and it is not a system bar.

- **Measured on 2026-12-26: on macOS 27.3 it does not turn.** The system tab bar, toolbar buttons, `glassEffect` in Regular and Clear and a glass button keep the side of the window's mode over white, black, every grey, five colours, halves, quick swaps, a tab change and a scroll. In dark over white the white label stands at about 1.97:1 on Regular. The table is in the plan's execution notes. iOS 27 is not measured.

### 1.3 Not documented: to measure

On macOS 27.3 there is no turn to measure (1.2). The list stands for iOS 27.

The thresholds and whether they differ by direction; what is averaged over which area; the shortest time between turns; the length and curve of the animation; the turn at the slider's Tinted end; the turn under each setting; and first of all whether the tab bar of iOS 27 and macOS 27 still turns. The plan's task 1 measures these. The numbers of section 5 are provisional until then.

## 2. When a label stops reading

*Computed* for Regular at the small size, with the look's own labels. WCAG 2.2 asks 3:1 of icons and large text; the code holds 3.1:1 (`legible.rs`).

| Level | Dark glass, white label: over white | Reads at 3.1:1 up to grey Y | at 4.5:1 up to | Light glass, black label: over black |
| --- | --- | --- | --- | --- |
| 0 (Clear end) | 1.97:1 | 0.60 | 0.42 | 3.67:1 |
| 0.25 | 1.97:1 | 0.60 | 0.41 | 4.58:1 |
| 0.5 (default) | 1.98:1 | 0.60 | 0.42 | 5.68:1 |
| 0.75 | 3.26:1 | all | 0.64 | 7.61:1 |
| 1 (Tinted) | 5.24:1 | all | all | 9.90:1 |

At `Compact` the label has an alpha of 0.847. Dark glass then reads up to Y 0.53 to 0.54 at the first three levels, and light glass over black gives 2.61:1 at level 0, 2.96 at 0.25 and 3.31 at 0.5.

Three facts follow:

1. **Dark glass needs the turn.** Over a bright page nothing but a turn or the dimming makes white labels read.
2. **Light glass with black labels reads over nearly everything.** So light is the side to go to when a page is mixed. A bar that turns dark over a dark page does so for its look, not to be read.
3. **Luma alone does not decide.** Over saturated colours a white label can fall under 3.1:1 from Y 0.24 on. The rule needs the colour, and measures contrast.

## 3. Ways to know what lies under the bar

What the code gives: glass has 2 ms of GPU time on a phone (`GLASS_BUDGET_NS`). *Measured* on the Poco: 0.91 ms in the mean, 1.74 ms at most (glass plan, "Task 13, the documents"). A layer's backdrop holds at most 2,048 instance draws. A kept backdrop costs no pass.

### 3.1 The four ways

**A. An estimate on the CPU, in the paint walk.** When the walk meets the bar, the scene holds every instance under it, in draw order (`paint.rs`, `paint_glass`). A small grid of colours is worked out from them.

**B. A tiny image, averaged on the GPU and read back** two or three frames later.

**C. The shader alone** decides, for the glass and for what is drawn over it.

**D. The renderer's plan.** It lists the instances of each backdrop and knows by its key when they changed. It could make A's estimate on the render thread, only when the key moves.

| | A. CPU estimate | B. Read back | C. Shader alone | D. The plan |
| --- | --- | --- | --- | --- |
| **Security** | No pixel leaves the GPU. Solid glass asks for no estimate. One grid of colours lives during a paint | The first read of drawn pixels into CPU memory at run time. The buffers need a wipe at a purge, a lock and a secret's arrival, on each backend. An unmarked secret is in the mean | Nothing leaves the GPU | As A, and a value crosses from the render thread to the app |
| **Flat colours, cards** | Exact but for the blur's spread | Exact | Exact | As A |
| **Text** | A constant share of each glyph's box | Exact | Exact | As A |
| **Photos** | From 8 x 8 mean colours kept for each picture | Exact | Exact | As A |
| **Kept backdrop** | Does not matter | Nothing new to read; the last value holds | Does not matter | No work at all |
| **Delay to the decision** | None: the same paint. The first changed pixels are in the next frame | 2 to 3 frames and a thread crossing. At rest something must wake the app for the last value | None | 1 to 2 frames and a thread crossing |
| **At rest** | Nothing | Nothing, after the last wake | A running turn has nobody to ask for its frames | Nothing |
| **While scrolling** | CPU: one pass over the scene's instances. *Estimate* 10 to 30 µs on a phone; limit in section 8 | GPU: passes down to a few texels and a copy, *estimate* 20 to 50 µs, more memory traffic | A texture read for each glyph vertex on the bar | A little less than A |
| **Memory** | 256 bytes a picture, 128 KiB at 512 entries | A buffer for each frame in flight | A state texture; more bytes in every glyph instance | As A |
| **Hysteresis, least time, no motion** | Plain code | Plain code | Needs state kept on the GPU | Plain code |
| **Labels, pill, accent, focus ring** | The theme of the side: every widget follows | The same | Each instance carries two colours; opaque paths and damage learn of it | The same |
| **Tests without a device** | All of it. The estimate is held to the CPU reference's backdrop | The rule only. The copy, the fences and the wipe need devices | Pixels only | All but the crossing |
| **Metal, Vulkan, Direct3D** | No line in any backend | Three implementations, and Direct3D's glass does not exist | Three, plus glyph and icon shaders | Shared, but the way back is host work |

### 3.2 The choice: A

A is recommended. It is the safest of the ways that can hold a rule over time, it costs no GPU time and no frame, it has no delay, every part is tested without a device, and the Direct3D backend gets it for nothing. It costs a second pillar a little: some microseconds of CPU in each painted frame that has a turning surface, and 256 bytes a picture. It is less exact over text and photos; the gap between the thresholds is wider than the error allowed (section 8).

- **B loses** on security (a new path for pixels) and on developer time (three backends), for an exactness that a switch with two states does not need.
- **C loses** because a turn needs memory and time. Without them the bar flickers at a threshold, and an animation at rest has nobody to draw it.
- **D loses** because the crossing brings back the delay and the wake at rest, to save microseconds.

## 4. Security

1. **Solid glass has no estimate.** The walk first asks `SecretRects::show_through` for the surface's reach. If a secret is in it, the surface is solid and nothing is estimated. The estimate covers the visible part of the surface, which lies inside the reach. So no colour of a marked secret is ever in an estimate.
2. **The side does not move while the glass is solid.** It keeps the side it had before the secret came. What moved it was painted when no secret was in reach. A first paint over a secret takes home. So the reveal of a password under a bar changes neither the side nor the time of a turn. A turn that was waiting is dropped; one that is running goes to its end.
3. **When the secret leaves**, the next paint estimates again. The side then follows what is there, not what was.
4. **What a turn tells.** One bit, to somebody who sees the screen or to code inside the app: under the bar it is mostly light or mostly dark. The blurred picture on the bar tells more. The state's limit is that of the glass: a secret that nobody marked shows blurred, and counts in the estimate.
5. **Who gets a value.** No public item gives a colour, a contrast or a grid. The side, as a share from 0 to 1, is readable by the code that made the surface, since widgets are a crate of their own. It is not in the accessibility tree, in a warning, in `FrameReport`, in a log or in a `Debug` output.
6. **How long it lives.** The grid lives in the paint call and is overwritten at its end. Kept from frame to frame: the side, the side wanted, two times. A picture's 8 x 8 colours live in its cache entry, in memory that is wiped when the entry goes, on a lock and on eviction, as its pixels are. They are made for every picture, since the mark is known only when it is painted, and are not read for a marked one.
7. **Lock and background.** `wipe_sensitive` puts every surface back to home and forgets the rest, so no side from before a lock is seen after it.
8. **Two lines.** The renderer's own check for secret pictures (D-SEC-25) stays. If the walk missed a marked picture, its colours could enter the estimate; the estimate therefore skips the whole surface when it meets a picture whose `secret` flag is set, and answers "solid".

## 5. The rule

### 5.1 The grid

- 16 columns by 4 rows over the visible part of the surface, each cell a linear-light RGB mean, starting from the clear colour. A round button uses the same grid.
- The walk goes over the scene's instances in draw order and lays each over the cells it meets: its colour, by its alpha and the share of the cell it covers. Blending is in linear light, as the renderer's; the cell mean is taken on encoded values, as the pass's shrink does.
- A glyph covers a fixed share of its box (`GLYPH_COVER`, set against the reference). An emoji is a middle grey at that share. A shadow is its box at its alpha. A line is its length times its width. Round corners do not count. An earlier glass surface is its fallback, as in the pass.
- A picture gives the mean of its 8 x 8 colours under each cell, cut to its `uv`. One that is not on the GPU draws nothing and counts for nothing, as in the pass.
- The surface's own shadows and what is drawn after it do not count. The scene's darken does not count: a dialog that dims the page turns no bar.

### 5.2 Contrast on each side

A *window* is 4 x 2 cells: on a bar of four tabs one tab wide and half the bar high, about 90 x 31 dp, near two sigmas of its 16 dp blur. For each window and side, core works out the tone of the window's mean colour and the contrast of that side's label on it, with the maths `legible.rs` has today. The *least* contrast of a side is that of its worst window.

### 5.3 The thresholds (provisional)

| From | To | When |
| --- | --- | --- |
| home dark | light | the least contrast on dark is under **3.1:1**, and light's is higher |
| light | home dark | the least contrast on dark is **4.5:1** or more |
| home light | dark | the brightest window has Y **0.20** or less; or light's least contrast is under 3.1:1 and dark's is higher |
| dark | home light | the brightest window has Y **0.40** or more, and light's least contrast is 3.1:1 or more |

**Changed by the answer to question 1 (2026-12-26):** a light home does not turn dark for the look, so the condition "Y 0.20 or less" falls and only the contrast one stays. The way back in the last row then needs a gap in contrast; 4.5:1, as for a dark home, is proposed. Task 5 settles it.

Over greys at the default level the first pair is Y 0.60 and 0.42. Both gaps are 0.18 to 0.20 of Y, more than twice the error allowed. The rule leans to home: the user's theme is what the bar shows unless the page says otherwise clearly.

At the levels 0.75 and 1 a bar in the dark theme never leaves home, since its labels read over white.

### 5.4 Time (provisional)

- A side must be wanted for **120 ms** without a break before the bar turns. A row or a picture that passes does nothing.
- Two turns start at least **500 ms** apart: at most two a second, under WCAG 2.3.1's three flashes.
- When no frame is being drawn, one timer (`after`) ends the wait. Nothing under the bar has changed then, so the last estimate holds. If the wish is gone the timer is cancelled.
- During a fast scroll labels can be under 3.1:1 for up to 500 ms. This is the price of no flicker.

### 5.5 The animation

- **250 ms**, ease in and out (provisional), from where it stands: a turn that reverses goes back from the middle.
- The glass is `GlassStyle::mix` of the two sides. The two small Regular models have the same blur, sharp read and lens, so the reach and the rungs stay, the backdrop is kept over a still page, and a turn costs the composite and the labels alone, about 30 frames at 120 Hz.
- Every colour on the bar is mixed by the same share, but does its change in the first half. A label crosses its glass's own colour once, and does it quickly. This is so for every cross-fade.
- **With Reduce Motion** the side changes in one frame. The thresholds and times stay.

### 5.6 A page that reads on neither side

- With the look's own colours, light reads over everything but at `Compact` at levels under about 0.5, over black.
- With an app's own label colour both sides can fail. The bar then takes the side with the higher least contrast, and home when they differ by less than 0.5.
- **The guard.** One of the two sides is the *resort*: the one `legible` must change least to hold 3.1:1 over all 27 backdrops. That side is held as today, when the theme, the material or the level changes. So one side always reads, or is the flat fill `legible` gives a middle grey. The other side is not dimmed: it is shown only where it reads.
- **Half white, half black** at the default level: dark gives 1.98:1 over the white half, light 5.68:1 over the black half. The bar is light, in both themes.

## 6. What the parts of the bar take

The bar and everything on it take the theme of the side: the look's function run with `LookInput::dark` turned, then the look's `with_adjust` and each `theme_override`, in the same order as home's.

| Part | What it takes |
| --- | --- |
| Labels and icons of the tabs not chosen | the side's `OnSurface` |
| The chosen tab's pill | the side's pill colour over the side's `Surface`, opaque as today |
| Its label and icon | the side's `Primary` |
| Hover and press | the side's `Hover`, `AccentTintStrong`, `Surface` |
| Focus ring | the side's `Focus`; its gap the side's solid bar |
| A badge | the tab bar has none today. One would take the side's `Danger` and `OnDanger` |
| The glass's fallback, border, shadow, outline | the side's, mixed. So a bar that becomes solid in a frame has labels that read on it |

Accessibility: role, name and state do not change with a turn, and nothing is announced.

## 7. For a developer

**With no code** a floating tab bar and a floating button turn. An app that uses theme colours has nothing to do.

**The app's own colours** take part as in Apple's: through dark mode. `Look::with_adjust` and `theme_override` get `input.dark` of the side. A colour that does not look at `input.dark` is the same on both sides, and the rule of 5.6 finds the side it reads on.

**To hold a side:**

```rust
tab_bar(selected).glass_side(GlassSideChoice::Theme)
```

| `GlassSideChoice` | The bar |
| --- | --- |
| `ByContent` (default) | turns |
| `Theme` | stays home, dimmed by `legible` as today |
| `Light`, `Dark` | stays on that side, dimmed by `legible` |

**Surfaces that go together:** `glass_group(child)`. The turning surfaces inside share one side: it is worked out over the windows of all of them. A tab bar and a floating button outside a group decide each for itself.

**In core** (for widget packages): `GlassSide`; `GlassSides { light, dark, home }`, each side a `GlassStyle` with its label colour and hover fill; `BuildCx::bind_glass_sides(e, f) -> GlassTurn`; `BuildCx::join_glass_turn(e, turn)`; `GlassTurn::light_share()`, tracked. The names are the plan's to settle in review.

**In a test:** `TestApp` runs the whole rule with its own clock.

## 8. Behaviour

| Case | What happens |
| --- | --- |
| The first frame | The first paint works out the side. If it is not home, the app paints again before it gives the frame out, as it does after an atlas repack. No waiting time, no animation. At most one more paint |
| A page change by a tab | The new page is judged at its first paint, and the bar turns after 120 ms, animated |
| A push or pop that slides | Judged in each frame; the 120 ms keep it still until one side holds |
| Back from the background, after an unlock | As the first frame. A picture that is not decoded yet counts for nothing, so the bar may turn once when it comes |
| The theme changes | Home moves with it. Judged as the first frame, with no animation of its own |
| The level, the material or the look changes | Judged again at the next paint, with the usual times |
| Clear | Does not turn. `legible` dims it as today, which stands for Apple's dimming layer (question 3) |
| Blur | As Regular: the same tone |
| Reduce Transparency | The frosted glass is Regular's Tinted end: in dark it never needs the turn. It follows the same rule |
| Increase Contrast, power saving | Solid, home, no estimate |
| The renderer ended the glass (`GlassGpuTooWeak`, `GlassOverBudget`) | The host tells the app, and the bar goes home and stays. Until it knows, fallback and labels are of one side, so they read |
| A renderer bound makes the bar solid for a frame | The fallback of the side shown. It turns on as if it were glass |
| A Mac window that is not active | Its own inactive glass (D-VIEW-19) of the side it had. No turn until it is active |
| Several bars | Each for itself, or together in a `glass_group` |
| More than `MAX_GLASS_TURNS` = 8 surfaces in a frame | The later ones are solid and home; the app queues `GlassTurnsFull` once |
| Bar culled, faded out or with no area | No estimate. It keeps its side; after 1 s unseen it is as new |
| A dialog or sheet over the bar | They are painted after it and do not count |
| Sheets, menus, sidebars, snackbars | Do not turn |
| The Soft look | Nothing. Its bar is solid: no estimate, no timer, no second theme |
| A build without `glass` | Nothing |

**Cost limits, held by tests:** no heap operation in a steady frame; no frame at rest; the estimate at most 30 µs at the 99th percentile on the Poco while the Images page is flung (task 9). At rest nothing runs. A frame drawn for another reason, a spinner for example, does pay the estimate, since the walk paints the whole page.

**Error limits:** each window's mean within 0.04 of the reference's backdrop on flat colours and cards, within 0.08 over text and photos.

## 9. What becomes of `legible.rs`

It stays, with less to do. It no longer dims a bar that turns, but for the resort side. It still holds Clear and a bar whose side the app chose. Its contrast maths moves to core, where the rule needs it, and `legible.rs` calls that. D-VIEW-16 is replaced by a new decision.

Not part of this: turning the content's own scroll edge; the status bar's icons; Apple's merging of shapes.

## 10. Questions for the maintainer

**Answered on 2026-12-26: 1a** (the maintainer), **2a and 3a** (by the general rule, "whichever is closer to Apple's"). The iPhone half of task 1 is still open; if the bar of iOS 27 turns, 1 is looked at again.

**1. If Apple's bar of today no longer turns by content, which one do we follow?** Reports say that iOS 26.4 changed toolbars. Task 1 measures the tab bar on macOS 27 and iOS 27. It needs a small probe built on your Mac and an iPhone run at Firebase Test Lab (up to 2 of the 5 runs a day).

- a. The latest system. If its bar follows the theme, ours turns only when its labels would not read, and does not turn dark in the light theme. Costs: that one row of 5.3.
- b. The behaviour of WWDC25, whatever is measured. Costs: ours differs from the system's bar beside it.
- **Recommended: a.** It is your general rule, and the part that makes labels readable stays in both.

**2. What turns, besides the tab bar?**

- a. The tab bar and floating buttons (`Button::floating`, `IconButton::floating`). Costs: one small task more. A button's label has today no guard at all over a bright page.
- b. The tab bar only. Costs: a light bar beside a dark button over the same photo.
- **Recommended: a.** Apple turns small glass, not the tab bar alone.

**3. Does Clear turn too?**

- a. No: it stays dimmed as today. Apple says that Clear has no adaptive behaviour and needs a dimming layer. Costs: over a bright page a Clear bar in dark is darker than its glass.
- b. Yes, as Regular. Costs: ours does what Apple's does not.
- **Recommended: a.**
