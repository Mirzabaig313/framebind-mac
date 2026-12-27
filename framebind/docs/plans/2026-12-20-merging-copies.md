# Plan: merging the copied code in the plugins and the gallery

Date: 2026-12-20. Owner: claude3. Why: the maintainer saw copied code ("are we duplicating code?", "plugin code also everywhere", "gallery code also duplicated"). Two read-only audits map it: `.superpowers/sdd/2026-12-15-essentials-platform/plugin-duplication-audit.md` and `gallery-duplication-audit.md` (every file:line is there). Rule 20 (one fix in many places means merge first), rule 94 (a test helper once per crate), guideline 25 (code where it belongs).

## 1. What the audits found

- The framework crates and `:host`'s main sources name no plugin. The copies are in each plugin's tests and test setup, two Kotlin reply buffers, and the gallery's tests and pages.
- Some copies have already drifted: five hex parsers check five different things (the Apple half's checks none); two plugin crates check their Cargo metadata only with `manifest.contains`; the two Kotlin reply buffers grow differently and their docs disagree with `docs/architecture.md`; the desktop gallery lacks the Images screen the Android gallery has.
- Today's work added copies: the card whose rows reach its edges (gallery ×3, twin ×3), contrast helpers in tests (×6 beside widgets' private `relative_luminance`), a second `Announcing` native side in `framebind-plugin-https`'s tests, a second `client(host)` and a second hand-written HTTPS reply in the gallery.

## 2. The maintainer's answers (2026-12-20)

- Every pushed page's bar is `TopBar::back` (the framework's widget); the nine hand-built Back rows go, and the Compose twin's `PageBars.kt` follows.
- The Widgets page's two "Top bar" cards become one card holding every case both show, with one counter; the twin follows.
- One shared Kotlin reply buffer in `:host` (`dev.framebind.host.plugin`, public) replaces `ReplyBuffer` and `PickReply`, with its docs and the §14 rows made true.
- A Gradle convention plugin for plugin modules: not now. Recorded in §5.

## 3. Rulings (controller)

- New public names in `framebind-test` (plugin test helpers) and `framebind-widgets` (`contrast_ratio`) are additions under rule 12 for this work: recorded in the public-API lists by hand where the regenerated list holds other sessions' names.
- The gallery's 12 `gallery_on_*` functions give way to a start enum the gallery owns (the gallery is not a published crate).
- Rule 94 still names tasks T5 to T7, which the grade A plan dropped on 2026-11-23: its text becomes "older copies are merged when their file is next changed, or on the maintainer's word" (this plan is that word).

## 4. Global constraints

- Pure moves are changes of their own (guideline 61). A merge keeps every behaviour: the tests that pass now pass after, heap pins read the same (a changed pin is measured again and its cause given), and `screenshots/reference/scene-set.txt` stays unchanged unless a task says otherwise.
- The twins' tests read gallery source text (`PageTableTest.kt`, `ControlsFixturesTest.kt`, `HomeStringsTests.swift`, `ControlsStringsTests.swift`, `home_pages_test.dart`): a merge keeps those literals in their files or changes those tests in the same task. A change to what the gallery shows changes the Compose twin in the same task (rule 17).
- The tree is shared: never change another session's uncommitted lines. A merge that needs one is left out of its task and listed.
- Builds and tests in scratch copies with their own target folder (the shared tree does not compile `framebind-widgets` today), one copy at a time per agent, through `.superpowers/sdd/one-at-a-time.sh`.

## 5. Tasks

