# Framebind's overlay layer, lane E2 (design)

**Status:** written on 2026-12-19, reviewed and fixed the same day. Nothing here is built. The maintainer answered its four needed-first questions on 2026-12-19, each as recommended (section 7), and changed the Tab part of question 2 on 2026-12-20 (section 2.7); the other questions are open. Lane E2 of [`2026-12-11-app-builder-essentials.md`](2026-12-11-app-builder-essentials.md) (rows U9, U10, U11, F8 and F10) moved to claude4 on 2026-12-19 (the release ledger, `.superpowers/sdd/2026-12-11-first-release/progress.md`, its last entry). The plan is [`../plans/2026-12-19-overlay-layer.md`](../plans/2026-12-19-overlay-layer.md).

**What it designs.** One window-level layer that draws above the page, in `framebind-core`, and the controls on it in `framebind-widgets`: menus (context menus and dropdown menus), select lists, popovers, bottom sheets, date and time pickers, and the place tooltips, dialogs and snackbars take on it. One design serves phones and the desktop. It takes whole the desktop's needs of [`../plans/2026-12-19-desktop-widgets.md`](../plans/2026-12-19-desktop-widgets.md) §4 and of [`2026-12-18-desktop-widgets-design.md`](2026-12-18-desktop-widgets-design.md) §4.2 (question 6 there, taken as recommended), and the design note of 2026-11-19 ([`2026-11-13-components-plugins-future.md`](2026-11-13-components-plugins-future.md) §12, roadmap R-CORE-4).

**The four pillars, in order** (`AGENTS.md`, "What this is"; D-SCOPE-23): security, efficiency, native feel, developer-friendly. Where a choice below costs one of them, it says so.

**How facts are marked.** "**Checked (HEAD)**": read in `git show HEAD:<file>` on 2026-12-19 (HEAD `0fb6c8de`), with the line there. HEAD moved to `c80c1343` during the day (a commit of the HTTPS plugin and docs that touches no file of `framebind-core`, `framebind-widgets` or the hosts), and was `fa1ab5e5` at the review of the same evening; the HEAD lines cited for `app/mod.rs` and `paint.rs` were read again there. The fix round finished at HEAD `6585dfac`, where the cites it adds were read (`route_key`, `env_and_root.rs`, `flex.rs`). "**Checked (tree)**": read in the working tree on 2026-12-19, with the line there; other sessions hold uncommitted edits in many of these files, so such a fact may rest on one of them. "**Checked (tree only)**": in the working tree and **not in HEAD**: a task that needs it waits for that commit. "**Not checked**": not read in the code or a run in this session. Platform behaviour (Android, UIKit, AppKit, GTK, WinUI) is recalled, not read, and is **not checked** everywhere it appears.

## 1. What exists today

### 1.1 Core parts the layer builds on

