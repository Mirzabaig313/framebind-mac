# Glass that turns light or dark (implementation plan)

**Closed on 2026-12-28, do not build.** Apple's glass was measured on macOS 27.3 and does not turn by content, so our bar keeps its side and its dimming ([D-VIEW-16](../decisions.md#d-view-16)). iOS 27 was measured on 2026-12-28 and does not turn ([result](../../benchmarks/results/apple/2026-12-28-tab-bar-ios27.md)). Kept as a record.

**Status:** written on 2026-12-26. Nothing is built: tasks 2 and 3 were started and stopped the same day. The Mac half of task 1 is measured (execution notes). It plans [`../specs/2026-12-26-glass-turns-design.md`](../specs/2026-12-26-glass-turns-design.md) ("the design").

**Goal:** the Glass look's floating tab bar takes the light or the dark side by what lies under it, with everything on it, and no pixel is read back from the GPU. It would replace the dimming of [D-VIEW-16](../decisions.md#d-view-16).

**The way:** the paint walk works out a small grid of colours from the scene's own instances. Core decides with hysteresis and time limits. The widgets draw the bar in the theme of the side.

## Constraints

- [`../../AGENTS.md`](../../AGENTS.md) in full. Tests first; each failing line is recorded.
- No backend changes: no line under `metal/`, `vulkan/` or `d3d/`, no shader. The golden lines of the scene set do not move.
- No public item, warning, report, log or `Debug` output carries a colour, a contrast or a grid.
- No heap operation in a steady frame, no frame at rest.
- Builds and tests run on the Linux machines through `.superpowers/sdd/on-box.sh`. A Mac or the phone is used in tasks 1 and 9 only, after asking.
- The tree holds other sessions' edits (`style`, `paint.rs`, `button.rs`, the Direct3D work). Read `git status` before each task.
- A public item changes `docs/public-api/*.txt` and `CHANGELOG.md` in its own task.

## Review focus

1. A marked secret in an estimate, by any path (task 4, `opus` at `medium`, as a security review).
2. The side while the glass is solid, and at a reveal.
3. A bar whose glass and labels are of different sides in one frame.
4. Work or a timer left at rest.

## Order

| Task | Size | Waits for | Where |
| --- | --- | --- | --- |
| 1. Measure Apple's bar | M | question 1's go-ahead | **a Mac and an iPhone** |
| 2. The grid of a scene | M | nothing | Linux |
| 3. The colours of a picture | S | nothing | Linux |
| 4. The estimate in the paint walk, with the secret rule | M | 2, 3 | Linux |
| 5. The rule: contrast, thresholds, time | M | nothing | Linux |
| 6. The turn in core: frame, timer, animation, first frame | L | 4, 5 | Linux |
| 7. The theme of a side, and the tab bar | L | 6 | Linux |
| 8. Floating buttons, groups, and the glass the renderer ended | M | 7; question 2 for the buttons | Linux |
| 9. Measures and a look by eye | M | 7 | **the phone; a Mac** |
| 10. Apple's numbers and the documents | S | 1, 7, 8, 9 | Linux |

Tasks 1, 2, 3 and 5 can run side by side. Tasks 2 to 8 use the design's provisional numbers; task 10 puts Apple's in their place. If task 1 finds that Apple's bar does not turn, only the rows of the rule change (the design, question 1).

---

### Task 1: Measure Apple's bar (M; **a Mac and an iPhone**)

**Question:** does the system tab bar of macOS 27 and iOS 27 turn by content, at which brightness, over which area, how fast, how often?

**What to make:** a small SwiftUI probe beside `active.swift`: a `TabView` with a system tab bar over a page the probe controls, and a `glassEffect` capsule with a label. No Framebind code.

**Scenes,** each in the light and the dark mode:

1. Grey from 0 to 1 and back in steps of 1/32, each held for 2 s: the threshold of each direction.
2. Half white and half black, side by side and one above the other; one white quarter that moves along the bar: the area.
3. White and black swapped every 100, 250, 500 and 1,000 ms: the least time.
4. One swap, filmed at the display's rate: the length and curve, of glass and label apart.
5. Blue, red, green, orange and yellow pages: luma or contrast.
6. Scene 1 again at the slider's ends, for Clear, under Reduce Transparency, Increase Contrast and Reduce Motion.
7. A tab change to a page of the other brightness, without a scroll.

