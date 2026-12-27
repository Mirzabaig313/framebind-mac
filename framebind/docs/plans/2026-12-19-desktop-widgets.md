# Framebind's desktop widgets (implementation plan)

**Status:** written on 2026-12-19. A plan, nothing built. It plans the widgets of [`../specs/2026-12-18-desktop-widgets-design.md`](../specs/2026-12-18-desktop-widgets-design.md) (called "the spec" below), under [D-SCOPE-31](../decisions.md#d-scope-31). The maintainer chose "Start all now" for the whole list, menus and tooltips included, built on the native Mac host first.

**Goal:** Framebind's own desktop widgets, in the spec's section 4.3 order, each meeting [`../component-contract.md`](../component-contract.md) in both looks and both densities, with a gallery card, tests with no device, a run on the native Mac host, and a native comparison (rule 17).

**Decisions this plan rests on** (the spec's section 8, as answered on 2026-12-18):
- Question 3: (b). The host sends `meta` for Command and sets an `Env` value naming the platform's primary modifier; `Shortcut::primary` reads it.
- Question 6: yes. Lane E2's overlay design takes the desktop's needs (section 4 below).
- Question 7: the native Mac host first.
- Question 12 waits: the first-party desktop app is not built before 0.1.0. Until it is answered, a masked secret never copies (contract §7 as it stands), and `CopySource::Shown` is not built.
- Question 16: a sensitive copy on the native Mac is allowed after a check (D-SEC-21's line of 2026-12-18). That change is the Apple lane's.
- Every other question of section 8 is taken as recommended where a task below needs it, and the task names it.

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 1 to 21, guidelines 22 to 78, rules 79 to 96, "Verify a change"); the spec (all of it); [`../component-contract.md`](../component-contract.md); [`../architecture.md`](../architecture.md) §3, §4, §14; [`../guides/testing.md`](../guides/testing.md); [`../host-contract.md`](../host-contract.md) §5 and §6 (the Mac's pointer and keys); [`2026-12-11-windows-linux-hosts.md`](2026-12-11-windows-linux-hosts.md) (the desktop hosts' tasks named here); the release ledger `.superpowers/sdd/2026-12-11-first-release/progress.md` (the lanes).

## 1. Global constraints

1. **Builds.** Every `cargo`, `swift`, `swiftc`, Gradle and build-script command runs through `.superpowers/sdd/one-at-a-time.sh` (from the repository root: `.superpowers/sdd/one-at-a-time.sh <command> ...`). This plan's agents run one build at a time between them: an agent does not start a build while another of this plan's agents holds one.
2. **The shared tree does not compile today**, and many files in it hold other sessions' uncommitted edits (section 2). Every check runs in a **copy of `HEAD` with the task's files laid over it** (section 6). An agent never runs a check in the shared tree, never overwrites a file another session edits, and never copies such a file into its copy.
3. **Shared add-only files.** Several tasks add lines to the same files: `crates/framebind-widgets/src/lib.rs` (the `mod` and `pub use` lines), `crates/framebind-gallery/src/desktop/mod.rs` (the card list, made by DW0), `docs/public-api/*.txt`, `CHANGELOG.md`, `docs/reference/framebind-widgets.md`, `docs/reference/framebind-core.md`, `docs/architecture.md` §14 and `docs/status.md`. An agent makes its lines in these files **only in its copy**, and lists them in its report with the file and the line before each; the controller (claude4) adds them to the shared tree, one task at a time, after the task's review. The public-API lists and the docs among them hold other sessions' edits today, so their lines go in by hand, as added lines only, never by regenerating the shared file.
4. **New behaviour in new files.** A task puts a new widget in a folder of its own (`name/mod.rs`, its parts beside it, its tests in `name/tests.rs` or `name/tests/`, rule 84), so it needs no edit of `framebind-widgets/src/tests/mod.rs`, which another session edits. Core additions go in files no other session edits wherever the subject allows.
5. **No new dependency, tool or asset** without the maintainer's word (rule 3). No task below needs one; a task that finds it needs one stops and asks.
6. **Rule 23.** No `target_os` and no platform name in `framebind-core` or `framebind-widgets`: a platform's convention reaches a widget through an `Env` value a host sets.
7. **Commits.** No agent commits. The controller commits after review, with the maintainer's go-ahead for the work at hand, by a temporary index, only this plan's lines.

## 2. Ownership and clashes

Read on 2026-12-19 with `git status --short framebind/` (read-only). The release ledger names the lanes: **E2 (the overlay layer) is claude2's** (given 2026-12-11, no plan written); **AK1 (the Apple key table) and every file of `framebind-apple` and `apple/` are claude1's**; core's image work (`app/mod.rs`, `paint.rs`, `view/image.rs`, `image/`) is claude3's; a glass session edits `style/`, `paint.rs` and `framebind-look-glass`. Who edits each other modified file is not recorded per file: this plan treats every modified file as another session's.

**Files this plan's tasks change that hold another session's uncommitted edits today:**

| File | Tasks that need it |
| --- | --- |
| `crates/framebind-core/src/lib.rs` | CN, DW4, DW10a, DW12 (re-exports) |
| `crates/framebind-core/src/view/mod.rs` (`Env`, `BuildCx`, the `mod` lines of `view/`) | DW3b, DW4, DW10a, DW12 |
| `crates/framebind-core/src/app/mod.rs`, `app/host_settings.rs` | DW3b, DW4, DW10a |
| `crates/framebind-core/src/text_input/mod.rs` | CN |
| `crates/framebind-core/tests/public_api.rs` (the `mod paths` list) | CN, DW4 |
| `crates/framebind-test/src/app.rs` (`TestApp`) | DW10a (a click with modifiers) |
| `crates/framebind-widgets/src/field/mod.rs`, `field/touch.rs`, `field/menu.rs` | DW2b, DW5c, DW6b |
| `crates/framebind-widgets/src/swipe/mod.rs` | DWS |
| `crates/framebind-widgets/src/grouped_list.rs` | DW7b, DW10c, DW11b |
| `crates/framebind-widgets/src/sidebar.rs` | DW7b, DW9a, DW9b |
| `crates/framebind-widgets/src/button.rs`, `icon_button.rs` | DW11b, DW12b |
| `crates/framebind-widgets/src/dialog/mod.rs` | DW16 |
| `crates/framebind-widgets/src/snackbar.rs` | DW17 |
| `crates/framebind-widgets/src/tab_bar.rs`, `look.rs`, `hover.rs`, `text.rs` | none of this plan's tasks change them; listed so no task does |
| `crates/framebind-look-glass/src/tokens.rs` | DW3a, DW11a, DW12a and every widget with tokens: the Glass look's own values (until then the Glass look takes the `Controls` default) |
| `crates/framebind-apple/src/*`, `apple/FramebindHost/...` (`host.rs`, `keys/mod.rs`, `ffi/mod.rs`, `framebind_host.h`, `HostApp.swift`, `HostView.swift`, the accessibility mapping) | AK1, DW3b, DW4, DW8's Mac mapping, CN's Mac half, DW10a's Mac half: the Apple lane's, each a request to claude1 |
| `crates/framebind-host/src/driver/mod.rs`, `crates/framebind-linux/src/shell_input/seat/mod.rs` | DW4's Linux line, DW10a's Linux half |

**Files this plan's tasks change that no other session edits today** (they can change now): `framebind-widgets/src/lib.rs`, `scroll/` (all of it), `list/`, `chip.rs`, `slider/`, `segmented/`, `navigator/`, `controls.rs`, `control_styles.rs`, `soft.rs`; `framebind-core/src/semantics/`, `accessibility/`, `gesture/`, `input.rs`, `app/handlers.rs`, `app/pointer_buttons.rs`; `framebind-gallery/src/lib.rs`, `home.rs`, `home_glass.rs`, `sidebar_form.rs`, `list.rs`, `widgets.rs`, `src/tests/mod.rs`; `benchmarks/apple-swiftui/Sources/` and `Tests/`; `framebind-host/src/clip_policy/`.

A task that must change a file in the first table **waits**, and its block below says for which file. When the file's owner commits, the task starts; or the controller asks that owner for a quiet moment for an add-only line, as the ledger did for the root `members` line.

## 3. The tasks

Order: the spec's section 4.3, with the core clear-now (CN), the gallery page (DW0) and the parts the clashes split off (a, b, c). Sizes as the hosts plan defines them: S a day or less of agent work, M a task with tests and docs, L several files across crates. **Tier:** "Sonnet high" for a task whose code is clear from this block; "Opus high" for one that needs design judgment. Every task also meets section 6's checks and section 7's review.

The gallery run on the native Mac host, used by every task's "Checked" line: in the task's copy, `.superpowers/sdd/one-at-a-time.sh scripts/build-apple.sh mac --check` (exit 0, the log lines `fonts=` and `metal=apple`; `AGENTS.md`, "Mac build (native, a Mac)"), then `open "target/apple/macos/Framebind Gallery.app"`, the Desktop page from the sidebar, and the card tried with the mouse, the trackpad and the keys. The agent reads the card's accessibility tree with `target/apple/tools/ax-dump --pid <pid>` (built as `AGENTS.md`, "Mac tree reader", says; it needs the terminal's Accessibility permission, and exits 2 without it, which the agent reports rather than works around), and the controller or the maintainer looks at the card. A check that needs a Command shortcut waits for AK1 on the Mac and runs on Linux in the container meanwhile (`scripts/desktop/run-container.sh scripts/build-desktop.sh linux --check`, with the maintainer starting Podman).

---

### DW0. The Desktop page in the gallery and the twin

- **What:** a gallery page, "Desktop" ("Menus, tooltips, shortcuts"), whose cards the later tasks add; its first card holds the existing widgets on the desktop (a list with rows, chips, a slider, a field), the place DW1's and DW2's checks look. The SwiftUI twin gains a "Desktop" page in its Mac sidebar, empty but for that first card's twin.
- **Creates:** `crates/framebind-gallery/src/desktop/mod.rs` (the page and its card list), `desktop/existing.rs` (the first card); `crates/framebind-gallery/src/tests/desktop_page.rs`; `benchmarks/apple-swiftui/Sources/DesktopPage.swift`.
- **Changes:** `crates/framebind-gallery/src/lib.rs` (`Page::Desktop` in the enum, `Page::ALL` of 11, its title, subtitle, icon and screen; `home.rs`, `home_glass.rs` and `sidebar_form.rs` list the pages from `Page::ALL`, **checked**, and need no line), `src/tests/mod.rs` (one line), and every gallery test that counts the pages (the agent finds them by `Page::ALL.len()` and "10 pages"); one tree serves both looks, since the widgets take the look themselves. The twin: `benchmarks/apple-swiftui/Sources/SidebarPage.swift`, `Tests/SidebarPageTests.swift` (`testTheRowsAreHomeThenTheGalleryPagesInOrder`, `testOnlyListFieldsAndTextHaveATwinPage`). `AGENTS.md`'s gallery row says "the 10 pages": its line goes in by the controller (section 1, item 3).
- **Tests first:** `desktop_page_lists_its_cards`, `desktop_page_builds_once_across_looks`, `page_all_has_eleven_pages`; the twin's two tests above, changed for the Desktop row and its twin page.
- **Checked:** the Mac gallery run shows the page in the sidebar; `swift test` of the twin (`AGENTS.md`, "SwiftUI twin tests").
- **Depends on:** nothing. **Waits:** no. **Size:** M. **Tier:** Sonnet high.

### DW1a. The slider and the wheel; Escape on a dialog under Linux

- **What:** first a check of what the Mac's own slider (the SwiftUI twin's) does with the wheel over it, and whether Escape closes a dialog in the Linux build; then only what the check finds: a wheel step over a focused slider moves it by its step, through `on_scroll_input` in a new file.
- **Creates:** `crates/framebind-widgets/src/slider/wheel.rs`, `slider/tests/wheel.rs` if the check finds a behaviour to build.
- **Changes:** `slider/mod.rs` (one call, one `mod` line).
- **Tests first:** `a_wheel_step_moves_a_focused_slider`, `a_wheel_over_an_unfocused_slider_scrolls_the_page`, `a_disabled_slider_takes_no_wheel`.
- **Checked:** the Mac gallery run against the twin's slider; the Linux container run for Escape. A finding that Escape does not close a dialog on Linux is reported to the dialog's owner, not fixed here (`dialog/` holds another session's edits).
- **Depends on:** DW0 (the card). **Waits:** no. **Size:** S. **Tier:** Sonnet high.

### DWS. The swipe row on the desktop (the spec's DW1 and DW2 parts for it)

- **What:** a right click on a swipe row opens its action sheet at the click, as the context-menu key does; a primary mouse drag does not swipe the row (after DW2a gives the pan its pointer kind).
- **Changes:** `crates/framebind-widgets/src/swipe/mod.rs`; tests in a new `swipe/tests/desktop.rs`.
- **Tests first:** `a_right_click_opens_the_action_sheet`, `a_mouse_drag_does_not_swipe_the_row`, `a_finger_drag_still_swipes_the_row`.
- **Depends on:** DW2a. **Waits:** yes, for `swipe/mod.rs`. **Size:** S. **Tier:** Sonnet high.

### DW2a. A pan knows a mouse from a finger

- **What:** `PanEvent` carries the pointer kind (`PointerKind`) of the press that began it, through the arena. A scroll view and the navigator's back swipe ignore a primary mouse drag (the wheel, the trackpad and the scroll bar move a view on the desktop; the spec's section 4.3, DW2), first recording what a mouse drag does today in each.
- **Changes:** `crates/framebind-core/src/gesture/mod.rs` (`PanEvent::kind`, a field), `gesture/arena.rs`, `gesture/recognizers/` (pass the kind), `input.rs` if a helper is needed; `crates/framebind-widgets/src/scroll/view/mod.rs`, `navigator/mod.rs`. Tests: `gesture/tests.rs`, `scroll/tests/mouse.rs` (new), `crates/framebind-test/tests/mouse_drag.rs` (new).
- **Tests first:** `a_pan_carries_the_pointer_kind`, `a_mouse_drag_does_not_scroll_a_view`, `a_finger_drag_still_scrolls_a_view`, `the_wheel_still_scrolls_a_view`, `a_mouse_drag_starts_no_back_swipe`.
- **Public API:** `PanEvent.kind` (an added line in `framebind-core.txt`, section 1 item 3); `PanEvent` is `#[non_exhaustive]` (`gesture/mod.rs:69`, checked), so a `CHANGELOG.md` "Added, not breaking" entry.
- **Checked:** the Mac gallery run on the List page and the Desktop card: a mouse drag selects nothing and scrolls nothing, the wheel and the trackpad scroll.
- **Depends on:** nothing. **Waits:** no. **Size:** M. **Tier:** Opus high.