Plugins:
- **M1** Rule 94 inside single crates: `Announcing`, `HANG_GUARD` and `client_with`'s shared parts into `plugins/https/rust/src/tests/mod.rs`; connectivity's and live-update's bare apps into their `tests/mod.rs`; one `client(host)` in the gallery; gallery tests write HTTPS replies with `platform::ReplyWriter`; demo's wrong `message_limit` comment; `framebind-core/tests/surface/mod.rs`'s comment names no plugin crate.
- **M2** `framebind-test` plugin helpers in one change: `wire_vectors` (sections, `key=value` pairs, one strict hex reader), `assert_channel_contract` and `assert_channel_limit` (on the public `Channel` getters), `install_announcing_native`, `bare`, `deliver_plugins`, `delivered`, `sent_calls`, `assert_no_logging`; then each plugin crate uses them (one task part per crate), and the four crates without a no-logging test gain it.
- **M3** `:host` test fixtures for the Kotlin halves: a shared release-publication check, `WireVectors.sections`, `hexBytes`, `hexText`, `isZeroFilled`, one `MainSourcesTest`; no-logging tests for live-update and demo.
- **M4** One Kotlin reply buffer class in `:host` (the maintainer's yes), used by `:plugin-https` and `:plugin-file-picker`; its docs and `docs/architecture.md` §14 rows (`MIN_BUFFER_BYTES` and the growth) true; the HTTPS measure (`page:https`) noted for the next phone sitting.

Shared helpers:
- **M5** `framebind_widgets::contrast_ratio` (sRGB) and its linear variant, tested against known values (black on white 21:1); the six test copies call them.

Gallery (order from the gallery audit):
- **G1** Pure move: the inline `mod accessibility` of `src/tests/mod.rs` to `src/tests/accessibility/mod.rs`.
- **G2** The Widgets page's control cards: one shared test setup and two table-driven tests (`control_states/tests.rs`).
- **G3** The `Phone` harness's test helpers into `src/tests/support.rs` and `tests/accessibility/mod.rs`, one test file per part.
- **G4** The scene-set test plumbing into `tests/scene_set/mod.rs` (goldens unchanged).
- **G5** One build-counter module (`src/build_counts.rs`, test-only).
- **G6** A start enum owned by the gallery for the lab starts of the Android and desktop crates; the desktop gallery gains the Images screen.
- **G7** Small merges: the plugin cards' newest-call guard, the Lab scene list built once, `body_boxed`, `room_below`/`space`.
- **G8** `result_line` and `count_line_styled` give way to `text(..).name(..).live(..)`; the accessibility tests run; the Title count keeps its name.
- **G9** Home's Soft and Glass trees share their controls; the page frames share helpers (`layout.rs`); `HomeStringsTests.swift` reads where the literals move.
- **G10** `edge_card` in the gallery and `EdgeCard` in the twin's `Ui.kt` for the cards whose rows reach their edges.
- **G11** `TopBar::back` on every pushed page; the twin's `PageBars.kt` follows; the scripts that tap "Back" keep working.
- **G12** One "Top bar" card on the Widgets page; the twin follows.
- **G13** Later, each a task of its own: a public `section` widget and grouped virtual-list pieces in `framebind-widgets` (finding 8), a fixed-size `space(dp)` widget, new fields on `framebind-test`'s found node (28 hand-written lookups).

Recorded, not now:
- A Gradle convention plugin for plugin modules (about 150 lines in five build files; rule 4; plugin authors copy these files today).
- Moving `framebind-core/tests/surface/mod.rs` into `framebind-test`; `Payload::into_tail` once a third decoder needs it.

## 6. Order and parallel work

First wave: M1, G1, M5 (no shared files). Then M2 and G2; M3 and G3; M4 and G4 to G7; then G8 to G12; G13 last. A task waits when its files hold another session's uncommitted lines it must change.

## 7. Execution notes

(Each departure from this plan and its reason.)

- G4: `render_scene` stays in `tests/scene_set/golden/measured.rs`, widened and re-exported, because its lines are another session's uncommitted glass work; the pure move into `tests/scene_set/mod.rs` follows that session's commit.
- M3: the Kotlin hex helpers follow M2's Rust twin (one digit rule, `hexBytes` and `hexField`); `hexText` writes `-` for none everywhere; `:host`'s `allZero` (31 uses), a copy the audit missed, merged into `isZeroFilled`.
- M5: `look-glass`'s test `luminance` stays (it measures a hover step, not a ratio); `on_accent` uses `contrast_ratio`.
- M4: `ReplyBuffer` and `PickReply` stay as internal prefix writers over `:host`'s `ReplyArray` (so both plugins' tests pass unchanged); the shared class is `ReplyArray`, not `ReplyWriter`, because Rust's `platform::ReplyWriter` writes the HTTPS wire format (rules 21, 82), and `ReplyBuffer` is the Kotlin twin of that Rust type; `PickReply.End` gives way to `ReplyArray.End`; the HTTPS measure is owed at the next phone sitting (`docs/status.md`, Measuring).
- G9: the frames are `fixed_bar_page` (a bar above the scroll: the Soft pages and the Glass pushed pages, which had the same shape), `scrolling_title_page` (the Glass tab roots) and `page_scroll` in `layout.rs`; the Lab Soft tree uses `page_scroll` alone, because its caption lines and hairline sit between the bar and the scroll. `page_row(g, page)` has no bool: the Soft tree adds `.subtitle(page.subtitle())`. The Lab Glass tree's `Box<dyn View>` around its content went with the merge; no pin moved.
- G10: `edge_card(lines, rows)` builds its children through a small `Children` type (`EdgeCardParts`), since tuples cannot be joined; that is one more `Vec` when the card is built, and no pin moved.
- G11: the one decision is `layout::page_bar(g, title, pushed)`. Fields and Lab keep passing `pushed`, fixed when the page is made, as before (`is_pushed` reads the navigator when the tree is built, and Lab's navigator can pop while S1's List page is over its root; whether that root is ever built again then was not tested); `lib.rs`'s `top_bar(g, title)` passes `g.is_pushed()` for the nine pages, and the List page's bar takes `page_bar` too (its `on_back` stays; the Compose twin's `ListModelTest` reads `page_bar(g, "List", pushed)`). The Back button keeps its name "Back"; no script taps it by name (they send system Back), so no script changed. `Gallery::back` lost its one caller and went; `Navigation::tab` is test-only now. The twin's `BackBar` already was this bar: its KDoc alone changed. No golden and no pin moved.
- G12: the audit's second "taps" counter (`widgets.rs:160-161`) is the Icons card's, which stays. The merged card in `control_states/top_bar/mod.rs` keeps the header `card_header("Top bar", "standard and large")`, which `ControlsFixturesTest` reads, and counts the four bar buttons in a Caption line under it, as the tab bar card does. Two buttons are named "Search", one on each bar with buttons, as on the page before. The Flutter twin's card was not changed (out of this task); its fixture test still holds.
- G8: the Gestures count (Title type) is `text(..).style(Title).name("Taps").live(Polite)`: `Text` has no unnamed Title that is not a heading, so the name keeps it a label, and a screen reader now reads "Taps, 3 taps" where it read "3 taps". Every other line reads as before (the same role, name, value and live level). Two pins dropped because a box went: `ADD_ONE_OPS` 288 to 264 and `TAB_SWITCH_OPS` 6,058 to 6,048 (a plain box put back around the Home count restores 288 and 6,054). The platform-card pins did not move. The Flutter twin's Top bar card now matches G12's card.
