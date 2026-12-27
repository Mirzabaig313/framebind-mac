# App-builder essentials: what a new or migrating developer needs, checked against the code (inventory)

**Status:** written on 2026-12-11. An inventory for the maintainer's choices, not a plan: nothing in it is built, approved or scheduled. It follows the maintainer's words of 2026-12-11, "we need to provide basic to mid things for new or migrating user to build app on your framework", and the scope set the same day, "Build basic + mid into 0.1.0": every basic and mid capability below that is partial or missing is a candidate for the 0.1.0 build list (section 3), and only advanced rows come after 0.1.0 (section 3.4).

**Evidence base:** the working tree of 2026-12-11 (branch `redesign`, HEAD `10d807f7`, with other sessions' uncommitted work). Read in full: `AGENTS.md`; `docs/public-api/*.txt`; `decisions.md` D-OSS-16 to D-OSS-19, D-PLUGIN-18, D-TEXT-10, D-TEXT-11, D-SEC-01; roadmap §3 and §4.7; the release plan's sections 1 and 6 ([`../plans/2026-12-11-first-public-release.md`](../plans/2026-12-11-first-public-release.md)). Read in part: the sources of `framebind-widgets`, `framebind-core`, `framebind-host`, `framebind-android`, `android/host` (`HostActivity.kt`, the plugin interfaces), `android/gallery`; the guides' headings and the sections cited; `reference/framebind-widgets.md`'s headings; `flutter-parity.md` (sections 1, 5, 6 and the rows cited); `parity-triage.md` (its introduction); `status.md` (milestone 2.5 and the open items); `security.md` ("One wipe for lock, sign-out and the background", "What the framework cannot protect"); the SDK spec [`2026-12-11-framebind-sdk.md`](2026-12-11-framebind-sdk.md) (sections 2.3, 2.5 and 5); the HTTPS plugin plan [`../plans/2026-12-11-https-plugin.md`](../plans/2026-12-11-https-plugin.md) (lane N; its goal, its hardening line and its requests to other lanes); the part K plan's task list and execution notes. Not opened: `framework.md` (cited below for what its own index says it holds). No cargo, Gradle or device run. The names of Flutter, Jetpack Compose, SwiftUI and React Native APIs in section 2 come from general knowledge, not from pages fetched for this document.

**Words used in the tables.**

| Word | Meaning |
| --- | --- |
| **basic** | Nearly every product app needs it in its first version (sign-in, lists, forms, settings, a detail screen, images, networking, storage). |
| **mid** | Many product apps need it by their second or third version, or a whole class of apps needs it (localised apps, media apps, apps with deep links). |
| **advanced** | Some apps need it; it needs a large platform integration or a core primitive no basic or mid row needs. |
| **done** | In the code with tests and reachable through the public API (`docs/public-api/*.txt`, `app!`, `AppConfig`, the Kotlin host). Rule 17 of `AGENTS.md` calls a part "built, not done" until its native comparison is recorded; most rows here have none, and section 3 counts that work per lane. |
| **partial** | Some of it is in the code; the row says what is missing. |
| **missing** | Nothing in the code an app can call. A row whose work runs in a lane already on the 0.1.0 critical path says so. |
| Size | small (1 to 3 tasks), medium (4 to 8), large (9 or more), the roadmap's size where an R-id has one. A task is one agent's change with its review, as in the release plan. |
| Phase | **done**; **0.1.0 running** (a lane already on the release's critical path: the font move, the SDK, the HTTPS plugin, publishing); **0.1.0 build list** (section 3); **after 0.1.0** (advanced). |

## 1. The capabilities, by area

"Parity" cites the row of [`../flutter-parity.md`](../flutter-parity.md) by its Flutter name. "Docs differ" marks a place where a document says something the code does not.

### 1.1 UI and layout

| # | Capability | Level | State | Evidence | How a developer does it today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| U1 | Rows, columns, cards, spacing tokens, alignment, wrapping rows | basic | done | `containers.rs`: `row`, `column`, `card`, `spacer`, `divider`, `Flex::{align, justify, gap, grow, padding, padding_xy, wrap, background, radius, shadow, material}`; `SPACE`, `RADIUS` | `card((title, body)).gap(SPACE.s)`. Trap: a wrapping row with no width stays on one line (`AGENTS.md`, Common traps) | none | done |
| U2 | Own boxes: absolute placement, percentage sizes | basic | done | `framebind-layout`: `LayoutStyle.position`, `Position::Absolute`, `Dimension::Percent`; `BuildCx::bind_layout` | A closure view on `BuildCx` with `LayoutStyle { .., ..LayoutStyle::default() }` (building-an-app §4) | none | done |
| U3 | Safe area and keyboard inset | basic | done | `Flex::safe_area`; `Env.safe_area`, `Env.keyboard_inset`; the host lays out edge to edge (`HostActivity` doc) | `column(..).safe_area()`; read `Env.keyboard_inset` in a binding | none | done |
| U4 | Show or hide a subtree | basic | done | `show_when` (`show_when.rs`). Docs differ: `app-agent-brief.md` §6 lists "a show/hide widget" under "does not exist" | `show_when(cond, make)`, both closures | none | done |
| U5 | Screen scaffold: top bar with back and actions, scrolling body, snackbars | basic | done | `scaffold` (`Scaffold::{top_bar, scroll, offset, overlay, snackbars}`), `top_bar` (`back`, `large`, `subtitle`, `icon_button`, `on_back`). Docs differ: parity `AppBar` says "none (the gallery builds its own row)"; building-an-app §6 lists neither | `scaffold(body).top_bar(top_bar("Notes").back(nav))` | none | done |
| U6 | Dialogs and alerts | basic | done | `dialog` (up to three buttons, `dismissible`, `DialogMotion::{Platform, Island}`) | Built in the screen's root box, outside any scroll view (trap; warning `DialogInScrollView`) | none | done |
| U7 | Snackbar, inline notice, empty state, progress | basic | done | `snackbar_host`, `show_snackbar`, `snackbar(..).button(..)`; `notice` with `NoticeTone::{Info, Danger}`; `empty_state`; `spinner`, `progress_bar` | As listed. `empty_state`'s wrapped lines are left-aligned (row T2) | none | done |
| U8 | Avatars, chips, segmented control, grouped list rows, switch rows | basic | done | `avatar`, `chip`, `chip_row` (`MAX_CHIPS`), `segmented` (`MAX_SEGMENTS`), `list_section`, `list_row`, `switch_row`. Docs differ: `extending.md` §1 and `app-agent-brief.md` §4 tell the developer to build chips, avatars and segmented controls; building-an-app §6 lists none of them; `reference/framebind-widgets.md` lists them | Use them; read the reference, not the guide's table | none | done |
| U9 | A window-level overlay layer (menus, popovers, sheets above everything) | mid | partial | `BuildCx::set_on_top`; a dialog's scrim covers the window (`BuildCx::set_covers_window`, 2026-12-25); the warnings `DialogInScrollView`, `SnackbarUnderDialog`, `DialogOverDialog` (status.md, Framework open items); R-CORE-4 | Place overlays by hand in the screen's root box | medium | 0.1.0 build list |
| U10 | Menus and dropdowns (popup menu, select) | basic | missing | No widget; no menu or list-box role (`Role` has 11 roles); parity `MenuAnchor`, `DropdownButton` Planned; R-CORE-11; waits for U9 | A `dialog` with one button per choice, or a pushed screen of `list_row`s with `end_check` | medium | 0.1.0 build list |
| U11 | Bottom sheet | mid | missing | `MaterialRole::Sheet` is a material token only; no widget; parity `BottomSheet` Planned; waits for U9 | A dialog or a pushed screen | medium | 0.1.0 build list |
| U12 | Custom drawing: arcs, paths, gradients | mid | partial | `Painter::{fill_rect, stroke_rect, line, polyline, shadow, text, measure_text, icon, with_clip}`; no arc, path or gradient (R-CORE-13; parity Arcs, Paths, Gradients Planned) | Rectangles, lines and polylines; a ring or a chart from polylines | large | 0.1.0 build list (cheaper form in section 3.3) |
| U13 | Aspect ratio and responsive breakpoints | mid | partial | `Env.window_size` (`WindowSize`); no aspect-ratio option (R-CORE-14, rank 2.10); no layout builder | Read `Env.window_size` in a binding and choose a layout | small | 0.1.0 build list |

### 1.2 Navigation

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N1 | Screen stack: push, pop, predictive back, transitions | basic | done | `navigator`, `Navigator::{push, pop, depth, can_pop}`, `BuildCx::on_back`; `HostActivity` back callbacks (API 33+) | `nav.push(move \|\| details(id))` | none | done |
| N2 | Bottom tab bar | basic | done | `tab_bar` (`MAX_TABS`, `TabItem::icon`, `on_open`, `hidden`). No tab role (R-CORE-24). Docs differ: roadmap §3 says tabs and a bottom bar are "not possible" | `tab_bar(..).tab(..)` with one navigator per tab | none | done |
| N3 | Tabs that keep their own stacks (nested navigators) | basic | partial | `framebind-gallery/src/tab_form.rs`: "One navigator is alive at a time (nested navigators are not supported), so a tab switch drops the pages pushed on the tab left"; R-CORE-19 (tier 1, rank 1.20) | Rebuild the tab's stack from app state on each switch | medium | 0.1.0 build list |
| N4 | Returning a result; replacing the stack | mid | partial | No `pop(result)` or replace in `Navigator`; parity "Returning a result" Partial ("Pass a `Signal` from the screen below") | Pass a `Signal` down; pop in a loop (`while nav.pop() {}`) | small | 0.1.0 build list |
| N5 | Top tabs with a swipe pager | mid | missing | No pager; parity `TabBar, TabBarView` and `PageView` Planned or Not planned (R-OFF-11) | `segmented` over `show_when` content, no swipe | medium | 0.1.0 build list |
| N6 | Deep links and app links into a screen | mid | missing | `HostActivity` reads no intent data (no `onNewIntent`, no `intent.data`); parity "Deep links" Not planned; R-OFF-17 | None: the app opens on its root | medium (Kotlin half, a manifest check in the Gradle plugin) | 0.1.0 build list |

### 1.3 Lists and grids

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| L1 | Scroll view with the platform's fling | basic | done | `scroll_view` (`horizontal`, `fit`, `extent`, `offset`); `PlatformFlings` (Android's `OverScroller`) | `scroll_view((..))` | none | done |
| L2 | Long lists with fixed row heights, keyed rows | basic | done | `virtual_list(len, row_height, row)`, `VirtualList::{key, offset, extent}` | As named; rows past `MAX_DP / row_height` are cut with a `ListRowsCut` warning | none | done |
| L3 | Variable row heights in a lazy list | basic | built 2026-12-16, measured 2026-12-26 | `VirtualList::measured`; R-CORE-14 | `virtual_list(len, estimate, row).measured()` | none | built for 0.1.0 |
| L4 | Grouped settings lists, swipe actions | basic | done | `list_section`, `list_row` (`chevron`, `value`, `end_check`, `subtitle`), `swipe_row` | As named | none | done |
| L5 | Pull to refresh | basic | built 2026-12-25, measured 2026-12-26 | `refresh`, `ScrollView::refresh`, `VirtualList::refresh`, `VirtualGrid::refresh` | `.refresh(refresh(f).refreshing(g))`, and a refresh button where a keyboard is expected | none | built for 0.1.0 |
| L6 | Grids, lazy and fixed | mid | built 2026-12-25, measured 2026-12-26 | `virtual_grid`, `GridColumns`, `grid` | As named; no spans, no staggered rows | none | built for 0.1.0 |
| L7 | Sticky section headers | mid | built 2026-12-26, measured 2026-12-26 | `VirtualList::sticky_rows` | A row for each header in the list, named by `sticky_rows` | none | built for 0.1.0 |
| L8 | Scroll control and scroll events (jump, animate, phase) | mid | built 2026-12-14, not measured | `ScrollHandle`, `on_phase` with `ScrollPhase`; `ScrollView::offset` | `h.jump_to_row(i)`, `h.animate_to(dp)` | none | built for 0.1.0 |

### 1.4 Forms, input and validation

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | Text field: single and multi-line, keyboard kinds, Enter actions, placeholder | basic | done | `text_field` (`kind`, `capitalize`, `multiline`, `placeholder`, `on_change`, `on_enter`); `InputKind`, `EnterAction` | As named | none | done |
| F2 | Error text, disabled, read-only, focus handle | basic | done | `TextField::{error, enabled, read_only, focus_handle}`. Docs differ: roadmap §3 lists a read-only field as a gap | As named | none | done |
| F3 | Password field, masked and wiped | basic | done | `secret_field`, `reveal_label`, `allow_copy`; `InputKind::holds_secret` | As named | none | done |
| F4 | Search field | basic | done | `search_field` (`clear_label`, `focus_handle`, `on_change`) | As named | none | done |
| F5 | Switch | basic | done | `switch`, `switch_row`; `Role::Switch` | As named | none | done |
| F6 | Checkbox | basic | partial | `ToggleShape::Checkbox` (`controls.rs`) makes a look draw the switch as a box (`switch.rs`), still announced as `Role::Switch`; no checkbox widget, no checkbox role | A switch, or a `list_row` with `end_check` | small | 0.1.0 build list |
| F7 | Radio group (one of several) | basic | partial | `ListRow::selected(f)` tints a row and draws a check at its end (`end_check`, on by default), which gives a single-choice list; `segmented` for two to `MAX_SEGMENTS`; no radio widget, no radio role (R-CORE-24) | As named; announced as rows, not radio buttons | small | 0.1.0 build list |
| F8 | Select or dropdown field | basic | missing | No widget (R-CORE-11); waits for U9 | A pushed choice screen | medium (with U10) | 0.1.0 build list |
| F9 | Slider | mid | missing | No widget; no numeric range in `Semantics` (R-CORE-22, R-CORE-10) | A canvas widget with pan (`extending.md` §4), with the wrong role | medium | 0.1.0 build list |
| F10 | Date and time pickers | mid | missing | Parity Planned (R-OFF-6, medium); locale formats missing (G4) | None | medium (cheaper form in section 3.3) | 0.1.0 build list |
| F11 | Form validation | mid | partial | Parity `TextFormField, Form` Partial: "No validator or form API: the app validates and sets the message" | Memos over the buffers, set `TextField::error`, gate the submit button with `Button::enabled` | small (a cookbook recipe) | 0.1.0 build list (docs) |
| F12 | Input filters and length limits | mid | partial | `EditBuffer::with_max_len`, `DEFAULT_MAX_LEN_BYTES`; no edit filter (R-CORE-9) | Fix the text in `on_change` | small | 0.1.0 build list |
| F13 | Hardware keyboard: focus order, shortcuts, keys for a custom widget | mid | partial | `BuildCx::on_shortcut`, `set_focus_group`, `Key`, `KeyEvent`; arrow keys move the focus; a focused widget claiming keys is R-CORE-10 | Shortcuts only | medium | 0.1.0 build list |
| F14 | Autofill from a password manager into the app's fields | mid | missing | `HostView.onProvideAutofillVirtualStructure` is empty on purpose; R-APP-5 (tier 3, opt-in per field) | None | small (host API) | 0.1.0 build list or a recorded exception (decision 6) |

### 1.5 Text and fonts

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | Text by role, weight, colour, line count | basic | done | `text`, `caption`, `Text::{style, color, max_lines, live}`; `TypeRole`, `TypeScale`; `TextStyle` | As named. Ellipsis at `max_lines`: unchecked | none | done |
| T2 | Text alignment (centre, end) | basic | missing | No alignment in `Text` or `TextStyle`; status.md, Framework open items: "`framebind-core` has no text alignment" (`empty_state`'s lines); R-CORE-29 (tier 1, small) | Centre a one-line text's box; wrapped lines start at the start | small | 0.1.0 build list |
| T3 | Emoji, CJK and fallback fonts; font scale and bold text | basic | done | `FontCollection` fallback, COLR glyphs; `App::set_font_scale`, `set_font_weight_adjustment` | Automatic | none | done |
| T4 | The app's own font (bundled family) | basic | missing | `AppConfig` has no font field; the host builds the `TextPainter`; `app-agent-brief.md` §6: "system fonts only"; parity "Bundled fonts" Planned (R-CORE-16, rank 2.26) | System fonts only | medium (after the font move) | 0.1.0 build list |
| T5 | Rich text: spans, italic, underline, inline links | mid | missing | `TextStyle` holds `px`, `weight`, `line_height`, `max_lines`, `sensitive`, `editable` only; parity "Rich text" Not planned (R-CORE-16) | A `row` with `wrap` of several `text`s (breaks between words only) | large (cheaper form in section 3.3) | 0.1.0 build list |
| T6 | Selectable static text | mid | missing | Parity `SelectableText` Not planned (tier 3) | A copy button calling `clipboard_copy` | medium | 0.1.0 build list |

### 1.6 Images and icons

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| I1 | Icons: a bundled set and the app's own vector icons | basic | done | 52 Lucide icons in `icons::ALL` (`icons/mod.rs`); `IconData::new` from SVG path data. Docs differ: building-an-app §6 says "`icons::ALL` lists all 40" | `icon(icons::STAR)` | none | done |
| I2 | Images from assets, files and memory (PNG, JPEG, WebP), cached, with rounded corners | basic | missing | No image element or texture primitive for apps (`TextureUpload` serves the glyph atlases); `Role::Image` exists; R-CORE-12 (tier 1, rank 1.15, large; D-RENDER-11 names the platform's decoders) | Single-colour vector art through `IconData` | large (cheaper form in section 3.3) | 0.1.0 build list |
| I3 | Network images | basic | missing | Waits for I2 and the HTTPS plugin (R-OFF-5) | None | small after both | 0.1.0 build list |
| I4 | Multi-colour vector illustrations | mid | partial | `IconData` is one colour; parity "Vector graphics" Partial | Layered icons in one box, one colour each | medium | 0.1.0 build list |

### 1.7 Theming, dark mode, looks

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H1 | Dark mode: the system's and an in-app override | basic | done | `Env.system_dark`, `Env.dark_override`, `App::set_system_dark` | Bind colours through `theme_source(cx)` | none | done |
| H2 | Looks, accent colour, density, contrast, reduce transparency | basic | done | `Look`, `Accent`, `set_look`, `DEFAULT_LOOK`, `SOFT`; `framebind-look-glass` (`GLASS`); `LookInput.{increase_contrast, reduce_transparency, power_saving}` | `set_look(..)` with a `Look` (for example `SOFT`) and `Look::with_accent` | none | done |
| H3 | Brand theme: own colour roles, type scale, radius; per-widget overrides | mid | partial | `Theme::new`, `Colors::with_role`, `TypeScale::new`, `Radius::new` (`const fn`), `Look::with_adjust`; no per-widget override (R-CORE-15, rank 2.18) | A `Look` with an adjust function | medium | 0.1.0 build list |
| H4 | Dynamic colour (the wallpaper's palette) | mid | missing | Parity "Dynamic colour" Not planned (R-OFF-19) | None | small (Kotlin half) | 0.1.0 build list |

### 1.8 Animation

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | Springs, tweens, tickers, timers, easing | basic | done | `spring`, `tween`, `ticker`, `Ticker::{sleep, sleep_until}`, `after`, `Animated`, `Easing`, `SpringConfig` | As named | none | done |
| M2 | Translate and scale | basic | done | `Transform::{translate, scale, scale_about, then_translate}`, `BuildCx::bind_transform` | As named | none | done |
| M3 | Reduce motion | basic | done | `Env.reduce_motion`, `system_reduce_motion`, `reduce_motion_override`; the dialog and navigator follow it | Read it in the app's own motion | none | done |
| M4 | Rotation | mid | missing | `Transform` has no rotation (`app-agent-brief.md` §6); R-CORE-13 | None | medium | 0.1.0 build list |
| M5 | Implicit helpers: animated show and hide, cross-fade, animated size | mid | missing | Parity "Implicit animations" Partial, "Switch animations" Not planned (R-OFF-13, small) | A `tween` bound to a transform or a colour | small | 0.1.0 build list |

### 1.9 State and data flow

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | Reactive state: signals, memos, effects, scopes | basic | done | `signal`, `memo`, `effect`, `create_scope`, `on_cleanup`, `untrack` | building-an-app §3 | none | done |
| S2 | App-wide state | basic | done | Signals passed down; `app_local` (rule 92) | building-an-app §3, `extending.md` §3.9 | none | done |
| S3 | Slow work off the UI thread, result on the UI thread | basic | done | `spawn`, `ui_channel`, `UiSender` (part C, built; its native comparison open); no async runtime, by design | `extending.md` §8.3 | none | done |
| S4 | Platform calls with cancel and per-plugin threads | basic | done | `Channel`, `BlockingChannel`, `CancelToken`; Kotlin `Plugin.concurrency`, `runsOnMain`, `onCancel` (part B) | writing-a-plugin.md | none | done |
| S5 | Context values a subtree inherits | mid | partial | `app_local` per app; no subtree-scoped values (R-CORE-9, rank 2.28, "decide first") | Pass values down | small (after the decision) | 0.1.0 build list |
| S6 | State kept through activity recreation and process death | mid | missing | `HostActivity.onSaveInstanceState` saves only `graphicsFailed`; listed `configChanges` keep the activity, any other change recreates it and loses the app's state (parity "Surviving configuration changes" Partial; R-CORE-7, large) | Keep state in files the app writes itself | large (cheaper form in section 3.3) | 0.1.0 build list |

### 1.10 Localisation and right-to-left

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1 | The device locale, and its changes, in `Env` | basic | missing | `Env` has no locale field; R-CORE-26 (rank 2.11, small); `extending.md` §7.3 is a worked plugin that reads the user's language | The `extending.md` §7.3 plugin, copied into the app | small (Kotlin half) | 0.1.0 build list |
| G2 | Built-in strings in the user's language | basic | missing | English built-in strings ("Loading" and others); R-CORE-17 (medium); some widgets take a label option (`reveal_label`, `clear_label`, `Spinner::label`) | Pass a label where the widget takes one | medium | 0.1.0 build list |
| G3 | Message catalogues and plurals | mid | missing | Parity Not planned (R-OFF-15) | An ordinary Rust crate in the app (unchecked with this framework) | medium | 0.1.0 build list |
| G4 | Date, number and currency formats | mid | missing | Parity Not planned (R-OFF-15) | Rust formatting by hand | small (cheaper form: the platform's formats through a plugin) | 0.1.0 build list |
| G5 | Right-to-left: bidirectional text and mirrored layout | mid | partial | The layout API names `Edges.start`, `Edges.end`, `Offsets.start`, `Offsets.end` (R-CORE-18 part 1, done); no bidi, no mirroring (R-CORE-18, rank 2.9, large); `swipe_row` doc: left to right only | None | large (cheaper form in section 3.3) | 0.1.0 build list |

### 1.11 Accessibility

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | Screen-reader tree, labels, live regions, announcements | basic | done | `Semantics`, `LiveRegion`, `announce`, `Urgency`; TalkBack through the patched AccessKit adapter | building-an-app §15 | none | done |
| A2 | Roles for standard controls (checkbox, radio, tab, slider, menu) | basic | partial | `Role` has 11 roles (`Group`, `Label`, `Heading`, `Button`, `Switch`, `Image`, `ScrollView`, `List`, `ListItem`, `Dialog`, `ProgressIndicator`); R-CORE-24 (tier 1, rank 1.2) | Controls built today are announced with the nearest role | small | 0.1.0 build list |
| A3 | Font scale, bold text, contrast, reduce motion | basic | done | `Env.font_scale`, `increase_contrast`, `reduce_motion`; component contract rule 13 | Automatic in the built-in widgets | none | done |
| A4 | Numeric ranges, adjustable controls, merged semantics | mid | missing | R-CORE-10 (rank 1.5) | None | medium | 0.1.0 build list |
| A5 | Automated accessibility checks (targets, labels, contrast) | mid | partial | `framebind-test` finders over the accessibility tree (`Finder::label`), `TestApp::shows`; no guideline checker (R-DX-1) | Assert labels and roles in tests | medium | 0.1.0 build list |

### 1.12 App lifecycle

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | Foreground and background | basic | partial | `Env.foreground` (one flag; parity "App lifecycle" Partial: "no inactive or detached states"); plugins get `onForeground` | Read `Env.foreground` in an effect | small | 0.1.0 build list |
| P2 | Rotation, resize, split screen without losing state | basic | partial | The listed `configChanges` keep the activity (D-ANDROID-04); others recreate it (S6) | Keep the template's `configChanges` | (with S6) | 0.1.0 build list |
| P3 | Window size for adaptive layouts | basic | done | `Env.window_size`, `Env.density`, `Env.scale` | Read in a binding | none | done |

### 1.13 Storage

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D1 | App directories (files, cache) | basic | missing | No host value or plugin; parity "App directories" Not planned; R-OFF-4 (tier 1, rank 1.9, small) | An app-local plugin that returns `Context.getFilesDir()` | small | 0.1.0 build list |
| D2 | Files | basic | partial | `std::fs` works once a folder is known (parity "Files" Not applicable) | `std::fs` under the folder from D1 | (with D1) | 0.1.0 build list |
| D3 | Key-value settings | basic | missing | Parity "Key-value storage" Not planned (R-OFF-4, rank 2.29) | A file the app writes | small (after D1) | 0.1.0 build list |
| D4 | Secure storage (secrets under a Keystore key) | basic | missing | R-OFF-1 (tier 1, rank 1.24, large, with biometrics); parity Planned | None that is safe; see section 4 | large (cheaper form in section 3.3) | 0.1.0 build list |
| D5 | A database | mid | missing | No framework database; parity has no Done row for one | A Rust database crate in the app (whether an SQLite build through the NDK links with `-Wl,--no-undefined`: unchecked) | large for a framework layer (cheaper form in section 3.3) | 0.1.0 build list (docs form) |

### 1.14 Networking

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W1 | HTTPS requests, cancellable, nothing logged | basic | missing | D-PLUGIN-18: `framebind-plugin-https` in 0.1.0, planned as lane N ([`../plans/2026-12-11-https-plugin.md`](../plans/2026-12-11-https-plugin.md)); `plugins/` holds `demo` and `live-update` only on 2026-12-11. Docs differ: parity "HTTP client" says Not planned, "belongs to the app" | A Rust client on a `spawn` thread (system trust roots: unchecked) or an app-local plugin | medium | 0.1.0 running |
| W2 | JSON | basic | done | Not the framework's: `serde` and `serde_json` from crates.io (the first-party app uses them) | As in any Rust program | none | done |
| W3 | Connectivity state | mid | missing | Parity Not planned; R-OFF-9 (rank 1.25, small) | None | small (Kotlin half) | 0.1.0 build list |
| W4 | Certificate pinning | mid | missing | Parity "Secure storage, certificate pinning" Planned; lane N leaves the platform's trust alone (its test `the_platform_trust_is_left_alone`) and requires a network security config of the app | The app's network security config XML, which can pin (Android's own feature) | small (a recipe) | 0.1.0 build list (docs form) |
| W5 | WebSockets and streamed responses | mid | missing | Nothing in the code; lane N reads a whole reply into one buffer capped at `MAX_BODY_BYTES` (32 MiB), so no streaming | A Rust client on its own thread with a `ui_channel` | medium | 0.1.0 build list |

### 1.15 Platform services

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| X1 | Open a URL in the browser | basic | missing | Parity "Open URLs" Planned (R-OFF-2, rank 1.26, small) | An app-local plugin (`PluginHost.startForResult` or `activity.startActivity`) | small (Kotlin half) | 0.1.0 build list |
| X2 | Share sheet (text first) | basic | missing | Parity "Share" Planned (R-OFF-2) | An app-local plugin | small (Kotlin half) | 0.1.0 build list |
| X3 | Clipboard, with the sensitive clear | basic | done | `clipboard_copy(text, sensitive)`, `clipboard_paste`, `clipboard_cut`; 60 s `ClearClipboard`; `ClipClearReceiver` in the background (D-SEC-13) | As named | none | done |
| X4 | Haptics | basic | partial | `HostActivity.refuseClipboard` buzzes on a refused paste only; no app API; parity "Haptics" Partial; R-OFF-10 | None | small | 0.1.0 build list |
| X5 | Runtime permissions | basic | partial | `PluginHost.requestPermission` for plugin authors; `permission.*` keys in `framebind-app.properties`, checked by the Gradle plugin against the merged manifest; no app-facing plugin (R-OFF-3) | Inside the app's own plugin | small | 0.1.0 build list |
| X6 | Device and app info (version, model, OS level) | basic | missing | R-OFF-14 (rank 1.32, small) | An app-local plugin | small | 0.1.0 build list |
| X7 | Local notifications | mid | partial | `plugins/live-update` posts promoted progress notifications only; it is not in D-OSS-18's published set, so a 0.1.0 developer cannot add it from a registry; general notifications R-OFF-3 | Copy the plugin's pattern into an app-local plugin | medium | 0.1.0 build list |
| X8 | Push notifications | mid | missing | Parity Not planned (R-OFF-21); needs a vendor SDK (Firebase on most phones) | An app-local plugin around the vendor SDK (`writing-a-plugin.md` §7.7 wraps a Maven library) | medium (cheaper form in section 3.3) | 0.1.0 build list (docs form) |
| X9 | Photo pick (the system photo picker) | mid | missing | R-OFF-3 (rank 2.30); `PluginHost.startForResult` exists; showing the picture waits for I2 | None useful without I2 | small after I2 | 0.1.0 build list |
| X10 | File pick (the system's document picker) | mid | missing | Parity Not planned (R-OFF-4) | An app-local plugin | small | 0.1.0 build list |
| X11 | Photo or video through the system camera app | mid | missing | R-OFF-3; waits for I2 to show the result | None useful without I2 | small after I2 | 0.1.0 build list |
| X12 | Media playback (audio, video) | mid | missing | No native views (`extending.md` §9: "Not supported"); parity "Video player" Planned (R-OFF-8, R-PKG-8 large) | Hand the file to another app through a plugin | large (cheaper form in section 3.3) | 0.1.0 build list (cheaper form) |
| X13 | Web content and embedded native views | mid | missing | `extending.md` §9; R-PKG-8 and R-OFF-22 (rank 2.34, 2.35, large) | Open the page in the browser (X1) | large (cheaper form in section 3.3) | 0.1.0 build list (cheaper form) |
| X14 | Work that runs while the app is closed | mid | missing | Rust threads run only while the app runs; R-CORE-32 headless entry (tier 3, large) | None | large (cheaper form in section 3.3) | 0.1.0 build list (cheaper form) |
| X15 | Biometric prompt to unlock a secret | mid | missing | R-OFF-1 with D4 | None | medium (with D4) | 0.1.0 build list |

### 1.16 Observability

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| O1 | Logging, under the rule that user text is never logged | basic | partial | `warn(kind: &'static str, count)` reaches logcat under the tag `Framebind` as a fixed kind and a count (`warnings/mod.rs`); D-SEC-01; on Android stderr goes nowhere, so `eprintln!` is lost (`warnings/mod.rs` doc); no free-form app log (parity "Logging" Not planned, decided) | `warn("SyncFailed", 1)`; anything richer is the app's own choice and its own rule 7 | small (decision 4) | 0.1.0 build list |
| O2 | Crash and error hooks, a failure screen | mid | partial | The panic hook prints the file and line only (`framebind-host/src/panic_hook`); JNI entries are `guarded` (a panic becomes a fallback and an error kind); `App::frame` re-raises a handler's panic after the frame; no app error hook and no failure screen (R-CORE-7, O-I3) | Read logcat's `panic_at=` line | medium (part of R-CORE-7) | 0.1.0 build list |

### 1.17 Testing

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q1 | Widget and screen tests without a device | basic | done | `framebind-test`: `TestApp`, finders, taps, drags, long presses, wheel steps, a fake clock. Docs differ: parity "Widget tests" says "No shared public test library or finders" | testing.md | none | done |
| Q2 | Plugin tests: Rust half and Kotlin half | basic | done | `TestNative`, `TestApp::with_native`; `:host` `testFixtures`, `PluginTesting`, `TestPluginHost` (R-PKG-5 open: main-looper posts) | writing-a-plugin.md §8 | none | done |
| Q3 | "Nothing at rest" and allocation checks | mid | done | `assert_at_rest`, `assert_steady`, `heap`, `free_spy` | testing.md §5 | none | done |
| Q4 | Golden image tests | mid | missing | R-DX-2 (rank 2.14); the reference renderer's hashes in `screenshots/reference/` serve the framework's scene set only | None for apps | medium | 0.1.0 build list |
| Q5 | Integration tests on a device | mid | missing | R-DX-6 (rank 2.36) | None | medium | 0.1.0 build list |

### 1.18 Build, environments and release

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 | Create a new app in one step | basic | missing | SDK spec `framebind create`; `crates/framebind-cli/src/main.rs` holds 5 lines, untracked, on 2026-12-11 | building-an-app §1, by hand | medium | 0.1.0 running |
| R2 | Build and run, debug and release | basic | partial | `scripts/build-android.sh debug\|release [--app <folder>]`; the Gradle plugin `dev.framebind.app`; `framebind build`, `run` in lane S | The script, from the framework's tree | (lane S) | 0.1.0 running |
| R3 | Add a Rust package or a plugin | basic | partial | By hand: `Cargo.toml`, the `plugin.*` keys of `framebind-app.properties`, the Gradle module and `MainActivity`'s plugin list; `framebind add` in lane S (local plugins only in the SDK spec §5; lane N's plan asks lane S for a second form for a published framework plugin) | building-an-app §1.4 | (lane S) | 0.1.0 running |
| R4 | Environments (dev, staging, production values) | mid | missing | Parity "Flavours" Not planned | Cargo features and Gradle build types by hand (whether the Gradle plugin handles product flavours: unchecked) | small | 0.1.0 build list |
| R5 | Store release: own signing key, App Bundle, version code | basic | partial | The template signs release builds with the debug key, with a comment that a store build needs the developer's own signing (SDK spec §2.5; R-APP-4); the gallery's comment: "Store signing is Milestone 4."; the plugin's permission check runs for bundles too (`framebind-app.properties` comment), not exercised by any recorded run (unchecked) | Standard AGP `signingConfigs` and `bundleRelease` in the app's Gradle file | small | 0.1.0 build list |
| R6 | App icon, launch colour | basic | partial | The template's `res/`; `AppConfig::with_page_colors` paints the window before the first frame; adaptive icon: unchecked | Android resources by hand | small (docs) | 0.1.0 build list |

### 1.19 Developer tools

| # | Capability | Level | State | Evidence | How today, or the gap | Size | Phase |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Y1 | `framebind doctor`, `create`, `build`, `run`, `add` | basic | missing | Lane S, D-OSS-19 (macOS, Linux and Windows; the SDK spec §5 still lists Windows as later: docs differ) | README toolchain section | medium | 0.1.0 running |
| Y2 | Fast restart (then hot reload) | mid | missing | R-DX-4 (rank 2.6, medium); hot reload is a spike (tier 3) | Rebuild and reinstall | medium | 0.1.0 build list (fast restart only) |
| Y3 | Inspector: element tree, layout bounds | mid | missing | Parity "Widget inspector" Not planned; R-DX-3 | `App::accessibility_tree` and `App::layout_of` in a test | medium (cheaper form in section 3.3) | 0.1.0 build list |
| Y4 | Frame timing and profiling | mid | partial | The `frames=` statistics line, `Env.frame_stats`, the frame report through `debug.framebind.renderer`; [`../guides/renderer-numbers.md`](../guides/renderer-numbers.md); `scripts/measure.sh` and `compare.sh` are the framework's own scripts | logcat lines | small (a guide) | 0.1.0 build list |
| Y5 | A debugger on the device | mid | partial | Not documented; parity "Debugger" Not planned (R-OSS-7 names a guide) | Android Studio's native debugger on the `.so` (unchecked) | small (a guide) | 0.1.0 build list |

### 1.20 Advanced (after 0.1.0)

| # | Capability | Level | State | Evidence | Size |
| --- | --- | --- | --- | --- | --- |
| V1 | Maps | advanced | missing | Needs embedded native views (R-PKG-8); parity Planned (R-OFF-22) | large |
| V2 | In-app purchases and subscriptions (Play Billing) | advanced | missing | Parity "In-app purchase" Planned; a Maven library through a plugin (`writing-a-plugin.md` §7.7) | medium |
| V3 | Push at scale: topics, rich notifications, delivery receipts | advanced | missing | After X8 | medium |
| V4 | Background and foreground-service location | advanced | missing | Needs the headless entry (R-CORE-32) for work while closed | large |
| V5 | Bluetooth LE and NFC | advanced | missing | Nothing in the code; a plugin each | medium each |
| V6 | Biometrics beyond the Keystore: passkeys, StrongBox and key attestation | advanced | missing | After D4 and X15 | medium |
| V7 | Home-screen widgets and quick-settings tiles | advanced | missing | Drawn by the launcher, so a Kotlin-only surface (Glance or `RemoteViews`); no Framebind rendering there | medium |
| V8 | Wear OS and Android Auto surfaces | advanced | missing | Other hosts and templates | large |
| V9 | Multi-window, foldables, large-screen layouts | advanced | partial | `Env.window_size` and the resize path; no display features or hinge (parity "Foldables" Not planned) | medium |
| V10 | In-app camera preview, video capture and editing | advanced | missing | Needs external textures or native views (R-CORE-12 part, R-PKG-8) | large |
| V11 | On-device machine learning | advanced | missing | Rust crates or a platform library through a plugin; no framework part | medium |
| V12 | Accessibility audits beyond tests: a semantics debugger, contrast reports per screen | advanced | partial | `framebind-test` finders; `scripts/ax-compare.ts` compares the gallery's tree with the SwiftUI twin's on a Mac | medium |
| V13 | Performance tooling: a timeline, a memory view | advanced | partial | Y4; `scripts/lab-energy*.ts` and `first-frame-trace.ts` read Perfetto traces for the framework's own measures | large |
| V14 | App size and start-up tooling | advanced | partial | Release size measured by hand (`framework.md`); `scripts/live-update-size.ts` for one plugin; start-up is a recorded gap of low priority (`AGENTS.md`) | medium |
| V15 | Shared-element transitions, Lottie or Rive, animated images | advanced | missing | Parity `Hero`, "Lottie and Rive", "Animated images" Not planned | large |
| V16 | Blur, colour filters, group opacity, app shaders | advanced | partial | Glass tokens paint their opaque fallback (`framebind-look-glass`); R-CORE-27 | large |
| V17 | Multi-touch (pinch, rotate), drag and drop, reorderable lists | advanced | missing | R-CORE-20, R-OFF-11 | medium each |
| V18 | The app as an autofill provider | advanced | missing | R-OFF-23 (rank 2.8) | large |
| V19 | Embedding in an existing native app (add-to-app) | advanced | missing | R-CORE-28 | large |
| V20 | Sign-in providers (Google, passkeys through Credential Manager) | advanced | missing | Parity "Sign-in" Not planned | medium |
| V21 | Crash and analytics services | advanced | missing | After O2's hook; each service is a vendor SDK | small each |

### 1.21 Counts

Counted from the tables above on 2026-12-11 (the "Level" and "State" columns of sections 1.1 to 1.20, by a `grep` of the rows).

| | done | partial | missing | all |
| --- | --- | --- | --- | --- |
| basic | 37 | 14 | 19 | 70 |
| mid | 1 | 18 | 33 | 52 |
| advanced | 0 | 5 | 16 | 21 |
| all | 38 | 37 | 68 | 143 |

Of the 84 basic and mid rows not done, 5 run in lanes already on the critical path (W1, R1, R2, R3, Y1); the other 79 are the 0.1.0 build list.

## 2. Migration aids

### 2.1 What exists

| Aid | State | Where |
| --- | --- | --- |
| The app guide | Exists; its widget table (§6) names none of 15 exported widget functions (`tab_bar`, `top_bar`, `scaffold`, `search_field`, `segmented`, `chip`, `chip_row`, `switch`, `switch_row`, `avatar`, `list_section`, `notice`, `empty_state`, `show_when`, `labelled`) and says 40 icons | [`../guides/building-an-app.md`](../guides/building-an-app.md) |
| Building what is missing | Exists; its §1 table sends developers to build chips, avatars and segmented controls, which exist | [`../guides/extending.md`](../guides/extending.md) |
| Plugin and test guides | Exist | `writing-a-plugin.md`, `testing.md` |
| The agent brief | Exists; its §6 says chips and segmented controls, a show/hide widget, a create tool and crates.io releases do not exist, and §7 lists `button.enabled(..)` as an invented API (`Button::enabled` exists) | [`../guides/app-agent-brief.md`](../guides/app-agent-brief.md) |
| Per-crate reference | Exists and current for the widgets | `docs/reference/` |
| Samples | The gallery (a widget demo, not a product app) and `examples/widget-pack` (an outside author's widgets and plugin wrapper); the template's counter (lane S) | `crates/framebind-gallery`, `examples/widget-pack` |
| The same screens in other frameworks | The Compose, Flutter and SwiftUI twins build the gallery's pages (Home, List, Fields, Feed, Sheets, Transition and others) in each framework; they read as side-by-side translations. Whether `benchmarks/` is in the public tree: unchecked (the release plan's scrub list does not name it) | `benchmarks/android-compose`, `android-flutter`, `apple-swiftui` |
| A comparison with Flutter and React Native | Exists, for numbers and architecture, not for code | [`../framework.md`](../framework.md) |
| Study chapters | Ten chapters, ignored by git and outside the public set (D-OSS-18) | `learning/` |
| A guide per source framework (Flutter, Compose, React Native, SwiftUI) | Missing | |
| A concept and widget map | Missing | |
| A cookbook of common tasks | Missing (recipes are spread through the guides) | |
| Product-shaped sample apps | Missing | |

### 2.2 A starting map of concepts

A seed for the widget map of 2.3, written from general knowledge of the other frameworks and from this framework's public API. Each Framebind name is in `docs/public-api/`.

| Concept | Flutter | Jetpack Compose | SwiftUI | React Native | Framebind |
| --- | --- | --- | --- | --- | --- |
| A piece of UI | `Widget.build` | `@Composable` function | `View.body` | function component | `View::build`, run once; closures bind to signals |
| Local state | `StatefulWidget`, `setState` | `remember { mutableStateOf() }` | `@State` | `useState` | `signal`, read inside a binding closure |
| Derived state | getters, `ValueListenableBuilder` | `derivedStateOf` | computed properties | `useMemo` | `memo` |
| Side effect | `initState`, listeners | `LaunchedEffect`, `DisposableEffect` | `.onAppear`, `.task` | `useEffect` | `effect`, `on_cleanup` |
| App-wide state | `InheritedWidget`, `Provider` | `CompositionLocal`, a ViewModel | `@Environment`, `@Observable` | context, Redux | signals passed down, `app_local` |
| Async result | `FutureBuilder` | coroutine into state | `.task` with `async` | `fetch` then `setState` | `spawn` or `ui_channel` into a signal |
| Column, row, stack | `Column`, `Row`, `Stack` | `Column`, `Row`, `Box` | `VStack`, `HStack`, `ZStack` | `View` with flexbox | `column`, `row`, a box with `Position::Absolute` |
| Padding, spacing | `Padding`, `SizedBox` | `Modifier.padding`, `Spacer` | `.padding`, `Spacer` | `style` | `Flex::padding`, `Flex::gap`, `spacer` |
| Long list | `ListView.builder` | `LazyColumn` | `List`, `LazyVStack` | `FlatList` | `virtual_list` (rows of one height, or `measured`) |
| Settings list | `ListTile` | `ListItem` | `Form`, `Section` | rows by hand | `list_section`, `list_row`, `switch_row` |
| Screen stack | `Navigator.push` | `NavHost`, `navController.navigate` | `NavigationStack` | React Navigation stack | `navigator`, `Navigator::push`, `pop` |
| Bottom tabs | `NavigationBar` | `NavigationBar` | `TabView` | bottom tab navigator | `tab_bar` |
| Screen frame | `Scaffold`, `AppBar` | `Scaffold`, `TopAppBar` | `.navigationTitle`, toolbar | header options | `scaffold`, `top_bar` |
| Button | `FilledButton`, `TextButton` | `Button`, `TextButton` | `Button` | `Pressable` | `button` with `ButtonVariant` |
| Text input | `TextField` | `TextField` | `TextField`, `SecureField` | `TextInput` | `text_field`, `secret_field` |
| Dialog | `showDialog`, `AlertDialog` | `AlertDialog` | `.alert` | `Alert.alert` | `dialog(open, title, body)` |
| Toast or snackbar | `ScaffoldMessenger` | `SnackbarHost` | none built in | none built in | `snackbar_host`, `show_snackbar` |
| Theme | `ThemeData`, `Theme.of` | `MaterialTheme` | environment, `.tint` | a styles object | `Look`, `set_look`, `theme_source`, `ColorRole` |
| Dark mode | `MediaQuery.platformBrightness` | `isSystemInDarkTheme()` | `colorScheme` | `useColorScheme` | `Env.system_dark`, `Env.dark_override` |
| Animation | `AnimationController`, `Tween` | `animate*AsState`, `Animatable` | `withAnimation` | `Animated`, Reanimated | `spring`, `tween`, `ticker`, `Animated` |
| Custom drawing | `CustomPainter` | `Canvas` | `Canvas`, `Shape` | Skia or SVG libraries | `BuildCx::canvas`, `Painter` |
| Accessibility | `Semantics` | `Modifier.semantics` | accessibility modifiers | `accessibilityLabel` | `Semantics`, `BuildCx::bind_semantics`, `announce` |
| Platform call | `MethodChannel`, Pigeon | direct Kotlin | direct Swift | native modules | a plugin: `Channel` plus a Kotlin class |
| Widget test | `testWidgets`, `find` | `createComposeRule` | `XCTest`, ViewInspector | Testing Library | `framebind_test::TestApp`, `Finder` |
| Project setup | `flutter create`, `flutter doctor` | Android Studio template | Xcode template | `npx create-expo-app` | `framebind create`, `framebind doctor` (lane S) |

The differences a migrating developer hits first, for the guides: a view builds once (no rebuild on state change, so a value read outside a closure is frozen); paint callbacks only read; no frame is drawn at rest; no async runtime; secrets are a kind of input, not a flag; platform code is a plugin with a fixed message size and a sensitive flag on both halves.

### 2.3 Recommended for 0.1.0

The smallest set that makes 0.1.0 usable for a migrating developer. All of it is documentation and sample code; the samples wait for the lanes they show.

| Aid | Content | Waits for | Docs only |
| --- | --- | --- | --- |
| M-A. Accuracy fixes | building-an-app §6 brought up to every exported widget and 52 icons; `extending.md` §1 and `app-agent-brief.md` §4, §6 and §7 corrected against the code; the parity rows `AppBar`, "Widget tests" and "HTTP client", and roadmap §3's rows, marked stale or corrected | nothing (release lane H already owns the public docs pass) | yes, and cheap: part of lane H |
| M-B. Concept and widget map | Section 2.2 as a public page, one row per concept and per widget, with the Framebind name linked to the reference | nothing | yes |
| M-C. From Flutter | One guide: the map's Flutter column in prose, the build-once model against `build()` rebuilds, `setState` to signals, `ListView.builder` to `virtual_list`, `MethodChannel` to a plugin, `flutter test` to `framebind-test`; the Flutter twin's pages as worked translations | M-B | yes |
| M-D. From Jetpack Compose | The same for Compose: recomposition against build once, `remember` to `signal`, `LazyColumn`, `NavHost`, `MaterialTheme` to `Look`; how a Kotlin developer writes a plugin's Kotlin half; the Compose twin as worked translations | M-B | yes |
| M-E. Cookbook | Short recipes, each compiled in a scratch crate: a sign-in form with validation; a list loaded from the network with loading, empty and error states; a detail screen pushed with an id; settings with switches stored on disk; a confirm dialog and an undo snackbar; dark mode and a brand accent; a secret field and a sensitive copy; a slow job with `spawn`; a plugin call with cancel; a test of a screen; open a link and share; release signing | the lanes each recipe uses (section 3) | yes |
| M-F. Two sample apps | (1) **Notes**: tabs with their own stacks, a list, a detail screen, a form, settings in key-value storage, search, an undo snackbar, a secret in secure storage. (2) **Feed**: HTTPS and JSON, network images, pull to refresh, a variable-height list, a share action, a deep link, localised strings. Both with tests, as crates in the public repository that CI builds; the template's README points to them | the lanes they show | no (sample code) |
| After 0.1.0 | From React Native, from SwiftUI (with the iOS host) | | |

M-A and M-B cost little and depend on nothing: they fit the release's docs pass (lane H). M-C and M-D are docs only and fit before 0.1.0 at any time after M-B. M-E's recipes follow the lanes they show; M-F needs most of section 3's basic lanes.

## 3. The 0.1.0 build list

### 3.1 Lanes already running (not changed by this document)

| Lane | Where | Touches |
| --- | --- | --- |
| A, the font move (R-OSS-4, D-TEXT-10, D-TEXT-11) | `framebind-text` | every text path |
| S, the SDK (D-OSS-19) | `crates/framebind-cli`, `android/build-logic` | the template, the Gradle plugin |
| N, the HTTPS plugin (D-PLUGIN-18) | `plugins/https` | a new framework plugin, Kotlin half |
| Desktop hosts (R-DESK-3, its first task is release lane G) | `framebind-render` (the per-platform surface constructor) | the renderer |
| Release lanes B to M of the release plan | packaging, docs, publishing | `Cargo.toml`s, docs, Gradle publishing |

### 3.2 Candidate lanes for the basic and mid rows

Each lane lists its rows, the crates it touches, whether it needs a Kotlin half, rule 17's native twin (a Compose page and a recorded measure), whether it needs the phone, its dependencies, and a task count. Task counts are estimates by this inventory except where a roadmap row gives a size; each lane's count includes one task for its twin page and measure and its gallery page (rule 13). "Runs beside" names the running lanes it does not conflict with.

| Lane | Rows | Crates and files | Kotlin half | Twin | Phone | Depends on | Runs beside | Tasks | Size |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **E1. Roles and choice controls** | A2, F6, F7, A4, F9 | `framebind-core` (`semantics`), `framebind-android` (`accessibility`: the new roles to AccessKit), `framebind-widgets` (checkbox, radio, slider), the gallery | no | Compose Controls page (exists) | yes (TalkBack is excluded by rule 15; the look and touch only) | none | A, S, HTTPS, desktop | 11 | large |
| **E2. Overlay and the controls on it** | U9, U10, U11, F8, F10 | `framebind-core` (element tree, focus, hit order), `framebind-widgets` (menu, dropdown, bottom sheet, date and time pickers) | no (own pickers) or yes (the cheaper platform pickers) | Compose Sheets page (exists) | yes | E1's menu and list-box roles | A, S, HTTPS, desktop | 14 | large |
| **E3. Navigation** | N3, N4, N5, N6 | `framebind-widgets` (`navigator`, pager), `framebind-android` and `HostActivity` (link intents into Rust, a new JNI entry), `android/build-logic` (intent-filter check; also in lane S's files) | yes (N6) | Compose Transition page (exists) | yes | lane S for the Gradle plugin's files | A, HTTPS, desktop | 14 | large |
| **E4. Lists** | L3, L5, L6, L7, L8 | `framebind-core` (scroll phase and overscroll, R-CORE-25), `framebind-widgets` (`list`, `scroll`) | no | Compose List and Feed pages (exist) | yes (flings and frame times) | none | A, S, HTTPS, desktop | 17 | large |
| **E5. Images** | I2, I3, I4, X9, X11 | `framebind-render` (an image texture and its draw; conflicts with the desktop lane's files), `framebind-host`, `framebind-android` (the NDK's `AImageDecoder` is in API 30, the template's `minSdk`, so decoding needs no Kotlin by guideline 25), `framebind-core` (image element, cache), `framebind-widgets` (image widget, avatar picture) | no for decoding; yes for photo pick and camera | a new Compose image page | yes | HTTPS plugin (I3); coordination with the desktop lane in `framebind-render` | A, S, HTTPS | 16 | large |
| **E6. Platform basics** | X1, X2, X4, X5, X6, D1, G1, P1, H4, W3, X10 | one framework plugin or several (decision 2), `framebind-core` (`Env` locale and lifecycle values), `HostActivity` | yes | a Compose page per call (small) | yes | none | A, S, HTTPS, desktop | 12 | medium |
| **E7. Storage and secrets** | D2, D3, D4, X15, D5 (docs form) | a plugin with a Kotlin half (Keystore, `BiometricPrompt`), a Rust key-value file store | yes | Compose page for the prompt | yes | E6 (D1); rule 4 (key handling) and a threat model first | A, S, HTTPS, desktop | 10 | large |
| **E8. Text** | T2, T4, T5, T6 | `framebind-text`, `framebind-core` (`Text` element), `framebind-widgets` | no | Compose Text page | yes | lane A (both change `framebind-text`); T2 can go first | S, HTTPS, desktop | 12 | large |
| **E9. Localisation and right-to-left** | G2, G3, G4, G5 | `framebind-widgets` (strings), a localisation package, `framebind-layout` and `framebind-text` (bidi, mirroring) | yes (G4 cheaper form) | Compose page in Arabic or Hebrew | yes | lane A's script itemisation (G5); E6 (G1) | S, HTTPS, desktop | 16 | large |
| **E10. Drawing and motion** | U12, M4, M5, H3, U13 | `framebind-render` (arcs, paths, gradients, rotation; conflicts with the desktop lane), `framebind-core` (`Transform`, `Painter`), `framebind-widgets` | no | Compose Canvas page | yes | the desktop lane in `framebind-render` | A, S, HTTPS | 14 | large |
| **E11. Lifetime, errors and logging** | S6, P2, O1, O2 | `framebind-android`, `framebind-host`, `HostActivity`, `framebind-core` | yes | none (no visible feature to compare) | yes | R-CORE-7's spec and threat model (status.md) | A, S, HTTPS | 9 | large |
| **E12. Forms and input extras** | F11 (recipe), F12, F13, F14, S5 | `framebind-core` (edit filter, key claims), `HostView` (autofill hints) | yes (F14) | Compose Fields page (exists) | yes | decision 6 for F14 | A, S, HTTPS, desktop | 8 | medium |
| **E13. Notifications and background** | X7, X8 (docs form), X14 (cheaper form) | a notifications plugin built from `plugins/live-update`'s pattern | yes | Compose Live update page (exists) | yes | E6 (X5) | A, S, HTTPS, desktop | 7 | medium |
| **E14. Network extras** | W4, W5 | the HTTPS plugin | yes | Kotlin direct call (as D-PLUGIN-18) | no | lane N | A, S, desktop | 5 | medium |
| **E15. Tools and release** | Q4, Q5, Y2, Y3, Y4, Y5, R4, R5, R6, A5 | `framebind-test` (goldens, accessibility checker), `crates/framebind-cli` (fast restart), a debug overlay in `framebind-core`, guides | no | none | yes (the driver, fast restart) | lane S (the CLI) | A, HTTPS, desktop | 16 | large |
| **E16. Migration aids** | section 2.3 (M-A to M-F) | `docs/`, two sample crates | no | the twins as translations | no | M-E and M-F wait for the lanes they show | all | 9 | medium |
| **E17. Media and web, cheaper forms** | X12, X13 | X1's plugin (Custom Tabs for web pages), a plugin that hands media to another app and plays audio without a view | yes | none | yes | E6 | all | 4 | small |

**Total:** 194 tasks in 17 lanes, as estimated. The lanes already take the cheaper forms of D5, X8, X12, X13 and X14 (their full forms would add about 36 tasks); the other cheaper forms of section 3.3 save about 34 more, for about 160. At two to three reviewed tasks per agent-day, 194 tasks are about 65 to 95 agent-days, and with four agents at a time (the maintainer's batch rule) about 16 to 24 working days of agent time, before phone sessions, rule 17 measures and the maintainer's reviews. This is a rough estimate, not a schedule.

**Order.** Lanes with no dependency start at once beside the running lanes: E1, E4, E6, E12, E16 (M-A to M-D). Then E2 (after E1's roles), E7 and E13 (after E6), E14 (after the HTTPS plugin), E3 (after lane S settles `android/build-logic`). E8 and E9's right-to-left part start after lane A; E5 and E10 need a written split of `framebind-render`'s files with the desktop lane, or start after its first task. E11 starts with its spec and threat model. E3, E6, E11 and E12 all change `HostActivity.kt` or `HostView.kt`, so two of them at once need a split of the files or one after the other. The first new `PlatformRequest` kind (E6's haptics, E11's failure screen) first moves `PlatformRequest`, `Outbox` and `outbox()` to `platform_request.rs` as a pure move (status.md, Module coupling, decision Q-20). A lane that brings a library (Custom Tabs' AndroidX browser library in E17, a message-catalogue crate in E9) needs rule 3's answer first. E15's fast restart follows lane S. E16's recipes and samples close the list.

**Breaking changes.** `PlatformRequest` is one of the exhaustive enums (guideline 40), so every new host request (haptics, open URL if it goes through the host, the failure screen) is a breaking change once 0.1.0 is out; inside the 0.1.0 build list it costs nothing. `Role`, `Env` and `Semantics`'s roles grow by adding (`#[non_exhaustive]`). New widgets and plugins add names only.

### 3.3 Rows out of proportion, with a cheaper 0.1.0 form

| Row | Full form | Cheaper 0.1.0 form | Saves |
| --- | --- | --- | --- |
| I2 Images | Texture primitive, platform decoders, the Rust-decoder experiment, a cache, density variants, rounded clips (R-CORE-12) | PNG, JPEG and WebP decoded by `AImageDecoder` to RGBA, one image element with fit, corner radius and a bounded cache; no animated images, no density variants, no Rust decoder | about 5 tasks |
| L3 Variable row heights | Measured rows with an estimate and correction, scroll anchoring | No cheaper form that keeps the API; keep it whole | none |
| D4 Secure storage | Keystore key, encrypted store, biometrics, StrongBox | A Keystore-wrapped AES key and one encrypted blob per name, no biometrics (X15 after 0.1.0 as advanced) | about 4 tasks |
| D5 Database | A framework database layer | A recorded exception: a cookbook recipe for a Rust database crate with D1's folder, and a check that it builds for Android | already in the lane counts |
| T5 Rich text | Spans with every style field, inline widgets | Spans of colour, weight, italic and underline with a tap target per span; no inline widgets, letter spacing or shadows | about 4 tasks |
| G5 Right-to-left | Bidi text and mirrored layout across every widget | A recorded exception: left to right only in 0.1.0, stated in the release notes, with lane A's script itemisation in | about 8 tasks |
| U12 Drawing | Arcs, paths, gradients, every stroke style | Arcs and linear gradients; paths after 0.1.0 | about 4 tasks |
| F10 Date and time pickers | Own pickers on the overlay layer, locale-aware | The platform's `DatePickerDialog` and `TimePickerDialog` through a plugin | about 2 tasks |
| S6 State through process death | A process-scoped host, restoration of every screen (R-CORE-7) | An app hook that saves and restores a small non-secret blob in the instance state, documented as such | about 4 tasks |
| X8 Push | A framework push package | A recorded exception: a guide for an app-local plugin around the vendor SDK | already in the lane counts |
| X12, X13 Media and web | Embedded native views (R-PKG-8), a WebView and a video player | Lane E17's forms: Custom Tabs for pages, a system player for video, audio without a view | already in the lane counts |
| X14 Work while closed | The headless entry (R-CORE-32) | A recorded exception: a scheduled job in the app's Kotlin that posts a notification, with no Rust | already in the lane counts |
| Y3 Inspector | A tool with a tree view and bounds on the device | A debug-build overlay that outlines element bounds, and a text dump of the accessibility tree from `framebind-test` | about 3 tasks |

### 3.4 After 0.1.0: the advanced list

Rows V1 to V21 of section 1.20, plus what the cheaper forms move out: embedded native views with a WebView, a video player and maps; the headless entry and background work; animated images and the Rust image decoder; biometrics and StrongBox (if D4 takes its cheaper form); paths on the canvas; inline widgets in text. Their order follows the roadmap's tiers 2 and 3 (§4.7) unless the maintainer sets another.

### 3.5 What 0.1.0's release notes state as not in 0.1.0

iOS and desktop hosts; every row of section 3.4; and each recorded exception the maintainer takes from section 3.3 (for example: no right-to-left layout, no framework database, no push package, no WebView or video inside a screen, no work while the app is closed).

## 4. Security notes for capabilities that touch secrets or user data

The framework's rules, from `AGENTS.md` rules 7 and 8, D-SEC-01 and [`../security.md`](../security.md): no user text, payload, key or token in a log on either side of JNI (`Debug` shows lengths); secret text masked by default and wiped on drop and replace, decided by `InputKind::holds_secret` alone; a plugin's sensitivity decided by `Channel::sensitive` on both halves; freed memory zeroed by `ZeroOnFree` (installed by `app!`); `FLAG_SECURE` on by default; the clipboard's sensitive copy cleared after 60 s, also in the background; no view structure for autofill or the assistant; touches under another app's window dropped; on every move to the background the host masks revealed secrets, wipes laid-out text, atlases and the scene, and draws nothing until the app returns (`AppConfig::keep_text_in_background` turns that off).

| Capability | What a 0.1.0 developer must be told |
| --- | --- |
| Secure storage (D4) | Until it exists, no framework API keeps a secret at rest safely: a file under D1's folder is plaintext to anyone with the device's backup or root. The template sets `allowBackup="false"` and data-extraction rules; an app that stores tokens before D4 encrypts them itself and says so in its threat model. The lane's design needs rule 4's approval (key handling) and a threat model before code. |
| Networking (W1, W4, W5) | Use the HTTPS plugin: HTTPS only, no redirects or caches by default, a body cap, a sensitive channel, nothing logged (D-PLUGIN-18). A Rust client of the app's own choosing carries none of these; its trust roots, its logging and its memory are the app's. `usesCleartextTraffic="false"` stays in the template. |
| Clipboard (X3) | `clipboard_copy(text, true)` for anything secret: it marks the clip sensitive and clears it after 60 s. A secret field refuses copy unless revealed, and never cuts. |
| Logging (O1) | The framework logs fixed kinds and counts only; `warn` takes a `&'static str`, so no user text can pass through it. Anything the app logs by other means is the app's own responsibility under the same rule; a debug-only log needs a decision (decision 4). |
| Crash reports (O2, V21) | The panic hook prints the file and line, never the message, because a message can quote user data; a crash service an app adds receives what its SDK collects, which the framework does not control. Keep `panic = "unwind"` (the hook's docs). |
| State restoration (S6) | Saved instance state is written to disk by Android: never put text from a secret field, a token or a key in it. |
| Deep links (N6) | A link is hostile input: the host checks its length and form before it reaches the app, and the app validates ids before it loads anything. |
| Images and files (I2, X9, X10) | Decoders read hostile files: size and decompression bounds as named constants (guideline 36), and a fuzz target per decoder entry (D-TEST-11), as the font move does for its PNG strikes (D-TEXT-11). |
| Autofill (F14) | Off by design today. Turning it on per field gives a password manager the field's text; the opt-in names the fields, and secret fields stay out unless the app opts them in. |
| Lock and sign-out | The framework does not lock by itself: the app calls `wipe_sensitive()` when it locks or signs out, and replaces the screen in the same change. The wipe does not reach the app's own signals, buffers or screens kept in the tree. |
| What the framework cannot protect | Tell every developer the list of `security.md`, "What the framework cannot protect": the keyboard, Java strings and arrays, the clipboard history of other apps, accessibility services, root, crash dumps, swap, and the protections an app turns off. |
| Push and notifications (X7, X8) | Notification text shows on the lock screen: the Live Updates plugin hides it there by default (D-SEC-19); a general plugin keeps that default, and a push payload carries no secret. |

## 5. Decisions for the maintainer

1. **Scope against date.** Take all 194 estimated tasks into 0.1.0, or every cheaper form and recorded exception of section 3.3 (about 160). Recommended: the cheaper forms, with right-to-left, a database layer, push, media and web views, and work while closed as recorded exceptions.
2. **Where platform basics live.** One framework plugin (for example `framebind-plugin-platform`: open URL, share, haptics, permissions, device info, app folders, connectivity, file pick), published like the HTTPS plugin, or several small plugins, or host requests for the ones that need no Java (`PlatformRequest` grows, which is free before 0.1.0). The SDK's `framebind add` handles only local plugins in its spec (§5); published framework plugins need it too.
3. **Rule 17 before the release.** Every lane's native twin and measure before 0.1.0, or "built, not done" at release with the measures after it.
4. **A developer log.** A debug-build-only log line for app developers (compiled out of release builds) beside D-SEC-01, or `warn` kinds only.
5. **`framebind-render` sharing.** Images (E5) and drawing (E10) change the renderer beside the desktop lane: a written split of files, or E5 and E10 after the desktop lane's first task.
6. **Autofill hints (F14).** Build the per-field opt-in into 0.1.0, or record it as an exception (it is off on purpose today).
7. **This order and the roadmap.** Whether this build list replaces roadmap §4.7's tiers for these rows, and how it sits beside milestone 2.5's part K. Docs differ: status.md says part K's tasks 5 to 16 are not built, while the plan's execution notes record tasks 5 to 11 and 13 built (uncommitted between 2026-12-06 and 2026-12-11; task 10 committed in `10d807f7`): `scaffold`, `top_bar`, `show_when`, `Text::live`, `Spinner::text`, `notice`, `labelled`, `empty_state`, all done rows here. Part K's open tasks are 12 (`list_tile`; `list_row` exists from the gallery redesign, so its fate is a question), 14 (docs), 15 (the twin screen) and 16 (the comparison on the phone); none overlaps a lane of section 3.