### DW2b. Mouse text selection in fields

- **What:** in a field, a press and drag selects, a double click selects a word, a triple click a line or a paragraph, Shift+click extends, a drag past the field's edge scrolls it. The touch handlers stay as they are.
- **Done already (2026-12-27):** the handles and the touch menu are a finger's and a pen's only. `Env::touch_input` (core) says whether the last press or key was a touch; `Handles::selection` (`field/menu.rs`) keeps it for the selection, set by `Touch::selected_by` (called in `field/touch.rs`) at each change of the selection or the focus. Tests: `src/tests/fields/pointer_kinds.rs`. A selection made in `field/mouse.rs` needs nothing more for it. Still as before: a mouse's drag selects only after a press held for 500 ms (then word by word), a third click places the caret, and Shift+click does not extend.
- **Creates:** `crates/framebind-widgets/src/field/mouse.rs`, `field/tests/mouse.rs` (or `src/tests/fields/mouse.rs`, whichever the field's tests use at the time).
- **Changes:** `field/mod.rs` (the `mod` line, one call), `field/touch.rs` (the handlers yield to the mouse path).
- **Tests first:** `a_mouse_drag_selects_text`, `a_double_click_selects_a_word`, `a_triple_click_selects_the_line`, `shift_click_extends_the_selection`, `a_drag_past_the_edge_scrolls_the_field`, `a_secret_field_selects_without_showing_text`, `mouse_selection_moves_allocate_nothing`.
- **Depends on:** DW2a; core's tap with modifiers (DW10a) for Shift+click. **Waits:** yes, for `field/mod.rs`, `field/touch.rs`. **Size:** L. **Tier:** Opus high.

### DW3a. Scroll bars

- **What:** a scroll bar on `scroll_view` and `virtual_list`: a thumb to drag, a click on the track pages, shown as the look and density say (a thin bar that fades after scrolling in the Glass look's `Compact`; a bar that stays in the Soft look's `Compact`; none at `Touch`), with `ScrollView::scroll_bar(ScrollBar)` to choose (`Look`, `Always`, `Never`; the spec's section 5.2).
- **Creates:** `crates/framebind-widgets/src/scroll/bar/mod.rs` (the bar, its thumb and track), `scroll/bar/fade.rs` (the stepped fade), `scroll/tests/bar.rs`; `crates/framebind-test/tests/scroll_bar_heap.rs`; `crates/framebind-gallery/src/desktop/scroll_bars.rs` (the card).
- **Changes:** `scroll/mod.rs` (the option, the `mod` line), `scroll/view/mod.rs` (the bar beside the viewport), `scroll/tests/mod.rs` (one line), `list/mod.rs` (the option passed on), `controls.rs` (`Controls::scroll_bar`, `with_scroll_bar`), `control_styles.rs` (`ScrollBarStyle`), `soft.rs` (the Soft values for both densities).
- **Tests first:** `a_thumb_drag_scrolls_the_view`, `a_track_click_pages_the_view`, `the_bar_shows_only_at_compact`, `the_bar_follows_a_long_content_change`, `the_bar_fades_and_then_rests`, `a_bar_is_hidden_from_accessibility`, `bar_thumb_drag_allocates_nothing` (in `scroll_bar_heap.rs`), `no_frame_while_the_bar_rests`.
- **Public API:** `ScrollBar`, `ScrollBarStyle`, `ScrollView::scroll_bar`, `VirtualList::scroll_bar`, `Controls::scroll_bar` (added lines); a row in `architecture.md` §14 if the fade has a bound.
- **Checked:** the Mac gallery run on the List page (10,000 rows) and the card; the twin's `List` on the Mac draws the system's scroller, the comparison of section 6.
- **Depends on:** nothing (the Glass look takes the `Controls` default until `framebind-look-glass/src/tokens.rs`'s owner adds its values; the controller passes them the values). **Waits:** no. **Size:** M. **Tier:** Opus high.

### DW3b. The Mac's "Show scroll bars" setting

- **What:** an `Env` value the host sets from the system's setting (the Mac: always, or when scrolling; other hosts leave the look's default), which `ScrollBar::Look` reads.
- **Changes:** `crates/framebind-core/src/view/mod.rs` (`Env`), `app/host_settings.rs` (`App::set_...`), `lib.rs`; the Apple host's `host.rs`, `ffi/mod.rs`, `framebind_host.h` and `macOS/DisplaySettings.swift` (the Apple lane's); `scroll/bar/mod.rs`.
- **Tests first:** `the_host_setting_shows_bars_always`, `the_look_default_holds_without_a_setting`.
- **Depends on:** DW3a. **Waits:** yes, for `view/mod.rs`, `app/host_settings.rs`, `lib.rs` and the Apple host's files (a request to claude1 for the host half). **Size:** S. **Tier:** Sonnet high.

### DW4. Shortcuts and their labels

- **What:** `Env.primary_modifier` (question 3 (b)), set by each host (the Mac: Command; Linux and Windows: Control; Android and iOS: Control for a hardware keyboard, or the Mac's on an iPad, as the Apple lane decides); `Shortcut` and `Shortcut::primary`; `shortcut_label(Shortcut)`, which draws the platform's form (⌘K on the Mac, Ctrl+K elsewhere; the spec's section 5.2).
- **Creates:** `crates/framebind-core/src/primary_modifier.rs` (the value), `src/tests/primary_modifier.rs`; `crates/framebind-widgets/src/shortcut/mod.rs`, `shortcut/tests.rs`; `crates/framebind-gallery/src/desktop/shortcuts.rs`.
- **Changes:** `crates/framebind-core/src/view/mod.rs` (`Env`), `app/host_settings.rs` (`App::set_primary_modifier`), `lib.rs`, `tests/mod.rs` (one line), `tests/public_api.rs`; the desktop driver's one line (`framebind-host/src/driver/mod.rs`); the Apple host's line (claude1's); `framebind-widgets/src/lib.rs`.
- **Tests first:** `primary_modifier_defaults_to_control`, `a_host_sets_command_as_primary`, `shortcut_primary_reads_the_env`, `a_label_shows_command_glyph_on_command`, `a_label_shows_ctrl_text_on_control`, `a_label_reads_its_keys_to_accessibility`, `a_label_switch_needs_no_rebuild`.
- **Checked:** the Mac gallery run shows ⌘ in the card's labels after AK1; the Linux container run shows Ctrl.
- **Depends on:** AK1 on the Mac (until then the Mac's labels show the value the host sets, and no Command shortcut reaches the app). **Waits:** yes, for `view/mod.rs`, `app/host_settings.rs`, `lib.rs`, `tests/mod.rs` and `tests/public_api.rs` of core, and `framebind-host/src/driver/mod.rs`. **Size:** M. **Tier:** Opus high.

### CN. Clear a sensitive copy now (core)

- **What:** a public call that queues `PlatformRequest::ClearClipboard` for every sensitive copy still pending, each by its serial, for an app's lock and sign-out; the host's background move calls it where the platform allows (the spec's section 4.1). The 60 s timer stays as it is.
- **Creates:** `crates/framebind-core/src/text_input/clear_now.rs`, `text_input/tests/clear_now.rs`.
- **Changes:** `text_input/mod.rs` (the `mod` line, the pending serials kept beside the timer), `lib.rs` (the re-export), `tests/public_api.rs`; `framebind-host/src/clip_policy/` (a clear-now decision for the desktop hosts); the Apple host's clipboard half (claude1's).
- **Tests first:** `clear_now_clears_every_pending_sensitive_copy`, `clear_now_leaves_a_plain_copy`, `clear_now_after_the_timer_queues_nothing`, `a_later_copy_is_not_cleared_by_an_earlier_call`, `clear_now_allocates_nothing_with_nothing_pending`.
- **Checked:** the Mac gallery run: copy a revealed password on the Fields page (once the Apple lane's D-SEC-21 change allows it on the Mac), lock the gallery's sample, paste elsewhere: nothing.
- **Depends on:** nothing. **Waits:** yes, for `text_input/mod.rs`, `lib.rs`, `tests/public_api.rs`. **Size:** S. **Tier:** Opus high (it touches the secret path: a reviewer reads it against `docs/security.md`).

### DW5a. The copy button

- **What:** `copy_button(label, source)` with `CopySource::Field { buffer, kind }` and `CopySource::Plain(..)` (the spec's section 5.2; `Shown` waits for question 12). The text is read at the press. A field's copy follows the one-secret rule as the contract states it today: **a masked secret never copies**, a revealed one copies as sensitive, and none is offered where `Env.secret_copies` is false. A check mark shows for a moment and an announcement says "Copied".
- **Creates:** `crates/framebind-widgets/src/copy_button/mod.rs`, `copy_button/tests.rs`; `crates/framebind-test/tests/copy_button_heap.rs`; `crates/framebind-gallery/src/desktop/copy.rs`.
- **Changes:** `framebind-widgets/src/lib.rs` (in the copy only, section 1 item 3).
- **Tests first:** `a_plain_copy_is_not_sensitive`, `a_revealed_secret_copies_as_sensitive`, `a_masked_secret_offers_no_copy`, `no_secret_copy_where_secret_copies_is_false`, `the_text_is_read_at_the_press`, `the_check_mark_goes_and_rests`, `copy_button_press_allocates_only_the_copy`, `debug_prints_no_copied_text`.
- **Checked:** the Mac gallery run: a plain copy pastes elsewhere; a revealed secret's copy is refused on the Mac today (D-SEC-21) and the button is not offered, which the card shows.
- **Depends on:** nothing for the plain and field copies. **Waits:** no. **Size:** M. **Tier:** Sonnet high.

### DW5b. `CopySource::Shown`, and the masked-secret question

- **What:** after the maintainer answers question 12: `CopySource::Shown` (content shown with `Text::sensitive`), and the masked-secret exception if chosen, with its contract line and test `a_masked_secret_copies_only_by_its_button`.
- **Depends on:** question 12, which waits until the first-party desktop app is planned (after 0.1.0). **Waits:** yes, for a decision. **Size:** S. **Tier:** Opus high.

### DW5c. Re-mask a revealed secret after a time

- **What:** `TextField::remask_after(ms)`: a revealed secret masks itself again after a time (the website: 30 s), with a stepped timer and no frame while it waits (part of R-CORE-8).
- **Changes:** `field/eye.rs` or a new `field/remask.rs` and its `mod` line in `field/mod.rs`.
- **Tests first:** `a_revealed_secret_masks_after_the_time`, `a_new_reveal_restarts_the_time`, `no_frame_while_waiting_to_remask`.
- **Waits:** yes, for `field/mod.rs`. **Size:** S. **Tier:** Sonnet high.

### DW6a. The tag field

- **What:** `tag_field(tags, buffer)`: typed text into chips; Enter and a comma add a tag, each chip has a remove button, `MAX_TAGS` and a per-tag character limit (through the existing edit filter). Tags are plain text by design (`CLAUDE.md` §7); the field is never a secret kind.
- **Creates:** `crates/framebind-widgets/src/tag_field/mod.rs`, `tag_field/tests.rs`; `crates/framebind-gallery/src/desktop/tags.rs`.
- **Changes:** `framebind-widgets/src/lib.rs` (in the copy only).
- **Tests first:** `enter_adds_the_typed_tag`, `a_comma_adds_the_typed_tag`, `a_blank_tag_is_not_added`, `the_remove_button_removes_its_tag`, `tags_stop_at_max_tags`, `each_chip_names_its_remove_action`, `adding_a_tag_needs_no_rebuild`.
- **Checked:** the Mac gallery run, with the input method (a dead key and a Japanese input) in the field.
- **Depends on:** nothing. **Waits:** no. **Size:** M. **Tier:** Sonnet high.

### DW6b. Backspace in an empty tag field removes the last tag

- **What:** the field tells its owner of a Backspace with nothing before the caret; the tag field removes its last tag.
- **Changes:** `field/mod.rs` or `field/touch.rs` (the hook); `tag_field/mod.rs`.
- **Tests first:** `backspace_on_empty_removes_the_last_tag`, `backspace_with_text_deletes_a_character`.
- **Depends on:** DW6a. **Waits:** yes, for `field/`. **Size:** S. **Tier:** Opus high (a new field hook).

### DW7a. The badge

- **What:** `badge(text)`: a count or a short status pill in the look's tokens, with its accessibility text.
- **Creates:** `crates/framebind-widgets/src/badge/mod.rs`, `badge/tests.rs`; `crates/framebind-gallery/src/desktop/badges.rs`.
- **Changes:** `framebind-widgets/src/lib.rs` (in the copy only), `control_styles.rs` and `soft.rs` if the badge has its own tokens.
- **Tests first:** `a_badge_reads_its_text`, `a_badge_follows_font_scale`, `a_badge_has_no_focus_stop`, `badge_change_needs_no_rebuild`.
- **Depends on:** nothing. **Waits:** no. **Size:** S. **Tier:** Sonnet high.

### DW7b. Badges on list rows and sidebar rows

- **Changes:** `grouped_list.rs` (`ListRow::badge`), `sidebar.rs` (`SidebarRow::badge`).
- **Tests first:** `a_row_badge_joins_the_row_label`, `a_sidebar_count_is_read_once`.
- **Depends on:** DW7a. **Waits:** yes, for `grouped_list.rs`, `sidebar.rs`. **Size:** S. **Tier:** Sonnet high.

### DW8. The expander and the expanded state

- **What:** `Semantics::expanded: Option<bool>` in core, mapped to AccessKit's expanded state and its expand and collapse actions; `expander(title, body)` in widgets: a disclosure row (a chevron that turns), its body built while open (through `bind_children`), Enter, Space, and Right and Left to open and close.
- **Creates:** `crates/framebind-core/src/semantics/expanded.rs` if the mapping has a subject of its own, `semantics/tests.rs` additions or `accessibility/tests/expanded.rs`; `crates/framebind-widgets/src/expander/mod.rs`, `expander/tests.rs`; `crates/framebind-gallery/src/desktop/expanders.rs`.
- **Changes:** `crates/framebind-core/src/semantics/mod.rs` (the field), `accessibility/mod.rs` (the mapping and the actions); `framebind-widgets/src/lib.rs` (in the copy only).
- **Tests first:** `expanded_maps_to_the_accessibility_tree`, `an_expand_action_opens_the_expander`, `enter_toggles_the_expander`, `right_opens_and_left_closes`, `a_closed_body_holds_no_elements`, `toggling_allocates_only_the_body`, `the_chevron_turn_ends_at_rest`.
- **Checked:** the Mac gallery run; `ax-dump` shows the expanded state once the Apple lane maps it (a request to claude1 for `accessibility/mapping`; until then the Mac tree shows the row without it, which the report records).
- **Depends on:** nothing. **Waits:** no (the Mac mapping is claude1's request). **Size:** M. **Tier:** Opus high.

### DW9a. The sidebar's desktop form, part 1

- **What:** section headings, counts (DW7a), and the rail form (icons only, at a narrower width) with the toggle the first-party app's sidebar has.
- **Changes:** `sidebar.rs`, its tests `src/tests/sidebar.rs` (both edited by another session today).
- **Tests first:** `sections_read_their_headings_once`, `the_rail_keeps_the_selected_row`, `rail_toggle_needs_no_rebuild`, `the_rail_rows_name_their_pages`.
- **Depends on:** DW7a. **Waits:** yes, for `sidebar.rs`, `src/tests/sidebar.rs`. **Size:** M. **Tier:** Opus high.

### DW10a. Modifiers at a press (core)

- **What:** the modifiers held at a pointer press reach the app: `PointerEvent::with_modifiers` from each host, and a tap handler that can read them (a `BuildCx` method or a read of the press's modifiers; the agent settles the shape in step 1, rule 82).
- **Changes:** `crates/framebind-core/src/input.rs`, `app/handlers.rs`, `app/pointer_buttons.rs` (no other session edits these), `view/mod.rs` or a new `view/` file with its `mod` line, `lib.rs`, `tests/public_api.rs`; `framebind-test/src/app.rs` (`TestApp::click_with`); the Linux driver's input (`shell_input/seat/mod.rs`) and the Apple host's pointer call (claude1's).
- **Tests first:** `a_press_carries_its_modifiers`, `a_tap_reads_shift_at_the_press`, `a_key_up_between_press_and_release_counts_not`, `a_tap_without_modifiers_is_unchanged`.
- **Depends on:** AK1 for Command on the Mac. **Waits:** yes, for `view/mod.rs`, `lib.rs`, `tests/public_api.rs`, `framebind-test/src/app.rs`, `shell_input/seat/mod.rs`. **Size:** M. **Tier:** Opus high.

### DW10b. The selection model

- **What:** `Selection` (a set of row keys with an anchor), pure logic with no element: a plain click selects one, the primary modifier toggles, Shift extends from the anchor, the primary modifier with A selects all, Shift and an arrow extend. The app owns it in a signal.
- **Creates:** `crates/framebind-widgets/src/selection/mod.rs`, `selection/tests.rs`.
- **Changes:** `framebind-widgets/src/lib.rs` (in the copy only).
- **Tests first:** `a_plain_click_selects_one`, `primary_click_toggles_a_row`, `shift_click_extends_from_the_anchor`, `select_all_selects_every_row`, `shift_arrow_extends_by_one`, `a_removed_row_leaves_the_selection`, `selection_steps_allocate_nothing_at_size`.
- **Depends on:** nothing. **Waits:** no. **Size:** M. **Tier:** Opus high.

### DW10c. Multi-selection on list rows

- **Changes:** `grouped_list.rs` (`ListRow::selection`), `list/mod.rs` (the keys); the Desktop card `desktop/selection.rs`.
- **Tests first:** `a_row_click_with_shift_extends`, `selected_rows_are_marked_for_accessibility`, `the_selection_survives_a_scroll`.
- **Depends on:** DW10a, DW10b. **Waits:** yes, for `grouped_list.rs`. **Size:** M. **Tier:** Sonnet high.

### The tasks after E2

Each of these waits for lane E2's overlay layer (section 4). On the Mac, a task with a Command shortcut also waits for AK1.

### DW11a. The menu

- **What:** `menu(content)`, `Menu::button`, `Menu::row(label, settings, f)`, `separator`, `heading`, `submenu`; `MenuRow::icon`, `shortcut` (DW4), `checked`, `enabled`, `danger`; `context_menu(cx, target, menu)` for an app's own element (right click, the context-menu key and an accessibility action, all three); arrows, Home, End, Enter, Space, Escape and type-ahead; content built at each open and disposed at the close (the spec's sections 4.2 and 5.2; question 4 taken as recommended: rule 82's `button` and `row`). The `context_menu` option on `chip` (a file no other session edits).
- **Creates:** `crates/framebind-widgets/src/menu/mod.rs`, `menu/row.rs`, `menu/keys.rs`, `menu/submenu.rs`, `menu/tests/` (`mod.rs`, `keys.rs`, `submenu.rs`, `accessibility.rs`); `crates/framebind-test/tests/menu_heap.rs`; `crates/framebind-gallery/src/desktop/menus.rs`; the twin's `DesktopMenus.swift`.
- **Changes:** `chip.rs`, `framebind-widgets/src/lib.rs` (in the copy only).
- **Tests first:** `a_right_click_opens_the_menu_there`, `the_context_key_opens_the_same_menu`, `an_accessibility_action_opens_the_menu`, `arrows_move_and_enter_runs_a_row`, `escape_closes_and_returns_the_focus`, `type_ahead_moves_to_the_matching_row`, `right_opens_a_submenu_left_closes_it`, `a_disabled_row_is_skipped_and_announced`, `a_checked_row_reads_its_state`, `a_closed_menu_holds_no_elements`, `hover_moves_over_rows_allocate_nothing`, `the_menu_flips_at_the_window_edge`.
- **Depends on:** E2; DW4; AK1 on the Mac for shortcut checks. **Waits:** yes, for E2. **Size:** L. **Tier:** Opus high.

### DW11b. Menu options on buttons and rows

- **What:** `Button::menu`, `IconButton::menu` (the dropdown button form), `ListRow::context_menu`.
- **Changes:** `button.rs`, `icon_button.rs`, `grouped_list.rs`.
- **Tests first:** `a_button_menu_opens_below_the_button`, `a_row_context_menu_opens_at_the_click`, `the_menu_button_reads_its_popup`.
- **Depends on:** DW11a. **Waits:** yes, for `button.rs`, `icon_button.rs`, `grouped_list.rs`. **Size:** S. **Tier:** Sonnet high.

### DW12a. The tooltip

- **What:** `tooltip(text)`, `Tooltip::shortcut`, `Tooltip::attach(cx, e)`: 500 ms rest before showing and a 300 ms grace to the next trigger (gpui-kit's numbers, as the spec records), shown on keyboard focus too, never on touch, Escape hides it, one at a time; a description in the accessibility tree. Core: `Semantics::description` (in `semantics/`, which no other session edits) and its mapping; the timers as `after` timers, with no frame while waiting.
- **Creates:** `crates/framebind-widgets/src/tooltip/mod.rs`, `tooltip/tests.rs`; `crates/framebind-test/tests/tooltip_heap.rs`; `desktop/tooltips.rs`; the twin's `DesktopTooltips.swift` (`.help`).
- **Changes:** `crates/framebind-core/src/semantics/mod.rs`, `accessibility/mod.rs`; `framebind-widgets/src/lib.rs` (in the copy only).
- **Tests first:** `a_tooltip_shows_after_the_rest`, `a_tooltip_moves_at_once_within_grace`, `keyboard_focus_shows_the_tooltip`, `a_touch_shows_no_tooltip`, `escape_hides_the_tooltip`, `a_press_hides_the_tooltip`, `the_description_reaches_accessibility`, `no_frame_while_waiting_to_show`, `pointer_moves_allocate_nothing_while_shown`.
- **Depends on:** E2 (non-focus entries). **Waits:** yes, for E2. **Size:** M. **Tier:** Opus high.

### DW12b. Tooltip options on buttons

- **Changes:** `button.rs`, `icon_button.rs` (`tooltip(text)`), `segmented/mod.rs` (a tooltip per icon-only segment).
- **Tests first:** `an_icon_button_tooltip_names_nothing_new`, `an_icon_segment_shows_its_label`.
- **Depends on:** DW12a. **Waits:** yes, for `button.rs`, `icon_button.rs`. **Size:** S. **Tier:** Sonnet high.

### DW16. The dialog on the desktop

- **What:** a default button Enter reaches from anywhere in the dialog, the primary modifier with Enter, the window-wide scrim E2 gives.
- **Changes:** `dialog/mod.rs`; tests in a new `dialog/tests/desktop.rs` or `src/tests/dialog_desktop.rs`.
- **Tests first:** `enter_runs_the_default_button`, `primary_enter_runs_the_default_button`, `escape_still_closes_a_dismissible_dialog`.
- **Depends on:** E2, DW4. **Waits:** yes, for E2 and `dialog/mod.rs`. **Size:** S. **Tier:** Sonnet high.

### DW17. Toasts on the desktop

- **What:** the bottom trailing corner, a stack of up to `MAX_STACKED_SNACKBARS`, an alert kind and a status kind with their times (the website: 7 s and 4 s).
- **Changes:** `snackbar.rs`; tests in a new file.
- **Tests first:** `toasts_stack_in_the_trailing_corner`, `an_alert_toast_is_read_as_alert`, `the_stack_drops_the_oldest_at_max`.
- **Depends on:** E2. **Waits:** yes, for E2 and `snackbar.rs`. **Size:** S. **Tier:** Sonnet high.

### DW13. The popover

- **What:** `popover(open, anchor, body)` with a body closure (the spec's section 5.2): anchored, light-dismissed, focus to its first control and back to the anchor.
- **Creates:** `crates/framebind-widgets/src/popover/mod.rs`, `popover/tests.rs`; `desktop/popovers.rs`; the twin's `DesktopPopovers.swift` (`.popover`).
- **Tests first:** `a_popover_opens_against_its_anchor`, `a_press_outside_closes_the_popover`, `escape_returns_the_focus_to_the_anchor`, `a_closed_popover_holds_no_elements`, `the_popover_flips_at_the_window_edge`.
- **Depends on:** E2. **Waits:** yes, for E2. **Size:** M. **Tier:** Sonnet high.

### DW14. The select on the desktop

- **What:** E2's select (row F8) with the desktop's behaviour: `selected` as the one source of truth, options read in a binding, the list opening over the selected option, type-ahead, `Compact` sizes (the spec's section 5.2).
- **Changes:** the files E2 creates for its select (named when E2's plan exists), or `crates/framebind-widgets/src/select/` if E2 leaves the select to this task.
- **Tests first:** `the_list_opens_over_the_selected_option`, `type_ahead_selects_the_matching_option`, `a_new_options_list_needs_no_rebuild`, `an_index_past_the_end_reads_none`, `arrows_change_the_selection_when_closed`.
- **Depends on:** E2 (F8). **Waits:** yes, for E2. **Size:** M. **Tier:** Opus high.

### DW15. The suggestion list and the command palette

- **What:** a list box tied to a field: the field keeps the focus, `on_menu_key` moves the highlight, Enter picks, Escape clears then closes; `command_palette` built from it in a dialog, with key hints in its footer (DW4).
- **Creates:** `crates/framebind-widgets/src/suggest/mod.rs`, `suggest/tests.rs`, `command_palette/mod.rs`, `command_palette/tests.rs`; `desktop/palette.rs`.
- **Tests first:** `arrows_move_the_highlight_not_the_focus`, `enter_picks_the_highlighted_row`, `escape_clears_then_closes`, `typed_characters_never_reach_the_list`, `the_highlight_is_read_as_active`, `a_secret_field_offers_no_suggestions`.
- **Depends on:** E2, DW4; AK1 on the Mac (Command+K). **Waits:** yes, for E2. **Size:** M. **Tier:** Opus high.

### DW9b. The sidebar's desktop form, part 2

- **What:** tooltips in the rail (DW12a), a context menu per row (DW11a).
- **Changes:** `sidebar.rs`.
- **Tests first:** `a_rail_row_shows_its_label_as_tooltip`, `a_sidebar_row_opens_its_menu`.
- **Depends on:** DW9a, DW11a, DW12a. **Waits:** yes, for `sidebar.rs` and E2. **Size:** S. **Tier:** Sonnet high.

### DW18. The tree

- **What:** `tree(rows, row)` over measured virtual rows: depth, expand and collapse (Right, Left, Enter), the tree roles, levels and the expanded state, a context menu per row (DW11a), one Tab stop.
- **Creates:** `crates/framebind-widgets/src/tree/mod.rs`, `tree/keys.rs`, `tree/tests/`; `crates/framebind-test/tests/tree_heap.rs`; `desktop/tree.rs`; the twin's `DesktopTree.swift` (`OutlineGroup`).
- **Changes:** `crates/framebind-core/src/semantics/mod.rs` (`Role::Tree`, `Role::TreeItem`, `Semantics::level`), `accessibility/mod.rs`.
- **Tests first:** `right_expands_and_left_collapses`, `left_on_a_child_moves_to_its_parent`, `tree_items_read_their_level_and_state`, `the_tree_is_one_tab_stop`, `ten_thousand_rows_build_only_the_visible`, `expanding_allocates_only_the_new_rows`.
- **Depends on:** DW8, DW11a, essentials E4-5 (measured rows; whether it is built is not checked). **Waits:** yes, for E2 (through DW11a). **Size:** L. **Tier:** Opus high.

### Tier 1b

- **RT, the rich text editor:** a spec of its own (the spec's question 11), shared with the phones; not planned here.
- **DW19. Date and time fields:** typed fields with a calendar dropdown on E2's pickers (row F10). Depends on E2, DW13. Waits for E2. Size M. Tier Opus high.
- **DW20. Skeleton, the card and avatar grid, the colour picker:** `skeleton` (static blocks; a shimmer needs gradients, R-CORE-13), the grid on essentials E4-9, `color_picker`. Creates `skeleton/`, `color_picker/`; the grid is E4-9's. Depends on E4-9 for the grid. Waits: no for the skeleton and the colour picker. Size M. Tier Sonnet high (skeleton), Opus high (colour picker).

### Tier 2

- **DW21. The split view:** `split_view(first, second)`, drag, a double click resets, arrows move it, Home and End; `Role::Splitter` in `semantics/`. New folder `split_view/`. Waits: no. Size M. Tier Opus high.
- **DW22. Drag and drop inside the app:** drag sources, drop targets, edge scrolling, a keyboard path through a "Move to" menu. Core gesture work (`gesture/`, no other session edits it). Depends on DW2a, DW11a, DW18. Size L. Tier Opus high.
- **DW23. File drop from the system:** each host's drag and drop for files (a non-goal of the hosts spec today: a new host task for claude1 on the Mac and for the Linux and Windows lanes), then a `drop_zone` widget. A dropped path is hostile input. Size L. Tier Opus high.
- **DW24. The table:** columns with widths, sorting, resizing; row selection (DW10b); virtual rows; the table roles. New folder `table/`. Depends on DW10b, DW11a. Size L. Tier Opus high.
- **DW25. The top tab strip, the toolbar with overflow, the status bar, the number field.** New folders. Depends on DW11a for the overflow. Size M. Tier Sonnet high.
- **DW26. App items in the Mac's menu bar from Rust, and a menu bar in the window on Windows and Linux.** The Mac half is claude1's (`MainMenu.swift`, `MenuActions.swift`). Depends on DW4, DW11a. Size L. Tier Opus high.
- **DWM. A Mac comparison script.** No script measures frame times, CPU or memory on the Mac today (`scripts/` holds the Android ones and `ax-compare.ts`): a `scripts/compare-mac.sh` over the system's own tools (no new tool) that runs the gallery and the twin's Mac builds on one page and records CPU time and memory over a fixed run, with its `*-test.sh` on fixtures (guideline 77). Until it exists, each widget's results file records the accessibility comparison and "frame, CPU and memory not measured on the Mac". Size M. Tier Opus high.

## 4. For lane E2: what the desktop needs from the overlay layer

This section is written for lane E2, claude4's since 2026-12-19 (the maintainer moved it from claude2), designed in [`../specs/2026-12-19-overlay-layer-design.md`](../specs/2026-12-19-overlay-layer-design.md) and planned in [`2026-12-19-overlay-layer.md`](2026-12-19-overlay-layer.md) (called "the overlay plan" here). It is not this plan's work. It restates the spec's section 4.2 as requirements with tests, which the overlay plan takes whole (its spec's section 9 names the task that writes each test).

**Replaced by the overlay plan.** Its WM1 replaces DW11a, `chip`'s `context_menu` option included; its WP1 replaces DW13; its WS1 replaces DW14. The three blocks in section 3 stay as written for the record and are not started from this plan; the overlay plan's D1 marks them done in section 9 once WM1, WP1 and WS1 merge. Every task here that depends on DW11a, DW13 or DW14 depends on WM1, WP1 or WS1 in their place. The other tasks that wait on E2 (DW11b, DW12a, DW15, DW16, DW17, DW9b, DW18, DW19) build on the overlay plan's tasks as their blocks say.

**Kinds of entry.**
1. *Modal* (a dialog): everything below hidden from accessibility services and refused input; a scrim over the window.
2. *Focus-taking and modal to the keyboard and screen readers* (a menu, a select's list, a popover): the keyboard and screen readers go to it and stay inside it until it closes, as in a dialog (the maintainer, 2026-12-19); Tab and Shift+Tab close a menu or a select list and move the focus to the next or previous control after the element that opened it, and go round inside a popover (the maintainer, 2026-12-20, D-VIEW-15); a press or a scroll outside only closes it and is not passed on to what lies under it (the maintainer, 2026-12-19). Unlike a dialog it has no scrim.
3. *Non-focus* (a tooltip): never takes the focus, is never hit, is described to accessibility services through the element it belongs to; any press closes it.

**Anchors.** An entry is placed at a point in an element's local dp (a right click's release point; the Linux host sends the click at the press, the spec's section 1.1) or against an element's edge (below a button; beside a submenu's row). It moves to stay inside the window: to the other side when it does not fit, then clamped. The anchor's element going away or scrolling out of view closes the entry (the maintainer, 2026-12-19).

**Light dismiss and focus.** A press or a scroll outside, Escape, the window losing activation, and the anchor going away close an entry; the focus goes back to the element that opened it (the anchor, when it can take the focus), in the order the entries close.

**Stacking.** A submenu above its menu, both open; one tooltip at a time; a tooltip closes when a menu or a popover opens; a snackbar's place relative to a modal entry is defined (the design note of 2026-11-19).

**Building.** An entry's content is built when it opens and its scope disposed when it closes, through the overlay call, which the maintainer made rule 33's third way to create elements after the build, with `bind_children`'s owner rule (2026-12-19): a closed menu holds no elements. Opening and closing allocate only the entry's own elements; a pointer move over an open entry allocates nothing.

**Hover across entries.** The pointer moving from a menu row toward its submenu does not close the submenu on the way (a short grace path; each platform's exact rule is not checked).

**Tests for E2's plan to hold** (names under rule 88): `a_point_anchor_opens_at_the_point`, `an_edge_anchor_opens_below_the_element`, `an_entry_flips_at_the_window_edge`, `an_entry_is_clamped_inside_the_window`, `a_press_outside_closes_and_is_swallowed`, `escape_closes_the_top_entry_only`, `focus_returns_in_close_order`, `a_tooltip_entry_is_never_hit`, `a_submenu_stays_while_crossing_to_it`, `a_closed_entry_holds_no_elements`, `pointer_moves_over_an_entry_allocate_nothing`, `losing_window_activation_closes_entries`.

**What it unblocks here:** DW11a, DW12a, DW13, DW14, DW15, DW16, DW17, DW9b, DW18, DW19, and through them DW11b, DW12b, DW22, DW24, DW25, DW26.

## 5. The first batch

Four tasks start at once, in parallel: each changes only new files and files no other session edits, needs neither E2 nor AK1, and shares no file with another task of the batch except through section 1, item 3 (the add-only lines, which the controller merges).

| Task | Files | Why it can start |
| --- | --- | --- |
| **DW0** the Desktop page | gallery `lib.rs`, `src/tests/mod.rs` and the tests that count pages, new `desktop/`; the twin's sidebar files | no other session edits them |
| **DW3a** scroll bars | `scroll/`, `list/mod.rs`, `controls.rs`, `control_styles.rs`, `soft.rs`; new `scroll/bar/` | no other session edits them |
| **DW5a** the copy button | new `copy_button/` | new files only |
| **DW8** the expander and the expanded state | core `semantics/mod.rs`, `accessibility/mod.rs`; new `expander/` | no other session edits them |

DW3a, DW5a and DW8 add their gallery cards as their last step, once DW0's `desktop/mod.rs` is in the shared tree (DW0 is the smallest of the four and lands first). Builds run one at a time behind `.superpowers/sdd/one-at-a-time.sh`: four agents queue on it.

**Ready next, with no clash, as a slot frees:** DW2a (the pan's pointer kind; `gesture/`, `scroll/view/mod.rs` after DW3a lands, `navigator/`), DW6a (the tag field), DW7a (the badge), DW10b (the selection model), DW1a (the slider and the wheel, after DW0), DW21 (the split view), DWM (the Mac comparison script). DW2a changes `scroll/view/mod.rs`, which DW3a also changes: it starts after DW3a is merged.

**Waiting on another session's files** (the second table of section 2): CN, DW2b, DW3b, DW4, DW5c, DW6b, DW7b, DW9a, DW9b, DW10a, DW10c, DW11b, DW12b, DW16, DW17, DWS. **Waiting on a decision:** DW5b (question 12). **Waiting on E2:** DW11a, DW12a, DW13, DW14, DW15, DW18, DW19 and what follows them.

## 6. Checks for every task

Run in a copy of `HEAD` with the task's files laid over it, never in the shared tree:

```bash
copy="$(mktemp -d "$TMPDIR/dw-<task>.XXXX")"
root="$(git rev-parse --show-toplevel)"   # the repository root
git -C "$root" archive HEAD framebind | tar -x -C "$copy"
# lay over each file the task created or changed, from the shared tree or the agent's work folder
cd "$copy/framebind"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$copy/target"
```

Every `cargo`, `swiftc` and build-script line below runs as `"$root/.superpowers/sdd/one-at-a-time.sh" <command>`.

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. The function limits (`AGENTS.md`, "Function limits"), the host line.
5. The desktop targets (`AGENTS.md`, "Verify a change" step 4b) when core or widgets changed: the Windows and Linux clippy lines and their function limits.
6. `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`
7. `scripts/check-size.sh` and `scripts/check-doc-facts.sh`.
8. **Public API:** when a public name changes, `UPDATE_PUBLIC_API=1 cargo test -p <crate> --test public_api` in the copy; the report lists the added and removed lines of `docs/public-api/<crate>.txt` for the controller (section 1, item 3), and the `mod paths` line of `crates/framebind-core/tests/public_api.rs` when one belongs there.
9. **The Mac:** `scripts/build-apple.sh mac --check` and the gallery run (section 3's opening). When `framebind-apple` or the Swift shell changed (none of this plan's own tasks do), the Apple lane's checks too.
10. **The Metal scene set** (`AGENTS.md` step 3b) when a task changes what a gallery scene in `scene_set` draws (none plans to).
11. **Rule 17, for a widget that draws:** the twin's page in `benchmarks/apple-swiftui` (a `.help`, `.contextMenu`, `Menu`, `.popover`, `OutlineGroup`, `Table` or the system's scroller, as the widget is), built with `scripts/build-apple.sh twin-mac`; the accessibility comparison `bun scripts/ax-compare.ts <page> <gallery dump> <twin dump>`; and a results file `benchmarks/results/apple/<date>-<widget>-mac.md` with the comparison, and the frame, CPU and memory readings from DWM once it exists, or "not measured on the Mac" until then. Windows and Linux read "not measured" until the GTK and WinUI twins (hosts tasks T1 and T2).
12. Delete the copy and its target folder at the end, and any screenshot or dump the task made; `git status` in the shared tree shows only the task's files.

## 7. Review

One review per task, by an agent at Opus medium effort, reading the task's diff against this plan's block, the spec, the component contract and `AGENTS.md`; for CN and DW5a, also against `docs/security.md` and the one-secret rule. Then one fix round, which the controller checks itself (section 6's lines that the fix touches). No second review round.

## 8. Facts not checked

- Whether essentials E4-5 (measured rows) and E4-9 (the lazy grid) are built.
- What the Mac's native slider does with the wheel (DW1a checks it), and whether Escape closes a dialog in the Linux build.
- Each platform's tooltip timing and submenu grace path; the numbers here are gpui-kit's.
- That `ax-dump` reads the gallery's new cards without changes (it reads processes by bundle id, and the gallery's is on its list).
- That the Accessibility permission is granted to the terminal the agents use.
- Who edits each modified file named in section 2, beyond the lanes the ledger names.

## 9. Execution notes

- **DW3a, scroll bars (2026-12-20, claude4; built, reviewed and fixed; committed 2026-12-20).** The bar's heap tests (`bar_thumb_drag_allocates_nothing`, `a_step_under_a_fading_bar_allocates_nothing`) live in `crates/framebind-widgets/src/scroll/tests/bar.rs`, not in `crates/framebind-test/tests/scroll_bar_heap.rs`: `framebind-test` depends on core and text only (guideline 22), so a test there cannot build a scroll view. The bar is the content's last child, not beside the viewport, so it scrolls with the content and is moved back by one transform. With `ScrollBar::Look` the view builds the bar only at `Compact` (a children binding on the density, 3 reactive nodes at `Touch`); a bar that stays takes room beside the content (the coordinator's decisions, 2026-12-20, by pillar order: efficiency, then native feel). The thumb, not the strip, takes a drag, so a drag on the track scrolls the view. `chip.rs` (on the free list, outside DW3a's block) sets `ScrollBar::Never` on the chip row. The commit's check ran "Verify a change" steps 1 to 7a on its exact content (the NDK clippy line and `cargo deny` among them), with `build-apple.sh mac --check`, `twin-mac` and `swift test` (only `ControlsStringsTests.testCardsFollowTheGallerysOrder` fails, as at HEAD). Not run: the script tests of step 7, Gradle, the Android build, and the gallery by eye; §6 item 11's comparison stops where the Mac gallery at HEAD shows no page elements to the accessibility tools (the results file records it).
- **DW0 and DW8 (2026-12-19 and 2026-12-20, claude4; built, reviewed and fixed; committed in `a0374280`).** The expander's `body` takes a view (`impl Fn() -> V`, as `show_when`), changed in its fix round. Its results file records that the Mac gallery at HEAD exposes no page elements to the accessibility tools, so `ax-compare` against the twin's `DisclosureGroup` waits for the Mac accessibility mapping.
