# Milestone 2.5, part K: built-in components for the first-party app's screens (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The framework provides, as built-in components, what the first-party app's milestone 2.5 screens need, so the app writes only its own logic and every other app author uses the same components. The maintainer, 2026-11-18: the gallery is not what matters; the first-party app is the working app built on the framework and shown to the world, and the framework provides what it needs for other users to take up later. An audit of hand-written view code (24 patterns, 203 call sites, mostly in the gallery) designed the components; this plan re-ranks them by the app's screens, adds what the screens need that the audit did not design, and builds tier 1.

**Architecture:** every piece is a widget in `framebind-widgets`, built from `framebind-core`'s public API only (`cx.env()`, `bind_layout`, `dyn_children`, `semantics`, `memo`, `warn`); none needs a private core item (guideline 25) and no core file changes. Each API is general: no app name, text or behaviour in the framework (rule 10); the app's texts, stages and session logic stay in `../mobile/crates/memento-app`. Text arguments gain one type, `TextValue` (a `&'static str`, a `String` or a closure).

**Tech stack:** Rust 1.99.0. No new dependency.

**Inputs:** the audit, [`../../../.superpowers/sdd/2026-11-18-builtin-components-audit.md`](../../../.superpowers/sdd/2026-11-18-builtin-components-audit.md) (P1 to P24 are its patterns, T1-1 to T1-9 its components, Q1 to Q8 its questions); the milestone's spec, [`../specs/2026-11-17-milestone-2-5-first-real-slice.md`](../specs/2026-11-17-milestone-2-5-first-real-slice.md) (parts A to J; this plan is part K); [`../component-contract.md`](../component-contract.md); [`../../AGENTS.md`](../../AGENTS.md). The existing web client was read for each screen's parts, not its code or look: `website/src/features/account/pages/Login.tsx`, `website/src/app/session/AccountKeyBoundary.tsx`, `website/src/features/notes/components/NoteListItem.tsx`, `website/src/features/notes/locales/en.json`. Code facts were checked on 2026-11-18; the tree is being edited, so each task reads its files again before its first step.

**The maintainer's answers (2026-11-18, "yes to all, go with recommended"):** Q1 yes (text arguments take `impl Into<TextValue>`, after the compile probe of every call form; the fallback stays in task 2). Q2 yes (the navigator's root receives the `Navigator`, with a changelog entry). Q4 yes (this work is part K of milestone 2.5). Q5 yes (one native twin screen for the composed pieces, recorded in `docs/decisions.md` as a stated exception to the per-feature reading of rule 17). Q7 yes (a card's default gap is `SPACE.s`); no 2.5 screen uses a card, so it is tier 2 here and not built by this plan. Q3, Q6 and Q8 were not put to him: see "Decided in this plan".

**Where the work stands (keep this line current):** on 2026-11-19 tasks 1, 2, 3, 4 and 1a are built and reviewed (two review rounds, every finding fixed); tasks 1 to 3 and the first form of task 4 are committed in `965552d3`, and task 4's root-handle tests and the guides' built-in root in `87cde343`. On 2026-12-06 tasks 5 (`scaffold`), 6 (`top_bar`) and 7 (`show_when`) were built (commit `0f399e79`). On 2026-12-08 tasks 8 (`Text::live`, `Text::name`, `caption`), 9 (`Spinner::text`) and 11 (`labelled`) are built, uncommitted; task 13 (`empty_state`) is built too (2026-12-08, uncommitted). Tasks 10, 12 and 14 to 16 are not built; 15 and 16 wait for R-DX-7 part one and the phone. Part of task 14 is done: the `TextValue` section of the widgets reference, and the guides' navigator and safe-area examples ("Execution notes"). N1 is answered (2026-11-18: add the two roles, with colours that suit the theme; the values are in task 10's note below the table of open rows). N2 and N3 are answered (2026-11-18; see the notes below the table of open rows). No row is open.

## What the first-party app needs

Part G holds the app's screens (§10.2, §10.2.1, §10.4, §10.7). Parts F, H, I and J have none drawn by the framework: F is `memento-core`; H adds `Navigator::reset`, the sensitive text element and the wipe (§11); I1a's failure screen after a UI-thread panic is asked of the Kotlin shell, since the host never calls into the app again (§12.2); J has no screen (§13). The spec names no card on any screen; the web client's sign-in sits in one (`Login.tsx`, `<Card>`), which 2.5 does not copy. State: **exists** (in `framebind-widgets` today), **lacks** (exists, something missing), **missing** (task N builds it).

| Screen (spec) | Parts it shows | Components and their state |
| --- | --- | --- |
| Root (every stage) | the screens inside the bars and the keyboard, on the theme background; pushes and resets from worker results | `Flex::background`: exists. Safe area: missing (1). Root handle: lacks a handle for the root screen (4). `Navigator::reset`: part H |
| Start, sign-in (§10.2) | app name, title, a short line under it; email, password with eye; Sign in; the stage's message (§10.7) | `text`: exists, constant text lacks a plain string (2, 3); `caption`: missing (8); `text_field`, `secret_field`, `Button::enabled`: exist (part E); a message box read when it appears: missing (10, N1); `scaffold` with scrolling under the keyboard: missing (5) |
| Signing in | a spinner and "Signing in" under the form; fields disabled; Back cancels | `show_when`: missing (7); `Spinner::text`: missing (9); `TextField::enabled`: exists; `BuildCx::on_back`: exists |
| Code | a code field, its eye "Show code", Continue, "That code did not work" | `secret_field`, `reveal_label`, `allow_copy`, `TextField::error`: exist (part E); `top_bar` with Back: missing (6) |
| Account check | a spinner; or a message and Sign out | `Spinner::text` (9), `show_when` (7), message box (10), `button`: exists |
| Approval (§10.2.1) | the code in four groups, wrapping; the instruction; the device's name; Sign out; "The code changed" above a new code | `text` at `Title`: exists (font: N2); `labelled`: missing (11); a line announced when it changes: missing (`Text::live`, 8) |
| List (§10.4) | newest notes as rows (title, date); Refresh; Sign out; loading; empty; a load error | `virtual_list`: exists; `list_tile`: missing (12); `top_bar` actions: missing (6); empty state: missing (13); `Spinner::text` (9); message box (10) |
| Note | the note's text, read-only, in a scroll view; Back; "[No content]" or a cannot-decrypt line | `scaffold` scrolling (5), `top_bar` Back (6), `text`: exists; the sensitive text element: part H |

Web parts that 2.5 leaves out (spec §10.2): remember me, forgot password, create account, alternative sign-in, email verification, the note row's tags, pin, selection and menu.

**Tiers by the app's need:** tier 1, a component a 2.5 screen needs and the framework lacks or has incompletely (this plan's tasks); tier 2, one the app's later screens need (listed, not built); tier 3, one that only removes duplication in the gallery (out of this plan, optional clean-up).

| Audit item (audit tier) | Tier here | Why |
| --- | --- | --- |
| `TextValue` (1), `Flex::safe_area` (1), root handle (1), `scaffold` (1), `top_bar` (1), `show_when` (1), `Text::live` and `name` (1), `Spinner::text` (1), `list_tile` (1) | 1 | Each is in the table above |
| `caption` (2), `labelled` (2) | 1, moved up | The sign-in title's line and a tile's subtitle use `caption`; the approval screen's device name uses `labelled` |
| `section_header` (2), `card` gap (2, Q7) | 2, moved down | No 2.5 screen in the spec has sections or cards; settings sections and link and prompt cards do. If the maintainer wants the sign-in form in a card as on the web, the card gap (a two-line change in `card` and a test) joins task 5's wave |
| `Flex::padding_edges` (2), `Button::hug` (2, Q8) | 3, moved down | Only the gallery's `footer`, `header` and Fields page use them |
| The audit's tier 3 (swipe backing, fixed spacer, `unread`, frame statistics line, theme-mode chooser, form focus order, `empty_state`) | 3, except `empty_state`: 1 | The notes list of an empty account needs an empty state (task 13); the rest is gallery-only or R-CORE-9 |
| New: the message box (`notice`) | 1 | §10.7's messages on Start, Account check and the list (task 10) |

**Tier 2, for the app's later screens (not built here, one line each):** vault: a masked value row with reveal and copy (clipboard clear, R-CORE-8), a type chooser; prompts: chips, a multi-line field, a use dialog (dialog exists); links: link cards with an image (images are R-CORE-14), `card`'s gap (Q7); files: a picker plugin, `progress_bar` (exists); settings: `section_header`, switch rows (R-CORE-11), sessions list (`list_tile`); every list: a search field, pull to refresh, tabs or a bottom bar (R-CORE-11).

## Global Constraints

