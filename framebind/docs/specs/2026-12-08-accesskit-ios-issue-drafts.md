# AccessKit iOS adapter: four issue drafts

**Date:** 2026-12-09
**Status:** drafts for the maintainer to read and post. Nothing is filed. An agent never posts them (the maintainer, 2026-12-08, design section 13 item 15).

## For the maintainer

- Where to post: the AccessKit repository (`AccessKit/accesskit`), one issue per draft, each titled "accesskit_ios: ...". Search its open issues for each gap first; the drafting agent did not.
- What each draft rests on:
  - the probe in the Apple accessibility design, section 4.2 (rows P5 to P8): a small test program for Mac Catalyst built the trees below, handed them to `accesskit_ios` 0.3.0 and read the elements' UIKit properties;
  - a read of the `accesskit_ios` 0.3.0 source (`filters.rs`, `node.rs`, `event.rs`), named in each draft;
  - the snippets were compiled against `accesskit` 0.25.2 in a scratch crate (deleted).
- What no draft claims: what VoiceOver says. The probe had no window and no VoiceOver. A draft states what the properties answered.
- Each draft ends with an offer of a patch. Delete that line if you do not want to make it.
- The words inside the drafts are plain and name no project, so they can be pasted as they are. The title is the first line of each draft; the body is everything under "Body".
- Nothing here changes Framebind: the Apple adapter in this repository does not wait for these issues (design 5.4 builds the four fixes into our own adapter).

---

## Draft 1: a scroll view with text only is one unlabelled element

**Title:** accesskit_ios: a scroll view that holds only text becomes one unlabelled element, and its paragraphs cannot be reached

**Body**

Versions: `accesskit_ios` 0.3.0, `accesskit` 0.25.2, `accesskit_consumer` 0.39.3. Checked on Mac Catalyst by reading the elements' UIAccessibility properties. I did not run VoiceOver.

A scroll view that takes the focus (`Action::Focus`, so a screen reader can stop on it and scroll it) and holds only text is exposed as a single element with no label. The text inside it is not listed as an element.

Tree:

```rust
use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};

const WINDOW: NodeId = NodeId(0);
const SCROLL: NodeId = NodeId(1);
const GROUP: NodeId = NodeId(2);
const FIRST: NodeId = NodeId(3);
const SECOND: NodeId = NodeId(4);

fn rect(y0: f64, y1: f64) -> Rect {
    Rect { x0: 0.0, y0, x1: 320.0, y1 }
}

fn text_only_scroll_view() -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    window.set_bounds(rect(0.0, 600.0));
    window.set_children(vec![SCROLL]);

    let mut scroll = Node::new(Role::ScrollView);
    scroll.set_bounds(rect(0.0, 600.0));
    scroll.set_clips_children();
    scroll.add_action(Action::Focus);
    scroll.set_children(vec![GROUP]);

    let mut group = Node::new(Role::GenericContainer);
    group.set_bounds(rect(0.0, 600.0));
    group.set_children(vec![FIRST, SECOND]);

    let mut first = Node::new(Role::Label);
    first.set_bounds(rect(0.0, 300.0));
    first.set_value("First paragraph");

    let mut second = Node::new(Role::Label);
    second.set_bounds(rect(300.0, 600.0));
    second.set_value("Second paragraph");

    TreeUpdate {
        nodes: vec![
            (WINDOW, window),
            (SCROLL, scroll),
            (GROUP, group),
            (FIRST, first),
            (SECOND, second),
        ],
        tree: Some(TreeInfo::new(WINDOW)),
        tree_id: TreeId::ROOT,
        focus: WINDOW,
    }
}
```

What UIKit shows: the scroll view is one accessibility element with no label and no value. Neither paragraph is an element of its own; from the source, a leaf's `accessibilityElements` is empty.

Why, from the source: `filter_for_is_accessibility_element` (`filters.rs`) treats a node with `Action::Focus` as a container only when `has_actionable_or_container_child` is true. A `Label` child has no action and is not a container, so the scroll view is a leaf, and `accessibilityElements` (`node.rs`) returns nothing for a leaf. The generic container between them is filtered out by `common_filter`, so the labels are the scroll view's direct children as far as the adapter sees.

Proposed change: a node with `Action::Focus` that has no label, value or description of its own, and has filtered children that can be focused (`can_be_focused`), is a container, not a leaf. Then each paragraph is an element and the scroll view keeps its scroll actions. A scroll view that has its own label would stay as it is.

