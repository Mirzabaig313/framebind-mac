# Framebind's overlay layer, lane E2 (implementation plan)

**Status:** written on 2026-12-19, reviewed and fixed the same day, with the maintainer's answers to the spec's questions 1, 2, 3 and 11; Tab changed on 2026-12-20 (a menu or a select list closes on Tab, OV7). A plan, nothing built. It plans [`../specs/2026-12-19-overlay-layer-design.md`](../specs/2026-12-19-overlay-layer-design.md) (called "the spec" below): lane E2 of [`../specs/2026-12-11-app-builder-essentials.md`](../specs/2026-12-11-app-builder-essentials.md) (rows U9, U10, U11, F8, F10), moved to claude4 on 2026-12-19, with the desktop's needs of [`2026-12-19-desktop-widgets.md`](2026-12-19-desktop-widgets.md) §4 (called "the desktop plan").

**Goal:** one window-level layer in `framebind-core` and the controls on it (menu, select, popover, bottom sheet, date and time pickers), with `dialog` and the snackbars moved onto it; each widget in both looks and both densities, meeting [`../component-contract.md`](../component-contract.md), with tests that need no device and a native comparison (rule 17).

**Which answers gate which tasks:** the spec's questions 1, 2, 3 and 11 (section 7 there), on which the core model rests, were answered on 2026-12-19, all as recommended: a press or scroll outside only closes the menu; the keyboard (the arrows) and screen readers stay inside a menu, a list or a popover; Tab, changed by the maintainer on 2026-12-20 ("Close menus, stay in popovers", D-VIEW-15), closes a menu or a select list and moves the focus on from the element that opened it, and goes round inside a popover (OV7's step); an entry closes when its anchor goes or scrolls out of view; `overlay` is a third way to create elements after the build (rule 33). No task waits on them now. Question 4 gates WX2, 5 WM1, 6 WB1, 7 H1 and the Apple request of section 4, 9 WD1 and WT1; 8 and 10 gate nothing of this plan (8: submenus keep the time rule only).

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 1 to 21, guidelines 22 to 78, rules 79 to 96, "Verify a change"); the spec; the desktop plan (§1 global constraints, §6 checks, §7 review); [`../architecture.md`](../architecture.md) §4, §7, §9, §10, §14; [`../guides/testing.md`](../guides/testing.md); [`../host-contract.md`](../host-contract.md) (the Escape order, lines 245 to 265).

## 1. Global constraints

The desktop plan's §1 holds here word for word: builds through `.superpowers/sdd/one-at-a-time.sh`, one build at a time between this plan's agents; every check in a copy of `HEAD` (section 5); shared add-only lines (`mod` and `pub use` lines, `docs/public-api/*.txt`, `CHANGELOG.md`, the references, `architecture.md` §14, `status.md`) made only in the copy and listed in the report, then added to the shared tree by the controller (claude4) after review; new behaviour in new files; no new dependency, tool or asset without the maintainer's word (rule 3; no task below needs one); no platform name in core or widgets (rule 23); no agent commits.