| Part | Where | Status |
| --- | --- | --- |
| One root element; the tree's `root` field | `element/mod.rs` `Tree::root` | checked (HEAD, line 371) |
| The root fills the viewport unless its style says otherwise | `framebind-layout/src/flex.rs:731` | checked (tree; the file has no uncommitted edit) |
| `set_on_top`: an element painted after the whole tree, clipped only by its nearest clipping scroller, laid out in place, hit where drawn | `view/mod.rs` | checked (HEAD, line 966) |
| The paint walk puts on-top elements off and paints them after the tree, in the order met; one met while painting another goes after the rest | `paint.rs` `paint`, `start_walk`, `resume_put_off` | checked (HEAD, lines 220, 243 (the call of `start_walk`), 292 (`start_walk`), 378) |
| Input hits the last painted box that is not pass-through (`hits` in paint order) | `app/hit_path.rs:25` to `:60` | checked (tree; no uncommitted edit) |
| Modality: the modal element that counts is the last painted shown element with `Semantics::modal`; "behind" means not inside it (`tree.within(e, modal)`); the keyboard and accessibility services stay inside it, touches reach what it does not cover | `accessibility/modal.rs:11` (`modal_root`), `:25` (`modal_in_tree`), `:60` (`shown_in_tree`); `view/mod.rs` `behind_modal` | checked (HEAD, `modal.rs` lines 11, 25, 60; `view/mod.rs` line 1250) |
| The accessibility tree is built from `hits` in paint order; each node hangs under its nearest included ancestor, or under the window root | `accessibility/mod.rs:150` to `:258` | checked (tree; no uncommitted edit) |
| Swallowing a press: `on_down` returning true stops its press, tap and long press | `view/mod.rs` `on_down` | checked (HEAD, line 720) |
| Back: the latest registered `on_back` element with a handler gets Back first | `element/mod.rs` `back_target`; `view/mod.rs` `on_back` | checked (tree, `element/mod.rs:929`; HEAD, `view/mod.rs` line 692) |
| The focus is `Env::focus: Signal<Option<ElementId>>`; after each flush a focused element not attached to the root loses the focus | `view/mod.rs` `Env::focus`; `app/mod.rs` | checked (HEAD, `view/mod.rs` line 262; `app/mod.rs` line 2913) |
| Key routing order: the focused field's menu keys, Tab, the context-menu key, the focused field's keys, claimed keys from the focus up, adjustable keys, arrows, Enter and Space, then shortcuts | `app/mod.rs` `route_key` | checked (HEAD `6585dfac`: `route_key` line 2318, the Tab step line 2331, the claims line 2352; Tab is routed before any claim, so the layer's Tab step for menus and lists goes just before it, section 2.7) |
| `on_menu_key` (a field's open menu takes the arrows, Escape and the rest) | `view/keys.rs:63`, `app/menu_keys.rs` | checked (tree only) |
| `on_key` (a claimed key) | `view/keys.rs` | checked (HEAD, line 33) |
| Right click, context-menu key, long press at a point | `view/secondary_click.rs:46`, `view/mod.rs` `on_context_key`, `on_long_press_at` | checked (HEAD, lines 46, 1144, 849) |
| Hover: `on_hover_change(e, f(bool))`, enter and leave only; no handler gives the pointer's place while it hovers | `view/mod.rs` | checked (HEAD, line 780; search of `view/` for a hover move found none) |
| `after(ms, f)`: a timer that asks for a frame only when it is due; while it waits the host schedules from `next_deadline_ns`, so no frame is drawn | `animation/mod.rs:440` to `:470` (doc) | checked (HEAD, line 470) |
| `frame_signal(e)`: an element's layout frame, relative to its parent | `view/mod.rs` | checked (HEAD, line 1513) |
| `Env` values: `density`, `window_size`, `safe_area`, `keyboard_inset`, `reduce_motion`, `secret_copies`, `scale`, `font_scale`, `foreground` | `view/mod.rs` `Env` | checked (HEAD, lines 147 to 266) |
| `Env::lifecycle` (`Active`, `Inactive`, `Background`) and `App::set_active` | `view/mod.rs`, `app/lifecycle.rs`, `lifecycle.rs` | checked (tree only) |
| `Env::locale` | `locale.rs` | checked (tree only) |
| Roles `Menu`, `MenuItem`, `ListBox`, `ListBoxOption`, `Dialog` (E1's C1), mapped to AccessKit's | `semantics/mod.rs:65` to `:71`; `accessibility/mod.rs:1411` to `:1414` | checked (HEAD) |
| `Semantics` is an exhaustive struct: a new field is a breaking change | `semantics/mod.rs:104` to `:106` | checked (tree; no uncommitted edit) |
| Damage is hashed per instance by its draw position; the frame's damage is the union of the changed instances' extents | `framebind-render/src/damage/mod.rs:1` to `:40` | checked (tree) |
| `HostCore::active`, and only Android calls it | `framebind-host/src/host/mod.rs:911`; `framebind-android/src/host/mod.rs:407` | checked (tree only) |
| The native Mac's `windowDidResignKey` calls `onResignKey`, which ends the pointer and the keys and syncs Secure Event Input (`windowResignedKey`); it does not tell the app | `apple/.../macOS/HostWindow.swift:73`, `HostApp.swift:108`, `:358` | checked (tree) |
| The paint's per-element placement holds the origin and the zoom, not a size; a `Hit` holds the visible (clipped) box | `paint.rs` `Placement` (line 95), `Hit` (line 44) | checked (tree) |

### 1.2 Today's overlay-like parts

| Part | How it draws above today | On the layer? | When |
| --- | --- | --- | --- |
| `dialog` | An on-top box inside the box it is built in; a scrim over that box only; focus back by build order (`AGENTS.md`, "Common traps"; `dialog/mod.rs` `bind_opening`, `give_focus_back`) | Yes: a `Modal` entry | Plan task WX1 (waits: `dialog/mod.rs` holds another session's edits) |
| `snackbar_host`, `show_snackbar` | The last live host; paints above a dialog's scrim but is out of reach of keys and accessibility services (`snackbar.rs` docs) | Its order against `Modal` entries is defined (section 2.5) | Plan task WX2 (waits: `snackbar.rs`) |
| A field's handles and its Cut, Copy, Paste menu | On-top children of the field, cut by the field's scroller on purpose (`field/menu.rs` module doc) | No: they stay on-top children (question 10) | none |
| The sidebar's pane over the page in a narrow window | Its own box, focus back through `give_focus_back` | No change in E2 | none |
| The swipe row's action sheet | Over the row's end, on top (`swipe/mod.rs:105` to `:116` doc) | No change in E2 | none |
| `Scaffold::overlay` | Adds a view after the body so a dialog's scrim covers bar and body | Kept; its doc points to the layer once WX1 lands | WX1 |

**No bottom sheet, menu, select, popover, tooltip, date picker or time picker widget exists** (no export in `framebind-widgets/src/lib.rs`, and a search of `framebind-widgets/src` for `sheet(`, `BottomSheet` and `bottom_sheet` found none: checked (tree)). `MaterialRole::Sheet` is a material token only (essentials spec row U11, checked there).

**claude2's earlier E2 work:** none found. The release ledger names E2 as claude2's from 2026-12-11 (`progress.md`, line 39) with no plan; claude2's handoffs of 2026-12-15, 12-16 and 12-18 name no E2 note or code; no file under `.superpowers/` names the overlay layer, R-CORE-4 or lane E2 beyond the ledger lines; no `overlay` module or `OverlayEntry` exists in `crates/` (all checked by search, 2026-12-19).

## 2. The model

### 2.1 Where an entry lives: a second root

The `App` keeps a second parentless element, the **overlay root**, beside the page's root. The overlay root's children are the open entries' host elements, in stacking order. Its layout is computed on its own at the viewport's size, as the root's is, so an entry's box is in window dp whatever built it. Nothing in the page's layout changes: the root keeps its "fills the viewport unless its style says otherwise" rule and its own clear colour.

Rejected: a wrapper root that holds the page's root and the overlay root as children. It makes the page's root a child, which changes the root-fills-the-viewport rule (`flex.rs:731`) and the clear colour (`paint.rs` `clear_color`, HEAD line 890) for every app. Rejected also: entries as on-top elements of the element that opens them (today's dialog way), which keeps the three traps of the 2026-11-19 note and clips an entry to its opener's scroller.

**Every reader of `Tree::root` today, and what it does with the second root** (every hit of a search for `tree.root` and `.root` over all of `framebind-core/src` outside its tests, plus the `root` the paint walk takes out of the tree in `paint`; checked (tree)):

| Reader | What it does now | With the overlay root |
| --- | --- | --- |
| `app/layout_rounds.rs:114` | Lays out the root at the viewport | Lays out the overlay root after it, with the same `available` (a second `LayoutTree::compute`) |
| `app/env_and_root.rs:24` to `:87` at HEAD `6585dfac` (`build_env_and_root`, which builds the root's view; the file holds another session's uncommitted edits) and `app/mod.rs:427` (`App::build_with_values`, HEAD line 406, which sets `Tree::root` after it) | Builds the root's view, then sets `Tree::root` | `build_env_and_root` also makes the overlay root in the env scope, before the root's view is built, and sets `Tree::overlay_root`, so a widget's build can open an entry |
| `framebind-layout/src/flex.rs:763` to `:769` at HEAD `6585dfac` (`depth_warned`; no uncommitted edit) | One flag in the layout tree, cleared by a layout whose depth stays under the cap | Two computes a frame share it, so the overlay root's clean layout would clear the flag the page's deep layout set and the `LayoutTooDeep` warning would repeat every frame: the flag is cleared only when neither root's layout reached the cap (task OV3) |
| `paint.rs` `push_ring_now`, `resume_put_off` (`next == 0`, line 442 to 446 in the tree), the paint walk's doc (line 341) | The focus ring of a page element goes after the main walk, under the on-top layers; one of an on-top element at the very end | The ring of a page element goes after the page's main walk (as now), of a page on-top element after the page's put-offs, and of an element in an entry after the overlay walk: a page ring never paints over an entry (`a_page_ring_stays_under_an_entry`) |
| `element/mod.rs:929` (`back_target`) | The last registered element with a Back handler, with no modal check | An entry registers its handler at each open, so it is the last; `back_target` also passes over a handler behind the shown modal element, so a page handler registered while an entry is open does not take its Back (task OV6, `back_skips_a_handler_behind_the_entry`) |
| `app/mod.rs:2980` (HEAD line 2913) | Clears a focus not attached to the root | "Attached" means inside the root or inside the overlay root (`Tree::is_attached`) |
| `element/mod.rs:596` (`Tree::remove`) | Clears `root` when the root is removed | Clears `overlay_root` the same way |
| `accessibility/modal.rs:28` (`modal_in_tree`) | Walks from the root, on-top elements after | Walks the overlay root after the root's walk and its put-off elements |
| `accessibility/modal.rs:61` (`shown_in_tree`) | Shown means attached to the root, nothing hidden on the way | Attached to either root |
| `paint.rs:1142` (`clear_color`) | The root's background | Unchanged: the page's root only |
| `paint.rs` `paint` and `start_walk` (HEAD lines 220, 243 and 292) | One walk from the root; put-off elements after it | The root's walk and its put-offs first, then the overlay root's walk and its own put-offs: an entry paints above every on-top element of the page |
| `accessibility/mod.rs:938` (the focus order) | Walks from the root | Walks the root, then the overlay root |

The accessibility tree needs no change of its own: it is built from `hits`, so an entry's nodes come after the page's and hang under the window root (section 2.10).

**Input off for a whole subtree.** `bind_pass_through` covers an element's own box only: "its descendants are hit as usual where they are drawn" (`view/mod.rs:687` to `:690`, checked (tree)). A `Hint`'s text and an entry during its `exit_ms` must take no press at all, so core gains a crate-private flag on an element that makes its whole subtree pass input through: the paint walk carries it down as it carries opacity, and a hit under it is never a target (task OV3, `a_pass_through_subtree_is_never_hit`; task OV5, `a_closing_entry_takes_no_press`; task OV6, `a_hint_text_is_never_hit`). The layer sets it on a `Hint`'s host and on any host while it closes; no widget sets it.

### 2.2 Five kinds of entry

`OverlayKind` (a new `#[non_exhaustive]` enum). Each widget of this lane and of the desktop plan uses one:

| Kind | Used by | Holds the keyboard and accessibility services | A press outside | Hit | Focus |
| --- | --- | --- | --- | --- | --- |
| `Modal` | dialog, bottom sheet, the phone form of the date and time pickers | yes (`Semantics::modal` on its content node, as the dialog's card has it today) | lands on its scrim; a tap there closes it when it is dismissible | yes | moves in; back on close |
| `Popup` | menu and its submenus, select list, popover, the desktop form of the pickers | yes (`Semantics::modal` on the chain's first content node: the menu, the list, the popover) | closes the chain and is swallowed: nothing under it is pressed, tapped, long-pressed, right-clicked, scrolled or hovered | yes | moves in; back on close |
| `Attached` | the suggestion list and the command palette's results (desktop plan DW15) | no: the focus stays in the element it belongs to (a field), whose `on_menu_key` moves the list's highlight | closes it and is passed on (a press elsewhere is also the field losing the focus) | yes | untouched; the entry closes when its owner loses the focus |
| `Toast` | toasts on the desktop (desktop plan DW17) | no | not its business: it closes by its own time or its button | yes | untouched; its button is in the focus order after the page |
| `Hint` | tooltip | no: never focused, hidden from accessibility services (its text reaches them as the target's description, desktop plan DW12a) | not its business: its widget closes it when the pointer leaves, the target loses the focus or a press lands on the target | never (pass-through) | untouched |

A `Popup` is modal to the keyboard and to screen readers, and light-dismissed for touches and the pointer (the maintainer, 2026-12-19, questions 1 and 2). This follows the platforms' menus and drop-down lists, which take the keys and close on a click outside (not checked per platform). It reuses the modal rule of section 1.1 as it stands: the chain's first content node is marked modal, so the keyboard and accessibility services stay inside the chain with no new rule.

**Where the modal flag sits.** Every painted element that is not hidden gets an accessibility node, a plain one as a `Role::Group` (`semantics/mod.rs:295`, `Tree::semantics_of`, and the defaults above it, checked (tree)), which AccessKit gets as a generic container (`accessibility/mod.rs:1394`, checked (tree)). A modal flag on such a node says nothing a platform reads with certainty, so the flag goes on the content node, which has a role: the menu (`Role::Menu`), the select's list (`Role::ListBox`), the popover (`Role::Dialog`), the dialog's card (`Role::Dialog`, as today: `dialog/mod.rs:540`, checked (HEAD)). Hosts bind no semantics. The content's root element is the one `content` returns; the layer asks that it does not clip (a menu puts its scroll view inside it), since a submenu hangs from it (next paragraph). Tests: `the_modal_flag_sits_on_the_content_node`, `a_host_adds_no_named_node`.

**A chain is one modal element.** A `Popup` opened with a parent (a submenu) is built inside its parent's content element, as an absolute, on-top child placed by the layer's transform in window dp, not as a sibling in the overlay root. So the parent's content node holds every menu of the chain: a parent menu's rows stay inside the modal element while a submenu shows, Left reaches them, and a screen reader can read both (`parent_rows_stay_reachable_under_a_submenu`, `a_submenu_node_lies_inside_its_menu`). Had each submenu been its own modal element, the last one painted would count and the parent menu would fall behind it. How a screen reader reads a menu node inside a menu node on each platform is **not checked**.

The phone's snackbar keeps its place in its screen (`snackbar_host`); only its order against a `Modal` entry changes (section 2.5). `Toast` serves the desktop's corner stack.

### 2.3 Building and disposing

```rust
impl BuildCx {
    /// One overlay entry, open while `open` reads true.
    pub fn overlay(
        &mut self,
        open: Signal<bool>,
        config: OverlayConfig,
        content: impl FnMut(&mut BuildCx, &OverlayCx) -> ElementId + 'static,
    ) -> OverlayEntry;
}
```

- `open` is the one source of truth, as `dialog(open, ..)` has it (`dialog/mod.rs` doc, checked (HEAD)). The layer sets it false on a light dismiss, Escape, Back, the anchor going, the window losing activation; the app sets it either way.
- **Build on open, dispose on close.** `overlay` makes, in the caller's scope, a binding that re-runs on `open`, as `bind_children` makes one on an element. Each time `open` turns true the binding makes a host element in a child scope of its own, calls `content` there with a `BuildCx` of that scope, and attaches the host to the overlay root (a submenu's host to its parent's content element, section 2.2) in stacking order, where `bind_children` would attach the result to the element it binds. So an entry is built the way `bind_children` builds, with one difference: where the result goes. Rule 33 lists `bind_children` and `bind_keyed_children` as the only ways to create elements after the build; the maintainer made `overlay` the third, with the same owner rule (question 11, answered 2026-12-19), and rule 33's text in `AGENTS.md` changes with it. When `open` turns false the host stays drawn for `config.exit_ms` (0 by default; 0 while `Env::reduce_motion` is true), hidden from accessibility services and passing input through, so the widget can run its exit motion; then the scope is disposed and the host removed. A closed entry holds no element (rule 33; the desktop plan's `a_closed_entry_holds_no_elements`).
- **The entry goes with its owner.** The entry's scope is a child of the caller's scope, so the screen that built the widget takes the entry with it. Its focus record (section 2.7) is applied by a cleanup when that happens.
- **The closure shapes the desktop spec asks for** fit this call: `menu(content: impl Fn(Menu) -> Menu)` runs its content inside `content` at each open; `popover(open, anchor, body: impl Fn() -> V)` builds `body()` there (desktop spec §5.2).
- **The content is a widget's view, not the app's raw elements.** `OverlayCx` gives the content what it needs and nothing of the tree: `closing() -> Signal<bool>`, `side() -> Memo<OverlaySide>` (the side after a flip), `close()`, `focus_first(e)` (the element the focus goes to on open), `max_size() -> Memo<(f32, f32)>` (the room left, section 2.4), and `opened_by_key() -> bool` (whether the last input before the open was a key, which the menu uses to highlight its first row; how core exposes its private key mode is settled in task OV5).
- **A bound on entries.** At most `MAX_OVERLAY_ENTRIES` (16) are open at once. A 17th open is refused: `open` is set back to false and the warning `OverlayFull` goes to the host's log (guideline 36; a row in `architecture.md` §14).

### 2.4 Anchors and placement

```rust
#[non_exhaustive]
pub enum Anchor {
    /// The window: `WindowAlign::Center` (a dialog, a floating sheet), `BottomEdge` (a phone
    /// sheet), `BottomEnd` (toasts on the desktop).
    Window(WindowAlign),
    /// Against an element's drawn box: below a button, beside a submenu's row.
    Element(ElementId),
    /// At a point in an element's local dp: a right click's or a long press's point.
    Point { element: ElementId, x: f32, y: f32 },
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayPlacement {
    pub side: OverlaySide, // Below (default), Above, End, Start, Over
    pub align: Edge,       // Start (default), Center, End, along the other axis
    pub gap_dp: f32,       // between anchor and entry; 4 by default
    pub flip: bool,        // true by default
    pub offset_dp: f32,    // for `OverlaySide::Over`: how far the entry's origin sits above the anchor
}
impl OverlayPlacement {
    pub const fn new(side: OverlaySide) -> Self;
}
```

`OverlayPlacement` and `OverlaySide` carry the layer's name because `paint.rs` already has a crate-private `Placement` (line 95). The struct is `#[non_exhaustive]` with a `const fn new`, so a widget makes one with `new` and sets the public fields it needs (guideline 40; rule 14 for the field bag).

**Where the anchor is.** An anchor is placed by where it was drawn, in window dp, not by its layout frame (which is relative to its parent and knows no scroll offset or transform). Core gains `BuildCx::painted_rect(e) -> Signal<Option<..>>`: the box the last paint drew `e` in, in window dp as drawn, `None` when it was not painted. The paint keeps an origin and a zoom per painted element (`App::placements`, `paint.rs` `Placement`, checked (tree)), not a size, and a `Hit`'s box is cut by clips; so the box is the painted origin and the element's laid-out size times its zoom, uncut, and "painted" means it has a `Hit` in the last paint. The app writes it after each paint, only on a change. Only elements an open entry watches are written; the watch list has room for `MAX_OVERLAY_ENTRIES` and never grows.

**The first frame of an entry.** A watch that starts at an open has had no paint since it started. So the layer seeds the rect at the open from the last paint (the anchor was drawn there when the user pressed it). The last paint's placements are a field of `App`, while the entry's binding reaches only the tree and the runtime: how the seed reads them is **not checked**, and task OV4 settles it (for example, the step after each paint keeps what the watch list needs in the runtime extension the binding reads). When the last paint did not draw the anchor (an entry opened from a build, before any paint), the entry is built and laid out but drawn at opacity 0, passes input through and is hidden from accessibility services until the first paint that draws the anchor gives its rect. **An anchor going closes its entry** (the maintainer, 2026-12-19, question 3), **only after its rect has once been known:** the first paint after that which does not draw it (removed, hidden, on a covered screen, scrolled wholly out of view) closes the entry.

**The window area** an entry may use: the window, less the safe area, less the soft keyboard's inset, less `OVERLAY_MARGIN_DP` (8) on each side. Menus, lists and popovers stay inside the window (recommended in the desktop spec's question 1; the maintainer took the one-window layer with this cost in question 3 here, 2026-12-19): the hosts open no popup windows.

**Two pure functions** (`overlay/place.rs`), tested with no tree:
1. `room(anchor, area, placement) -> (f32, f32)`: the largest size the entry may take. With `flip`, the larger of the two sides' room along the placement's axis; without, the preferred side's. The content is laid out with this as its maximum size, so a long menu is cut to the room and scrolls (desktop spec question 1's cost).
2. `place(anchor, size, area, placement) -> (x, y, OverlaySide)`: the preferred side when the size fits there, else the other side when it fits there (a flip), else the side with more room (where the size fits, since it was cut to that room). Then the cross axis by `align`, then clamped inside the area; where both edges of an axis cannot hold, the start and top edges win (the field menu's rule, `field/menu.rs` `place_at_pointer`, checked (HEAD, line 530)). The rule settles in one pass: the size never depends on the side chosen.

A point anchor is a zero-size box at the point: a context menu's top start corner sits at the point, flips up when it does not fit below and to the start side when it does not fit at the end, as the field's right-click menu does today (`place_at_pointer`). `OverlaySide::Over` places the entry so that the row at `offset_dp` inside it lies over the anchor (a select list opening over its selected option), then clamps.

The entry's content is placed by a transform from `place` (a repaint, not a relayout), read from its own frame signal, the anchor's painted rect, the area and the placement, in a memo. Whether the transform written from a frame signal in a frame's layout rounds reaches that same frame's paint, so the first frame is placed right, is **not checked**; task OV5 holds the test `an_entry_paints_placed_on_its_first_frame`.

### 2.5 Stacking

Order in the overlay root, bottom to top:
1. `Toast` entries, in the order they opened.
2. `Modal`, `Popup` and `Attached` entries, in the order they opened (a submenu inside its parent's content element, section 2.2).
3. `Hint` entries, always above the rest. At most one `Hint` is open: a new one closes the old one.

Rules:
- **A `Popup` chain.** A `Popup` opened with `OverlayConfig::parent` (a submenu) is built inside its parent's content element, as an on-top child painted above the parent's rows; both stay open.
- **An `Attached` entry** closes when its owner loses the focus; at most one is open per owner. A `Popup` opened with no parent closes every open `Popup` that is not inside a `Modal` above it, so one menu chain is open at a time.
- **Opening a `Modal` or a `Popup` closes the `Hint`.**
- **A row that opens a dialog** closes its menu chain first, then runs its action (the menu widget's rule). A `Modal` that opens while a `Popup` is open stacks above it.
- **Closing a parent closes its children first**, top down.
- **Snackbars** (question 4, recommended): a snackbar asked for while a `Modal` entry is open waits, and shows when the last `Modal` closes. This removes the `SnackbarUnderDialog` trap with no exception to the modal rule.
- **While `dialog` is still an on-top element of the page** (before task WX1), a page dialog paints before the overlay root, so any entry opened from inside it paints above it and, being modal, takes the keys (`a_menu_over_a_page_modal_takes_keys`: core's test uses a page element marked modal, since core cannot use `dialog`). A page dialog that opens while a `Popup` stays open paints below the `Popup` until the `Popup` closes; no first-party flow does that, since a menu row closes its menu before its action runs.

These rules are a pure state machine (`overlay/stack.rs`) over a fixed-size list: open, close, parent, kind and focus record per entry, with no tree, tested on its own (task OV2).

### 2.6 Hit testing and light dismiss

Every entry host is laid out over the whole window and passes input through. Inside it:
- A `Popup` puts a transparent **catcher** under its content, over the whole window. The catcher takes a press with `on_down`, closes the chain and swallows the press; takes a pan (so no page scroll starts), a right click (`on_secondary_click_at`), the wheel and the trackpad (`on_scroll_input`, which closes the chain and consumes the scroll), and hover (it is the hovered element, so nothing in the page hovers and the page's cursor is `Default`). It is hidden from accessibility services. A press on the anchor itself is a press outside: it closes the menu and does not open it again.
- A `Modal` puts its scrim there: visible, the same handlers, and a tap closes it only when it is dismissible (the dialog's scrim today, `dialog/mod.rs` `build_scrim`, checked (HEAD, line 399)).
- A `Hint`'s host and content pass every input through.
- An `Attached` entry and a `Toast` have no catcher: a press outside them reaches what it lands on. An `Attached` entry closes when its owner loses the focus, which such a press usually does. Whether a press on a row of the `Attached` entry itself takes the focus from its field, which would close the entry before the tap lands, is **not checked**; the desktop plan's DW15 settles it (a row that takes no focus).

Because entries are painted after the page and hit in paint order, these are ordinary elements: no new step in `App::pointer`. A submenu has no catcher of its own: the chain's first `Popup` has it, so the pointer can go back to the parent menu's rows.

**Light dismiss, in full** (the maintainer, 2026-12-19, questions 1 and 3): a press outside (closes, swallowed); a scroll outside (closes, consumed); Escape (section 2.8); Back (the entry registers an `on_back` at each open, so it is the latest and gets Back first); the anchor not drawn in the last paint (section 2.4); the window losing activation (`Env::lifecycle` leaving `Active`, which the hosts set: section 6); the app going to the background (`Env::foreground` false). Each closes the top light-dismiss chain; a `Modal` closes only by its own rules (Back, its scrim when dismissible, its buttons).

### 2.7 Focus into an entry and back

- **On open** (`Modal`, `Popup`): the layer records the entry's return target. It is the anchor's element (`Anchor::Element`, or the `element` of `Anchor::Point`) when that element can take the focus and is not behind the shown modal element, so a popover gives the focus back to its anchor (`escape_returns_the_focus_to_the_anchor`) and a menu opened from inside a page dialog gives it back inside that dialog; otherwise it is the element focused now (`Env::focus`, read untracked), as for a window anchor or an anchor that takes no focus (`the_focus_returns_to_a_focusable_anchor`, task OV5). Then the layer sets the focus to what `OverlayCx::focus_first` named, else to the content's root element (a menu opened by the pointer focuses the menu itself and highlights no row; one opened by a key highlights its first enabled row, through `opened_by_key`).
- **On close**, in close order (children first): when the focus is inside the closing entry, or on nothing, or on a detached element, it goes to the return target if that is still attached and shown, else to nothing. The dialog's `give_focus_back` does this for one dialog today (`dialog/mod.rs:703`, checked (HEAD)); the layer does it for every entry, so chained entries give the focus back in the order they close, whatever order they were built in (the third trap of the 2026-11-19 note).
- **Tab** (the maintainer, 2026-12-20: "Close menus, stay in popovers"; D-VIEW-15). In an open menu or select list, Tab and Shift+Tab close the chain and move the focus to the next or previous control after the element that opened it. In a popover or a `Modal` entry, which hold controls of their own, Tab and Shift+Tab go round inside the entry: the modal rule limits the focus order to it. The arrows stay inside every `Popup` either way.
  - **How an entry says which it is.** `OverlayConfig::close_on_tab: bool`, false by default. The menu (and so every submenu of its chain) and the select's list set it; the popover, the pickers and every `Modal` leave it false. The layer reads it from the chain's first entry.
  - **Where the step sits.** A claim cannot do it: `route_key` handles Tab at its own step, before any claim (HEAD `6585dfac`, `app/mod.rs:2331`, the claims at `:2352`). So a new step goes in `route_key` just before that Tab step, after the focused field's menu keys (task OV7). When the key is a plain Tab or Shift+Tab and the focus is inside an open entry whose chain set `close_on_tab`, the step closes that chain. The focus goes to the chain's return target (section 2.7, "On open"), and the Tab step then moves the focus on from there, forward or back. When the return target is gone or takes no focus, the Tab step moves from the start of the focus order, as it does with no focus.
  - **The field's menu.** The text field's own Cut, Copy and Paste menu, which is not on the layer (question 10), keeps its rule of closing on Tab (`field/menu.rs` `follow_menu_keys` doc, checked (tree)).
  - **Tests:** `tab_in_a_close_on_tab_entry_moves_on` and `tab_goes_round_without_close_on_tab` (task OV7, core, with a test entry); `tab_closes_the_menu_and_moves_on` and `shift_tab_closes_the_menu_and_moves_back` (task WM1); `tab_closes_the_select_list_and_moves_on` and `shift_tab_closes_the_select_list_and_moves_back` (task WS1); `tab_goes_round_inside_the_popover` (task WP1).
- `Hint`, `Attached` and `Toast` entries never move the focus. A `Toast`'s button is in the focus order after the page (the overlay root is walked after the root).

### 2.8 Keys

**Escape.** Today a focused field takes its keys before any claim (`route_key`, checked (tree, line 2332)), and an Escape the app leaves is a Back on Apple hosts (with no field focused) and nothing on Linux (`docs/host-contract.md`, lines 245, 247 and 265, checked (tree)). So:
1. An entry claims Escape with `on_key` on its host: with the focus in an entry and no field focused, Escape reaches the claim from the focus up and closes the top entry only (`escape_closes_the_top_entry_only`).
2. A field focused inside an entry (a popover's search field): after the field's own keys leave Escape unhandled, a new step closes the top light-dismiss entry. It sits in `route_key` after the focused field's keys and before the claims (task OV7). On Apple hosts the key rule hands a focused field's Escape to the text system first (host-contract line 247: "the field keeps the focus"), so there the step is reached only after the Apple key rule sends that Escape to the app while an entry is open (section 6, a request to the Apple lane).
3. An Escape the layer takes is not a Back.

The host contract's "Escape's order" line gains the step: an input method's composition; the focused field's menu; the focused field; **the top overlay entry**; a claim of the app's; Back.

**Back** reaches the top entry first (section 2.6).

**Tab** closes a menu or a select list and moves the focus on from the element that opened it; it goes round inside a popover or a `Modal` entry (section 2.7; the step just before `route_key`'s Tab step, task OV7).

**Keys inside a menu** (the menu widget, section 2.9), keys inside a select list (as a menu's, plus type-ahead that selects), keys inside a popover (its controls' own).

### 2.9 Menus: keys, type-ahead, submenus

The menu is a widget on a `Popup` entry (task WM1). Its rules:
- **Arrows** move the highlight over enabled rows and go round at the ends; a disabled row is passed over by the arrows and read by a screen reader, which says it is unavailable (`a_disabled_row_is_skipped_and_announced`). Home and End go to the first and last enabled row. Each highlighted row holds the focus, so a screen reader reads it.
- **Enter and Space** run the highlighted row: the chain closes, the focus goes back, then the row's action runs. A held key runs nothing (the field menu's repeat rule).
- **Right** on a row with a submenu opens it and highlights its first row; **Left** in a submenu closes it and gives the focus back to its row. Right and Left swap when the layout's direction is right to left (no right-to-left layout exists in 0.1.0 if the maintainer takes that exception: essentials spec §3.3, G5).
- **Type-ahead:** typed characters gather for `TYPE_AHEAD_MS` (1,000) and move the highlight to the next row whose label starts with them, case folded. The buffer holds at most `MAX_TYPE_AHEAD_CHARS` (32), is cleared on its timeout and on close, and its `Debug` prints its length only. The typed characters are keys typed into the menu, never into a field.
- **The pointer:** hovering a row highlights it; a press and release on a row runs it; a press on a row, a drag and a release on another row runs the second (the desktop's press-drag-release; not checked per platform).
- **Submenus and their grace path:** hovering a row with a submenu opens it after `SUBMENU_OPEN_MS` (200). While the pointer leaves that row for another row of the same menu, the submenu stays open for `SUBMENU_GRACE_MS` (300); reaching the submenu in that time keeps it, and hovering the other row longer moves the highlight and closes the submenu (`a_submenu_stays_while_crossing_to_it`). This rule needs only hover enter and leave, which core has. A rule by the pointer's path (the triangle toward the submenu) needs the pointer's place while it hovers, which no handler gives today (section 1.1): a core addition, question 8. The numbers are this spec's; each platform's are not checked.

### 2.10 Accessibility

| Part | Role and states |
| --- | --- |
| Entry hosts | No semantics bound (a plain group the adapters flatten); the modal flag of a `Modal` or a `Popup` chain sits on its content node, not on the host (section 2.2) |
| Catcher, scrim | Hidden |
| Menu | `Role::Menu`, `set_size` the enabled rows; the first menu of a chain carries the modal flag |
| Menu row | `Role::MenuItem`; a checked row `Role::MenuItemCheckbox` with `toggled`; a row of a choice group `Role::MenuItemRadio` with `toggled`; `disabled`; a row with a submenu `has_popup: Some(HasPopup::Menu)` and `expanded` |
| Dropdown button, context menu target | `has_popup: Some(HasPopup::Menu)`, `expanded` while its menu is open |
| Select | The field: `Role::ComboBox`, `value` the chosen option's label, `has_popup: Some(HasPopup::ListBox)`, `expanded`; its list: `Role::ListBox` with the modal flag, options `Role::ListBoxOption` with `selected` |
| Popover | `Role::Dialog` with the modal flag on its content node (question 2: the keys and screen readers stay inside), named by its label |
| Bottom sheet, dialog | `Role::Dialog`, modal, named by its title; a sheet's drag handle is hidden and the sheet offers Back |
| Date picker | Each day a `Role::Button` named by its full date, with `selected` on the chosen one; the month a heading |
| Tooltip | No node; its text is the target's description (`Semantics::description`, desktop plan DW12a) |

**New in core** (task OV8): `Role::ComboBox`, `Role::MenuItemCheckbox`, `Role::MenuItemRadio` (added to a `#[non_exhaustive]` enum: not breaking), and `Semantics::has_popup: Option<HasPopup>` with `#[non_exhaustive] enum HasPopup { Menu, ListBox, Dialog }` (named for what it states, as ARIA's `aria-haspopup` is, and not `Popup`, which is a kind of entry), mapped to AccessKit's roles and its has-popup property (whether AccessKit 0.x in this workspace has a has-popup property and those three roles is **not checked**). `Semantics::expanded` comes from the desktop plan's DW8 and `Semantics::description` from DW12a. `Semantics` is exhaustive, so each new field is a breaking change with a `CHANGELOG.md` entry; the three fields go in one change where the order of tasks allows. The vendored Android adapter and the Apple mapping each map the new roles (a `PATCHES.md` row; a request to the Apple lane).

A screen reader closes an entry with Back: TalkBack's Back gesture and VoiceOver's escape gesture both reach `App::back` (host contract line 245 for iOS, checked (tree); the native Mac's is **not checked**).

### 2.11 The core API in one place

All in a new `framebind-core/src/overlay/` folder, with `impl BuildCx` in a new `view/overlay.rs` (the way `view/keys.rs` and `view/secondary_click.rs` add to `BuildCx`):

```rust
#[non_exhaustive] pub enum OverlayKind { Modal, Popup, Attached, Toast, Hint }
#[non_exhaustive] pub enum Anchor { Window(WindowAlign), Element(ElementId), Point { element: ElementId, x: f32, y: f32 } }
#[non_exhaustive] pub enum WindowAlign { Center, BottomEdge, BottomEnd }
#[non_exhaustive] pub enum OverlaySide { Below, Above, End, Start, Over }
#[non_exhaustive] pub struct OverlayPlacement { pub side: OverlaySide, pub align: Edge, pub gap_dp: f32, pub flip: bool, pub offset_dp: f32 }

#[non_exhaustive]
pub struct OverlayConfig {
    pub kind: OverlayKind,
    pub anchor: Anchor,
    pub placement: OverlayPlacement,
    pub parent: Option<OverlayEntry>,
    pub dismissible: bool, // a `Modal`'s scrim tap and Back; a `Popup` is always dismissible
    pub exit_ms: u32,
    pub close_on_tab: bool, // false by default; the menu and the select's list set it (section 2.7)
}
impl OverlayConfig { pub const fn new(kind: OverlayKind, anchor: Anchor) -> Self; }

#[derive(Clone, Copy)] pub struct OverlayEntry { /* signals only */ }
impl OverlayEntry {
    pub fn is_open(&self) -> bool;
    pub fn close(&self);
    /// Moves the anchor of a closed entry before its next open (one entry serves many rows, section 5).
    pub fn set_anchor(&self, anchor: Anchor);
}

pub struct OverlayCx { /* see section 2.3 */ }

impl BuildCx {
    pub fn overlay(&mut self, open: Signal<bool>, config: OverlayConfig,
                   content: impl FnMut(&mut BuildCx, &OverlayCx) -> ElementId + 'static) -> OverlayEntry;
    pub fn painted_rect(&mut self, e: ElementId) -> Signal<Option<Rect>>;
}

pub const MAX_OVERLAY_ENTRIES: usize = 16;
pub const OVERLAY_MARGIN_DP: f32 = 8.0;
```

Names follow rules 79 to 91: `overlay` is a noun for a method that creates an element (rule 79), the kinds read without a doc (rule 83), the limits start with `MAX_` and the lengths end in `_DP` and `_MS` (rule 86). Whether `Edge` or a new `CrossAlign` names the cross-axis choice is settled against core's existing names in task OV1. The design note of 2026-11-19 named the call `overlay_entry(kind, build)`; `overlay` with a config takes the anchor and placement the desktop asks for.

## 3. Phone and desktop forms from the same parts

No platform name or `target_os` reaches core or widgets (rule 23). A widget chooses its form from `Env` values a host sets and from its look's tokens:

| Value | Set by | What it chooses |
| --- | --- | --- |
| `Env::density` (`Touch`, `Compact`) | each host (the Linux driver sets `Compact`; the Apple host maps a code; checked in the desktop spec §1.1) | sizes (rows of the look's `Controls::min_target`, 44 dp at `Touch` and 24 dp at `Compact`, rule 13), whether a long press opens a context menu, the picker's form |
| `Env::window_size` | each host | the bottom sheet's form (question 6) |
| `Env::safe_area`, `Env::keyboard_inset` | each host | the window area of section 2.4 |
| `Env::reduce_motion` | each host and the app | `exit_ms` 0, no motion |
| The look's tokens | the app's look (`SOFT`, `GLASS`) | colours, radii, the material (a glass menu in the Glass look), and whether a select list opens over its selected option |

| Widget | `Touch` | `Compact` |
| --- | --- | --- |
| Context menu | Long press at the press point, the context-menu key, an accessibility action; 44 dp rows or the look's | Right click at the click point, the context-menu key (Shift+F10 on Linux), an accessibility action; the look's compact rows |
| Dropdown menu (`menu_button`) | Below the button, flipped up when needed | The same, with shortcut labels when rows have them (DW4) |
| Select | A list anchored to the field (below, or over the selected option where the look says so) | The same, plus type-ahead and the arrows changing the choice while it is closed (desktop plan DW14) |
| Popover | Anchored panel | Anchored panel |
| Bottom sheet | From the bottom edge in a narrow window | A floating panel in the middle in a wide window (question 6) |
| Date picker | A `Modal` entry with the month grid (a dialog) | A `Popup` anchored to the date field (a popover with the month grid) |
| Time picker | Hour and minute fields with steppers in a `Modal` entry | The same fields in a `Popup` |
| Tooltip | None (a touch never hovers: `on_hover_change` doc, checked (HEAD, line 780)) | After a rest of the pointer or on keyboard focus (DW12a) |

The forms are chosen by these values, so an iPad with a trackpad keeps `Touch` sizes and still opens a context menu on a right click (`on_secondary_click_at` is set in both forms).

## 4. Security

1. **One window, no popup windows.** Entries are drawn in the app's own window, so every protection of that window covers them: Android's `FLAG_SECURE`, the Mac's Secure Event Input while a secret field has the focus, the app's accessibility tree and its secret rules. Android's `PopupWindow` and dialog windows are separate windows; whether `FLAG_SECURE` reaches them is **not checked**, and this design does not need it.
2. **No secret text in an entry's labels.** A rule the widgets of this lane follow, which no type enforces: a menu row's label, a tooltip's text, a select's options and a popover's title are `TextValue`s that the widgets never fill with text that `InputKind::holds_secret` or `TextStyle::sensitive` covers (component contract §7, checked (tree, line 61)). No widget of this lane reads a text input's buffer to fill a label, a tooltip or an accessibility description, and the review of each widget task checks it. A select's options and a menu's labels are the app's plain strings (titles and tags are plaintext by design: root `CLAUDE.md` §7).
3. **A field's own menu stays the field's.** The Cut, Copy and Paste menu keeps the one-secret rule (`masked_secret_menu_has_no_copy`), and a context menu an app sets on a secret field's row never offers the field's text.
4. **Suggestion lists never open for a secret field** (the desktop plan's DW15 test `a_secret_field_offers_no_suggestions`).
5. **Type-ahead.** Keys typed into an open menu or list go to the menu, never to a field behind it (the `Popup` holds the keyboard). The buffer is short, cleared on its timeout and on close, and its `Debug` shows its length only (rule 7).
6. **An entry over a secret field.** An opaque entry covers what is under it. A glass entry (the Glass look's menus) over a shown secret draws its fallback, by the existing rule that a glass element whose blur could show a secret painted before it draws its fallback (`paint.rs` doc, the paragraph on `SecretRects`, and `glass_secrets.rs`: checked (tree only), so this item rests on the glass session's commit). A modal's scrim darkens, and the darkened secret stays as masked or revealed as it was.
7. **Focus moves off a secret field when an entry opens from it.** Secure Event Input then follows the focus (host contract line 323: on exactly while a secret field has the focus), and typed keys go to the entry. When the entry closes the focus goes back to the field. **A cost:** on the native Mac, Secure Event Input is off while a menu or a popover is open over a secret field, so another process can read the keys typed into the menu (its type-ahead) in that time; the secret field's own text is not typed then, and Secure Event Input comes back with the focus.
8. **Background and lock.** Going to the background closes light-dismiss entries (`Env::foreground`); the host's background step masks revealed secrets and wipes laid-out text as it does today (essentials spec §4). An app's lock replaces the screen, and the screen's entries go with its scope.
9. **Accessibility labels.** A `Hint`'s text reaches services only as its target's description, never as a second node, so it is read once.
10. **Logs.** The layer logs fixed kinds and counts only (`OverlayFull` with a count).

## 5. Efficiency

- **Steady frames.** A frame with entries open and nothing changing paints the second root with the walk's kept lists (`paint::Walk`) and `hits`, which keep their room between frames: no heap operation (rule 11). The placement memo reads numbers and writes a transform only on a change. The painted-rect step compares in place and writes only a change, over a watch list made once at `MAX_OVERLAY_ENTRIES`. Tests: `pointer_moves_over_an_entry_allocate_nothing`, `a_steady_frame_with_entries_allocates_nothing`.
- **Where the heap tests live.** `framebind-core` forbids `unsafe` and has no counting allocator, so its own tests cannot count heap operations. In core, a fixed list is pinned by its capacity, as the component contract pins counts through `framebind_core::testing::AppCounts`: the stack's slots and the watch list keep the capacity they were made with over many steps (`the_stack_keeps_its_fixed_capacity`, task OV2; `the_watch_list_keeps_its_capacity`, task OV4). The exact heap counts run in `framebind-test`'s `tests/overlay_heap.rs` with its `heap` allocator, through the public API, so they start with task OV5, the first task with a public way to open an entry: `a_steady_frame_with_entries_allocates_nothing`, `publishing_rects_allocates_nothing`, `scrolling_under_an_attached_entry_allocates_nothing` (OV5), `pointer_moves_over_an_entry_allocate_nothing` (OV6).
- **An entry over a moving page.** An `Attached` or `Hint` entry anchored to an element in a scrolling page sees its anchor's painted rect change every frame of the scroll, so its placement memo runs and its transform is written each frame. Both write numbers in place, and the scroll frame stays free of heap operations (`scrolling_under_an_attached_entry_allocates_nothing`). A `Toast` anchored to the window does not move; a `Popup` stops the page's scroll with its catcher.
- **Many rows with a context menu.** A `BuildCx::overlay` call costs one binding and one `open` signal at rest, so a context menu made per row of a long list costs one of each per row. The menu widget does not do that: `context_menu(cx, target, menu)` adds only its handlers and its menu's builder on the row, and every context menu of an app shares one `Popup` entry, made at the first `context_menu` call and kept in `app_local` (rule 92). That entry must outlive the row that made it: how a widget makes it in a scope that lives as long as the app is **not checked**, and task WM1 settles it (if core offers no such scope, the fallback is one shared entry per `bind_children` or `bind_keyed_children` list, made by the list's owner). The open handler stores the row's builder in that entry's slot, moves the entry's anchor (`OverlayEntry::set_anchor`) and opens it; a row disposed while its menu is open closes it, as its anchor going does (section 2.4). One context menu chain is open at a time anyway (section 2.5). Test: `context_menus_add_no_signals_per_row` (a list of 1,000 rows with a context menu each holds the same count of signals and bindings, through `AppCounts`, as one with none, plus the shared entry's), task WM1.
- **Nothing at rest.** No ticker runs while an entry rests. Delays (the submenu's, the type-ahead's, a tooltip's) are `after` timers, which ask for a frame only when due (section 1.1). An empty overlay root is one more element in the walk and no draw. Test: `no_frame_while_an_entry_rests`.
- **Opening and closing** allocate the entry's own elements, layout nodes and, the first time, room in the scene and the lists; closing frees them. A closed menu holds no element (`a_closed_entry_holds_no_elements`).
- **How an entry reaches the renderer.** Entries paint after the whole page, so their instances come last in the draw order. The renderer hashes instances by draw position (section 1.1): opening an entry over a still page leaves the page's instances at their positions, and the frame's damage is the entry's extents. A new layer starts where the entry's kinds come after the page's glyphs (the scene starts a layer wherever paint order needs one, `paint.rs` line 5, checked (tree)); whether that split moves any earlier batch, and so the damage of an opening, is **not checked**: task OV5's `opening_an_entry_damages_only_its_box` measures it through the renderer's damage tracker over two scenes, if its test entry is reachable from outside the crate (**not checked**). A `Modal`'s scrim changes the whole window, so its fade is full damage, then rests.
- **Memory.** An open entry costs its elements; the layer itself is one element, a fixed watch list and a fixed stack of 16 slots; a closed entry costs one binding and one signal.
- **Cost against native.** Rule 17's comparison is a Compose page on Android (menus, a select, a modal bottom sheet, the date and time pickers) and SwiftUI pages on the Mac (the desktop plan's DW11a and DW13 twins); task T1 and the desktop plan's section 6.

## 6. What the hosts provide

The layer is core and widgets; the hosts open no new windows. What they add:

| Host | What | Who |
| --- | --- | --- |
| Android | Nothing new: Back and the window insets exist; `HostCore::active` (onPause and onResume) exists in the working tree (checked (tree only), `framebind-android/src/host/mod.rs:407`), so the activation rule waits for that commit | none |
| Apple, native Mac | (1) The window losing key status reports `HostCore::active(false)`, and becoming key `active(true)`: today `windowDidResignKey` ends the pointer and the keys and syncs Secure Event Input, and tells the app nothing (`HostWindow.swift:73`, `HostApp.swift:358`, checked (tree)); (2) while an entry is open, an Escape in a focused field goes to the app (the key rule, `keys/mod.rs`), so section 2.8 step 2 runs; (3) the new roles and `has_popup` in the accessibility mapping | the Apple lane (claude1), as requests |
| Apple, iPhone and Catalyst | (1) the scene's resign active as `active(false)`, whether wired is **not checked**; (3) as above | the Apple lane |
| Linux | The toplevel's activated state (`xdg_toplevel` configure) as `active`; whether the driver reads it today is **not checked** | the Linux host lane (claude4, D-DESKTOP-04) |
| Windows | `WM_ACTIVATE` as `active`, once a window opens (W1a, W1b) | the Windows host lane |

Whether reusing `active` (Android's "a system dialog covers the app") for a desktop window that lost the keyboard is right, rather than a value of its own, is question 7.

## 7. Open questions for the maintainer

Four were **needed first** (questions 1, 2, 3 and 11): the core model rests on them. The maintainer answered all four on 2026-12-19, each as recommended, and sections 2.2 to 2.7 state the decided behaviour. The rest can wait for the task named in each. The numbers stay as first written; question 11 was added last.

**Needed first (answered)**

1. **Answered 2026-12-19: (a), "Only close the menu".** **When a menu or a list is open and you click or scroll somewhere else, what happens?** (a) The menu closes, and the click or scroll does nothing else. (b) The menu closes, and the click or scroll also acts on what is under it. **Recommended: (a)**, as menus on phones, the Mac and Windows do (not checked per platform). It stops a stray click from pressing a button you did not mean to press. Cost: one extra click when you wanted the button under the pointer.
2. **Answered 2026-12-19: yes, "stay inside"; Tab changed on 2026-12-20: "Close menus, stay in popovers".** Asked again about Tab alone, the maintainer chose that in an open menu or select list Tab and Shift+Tab close it and move the focus to the next or previous control after the element that opened it, while a popover keeps Tab inside it (D-VIEW-15; section 2.7). The rest of the answer stands: the arrows stay inside, screen readers read only the entry, a tap outside closes it. The question as first asked: **While a menu, a list or a popover is open, do the keyboard and screen readers stay inside it, as they do in a dialog?** **Recommended: yes.** Tab and the arrows stay in the menu, and a screen reader reads only the menu until it closes; a tap outside still closes it (question 1). This reuses the dialog's rule, so no new rule is written. Cost: a screen reader user closes the menu (Back or Escape) before reading the page again, as on the platforms' menus.
3. **Answered 2026-12-19: yes, "Close it".** **Menus, lists and popovers live in one layer over the whole window, above every screen, and close when the thing that opened them goes away or scrolls out of view.** **Recommended: yes**, so a menu is never cut by the list it was opened from, and never stays floating over the wrong screen. Cost: a menu cannot reach past the window's edge (the hosts open no extra windows; desktop spec question 1).

11\. **Answered 2026-12-19: yes, "a third way".** **May the overlay call make elements after a screen is built?** The framework's rule 33 says only two calls may create elements once a screen is built (`bind_children` and `bind_keyed_children`), so that every element has a clear owner. An overlay entry is built each time it opens, the same way, but its elements go into the window's layer instead of under the element that asked. **Recommended: yes**, add `overlay` as the third such call in rule 33, with the same owner rule (the entry goes with the screen that built it). Cost: one more call that builds after the build, to teach and to review.

**Can wait**

4. **A snackbar while a dialog or a sheet is open** (needed before task WX2): (a) it waits and shows when the dialog closes; (b) it shows above the dialog and can be reached. **Recommended: (a)**: simple, and no message is hidden from a screen reader. Cost: a message about the dialog's own work shows after it closes.
5. **Opening a context menu with a long press on phones** (needed before WM1): **Recommended: yes**, at the press point, as Android and iOS do (not checked). A row that already drags on a long press (a list that reorders) keeps the drag, and its menu is on its "more" button.
6. **The bottom sheet in a wide window** (needed before WB1): (a) it comes up from the bottom edge in every window; (b) in a window wider than 600 dp it shows as a panel in the middle, as GNOME's adaptive dialogs do (not checked). **Recommended: (b).** Cost: one more form to test.
7. **The window losing the keyboard on the desktop** (needed before the host rows of section 6): do open menus close by the same "inactive" state Android uses when a system dialog covers the app? **Recommended: yes**, one value for both. Cost: an app that reads `Env::lifecycle` sees `Inactive` while another window of the desktop is in front.
8. **Submenus: keep them open by a short time only, or also by the pointer's path toward them?** **Recommended: time only** (section 2.9). A path rule needs core to give a widget the pointer's place while it hovers, which no task plans. Cost: a fast diagonal move across other rows can close a submenu.
9. **Month and weekday names, the first day of the week and the 12 or 24-hour clock in the pickers** (needed before WD1 and WT1). Core has no locale formats today (essentials row G4, lane E9). Options: (a) build the pickers now with numbers only (no month names); (b) wait for lane E9's locale formats; (c) the platform's own pickers on phones through a plugin (the essentials spec's cheaper form for F10), and own pickers on the desktop. **Recommended: (b)** for the names, with the layer, the calendar arithmetic and the time fields built now; the first day of the week and the clock style come from two new `Env` values that each host sets from the system (a host task on each platform). Cost: the pickers ship after E9's first task.
10. **The text field's own Cut, Copy and Paste menu** stays on the field (cut by its scroll view, as today) rather than moving to the layer. **Recommended: keep it**, since moving it changes a finished, reviewed widget for no user-visible gain on phones. Cost: on the desktop a right-click menu near a scroll view's edge is cut there.

## 8. Facts not checked

- Every platform behaviour named in this spec: how menus, select lists, popovers, sheets and tooltips behave on Android, iOS, macOS, GTK and WinUI (light dismiss, whether the outside click is swallowed, wrap-around of the arrows, the press-drag-release, submenu timings, long press for context menus, GNOME's adaptive dialogs).
- Whether a transform written from a frame signal in the layout rounds reaches the same frame's paint (`an_entry_paints_placed_on_its_first_frame`).
- Whether a new scene layer for an entry moves any earlier batch, and so whether opening an entry damages only its box; whether the renderer's damage tracker can be driven from a test outside `framebind-render`.
- Whether AccessKit in this workspace has `ComboBox`, `MenuItemCheckBox`, `MenuItemRadio` roles and a has-popup property, and how the vendored Android adapter maps them.
- Whether `FLAG_SECURE` covers Android's `PopupWindow` and dialog windows (not needed by this design).
- Whether the iPhone and Catalyst hosts and the Linux driver report window activation; the native Mac's VoiceOver escape gesture.
- How core exposes its key mode to `OverlayCx::opened_by_key` (task OV5).
- How the entry's binding reads the last paint's placements to seed its anchor's rect (task OV4).
- Whether a press on a row of an `Attached` entry takes the focus from its field (the desktop plan's DW15).
- Whether `Edge` or another existing core name serves the cross-axis choice (task OV1).
- How a widget makes the shared context-menu entry in a scope that lives as long as the app (task WM1, section 5).
- How a screen reader reads a menu node inside a menu node on each platform (section 2.2).

## 9. The desktop plan's tests, and where they land

The twelve tests the desktop plan §4 asks E2 to hold, by name, and the task of [the plan](../plans/2026-12-19-overlay-layer.md) that writes each:

| Test | Task |
| --- | --- |
| `a_point_anchor_opens_at_the_point` | OV5 |
| `an_edge_anchor_opens_below_the_element` | OV5 |
| `an_entry_flips_at_the_window_edge` | OV5 |
| `an_entry_is_clamped_inside_the_window` | OV5 |
| `a_press_outside_closes_and_is_swallowed` | OV6 |
| `escape_closes_the_top_entry_only` | OV6 |
| `focus_returns_in_close_order` | OV5 |
| `a_tooltip_entry_is_never_hit` | OV6 |
| `a_submenu_stays_while_crossing_to_it` | WM1 |
| `a_closed_entry_holds_no_elements` | OV5 |
| `pointer_moves_over_an_entry_allocate_nothing` | OV6 |
| `losing_window_activation_closes_entries` | OV6 |

Tasks OV1 and OV2 test the pure placement and stacking rules under names of their own; these twelve run end to end through `App`.
