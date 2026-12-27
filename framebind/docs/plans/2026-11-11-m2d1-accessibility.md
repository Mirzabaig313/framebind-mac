# Milestone 2d-1: accessibility through AccessKit and TalkBack (implementation plan)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A blind user can use the whole gallery with TalkBack.
- Every button, text, heading, field, list, scroll view and screen is announced with a role and a label.
- Each can be reached by swiping, activated by a double tap, and scrolled with TalkBack's scroll actions.
- Fields can be read, edited and navigated by character, word and line.
- A masked password is read only as bullets. A password the user has chosen to show is read out, as Android's own password fields do.
- **Keyboard navigation:** a hardware keyboard or D-pad user moves between controls with Tab, Shift+Tab and the arrows, sees where focus is, and activates with Enter or Space.

**Architecture:**
- **`ui-core` owns accessibility.**
  - Elements gain *semantics*: a role, a label, a value and flags. Widgets set them, and text and editable elements derive theirs.
  - After each paint, `App` builds an `accesskit::TreeUpdate` from the element tree and the painted boxes (`App::hits`).
  - `App` also carries out `accesskit::ActionRequest`s (click, focus, scroll, set selection) through the same handlers that touch uses.
  - `accesskit` is platform-neutral, so desktop and iOS reuse all of this later. Their adapters (`accesskit_macos`, `_windows`, `_unix`) take the same `TreeUpdate`.
- **`platform-android` owns the bridge.**
  - The low-level `accesskit_android::Adapter` lives in `Host`. It doesn't use `InjectingAdapter`, which needs `Send` handlers, a delegate and a dex file.
  - Kotlin's `UiSurfaceView` returns an `AccessibilityNodeProvider` and forwards hover events. Each call goes 1:1 over JNI into the adapter.
  - Events the adapter queues are raised from a separate JNI call, after the `Host` borrow ends, because raising can call back into the provider.