Why it matters: a page of text in a scroll view is the common shape of an article or a help page. As it is, the text cannot be read paragraph by paragraph.

I can send a patch with a test if this direction is welcome.

---

## Draft 2: extra actions are not custom actions

**Title:** accesskit_ios: custom actions are not exposed, and a child button of a leaf element cannot be reached

**Body**

Versions: `accesskit_ios` 0.3.0, `accesskit` 0.25.2, `accesskit_consumer` 0.39.3. Checked on Mac Catalyst by reading the elements' UIAccessibility properties. I did not run VoiceOver.

An element that offers a second action next to its own click (a list row with a "Delete" swipe action, for example) has no way to expose that action. Two shapes come to mind, and neither works:

1. a button child of the row;
2. `Node::custom_actions` on the row, handled through `Action::CustomAction`.

Tree for the first shape:

```rust
use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};

const WINDOW: NodeId = NodeId(0);
const ROW: NodeId = NodeId(1);
const DELETE: NodeId = NodeId(2);

fn row_with_a_delete_button() -> TreeUpdate {
    let bounds = Rect { x0: 0.0, y0: 0.0, x1: 320.0, y1: 56.0 };

    let mut window = Node::new(Role::Window);
    window.set_bounds(bounds);
    window.set_children(vec![ROW]);

    let mut row = Node::new(Role::ListItem);
    row.set_bounds(bounds);
    row.set_label("Message from Sam");
    row.add_action(Action::Click);
    row.set_children(vec![DELETE]);

    let mut delete = Node::new(Role::Button);
    delete.set_bounds(bounds);
    delete.set_label("Delete");
    delete.add_action(Action::Click);

    TreeUpdate {
        nodes: vec![(WINDOW, window), (ROW, row), (DELETE, delete)],
        tree: Some(TreeInfo::new(WINDOW)),
        tree_id: TreeId::ROOT,
        focus: WINDOW,
    }
}
```

What UIKit shows: the row is one element, a leaf, with no `accessibilityCustomActions`. "Delete" is not reachable; from the source, a leaf's `accessibilityElements` is empty.

Why, from the source:

- `filter_for_is_accessibility_element` (`filters.rs`) makes a node with any action other than focus and scroll a leaf, and `accessibilityElements` (`node.rs`) hides a leaf's children, so the button child is not listed.
- `Action::CustomAction` appears in `NON_SCROLL_ACTIONS` (`node.rs`) and so also makes a node a leaf, but nothing in the crate reads `Node::custom_actions` or builds a `UIAccessibilityCustomAction`. A search for `custom_action` in `src/` finds only that list entry.

UIKit's way to offer extra actions is `accessibilityCustomActions` (a `UIAccessibilityCustomAction` per action, found in the VoiceOver actions rotor).

Proposed change:

- Return `Node::custom_actions` from `accessibilityCustomActions`, one `UIAccessibilityCustomAction` per entry, named by its `description`. Running one sends `Action::CustomAction` with `ActionData::CustomAction(id)`.
- Open question for the maintainers: also expose the button children of a leaf as custom actions of their parent (the first shape above), or document that a toolkit must use `custom_actions` for this. The first needs no change in the toolkit's tree; the second is the smaller change.

I can send a patch for the first point with a test if this direction is welcome.

---

## Draft 3: announcements are listed as elements

**Title:** accesskit_ios: a zero-size live region used for announcements is listed as an accessibility element

**Body**

Versions: `accesskit_ios` 0.3.0, `accesskit` 0.25.2, `accesskit_consumer` 0.39.3. Checked on Mac Catalyst by reading the elements' UIAccessibility properties. I did not run VoiceOver.

A toolkit that wants to speak a short message without showing it (a "Copied" confirmation) can add a live region node with no size and no touch target. With `accesskit_ios` the node is also listed as an accessibility element, with a zero frame.

Tree:

```rust
use accesskit::{Live, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};

const WINDOW: NodeId = NodeId(0);
const NOTICE: NodeId = NodeId(1);

fn silent_notice() -> TreeUpdate {
    let mut window = Node::new(Role::Window);
    window.set_bounds(Rect { x0: 0.0, y0: 0.0, x1: 320.0, y1: 600.0 });
    window.set_children(vec![NOTICE]);

    let mut notice = Node::new(Role::Label);
    notice.set_bounds(Rect::ZERO);
    notice.set_touch_transparent();
    notice.set_value("Copied");
    notice.set_live(Live::Polite);

    TreeUpdate {
        nodes: vec![(WINDOW, window), (NOTICE, notice)],
        tree: Some(TreeInfo::new(WINDOW)),
        tree_id: TreeId::ROOT,
        focus: WINDOW,
    }
}
```