**Record:** captures and `turns.json` in `.superpowers/sdd/2026-12-08-apple-look/apple-glass/turns/`, with the OS version, and a table in the execution notes. Say of each number whether it was measured or read by eye.

**Stop:** if the system bar cannot be captured on an iPhone, the Mac's numbers stand and the note says so. Change no system setting of the maintainer's Mac without asking; put back what was changed.

---

### Task 2: The grid of a scene (M; Linux)

**Files:** new `crates/framebind-render/src/scene/light/mod.rs` and `scene/light/tests.rs`; `scene/mod.rs` (one `mod` line). No picture yet: a trait `PictureLights` gives a slot's colours, `None` in this task.

**Interface:** `Scene::light_under(&self, area: Rect, lights: &dyn PictureLights) -> Under`. `Under` is `Grid(LightGrid)`, `Secret` or `Nothing` (no area). It is outside the version promise, and its `Debug` prints no value.

**Failing tests:**

| Test | Holds |
| --- | --- |
| `an_empty_scene_gives_the_clear_colour` | the base |
| `a_card_counts_by_the_area_it_covers` | shares of a cell, at the edges too |
| `a_scrim_blends_in_linear_light` | half black over white is 0.735 encoded, not 0.5 |
| `later_instances_cover_earlier_ones` | draw order across layers and kinds |
| `a_clip_cuts_what_counts` | the clip |
| `darkened_content_counts_as_undarkened` | a dimmed page turns no bar |
| `earlier_glass_counts_as_its_fallback` | as the pass draws it |
| `hostile_numbers_leave_the_grid_finite` | NaN, infinite and huge boxes |
| `an_estimate_allocates_nothing` | the heap |
| `the_estimate_is_near_the_reference` | each window's mean against the reference's backdrop: 0.04 on flat colours and cards, 0.08 over text, on the glass scenes, `glass_photos.rs` without its photos, and 500 random scenes with a fixed seed |

`GLYPH_COVER` is set by the last test: the share with the least error over text of 10 to 34 dp.

**Breaks:** blend in encoded values; ignore the clip; walk by kind and not by layer; count the darken; leave out the earlier glass.

---

### Task 3: The colours of a picture (S; Linux)

**Files:** new `crates/framebind-core/src/image/lights.rs` and `image/lights/tests.rs` (as a folder, rule 84); `image/cache/jobs.rs` (made on the pool, after the decode); `image/cache/mod.rs` (kept with the entry, read by slot).

**What it is:** 8 x 8 means of RGBA, 256 bytes, in wiped memory. Large pictures are sampled: at most 64 pixels a cell, so at most 4,096 reads.

**Failing tests:** `each_cell_is_its_part_of_the_picture`; `a_clear_pixel_counts_by_its_alpha`; `a_picture_under_eight_pixels_has_its_lights`; `a_lock_wipes_the_lights_with_the_pixels`; `an_evicted_entry_leaves_no_lights`; `a_slot_never_shows_an_older_pictures_lights`; `debug_prints_no_light`; `the_ui_thread_makes_no_lights`.

**Breaks:** keep the lights at a release; read them by slot without the generation; make them on the UI thread.

**Cost to record:** the time on the pool for a picture of 512 px a side and one of the largest size.

---

### Task 4: The estimate in the paint walk (M; Linux; security review)