- **Focus is split** (backlog O-I11). `Env::focus` becomes "the focused element", whatever it is. The keyboard target is derived from it: the focused element if it has a text input, otherwise none. An accessibility Focus action can then land on a button without the keyboard logic clearing it.
- **Secrets (maintainer's decision, 2026-11-11):**
  - **A masked password** is a `PasswordInput` whose value is our own bullets, one per grapheme. AccessKit's own masking skips passwords whose characters are all the same (`aaaa`), so we don't rely on it.
  - **A revealed password** is read to TalkBack as text, matching Android, where a shown password (`VISIBLE_PASSWORD`) is spoken. Its node becomes a `TextInput` holding the text.
  - **To keep that exposure short,** a revealed password masks itself again when its field loses focus or the app goes to the background. This closes backlog F-M11 here.
  - **On API 34+** the view is marked `ACCESSIBILITY_DATA_SENSITIVE_YES`, so only real accessibility tools (TalkBack, Switch Access, Voice Access) can read any of the app. On API 30–33 Android has no such control. That is a platform limit, recorded in the threat model in Task 9.

**Tech Stack:**
- Rust workspace `mobile/` and the Kotlin shell, as in 2c.
- **New, pinned exactly in `[workspace.dependencies]`:**
  - `accesskit =0.25.2` (for ui-core and platform-android);
  - `accesskit_android =0.9.1` (for platform-android; default features, so no `embedded-dex`);
  - `accesskit_consumer =0.39.2` (as a dev-dependency of ui-core: tests validate every `TreeUpdate` by building a consumer `Tree`, which panics on a malformed one).
- `accesskit_android` brings `jni 0.21.1` beside our `jni 0.22.4`. Both use `jni-sys 0.3.1`, already locked, so `jobject` is the same type in both. The `JNIEnv` pointer is cast.
- All three crates are MIT OR Apache-2.0.

**Spec:** `mobile/docs/specs/2026-11-09-rust-native-clients-design.md`:
- §3: `ui-core` holds the "accessibility tree (AccessKit)", and `ui-*` crates never mention Android.
- §5: "Accessibility from day one: every widget sets role and label by default, fed to TalkBack through AccessKit. Secret fields are marked sensitive."
- §4.3: the size budget.
- §7: secrets and least privilege.
- §9 row 2d: its exit check is the "TalkBack walk-through of the gallery".

Backlog: O-I11 in `mobile/docs/plans/2026-11-11-mobile-review-backlog.md`.

**Not in this plan** (separate 2d plans): golden screenshots (2d-2), the framework-hardening backlog (2d-3), and open-source preparation (2d-4).

## Global Constraints

- **Dependency rule (spec §3):**
  - `ui-*` crates never mention Android, JNI or Memento. `accesskit` types may appear in `ui-core`.
  - `accesskit_android`, `jni` and every Android constant (`AccessibilityNodeInfo`, `MotionEvent` actions) live in `platform-android` and Kotlin only.
- **`#![forbid(unsafe_code)]`** stays in every `ui-*` crate. The jni 0.21/0.22 bridging is in `platform-android/src/lib.rs`, the only module that already has `unsafe`.
- **New dependencies** are exactly the three above, at exact versions. Measure the arm64 `.so` growth in Task 9 against 3,413,960 B (2c's figure). The APK budget is at most 5 MB per phone (spec §4.3).
- **Coordinates:**
  - The tree's root (`Role::Window`) carries `Affine::scale(px_per_dp)`, and every other node's `bounds` are absolute dp from `Hit`.
  - `Hit` boxes are already absolute and clipped, so a child carries no transform of its own.
- **Ids:**
  - `NodeId(0)` is the window root.
  - Every other node gets its `NodeId` from an `App`-owned allocator keyed by `(ElementId, Part)`. `Part` is `Element`, `TextLine(u32)` or `Action(u32)`.
  - Allocated numbers are never reused within one `App`: the adapter maps them to Java virtual ids for good.
- **Every `TreeUpdate` is full:** all live, painted, not-hidden nodes, the root included, and `focus` is always set. The adapter tolerates full updates, and only builds one while TalkBack is active (`update_if_active`).
- **Secrets:**
  - **While masked,** a password node is `PasswordInput`, and its value and text runs hold `•` (U+2022), one per grapheme of the buffer, never its text.
  - **Only while revealed** does the node become `TextInput` with the text. That holds whether the masking comes from a secret buffer or from a secret config.
  - **Never:** no password text reaches `label`, `description` or a log in either state. A masked state never sends text in `TextChanged` events.
- **Hostile input:** every value from Java is checked in Rust before use: virtual ids, action codes, `Bundle` data and hover coordinates. A stale `NodeId` or one that doesn't exist makes an action return false, never panic. Every new JNI export is inside `guarded`.
- **Checks for every task:** `cargo fmt --all --check`, workspace clippy with no warnings, and `cargo test --workspace`. Tasks touching `platform-android` or Kotlin also run the NDK clippy and `./scripts/build-android.sh debug`.
- **Never commit or stage.** The maintainer commits. Each task's last step is "List changed files".

## Review Focus

1. **A masked password whose characters are all the same** (`aaaa`), or that holds `•`, must still show only our bullets in the tree and in events. After it has been revealed and masked again, no node may keep the text. The test goes in Task 4.
2. **TalkBack acting on a node that just disappeared** (a row scrolled away, a screen popped, a field removed) does nothing and returns false. The test goes in Task 5.
3. **Large text (font scale 3):** after a relayout the node bounds follow the new layout, and wrapped text lines get their own runs. The test goes in Task 4.
4. **Content outside the screen** (rows scrolled off, a screen covered by a pushed one, culled children) is absent from the tree. A virtual list still reports its full row count. The tests go in Tasks 3 and 6.
5. **Malformed calls from Java** (a negative or unknown virtual id, an unknown action, a selection beyond the text, NaN hover coordinates) are rejected with no panic and no change. The test goes in Task 8.

---

### Task 1: Split focus from the keyboard target (`ui-core`)

**Files:**
- Modify: `mobile/crates/ui-core/src/app.rs` (`sync_input`, about 1269-1289; `focused_input`/`input_of`, about 1250-1263).
- Modify: `mobile/crates/ui-core/src/view.rs` (`Env::focus` doc, about 57-76).
- Test: `mobile/crates/ui-core/src/text_input/tests.rs`.

**Interfaces:**
- **Produces** these `Env::focus` semantics: `Signal<Option<ElementId>>` means the focused element of any kind. It stays set while the element exists, and goes back to `None` only when the element is removed.
- **Produces** `pub(crate) fn input_target(&self) -> Option<ElementId>`: the focused element if it has a live `text_input`, otherwise `None`. `focused_input` and everything gating keyboard calls read through it.
- When focus moves to a non-text element, the keyboard hides (`HideKeyboard`) and any composition is finished, exactly as when focus becomes `None` today.
- **Produces** `Env::foreground: Signal<bool>` (true at start) and `pub fn set_foreground(&mut self, foreground: bool)` on `App`. Task 6 re-masks on it, and Task 8 drives it from the Activity's `onStart`/`onStop`.

- [ ] **Step 1: Write the failing tests:**
  - `focus_on_a_button_stays_and_hides_keyboard`:
    - focus a field (StartInput);
    - set `Env::focus` to a plain element with `on_tap`;
    - after `flush`, `focus` is still that element;
    - `take_requests()` contains `HideKeyboard`;
    - `ime_edit(Commit "x")` returns false.
  - `focus_on_removed_element_goes_back_to_none`.
  - `focus_from_button_back_to_field_restarts_input` (StartInput is queued again).
  - `set_foreground_updates_env` (it doesn't change focus).
- [ ] **Step 2: Run** `cargo test -p ui-core focus_`. Expected: the first test fails, because focus is reset to `None`.
- [ ] **Step 3: Implement.** Remove the reset at about 1280-1287 for elements that are still alive, keeping it for dead ones. Route the keyboard gates through `input_target`.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS, including every 2c field test.
- [ ] **Step 5: List changed files.**

---

### Task 2: Semantics on elements (`ui-core`)

**Files:**
- Create: `mobile/crates/ui-core/src/semantics.rs`.
- Modify: `mobile/crates/ui-core/src/{element.rs (an Element field), view.rs (BuildCx methods), lib.rs (exports)}`.
- Test: `mobile/crates/ui-core/src/semantics.rs` (`mod tests`).

**Interfaces:**
- **Produces** the semantic types (in `semantics.rs`, re-exported from the crate root):
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
  pub enum Role { #[default] Group, Label, Heading, Button, Switch, Image, ScrollView, List, ListItem, Dialog }
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
  pub enum Live { #[default] Off, Polite }
  #[derive(Clone, Debug, PartialEq, Default)]
  pub struct Semantics {
      pub role: Role,
      pub label: Option<String>,
      pub value: Option<String>,
      pub hidden: bool,          // this element and its subtree are left out
      pub disabled: bool,
      pub toggled: Option<bool>,
      pub selected: Option<bool>,
      pub live: Live,
      pub set_size: Option<usize>,      // on a List: the number of items, built or not
      pub position: Option<usize>,      // on a ListItem: zero-based index
  }
  ```
  Text inputs get their roles from their `InputConfig` in Task 4, not from `Role`.
- **Produces** these `BuildCx` methods:
  - `pub fn semantics(&mut self, e: ElementId, f: impl Fn() -> Semantics + 'static)`: reactive, like `bind_visual`. A change marks the tree for accessibility, not for layout or paint.
  - `pub fn on_activate(&mut self, e: ElementId, f: impl FnMut() + 'static)`: what an accessibility Click does when it's set, instead of the tap handlers.
  - `pub fn on_scroll_page(&mut self, e: ElementId, f: impl FnMut(ScrollStep) -> bool + 'static)`, with `pub enum ScrollStep { Back, Forward }`. Returns true when the view moved.
  - `pub fn a11y_action(&mut self, e: ElementId, label: impl Fn() -> String + 'static, f: impl FnMut() + 'static)`: an extra action shown to accessibility as a `Button` child of `e` with `e`'s bounds. It is the non-gesture route for swipe actions, because accesskit_android exposes no custom actions. It can be called several times per element.
- **Produces** these defaults, applied when no `semantics` was set:
  - a `text` element is `Label` with value = its content;
  - an element with `on_tap`/`on_tap_at`/`on_press` is `Button` with no label;
  - anything else is `Group`, which the adapter flattens.
- **Produces** `pub(crate) a11y_dirty: bool` on `Tree`, set by any semantics change, by `changed(_)`, and by any change to children or text.

- [ ] **Step 1: Write the failing tests:**
  - `semantics_binding_updates_and_marks_dirty`;
  - `defaults_follow_text_and_tap`;
  - `a11y_actions_are_kept_in_order`;
  - `handlers_are_replaced_like_on_tap` (the old handler is dropped with no borrow held).
- [ ] **Step 2: Run** `cargo test -p ui-core semantics`. Expected: FAIL (doesn't compile).
- [ ] **Step 3: Implement.** Store an `Option<Semantics>` plus the three handler slots on `Element`. Follow the existing `owned`/swap pattern from `on_tap` (view.rs about 324-332).
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 3: Building the tree (`ui-core`)

**Files:**
- Create: `mobile/crates/ui-core/src/a11y.rs` (the id allocator and the builder).
- Modify: `mobile/crates/ui-core/src/app.rs` (public methods, called after paint at about line 658), `Cargo.toml` (`accesskit`, and `accesskit_consumer` as a dev-dependency).
- Test: `mobile/crates/ui-core/src/a11y.rs` (`mod tests`).

**Interfaces:**
- **Consumes** `Semantics`, `Tree::a11y_dirty` (Task 2), `App::hits` (`Hit { id, origin, x, y, w, h }`, paint.rs about 24-33), and `Env::focus` (Task 1).
- **Produces** these `App` methods:
  - `pub fn accessibility_tree(&mut self) -> accesskit::TreeUpdate`: a full tree built from the last paint;
  - `pub fn accessibility_changed(&mut self) -> bool`: true once after any paint that followed a change to `a11y_dirty`. It clears the flag.
- **Produces** `pub(crate) struct A11yIds`, which maps `(ElementId, Part)` to a `NodeId` from a counter starting at 1, and back. Entries for dead elements are dropped on each build. Numbers are never reused.
- **The tree:**
  - The root is `NodeId(0)`, `Role::Window`, with its transform set to `Affine::scale(tree.scale)` and its bounds set to the viewport in dp. `TreeInfo::new(NodeId(0))` carries `toolkit_name` "memento-ui".
  - The nodes are the painted elements (those in `hits`), minus `hidden` subtrees and their descendants.
  - Parent links follow the nearest painted, not-hidden ancestor, and children keep paint order.
  - Bounds are the `Hit` box.
  - A `ScrollView` sets `clips_children`.
  - `focus` is `Env::focus` mapped to its node when that node is in the tree, otherwise the root.

- [ ] **Step 1: Write the failing tests.** Each builds an `App` and calls `accessibility_tree()`. Each also validates the result with `accesskit_consumer::Tree::new(update, false)`, which must not panic.
  - `tree_has_root_and_labels`: a column holding two texts and a tap element gives the root plus `Label` "a", `Label` "b" and `Button`. The bounds equal the painted boxes in dp, and the root transform is `scale(2.0)` at scale 2.
  - `hidden_and_culled_are_absent`: a `hidden` subtree, and a child scrolled fully out of a clipping scroll view, have no node.
  - `ids_are_stable_and_never_reused`: the same element keeps its `NodeId` across frames; a removed element's id doesn't come back for a new one.
  - `focus_maps_to_the_focused_node` (a button focused through Task 1's semantics).
  - `changed_only_after_a_change`: no change gives false, a semantics change followed by a frame gives true once.
- [ ] **Step 2: Run** `cargo test -p ui-core a11y`. Expected: FAIL.
- [ ] **Step 3: Implement.** Do one pass over `hits` with a set of the painted ids. Walk up the parents for the nearest included ancestor. Map `Role` to `accesskit::Role`: `Group` → `GenericContainer`, `Heading` → `Heading`, `Switch` → `Switch`, and so on. Set the toggled, selected, disabled, live, size-of-set and position-in-set properties from `Semantics`. Add `Action::Click` when an element has `on_activate` or tap handlers, and `Action::Focus` when it has a `text_input`.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 4: Editable text in the tree (`ui-core`)

**Files:**
- Modify: `mobile/crates/ui-core/src/{a11y.rs, editable.rs (a layout-lines accessor)}`.
- Test: `mobile/crates/ui-core/src/a11y.rs`.

**Interfaces:**
- **Consumes** the `text_input` slot's `InputConfig.kind`, the `EditBuffer` (`text()`, `selection()`, `is_secret()`) and the editable's painted layout lines.
- **The text input node:**
  - **Role** follows the `InputKind`: `Text` → `TextInput`, `Multiline` → `MultilineTextInput`, `Email` → `EmailInput`, `Url` → `UrlInput`, `Number` → `NumberInput`, `Secret { .. }` → `PasswordInput`.
  - **Label** comes from the element's `Semantics.label` (Task 6 sets it from the field's placeholder).
  - **A masked secret** (a secret buffer, or `Secret { revealed: false }`) is a `PasswordInput` whose value is one `•` per grapheme.
  - **A revealed secret** (`Secret { revealed: true }`) is a `TextInput` whose value is the text, as with any other field.
  - **Text runs:** one `Role::TextRun` child per laid-out line (`Part::TextLine(i)`), with its line box as bounds. Each run's value is its slice of the value. `character_lengths` holds each grapheme's UTF-8 length; a grapheme over 255 bytes is split into chars, so every entry fits a `u8`. `word_starts` holds word starts, empty for a secret.
  - **Selection** is the buffer's selection mapped to `TextPosition { node: run, character_index }`.
  - **Actions** are `Focus`, `Click` and `SetTextSelection`.
- **Produces** `pub(crate) fn a11y_text_position(byte: usize) -> (line, char_index)` and its inverse, both on the editable's layout. The secret value uses the same grapheme count, so positions line up.

- [ ] **Step 1: Write the failing tests:**
  - `field_node_has_role_value_runs_and_selection`: "hello world" in a 60 dp wide multiline field wraps to two runs. The selection of "world" maps to run 1, chars 0..5.
  - `masked_secret_never_holds_text` (Review Focus 1): buffers "hunter2", "aaaa" and "••••", plus a plain buffer in a masked secret config. Every value and run value is `•` × the grapheme count, the role is `PasswordInput`, and no node contains "hunter2" or "a".
  - `revealed_secret_is_readable_then_masked_again`:
    - revealed "hunter2" is a `TextInput` with value "hunter2";
    - after masking it again and a frame, the next update has `PasswordInput` with "•••••••", and no node in it contains "hunter2".
  - `font_scale_three_relayouts_runs` (Review Focus 3): after `set_font_scale(3.0)` and a frame, the run bounds follow the new lines and the run count grows.
  - `emoji_and_long_graphemes_fit_u8`: "👍🏽" and a 300-byte cluster give valid `character_lengths`, accepted by the consumer.
- [ ] **Step 2: Run** `cargo test -p ui-core a11y`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 5: Carrying out actions (`ui-core`)

**Files:**
- Modify: `mobile/crates/ui-core/src/{a11y.rs, app.rs}`.
- Test: `mobile/crates/ui-core/src/a11y.rs`.

**Interfaces:**
- **Produces** `pub fn accessibility_action(&mut self, req: accesskit::ActionRequest) -> bool` on `App`. It is true when something ran. A target unknown to `A11yIds`, dead, or not in the last tree returns false, as does any unsupported action. It flushes like a tap does.
  - **`Click`:**
    - with `on_activate` set, that handler runs;
    - otherwise the tap handlers run at the element's centre, reusing the private `call_both` (app.rs about 428-534);
    - an `a11y_action` node runs its own closure;
    - a text input focuses itself, as `Focus` does.
  - **`Focus`** sets `Env::focus = Some(element)`. For a text input that starts input (StartInput, then ShowKeyboard).
  - **`ScrollUp`/`ScrollLeft`** call `on_scroll_page(ScrollStep::Back)`, and **`ScrollDown`/`ScrollRight`** call it with `Forward`. The handler is found on the target or its nearest ancestor that has one.
  - **`SetTextSelection`** maps both positions back to byte offsets and calls `buffer.select(anchor, focus)`, clamped. A secret maps through the bullet positions.
  - Every other action is ignored.

- [ ] **Step 1: Write the failing tests:**
  - `click_runs_tap_or_activate`;
  - `focus_action_focuses_a_button_and_a_field` (the field queues StartInput);
  - `scroll_action_reaches_nearest_scroller`;
  - `set_selection_selects_text`;
  - `stale_or_unknown_target_returns_false` (Review Focus 2): remove the element and act on its old id, act on `NodeId(999_999)`, and act on a hidden node. All return false and nothing panics.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 6: Semantics in the widgets (`ui-widgets`)

**Files:**
- Modify: `mobile/crates/ui-widgets/src/{button.rs, text.rs, containers.rs, scroll.rs, list.rs, swipe.rs, nav.rs, field.rs, field_menu.rs}`.
- Test: `mobile/crates/ui-widgets/src/tests.rs`.

**Interfaces:**
- **Consumes** Task 2's `BuildCx::{semantics, on_activate, on_scroll_page, a11y_action}`, and Tasks 3–5's `App::{accessibility_tree, accessibility_action}`.
- **Produces:**
  - **`button`:**
    - `Role::Button`, labelled with its label.
    - The label text child is `hidden`, so the label is read once.
    - With no `on_tap` it is `disabled`.
    - It gains `.selected(impl Fn() -> bool)`, used by the theme chooser.
  - **`text`:** `TypeRole::{Title, Headline}` → `Heading`, everything else → `Label`.
  - **`spacer`, `divider`:** `hidden`.
  - **`scroll_view`:** `Role::ScrollView`. `on_scroll_page` moves the offset by one viewport length less 48 dp, clamped, and stops a fling. It returns false at the end.
  - **`virtual_list`:**
    - `Role::List` with `set_size: Some(len())`.
    - Each built row is a `ListItem` with `position: Some(i)`.
    - Scrolling forward builds the next rows, through the list's own scroll view.
  - **`swipe_row`:** a new `.action_label(edge: SwipeEdge, label: impl Fn() -> String)` adds an `a11y_action` that runs that edge's `on_swipe`. A swipe edge with no label gets "Swipe start" or "Swipe end".
  - **`navigator`:** screens that are covered or parked are `hidden`, and the top screen is a `Group`.
  - **`text_field`, `secret_field`:**
    - The field element's `Semantics.label` is the placeholder.
    - `on_activate` does what a tap does: focus, then show the keyboard, with the caret at the end.
    - The hint text is `hidden`, because the label already holds it.
  - **The eye button:** `Button`, `toggled: Some(revealed)`, always labelled "Show password" (Material's pattern: TalkBack says "Show password, toggle button, checked" while revealed).
  - **Re-masking (backlog F-M11):** `secret_field` sets `revealed` back to false when `Env::focus` leaves its field, when a press (a touch or an accessibility click, `Env::press`) lands outside the field, its eye, handles and menu, and when `Env::foreground` turns false.
  - **`field_menu`:** the handles are `hidden`, and the menu's buttons keep their labels.

- [ ] **Step 1: Write the failing tests.** Each uses `App::accessibility_tree` on a small app.
  - `button_is_labelled_once_and_clickable`: one `Button` "Save", no separate `Label` "Save", and `accessibility_action(Click)` runs the tap.
  - `virtual_list_reports_full_count` (Review Focus 4): 10 000 rows, about 12 nodes built; the `List` reports `size_of_set` 10 000 and the rows carry their positions.
  - `scroll_page_moves_and_stops_at_end`.
  - `swipe_row_has_an_action_button`: clicking it runs `on_swipe(End)`.
  - `covered_screen_is_absent` (Review Focus 4): push B over A, and none of A's labels are in the tree.
  - `secret_field_eye_is_a_toggle`:
    - the eye starts toggled false and labelled "Show password", with the field a `PasswordInput` of bullets;
    - click it: the eye is toggled true, still labelled "Show password", and the field is a `TextInput` with the text.
  - `revealed_secret_masks_on_focus_loss_and_background`:
    - reveal, then focus another field: masked;
    - reveal again, then `set_foreground(false)`: masked;
    - in both cases the tree goes back to bullets.
  - `field_click_focuses_with_caret_at_end`.
- [ ] **Step 2: Run** `cargo test -p ui-widgets`. Expected: the new tests fail.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 7: Keyboard focus traversal and the focus ring (`ui-core`, `ui-widgets`)

Hardware keyboards and D-pads already work in fields (2c). This task lets them reach every control, not only fields. It closes the 2c gap "Up/Down are always handled, so the D-pad can never leave a field" (backlog T5).

**Files:**
- Modify: `mobile/crates/ui-core/src/{app.rs (key routing), a11y.rs (focus order), semantics.rs}`.
- Modify: `mobile/crates/ui-widgets/src/{button.rs, field.rs, swipe.rs}` (focus ring, focusable).
- Test: `mobile/crates/ui-core/src/a11y.rs`, `mobile/crates/ui-widgets/src/tests.rs`.

**Interfaces:**
- **Consumes** Task 1's focus, and Tasks 3 and 5's tree and actions.
- **Produces:**
  - **Focusable elements** are those whose tree node supports `Click` or `Focus`. Hidden ones aren't, and neither are ones that aren't painted.
  - **Focus order** is tree order (paint order, depth first), which is reading order for our layouts.
  - **`App::key` routing:**
    - `Tab` moves focus to the next focusable element and `Shift+Tab` to the previous one, wrapping.
    - On a one-line field, `Up` or `Down` moves focus to the previous or next element instead of being swallowed. A multiline field keeps them for caret movement, except on its first or last line, where they move focus.
    - `Enter` or `Space` on a focused non-text element runs its Click (Task 5's path).
    - Focus that moves off screen inside a scroll view reveals it through the existing `on_reveal`.
    - Keys go on being reported as unhandled when nothing is focusable, so Back and the system still get them.
  - **`Semantics`** gains `focus_ring: bool` (default true for buttons). `ui-core` paints a 2 dp outline in the element's `Visual` border colour role `primary`, offset 2 dp, only while it is focused **and** the last input was a key (not touch), as on Android.
  - **`text_field`** keeps its own 2 dp `primary` border as its focus indication.

- [ ] **Step 1: Write the failing tests:**
  - `tab_cycles_through_buttons_and_fields`: three buttons and a field. Tab ×4 visits them in order and wraps; Shift+Tab goes back.
  - `dpad_leaves_a_one_line_field`.
  - `dpad_moves_caret_inside_multiline_until_edge`.
  - `enter_and_space_activate_a_focused_button`.
  - `focus_ring_only_after_key_input`: the ring is painted after a Tab, and gone after a tap.
  - `tab_reveals_focused_child_of_scroll_view`.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: List changed files.**

---

### Task 8: The Android bridge (`platform-android` + Kotlin)

**Files:**
- Create: `mobile/crates/platform-android/src/a11y.rs` (the handlers that wrap `App`, and the queued events).
- Modify: `mobile/crates/platform-android/src/{host.rs, lib.rs (JNI exports and jni 0.21 bridging)}`, `mobile/crates/platform-android/Cargo.toml`, `mobile/Cargo.toml` (workspace deps).
- Modify: `mobile/android/app/src/main/java/me/mementosite/app/{UiSurfaceView.kt, NativeBridge.kt, MainActivity.kt}`.
- Test: `host.rs` tests, and `a11y.rs` tests (Rust only; the Kotlin is checked with TalkBack in Task 9).

**Interfaces:**
- **Consumes** `App::{accessibility_tree, accessibility_changed, accessibility_action}`.
- **Produces, in `Host`:**
  - **The `adapter: accesskit_android::Adapter` field** (`Adapter::default()`).
  - **The `pending: Option<QueuedEvents>` field**, merged when several are queued.
  - **After each `frame`:** if `app.accessibility_changed()`, then `pending ← adapter.update_if_active(|| app.accessibility_tree())`.
  - **Two private handler structs over `&mut App`.** `ActivationHandler::request_initial_tree` returns `Some(app.accessibility_tree())`. `ActionHandler::do_action` calls `app.accessibility_action` and sets `frame_due`.
- **Produces these JNI exports** (Kotlin `NativeBridge`). Each runs on the UI thread inside `guarded`. The jni 0.21 objects are made with `jni21::JNIEnv::from_raw(env.as_raw().cast())` and `jni21::objects::JObject::from_raw(view.as_raw())`, and never outlive the call.
  ```kotlin
  @JvmStatic external fun nativeA11yNodeInfo(host: Long, view: View, virtualId: Int): AccessibilityNodeInfo?
  @JvmStatic external fun nativeA11yFindFocus(host: Long, view: View, focusType: Int): AccessibilityNodeInfo?
  @JvmStatic external fun nativeA11yAction(host: Long, virtualId: Int, action: Int, arguments: Bundle?): Boolean
  @JvmStatic external fun nativeA11yHover(host: Long, action: Int, x: Float, y: Float): Boolean
  /** Raises the events queued by any call above or by a frame. Call after each of them, outside any Rust borrow. */
  @JvmStatic external fun nativeA11yFlush(host: Long, view: View)
  ```
  - **Checks:** `virtualId` must be -1 or in 0..=i32::MAX; any other value returns null or false. Hover returns false for non-finite `x` or `y`, and for actions other than 7, 9 and 10.
  - **Actions:** `PlatformAction::from_java` returning `None` returns false.
- **Kotlin:**
  - **`UiSurfaceView.getAccessibilityNodeProvider()`** returns one cached `AccessibilityNodeProvider`:
    - `createAccessibilityNodeInfo(id)` calls `nativeA11yNodeInfo`;
    - `findFocus(type)` calls `nativeA11yFindFocus`;
    - `performAction(id, action, args)` calls `nativeA11yAction`, then `afterCall(true)`, then `nativeA11yFlush`.
  - **`dispatchHoverEvent(e)`:** when `nativeA11yHover` is true, flush and return true; otherwise return `super`.
  - **`MainActivity.scheduleFrame`** calls `nativeA11yFlush(host, view)` after `drainRequests()`.
  - **In `UiSurfaceView` init**, on API 34+: `setAccessibilityDataSensitive(View.ACCESSIBILITY_DATA_SENSITIVE_YES)`.
  - **`MainActivity.onStart`/`onStop`** call a new `nativeForeground(host, Boolean)`, which goes to `Host::foreground`, then to `App::set_foreground` (Task 1).
  - **The hardware Tab key** (`KEYCODE_TAB`) maps to `Key::Tab` through the existing `nativeKey`. Unhandled keys still fall through to `super`.

- [ ] **Step 1: Write the failing tests** (Rust):
  - `initial_tree_comes_from_the_app`;
  - `action_handler_reaches_app_and_schedules_frame`;
  - `frame_updates_only_when_changed`. While the adapter is inactive, no tree is built, so the test counts calls to the factory.
  - `bad_values_are_rejected` (Review Focus 5): virtual ids -2 and `i32::MIN`, hover NaN, unknown hover action 3. Use the pure validation helpers in `a11y.rs`; the JNI layer calls the same helpers.
- [ ] **Step 2: Run** `cargo test -p platform-android a11y`. Expected: FAIL.
- [ ] **Step 3: Implement** the Rust side, then the Kotlin side.
- [ ] **Step 4: Run** `cargo test -p platform-android`, the NDK clippy, and `./scripts/build-android.sh debug`. Expected: PASS and an APK.
- [ ] **Step 5: List changed files.**

---

### Task 9: Gallery labels, size, threat model and the TalkBack walk-through

**Files:**
- Modify: `mobile/crates/ui-gallery/src/{lib.rs, home.rs, list.rs, gestures.rs, motion.rs, fields.rs}`.
- Modify: spec §4.3 (the measured `.so` size), spec §7.3 (threat model) and this plan (execution notes and checklist).
- **Spec §7.3 gets three lines:**
  - Accessibility services read what is on screen.
  - On API 34+ only accessibility tools can, through the data-sensitive flag.
  - On API 30–33 any enabled accessibility service can. That is an Android limit that no app can close, and it is the same for every Android app. A revealed password is readable to them while revealed, and it re-masks on focus loss and on background.
- **Also update `docs/SECURITY.md`'s mobile notes** if it has any. Otherwise record this in spec §7.3 only.
- Test: `mobile/crates/ui-gallery/src/tests.rs`.

**Interfaces:**
- **Consumes** everything above.
- **Produces:**
  - **The footer stats line** is `hidden`. It changes every frame and would never stop being announced.
  - **The top bar's Back** is labelled "Back".
  - **The theme chooser's buttons** are `selected` for the current theme.
  - **The List page's rows:**
    - each row carries `.action_label(SwipeEdge::End, || "Delete".into())`;
    - its tap is reached through Click;
    - the header line is `Live::Polite`.
  - **The Gestures page:**
    - the long-press target gains `on_activate` (the same effect);
    - the draggable card gains an `a11y_action` "Move to centre".
  - **The Fields page:** the echo line is a `Label` and never contains the password. The 2c test `password_never_reaches_the_echo_line` already covers this, so extend it to the tree.

- [ ] **Step 1: Write the failing tests:**
  - `every_gallery_page_is_labelled`: for each page, every `Button` and text input node has a non-empty label, and the consumer accepts the tree.
  - `password_in_the_tree_only_while_revealed`: type "hunter2" on the Fields page.
    - Masked, no node contains it.
    - Revealed, only the password field's own node and runs contain it. The echo line and every label still don't.
    - After Tab to the next field, no node contains it again.
  - `list_rows_offer_delete`.
- [ ] **Step 2: Run.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** all the checks, then `./scripts/build-android.sh release --allow-screenshots`.
  - Record the stripped arm64 `.so` size and its difference from 3,413,960 B in spec §4.3.
  - Copy the APK to `~/Downloads/memento-m2d1-gallery.apk`.
- [ ] **Step 5: Write the TalkBack checklist** into the execution notes:
  - **Navigation:** swipe through every Home control, and check each says its role and label once. Open each page, and come back with Back and with the system back gesture.
  - **Explore by touch** over the buttons and the fields.
  - **List:** scroll with the two-finger swipe, check the position is announced ("item 5 of 10 000"), and delete a row through the actions menu.
  - **Fields:**
    - double tap a field: the keyboard opens and typing is echoed;
    - read by character, word and line in Note;
    - select text with TalkBack's text-selection mode.
  - **Password:**
    - masked, typing says "bullet" (or nothing) per character, never the letter;
    - Show: the eye then reads "Show password, checked", and the password is read out;
    - leave the field, or switch apps and come back: it is masked again and read as bullets;
    - the clipboard rules hold.
  - **Hardware keyboard or D-pad:**
    - Tab and Shift+Tab go through every control in order, with a visible ring on buttons;
    - Enter and Space activate;
    - the arrows leave a one-line field;
    - TalkBack follows the focus.
  - **Theme:** the chooser says "selected" on the current theme.
  - **Large text:** set font size to the largest and display size to the largest, then repeat a short walk.
  - **Third-party services:** with any third-party accessibility app installed (not a tool), on Android 14 and later it should see nothing of the app.
- [ ] **Step 6: List changed files.**

---

## Not in this plan

- **Golden screenshots on lavapipe:** plan 2d-2.
- **The rest of the 2d backlog** (O-I8–I10, the ui-core, ui-text and render minors, the text-editing follow-ups): plan 2d-3.
- **Open-source preparation:** plan 2d-4.
This plan leaves no gap of its own open:
- **Swipe actions:** accesskit_android 0.9.1 has no labelled custom actions, so they are fully reachable as `a11y_action` buttons (Task 2), which TalkBack lists and activates like any button.
- **Live announcements:** `Live::Polite` is in place (Task 2) and used by the List header (Task 9). Toasts and errors use it when they arrive with the app screens.

**Platform limit, not ours to close:** Android 11–13 have no way to hide an app from non-tool accessibility services. It is recorded in the threat model (Task 9).

---

## Execution notes (2026-11-12)

Tasks 1–8 (with 8b, the patched `accesskit_android` in `mobile/vendor/`) were built and reviewed task by task; Task 9 (the gallery's labels, the size, the threat model and this checklist) waits for its review. `cargo test --workspace`: 976 passed, 0 failed, 1 ignored (a test that needs a system emoji font). fmt and clippy (`-D warnings`, also for arm64) are clean. The release APK (`./scripts/build-android.sh release --allow-screenshots`) is `~/Downloads/memento-m2d1-gallery.apk`, 8,674,269 B with both ABIs. The size and the counts are from the last build, after the Task 9 review's and the final review's fixes.

**Size.** Stripped arm64 `.so`: 4,035,064 B, up 621,104 B (+0.62 MB) from 2c's 3,413,960 B, under the 1 MB flag (spec §4.3). New in it: `accesskit` 0.25.2, the vendored, patched `accesskit_android` 0.9.1, `jni` 0.21.1 (beside our 0.22.4), `cesu8` and `uuid`, plus the framework's own accessibility code. LTO mixes them, so their shares were not measured separately (that would need one release build per crate). The `windows-*` crates in the lock are Windows-only and not in the APK. About 4.1 MB of the 5 MB per-phone budget is now used, with SQLite still to come.

### Task 9: the gallery

- **Footer.** The statistics line is `hidden` (the footer element, so its whole subtree): it changes every frame and would be announced without end.
- **Back** is the top bar's `button("Back")`, already named; a test checks it on every page.
- **Theme chooser.** Each button is `selected` while its mode is the current one. TalkBack says "selected" on it; nothing changes on screen.
- **List.**
  - Each row is a `Button` named by its title alone ("Row 5"); its title and subtitle are `hidden`. The subtitle ("Item 5 of 10000 · tap, or swipe right to delete") is for sight: TalkBack announces the position itself, and a service user deletes with the row's Delete button, not a swipe. A click taps the row (no `on_activate`: ui-core's click falls back to the tap handler).
  - `swipe_row(..).action_label(SwipeEdge::End, || "Delete".into())`: a `Delete` button on each row. accesskit_android has no custom actions, so it is its own TalkBack stop after the row, not an entry in TalkBack's actions menu; from a keyboard, the context-menu key opens the row's action sheet.
  - The header line is a `Label` with `Live::Polite`, so a tap or a delete is announced.
- **Gestures.**
  - The long-press target is a `Button` named by what it shows ("press and hold here", then "long-pressed"); its text is `hidden`, and its name change is announced (`Live::Polite`). `on_activate` runs the same hold, so a service's click and Enter or Space from a keyboard reach it (it is now a keyboard stop).
  - The drag card is one `Button` stop named "Draggable card. Activate to move to centre"; its two texts are `hidden`. Its `on_activate` (a service's click, or Enter or Space after Tab) puts the card at rest in the middle of its area, and it springs back as after a release. The brief asked for an `a11y_action` "Move to centre"; that is not a keyboard stop (Task 7's rule), so the card takes `on_activate` instead and has no separate action button.
- **Tap counts** (Home's counter, the Gestures page's taps) are in Title type, which made them headings named "0". They are now a `Label` announced on change (`Live::Polite`, through the gallery's `count_line`), so a double tap on "+1" is heard, and heading navigation no longer stops on a number.
- **Motion and Text pages:** unchanged. Their buttons are named, their labels read their text, and the moving boxes are plain groups that services skip.
- **Fields.** The echo line is a `Label` that reads as the line does, so the password never reaches it. `password_never_reaches_the_echo_line` now also checks the tree.
- **Tests** (`ui-gallery/src/tests.rs`, module `a11y`): `every_gallery_page_is_labelled` (every page, scrolled page by page through a service's scroll action; every button and text input named; the statistics line never in the tree; the consumer accepts every tree), `theme_chooser_marks_the_current_theme`, `list_rows_offer_delete`, `tap_counts_are_announced_not_headings`, `gestures_page_works_without_gestures`, `password_in_the_tree_only_while_revealed`.
- **Fix from the Task 9 review: a later semantics binding replaces the earlier one.** `BuildCx::semantics` and `BuildCx::scroll_position` now run each binding in its own scope, kept on the element (`semantics_binding`, `scroll_position_binding`), and a later call disposes the earlier scope, so only the latest binding ever runs again. Before, both effects stayed alive: `ui_widgets::Text` binds a Heading for Title and Headline type and reads its content, so after the first change it overwrote the gallery's `hidden` and TalkBack got a second stop ("1" after "+1", "long-pressed"). The widgets' own hides (a button's label text, a field's placeholder hint, the eye's text, the handles) sit on raw `cx.text` or plain elements with no earlier binding, so they never raced; their tests now also check after the content changes.
- **From the final review (all of 2d-1), folded into this round:**
  - Paging a scroller by an accessibility scroll or a key writes `Env::press` with the scroller, so a shown password outside it masks again, as a finger's scroll does (M-3).
  - A shown field whose buffer goes gets new node ids, as a re-mask does (M-2).
  - Each text input's value and runs are kept between tree builds and reused while the text, the masking and the editor's paint are unchanged (`RunsKey`), so a caret move or a scroll no longer reads every field's whole text. A shown secret's text is never kept: it is read each time and wiped after (M-8).
  - `scroll_stops` and `focus_order` look hits up in a map built once per call instead of scanning them per element (M-10). `App::input_target` is test-only now (M-11).
  - Android: turning accessibility off drops the adapter, with its copy of the screen, its id map and its unraised events (`nativeA11yDeactivate`, from an `AccessibilityStateChangeListener`); a selection move is undone when the app's handler panics too (M-12); the view provides no Assist structure (M-1); display size and bold text no longer recreate the Activity (M-5). The adapter's id map growth is recorded in `PATCHES.md` and the upstream proposal (M-9). Spec §7.3 records the copies of a shown password that cannot be wiped (M-7) and Assist.
- **Threat model:** spec §7.3 has a row and a short section on accessibility services. `docs/SECURITY.md` has no mobile section yet, so it is unchanged.

### TalkBack walk-through (for the maintainer)

Install `~/Downloads/memento-m2d1-gallery.apk`, turn on TalkBack, and open the gallery.

- **Device:** do the walk on Android 14 or later (the data-sensitive calls run only there). If a phone or emulator on Android 11–13 is at hand, repeat Home, List and Password there.
- **Logcat:** keep `adb logcat | grep -E 'panic=|EffectsCapped'` open for the whole walk. It must stay empty: a panic in an accessibility call is caught and answered with null or false, which on the phone looks like TalkBack skipping something.
- **TalkBack off and on** with the gallery open: reading starts again without restarting the app.

- **Navigation**
  - Swipe through every Home control: each says its role and label once. The footer's statistics line is never read or announced.
  - Double tap "+1": the new count is announced without moving to it.
  - Open each page and come back, with Back and with the system back gesture: each page's title is read on opening; after Back (button or gesture) Home is read again and nothing of the closed page can be reached.
  - Explore by touch over the buttons and the fields: each button and field is read with its role and label as the finger crosses it; the footer is never read.
- **List**
  - On entering the list, TalkBack says it is a list of 10,000 items. Scroll with the two-finger swipe: the scroll is announced, and a row says its position ("item 5 of 10,000").
  - A row reads "Row 5, button". Double tap it: the header line announces "10000 rows · tapped Row 5" without moving to it.
  - Reading in order: swipe right from the last visible row: the list pages by itself and reading goes on with the next row. Swipe left from the first visible row: it pages back. "Read from next item" keeps going through the list. At the last row, a swipe right leaves the list and nothing scrolls.
  - The stop after a row is its "Delete" button. Double tap it: the row goes, and the header line announces the new count. (There is no Delete in TalkBack's actions menu: accesskit_android exposes no custom actions.)
- **Gestures**
  - Double tap the long-press target: "long-pressed" is announced, it is read once (no second stop for its text), and it goes back after a second.
  - The drag card reads "Draggable card. Activate to move to centre, button". Double tap it: the card jumps to the middle and springs back. Tab to it with a keyboard and press Enter: the same.
- **Fields**
  - Double tap a field: the keyboard opens, and typing is echoed.
  - A filled field reads its text, with its name as a hint; an empty one reads its name.
  - In Note, read by character, word and line.
  - Select text with TalkBack's text-selection mode. In text-selection mode, moves at the text's ends say nothing extra and the cursor does not jump. (The refused-move case itself is covered by the vendored adapter's revert tests.)
- **Password**
  - Masked, typing says "bullet" (or nothing) per character, never the letter.
  - The eye is its own stop. Show: the eye then reads "Show password, checked", and the password is read out.
  - It masks again, and is read as bullets, after each of: a double tap on another field, a double tap on any other control, Done, an app switch and back. Swiping TalkBack's cursor to another field does not re-mask it (TalkBack's cursor is not the input focus).
  - Type `aaaa` while masked, then read the field and step through it by character: only bullets are read.
  - With the field focused and the password shown, double tap the eye to hide it, and note where TalkBack's cursor goes (it may jump from the eye to the field, which gets new node ids when it masks).
  - With the password shown, scroll the page with TalkBack's scroll action (or Tab to a page): it masks again.
  - Reveal, type, then press Done (the focus leaves the field, which re-masks with new node ids). Note where TalkBack's cursor lands. Expected: it may lose its place, because accesskit_android 0.9.1 keeps the accessibility focus itself and the app cannot move it to the new id (the price of never re-sending a password in a text-changed event; spec §7.3).
  - Copy is not offered on a masked password and Cut never is; a copy of a shown password is marked sensitive (no clipboard preview on Android 13+) and is cleared after 60 s unless something else was copied since (2c).
- **Hardware keyboard or D-pad**
  - Tab and Shift+Tab visit the controls in the same order as TalkBack's swipes, skipping texts and headings and the list rows' Delete stops (from a keyboard, Delete is in the Menu sheet). Buttons show a visible ring; on the full-width list rows it is neither covered nor cut.
  - Tab pages through the long list and the text-only Text page: Tab on the last visible row scrolls the list a page and the focus lands on the first newly shown row; on the Text page each Tab scrolls a page until the end.
  - Enter and Space activate; a held Enter clicks once. Enter on the long-press target shows "long-pressed".
  - D-pad centre in a field shows the keyboard.
  - Up and Down leave a one-line field (a multiline one from its first or last line); Left and Right move the caret; a soft keyboard's arrows stay with the caret.
  - Menu, or Shift+F10, on a list row opens its action sheet (Delete); Back closes it. Enter on Delete deletes that row and the header announces the new count; Back closes the sheet with the focus back on the row.
  - TalkBack reads each control as Tab or the arrows land on it.
- **Theme:** the chooser says "selected" on the current theme, and moves it when another is chosen.
- **Large text:** set the font size and the display size to the largest, then repeat a short walk (Home, List, Fields): no text is cut or overlapped, and TalkBack's focus rectangle matches each control's box. Changing the display size or bold text keeps the app where it was (same page, fields still filled): it no longer restarts the Activity. Bold text itself is not applied yet.
- **Focus rectangle:** TalkBack's rectangle sits exactly on the control it reads, in portrait, in landscape and at the largest font size.
- **Third-party services:** with a third-party accessibility app installed (not a tool), on Android 14 and later it sees neither the app's nodes nor its events.