- All paths are relative to `framebind/`, except paths starting `../mobile/`.
- **Never commit, stage or stash.** Each task ends with the implementer listing the files it changed. The controller snapshots the tree before each task (`git status --short`, a copy of `docs/public-api/framebind-widgets.txt`); the review reads the diff between the snapshot and the tree after.
- **Tests first** (rule 6): write the test, run it, see it fail for the expected reason (a missing item is a compile failure: say which), then implement. Never weaken, ignore or delete a test to make it pass. An existing test changed on purpose is named in the task with its reason.
- **Tests live in files of their own** (rule 18). `crates/framebind-widgets/src/tests.rs` has 3,437 lines (2026-11-18), close to the 3,500 limit: it gains one line, `mod builtins;` (task 1). Each new widget test file is `src/tests/builtins/<name>.rs`, declared in `src/tests/builtins.rs`, which copies the shape of `app_at`, `bounds` and `tap` from `src/tests/form.rs` (copy, do not widen). Navigator tests go in `src/nav/tests.rs`. Gallery tests go in new files under `crates/framebind-gallery/src/tests/`. No file passes 3,500 lines; a function stays under 60 (rule 19).
- **Rule 13, the gallery's one role:** each component task adds a section showing it to a gallery page, with a gallery test that finds it. The gallery is not otherwise rewritten: switching its other call sites (P2 to P24) is optional clean-up outside this plan.
- **No new dependency, no build-file edit.** The lint work in progress owns every `Cargo.toml` `[lints]` line.
- **Nothing at rest** (rule 11). No component here has a per-frame path of its own: each is built once and follows signals through bindings (guideline 33). Each gets the at-rest test (`assert_steady`'s method, `docs/guides/testing.md` §5: `framebind-widgets` forbids `unsafe`, so it cannot count heap operations). Where one sits on a path that can run every frame (the safe area while the keyboard moves; a stepping spinner), an exact count runs in `crates/framebind-android/src/host/tests/frames.rs` with `test_support::heap` (`framebind-widgets` is its dev-dependency).
- **The component contract** for every new widget: theme roles only, a role and label, keyboard use, 48 dp targets, dark mode and font scale and bold text without a rebuild, nothing at rest, unit tests and a gallery section. Rule 17: one twin screen (task 15, Q5).
- **Public API:** each task adds its `mod` and `pub use` lines to `src/lib.rs`, a doc comment on every item, and regenerates the lists (AGENTS.md "Commands"). The lists record names, not signatures: the reviewer reads argument types in the diff. `Semantics` and `LayoutStyle` are built with `..Default::default()` (rule 14). Lints are silenced only with `#[expect(lint, reason = "...")]` (guideline 57).
- **Breaking changes** (tasks 3 and 4) get an entry in `CHANGELOG.md` at the framework's root, under "Unreleased (before 0.1.0)", with a migration line. No such file exists on 2026-11-18 (D-API-12 asks for one; R-PKG-6 sets its policy): task 3 creates it with that one heading. Each also gets a `D-API` entry in `docs/decisions.md`.
- **Framework checks after every code task**, from `framebind/`, as AGENTS.md "Verify a change" lists them: `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; the NDK clippy line; `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`; `cargo deny check`; `bash -n scripts/*.sh && scripts/measure-test.sh && scripts/check-size.sh`; `(cd android && ./gradlew :host:testDebugUnitTest :plugin-demo:testDebugUnitTest)`; `scripts/build-android.sh debug`. Every cargo line with `CARGO_INCREMENTAL=0`; stop under 3 GB free. A task touching `../mobile/` also runs `../mobile/AGENTS.md`'s list from `mobile/`. A docs-only task skips them and says so.
- `cat` is aliased to `bat`: write files with the editor tools. Clean up scratch files. Touch nothing else.

## Model tiers

**mechanical**, **prose or several files**, **needs design judgment**; device tasks are the controller's. Sizes: small (under about 150 changed lines), medium (150 to 400), large (over 400). "Tier" in a heading is the app tier above.

## Review Focus

1. **General, not the app's.** No app name, text or behaviour in the framework; every default works for an outside app.
2. **Constant text costs nothing per frame.** A static text allocates when its binding runs (at build; a static one reads no signal), never per frame.
3. **Every existing call form compiles, or its break is named** (task 2's probe; the `.into()` closures are the known break).
4. **One node per meaning.** A live line, a spinner with text, a tile, a top bar and a message box are each read once.
5. **Nothing rebuilds**: safe area, pressed colour, an unchanged `show_when` answer, dark mode, font scale keep build counts at 1.

---

## File Structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `crates/framebind-widgets/src/containers.rs` (246 lines) | `Flex::safe_area` | 1 |
| `src/text_value.rs` (new) | `TextValue`, its `From` impls, the crate-private reader | 2 |
| `src/text.rs` (85) | `Text` holds a `TextValue` (2); `text`'s argument (3); `Text::live`, `Text::name`, `caption` (8) | 2, 3, 8 |
| `src/button.rs`, `dialog.rs`, `icon.rs`, `icon_button.rs`, `swipe.rs`, `progress.rs` | Text arguments as `impl Into<TextValue>` (3); `Spinner::text` (9) | 3, 9 |
| `src/nav.rs` (782), `src/nav/tests.rs` | `navigator`'s root receives the `Navigator` | 4 |
| `src/scaffold.rs`, `top_bar.rs`, `show_when.rs`, `notice.rs`, `labelled.rs`, `list_tile.rs`, `empty_state.rs` (new) | One component each | 5, 6, 7, 10, 11, 12, 13 |
| `src/lib.rs`, `docs/public-api/framebind-widgets.txt` | `mod` and `pub use` lines; the list | every component task |
| `src/tests.rs` (one line), `src/tests/builtins.rs`, `src/tests/builtins/*.rs` (new) | The widget tests | 1 to 13 |
| `crates/framebind-android/src/host/tests/frames.rs` | Exact heap counts: safe area, spinner text | 1, 9 |
| `../mobile/crates/memento-app/src/lib.rs`, `src/tests.rs` | The app's root | 1a |
| `crates/framebind-gallery/src/lib.rs` (`gallery`, `shell`), `src/screen.rs` (new, the "Screen" page), the pages named per task, `src/tests/*.rs` | The gallery's root (1a, 4) and one section per component | 1a, 4 to 13 |
| `CHANGELOG.md` (new), `docs/…` (task 14) | Changelog; documentation | 3, 4, 14 |
| `benchmarks/android/app/src/main/java/dev/framebind/nativetwin/pages/` (a Compose page in `benchmarks/android-compose` since 2026-11-20) | The twin screen | 15 |

---

### Task 1: `Flex::safe_area` (tier 1; model: prose or several files; size: small) **Not blocked**

**Files:** `src/containers.rs`, `src/tests.rs` (`mod builtins;`), `src/tests/builtins.rs` (new), `src/tests/builtins/safe_area.rs` (new), `crates/framebind-android/src/host/tests/frames.rs`, the list.

**Behaviour:** `pub fn safe_area(self) -> Self`. `Flex::build`'s one layout binding (`containers.rs`, `bind_layout(root, move || layout)`) reads `cx.env().safe_area` inside the binding when the flag is set and adds it, side by side, to the static padding. A bar or keyboard change relays out the box, no rebuild. `Env::safe_area` includes the keyboard (`crates/framebind-core/src/view.rs`, its doc): no second inset. Paints nothing; with the existing `.background(ColorRole::Background)` it replaces the hand-built root (P1). No role. Applied once at the root (Q6, decided).
- [ ] **Step 1: Tests first** in `safe_area.rs`: `safe_area_pads_by_the_env` (top 24, bottom 48); `safe_area_adds_to_the_static_padding`; `a_safe_area_change_relays_out_without_a_rebuild`; `a_box_without_safe_area_ignores_it`; `a_safe_area_root_at_rest_allocates_nothing`. Run: they fail (no `safe_area`).
- [ ] **Step 2: Implement**; doc: once at the root, the keyboard included, paints nothing.
- [ ] **Step 3:** in `frames.rs`, `a_safe_area_change_costs_no_more_heap_than_the_hand_built_root` (a root with `.safe_area().background(..)` against the guide's hand-built root, `building-an-app.md` §4 "The safe area": one `set_safe_area` and its frame, equal UI-thread counts; 120 steady frames, 0). It follows step 2, so it is a guard; the review checks that the window holds the change and its frame.
- [ ] **Step 4:** regenerate (`Flex::safe_area`); run the checks; list the files.

**Done when:** the five widget tests and the host guard pass. Allocates: nothing at build beyond today's binding; a safe-area change relays out (no reactive node made).

### Task 1a: The app's root and the gallery's root (tier 1; model: mechanical; size: small) **Not blocked** (after task 1; step 3 after task 3)

**Files:** `../mobile/crates/memento-app/src/lib.rs`, `src/tests.rs`; `crates/framebind-gallery/src/lib.rs` (`shell`), a gallery test file `src/tests/root.rs` (new). Part A's tasks build the app's shell: read `lib.rs` again first.
- [ ] **Step 1: Tests first:** in the app, `the_root_pads_by_the_safe_area` (the "Memento" node inside `phone()`'s 24 dp top and 48 dp bottom) and `the_root_paints_the_theme_background` (light and dark); in the gallery, `the_shell_pads_by_the_safe_area_and_paints_the_background`. They pass on today's hand-built roots: guards for the rewrite. `the_root_shows_the_app_name` and `nothing_is_drawn_at_rest` stay unedited.
- [ ] **Step 2:** the app's `app` becomes `column((text(|| "Memento".to_owned()).style(TypeRole::Title),)).align(Align::Center).justify(Justify::Center).safe_area().background(ColorRole::Background)` (the `App` lays the root out at the viewport's size, `crates/framebind-core/src/app.rs`, so it fills and centres as before); the gallery's `shell` becomes `column((screens, footer(g))).grow(1.0).safe_area().background(ColorRole::Background)`. The unused imports go.
- [ ] **Step 3 (after task 3):** `text("Memento")`.
- [ ] **Step 4:** the framework checks, and from `mobile/`: `cargo fmt --check`, the workspace clippy line, `cargo test --workspace`. List the files.

**Done when:** both roots are built from `column`, `safe_area` and `background` with no `cx.element`, `bind_layout` or `bind_visual` of their own, and their tests pass.

---

### Task 2: `TextValue` and the call-form probe (tier 1; model: needs design judgment; size: medium) **Not blocked**

**Files:** `src/text_value.rs` (new), `src/text.rs` (storage only), `src/lib.rs`, `src/tests/builtins/text_value.rs` (new), the list.

**What the code does today:** `text(content: impl Fn() -> String + 'static)` boxes the closure (`text.rs`), and `BuildCx::text` (`view.rs`) runs it in an effect that runs again only when a signal it read changes: a constant text already allocates one `String` at build and nothing per frame. The cost of P2 is the boilerplate (`|| "x".to_owned()`, 74 sites) and the boxed closure.

**Design (decided in this plan):**
```rust
/// A text argument: a `&'static str`, a `String`, or a closure that follows the signals it reads.
#[derive(Clone)]
pub struct TextValue(Inner);
#[derive(Clone)]
enum Inner { Static(&'static str), Owned(Rc<str>), Dynamic(Rc<dyn Fn() -> String>) }
impl From<&'static str> for TextValue { .. }
impl From<String> for TextValue { .. }
impl<F: Fn() -> String + 'static> From<F> for TextValue { .. }
impl fmt::Debug for TextValue { .. } // the kind and the length only (rule 7)
impl TextValue { pub(crate) fn reader(self) -> Rc<dyn Fn() -> String> { .. } }
```
- **Opaque, not the audit's public enum:** a `#[non_exhaustive]` public enum gives an outside crate nothing to do with a variant; the opaque struct keeps the surface to three conversions (guideline 39). An outside widget passes a `TextValue` on to `text(..)`.
- **Cost:** `Static` stores the pointer (no box); `reader` makes one `Rc` closure per widget at build; each binding run makes one `String` (core's text content and `Semantics::label` own `String`s). A no-allocation text path through core is not in this plan.
- **Coherence:** `Fn` is `#[fundamental]`, so the three impls do not overlap; step 1 proves it. Fallback A, if it does not compile: drop the blanket impl, add `TextValue::follow(f)`, and record it in "Execution notes".
- `Text` stores a `TextValue` (crate-private `Text::from_value`), so the new components take `impl Into<TextValue>` from the start.

- [ ] **Step 1: The probe first:** a test-only `fn takes(_: impl Into<TextValue>)` called with every form found on 2026-11-18 (`grep -rhoE '\b(text|button|dialog|icon_button|label|action_label|action)\((move )?\|\|' crates examples docs ../mobile/crates`): `"x"`; `String::from("x")`; `|| "x".to_owned()`; `|| "x".to_string()`; `move || format!("{n}")`; `move || s.get()` over a `Signal<String>`; `move || s.with(|v| v.clone())`; `move || if on.get() { "A" } else { "B" }.to_owned()`; a block closure; `String::new`; `move || read()` over an `Rc<dyn Fn() -> String>`; a generic `impl Fn() -> String`; a returned `impl Fn() -> String` (the gallery's `label("x")` shape). Plus a doctest on `TextValue` over its public conversion, `let _: TextValue = (|| "x".into()).into();`, the form the audit expects to break (inference may not reach the closure's return type through `Into`; nobody has compiled it). Marked `compile_fail`: if it fails to compile, it pins the break and task 3 changes its two widget-argument sites; if it compiles, the doctest fails, becomes a plain doctest of a form that works, there is no break, and "Execution notes" says so. The sites: `crates/framebind-gallery/src/list.rs:139` and `docs/reference/framebind-widgets.md:734` (core's `cx.text(|| "x".into(), ..)` and `cx.a11y_action(..)` keep `impl Fn() -> String`, untouched). Run: fails (no `TextValue`).
- [ ] **Step 2: Tests first:** `a_static_value_reads_its_text`, `an_owned_value_reads_its_text`, `a_closure_value_follows_its_signal` (build count 1), `a_static_text_at_rest_allocates_nothing`, `debug_shows_no_text`.
- [ ] **Step 3: Implement**; docs name the three forms and the cost. **Step 4:** regenerate (`TextValue`); run the checks; list the files.

**Done when:** the probe, the five tests and the doctest pass, and step 1's outcome for the `.into()` form is recorded.

### Task 3: Existing text arguments take `impl Into<TextValue>` (tier 1; model: prose or several files; size: medium) **Not blocked** (Q1 answered; after task 2)

**Files:** `src/text.rs` (`text`), `button.rs` (`button`), `dialog.rs` (title, `Dialog::action`), `icon.rs` (`Icon::label`), `icon_button.rs` (`icon_button`), `progress.rs` (`Spinner::label`, `ProgressBar::label`), `swipe.rs` (`SwipeRow::action_label`); `crates/framebind-gallery/src/list.rs:139`; `docs/reference/framebind-widgets.md:734`; `src/tests/builtins/text_value.rs`; `CHANGELOG.md` (new); `docs/decisions.md`.
- [ ] **Step 1: Tests first:** the probe of task 2 calls each of the nine functions with every form: it fails to compile until the arguments change.
- [ ] **Step 2: Implement:** each takes `impl Into<TextValue>` and builds with `reader()`. `list.rs:139` and the reference line become `.action_label(SwipeEdge::End, "Delete")` in both outcomes of task 2's doctest (needed if the form breaks, simpler if not).
- [ ] **Step 3:** every existing test passes unedited. **Fallback B** (the audit's, kept as the maintainer asked): if more forms break than the two `.into()` sites, revert the signatures, keep `TextValue` for the new components, and add `pub fn label(s: &'static str) -> impl Fn() -> String + Clone`; record the forms in "Execution notes".
- [ ] **Step 4:** `CHANGELOG.md` with "Unreleased (before 0.1.0)" and the entry (the break; migration: write `"x"`, or annotate the closure `|| -> String { .. }`); a `D-API` entry in `docs/decisions.md`. Run the checks; list the files.

**Done when:** every probe form compiles against all nine functions, every existing test passes unedited, and the changelog and decision entries exist.

### Task 4: The navigator's root receives the `Navigator` (tier 1; model: prose or several files; size: medium) **Not blocked** (Q2 answered)

**Files:** `src/nav.rs`, `src/nav/tests.rs` (3 calls), `src/tests.rs` (2 calls), `src/tests/first_widgets.rs` (1 call), `crates/framebind-gallery/src/lib.rs` (`gallery`), `CHANGELOG.md`, `docs/decisions.md`, the list. After task 3 (changelog).

**Design:** `pub fn navigator<V: View + 'static>(root: impl Fn(Navigator) -> V + 'static) -> (Navigator, impl View)`; the navigator hands its own handle to `root` when it builds the root screen. **`Navigator::push` keeps its signature (decided):** `nav.push(move || Box::new(details(nav, id)))` compiles only because the expected `Box<dyn View>` coerces the box, and only `Box<dyn View>` implements `View` (`view.rs`, `impl View for Box<dyn View>`); a generic `push<V>` would break that form. A root closure returning `Box::new(x)` has no expected type under `V`, so its callers write `navigator(|nav| home(nav))`. Unblocks the app's pushes from worker results (G) and is the handle part H's `Navigator::reset` uses (same file: H's task runs after this one).
- [ ] **Step 1: Tests first** in `src/nav/tests.rs`: `the_root_screen_pushes_with_its_handle`; `the_root_handle_is_the_returned_handle`; `the_root_is_built_once`. They fail to compile.
- [ ] **Step 2: Implement**; change the six test calls (named here: the signature changes) and the gallery's `gallery()`: its `Rc<Cell<Option<Gallery>>>` slot goes, the root builds `Gallery` from the handle it receives. `Page::open`'s eight `Box::new` stay.
- [ ] **Step 3:** the changelog entry and a `D-API` entry; regenerate (no names expected); run the checks; list the files.

**Done when:** the three tests pass, the other navigator and gallery tests pass, and the gallery has no root slot. Allocates: as today (the handle is `Copy`).

---

### Task 5: `scaffold` (tier 1; model: needs design judgment; size: medium) **Not blocked** (after task 2)

**Files:** `src/scaffold.rs` (new), `src/tests/builtins/scaffold.rs` (new), `crates/framebind-gallery/src/screen.rs` (new: the "Screen" page, added to `Page` in `lib.rs`), `src/tests/screen_page.rs` (new), the list.

**Design:**
```rust
pub fn scaffold<C: Children + 'static>(body: C) -> Scaffold;
impl Scaffold {
    pub fn top_bar(self, bar: impl View + 'static) -> Self;      // any view (task 6's, or the app's own)
    pub fn scroll(self) -> Self;           // body in a scroll_view, column padded SPACE.l, gap SPACE.m
    pub fn offset(self, s: Signal<f32>) -> Self;                 // as ScrollView::offset
    pub fn overlay(self, v: impl View + 'static) -> Self;        // a dialog, outside the scroll view
    pub fn snackbars(self) -> Self;                              // wraps the screen in snackbar_host
}
```
A column that grows to fill its parent: bar, body (grow 1), overlays. Without `.scroll()` the body is a column with grow 1 and no padding (a list screen). `.offset` without `.scroll` does nothing (documented). No role; no safe area and no background (once at the root, task 1). The overlay slot ends the dialog trap of AGENTS.md "Common traps". Used by Start, Code, Approval, List and Note. The gallery's new "Screen" page is the twin screen's counterpart (task 15): a `scaffold` with a `top_bar`, a scrolled form and tiles; tasks 6 to 13 add to it.
- [ ] **Step 1: Tests first:** `a_scaffold_puts_the_bar_above_the_body`; `a_scrolled_body_scrolls_under_a_fixed_bar`; `an_overlay_is_outside_the_scroll_view` (a `dialog` scrim covers the bar; the screen behind is hidden from accessibility); `snackbars_reach_the_scaffolds_host`; `the_offset_follows_both_ways`; `a_field_in_a_scrolled_body_stays_above_the_keyboard` (a bottom inset, `.safe_area()` at the root: the focused field's caret is revealed); `a_scaffold_at_rest_allocates_nothing`; in the gallery, `the_screen_page_opens_and_is_labelled`. Run: they fail.
- [ ] **Step 2: Implement**; the gallery page; `navigate_to_each_page_and_back` and `every_gallery_page_is_labelled` gain the page (named: a page was added). The gallery then has nine pages: `grep -rn '8 pages\|eight pages\|Page::ALL' AGENTS.md docs crates scripts benchmarks` and update each count (the host tests and `scripts/measure.sh` open pages by name; check they still find theirs). **Step 3:** regenerate (`scaffold`, `Scaffold` and its methods); run the checks; list the files.

**Done when:** the eight tests pass and the Screen page opens. Allocates: its boxes and closures at build, nothing after (no binding of its own beyond layout).

### Task 6: `top_bar` (tier 1; model: needs design judgment; size: medium) **Not blocked** (after tasks 2 and 5)

**Files:** `src/top_bar.rs` (new), `src/tests/builtins/top_bar.rs` (new), `crates/framebind-gallery/src/screen.rs`, `src/tests/screen_page.rs`, the list.

**Design:**
```rust
pub fn top_bar(title: impl Into<TextValue>) -> TopBar;
impl TopBar {
    pub fn back(self, nav: Navigator) -> Self;                    // an icon button named "Back" that pops
    pub fn subtitle(self, s: impl Into<TextValue>) -> Self;       // a caption under the title
    pub fn action(self, icon: IconData, label: impl Into<TextValue>, f: impl FnMut() + 'static) -> Self;
}
```
A centred row, gap `SPACE.m`, padded `SPACE.l` at the sides and `SPACE.s` above and below, so Back's 48 dp box starts at the content's edge (its 24 dp arrow sits 12 dp further in, as Material's navigation icon does). Title in `TypeRole::Headline`, a heading node. Back is an `icons::ARROW_LEFT` `icon_button` whose name is "Back" (Q3, decided), shown whenever `.back` is given. Actions at the end as `icon_button`s named by their labels; **at most two**; a third and later are left out with a `TopBarActionsCut` warning (`framebind_core::warn`, as `dialog`'s `DialogActionsCut`). Keyboard order: Back, the actions (the title is not a stop). 48 dp targets. The List screen's Refresh and Sign out are its two actions; Code and Note use Back.
- [ ] Tests first: `a_top_bar_title_is_a_heading`; `back_pops_and_is_named_back` (touch, Enter and an accessibility click each pop once); `back_lines_up_with_the_content_edge`; `actions_are_named_buttons_at_the_end`; `a_third_action_is_left_out_with_a_warning` (`App::take_warnings`); `a_subtitle_is_a_caption_under_the_title`; `tab_order_is_back_then_the_actions`; `the_bar_follows_dark_mode_and_font_scale_without_a_rebuild`; `a_top_bar_at_rest_allocates_nothing`. Run, implement, the gallery's Screen page uses it, regenerate (`top_bar`, `TopBar` and its methods), run the checks, list the files.

**Done when:** the nine tests pass. Allocates: up to two boxed handlers and the text readers at build; a press writes the button's press signal (an event, not a frame).

### Task 7: `show_when` (tier 1; model: prose or several files; size: small) **Not blocked**

**Files:** `src/show_when.rs` (new), `src/tests/builtins/show_when.rs` (new), `crates/framebind-gallery/src/widgets.rs` (`progress_card`: its private `shown_while` goes), the list.

**Design:** `pub fn show_when<V: View + 'static>(cond: impl Fn() -> bool + 'static, make: impl Fn() -> V + 'static) -> impl View`. `cond` runs in a `memo`, so `make` runs again only when the answer changes. A wrapper element holds a `dyn_children` binding over the memo; while hidden, its layout binding sets `Position::Absolute` and zero size, so a column's gap does not count the empty slot (absolutely placed children are laid out apart from the flow, `crates/framebind-layout/src/flex.rs`, `layout_absolute`; the implementer checks that gaps skip them, and if not, documents the gap). Hiding disposes the child's scope. No role. Shows "Signing in" and the stage messages.
- [ ] Tests first: `the_child_shows_while_the_condition_holds`; `hiding_disposes_the_childs_scope`; `an_unchanged_answer_rebuilds_nothing`; `a_hidden_child_takes_no_gap`; `show_when_at_rest_allocates_nothing`. Run, implement, the gallery uses it (its widgets page's private `shown_while` goes, as rule 13's section), regenerate, run the checks, list the files.

**Done when:** the five tests pass. Allocates: one memo at build; a changed answer builds or disposes the child (an event).

### Task 8: `Text::live`, `Text::name` and `caption` (tier 1; model: prose or several files; size: small) **Not blocked** (after task 3, same file)

**Files:** `src/text.rs`, `src/tests/builtins/live_text.rs`, `src/tests/builtins/caption.rs` (new), `crates/framebind-gallery/src/screen.rs`, the list.

**Design:** `pub fn live(self, live: Live) -> Self`; `pub fn name(self, name: impl Into<TextValue>) -> Self`; `pub fn caption(content: impl Into<TextValue>) -> Text` (`TypeRole::Caption` in `ColorRole::OnSurfaceMuted`). The text element keeps its one semantics binding (`Text::build`), which decides the role: with `live` or `name`, `Role::Label` with `value` the text, `label` the name, `live` as given, **whatever the type role** (a `Title` count is not a heading); without either, as today. No wrapper and no hidden child. Android names a label by its value alone (`docs/component-contract.md` §2). Approval's "The code changed" and the stage status lines are live.
- [ ] Tests first: `a_live_text_is_a_label_announced_politely`; `a_live_title_is_not_a_heading`; `a_named_text_has_its_name_and_its_value`; `a_live_text_is_read_once`; `a_live_change_needs_no_rebuild`; `a_text_without_live_or_name_is_unchanged` (the existing heading tests unedited); `a_caption_is_caption_type_in_the_muted_colour` (both themes); `a_caption_follows_font_scale_without_a_rebuild`. Run, implement, a live line and a caption on the Screen page, regenerate, run the checks, list the files.

**Done when:** the eight tests pass and the existing text tests pass unedited. Allocates: one `String` per semantics run (when the text's signal changes), as the text itself.

### Task 9: `Spinner::text` (tier 1; model: prose or several files; size: small) **Not blocked** (after task 3, same file)

**Files:** `src/progress.rs`, `src/tests/builtins/spinner_text.rs` (new), `crates/framebind-android/src/host/tests/frames.rs`, `crates/framebind-gallery/src/widgets.rs` (the loading row), the list.

**Design:** `pub fn text(self, t: impl Into<TextValue>) -> Self`. With it, a centred row (gap `SPACE.s`): the canvas, then the text in `TypeRole::Label`. The canvas keeps its node (`Role::ProgressIndicator`) named by the text; the text node is hidden; the row has no node. The visible words are the name (SwiftUI's `ProgressView("Loading")`). Without it the spinner returns its canvas as today. Ends P9's double reading.
- [ ] Tests first: `a_spinner_with_text_is_one_node_named_by_it`; `the_text_follows_font_scale_and_the_spinner_keeps_its_size`; `a_spinner_without_text_is_unchanged`; in `frames.rs`, `a_spinning_spinner_with_text_does_no_ui_heap_operations` (the shape of `a_spinning_spinner_does_no_ui_heap_operations`; a guard). Run, implement, the gallery's loading row uses it (its test `the_loading_row_is_read_once` fails first: two nodes today), regenerate, run the checks, list the files.

**Done when:** the four tests pass and the existing spinner tests pass unedited. Allocates: the row and text at build; the spinner's steps allocate nothing (host count 0).

### Task 10: `notice`, a message box (tier 1; model: needs design judgment; size: medium) **Blocked by N1** (its colours)

**Files:** `src/notice.rs` (new), `src/tests/builtins/notice.rs` (new), `src/theme.rs` (if N1 adds roles), `crates/framebind-gallery/src/screen.rs`, the list.

**Design:**
```rust
pub fn notice(message: impl Into<TextValue>) -> Notice;
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[non_exhaustive]
pub enum NoticeTone { Info, Danger }
impl Notice {
    pub fn tone(self, t: NoticeTone) -> Self;                       // Info by default
    pub fn action(self, label: impl Into<TextValue>, f: impl FnMut() + 'static) -> Self; // one text button
}
```
A box with `RADIUS.m` corners, padded `SPACE.m`, the message in Body (wrapping, never cut), an optional text button at the end. To accessibility services a `Role::Label` whose value is the message, `Live::Polite`, so a message that appears or changes is announced once; the button keeps its own node. Shown and hidden by the app with `show_when`. The app passes its fixed texts (§10.7); the widget never builds a text. Industry: Flutter `MaterialBanner`; Compose has no banner (apps use a `Surface` in `errorContainer`); SwiftUI none built in. Used by Start's sign-in messages, Account check's message and the list's load error.
- [ ] Tests first: `a_notice_is_a_live_label_read_once`; `a_changed_message_is_announced_again`; `a_danger_notice_uses_the_danger_roles` (both themes); `the_action_is_a_named_button`; `a_long_message_wraps_at_font_scale_2`; `a_notice_at_rest_allocates_nothing`. Run, implement, the Screen page shows both tones, regenerate, run the checks, list the files.

**Done when:** the six tests pass. Allocates: at build; a changed message makes one `String` per binding run (an event).

### Task 11: `labelled` (tier 1; model: prose or several files; size: small) **Not blocked** (after task 8)

**Files:** `src/labelled.rs` (new), `src/tests/builtins/labelled.rs` (new), `crates/framebind-gallery/src/screen.rs`, the list.

`pub fn labelled(caption: impl Into<TextValue>, content: impl View + 'static) -> Labelled`; `.below()` puts the caption under the content. A column: a `caption` above the content. **Accessibility (decided):** the caption stays its own label node, read just before the content (after, with `.below()`); merging another view's semantics is R-CORE-10's merged semantics (part J1), not something a widget can do over any content. The approval screen's device name.
- [ ] Tests first: `the_caption_sits_above_the_content`; `below_puts_it_under`; `the_caption_is_read_next_to_its_content`. Run, implement, the Screen page, regenerate, run the checks, list the files.

**Done when:** the three tests pass. Allocates: at build only.

### Task 12: `list_tile` (tier 1; model: needs design judgment; size: medium) **Not blocked** (after task 8)

**Closed on 2026-12-10 into the gallery redesign's task 6 (M10 a):** `list_section` and `list_row` take the place of `list_tile` (a tappable row is `Role::ListItem`, not `Role::Button`, so every row of a section has a position). Each test below maps onto one of task 6's, listed in that task's execution note in [the redesign plan](2026-12-09-gallery-redesign.md); the Screen page row moves to the gallery's Widgets page, its Controls section. The design below is kept as the record.

**Files:** `src/list_tile.rs` (new), `src/tests/builtins/list_tile.rs` (new), `crates/framebind-gallery/src/screen.rs` (a short `virtual_list` of tiles), the list.

**Design:**
```rust
pub const LIST_TILE_HEIGHT: f32 = 72.0; // virtual_list's fixed row height for a two-line tile
pub fn list_tile(title: impl Into<TextValue>) -> ListTile;
impl ListTile {
    pub fn subtitle(self, s: impl Into<TextValue>) -> Self;
    pub fn leading(self, v: impl View + 'static) -> Self;   // decoration: hidden
    pub fn trailing(self, v: impl View + 'static) -> Self;  // keeps its own node
    pub fn on_tap(self, f: impl FnMut() + 'static) -> Self;
    pub fn divider(self) -> Self;                           // a 1 dp Outline line at the bottom
}
```
Built as the gallery's `row_content` (`crates/framebind-gallery/src/list.rs`): `LIST_TILE_HEIGHT` tall (fixed, because `virtual_list` takes fixed row heights; variable heights are R-CORE-14), the title in Body and the subtitle as a `caption`, one line each with an ellipsis, padded `SPACE.l` at the sides; `Surface`, `SurfacePressed` while pressed (one visual binding over a press signal). With `on_tap`: one `Role::Button` node named by the title, focusable, Enter and Space tap. Without: a `Role::Label` with the title as its value, not a stop. The two lines are centred with no vertical padding: Body (16 dp × 1.3) and Caption (12 dp × 1.3) take 36.4 dp at font scale 1 (`theme.rs`, `TYPE_SCALE`), so they fit 72 dp up to font scale 1.97 and clip above it (`Env::font_scale` reaches 3). Fixed text-row heights are against contract §5: N3. The notes list's rows: the title and the date as subtitle (the app formats the date).
- [ ] Tests first: `a_tile_is_one_button_named_by_its_title`; `a_tile_taps_by_touch_enter_space_and_accessibility`; `pressing_shows_the_pressed_colour_without_a_rebuild`; `a_tile_is_list_tile_height_tall`; `a_tile_without_on_tap_is_a_label_not_a_stop`; `leading_is_hidden_and_trailing_keeps_its_node`; `the_divider_is_an_outline_line_at_the_bottom`; `a_tile_follows_dark_mode_and_bold_text_without_a_rebuild`; `tiles_in_a_virtual_list_at_rest_allocate_nothing`. Run, implement, the Screen page, regenerate, run the checks, list the files.

**Done when:** the nine tests pass. Allocates: each tile at its build (a row built as it scrolls in, as `virtual_list` does today); a press writes one signal.

### Task 13: `empty_state` (tier 1; model: prose or several files; size: small) **Not blocked** (after task 8)

**Files:** `src/empty_state.rs` (new), `src/tests/builtins/empty_state.rs` (new), `crates/framebind-gallery/src/screen.rs`, the list.

`pub fn empty_state(title: impl Into<TextValue>) -> EmptyState`; `.message(impl Into<TextValue>)`, `.icon(IconData)` (decoration, hidden), `.action(impl Into<TextValue>, impl FnMut() + 'static)` (one tonal button). A centred column (gap `SPACE.s`, padded `SPACE.l`): the icon in `OnSurfaceMuted`, the title in Headline (a heading), the message as a `caption`, the button. The app passes its own words (the website has a line of its own for an empty notes list). Industry: SwiftUI `ContentUnavailableView`; Flutter and Compose have none built in (the parity map lists it, `docs/flutter-parity.md` "Screen structure"). The notes list of an empty account.
- [ ] Tests first: `an_empty_state_has_a_heading_and_its_message`; `the_icon_is_hidden`; `the_action_is_a_named_button`; `it_centres_and_wraps_at_font_scale_2`. Run, implement, the Screen page, regenerate, run the checks, list the files.

**Done when:** the four tests pass. Allocates: at build only.

---

### Task 14: Documentation (model: prose or several files; size: medium) **Not blocked** (for what is built)

**Files:** the documents below. No code; the framework checks are skipped (say so). Each line describes the code as built; check every name with `grep`.
- [ ] `docs/guides/building-an-app.md`: §4 "The safe area" (the hand-built root, about line 264, becomes `.safe_area().background(ColorRole::Background)`); §5 and §6 (text takes a `&'static str`; the line "for fixed text write `|| "Save".to_owned()`" goes; the new widgets in §6's table); §7 (the slot at about line 366 becomes `navigator(|nav| home(nav))`); a screen built from `scaffold`, `top_bar`, `notice`, `list_tile`, `empty_state`; §16's complete app (the root at about line 666, its slot, its closures). Compile §16 in a scratch test (`cargo test --no-run`) and delete it.
- [ ] `docs/guides/app-agent-brief.md`, `docs/guides/extending.md` (their `navigator` and closure examples; extending §16 "Known limits": the show-while, root-handle and fixed-text rows removed).
- [ ] `docs/reference/framebind-widgets.md`: "Text" (`TextValue`, `live`, `name`, `caption`), "Containers" (`safe_area`), "Navigation" (the root), "Progress" (`Spinner::text`); new sections for `scaffold`, `top_bar`, `show_when`, `notice`, `labelled`, `list_tile`, `empty_state`. `docs/component-contract.md` "How to write a widget": text arguments take `impl Into<TextValue>`.
- [ ] `docs/flutter-parity.md`: `SafeArea` (line 149: `Flex::safe_area` in place of "Applied by hand as padding"), `Scaffold` (190), `AppBar` (191), `ListTile` (229), stack navigation (314: the root handle), the screen-structure line (621: empty state).
- [ ] The spec: §3.1 gains row **K** (built-in components for the app's screens; R-CORE-9's show-while, root push handle and fixed-text lines; depends on nothing; done when this plan's tasks are done), §3.2's graph `K ──► G`, §3.3's R-CORE-9 row moves those three lines from P3 to K.
- [ ] `docs/decisions.md`: Q5 as a decision: one twin screen for the composed pieces, a stated exception to the per-feature reading of rule 17 (D-TEST-09), with N1, N2 and N3 when answered. `docs/roadmap.md` R-CORE-9 and §2's "Screens and navigation"; `docs/status.md` (part K); the backlog `docs/plans/2026-11-11-mobile-review-backlog.md` lines 511, 512 and 516 marked built; `docs/README.md`'s row.
- [ ] This plan's "Where the work stands" and "Execution notes". List the changed files.

**Done when:** every document says what the code does, and no guide teaches the hand-written root, the root slot or the constant-string closure.

### Task 15: The native twin screen (model: prose or several files; size: medium) **Blocked by R-DX-7 part one** (the twin's pages and release baselines)

**Files:** a page in `benchmarks/android/app/src/main/java/dev/framebind/nativetwin/pages/` beside `HomePage.kt`, `ListPage.kt`, `PendingPage.kt`; JUnit tests if it gains logic. (**Changed 2026-11-20, [D-TEST-09](../decisions.md#d-test-09):** this is a Compose page in `benchmarks/android-compose` now; the platform-views twin is frozen.)

Q5's one screen, the gallery's "Screen" page in platform views only (R-DX-7): a `Toolbar` with a back arrow and two actions, a `ScrollView` form inside the system insets, a `ProgressBar` with a `TextView`, an `accessibilityLiveRegion` `TextView`, a message box, a `RecyclerView` of two-line rows, and an empty view.
- [ ] Tests first for logic outside the views; implement; build the twin (`benchmarks/README.md`); list the files.

**Done when:** the twin builds with the screen and its tests pass.

### Task 16: The native comparison on the phone **(controller, device; blocked until task 15, the release baselines and the maintainer's go-ahead)**

- [ ] Release against release (rule 17): frame time scrolling both Screen pages, frames at rest, the accessibility nodes (`uiautomator dump`), the look by eye with the maintainer; the focus check before every input (rule 16). Record `benchmarks/results/android/<date>-builtin-components.md`; a measure behind native is an open defect. Delete what was written on the phone.

**Done when:** the results file exists.

---

## Decided in this plan

1. `TextValue` is an opaque struct with three `From` impls and a crate-private reader, not the audit's public enum; constant text keeps core's one `String` per binding run (at build only).
2. Fallbacks: A (coherence fails: `TextValue::follow`); B (inference breaks more than the two `.into()` sites: old signatures plus an additive `label(&'static str)`).
3. `Navigator::push` keeps its signature; only the root changes.
4. **The controller's choices on the audit's recommendations, which the maintainer can change:** Q3, Back is an `ARROW_LEFT` icon button named "Back"; Q6, the safe area is applied once at the root, not in every `scaffold`; Q8, `Button::hug` is added and `column` keeps its default stretch (tier 3 here, so not built by this plan).
5. `Text::live` and `Text::name` decide the text's one semantics binding and win over the heading role.
6. `show_when` takes a closure, runs it in a memo, and takes no gap while hidden.
7. `Spinner::text`'s words are its accessible name; the text node is hidden.
8. `list_tile` has a fixed height (`LIST_TILE_HEIGHT`, 72 dp) for `virtual_list`; `leading` is decoration.
9. `top_bar` takes at most two actions; a third is dropped with a warning.
10. `labelled` keeps the caption as its own node; merging is R-CORE-10 (part J1).
11. `empty_state`'s layout (icon, heading, caption, one button), and `notice`'s shape, role and live state; only `notice`'s colours wait (N1).
12. `CHANGELOG.md` is created by task 3 with an "Unreleased (before 0.1.0)" heading; R-PKG-6 sets its policy later.
13. App-specific, staying in `../mobile/crates/memento-app`: the stage machine and its screens, the §10.7 texts, the date format of a tile's subtitle, the code's grouping into four, and the session's sign-out order.
14. The gallery changes at its root (task 1a), its navigator call (task 4), the new Screen page (tasks 5 to 13), and the two sites where a component replaces the gallery's own copy on the page that shows it (`shown_while` and the loading row, tasks 7 and 9); its other hand-written patterns (P2 to P24) are optional clean-up outside this plan.

## Needs the maintainer's word

| # | Question | Recommendation | Blocks |
| --- | --- | --- | --- |
| N1 | The message box's colours: (a) new theme roles `DangerContainer` and `OnDangerContainer` (Material 3's `errorContainer`; `ColorRole` and `Colors` are `#[non_exhaustive]`, so additive), with values for light and dark; or (b) no new role: `Danger` text and a 1 dp `Danger` border on `Surface` | (a), with the values chosen by the maintainer: a filled box reads as a message at a glance, and later screens (vault, sync errors) need the same role | Task 10, and so the Start, Account check and list messages |
| N3 | `list_tile`'s fixed 72 dp height, which clips its two lines above font scale 1.97, against contract §5 (no fixed heights for text rows): accept it as a recorded exception until `virtual_list` takes variable heights (R-CORE-14), or make the height follow `Env::font_scale` (the list rebuilt at a scale change) | Accept and record the exception: `virtual_list` takes fixed heights today, and 1.97 covers the platform's common largest setting (200 %) | Task 12's acceptance, not its build |

**N1, answered 2026-11-18 (the maintainer: "add color which suits it"):** option (a). `ColorRole::DangerContainer` and `ColorRole::OnDangerContainer` are added, with values from the same red family as the existing `danger` (light `Rgba(185, 28, 28, 255)`, dark `Rgba(248, 113, 113, 255)`). Light: container `Rgba(254, 226, 226, 255)`, on-container `Rgba(127, 29, 29, 255)`. Dark: container `Rgba(69, 10, 10, 255)`, on-container `Rgba(254, 202, 202, 255)`. The values are the controller's choice and one line each to change; task 10's tests compute the contrast of each pair and require at least 4.5 to 1. Task 10 is not blocked.

**N2, answered 2026-11-18 (the maintainer: the recommendation):** the approval code is drawn in the theme's `Title` style. No font is bundled. A monospaced role is a later decision of its own.

**N3, answered 2026-11-18 (the maintainer: the recommendation as revised that day):** `list_tile`'s height follows `Env::font_scale`; it is not a fixed 72 dp and no exception to contract §5 is recorded. Every row of one list has the same height, so `virtual_list`'s fixed-height model stands and R-CORE-14 is not needed. Task 12 provides a function that gives the tile height for a font scale (the two lines' line heights at that scale plus the vertical padding, never under 48 dp, the touch-target minimum of rule 13), and the list is rebuilt with the new height when the font scale changes: task 12 states how (a `dyn_children` or `show_when`-style rebuild keyed on the scale around the `virtual_list`, keeping the scroll position as a row index) and tests it at scales 1.0, 1.3, 2.0 and the largest the host reports: both lines fit their row at each, nothing clips, and a scale change rebuilds the list once and leaves no frame wanted at rest. `LIST_TILE_HEIGHT` as a constant is replaced by that function in the public API.
| N2 | The approval code's type: the theme's `Title` (no new font), or a monospaced role, which needs a bundled font (rule 3) | `Title`: the four groups of four already line up the characters the user compares; a font is a dependency question for later | Nothing in this plan; part G's Approval screen |

---

## Order and dependencies

**The app first:** task 1 ─► task 1a (the app's root on the new pieces), then the components in the order part G's stages need them; part F has no screens; part H's `Navigator::reset` follows task 4 in `nav.rs`; part I1a.s failure screen is the Kotlin shell.s (spec §12.2) and part J has no screen, so neither needs a task here.

```
Task 1 (safe_area) ─► Task 1a (app root, gallery root) ──────────────────┐
Task 2 (TextValue) ─► Task 3 (arguments) ─┬─► Task 1a step 3             │
                                           ├─► Task 4 (root handle) ─► H  ├─► Task 14 (docs)
                                           ├─► Task 8 (live, caption) ─┬─► 11, 12, 13
                                           └─► Task 9 (Spinner::text)  │
Task 2 ─► Task 5 (scaffold) ─► Task 6 (top_bar)   Task 7 (show_when)   │
N1 ─► Task 10 (notice)                                                  ┘
R-DX-7 part one ─► Task 15 (twin) ─► Task 16 (device)
```

| Component (task) | Unblocks |
| --- | --- |
| 1, 1a | the app's root (part A's shell, G's every stage) |
| 2, 3 | every screen's constant text |
| 4 | G's pushes from worker results; H's `Navigator::reset` |
| 5, 6 | G's Start, Code, Approval, List, Note |
| 7, 9 | G's Signing in, Account check, the list's loading |
| 8 | G's live status lines and captions |
| 10 | G's §10.7 messages |
| 11 | G's Approval (the device name) |
| 12, 13 | G's List |

- **Waves (no ordering edge within a wave):** wave 1: 1, 2, 7. Wave 2: 1a, 3, 5. Wave 3: 4, 6, 8, 9 (8 and 9 after 3: `text.rs`, `progress.rs`). Wave 4: 11, 12, 13; 10 when N1 is answered. Then 14.
- **Same file, so serial:** `text.rs` (2, 3, 8); `progress.rs` (3, 9); the gallery's `lib.rs` (1a, 4, 5) and `screen.rs` (5, 6, 8, 10 to 13); `../mobile/crates/memento-app/src/lib.rs` (1a and part A); `CHANGELOG.md` (3, 4).
- **Shared by every component task:** `src/lib.rs`, `src/tests/builtins.rs` (one line each) and the regenerated `docs/public-api/framebind-widgets.txt`: mechanical merges; the controller regenerates at the end of each wave and the review checks each task's names.
- **"Side by side" in one tree:** one task's red step (a test that does not compile) breaks the crate's build for the other, so a wave's tasks run one after another in any order in the one working tree, and at once only in separate worktrees, which the maintainer's global rules allow only when he asks.
- **Work in progress elsewhere:** the lint work rewrites every `#[allow]` (one in `containers.rs`'s `tuple_children!`, one `cfg_attr` in `src/lib.rs`) and adds `[lints] workspace = true` to each `Cargo.toml`: task 1 starts after it has left `containers.rs`, keeps its attribute lines, and runs clippy under its lint set; its three `#[non_exhaustive]` error enums are not used here. Part C's documentation task edits `docs/guides/building-an-app.md` §11, `docs/status.md` and `docs/roadmap.md`: task 14 edits other sections and reads each file again first. Part A's Gradle tasks touch no file here; part A's app shell owns `../mobile/crates/memento-app/` until task 1a.

## Execution notes

- **2026-11-18:** written from the audit, then re-scoped the same day on the maintainer's word (the app's screens drive the work; the gallery only shows each component). Departures from the audit: `TextValue` is opaque (task 2); `Navigator::push` keeps its signature (task 4); `labelled` merges no semantics (task 11); `show_when` takes no gap while hidden (task 7); `notice` and the promotion of `empty_state` are new (tasks 10, 13); `section_header`, the card gap, `padding_edges` and `Button::hug` left the plan (tiers 2 and 3).
- **2026-11-19, task 2, the probe (step 1):** the three `From` impls of `TextValue` are coherent: Fallback A is not needed. The probe (`crates/framebind-widgets/src/tests/builtins/text_value.rs`, `every_call_form_converts`) passes `impl Into<TextValue>` every form the plan lists, 14 in all, and each compiles. The `|| "x".into()` closure compiles too: the blanket impl is the only candidate for a closure type, so inference fixes its return type to `String`. The doctest written `compile_fail` for `let _: TextValue = (|| "x".into()).into();` failed with "Test compiled successfully, but it's marked `compile_fail`", so it is now a plain doctest. There is no break: Fallback B is not needed, and task 3's change of `crates/framebind-gallery/src/list.rs:139` and `docs/reference/framebind-widgets.md:734` to `"Delete"` is a simplification, not a fix.
- **2026-11-19, task 2, built:** `TextValue::reader` hands a closure value on as its own `Rc`, with no second wrapper. `Debug` prints `TextValue::Static { len }`, `TextValue::Owned { len }` or `TextValue::Closure`. The task's five tests read the text through the accessibility tree of an `App` over the crate-private `Text::from_value`; the call forms of the probe are one `each_form!` macro, so task 3 reuses them for each of the nine functions. Order: the in-tree probe needs `TextValue` and `Text::from_value` to compile, so `text_value.rs` and the storage change in `text.rs` and `lib.rs` were written before the probe could run; the probe's result above was recorded right after that run, before the `Debug` and the remaining checks.
- **2026-11-19, task 3:** no form broke, so the `CHANGELOG.md` entry states that the arguments are widened and no source break was found, in place of the plan's "the break; migration" wording; its migration line says none is needed. Beyond the plan's file list, the doc of `Snackbar` (`crates/framebind-widgets/src/snackbar.rs`) said these arguments take `impl Fn() -> String`; it now names `TextValue` (guideline 62). The decision is D-API-14. `cargo check --workspace --all-targets` in `framebind/` and in `../mobile/` compiled with no change to any other call site. The reference docs' `TextValue` section is task 14's.
- **2026-11-19, review of tasks 1 to 3 (approved with minors):** the widgets test that task 2 named `a_static_text_at_rest_allocates_nothing` counts no allocation (the crate forbids `unsafe`): it is now `a_static_text_at_rest_makes_no_node_layout_or_frame`, and the heap count is a host test of the old name in `crates/framebind-android/src/host/tests/frames.rs` (120 invalidated frames over `text("Still")`, 0 UI-thread heap operations). A text binding that read `frame_time()` made it fail with 1,200 (the widgets test passed under the same break). `each_form!` gained a closure typed only by `collect()`; it compiles. A test shows the nine arguments given a fixed text show it. A test pins that a nested `safe_area` counts the bars twice. The `TextValue` doc and D-API-14 say it is for labels, not secrets, and that a `String` is copied once into an `Rc<str>`; D-API-14 notes that the blanket closure impl rules out another generic `From<T>`.
- **2026-11-19, task 4:** the navigator keeps the root as a `Box<dyn Fn(Navigator) -> Box<dyn View>>`, so it boxes the root's view once per build of the root (a root that returns a `Box<dyn View>` is boxed twice; the root is built once). `NavigatorView` hands its own handle to the root screen's build. The gallery makes its state's signals in `gallery()` and builds a `Gallery` value from each handle it gets, so the root screen and the shell hold the same state with no slot. The test call in `nav/tests.rs`'s `fixture` dropped its `Box::new` along with the argument. The guides' and reference's `navigator` examples are task 14's.
- **2026-11-19, task 1a:** task 3 was done first, so steps 2 and 3 are one change: the app's root is `text("Memento")` from the start. The app's guard reads the name's accessibility bounds, which are in dp, and checks the name is centred between the bars, so a root without the safe area fails it. The gallery's guard reads the glyphs' bounds in px and the frame's clear colour in both themes. Each guard was seen to fail with `.safe_area()` removed and with `.background(..)` removed.
- **2026-11-19, review of tasks 4 and 1a (approved with minors, all fixed in the same round):** tests now cover a push during the root's build (applied: the pushed screen is on top at the first frame), a pop during it (refused), the navigator freed with its app (no cycle), and a root whose first build panics. That last test showed the doc's old claim was wrong: the root is not called again after a panic. The panic reaches the caller, and the navigator lives on and still pushes. The `navigator` doc now says so. A handle kept past its `App` panics when used, as every reactive handle does outside the runtime; the `Navigator` doc says so, in place of the review's "reads depth 0". Two `compile_fail` doctests pin that `Navigator` is neither `Send` nor `Sync`. The app and the gallery each have a test that new bars move the content with nothing rebuilt. `building-an-app.md` §4, §16 and its do and don't table, and `app-agent-brief.md`'s host-state example, teach `.safe_area().background(..)`; §16 was compiled and clippy-checked on 2026-11-19 in a scratch test, which was then removed. The `TextValue` section of `docs/reference/framebind-widgets.md` is written, and the nine signatures there take `impl Into<TextValue>`. Task 14's other reference sections (`Flex::safe_area`, the new components) remain.
- **2026-11-19, the open-items sweep (widgets):** outside this plan's tasks, Q7's card gap is built (`card` sets `Flex::gap(SPACE.s)`, O-61; a changelog entry), so tier 2's "card gap" line is done. Of task 14, done now for what is built (tasks 1 to 4 and 1a): the `TextValue` reference section and the signatures (fix round 1), `card`, `IconButton::enabled` and the three overlay warnings in `docs/reference/framebind-widgets.md`, the component contract's text-argument paragraph (an outside widget that needs the text as a `String` takes `impl Fn() -> String`: `TextValue` has no public reader), the backlog's three app-author lines, the spec's R-CORE-9 line. Left for task 14 with the components it describes: the spec's row K and its graph, `docs/decisions.md`'s Q5 entry, `docs/README.md`'s row, and the guides' sections on `scaffold`, `top_bar`, `notice`, `list_tile` and `empty_state`.
- **2026-12-06, tasks 5 and 7 built (uncommitted).** Task 5: `scaffold` and `Scaffold` (`top_bar`, `scroll`, `offset`, `overlay`, `snackbars`) in `src/scaffold.rs`; `scaffold` stores `column(body)` and shapes it in `build` (padding `SPACE.l` and gap `SPACE.m` inside the scroll view, or `grow(1.0)` without it), and builds the bar, the body and the overlays as children of one column that grows, wrapped in `snackbar_host` when asked. Task 7: `show_when` in `src/show_when.rs`; `make` runs under `untrack`, so only the memo's answer rebuilds the child. The layout check the plan asked for: the flex pass leaves an absolutely placed child out of the flow, so a hidden `show_when` takes no gap (`a_hidden_child_takes_no_gap`), and a `grow` the child asks for stops at the wrapper column (`a_childs_grow_stops_at_the_wrapper`); both are in the doc. Departures: (1) there is no new "Screen" page. A tenth page would move the Pages card's wrapped lines, where the host tests and the device scripts expect Widgets and Lab, and `scripts/` was out of reach for this work; the gallery's Widgets page is rebuilt on `scaffold` (`.top_bar`, `.scroll`, two `.overlay` dialogs, `.snackbars`), with the same layout it had, and its private `shown_while` is replaced by `show_when`, so the page counts stay at nine. The gallery test is `the_widgets_bar_stays_while_its_body_scrolls`; the plan's `the_screen_page_opens_and_is_labelled` is not written, and tasks 8 to 13 add their sections to a page of the maintainer's choice (the Widgets page or a new Screen page, with the page-count updates `AGENTS.md`, `docs/framework.md` and the gallery's doc list need). With the spinner hidden, the Progress card has one gap less than before, because the old `shown_while` left an empty box in the flow. (2) The heap count is in this crate: the widgets test binary installs the counting allocator, so `a_scaffold_at_rest_allocates_nothing` and `show_when_at_rest_allocates_nothing` use `TestApp::assert_steady`, which counts 0 heap operations over ten repainted frames and checks that no frame is wanted; no test was added to `crates/framebind-android`. (3) The plan's test `a_field_in_a_scrolled_body_stays_above_the_keyboard` is `a_scrolled_field_stays_above_the_keyboard` (rule 88, at most 8 words), and one test was added for each of: an unscrolled body filling under the bar, the padding and gap of a scrolled body, `offset` without `scroll`, a scaffold without `snackbars` having no host, and `theme_and_font_changes_rebuild_nothing` (build count 1 after dark mode, font scale 2 and bold text). The tests were written first and the first run failed to compile for the missing items; then breaking the code failed the tests that guard it (`snackbars` ignored, the bar dropped, `scroll` ignored, a hidden `show_when` kept in the flow, the memo removed, the gallery's `.scroll()` removed). The overlay, keyboard, at-rest and theme tests were not broken one by one. Task 6 was held for the name of its button method and is built in the next note. The `docs/guides/`, `docs/flutter-parity.md`, `docs/status.md`, `docs/roadmap.md` and `docs/decisions.md` lines for tasks 5 to 7 are task 14's and are not written; the reference sections `scaffold` and `show_when` and the changelog entry are.
- **2026-12-06, task 6 built (uncommitted), with the maintainer's names.** The plan's `TopBar::action(icon, label, f)` is `TopBar::icon_button(icon, label, f)`, and the warning kind `TopBarActionsCut` is `TopBarButtonsCut` (the maintainer's choice, 2026-12-06). Reason: a clickable part of a widget is a button (`AGENTS.md` rule 82; `Dialog::button`, `Snackbar::button`, `SwipeRow::button_label`), `button(label, f)` keeps its arguments on every widget so the icon one cannot take that name, and `icon_button` names the widget the bar builds. `src/top_bar.rs`; `MAX_BUTTONS` (2) is private, as the dialog's limit is; the subtitle is `text(..).style(Caption).color(OnSurfaceMuted)` inside the bar, since `caption` is task 8's. The tests (10, in `src/tests/builtins/top_bar.rs`) use a navigator with a pushed screen whose scaffold holds the bar; the plan's `a_third_action_is_left_out_with_a_warning`, `actions_are_named_buttons_at_the_end`, `tab_order_is_back_then_the_actions` and `the_bar_follows_dark_mode_and_font_scale_without_a_rebuild` are `a_third_button_is_left_out_with_a_warning`, `icon_buttons_are_named_buttons_at_the_end`, `tab_order_is_back_then_the_buttons` and `dark_and_font_scale_need_no_rebuild` (rule 88, and the rename), and `without_back_there_is_no_back_button` is added. Breaking the code (a limit of 3, a `Body` title, no padding, a Back that does not pop, a title without `grow`) failed the tests that guard each. The gallery shows the bar in a card on the Widgets page, not as that page's own bar: `navigate_to_each_page_and_back` finds each page's Back as the first tonal button quad, and Back of a `top_bar` is a plain icon button, so changing the page's bar would change a test that is not part of this task. Its test is `the_top_bar_card_buttons_act`; Back's popping is tested in `back_pops_and_is_named_back` (touch, Enter and an accessibility click).
- **2026-12-06, review of tasks 5 to 7, one fix round (uncommitted).** (1) The two theme tests counted only root builds, so a rebuild inside the widget passed. `assert_follows_theme_without_rebuild` (in `src/tests/builtins.rs`, used by `theme_and_font_changes_rebuild_nothing` and `dark_and_font_scale_need_no_rebuild`) also requires the reactive node and element counts to stay and the named nodes to keep their ids across dark mode, bold text and a font scale of 2. Seen failing with the title (top bar) and the scroll body (scaffold) rebuilt by a binding that reads dark mode. (5) Its bold step asserts that the glyphs move in the atlas (`uv`, as the dialog and button tests do); the fixture font gives the same widths in bold, so a width check failed. That step was not broken separately: no widget code decides it, the core does. (2) The name `TopBar::icon_button` is the fifth exception of rule 82 in `AGENTS.md`, with [D-API-22](docs/decisions.md#d-api-22); the changelog and the reference say it is an exception. (3) Two test names went from 9 words to 8 or fewer: `a_third_button_is_left_out_and_warns`, `the_top_bar_card_buttons_act`. (4) `a_long_title_wraps_between_the_buttons` tests the doc's sentence (several lines, between the buttons, the end button on screen, targets 48 dp); seen failing with `max_lines(1)`. (6) `Navigator::can_pop` is public, so Back's `enabled` is bound to it: Back is disabled on the root screen and enabled once a screen is pushed, with no new public name; `back_is_disabled_on_the_root_screen` fails without the binding. (7) The three doc lines over 100 columns are wrapped. (8) `MAX_BUTTONS` stays private, as `MAX_ACTIONS` of the dialog is: both are limits of 3 and 2 that an app cannot change, and making one public without the other would break the pair; rule 41 asks for a public constant only where an app can reach the limit. (9) The changelog entries no longer name the plan's part or task.
- **2026-12-08, task 8 built (uncommitted).** `Text::live` takes `framebind_core::LiveRegion` (the plan's `Live` is the name of the type in `accesskit`; core's is `LiveRegion`, so no type was added). A text with `live` or `name` binds one semantics node, `Role::Label` with the text as its value, the name as its label and the level as given, whatever the type role; without either the text is as before. `caption` is `text(..).style(Caption).color(OnSurfaceMuted)`. Android's adapter names a label by its value alone (`vendor/accesskit_android/src/node.rs`, `content_description`: a node whose label comes from its value reads its value), so there a named text is read by its words and the name is not spoken; the docs of `Text::name` and the reference say so, and the question for the maintainer is whether `name` should then not exist on a label, or give the node another role. Rule 65: the code was broken once per behaviour and the tests failed (live ignored, name dropped, value dropped, live level dropped, default live on, caption in the body type, caption in the body colour); not broken one by one: the at-rest tests and the dark mode and bold steps of the theme test (no widget code decides them). `assert_follows_theme_without_rebuild` in `src/tests/builtins/mod.rs` takes a measure (`height_of(Finder)`, or `glyph_height`) and a list of `Finder`s in place of a heading's label and a list of labels, because a plain text has no label to find it by; its two callers (`top_bar.rs`, `scaffold.rs`) changed their arguments only. Test names of rule 88: the plan's `a_named_text_has_its_name_and_its_value` is `a_named_text_has_name_and_value` and `a_caption_is_caption_type_in_the_muted_colour` is `a_caption_is_caption_type_and_muted`; added beyond the plan's list: `a_live_text_follows_theme_without_rebuild` and the at-rest tests of the live text and the caption.
- **2026-12-08, task 9 built (uncommitted).** With `Spinner::text` the spinner builds a row of the canvas and the words' text (a `Label`-type `Text` whose own semantics is bound hidden), `SPACE.s` apart and centred; the canvas is named by the words, and `Spinner::label` has no effect then (documented; `the_text_is_the_name_over_the_label`). The heap count is in this crate, as for tasks 5 and 7 (the test binary installs the counting allocator): `a_spinning_spinner_with_text_allocates_nothing` counts 0 heap operations over 512 display frames (about 68 spinner steps; 60 to 68 frames drawn), and `a_hidden_spinner_with_text_leaves_nothing_wanted` checks that nothing is wanted once the spinner is hidden; `crates/framebind-android`'s `frames.rs` has no new test. The gallery's loading row is `spinner().text("Loading…")`, so the progress indicator's name there is "Loading…" and not "Loading": `the_spinner_shows_and_steps` (called by `widgets_page_controls_do_what_they_say`) names it "Loading…" in its two lines, and `the_loading_row_is_read_once` is new; the `show_when` example in the reference shows the new line. A canvas gains one reactive node on its first repaint after a theme change (the plain spinner and a measured progress bar show it too, measured on 2026-12-08), which the helper reads as a rebuild: the spinner's theme test passes a dark mode round trip first. That is not a rebuild (element ids and the element count stay) and is not fixed here. Rule 65: the words' node left a label, the label winning over the text, no gap, no centring, the words reading the frame clock, and the text ignored each failed a test; not broken: `a_hidden_spinner_with_text_leaves_nothing_wanted`. Test names: `a_spinner_with_text_is_one_named_node` and `the_text_scales_and_the_spinner_keeps_size` are the plan's `a_spinner_with_text_is_one_node_named_by_it` and `the_text_follows_font_scale_and_the_spinner_keeps_its_size` at 8 words or fewer; added: `the_text_is_the_name_over_the_label`, `the_text_sits_beside_the_spinner`, `a_hidden_spinner_with_text_leaves_nothing_wanted`.
- **2026-12-08, task 11 built (uncommitted).** `labelled` is a column of the caption and the content, `SPACE.xs` apart, with the caption's own node (decision 10). Its tests were written together with the widget, so the red step is the widget's body stubbed (`cx.element()`): five of the six tests failed, the sixth is the at-rest test. Rule 65: `below` ignored, no gap and the caption as a plain text each failed a test. Added to the plan's three tests: `the_content_keeps_its_own_node`, the theme and font scale test and the at-rest test. `phone_app` in `src/tests/builtins/mod.rs` is the one phone-sized test app for the new tests.
- **2026-12-08, the gallery for tasks 8, 9 and 11.** There is no "Screen" page (see the 2026-12-06 note): the spinner with words is in the Progress card of the Widgets page and a new "Text" card (a live status line that "Save" changes, a caption, a labelled value) sits before the outside crate's card; `the_text_card_announces_what_it_says` tests it (seen failing before the card existed and with `.live` removed).
- **2026-12-08, task 13 built (uncommitted), with the maintainer's name.** The plan's `EmptyState::action(label, f)` is `EmptyState::button(label, f)` (the maintainer, 2026-12-08): rule 82 says a clickable part inside a widget is `button(label, f)`, as `Dialog::button` and `Snackbar::button` are, and `Dialog::action` and `TopBar::action` were renamed for it; no exception is recorded. `src/empty_state.rs`: a column (`align` and `justify` centre, `gap(SPACE.s)`, `padding(SPACE.l)`, `grow(1.0)`) of an unlabelled `Icon` (hidden by the icon widget itself; the private `ICON_DP` is 48, and the plan gave no size), the title at `Headline`, a `caption` and a tonal `button`. Rule 65: the icon labelled, the title in body type, no cross-axis centring, no main-axis centring, a button that does nothing and no padding each failed a test; the message in body type was not broken (no test reads its style). The gallery shows it in a new "Empty state" card before the outside crate's card. The Widgets page grew by the two new cards, so the end of the page no longer holds "With action": `widgets_page_builds_labelled_and_idle` (its last line) now looks for "Stronger", the page's last button, and the tests of the text and empty state cards scroll to their button. Tests: `an_empty_state_has_a_heading_and_its_message`, `the_icon_is_hidden`, `the_button_is_a_named_button`, `it_centres_and_wraps_at_font_scale_2` (the plan's four), plus `an_empty_state_follows_theme_without_rebuild` and `an_empty_state_at_rest_allocates_nothing`; the gallery's is `the_empty_card_shows_an_empty_state`.
- **2026-12-08, the review of tasks 8, 9, 11 and 13: one fix round (uncommitted).** (1) The vendored adapter reads a `Role::Label` node that has a name as "name, value" (`vendor/accesskit_android/src/node.rs`, `content_description`; a label with no name stays its value alone, with an empty value it is the name), the maintainer's decision of 2026-12-08, with a `PATCHES.md` row and `a_label_with_a_name_is_read_as_name_then_value` (seen failing first); the label case of `labels_text_inputs_and_label_only_nodes_keep_their_description_and_text` had a name and now has none, since a named label reads differently. `Text::name` is spoken on Android; `docs/component-contract.md` §2 says so. A consequence outside this crate: the widget pack's device badge (`examples/widget-pack`) is a label named "Device" whose value reads "Device: ...", so Android now speaks "Device, Device: ..."; it is not changed here. (2) **Decision 5 is updated (the maintainer, 2026-12-08):** `Text::live` alone keeps the text's own role (a live `Title` is a heading that is announced when it changes, any other live text is a label whose value is the text); only `Text::name` turns the text into one `Role::Label` node, whatever its style. `a_live_title_is_not_a_heading` became `a_live_title_stays_a_heading`, and `a_named_title_is_not_a_heading` and `a_live_heading_changes_without_a_rebuild` were added; the first and the last were seen failing before the change. (3) `Spinner::label` is an `Option`: an explicit label is the accessible name even with `text`, and the words stay hidden; without a label the words are the name, and without either it is "Loading". `the_text_is_the_name_over_the_label` became `an_explicit_label_names_the_spinner_with_text` (seen failing first). (4) `empty_state`'s docs and the reference say the boxes are centred and wrapped lines start at the start of their box, and `docs/status.md` lists the missing text alignment in `framebind-core` as an open item. (5) `the_message_is_a_muted_caption` reads the message's height and glyph colours against a `caption` and a body text. (6) `a_hidden_spinner_with_text_leaves_nothing_wanted` guards only that the row wrapping around the words leaves the spinner's own stop-when-unpainted behaviour in place; it does not test the spinner's ticker on its own. (7) `a_labelled_view_follows_theme_without_rebuild` pins the caption's id as well (the tree's one label). (8) The header comment of the gallery's `widgets.rs` is rewrapped to 100 columns. (9) The canvas's extra reactive node after the first theme change is an open item in `docs/status.md`. Rule 65 for this round: a heading that ignores `live`, a live label that is not bound, a live title turned into a label, a label ignored beside `text`, the message in body type and a caption rebuilt on a theme change each failed a test.

### Task 10 (2026-12-11)

- **Built (uncommitted).** `notice`, `Notice` (`tone`, `button`) and `NoticeTone` (`Info`, `Danger`, `#[non_exhaustive]`, `Info` the default) in `crates/framebind-widgets/src/notice.rs`. The box is a row: the message, a `text(..)` with `.live(LiveRegion::Polite)` in the tone's text colour that grows and shrinks and so wraps, and the button in a box that does not shrink (with both shrinking, a long message squeezed the button's label, which a test showed). Its corners are the theme's `radius.m`, not the constant `RADIUS.m`, so a look or a density changes them as a text field's do; padding `SPACE.m`, gap `SPACE.s`. No `announce` call: the live node is the announcement, so the message is spoken once.
- **Departures.** (1) The plan's `Notice::action(label, f)` is `Notice::button(label, f)`: rule 82 names a clickable part inside a widget `button(label, f)`, and `EmptyState::action` was renamed to `button` for the same reason (2026-12-08). The test name `the_action_is_a_named_button` is kept as the plan wrote it. (2) The button is a `button` with `ButtonVariant::Plain` and a crate-private `Button::on_container` that draws its label in the tone's colour (`Primary` for `Info`, `OnDangerContainer` for `Danger`) and its press in `FillPressed` (a `Plain` button presses to `SurfacePressed`, which in Soft equals `Fill`, the info box, so the press did not show; `the_button_shows_its_press_on_either_tone` covers it): `Primary` on the danger container is 2.99:1 in Glass's light theme, so the label takes the container's text colour and the 4.5:1 pair covers it. (3) `Info` draws `OnSurface` on `Fill` (N1 named no info roles; Soft's "text/fill" pair holds it at 4.5:1). (4) The gallery has no "Screen" page: a "Notice" card on the Widgets page (`crates/framebind-gallery/src/widgets.rs`) shows an info notice and a danger notice with a "Try again" button that counts its taps; a tuple of children holds at most twelve views, so the empty state card and the notice card share one slot of the scaffold, a `column` at the scaffold's own gap. Its test is `the_notice_card_shows_both_tones` in the new `crates/framebind-gallery/src/tests/accessibility/notice_card.rs`, which uses the Widgets page helpers of `widgets_page.rs`, now `pub(super)`. (5) Beyond the plan's six tests: `a_notice_follows_theme_without_rebuild`, `the_button_shows_its_press_on_either_tone`, and the contrast tests `danger_containers_meet_aa_contrast` in `src/tests/soft.rs` and in `framebind-look-glass/src/tests.rs`.
- **The colours (N1, option (a)).** `ColorRole::DangerContainer` and `OnDangerContainer`, with `Colors::danger_container` and `on_danger_container`, added at the end of the enum and the struct. The plan's values came from the old default look, which is gone; each look now sets its own, from its own reds, the same at both densities. Soft (Tailwind red): light `Rgba(254, 226, 226, 255)` red 100 with `Rgba(127, 29, 29, 255)` red 900, 8.20:1; dark `Rgba(69, 10, 10, 255)` red 950 with `Rgba(254, 202, 202, 255)` red 200, 11.16:1 (the plan's four values are these Tailwind steps). Glass (from `systemRed`, opaque, derived: Apple has no danger container and `notice` has no Glass twin, so no measure confirms them): light `Rgba(255, 231, 232, 255)` (the red at 0.12 over white) with `Rgba(166, 36, 39, 255)` (the red at 0.65 of its value), 6.14:1; dark `Rgba(73, 36, 38, 255)` (the dark red at 0.20 over the dark `Surface`) with `Rgba(255, 142, 143, 255)` (the red mixed 0.4 towards white), 6.09:1. No exception is recorded. The full colour sets: Soft's `LIGHT` and `DARK` in `soft.rs` and their copies in `src/tests/soft.rs`; Glass's `colors()` in `tokens.rs`, which starts from Soft's set and now sets both roles. The test looks (`src/tests/danger.rs`, `look.rs` and the others) and `examples/widget-pack` build no full set: they change roles of `theme(dark).colors`, so they keep Soft's values.
- **Rule 65.** The live level removed, the danger tone given the info roles, the button's label role removed, the press drawn in `Fill`, the button's box allowed to shrink, the message cut to one line, and the button's tap removed each failed a test; the gallery test failed with the notice card left out of the page.
- **Rule 17.** `notice`'s native twin is task 15's twin screen; nothing under `benchmarks/` changed.