**Files:** `crates/framebind-core/src/paint.rs` (`paint_glass`: ask the secrets, then the scene, before the surface's own shadows are pushed); new `crates/framebind-core/src/glass_turn/mod.rs` with what an element asks for; `element/mod.rs` (one boxed field, as `glass` has); `scene/light/mod.rs` (pictures).

**Order in `paint_glass`:** the reach; `show_through`; if solid, no estimate; otherwise `light_under` over the visible part. `Under::Secret` makes the surface solid too.

**Failing tests:**

| Test | Holds |
| --- | --- |
| `glass_over_a_secret_asks_for_no_estimate` | a password in the reach, inside and outside the visible part; a counter in the test build |
| `a_reveal_moves_neither_side_nor_time` | a masked field, then revealed, under and beside the bar: same frames, same side, same timers |
| `a_marked_picture_missed_by_the_walk_answers_secret` | with `BLIND` set: the second line |
| `more_than_sixteen_secrets_ask_for_no_estimate` | the full list |
| `a_photo_counts_by_the_part_shown` | `uv`, `Cover`, a cut and a faded picture |
| `a_picture_not_yet_drawn_counts_for_nothing` | as the pass |
| `estimates_over_photos_are_near_the_reference` | 0.08, over `glass_photos.rs` |
| `an_element_that_asks_for_nothing_costs_nothing` | no estimate for sheets, sidebars and the Soft look |
| `the_ninth_turning_surface_is_solid` | `MAX_GLASS_TURNS`, one `GlassTurnsFull` |

**Breaks:** estimate before the secret check; estimate over the reach and not the visible part; skip the picture's flag; ask after the shadows are pushed.

---

### Task 5: The rule (M; Linux)

**Files:** new `crates/framebind-core/src/glass_turn/rule.rs` and `glass_turn/tests/rule.rs`: plain code, no tree, no clock of its own. `toned_luminance`, `ratio_of_luminances` and `relative_luminance` move to core as a pure move of their own first; `legible.rs` and `look.rs` call them.

**Interface:** `Turning::step(&mut self, grid: &LightGrid, sides: &GlassSides, now_ns: i64) -> Step`. `Step` is `Stay`, `WaitUntil(ns)` or `Turn(GlassSide)`.

**Constants (provisional):** `READS` 3.1, `READS_WELL` 4.5, `DARK_PAGE` 0.20, `LIGHT_PAGE` 0.40, `SETTLE_MS` 120, `LEAST_BETWEEN_TURNS_MS` 500.

**Failing tests:**

| Test | Holds |
| --- | --- |
| `each_threshold_turns_at_its_own_brightness` | the four rows of the design's 5.3, up and down |
| `a_page_between_the_thresholds_keeps_the_side` | from both sides |
| `half_white_half_black_is_light` | in both themes, side by side and one above the other |
| `one_white_card_under_one_tab_turns_dark_glass` | the window, not the mean |
| `the_tinted_end_stays_home_in_dark` | levels 0.75 and 1 |
| `a_saturated_page_is_judged_by_contrast` | orange turns dark glass, blue does not |
| `a_passing_row_turns_nothing` | under 120 ms |
| `turns_keep_their_distance` | black and white swapped in every frame for 10 s: at most 20 turns |
| `an_ink_that_reads_nowhere_takes_the_better_side` | a middle grey |
| `noise_of_the_error_allowed_never_turns_it_back` | random error of 0.08 on every window |
| `the_shown_side_reads_after_the_wait` | every pair of 27 colours on the two halves, all levels, both densities: 3.1:1, or the best of the two after the guard |

**Breaks:** one threshold for both directions; the mean in place of the worst window; no settle time; the time counted from the turn's end.

---

### Task 6: The turn in core (L; Linux)

**Files:** `glass_turn/mod.rs`; `app/mod.rs` (`frame`: after the paint, as `publish_image_states`); `app/wipe.rs`; `view/` (the calls of the design's section 7); `style/glass.rs` (nothing new: `GlassStyle::mix`).

**Steps:**

1. The state of each surface, kept with its element, gone with it.
2. After a paint: step the rule. A turn writes the target; `WaitUntil` sets one timer with `after`, replaced or cancelled by the next paint.
3. The share: a `tween` of 250 ms, or a step under `Env::reduce_motion`.
4. The first paint of a surface, and the first after a wipe, a theme change or 1 s unseen: if the side is not home, flush and paint once more in the same `frame`.
5. `wipe_sensitive` puts every surface back to home.

**Failing tests:** `a_bright_page_turns_the_glass_light`; `the_first_frame_has_the_right_side` (one extra paint, no share between 0 and 1); `at_most_one_extra_paint`; `a_still_page_turns_by_one_timer` (no frame while it waits); `a_cancelled_wish_leaves_no_timer`; `a_turn_that_reverses_starts_where_it_is`; `reduced_motion_turns_in_one_frame`; `a_theme_change_moves_home_at_once`; `a_lock_forgets_the_side`; `solid_glass_keeps_its_side`; `a_removed_surface_leaves_nothing`; `a_resting_screen_wants_no_frame`; `a_steady_scroll_allocates_nothing`; `a_turn_keeps_the_kept_backdrop` (the plan's key is equal in every frame of a turn over a still page); `an_estimate_is_in_no_report`.

**Breaks:** a second extra paint; the timer left at a cancel; the side kept over a lock; the tween under Reduce Motion; the frame asked for while waiting.

---

### Task 7: The theme of a side, and the tab bar (L; Linux)

**Files:** `crates/framebind-widgets/src/look.rs` (the memo of the away theme, made at its first read), `theme_override.rs` (each override keeps both), new `glass_side.rs` (`GlassSideChoice`, the mixed theme given to what is on the bar), `tab_bar.rs`, `legible.rs`, `tests/legible.rs`; `framebind-look-glass/tests/tab_contrast.rs`.

**Steps:**

1. The away theme: the look, `with_adjust` and every override in home's order, with `dark` turned.
2. What is on the bar reads a theme that is home, away, or home with its colours mixed. The children keep their bindings.
3. The tab bar gives its two sides to core and draws `mix` of them.
4. `legible` holds the resort side only; for Clear and a held side it holds all, as today.
5. `TabBar::glass_side`.

**Failing tests:** `labels_and_glass_share_one_side_always`; `the_pill_and_accent_follow_the_side`; `an_apps_adjusted_colour_follows_the_side`; `nested_overrides_run_in_order_on_both_sides`; `a_fixed_ink_finds_the_side_it_reads_on`; `a_held_side_never_turns`; `clear_is_dimmed_and_never_turns`; `increase_contrast_and_power_saving_stay_home`; `soft_makes_no_second_theme`; `a_turn_changes_nothing_for_accessibility`; `no_side_is_dimmed_but_the_resort`; and `tab_contrast.rs` extended: every page of its list, both themes, every level, after the wait, on the reference's pixels, 3:1 for each label and icon.

**Breaks:** the pill left at home's colours; one override skipped; the label from the target and not from the share; `legible` over both sides.

**Size to record:** a `Theme`'s bytes, and the app-size check's change.

---

### Task 8: Floating buttons, groups, and the glass the renderer ended (M; Linux)

**Files:** `button.rs`, `icon_button.rs`; `glass_side.rs` (`glass_group`); `framebind-render/src/backend/mod.rs` and `glass/session/mod.rs` (whether the session ended), `framebind-host/src/render_thread/` and `host/` (told to the app once, as failed pictures are), `framebind-core/src/app/`.

The buttons wait for question 2. The other two parts do not.

**Failing tests:** `a_floating_button_over_a_photo_turns`; `a_group_has_one_side`; `two_bars_outside_a_group_decide_alone`; `ended_glass_goes_home_and_stays`; `a_disabled_button_turns_with_its_group`; `a_pressed_button_keeps_its_step_on_both_sides`.

**Breaks:** the group's worst window taken from its first surface only; the end told in every frame.

This touches a public trait of `framebind-render` (`Backend`): a method with a default answer of "not ended", so nothing breaks.

---

### Task 9: Measures and a look by eye (M; **the phone; a Mac**)

**On the phone** (ask first; restore every setting): release build, the Glass look, the Images page and a List page in both themes.

| Measure | Limit |
| --- | --- |
| UI-thread time of the estimate in 20 flings over the Images page, 99th percentile | 30 µs |
| `ui_ns` of the List flings, with and without a turning bar | no more than 50 µs apart |
| Glass GPU time in flings | not above 0.91 ms in the mean by more than the noise between runs |
| GPU time during a turn over a still page | recorded |
| Frames at rest after a turn | 0 |
| Turns in a 10 s fling through mixed photos | recorded; looked at for flicker |

If the estimate passes 30 µs: walk only the instances of the layers that meet the surface, before any other idea.

**On a Mac:** the gallery beside the probe of task 1 over the same pages: the threshold, the area, the time. Pictures for the maintainer.

**The native comparison (rule 17):** the SwiftUI twin's tab bar shows the turn. The Compose twin's Glass page has none; its README says so.

---

### Task 10: Apple's numbers and the documents (S; Linux)

- The constants of tasks 5 and 6 at task 1's numbers, with the thresholds' gap kept above twice the error allowed. A number that Apple's bar has and that breaks a test here goes to the maintainer; the test is not changed.
- A new decision that replaces D-VIEW-16; a line in the look design's G12 and in section 17's "As built" table; `architecture.md` §14 (`MAX_GLASS_TURNS`, the times, the lights' bytes) and §15; `security.md` (the design's section 4); `component-contract.md`; the references; `CHANGELOG.md`; `glass_secrets.rs`'s module doc.
- "Verify a change" in full, once, on Linux. Its Mac and Windows steps are named as not run, or run with the next rented Mac.

## Risks

| Risk | Answer |
| --- | --- |
| Apple's bar no longer turns by content | Task 1 comes first; question 1 |
| The estimate is off over text or photos | The gaps are over twice the error; tests hold it to the reference |
| Two themes in memory and a mixed one in each animated frame | Made only where glass turns; recorded in task 7 |
| Other sessions edit `paint.rs` and `app/mod.rs` | New code in new files, one call in each |

## Questions for the maintainer

All three of the design's section 10 are answered (2026-12-26).

1. **Which Apple to follow: the newest** (the maintainer). Its bar does not turn by content on macOS 27.3 (execution notes, task 1). So our bar turns only when its labels would not read, and does not turn dark in the light theme for its look.
2. **Floating buttons turn too**, by the same rule (the general rule, "whichever is closer to Apple's": Apple treats small glass alike).
3. **Clear does not turn** (the general rule). Measured: Apple's Clear does not turn either.

What macOS shows need not hold for iOS. The iPhone half of task 1 waits for the next rented Mac; if the bar of iOS 27 turns, answer 1 is looked at again.

## Execution notes

### Task 1, the Mac half (2026-12-26): Apple's glass does not turn on macOS 27.3

macOS 27.3 (26C60), SDK 27.0, about 13 minutes of window time. A SwiftUI probe with the system `TabView` bar (on the Mac it sits in the toolbar), toolbar buttons, `glassEffect` capsules of 62 and 44 dp in Regular and Clear, and a `.glass` button. 33,326 pictures of its window were read; in none had a label turned. Source, captures and `turns.json`: `.superpowers/sdd/2026-12-08-apple-look/apple-glass/turns/` (not in git). Levels are sRGB, 0 to 255, at the slider's 0.5.

| Asked | Found | How |
| --- | --- | --- |
| Does the side change? | No, on no surface, in neither mode | measured |
| Dark mode, white page | Regular glass 185, label white (255): about 1.97:1. The tab bar straight over the page the same | measured |
| Dark mode, black page | glass 32, label white | measured |
| Light mode, white page | glass 253, label black (0) | measured |
| Light mode, black page | glass 133, label black | measured |
| Thresholds, grey in steps of 1/32 up and down | None. The level follows one smooth curve, the same in both directions (difference 0) | measured |
| Area (halves, stacked halves, a white or black eighth) | None decides. Each part of the glass follows what is under it | measured |
| Swaps every 100, 250, 500 and 1,000 ms | No turn, so no least time | measured |
| Length of a change | None: glass and page change in the same picture | measured |
| Blue, red, green, orange, yellow | No turn, so luma or contrast cannot be told | measured |
| Tab change without a scroll; a scroll over white and black bands | No turn | measured |
| Slider at 0 and at 1 | No turn. Dark over white at 1: glass 108 | measured |
| Clear | No turn. White label on 255 over white, black label on 32 over black: Apple lets both become unreadable | measured |
| What SwiftUI and AppKit tell the content | `colorScheme` changed only with the window's mode; no view had another appearance | measured |
| Marked as linked with SDK 26.0 | The same | measured, by a changed load command, not a build with the old SDK |
| The system's help for its toolbar | A band between page and toolbar: 130 over a white page in dark, 135 over a black one in light. With it the glass is 138 and 194 | measured; that it stands in for the turn is a guess |

- **State of the window:** really active for the main run and the two white and black runs. In the slider and SDK runs it was not active and only drawn as active (as `active.swift` does). It was visible in every state check.
- **The band:** hiding the scroll edge effect and the toolbar's background did not remove it. A transparent title bar did, and only the white, grey, black and stacked pages were shown so. The tab bar's other scenes had the band; the capsules had none.
- **Dark** was the Mac's own mode, with nothing set by the probe; light was set on the window. Dark set on the window gave the same levels.
- **Not measured:** Reduce Transparency, Increase Contrast and Reduce Motion (they need a system setting), and iOS.
- **For task 5:** `DARK_PAGE` and `LIGHT_PAGE` lose their reason. The way back from dark to a light home needs a gap of its own; the mirror of the dark home's, 4.5:1, is proposed and not decided. No time or length of Apple's exists to replace `SETTLE_MS`, `LEAST_BETWEEN_TURNS_MS` and the 250 ms, so they stay our own.

Nothing else is built.