Three more for this plan:
1. **A test module of a new folder lives in that folder** (`overlay/tests/mod.rs`, declared from `overlay/mod.rs`), so no task edits `framebind-core/src/tests/mod.rs` or `framebind-widgets/src/tests/mod.rs`, which other sessions edit.
2. **Widget tokens stay in the widget's folder** where they can: a widget reads the look's existing `Controls` values and keeps its own constants, since `controls.rs`, `control_styles.rs` and `soft.rs` hold other sessions' edits today (section 2). A token the look must own waits, as the table says.
3. **Code with no caller at first.** A task whose crate-private code has no caller until a later task (OV1, OV2, WD0) puts `#[cfg_attr(not(test), expect(dead_code, reason = "..."))]` on that code (the `cfg_attr` gate of guideline 57: in the crate's test build its own unit tests call the code, so a plain `expect` there is unfulfilled and `clippy --all-targets -D warnings` fails), with a reason that says what calls it ("the overlay entry places its content with it"), never a task id (guideline 62). The task that first calls it (OV5 for OV1 and OV2, WD1 for WD0) removes the attribute; the `expect` fails the non-test build if it stays once the code is used.

## 2. Ownership

Read on 2026-12-19 at 18:02 with `git status --short framebind/` (read-only). The tree changes during the day: the controller reads it again before each task starts. The release ledger names some owners (claude3: the images work and E6's host values, lifecycle and locale; claude1: every file of `framebind-apple` and `apple/`; a glass session: `style/`, `paint.rs`); who edits each other file is not recorded, and every modified file counts as another session's. This session's own uncommitted work counts too.

### 2.1 Files this plan changes that hold uncommitted edits today

| File | Held by | Tasks that change it |
| --- | --- | --- |
| `crates/framebind-core/src/element/mod.rs` | another session | OV3 (the `overlay_root` field, `remove`, `is_attached`, the subtree pass-through flag), OV6 (`back_target`'s modal check, line 929 in the tree) |
| `crates/framebind-core/src/app/env_and_root.rs` | another session (read with `git status --short` at HEAD `6585dfac`) | OV3 (`build_env_and_root` makes the overlay root before the root's view) |
| `crates/framebind-core/src/app/mod.rs` | another session (images, host values) | OV3 (setting `Tree::overlay_root` beside `Tree::root`, line 427; the focus check at line 2980), OV4 (one call after paint, one `mod` line), OV7 (two steps in `route_key`: Escape in a field inside an entry, and Tab in a menu or list entry) |
| `crates/framebind-core/src/paint.rs` | the glass session, the images work | OV3 (the second walk, the focus ring's place, the subtree pass-through flag carried down the walk) |
| `crates/framebind-core/src/view/mod.rs` | another session | OV4, OV5 (one `mod` line each) |
| `crates/framebind-core/src/lib.rs` | another session | OV1, OV2 (`mod overlay;`, add-only), OV4, OV5, OV8 (`pub use` lines, add-only) |
| `crates/framebind-core/tests/public_api.rs` | another session | OV4, OV5 (the `mod paths` lines) |
| `crates/framebind-widgets/src/lib.rs` | another session | WM1, WS1, WP1, WB1, WD0, WD1, WT1 (`mod` and `pub use` lines, add-only) |
| `crates/framebind-gallery/src/lib.rs` | this session's merged DW0 and DW8 lines, uncommitted (`git status --short` at HEAD `6585dfac`) | WM1 (`mod overlays;`, rule 84, add-only by the controller; section 2.3) |
| `crates/framebind-widgets/src/dialog/mod.rs`, `dialog/island_view.rs` | another session | WX1 |
| `crates/framebind-widgets/src/snackbar.rs` | another session | WX2 |
| `crates/framebind-widgets/src/controls.rs`, `control_styles.rs`, `soft.rs` | another session | WM1, WS1, WB1 only if a look token is needed (section 1, item 2) |
| `crates/framebind-host/src/driver/mod.rs`, `driver/window_size/`, `crates/framebind-linux/src/wayland/window/` | the Linux host work (uncommitted) | H1 |
| `benchmarks/android-compose/.../MainActivity.kt`, `StartScreen.kt`, `StartScreenTest.kt`, the twin's `README.md` | another session | T1 (the start lines and the README line, add-only) |
| `benchmarks/README.md` | another session (claude2's `aapt2` line, its handoff of 2026-12-18) | T2 (add-only) |
| `docs/public-api/framebind-core.txt`, `framebind-widgets.txt`, `CHANGELOG.md`, `docs/architecture.md`, `docs/host-contract.md`, `docs/component-contract.md`, `docs/reference/framebind-core.md`, `framebind-widgets.md`, `docs/status.md`, `AGENTS.md` | other sessions | every task with a public name or a documented fact (add-only lines by the controller); D1 |

### 2.2 APIs in the working tree but not in HEAD

A task's copy of HEAD lacks these, so a task that needs one waits for its commit:

| API | Files (untracked or modified) | Tasks |
| --- | --- | --- |
| `HostCore::active` | `framebind-host/src/host/mod.rs` | H1 |
| `Env::lifecycle`, `App::set_active` | `lifecycle.rs`, `app/lifecycle.rs`, `view/mod.rs` | OV6 (the activation test), H1 |
| `Env::locale` | `locale.rs` | WD1, WT1 |
| `BuildCx::on_menu_key` | `view/keys.rs`, `app/menu_keys.rs` | none of this plan (the desktop plan's DW15) |

### 2.3 This session's own tasks on the same files

| File | This plan | The desktop plan |
| --- | --- | --- |
| `framebind-core/src/semantics/mod.rs` | OV8 | DW8 (`Semantics::expanded`), DW12a (`Semantics::description`) |
| `framebind-core/src/accessibility/mod.rs` | OV3 (the focus order walk, line 938), OV8 (the role table and has-popup) | DW8, DW12a (their mappings) |
| `framebind-gallery/src/lib.rs` | WM1 (`mod overlays;`: the cards' new folder needs its `mod` line, rule 84; add-only, by the controller) | DW0 (merged, uncommitted) |
| `framebind-gallery/src/widgets.rs` | WM1 (one line) | none |
| `framebind-widgets/src/chip.rs` | WM1 (`Chip::context_menu`, DW11a's option, which WM1 takes now that it replaces DW11a; no session edits the file, `git status --short` at HEAD `6585dfac`) | none |

### 2.4 Files no session edits today

No other session edits these; the files of section 2.3 are shared with this session's own desktop plan, one task at a time. `framebind-layout/src/flex.rs` (OV3's `depth_warned`); `framebind-core/src/accessibility/modal.rs`, `app/layout_rounds.rs`, `app/hit_path.rs`, `app/hover/`, `focus_handle/`, `gesture/`; `framebind-widgets/src/overlay_warnings.rs`, `scaffold.rs`, and the tests that pin today's dialog and snackbar traps, which WX1 and WX2 turn into tests of the layer's order (`src/tests/dialog.rs`, `dialog_slide.rs`, `dialog_island.rs`, `dialog_motion.rs`, `builtins/scaffold.rs`, `builtins/two_apps.rs`, `builtins/overlay_traps.rs`; found by a search for the three warnings' names, checked (tree)); `framebind-test/src/lib.rs`; `vendor/accesskit_android/`; `scripts/compare.sh`, `scripts/compare-test.sh`. New folders: `framebind-core/src/overlay/`, `framebind-widgets/src/{menu,select,popover,sheet,date_picker,time_picker}/`, `framebind-gallery/src/overlays/`.

### 2.5 Which tasks start at once

| Task | Why it can start |
| --- | --- |
| **OV1** placement | new files only; its one `mod overlay;` line in core's `lib.rs` is add-only and merged by the controller |
| **OV2** stacking rules | new files only; the same add-only line |
| **WD0** calendar arithmetic | new files only; one add-only `mod` line in widgets' `lib.rs` |
| **T1** the Compose twin page | new Kotlin files; its start lines in `StartScreen.kt` and `MainActivity.kt` are add-only and wait for the controller |

**Starts after this session's DW8 merges:** OV8 (same files).
**Waits for other sessions' files:** OV3 (`element/mod.rs`, `app/env_and_root.rs`, `app/mod.rs`, `paint.rs`; `flex.rs` is free), OV4 (`app/mod.rs`, `view/mod.rs`), OV5 (`view/mod.rs`, `lib.rs`, `tests/public_api.rs`; and through OV3 and OV4), OV6 (`element/mod.rs`; and through OV5), OV7 (`app/mod.rs`), WX1 (`dialog/mod.rs`), WX2 (`snackbar.rs`), H1 (`driver/mod.rs`, `wayland/window/`; `Env::lifecycle`), T2 (`benchmarks/README.md`; the phone), WD1 and WT1 (`Env::locale`; question 9). Every widget task waits on OV5 and OV6, so in practice on OV3's three core files. The controller asks the owners of `element/mod.rs`, `app/env_and_root.rs`, `app/mod.rs` and `paint.rs` when they commit, since the whole lane queues behind them.

## 3. The tasks

Sizes as the desktop plan defines them: S a day or less of agent work, M a task with tests and docs, L several files across crates. **Tier:** "Opus medium" for a task whose code follows from its block; "Opus high" for one that needs design judgment. Each task meets section 5's checks and section 6's review, and names every departure in its report.

### OV1. Placement, as pure functions

- **What:** `room` and `place` of the spec's section 2.4: the window area (window less safe area, keyboard inset and `OVERLAY_MARGIN_DP`), the preferred side, the flip, the cross-axis alignment, the clamp with the start and top edges winning, point anchors as zero-size boxes, `OverlaySide::Over` with its offset. Crate-private types for now (`Anchor` geometry, `OverlaySide`, `OverlayPlacement`, named apart from `paint.rs`'s private `Placement`); OV5 makes them public. Each item carries the `expect(dead_code)` of section 1, item 3. Settles the cross-axis name against core's existing names.
- **Creates:** `crates/framebind-core/src/overlay/mod.rs`, `overlay/place.rs`, `overlay/tests/mod.rs`, `overlay/tests/place.rs`.
- **Changes:** `crates/framebind-core/src/lib.rs` (`mod overlay;`, in the copy only).
- **Tests first:** `below_fits_and_stays_below`, `no_room_below_flips_above`, `no_room_either_side_takes_the_larger`, `room_is_the_larger_side_with_flip`, `room_without_flip_is_the_preferred_side`, `the_clamp_keeps_the_entry_inside`, `the_start_edge_wins_when_both_cannot`, `a_point_flips_up_and_to_the_start`, `over_puts_the_offset_row_on_the_anchor`, `the_keyboard_inset_shrinks_the_area`, `place_settles_in_one_pass` (a grid of anchors and sizes: placing at the size `room` gives never moves the side), `non_finite_input_places_at_the_area_origin`.
- **Checked:** section 5, steps 1 to 7.
- **Depends on:** nothing. **Waits:** no (its `lib.rs` line merges by the controller). **Size:** S. **Tier:** Opus medium.

### OV2. Stacking rules, as a pure state machine

- **What:** the spec's section 2.5 over a fixed list of `MAX_OVERLAY_ENTRIES` slots made once: open with kind, parent and return target; close (children first, top down, each close yielding its return target in order); one `Popup` chain at a time; `Hint` above the rest and one at a time; a `Modal` above an open `Popup`; the 17th open refused; a child built inside its parent's content element (the spec's section 2.2: a chain is one modal element); `Attached` entries closing with their owner's focus; `Toast` entries below the rest. No tree, no signals: entry ids in, decisions out.
- **Creates:** `crates/framebind-core/src/overlay/stack.rs`, `overlay/tests/stack.rs` (and `overlay/mod.rs`, `overlay/tests/mod.rs` with its own lines if OV1 has not merged: the controller merges the two `mod` lines).
- **Tests first:** `a_new_popup_closes_the_other_chain`, `a_submenu_stays_above_its_parent`, `closing_a_parent_closes_children_first`, `return_targets_come_in_close_order`, `opening_a_popup_closes_the_hint`, `one_hint_at_a_time`, `hints_stay_above_every_other_entry`, `a_modal_stacks_above_an_open_popup`, `a_popup_inside_a_modal_keeps_the_modal`, `the_seventeenth_open_is_refused`, `a_child_lives_inside_its_parents_content`, `toasts_stay_below_modal_and_popup_entries`, `one_attached_entry_per_owner`, `the_stack_keeps_its_fixed_capacity` (its slots keep the capacity they were made with over 1,000 open and close steps: core forbids `unsafe` and has no counting allocator, so the exact heap counts run in `framebind-test` from OV5 on, the spec's section 5). Its items carry the `expect(dead_code)` of section 1, item 3.
- **Checked:** section 5, steps 1 to 7.
- **Depends on:** nothing. **Waits:** no. **Size:** M. **Tier:** Opus high.

### OV3. The overlay root

- **What:** the spec's section 2.1. `Tree::overlay_root` and `Tree::is_attached`; the overlay root made in `build_env_and_root` (`app/env_and_root.rs`, which builds the root's view) in the env scope before the root's view is built, and set beside `Tree::root` in `App::build_with_values`; laid out on its own at the viewport, passing input through; every reader of `Tree::root` handled as the spec's table says (layout, the focus check, `remove`, `modal_in_tree`, `shown_in_tree`, the paint walk, the focus order). The focus ring's place in the paint walk: a page element's ring after the page's walk (as now, `resume_put_off`'s `next == 0`), an entry element's after the overlay walk, so a page ring never paints over an entry. `depth_warned` in `framebind-layout` cleared only when neither root's layout reached the depth cap, so the second compute does not repeat the `LayoutTooDeep` warning every frame. The crate-private flag that makes a whole subtree pass input through (the spec's section 2.1, "Input off for a whole subtree"), carried down the paint walk as opacity is. The page's layout, its clear colour and every existing test unchanged. No public API.
- **Creates:** `crates/framebind-core/src/overlay/root.rs` (making the root, `is_attached`), `overlay/tests/root.rs`.
- **Changes:** `element/mod.rs`, `app/env_and_root.rs`, `app/mod.rs` (lines 427 and 2980 in the tree), `app/layout_rounds.rs`, `paint.rs`, `accessibility/modal.rs`, `accessibility/mod.rs` (line 938), `framebind-layout/src/flex.rs` (`depth_warned`) and its tests.
- **Tests first:** `the_page_layout_is_unchanged_by_the_layer`, `an_entry_paints_above_page_on_top_elements`, `an_entry_is_hit_before_the_page`, `an_entry_is_read_after_the_page`, `tab_reaches_an_element_in_the_layer`, `a_focus_in_the_layer_is_kept`, `a_modal_in_the_layer_holds_the_page`, `a_page_modal_does_not_hold_the_layer`, `the_clear_colour_stays_the_roots`, `an_empty_layer_draws_nothing`, `a_page_ring_stays_under_an_entry`, `an_entry_ring_paints_above_the_page`, `a_deep_page_warns_once_beside_the_layer`, `a_pass_through_subtree_is_never_hit`. The heap and damage tests the first draft put here (`a_steady_frame_with_entries_allocates_nothing`, `opening_an_entry_damages_only_its_box`) move to OV5: core's own tests count no heap operations, and `framebind-test` reaches only the public API, which OV3 does not add.
- **Checked:** section 5, all steps, and the Metal scene set (`AGENTS.md` step 3b), since the paint walk changes.
- **Depends on:** nothing. **Waits:** yes, for `element/mod.rs`, `app/env_and_root.rs`, `app/mod.rs`, `paint.rs`; `accessibility/mod.rs` one task at a time with DW8 and OV8 (section 2.3). **Size:** L. **Tier:** Opus high.

### OV4. Where an element was drawn

- **What:** `BuildCx::painted_rect(e) -> Signal<Option<..>>` (the spec's section 2.4): the box the last paint drew `e` in, window dp as drawn, `None` when not painted: the painted origin and the element's laid-out size times its zoom (the paint keeps no size per element), "painted" meaning a `Hit` in the last paint; seeded at a watch's start from the last paint; written after each paint, on a change only, for watched elements only; the watch list made once with room for `MAX_OVERLAY_ENTRIES`, kept in a runtime extension (no new `App` field); a watch goes with the scope that asked. The rect type's name and shape are settled here (rule 83).
- **Creates:** `crates/framebind-core/src/view/painted.rs` (`impl BuildCx`), `crates/framebind-core/src/app/painted.rs` (the step after paint), `overlay/tests/painted.rs`.
- **Changes:** `view/mod.rs` and `app/mod.rs` (one `mod` line each, one call in `App::frame` after the paint), `lib.rs` (the rect type's `pub use`), `tests/public_api.rs`.
- **Tests first:** `a_painted_rect_follows_a_scroll`, `a_watch_starts_from_the_last_paint`, `a_clipped_element_reads_its_whole_box`, `a_scaled_element_reads_its_drawn_box`, `an_unpainted_element_reads_none`, `an_unchanged_rect_writes_nothing`, `a_watch_goes_with_its_scope`, `the_watch_list_keeps_its_capacity`, `no_frame_from_an_unchanged_rect`. The exact heap count of the step after paint, `publishing_rects_allocates_nothing`, is OV5's, in `framebind-test` (core counts no heap operations).
- **Public API:** `BuildCx::painted_rect` and its rect type (added lines; a `CHANGELOG.md` "Added, not breaking" entry); a row in `architecture.md` §14 for the watch list's bound.
- **Checked:** section 5, all steps.
- **Depends on:** nothing. **Waits:** yes, for `app/mod.rs`, `view/mod.rs`, `lib.rs`, `tests/public_api.rs`. **Size:** M. **Tier:** Opus high.

### OV5. The entry: open, build, place, stack, focus, close

- **What:** the spec's sections 2.3, 2.4 (the transform from `place`), 2.5 and 2.7, and the API of section 2.11: `BuildCx::overlay(open, config, content)`, `OverlayConfig`, `OverlayKind`, `Anchor`, `WindowAlign`, `OverlaySide`, `OverlayPlacement` (with `const fn new`), `OverlayEntry` (with `set_anchor`), `OverlayCx` (with `opened_by_key`: this task settles how core shows its key mode), `MAX_OVERLAY_ENTRIES`, `OVERLAY_MARGIN_DP`. The five kinds of the spec's section 2.2. The entry built by a binding in the caller's scope that re-runs on `open`, as `bind_children` builds (question 11, answered: the third way of rule 33): a host made at each open in a child scope of that binding, content built in it, the host attached to the overlay root, a submenu's host inside its parent's content element; the modal flag on the chain's first content node, never on a host (the spec's section 2.2); the return target, the anchor's element when it can take the focus and is not behind the shown modal element, else the focused element (the spec's section 2.7); the subtree pass-through flag of OV3 set on a host while it closes; the first-frame rule of the spec's section 2.4 (seeded from the last paint, drawn at opacity 0 and passed through until the anchor's rect is known, closed for a missing anchor only after that); the `expect(dead_code)` of OV1 and OV2 removed; the content placed by a transform from OV1 against OV4's rect, the stack kept by OV2, the focus moved in and given back in close order, `exit_ms` kept and cut to 0 under `Env::reduce_motion`, a refused open sets `open` false and warns `OverlayFull`. No user code runs under a tree borrow (rule 34).
- **Creates:** `crates/framebind-core/src/overlay/entry.rs`, `overlay/config.rs`, `overlay/focus.rs`, `crates/framebind-core/src/view/overlay.rs`; tests `overlay/tests/entry.rs`, `overlay/tests/focus.rs`; `crates/framebind-test/tests/overlay_heap.rs` (the exact heap counts, with `framebind-test`'s `heap` allocator, through the public API).
- **Changes:** `view/mod.rs` (one `mod` line), `lib.rs` (`pub use`), `tests/public_api.rs`.
- **Tests first:** `a_point_anchor_opens_at_the_point`, `an_edge_anchor_opens_below_the_element`, `an_entry_flips_at_the_window_edge`, `an_entry_is_clamped_inside_the_window`, `focus_returns_in_close_order`, `a_closed_entry_holds_no_elements` (the desktop plan's names), and `an_entry_paints_placed_on_its_first_frame`, `a_long_entry_is_cut_to_the_room`, `the_exit_keeps_the_entry_drawn`, `reduce_motion_removes_the_entry_at_once`, `a_closing_entry_is_hidden_from_services`, `a_closing_entry_takes_no_press`, `an_entry_goes_with_its_screen`, `a_refused_open_sets_open_false`, `a_menu_over_a_page_modal_takes_keys` (core cannot use `dialog`: the test marks a page element modal), `opening_by_key_reports_it`, `parent_rows_stay_reachable_under_a_submenu`, `a_submenu_node_lies_inside_its_menu`, `the_modal_flag_sits_on_the_content_node`, `a_host_adds_no_named_node`, `the_focus_returns_to_a_focusable_anchor`, `tab_goes_round_inside_a_popover_entry` (a `Popup` with `close_on_tab` false; break: drop the modal rule's limit on the focus order, and Tab leaves the entry), `a_moved_anchor_places_the_next_open`, `a_build_time_entry_waits_for_its_anchor`, `an_unpainted_anchor_never_closes_a_new_entry`, `no_frame_while_an_entry_rests`. In `overlay_heap.rs`: `a_steady_frame_with_entries_allocates_nothing`, `publishing_rects_allocates_nothing` (OV4's step after paint), `scrolling_under_an_attached_entry_allocates_nothing` (an `Attached` entry anchored in a scrolling page: its rect changes every frame); and `opening_an_entry_damages_only_its_box` (through the renderer's damage tracker over two scenes; if no test outside `framebind-render` can reach the tracker, the report says so and the test is left out, not weakened).
- **Public API:** every name of the spec's section 2.11 but `painted_rect` (OV4); enums `#[non_exhaustive]`, `OverlayConfig` with `const fn new` (guideline 40); a `CHANGELOG.md` "Added, not breaking" entry; rows in `architecture.md` §14 for `MAX_OVERLAY_ENTRIES` (bound, refuse and warn) and §4 for the layer; `reference/framebind-core.md`.
- **Checked:** section 5, all steps.
- **Depends on:** OV1, OV2, OV3, OV4; the spec's questions 1, 2, 3 and 11 (answered 2026-12-19). **Waits:** yes, through OV3 and OV4, and for `view/mod.rs`, `lib.rs`, `tests/public_api.rs`. **Size:** L. **Tier:** Opus high.

### OV6. Light dismiss, Back and Escape

- **What:** the spec's sections 2.6 and 2.8 (step 1): the catcher of a `Popup` (press, pan, right click, wheel and trackpad, hover and cursor), the scrim's handlers of a `Modal`, the `Hint` whose host carries OV3's subtree pass-through flag, so its text is never hit, the `Attached` entry that closes when its owner loses the focus and lets a press outside through, the `Toast` with no catcher; an `on_back` at each open, and `back_target` (`element/mod.rs`, line 929 in the tree) passing over a handler behind the shown modal element, so a page handler registered while an entry is open does not take its Back; Escape claimed on the host (`on_key`) closing the top entry only; the anchor not drawn in the last paint closes its entry; `Env::foreground` false closes the light-dismiss chain; `Env::lifecycle` leaving `Active` does too (that part and its test land once `Env::lifecycle` is in HEAD, section 2.2).
- **Creates:** `crates/framebind-core/src/overlay/catcher.rs`, `overlay/dismiss.rs`; tests `overlay/tests/dismiss.rs`, `overlay/tests/keys.rs`; additions to `crates/framebind-test/tests/overlay_heap.rs` (OV5's file).
- **Changes:** `element/mod.rs` (`back_target`), its tests.
- **Tests first:** `a_press_outside_closes_and_is_swallowed`, `escape_closes_the_top_entry_only`, `a_tooltip_entry_is_never_hit`, `a_hint_text_is_never_hit`, `back_skips_a_handler_behind_the_entry`, `pointer_moves_over_an_entry_allocate_nothing`, `losing_window_activation_closes_entries` (the desktop plan's names), and `a_scroll_outside_closes_and_is_consumed`, `a_right_click_outside_opens_nothing`, `the_page_does_not_hover_under_a_popup`, `a_press_on_the_anchor_closes_without_reopening`, `back_closes_the_top_entry_first`, `the_anchor_scrolled_out_closes_its_entry`, `going_to_the_background_closes_popups`, `a_modal_scrim_closes_only_when_dismissible`, `a_submenu_shares_its_menus_catcher`, `an_attached_entry_closes_when_its_owner_blurs`, `a_press_outside_an_attached_entry_passes_through`, `toast_buttons_follow_the_page_in_tab_order`. `pointer_moves_over_an_entry_allocate_nothing` is in `overlay_heap.rs` (core counts no heap operations).
- **Checked:** section 5, all steps; on the Mac and Linux, with a small test card (OV6 has no widget; the gallery run waits for WM1).
- **Depends on:** OV5. **Waits:** yes, through OV5, and for `element/mod.rs`; the activation part for `Env::lifecycle`. **Size:** M. **Tier:** Opus high.

### OV7. Escape in a field inside an entry, and Tab in a menu or list

- **What:** two steps in `route_key`.
  - **Escape** (the spec's section 2.8, step 2): after the focused field's own keys leave Escape unhandled and before the claims, a step closes the top light-dismiss entry.
  - **Tab** (the spec's section 2.7; the maintainer, 2026-12-20, D-VIEW-15): just before `route_key`'s Tab step (HEAD `6585dfac`, `app/mod.rs:2331`), after the focused field's menu keys. A plain Tab or Shift+Tab, with the focus inside an open entry whose chain set `OverlayConfig::close_on_tab`, closes that chain. The focus goes to the chain's return target (the element that opened it), and the Tab step moves the focus on from there, forward or back. With no return target left, the Tab step moves from the start of the focus order. A chain without `close_on_tab` (a popover) passes the key on, so Tab goes round inside it by the modal rule.
  - The host contract's "Escape's order" line and `architecture.md` §9 gain both steps.
- **Creates:** `crates/framebind-core/src/overlay/escape.rs`, `overlay/tab.rs`, `overlay/tests/escape.rs`, `overlay/tests/tab.rs`.
- **Changes:** `app/mod.rs` (two calls in `route_key`); `docs/host-contract.md`, `docs/architecture.md` (add-only lines by the controller).
- **Tests first:** `escape_in_a_popover_field_closes_it`, `escape_in_a_field_with_composition_stays`, `escape_in_a_page_field_closes_nothing`, `a_field_menu_takes_escape_first`; and, with a test entry in core:
  - `tab_in_a_close_on_tab_entry_moves_on` (break: remove the Tab step, and the focus moves inside the entry and the entry stays open);
  - `shift_tab_in_a_close_on_tab_entry_moves_back` (break: call the Tab step forward always, and the focus lands after the opener instead of before it);
  - `tab_goes_round_without_close_on_tab` (break: run the step for every chain, and a popover closes on Tab);
  - `tab_with_a_gone_opener_starts_the_order` (break: return early when the return target is gone, and the focus stays on nothing).
- **Checked:** section 5, all steps; Linux in the container (`scripts/desktop/run-container.sh scripts/build-desktop.sh linux --check`, the maintainer starts Podman). The Apple half is a request (section 4).
- **Depends on:** OV6. **Waits:** yes, for `app/mod.rs`. **Size:** M. **Tier:** Opus medium.

### OV8. Roles and the has-popup state

- **What:** the spec's section 2.10: `Role::ComboBox`, `Role::MenuItemCheckbox`, `Role::MenuItemRadio`, `Semantics::has_popup: Option<HasPopup>` with `#[non_exhaustive] enum HasPopup { Menu, ListBox, Dialog }`, mapped to AccessKit's roles and has-popup property (first checked against the AccessKit version in `Cargo.lock`; a missing one is reported, not built around); the vendored Android adapter's class for each new role, as C1b did for `Tab` and `ListBoxOption` (a `PATCHES.md` row each). `Semantics` is exhaustive: a breaking `CHANGELOG.md` entry with its move, joined to DW8's `expanded` entry when both land together.
- **Changes:** `crates/framebind-core/src/semantics/mod.rs`, `accessibility/mod.rs`, their tests (`accessibility/tests/`), `vendor/accesskit_android/` and its `PATCHES.md`.
- **Tests first:** `combo_box_maps_to_the_accessibility_tree`, `menu_item_checkbox_reads_its_state`, `menu_item_radio_reads_its_state`, `has_popup_reaches_the_node`, and the adapter's `a_combo_box_reaches_android_with_its_class` (the class settled in the task, against Android's own widgets).
- **Public API:** the three roles, `HasPopup`, `Semantics::has_popup`; every `Semantics { .. }` literal in the workspace already uses `..Default::default()` (rule 14), which the task checks by search.
- **Checked:** section 5, all steps, with the vendored adapter's own tests. The Apple mapping is a request (section 4).
- **Depends on:** DW8 of the desktop plan (same files). **Waits:** no other session; after DW8 merges. **Size:** M. **Tier:** Opus medium.

### WM1. The menu, the context menu and the menu button

- **What:** the spec's sections 2.9 and 3, and the desktop plan's DW11a, which this task replaces: `menu(content)`, `Menu::button(label, f)`, `Menu::row(label, settings, f)`, `separator`, `heading`, `submenu` (desktop spec §5.2; question 4 there taken as recommended); `MenuRow::icon`, `checked`, `enabled`, `danger` (and `shortcut` once the desktop plan's DW4 has landed, else DW4 adds it); `context_menu(cx, target, menu)` (right click at the click, a long press at the press at `Touch` (question 5), the context-menu key, an accessibility action), which adds only its handlers and its menu's builder to a row: every context menu of an app shares one `Popup` entry kept in `app_local`, moved with `OverlayEntry::set_anchor` at each open (the spec's section 5, "Many rows with a context menu"; this task settles the scope that entry lives in, with the spec's fallback); `Chip::context_menu`, DW11a's option on `chip`, which this task takes over; `menu_button(label, menu)`, a button that opens a menu below it, in a new file (so `button.rs` waits for the desktop plan's DW11b only). Keys, type-ahead (`TYPE_AHEAD_MS`, `MAX_TYPE_AHEAD_CHARS`), submenus with the time grace (`SUBMENU_OPEN_MS`, `SUBMENU_GRACE_MS`), press-drag-release, roles and states. The gallery's section "Menus and sheets" on the Widgets page, with its menu card.
- **Creates:** `crates/framebind-widgets/src/menu/mod.rs`, `menu/row.rs`, `menu/keys.rs`, `menu/type_ahead.rs`, `menu/submenu.rs`, `menu/context.rs`, `menu/button.rs`, `menu/tests/` (`mod.rs`, `keys.rs`, `submenu.rs`, `context.rs`, `accessibility.rs`); `crates/framebind-test/tests/menu_heap.rs`; `crates/framebind-gallery/src/overlays/mod.rs`, `overlays/menus.rs`, `overlays/tests.rs`.
- **Changes:** `framebind-widgets/src/lib.rs` (in the copy only); `framebind-widgets/src/chip.rs` (`Chip::context_menu`; no session edits it) and its tests; `framebind-gallery/src/lib.rs` (`mod overlays;`, rule 84, in the copy only: DW0's merged lines are in that file, so the controller adds the line); `framebind-gallery/src/widgets.rs` (one call).
- **Tests first:** the desktop plan's DW11a names: `a_right_click_opens_the_menu_there`, `the_context_key_opens_the_same_menu`, `an_accessibility_action_opens_the_menu`, `arrows_move_and_enter_runs_a_row`, `escape_closes_and_returns_the_focus`, `type_ahead_moves_to_the_matching_row`, `right_opens_a_submenu_left_closes_it`, `a_disabled_row_is_skipped_and_announced`, `a_checked_row_reads_its_state`, `a_closed_menu_holds_no_elements`, `hover_moves_over_rows_allocate_nothing`, `the_menu_flips_at_the_window_edge`; this lane's: `a_submenu_stays_while_crossing_to_it`, `a_long_press_opens_the_menu_at_touch`, `a_long_press_opens_nothing_at_compact`, `the_menu_button_opens_below_itself`, `the_menu_button_reads_expanded_while_open`, `a_row_closes_the_menu_before_its_action`, `the_type_ahead_buffer_clears_on_close`, `type_ahead_debug_prints_only_its_length`, `rows_meet_the_density_target`, `a_font_scale_change_needs_no_rebuild`, `tab_closes_the_menu_and_moves_on` (the focus lands on the control after the menu button; break: leave `close_on_tab` false on the menu, and the focus stays in the menu), `shift_tab_closes_the_menu_and_moves_back` (break: the same, for the control before it), `context_menus_add_no_signals_per_row` (1,000 rows with a context menu hold the signals and bindings of none, plus the shared entry's, through `AppCounts`), `many_context_menus_share_one_entry`, `a_chip_context_menu_opens_at_the_click`; the gallery's `menus_card_opens_its_menu`.
- **Public API:** the names above, `TYPE_AHEAD_MS` and the three other constants (rows in `architecture.md` §14 for the type-ahead bound); `reference/framebind-widgets.md`.
- **Checked:** section 5, all steps; the Mac gallery run and the Linux container run (the desktop plan's §3 opening) on the Desktop page's menu card (the desktop plan's DW0 page; this task adds that card in `desktop/menus.rs` when DW0 has merged, else the desktop plan's DW11b does); the Android build (step 9). Rule 17: the Compose page of T1 and the SwiftUI twin's `DesktopMenus.swift` (the desktop plan's DW11a twin, made here).
- **Depends on:** OV5, OV6, OV7 (the Tab step), OV8; DW8 (`expanded`). **Waits:** through them; `lib.rs` lines by the controller. **Size:** L. **Tier:** Opus high.

### WS1. The select

- **What:** row F8 with the desktop plan's DW14, which this task replaces: `select(selected, options)`, `placeholder`, `label`, `enabled` (desktop spec §5.2), `selected` the one source of truth, `options` read in a binding (a new list needs no rebuild; an index past the end reads as no choice), `MAX_SELECT_OPTIONS`; the field a `ComboBox` with `has_popup` and `expanded`; the list a `ListBox` on a `Popup`, opening below the field or over the selected option as the look says (a token in the widget's folder, section 1 item 2), keys and type-ahead shared with WM1's `menu/keys.rs` and `menu/type_ahead.rs`; at `Compact` the arrows change the choice while it is closed. Its gallery card.
- **Creates:** `crates/framebind-widgets/src/select/mod.rs`, `select/list.rs`, `select/tests/` (`mod.rs`, `keys.rs`, `accessibility.rs`); `crates/framebind-test/tests/select_heap.rs`; `crates/framebind-gallery/src/overlays/select.rs`.
- **Tests first:** the desktop plan's DW14 names: `the_list_opens_over_the_selected_option`, `type_ahead_selects_the_matching_option`, `a_new_options_list_needs_no_rebuild`, `an_index_past_the_end_reads_none`, `arrows_change_the_selection_when_closed`; and `the_list_opens_below_in_the_soft_look`, `choosing_closes_and_returns_the_focus`, `the_field_reads_its_choice_and_state`, `options_past_the_max_are_cut_and_warned`, `scrolling_the_list_allocates_nothing`, `tab_closes_the_select_list_and_moves_on` (break: leave `close_on_tab` false on the list, and the focus stays in it), `shift_tab_closes_the_select_list_and_moves_back` (the same break, backward).
- **Checked:** as WM1.
- **Depends on:** WM1, OV7, OV8. **Waits:** through them. **Size:** M. **Tier:** Opus high.

### WP1. The popover

- **What:** the desktop plan's DW13, which this task replaces: `popover(open, anchor, body)` with a body closure built at each open; a `Popup` anchored to an element; the focus to its first control and back to the anchor (the anchor is the return target when it can take the focus, the spec's section 2.7); Tab goes round inside it; light-dismissed; a `Role::Dialog` named by its label, its content node carrying the modal flag (question 2, answered: the keys and screen readers stay inside). Its gallery card.
- **Creates:** `crates/framebind-widgets/src/popover/mod.rs`, `popover/tests.rs`; `crates/framebind-gallery/src/overlays/popovers.rs`.
- **Tests first:** the desktop plan's DW13 names: `a_popover_opens_against_its_anchor`, `a_press_outside_closes_the_popover`, `escape_returns_the_focus_to_the_anchor`, `a_closed_popover_holds_no_elements`, `the_popover_flips_at_the_window_edge`; and `tab_goes_round_inside_the_popover` (break: set `close_on_tab` on the popover, and Tab closes it), `the_popover_reads_as_a_dialog`.
- **Checked:** as WM1; the twin's `DesktopPopovers.swift` (`.popover`).
- **Depends on:** OV5, OV6. **Waits:** through them. **Size:** M. **Tier:** Opus medium.

### WB1. The bottom sheet

- **What:** row U11: `sheet(open, body)` on a `Modal` entry: from the bottom edge with a drag handle in a narrow window, a floating panel in the middle in a window wider than `SHEET_FLOAT_MIN_WIDTH_DP` (600; question 6); the scrim; a drag down past half its height or a fling closes it, a drag up is held at its full height; Back and, when dismissible, a scrim tap close it; the safe area and the keyboard inset kept clear; an enter and exit motion that a stepped spring drives and that rests (no frame at rest), cut under `Env::reduce_motion`. Its gallery card.
- **Creates:** `crates/framebind-widgets/src/sheet/mod.rs`, `sheet/drag.rs`, `sheet/motion.rs`, `sheet/tests/` (`mod.rs`, `drag.rs`, `forms.rs`); `crates/framebind-test/tests/sheet_heap.rs`; `crates/framebind-gallery/src/overlays/sheets.rs`.
- **Tests first:** `a_sheet_rises_from_the_bottom_edge`, `a_wide_window_floats_the_sheet`, `a_drag_past_half_closes_the_sheet`, `a_fling_down_closes_the_sheet`, `a_short_drag_springs_back`, `back_closes_a_dismissible_sheet`, `the_sheet_clears_the_keyboard`, `the_sheet_reads_as_a_modal_dialog`, `a_sheet_drag_frame_allocates_nothing`, `the_sheet_rests_after_its_motion`.
- **Checked:** as WM1. Rule 17: T1's `ModalBottomSheet` card.
- **Depends on:** OV5, OV6; question 6. **Waits:** through them. **Size:** L. **Tier:** Opus high.

### WD0. Calendar arithmetic

- **What:** pure date arithmetic for the pickers, with no dependency (rule 3): a `CalendarDate` (year, month, day) checked on making; days in a month with leap years; the weekday of a date (days from the civil epoch); a month's grid of 6 rows of 7 days from a given first weekday; adding months with the day clamped; ordering and a range check (`min`, `max`). Its `Debug` prints the date (a date is no secret; the pickers' values are the app's).
- **Creates:** `crates/framebind-widgets/src/date_picker/mod.rs` (the module shell), `date_picker/calendar.rs`, `date_picker/tests/mod.rs`, `date_picker/tests/calendar.rs`.
- **Changes:** `framebind-widgets/src/lib.rs` (`mod date_picker;`, in the copy only; crate-private until WD1, with the `expect(dead_code)` of section 1, item 3).
- **Tests first:** `february_has_29_days_in_leap_years`, `century_years_are_leap_only_by_400`, `weekday_of_known_dates`, `the_grid_starts_on_the_given_weekday`, `adding_a_month_clamps_the_day`, `invalid_dates_are_refused`, `dates_order_and_range_check`, `the_epoch_round_trips_over_400_years`.
- **Checked:** section 5, steps 1 to 7.
- **Depends on:** nothing. **Waits:** no. **Size:** S. **Tier:** Opus medium.

### WD1. The date picker

- **What:** row F10, the date half: `date_picker(selected: Signal<Option<CalendarDate>>)` with `min`, `max`, `label`; at `Touch` a `Modal` entry with the month grid and OK and Cancel; at `Compact` a `Popup` anchored to a date field (the popover form of WP1); arrows move by a day, Page Up and Page Down by a month, Home and End to the week's ends; each day a button named by its full date; month and weekday names and the first day of the week as the maintainer answers question 9 (recommended: lane E9's locale formats and a host `Env` value). The desktop plan's DW19 builds its typed date field on this.
- **Creates:** `date_picker/view.rs`, `date_picker/keys.rs`, `date_picker/tests/` (`view.rs`, `keys.rs`, `accessibility.rs`); `crates/framebind-gallery/src/overlays/dates.rs`.
- **Tests first:** `touch_opens_the_picker_as_a_dialog`, `compact_opens_the_picker_against_its_field`, `arrows_move_the_day_page_keys_the_month`, `days_past_max_are_disabled`, `each_day_reads_its_full_date`, `cancel_leaves_the_choice_as_it_was`, `the_grid_follows_the_first_weekday`, `month_change_allocates_only_its_labels`.
- **Checked:** as WM1. Rule 17: T1's `DatePickerDialog` card.
- **Depends on:** OV5, OV6, WP1, WD0; question 9; lane E9's locale formats and the first-weekday `Env` value as answered. **Waits:** yes, for question 9 and `Env::locale` in HEAD. **Size:** L. **Tier:** Opus high.

### WT1. The time picker

- **What:** row F10, the time half, in its input form (spec section 3): `time_picker(selected: Signal<Option<(u8, u8)>>)` with hour and minute fields (`InputKind::Number`), steppers, the arrows and the wheel; a 12 or 24-hour form as question 9 answers; at `Touch` in a `Modal` entry, at `Compact` in a `Popup`. A clock dial is not part of this task.
- **Creates:** `crates/framebind-widgets/src/time_picker/mod.rs`, `time_picker/tests.rs`; `crates/framebind-gallery/src/overlays/times.rs`.
- **Tests first:** `typing_an_hour_and_minute_sets_the_time`, `an_hour_past_23_is_refused`, `arrows_step_the_focused_field`, `twelve_hour_form_reads_am_and_pm`, `cancel_leaves_the_time_as_it_was`, `the_fields_read_their_labels`.
- **Checked:** as WM1. Rule 17: T1's `TimePicker` card.
- **Depends on:** OV5, OV6; question 9. **Waits:** yes, for question 9. **Size:** M. **Tier:** Opus high.

### WX1. The dialog on the layer

- **What:** `dialog` builds its scrim and card in a `Modal` entry (`Anchor::Window(WindowAlign::Center)`) in place of its on-top box: the scrim covers the window wherever the dialog is built, the focus comes back in close order, Back reaches the top dialog. Both motions keep their numbers. The warnings `DialogInScrollView` and `DialogOverDialog` and their checks in `overlay_warnings.rs` go, with a `CHANGELOG.md` entry; `Scaffold::overlay`'s doc points to the layer. The tests that pin today's behaviour become tests of the defined order (design note of 2026-11-19).
- **Changes:** `crates/framebind-widgets/src/dialog/mod.rs`, `dialog/island_view.rs` if the island's canvas needs the window's box, `overlay_warnings.rs`, `scaffold.rs` (its doc); new tests in `dialog/tests/layer.rs`; the existing tests that pin the two warnings or the box-only scrim, each read and turned into a test of the layer's order: `src/tests/builtins/overlay_traps.rs` and `builtins/two_apps.rs` (both warnings), `builtins/scaffold.rs` (`DialogInScrollView`), and `src/tests/dialog.rs`, `dialog_slide.rs`, `dialog_island.rs`, `dialog_motion.rs` where they pin the chained focus or the scrim's box (the agent reads each; found by a search for the warnings' names and "chained", checked (tree)); `docs/reference/framebind-widgets.md`, "Warnings the widgets raise" (another session's file: lines by the controller).
- **Tests first:** `a_dialog_in_a_scroll_view_covers_everything`, `chained_dialogs_give_the_focus_back_in_order`, `back_reaches_the_top_dialog`, `the_platform_motion_keeps_its_numbers`, `the_island_motion_keeps_its_numbers`, `a_dialog_rests_after_its_motion`.
- **Checked:** section 5, all steps, and the Metal scene set (step 3b: scene S3 and S9 draw dialogs).
- **Depends on:** OV5, OV6. **Waits:** yes, for `dialog/mod.rs` and `island_view.rs`. **Size:** M. **Tier:** Opus high.

### WX2. Snackbars and the layer

- **What:** the spec's section 2.5, question 4 as answered (recommended: a snackbar asked for while a `Modal` entry is open waits and shows when the last one closes); `show_snackbar` reaches the layer's order, not the last host; the `SnackbarUnderDialog` warning goes. The desktop plan's DW17 builds the desktop place on this.
- **Changes:** `crates/framebind-widgets/src/snackbar.rs`, `overlay_warnings.rs`; new tests in a new file; the existing tests that pin `SnackbarUnderDialog` (`src/tests/builtins/overlay_traps.rs`, `builtins/two_apps.rs`, checked (tree)), turned into tests of the wait; `docs/reference/framebind-widgets.md`, "Warnings the widgets raise" (lines by the controller).
- **Tests first:** `a_snackbar_waits_while_a_dialog_is_open`, `a_waiting_snackbar_shows_when_it_closes`, `a_snackbar_without_a_dialog_shows_at_once`.
- **Checked:** section 5, all steps.
- **Depends on:** WX1; question 4. **Waits:** yes, for `snackbar.rs`. **Size:** S. **Tier:** Opus medium.

### T1. The Compose twin's menus page

- **What:** rule 17's twin on Android: a Compose page "Menus" with the same cards as the gallery's section: a `DropdownMenu` from a button and from a long press, an `ExposedDropdownMenuBox`, a `ModalBottomSheet`, a `DatePickerDialog` and a `TimePicker` (Material 3, the twin's existing dependencies only); the fixed texts in a plain Kotlin model with unit tests, as the other pages do. The name avoids `OverlayModel.kt`, which is the security page's.
- **Creates:** `benchmarks/android-compose/app/src/main/java/dev/framebind/composetwin/MenusScreen.kt`, `MenusModel.kt`; `app/src/test/.../MenusModelTest.kt`.
- **Changes:** `StartScreen.kt`, `MainActivity.kt`, `StartScreenTest.kt` (the `--es open menus` start, add-only, by the controller); the twin's `README.md`.
- **Tests first:** `menusModelHoldsTheGalleryLabels`, `openMenusStartsTheMenusPage` (lowerCamel, rule 88).
- **Checked:** `AGENTS.md`, "Native twin tests and builds" (the Compose twin line), through `one-at-a-time.sh`.
- **Depends on:** nothing for the page; its labels follow WM1's gallery cards (the controller passes them). **Waits:** no (the start lines merge by the controller). **Size:** M. **Tier:** Opus medium.

### T2. The comparison on the phone

- **What:** a `compare.sh` scenario `page:menus` (gallery and Compose twin: open and close the menu, the select and the sheet ten times each, as `page:sheets` does), its `compare-test.sh` fixtures, and a results file `benchmarks/results/android/<date>-menus.md`. The phone run needs the maintainer's word that the phone is free (rule 16).
- **Changes:** `scripts/compare.sh`, `scripts/compare-test.sh`, `scripts/fixtures/compare/` (new handmade fixtures); `benchmarks/README.md` (add-only).
- **Tests first:** `compare-test.sh` cases for the scenario's parsing and its refusal of the platform-views twin.
- **Checked:** `bash -n`, `shellcheck`, `scripts/compare-test.sh`; the phone run.
- **Depends on:** WM1, WS1, WB1, T1. **Waits:** the phone. **Size:** M. **Tier:** Opus medium.

### H1. The Linux window's activation

- **What:** the Linux driver reports the toplevel's activated state (`xdg_toplevel` configure) to `HostCore::active`, so entries close when the window loses the keyboard (question 7). First a check of whether the driver reads the state today.
- **Changes:** `crates/framebind-host/src/driver/mod.rs`, `driver/window_size/` (the configure step), their tests.
- **Tests first:** `a_deactivated_configure_reports_inactive`, `an_activated_configure_reports_active`, `the_same_state_twice_reports_once`.
- **Checked:** section 5 with step 4b's Linux line; the container run.
- **Depends on:** OV6; `Env::lifecycle` in HEAD; question 7. **Waits:** yes, for `driver/mod.rs` and `Env::lifecycle`. **Size:** S. **Tier:** Opus medium.

### D1. Retire the overlay traps in the docs

- **What:** once WX1 and WX2 have merged: `AGENTS.md`'s three "Common traps" about dialogs and snackbars are removed or rewritten for the layer, and rule 33 names `overlay` as its third way, if the controller has not written that line already with the decision entry for the spec's questions 1, 2, 3 and 11; `architecture.md` §4, §7 (the paint walk's second root), §9 (Escape, the layer's input), §10, §14; `component-contract.md` gains how a widget opens an entry (a short section with an example); `docs/guides/building-an-app.md` lists the new widgets; `status.md` and the roadmap's R-CORE-4 row; the desktop plan's DW11a, DW13 and DW14 are marked as done by WM1, WP1 and WS1 (its "Execution notes").
- **Changes:** the docs above (other sessions' edits: add-only lines and replaced lines by the controller, read again right before).
- **Checked:** `scripts/check-doc-facts.sh`; each changed sentence against the code (guideline 62).
- **Depends on:** WX1, WX2, WM1, WS1, WP1. **Waits:** yes, for the docs' owners. **Size:** S. **Tier:** Opus medium.

## 4. Requests to other lanes

Not this plan's tasks; the controller sends each to its owner with the spec's section 6:
- **The Apple lane (claude1):** the native Mac's `windowDidResignKey` and `windowDidBecomeKey` to `HostCore::active` (after question 7); the iPhone and Catalyst scenes' resign active, if not wired; the key rule sends a focused field's Escape to the app while an overlay entry is open (OV7's step), which needs a way for the host to ask core whether one is open (settled with OV7); the new roles and `has_popup` in the accessibility mapping (after OV8).
- **The Windows host lane:** `WM_ACTIVATE` to `HostCore::active` once a window opens.
- **Lane E9 (localisation):** month and weekday names for WD1, if question 9 is answered (b).
- **The desktop plan (this session):** DW11a (with its `chip` option), DW13 and DW14 are replaced by WM1, WP1 and WS1, as its section 4 now says; DW11b, DW12a, DW15, DW16, DW17, DW9b, DW18 and DW19 build on this plan's tasks as their blocks say.

## 5. Checks for every task

In a copy of `HEAD` with the task's files laid over it, never in the shared tree, as the desktop plan's §6 sets it up (`git archive HEAD framebind | tar -x` into a new folder under `$TMPDIR`, `CARGO_INCREMENTAL=0`, `CARGO_TARGET_DIR` inside the copy, every build line through `"$root/.superpowers/sdd/one-at-a-time.sh"`). A file another session holds is never copied into the copy: a task that needs such a file waits (section 2).

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. The function limits, the host line (`AGENTS.md`, "Function limits").
5. The desktop targets (`AGENTS.md` step 4b) when core or widgets changed.
6. The NDK clippy line and its function limits (`AGENTS.md` steps 4 and 4a) when core or widgets changed: they compile into the Android library.
7. `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`; `scripts/check-size.sh`; `scripts/check-doc-facts.sh`.
8. **Public API:** `UPDATE_PUBLIC_API=1 cargo test -p <crate> --test public_api` in the copy; the report lists the added and removed lines for the controller.
9. `scripts/build-android.sh debug` when core or widgets changed.
10. **The Mac:** `scripts/build-apple.sh mac --check` and the gallery run for a task with a gallery card (the desktop plan's §3 opening); the Metal scene set when the task says so.
11. **Linux:** the container run for OV6, OV7, WM1 and H1 (the maintainer starts Podman and stops it after).
12. Delete the copy and its target folder, and any dump the task made; `git status` in the shared tree shows only the task's files.

## 6. Review

One review per task by an agent at Opus medium effort, reading the diff against the task's block, the spec, the component contract and `AGENTS.md`; for OV5, OV6 and WM1 also against `docs/security.md` and the spec's section 4. Then one fix round, which the controller checks itself (section 5's lines the fix touches). No second review round.

## 7. Order

1. **At once, in parallel:** OV1, OV2, WD0, T1.
2. **After this session's DW8:** OV8.
3. **When `element/mod.rs`, `app/env_and_root.rs`, `app/mod.rs` and `paint.rs` are committed by their owners:** OV3, then OV4 (both change `app/mod.rs`: one after the other), then OV5, then OV6 and OV7.
4. **On OV5 and OV6 (and OV7 for WM1):** WM1, WP1 and WB1 in parallel (new folders; their `lib.rs` lines merge one at a time); then WS1 (after WM1).
5. **When their files are free:** WX1, then WX2; H1 once `Env::lifecycle` is in HEAD.
6. **On question 9 and lane E9:** WD1, WT1.
7. **Last:** T2 (the phone), D1.

## 8. Facts not checked

The spec's section 8, and:
- Whether the renderer's damage tracker can be driven from a test outside `framebind-render` (OV5).
- How the shared context-menu entry is made in a scope that lives as long as the app (WM1).
- Whether the Linux driver reads the toplevel's activated state today (H1).
- Who holds each modified file of section 2.1 beyond the owners the ledger names.

## 9. Execution notes

None.