What UIKit shows: the notice is an element of the window with an `accessibilityFrame` of zero. A screen reader that walks the elements meets it as an item without a place on the screen. From the source (`node.rs`), its traits are "updates frequently" (a live node) and "allows direct interaction" (a touch-transparent node), and its label is its value, "Copied".

From the source, the announcement itself is wanted: `event.rs` posts the live node's label as an announcement when the node is added or its label changes. The gap is only that the node is also an element. `filter_for_is_accessibility_element` (`filters.rs`) has no case for a live node with an empty frame.

Proposed change: do not report a node as an accessibility element when it is a live region, touch-transparent and has an empty frame, and keep posting its announcement. Or, more generally, a node with an empty frame and no actions is not an element.

I can send a patch with a test if this direction is welcome.

---

## Draft 4: a modal dialog is neither modal nor a group

**Title:** accesskit_ios: a modal dialog is not reported as modal, and has no accessibility container type

**Body**

Versions: `accesskit_ios` 0.3.0, `accesskit` 0.25.2, `accesskit_consumer` 0.39.3. Checked on Mac Catalyst by reading the elements' UIAccessibility properties. I did not run VoiceOver.

A dialog node with the modal flag is exposed like any other container. UIKit reports it as neither modal nor a group, so nothing hides the elements behind it.

Tree:

```rust
use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};

const WINDOW: NodeId = NodeId(0);
const BEHIND: NodeId = NodeId(1);
const DIALOG: NodeId = NodeId(2);
const CANCEL: NodeId = NodeId(3);
const CONFIRM: NodeId = NodeId(4);

fn modal_dialog() -> TreeUpdate {
    let screen = Rect { x0: 0.0, y0: 0.0, x1: 320.0, y1: 600.0 };
    let card = Rect { x0: 20.0, y0: 200.0, x1: 300.0, y1: 400.0 };

    let mut window = Node::new(Role::Window);
    window.set_bounds(screen);
    window.set_children(vec![BEHIND, DIALOG]);

    let mut behind = Node::new(Role::Button);
    behind.set_bounds(Rect { x0: 20.0, y0: 20.0, x1: 300.0, y1: 76.0 });
    behind.set_label("Settings");
    behind.add_action(Action::Click);

    let mut dialog = Node::new(Role::Dialog);
    dialog.set_bounds(card);
    dialog.set_label("Delete this note?");
    dialog.set_modal();
    dialog.set_children(vec![CANCEL, CONFIRM]);

    let mut cancel = Node::new(Role::Button);
    cancel.set_bounds(Rect { x0: 30.0, y0: 330.0, x1: 150.0, y1: 380.0 });
    cancel.set_label("Cancel");
    cancel.add_action(Action::Click);

    let mut confirm = Node::new(Role::Button);
    confirm.set_bounds(Rect { x0: 170.0, y0: 330.0, x1: 290.0, y1: 380.0 });
    confirm.set_label("Delete");
    confirm.add_action(Action::Click);

    TreeUpdate {
        nodes: vec![
            (WINDOW, window),
            (BEHIND, behind),
            (DIALOG, dialog),
            (CANCEL, cancel),
            (CONFIRM, confirm),
        ],
        tree: Some(TreeInfo::new(WINDOW)),
        tree_id: TreeId::ROOT,
        focus: WINDOW,
    }
}
```

What UIKit shows: the dialog's `accessibilityContainerType` is none and `accessibilityViewIsModal` is false. From the source nothing hides the "Settings" button behind the dialog, so it stays an element.

Why, from the source: `container_type` (`node.rs`) maps tables, lists, landmarks and `Role::Group` only; `Role::Dialog` and `Role::AlertDialog` fall to none. A search for `modal` in `src/` finds nothing, so `Node::is_modal` is never read.

Proposed change:

- Report `Role::Dialog` and `Role::AlertDialog` with container type semantic group, so UIKit announces the dialog's label on entering it.
- Report `accessibilityViewIsModal` true for a node with `is_modal()`.

An open question: UIKit documents `accessibilityViewIsModal` for views, and I have not checked whether it takes effect on an element object returned from `accessibilityElements`. If it does not, the adapter would instead leave the siblings of the modal node out of the parent's `accessibilityElements` while the modal node exists.

I can send a patch with a test if this direction is welcome.
