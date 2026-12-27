# Framebind's desktop widgets: what exists, what the first-party app needs, and the order of work (design)

**Status:** a draft for the maintainer, written on 2026-12-18. Nothing here is decided or built. It writes the widget list and its order that [D-SCOPE-31](../decisions.md#d-scope-31) leaves open ("the list and its order are not written yet").

**The decision it serves.** [D-SCOPE-31](../decisions.md#d-scope-31) (2026-12-18): Framebind builds and maintains its own widgets for every platform, the desktop included, the desktop-only widgets too. gpui-kit's components are the design reference: their look, states and API shapes may be borrowed, and no gpui-kit or `gpui` code is copied ([D-SCOPE-30](../decisions.md#d-scope-30)'s licence rule stands). Until Framebind's set covers a desktop app's needs, that app can use gpui-kit on Framebind's desktop hosts: supported, never bundled. The first-party app's desktop version is built with Framebind's widgets; it stays on the current Tauri desktop app until they cover its screens. The widgets are ranked under [D-SCOPE-14](../decisions.md#d-scope-14), led by the first-party app's screens. [D-SCOPE-13](../decisions.md#d-scope-13) keeps the desktop measured against desktop frameworks, in [`desktop-parity.md`](../desktop-parity.md).

**How facts are marked.** A fact about Framebind's code is marked **checked** with the file it was read in, as it stands in the working tree on 2026-12-18. Other sessions hold uncommitted edits in that tree (`AGENTS.md`, `decisions.md`, the hosts plan and the public-API lists among them), and the facts were not compared with `HEAD`: a fact read in a file with uncommitted edits may rest on one of them. A fact not read in the code in this session is marked **not checked**. The names of WinUI 3, GTK 4 and libadwaita, and AppKit controls in the tables come from the platforms' public documentation as recalled, not read in this session: every one is **not checked**. gpui-kit facts come from its public pages (README and `gpui-kit.com`), read in a browser fetch on 2026-12-18; nothing of gpui-kit was cloned or downloaded, and no code of it is quoted. A gpui-kit page that was fetched is marked "page read"; a component known by its name in the catalogue only is marked "name only".

**Words used here.**
- *Desktop host*: the native Mac host (AppKit) in `framebind-apple`, the Linux host in `framebind-linux`, the Windows host in `framebind-windows`.
- *The overlay layer*: the window-level layer of [`roadmap.md`](../roadmap.md) R-CORE-4, designed in [`2026-11-13-components-plugins-future.md`](2026-11-13-components-plugins-future.md) §12, and built by lane E2 of [`2026-12-11-app-builder-essentials.md`](2026-12-11-app-builder-essentials.md) (rows U9, U10, U11, F8, F10).
- *Tier* (section 3): tier 1a, tier 1b, tier 2, tier 3, as defined there.

## 1. What exists

### 1.1 The input core already has

These are the parts of `framebind-core` a desktop widget builds on. Each is **checked** in the file named.

| What | Where | Notes |
| --- | --- | --- |
| Hover | `BuildCx::on_hover_change` (`framebind-core/src/view/mod.rs:810`), `App::hover`, `App::hover_end` | The nearest element with a handler under a pointer that is not pressed; a touch never hovers |
| Cursor shapes | `BuildCx::set_cursor`, `Cursor` (`framebind-core/src/cursor.rs`) | Six shapes: `Default`, `Text`, `Pointer`, `ResizeHorizontal`, `ResizeVertical`, `NotAllowed`; `#[non_exhaustive]` |
| Right click | `BuildCx::on_secondary_click_at` (`framebind-core/src/view/secondary_click.rs:46`) | Core's contract gives the handler the release point in local dp; never taps, never moves the focus; its doc asks for the same menu through `on_context_key` and `accessibility_action`. The Linux host sends a right click whole at the press, since Linux desktops open a menu then (L2's fix round, item 7, **checked** in the hosts plan) |
| The context-menu key | `BuildCx::on_context_key` (`framebind-core/src/view/mod.rs`, near line 1176) | Shift+F10 on Linux is the context-menu key (`docs/host-contract.md`, Linux keys) |
| Wheel and trackpad | `BuildCx::on_scroll_input(e, Axis, f)` with `AxisScroll` (`framebind-core/src/view/mod.rs:1217`) | Scroll chaining by returning false at an edge |
| Keys a widget claims | `BuildCx::on_key` (`framebind-core/src/view/keys.rs:36`), `BuildCx::on_menu_key` (same file) | `on_menu_key` gives a field's open menu the arrows, Home, End, Enter, Escape, Tab and Space, never a typed character |
| Shortcuts | `BuildCx::on_shortcut` (`framebind-core/src/view/mod.rs:1119` doc) | A key with exact `Modifiers`, while the element is shown and not behind a modal |
| Modifiers | `Modifiers { shift, ctrl, alt, meta }` (`framebind-core/src/text_input/mod.rs:507`) | No "primary modifier" (Command on the Mac, Control elsewhere); no `Env` value tells a widget which one the platform uses (`Env` fields listed in `docs/public-api/framebind-core.txt`) |
| Adjustable values | `BuildCx::on_adjust` (`framebind-core/src/view/adjust.rs:40`; used by `framebind-widgets/src/slider/mod.rs:564`) | Arrows, Home, End, Page Up, Page Down and a screen reader's increment and decrement |
| Focus groups | `BuildCx::set_focus_group` (`framebind-core/src/view/mod.rs:1113`) | One Tab stop for a set of choices; arrows move inside |
| Paint above siblings | `BuildCx::set_on_top` (`framebind-core/src/view/mod.rs:996`) | Paints after the tree, clipped only by its nearest clipping scroller; still laid out in place. This is all of the overlay today: the window-level layer is not built |
| Density | `Density::{Touch, Compact}` (`framebind-core/src/density.rs`) | The Linux driver sets `Compact` (`framebind-host/src/driver/mod.rs:95`); the Apple host maps a code to it (`framebind-apple/src/host.rs:70`) |
| Accessibility roles | `Role` (`framebind-core/src/semantics/mod.rs:21`) | Has `Menu`, `MenuItem`, `ListBox`, `ListBoxOption`, `TabList`, `Tab`, `Checkbox`, `Radio`, `RadioGroup`, `Slider`, `Dialog`, `List`, `ListItem`, `ScrollView` and the basic ones. Has no tree, tree item, table, row, cell, column header, tooltip, toolbar, menu bar, splitter, combo box or link role |
| Semantics fields | `Semantics` (`framebind-core/src/semantics/mod.rs`) | `role`, `label`, `value`, `hidden`, `disabled`, `toggled`, `mixed`, `selected`, `live`, `set_size`, `position`, `range`, `focus_ring`, `modal`, `error`. No `expanded`, no description, no level, no multi-select flag, no keyboard shortcut |
| Gesture events | `PanEvent { phase, dx, dy, vx, vy, x, y, zoom }` (`framebind-core/src/gesture/mod.rs:70` to `90`; `zoom` is the scale the element is drawn at) | No pointer kind and no button: a pan cannot tell a mouse drag from a finger |
| Tap | `on_tap`, `on_tap_at`, `on_double_tap_at` (`framebind-core/src/view/mod.rs`) | No modifiers in the call; whether a tap handler can read the held modifiers another way is **not checked** |
| The clipboard | `clipboard_copy(text: &str, sensitive: bool)` (`framebind-core/src/text_input/mod.rs:1002`), `SENSITIVE_CLIP_MS = 60_000` (same file, line 41) | A sensitive copy is marked for the platform and cleared 60 s later through `PlatformRequest::ClearClipboard` (lines 1002 to 1018). Only that timer queues the request (`text_input/mod.rs:1018`): no public call clears a sensitive copy sooner, on lock or sign-out (**checked** by search of `docs/public-api/framebind-core.txt` for "clear": `App::clear_text_caches` clears text caches, not the clipboard) |
| Secret copies per host | `Env.secret_copies` (`framebind-core/src/view/mod.rs:216`), set by `App::set_secret_copies` | Whether the platform takes the copy of a shown secret. The Apple host sets it false on every Apple host but an iPhone running its own build, and drops such a copy ([D-SEC-21](../decisions.md#d-sec-21); `framebind-apple/src/host.rs:690` to `695`): **on the native Mac no sensitive copy reaches the clipboard today**, and a widget offers none |
| Sensitive shown text | `Text::sensitive` (`framebind-widgets/src/text.rs:84`), over `TextStyle::sensitive` (`framebind-text/src/wrap/mod.rs:66`) | Marks text an app shows that is a secret (a recovery code, a decrypted note): no cache, wiped when it goes. Read through a closure where it is kept |
| Test harness | `TestApp::hover`, `hover_end`, `secondary_click`, `wheel`, `trackpad_scroll` (`framebind-test/src`) | Every desktop input above can be tested with no device |

### 1.2 What the desktop hosts deliver today

From [`AGENTS.md`](../../AGENTS.md) (the repository map) and the execution notes of [`plans/2026-12-11-windows-linux-hosts.md`](../plans/2026-12-11-windows-linux-hosts.md), **checked** in those two files:

| Host | Window | Hover, right click, cursor, wheel | Keys | Text input, secure entry | Clipboard | Accessibility |
| --- | --- | --- | --- | --- | --- | --- |
| Native Mac (`framebind-apple`, `apple/.../macOS/`) | yes | yes (`PointerInput`, `ScrollInput`) | partly: see "Shortcuts on the Mac" below | yes (`TextInputView`, `SecureInput`) | plain copies yes (`Clipboard`); sensitive copies refused (D-SEC-21) | yes (AppKit elements) |
| Linux (`framebind-linux`) | yes, Wayland (L1a, reviewed) | built, not reviewed (L2 step 2: `wayland/pointer/`, `wayland/cursor/`); motion, the left button and a notched wheel ran on Linux under a headless sway with a virtual mouse (L2's fix round); the cursor's shapes and a touchpad have not run | built, not reviewed (L2 step 3) | no (L4a not built) | no (L4b not built) | no (L6 not built) |
| Windows (`framebind-windows`) | no: `run` starts nothing and no window opens | decoders only (W0) | decoders only | no (W4a) | decisions only (`clipboard/`) | no (W6) |

Not in the hosts plan at all (its non-goals, **checked** in [`2026-12-11-windows-linux-hosts-design.md`](2026-12-11-windows-linux-hosts-design.md) line 42): multiple windows, owned and modal windows, drag and drop between apps, rich clipboard formats and files. The window bar (header bar) is task L3c, and the file dialogs are task D1; neither is built.

**Shortcuts on the Mac.** The Apple host's key table (`framebind-apple/src/keys/mod.rs`, one table for the iPhone and the native Mac, **checked**) hands the app no Command shortcut but a few: `route` sends a press with Command to `command_row` (lines 186 and 218), which passes every Command press on to the system except Command+A, C, X and V (sent to the app as Control), the arrows, Command+[ (Back) and Control+Command+S (the sidebar's key, the one press sent with `meta`); `option_row` (line 247) passes on every press with Control or Option; and `Mods::for_app` sets no `meta` (lines 70 to 78). So on the Mac, Command+K, Command+S, Command+Enter, a menu's shortcuts and Command+click reach no app handler today. The table is the Apple lane's; task AK1 in section 4.1 names the change.

So the native Mac host is the desktop host where most desktop widgets can be built and seen today: pointer, wheel, text input, accessibility and plain copies work, and app shortcuts and sensitive copies do not. The Linux host's pointer and keys are built and not reviewed, and only part of them has run on Linux. Windows waits for the PC.

**How a mouse press reaches a widget.** A press of the primary mouse button takes the same path as a finger: the hosts design says so (§7.1, **checked**), K2's execution note keeps the gesture arena unchanged for it, and the only check of `PointerKind::Mouse` in core's `app/`, `gesture/`, `editable/` and `view/` is the hover state's (`framebind-core/src/app/hover/mod.rs:43`); `framebind-widgets` has none (all **checked** by search). So a mouse drag is a pan wherever a finger's would be: what that does in a scroll view, a swipe row and a field was **not checked** by running it, and DW2 (section 4.3) settles it.

### 1.3 Every widget, on the desktop

One row per public widget of `framebind-widgets` (from `framebind-widgets/src/lib.rs`, **checked**), and the look and motion crates. The columns say what the widget does with a mouse, a trackpad and a keyboard.

- **Hover**: the widget imports the shared hover state (`framebind-widgets/src/hover.rs`), **checked** by the import in its file. A widget built from `button` or `icon_button` has their hover.
- **Ring**: the widget sets the look's focus ring (`focus_ring` in its file), **checked**.
- **Wheel**: the widget takes wheel and trackpad scrolling through `on_scroll_input` itself or through a `scroll_view` inside it, **checked**.
- **Right click**: the widget has `on_secondary_click_at`, **checked**.
- **Cursor**: the widget sets a cursor with `set_cursor`, **checked**.
- **Compact**: the Soft look has `Compact` tokens for it (the type scale from `framebind-widgets/src/soft.rs:188`, the controls from line 250 to 266: 24 dp targets, 32 dp controls and rows), **checked**. The Glass look's `Compact` tokens come from the Mac's values (`AGENTS.md`, `framebind-look-glass`), **checked** in that line only.

| Widget | Hover | Ring | Wheel | Right click | Cursor | Compact | What it lacks on the desktop |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `button` (`button.rs`) | yes | yes | n/a | no | arrow (none set) | yes | A tooltip; a menu option (dropdown); a default-button role in a dialog |
| `icon_button` (`icon_button.rs`) | yes | yes | n/a | no | arrow | yes | A tooltip, which an icon-only button needs most on the desktop |
| `checkbox` (`checkbox.rs`) | yes | yes | n/a | no | arrow | yes (`CHECKBOX_COMPACT`) | Nothing found for the desktop |
| `radio`, `radio_group` (`radio.rs`) | yes | yes | n/a | no | arrow | yes (`RADIO_COMPACT`) | Nothing found |
| `switch`, `switch_row` (`switch.rs`) | yes | yes | n/a | no | arrow | yes (`SWITCH_COMPACT`) | Nothing found |
| `slider` (`slider/mod.rs`) | yes | yes | no | no | arrow | yes (`SLIDER_COMPACT`) | The wheel over a focused slider (WinUI and GTK move it; **not checked**) |
| `segmented`, `segment` (`segmented/mod.rs`) | yes | yes, focus group | n/a | no | arrow | yes | A tooltip for `icon_only` segments |
| `chip`, `chip_row` (`chip.rs`) | yes | yes, focus group | yes (`chip.rs:301`, a horizontal `scroll_view`) | no | arrow | yes (`CHIP_COMPACT`) | A remove button for a tag; a context menu |
| `text_field`, `secret_field` (`field/`) | yes (`field/layout.rs`, `slots.rs`, `eye.rs`) | yes | n/a | yes (`field/touch.rs:139`: opens the Cut, Copy, Paste menu at the point) | yes: `Text` over the field, `Default` over the menu, the eye and the slots | yes | **Mouse text selection**: the field's own handlers are a tap, a double tap, a long press and its drag, a right click and an accessibility click (`field/touch.rs`, module doc), and the keys select with Shift and the arrows (`framebind-core/src/text_input/key_command/mod.rs:66`); no handler of the field's is for a mouse drag, a triple click or a Shift+click (**checked** by search in `field/`). What a mouse drag on a field does today is **not checked** (see "How a mouse press reaches a widget" above). The field's menu is the touch toolbar's set (Cut, Copy, Paste, Select all) on the field's on-top layer, with no shortcut labels |
| `search_field` (`search_field.rs`) | through the field | through the field | n/a | through the field | through the field | `Touch`'s sizes in a `Compact` window (`soft.rs:251`) | A shortcut hint (the first-party app shows "Ctrl+K"); whether Escape clears it is **not checked** |
| `list_row`, `list_section` (`grouped_list.rs`) | yes | yes | n/a | no | arrow | yes (`LIST_COMPACT`) | A context menu; actions shown on hover and on focus inside the row; multi-selection with Ctrl, Command and Shift clicks |
| `virtual_list` (`list/`) | n/a | through its rows | yes (through `scroll_view`) | no | n/a | n/a | A scroll bar; a selection model; keyboard moves through rows other than Tab |
| `scroll_view` (`scroll/`) | n/a | yes (`scroll/view/mod.rs`) | yes (`on_scroll_input`) | no | n/a | n/a | **A scroll bar**: no indicator or thumb is drawn (no match for "indicator" or "thumb" in `scroll/view/mod.rs`) |
| `swipe_row` (`swipe/mod.rs`) | no | through its content | n/a | no | arrow | n/a | Its actions open on the context-menu key as a sheet over the row's end (`swipe/mod.rs:112`); no right click opens them; whether a mouse drag swipes the row is **not checked** |
| `sidebar`, `sidebar_button` (`sidebar.rs`) | yes | yes, focus group, `on_key` | through its content | no | arrow | the look's `SidebarStyle`; whether it differs by density is **not checked** | A rail form (icons only, with tooltips); sections with headings; counts; a context menu per row; a second level. It hides whole in a window under 640 dp and toggles with Control+Meta+S (`sidebar.rs:357`) |
| `tab_bar` (`tab_bar.rs`) | yes | yes, focus group | n/a | no | arrow | `Touch`'s sizes in a `Compact` window (`soft.rs:250`, `TOUCH_TAB_BAR` at `soft.rs:260`) | A bottom bar for narrow windows; there is no top tab strip |
| `top_bar` (`top_bar.rs`) | through `icon_button` | through `icon_button` | n/a | no | arrow | yes (`TOP_BAR_COMPACT`) | Window buttons and a drag area (task L3c's `window_bar`); a toolbar with overflow |
| `dialog` (`dialog/`) | through `button` | yes | n/a | no | arrow | yes | A default button that Enter reaches from anywhere in the dialog. The scrim covers the window since 2026-12-25 (`BuildCx::set_covers_window`); a dialog in a scroll view still goes with it (`AGENTS.md`, "Common traps") |
| `snackbar_host`, `show_snackbar` (`snackbar.rs`) | yes | yes | n/a | no | arrow | yes | A desktop place (the bottom trailing corner) and a stack of more than one; a snackbar shown during a dialog is out of reach of the keyboard (`AGENTS.md`, "Common traps") |
| `notice` (`notice.rs`) | through `button` | through `button` | n/a | no | arrow | yes | Nothing found |
| `empty_state` (`empty_state.rs`) | through `button` | through `button` | n/a | no | arrow | yes | Nothing found |
| `progress_bar`, `spinner` (`progress.rs`) | n/a | n/a | n/a | n/a | n/a | n/a | Nothing found |
| `avatar` (`avatar.rs`) | none on purpose (`avatar.rs:48`: its row has the hover) | n/a | n/a | n/a | n/a | yes | Nothing found |
| `navigator` (`navigator/mod.rs`) | n/a | n/a | n/a | no | n/a | n/a | Back by the mouse's back button goes through `App::back` (hosts design §7.1, **checked** in that spec); nothing else found |
| `scaffold` (`scaffold.rs`), `labelled`, `width_layout`, `show_when`, `theme_override`, `card`, `row`, `column`, `divider`, `spacer`, `text`, `caption`, `icon`, `illustration` | n/a | n/a | n/a | n/a | n/a | n/a | Layout and display pieces: nothing desktop-specific found |
| Looks: `SOFT` (`soft.rs`), `GLASS` (`framebind-look-glass`) | | | | | | both densities | No look follows WinUI's or GTK's own style (parity rows "Fluent design kit", "Material design kit": Not planned, **checked** in `desktop-parity.md`) |
| Motion: `animated_show`, `cross_fade`, `animated_size` (`framebind-motion`) | | | | | | | Nothing desktop-specific |

**Widgets that do not exist** (no export in `lib.rs`, **checked**): menu or dropdown menu, select, combo box or suggestion list, tooltip, popover, tree, table, splitter, scroll bar, tag input, copy button, badge, expander, toolbar, status bar, top tab strip, date and time fields, number field, window bar, menu bar, shortcut label, skeleton.

## 2. What the first-party app needs on the desktop

The first-party desktop app today is the Tauri app in `desktop/`, which ships the website build (`CLAUDE.md` §1 and §9). So the website's screens are the desktop app's screens. A survey of `website/src` (2026-12-18, read-only) gave the facts below; the facts this spec rests on most were read again (`FolderRow.tsx:107`, `useGlobalHotkey.ts:91`, `secret-clipboard.ts:23`, `Sidebar.tsx:214`, `FilePicker.tsx:111`, `NoteEditor.tsx:606`): **checked**. The rest are **checked** by the survey's greps, not read line by line again. `desktop/` itself adds a tray menu (Show, Lock Vault, Quit) and close-to-tray (`desktop/src-tauri/src/tray.rs`, **checked**), and an auto-lock timer (`desktop/src-tauri/src/auto_lock.rs`, **checked**); those are host or plugin work, not widgets.

What the website uses: its own primitives (`website/src/shared/ui/`), a few Mantine 9 components (Modal, Popover, Tooltip, ScrollArea, Notification and the like), Tiptap 3 for rich text, `@dnd-kit/core` for dragging notes, lucide icons. It uses no menu, select, table, tree or date picker from a library: those it has are its own or native HTML inputs.

### 2.1 Patterns, by screen

A path is under `website/src/`. A bare file name is in its screen's folder under `features/` (for example `NotesToolbar.tsx` is `features/notes/components/NotesToolbar.tsx`).

| Pattern | Screens and files |
| --- | --- |
| **Sidebar**, collapsible to an icon rail | Every signed-in screen: `app/shell/Sidebar.tsx` (248 px, or 64 px collapsed, line 214; nine items; a tooltip on each item while collapsed, line 351) |
| **Top bar** with search, quick capture, theme switch, notification centre, avatar | `app/shell/TopBar.tsx` |
| **Status bar** (footer, sync status that opens the sync settings) | `app/shell/FooterStatus.tsx` |
| **List beside a tree** (master and detail) | Notes: `features/notes/pages/Notes.tsx` (the folder panel `NotesFolderPanel` beside `NotesListView`; the panel collapses to a strip). Viewing and editing a note are separate routes, not a split pane |
| **Resizable panes** | None found: only collapsible panels |
| **Context menu** (right click) | Notes folder rows only: `features/notes/components/FolderRow.tsx:107` (the only `onContextMenu` in the tree), menu in `FolderContextMenu.tsx` with arrows, Home, End and Escape |
| **"More" menus** on rows and cards | Notes rows (`NoteListItem.tsx`, `NoteRowMenu`), links (`LinkCard.tsx`, `LinkCardMenu.tsx`), prompts (`PromptCardMenu.tsx`), folder rows (a menu button) |
| **Dropdown menus** from toolbar buttons | Notes toolbar filter and more menus (`NotesToolbar.tsx`), links toolbar more menu (`LinksToolbar.tsx`) |
| **Sort controls** | Notes, links, vault toolbars (`NotesToolbar.tsx`, `LinksToolbar.tsx`, `VaultToolbar.tsx`) |
| **View toggle** (list or grid) | Notes (`NotesToolbar.tsx:614`), links (`Links.tsx:80`) |
| **Category bars** (a row of buttons that scrolls) | Links (`Links.tsx:828`), vault (`Vault.tsx:796`), prompts (`Prompts.tsx:673`), templates |
| **Tabs** with the tab role | Profile (`features/account/components/profile/ProfileTabs.tsx`, arrows, Home, End) |
| **Keyboard shortcuts** | Ctrl+Shift+N quick capture, Ctrl+K or Command+K global search, Ctrl+S or Command+S save (`features/quick-capture/hooks/useGlobalHotkey.ts:91`); in every modal Escape closes and Ctrl or Command+Enter submits (`shared/ui/forms/ModalShell.tsx`, `shared/ui/feedback/DialogLayer.tsx`) |
| **Shortcut hints** | The "Ctrl+K" badge in the notes search field (`SearchField.tsx:78`); key hints in the search palette's footer (`GlobalSearchModal.tsx`) |
| **Command palette** | Global search (`features/search/components/GlobalSearchModal.tsx`, Command+K); the editor's slash menu (`features/notes/editor/menus/SlashMenu.tsx`) |
| **Tooltips** | About 280 native `title` attributes (icon buttons, the collapsed sidebar, the password field's buttons); Mantine Tooltip in three places |
| **Dialogs** | About 40 dialogs on one shell (`shared/ui/forms/ModalShell.tsx`); confirm and text-prompt dialogs (`shared/ui/feedback/ConfirmProvider.tsx`) on 16 screens; the vault item's detail (`features/vault/components/VaultItemDetail.tsx`); settings as a dialog-style page (`features/settings/components/SettingsDialog.tsx`) |
| **Popovers** | The notification centre (Mantine Popover from the top bar); the notes filter panel |
| **Select boxes** | Their own select with type-ahead (`shared/ui/primitives/select/CustomSelect.tsx`, `useTypeahead.ts`), used on about 25 screens: audit logs, export, import, backup schedule, inbox settings, search filters, settings, templates, the language switch |
| **Search fields and a suggestion list** | Notes search, the search page (`SearchBox.tsx` with the combo box role and a list box of results, arrows and Enter in `useSearchListbox.ts`), settings search (`SettingsDialog.tsx:152`) |
| **Tags** | A tag input (Enter or comma adds, Backspace removes: `shared/ui/forms/TagInputField.tsx`) in the vault item form and the prompt dialog; tag inputs in quick capture and the vault edit dialog; tag chips on notes and templates; chip rules in links' smart collections |
| **Secret fields** | `shared/ui/forms/PasswordField.tsx` (reveal toggle, a generator of 18 characters, a copy button, a strength bar); the vault's masked values with reveal and copy (`VaultItemBits.tsx`, `SecretValue`), re-masked after 30 s (`Vault.tsx`, `handleRevealField`); inbox codes (`InboxAccessDialog.tsx`); backup codes |
| **Copy buttons** | Through `copySecret`, cleared after 60 s and on lock, sign-out and page hide (`shared/lib/clipboard/secret-clipboard.ts`, lines 1 to 5, 23, 25 and 234): masked vault values, generated passwords, recovery keys, backup codes, the inbox secret token, and decrypted content that is no field's value: prompt text (`Prompts.tsx:338`, `:894`; `usePromptUse.tsx:46`, `:71`) and note share links with the key in their fragment (`NoteViewer.tsx:547`, `:1321`). Plain copies (a link's address, a profile id, a note's plain text at `NoteViewer.tsx:420`) are not cleared |
| **QR code** | A note share link's QR code, drawn on the device so the key in the link never leaves it (`features/sharing/lib/shareQr.ts`), shown in a dialog of the note viewer |
| **Bulk selection** | A checkbox per row and a floating bar of actions: notes (`BulkOperations.tsx`), links (`LinksBulkActionsBar.tsx`), prompts (`PromptBulkBar.tsx`) |
| **Actions shown on hover** | Notes rows and folder rows, link rows (`link-row.css:97`: shown on hover and while the focus is inside); always shown on touch |
| **Drag and drop inside the app** | Notes dragged onto folders, with scrolling at the list's edge (`features/notes/components/dnd/NotesDndContext.tsx`, `features/notes/hooks/useDragEdgeScroll.ts`); no drag to reorder |
| **File drop and file picking** | Import and restore (`features/import-export/components/FilePicker.tsx:111`), bookmark import (`BookmarkFilePicker.tsx`), images dropped into the editor (`NoteEditor.tsx:606`) |
| **Tables** | No data table: audit logs are rows in a CSS grid with rows that expand (`features/dashboard/pages/AuditLogs.tsx`); the dashboard's activity chart has a small `<table>`; the editor has tables inside notes |
| **Trees** | The notes folder tree (`NotesFolderPanel.tsx`, `FolderRow.tsx` with a chevron and the expanded state); no tree role |
| **Expanders** | Folder rows, prompt cards (`PromptCard.tsx:226`), audit log rows |
| **Lists** | Incremental lists of 50 more at a time, not virtualised (`shared/lib/useIncrementalList.ts`) on notes, links, vault, prompts |
| **Toasts and banners** | Toasts at the bottom right, 4 s for status and 7 s for errors (`shared/ui/feedback/notice.ts`); a lasting clipboard notice with "Clear clipboard"; banners (offline, drafts, recovery) |
| **Empty states, skeletons, progress** | Empty states on notes, links, vault, prompts; skeletons on the dashboard (`DashboardPanel.tsx`, `StatsBand.tsx`); spinners and progress bars |
| **Badges** | Sync pills (`VaultItemBits.tsx`, `SyncBadge`), counts, prompt badges |
| **Rich text** | The note editor (`features/notes/pages/NoteEditor.tsx`, Tiptap with tables, task lists, code blocks, maths, links, images, a bubble menu, a slash menu, block drag handles); read-only in the note viewer and the shared note |
| **Date, time, colour, range** | Native date input (export, `ExportParts.tsx:154`), native time input (backup schedule, `ScheduleForm.tsx:127`), native colour and range inputs (the image annotator, `ImageAnnotator.tsx`) |
| **Avatar picker** | A grid of generated avatars (`AvatarPicker.tsx`) |
| **Menu bar** | None found |

## 3. The inventory

**Tiers** (under D-SCOPE-14, for the desktop):
- **Tier 1a**: a first-party screen needs it, no existing widget or plain composition covers it, and it serves the screens the app switches first: the shell, sign-in and lock, vault, prompts, links, the notes list and folders, search, settings and dialogs.
- **Tier 1b**: a first-party screen needs it, on the screens that follow: the note editor and its tools, import, export and backup, audit logs, the profile's avatar picker, the dashboard.
- **Tier 2**: what a typical desktop product app needs that the first-party app does not (desktop parity baseline, B of 5 or more in `desktop-parity.md`).
- **Tier 3**: everything else.

**Exists**: yes, partly or no, from section 1 (**checked**). **gpui-kit**: the matching component on `gpui-kit.com/component/` ("page read" or "name only"). **Native**: WinUI 3; GTK 4 and libadwaita; AppKit, all **not checked**.

| Widget | First-party screen | Exists | Desktop gap | gpui-kit | Native (WinUI 3 / GTK 4, libadwaita / AppKit) | Tier |
| --- | --- | --- | --- | --- | --- | --- |
| Pointer pass on the existing widgets | every screen | partly | Right click on rows and chips, the swipe row's actions on a right click, hover on what lacks it, cursor rules | (each component) | (each control's pointer states) | 1a |
| Field mouse selection | every form | partly | Press and drag, double and triple click, Shift+click, drag past the edge scrolls | Input (page read) | TextBox / GtkText / NSTextField | 1a |
| Scroll bar | every list and page | no | No bar or thumb on `scroll_view` and `virtual_list` | Scrollable (name only) | ScrollBar in ScrollViewer / GtkScrollbar / NSScroller | 1a |
| Shortcut value and shortcut label | search field hint, palette footer, menus | no | No platform modifier; no label in the platform's form | Kbd (page read) | KeyboardAccelerator text / GtkShortcutLabel / NSMenuItem key equivalent | 1a |
| Copy button | vault, password field, inbox codes, backup codes, prompts, note share links | no | A button that copies under the one-secret rule (with the exception of question 12) and confirms; the clear-now on lock (section 4.1); none of a secret on the Mac today (D-SEC-21) | Clipboard (page read) | a Button with the clipboard API on each | 1a |
| Secret value view (read-only, reveal, re-mask after a time) | vault item detail, inbox codes | partly (`secret_field` with the eye and `read_only`) | Re-mask after a time; one-line scrolling value | Input with `masked` and `mask_toggle` (page read) | PasswordBox / GtkPasswordEntry / NSSecureTextField | 1a |
| Tag field | vault form, prompt dialog, quick capture | no | A field that turns typed text into chips | none (Tag is display only, page read) | none (Community Toolkit TokenizingTextBox) / none / NSTokenField | 1a |
| Badge | vault sync pills, sidebar counts, prompt badges | no | A small count or status pill | Badge (name only) | InfoBadge / none / none | 1a |
| Expander | prompt cards, audit log rows, folder rows | no | A disclosure with the expanded state | Collapsible, Accordion (name only) | Expander / GtkExpander, AdwExpanderRow / disclosure button | 1a |
| Multi-selection for lists | notes, links, prompts bulk actions | no | Ctrl or Command+click, Shift+click, Ctrl+A, Shift+arrows | DataTable selection (page read) | ListView extended selection / GtkMultiSelection / NSTableView multiple selection | 1a |
| Sidebar, desktop form | the shell | partly | An icon rail with tooltips, section headings, counts, a menu per row | Sidebar (page read) | NavigationView / AdwNavigationSplitView with a sidebar list / source list | 1a |
| Menu (context and dropdown) | folder rows, note rows, link and prompt cards, toolbars | no | Everything: the widget, submenus, checked rows, shortcut labels, type-ahead | Menu (page read) | MenuFlyout / GtkPopoverMenu / NSMenu | 1a |
| Dropdown button | notes and links toolbars | no | A button that opens a menu | DropdownButton (name only) | DropDownButton / GtkMenuButton / NSPopUpButton (pull-down) | 1a |
| Tooltip | icon buttons, the collapsed sidebar, password field buttons | no | Everything | Tooltip (page read) | ToolTip / widget tooltip / `toolTip` | 1a |
| Popover | notification centre, filter panels | no (`set_on_top` only) | An anchored panel that light-dismisses | Popover (page read) | Flyout / GtkPopover / NSPopover | 1a |
| Select | about 25 screens | no | Everything; lane E2 row F8 builds the phone form | Select (page read) | ComboBox / GtkDropDown, AdwComboRow / NSPopUpButton | 1a |
| Suggestion list and command palette | global search, search page, settings search, the slash menu | partly (`on_menu_key` exists for a field's menu) | A list box tied to a field, the field keeping the focus | Command (page read), Combobox (name only) | AutoSuggestBox / none built in / NSComboBox, search suggestions | 1a |
| Dialog, desktop pass | about 40 dialogs, confirms | partly (`dialog`) | Default button, Ctrl or Command+Enter, a window-wide scrim | Dialog, AlertDialog (name only) | ContentDialog / AdwAlertDialog, AdwDialog / NSAlert, sheets | 1a |
| Toasts, desktop placement | every screen | partly (`snackbar_host`) | Bottom-trailing place, a short stack, alert and status kinds | Notification (name only) | InfoBar (in page) / AdwToastOverlay / none in-app | 1a |
| Tree | notes folders | no | Everything, with the tree roles | Tree (page read) | TreeView / GtkListView with GtkTreeListModel / NSOutlineView | 1a |
| Category bar | links, vault, prompts | yes (`chip_row`, `segmented`) | None beyond the pointer pass | Tabs (name only) | SelectorBar / AdwViewSwitcher / NSSegmentedControl | 1a (covered) |
| View toggle (list or grid) | notes, links | yes (`segmented`, `Segment::icon_only`) | A tooltip per icon segment | Toggle (name only) | SegmentedButton-like / linked toggle buttons / NSSegmentedControl | 1a (covered) |
| Window bar (header bar) | the window on Linux without server-side decorations | no (task L3c, not built) | All, in the hosts plan | TitleBar (name only) | TitleBar / AdwHeaderBar / the system's title bar | 1a (host plan) |
| Rich text editor | note editor, note viewer, shared note | partly (multi-line plain fields) | Spans, blocks, tables, code, lists, images, a bubble menu | Editor (name only; a code editor) | RichEditBox / GtkTextView / NSTextView | 1b (own spec) |
| Date and time fields | export, backup schedule | no | A typed date and time with a calendar dropdown; lane E2 row F10 builds the phone pickers | DatePicker, TimeField, Calendar (name only) | CalendarDatePicker, TimePicker / GtkCalendar in a popover / NSDatePicker | 1b |
| Skeleton | dashboard | no | A placeholder block; a shimmer needs gradients (R-CORE-13) | Skeleton, Shimmer (name only) | none / none / none | 1b |
| Grid of cards and avatars | links and notes grid views, avatar picker | partly (wrapping rows) | A virtualised grid (essentials lane E4, task E4-9) | GridLayout (name only) | GridView / GtkGridView / NSCollectionView | 1b |
| Colour picker | the image annotator | no | Everything | ColorPicker (name only) | ColorPicker / GtkColorDialog / NSColorWell, NSColorPanel | 1b |
| QR code of a share link | note viewer (share dialog) | not a widget: a `canvas` or image the app draws from the link on the device | The encoder is app or package code (a new dependency needs the maintainer's word, rule 3); the drawn code holds the note's key, so it is shown as sensitive (no cache, wiped) and never logged | none in the catalogue read | none / none / none (Core Image's QR filter on the Mac, **not checked**) | 1b |
| Number field | none found | partly (`InputKind::Number`) | Stepper buttons, the wheel, arrows | NumberInput (name only) | NumberBox / GtkSpinButton / NSStepper with a field | 2 |
| Splitter and resizable panes | none (the app's panes collapse only) | no | Everything; `Cursor::ResizeHorizontal` exists | Resizable (page read) | none built in (Toolkit GridSplitter) / GtkPaned / NSSplitView | 2 |
| Drag and drop inside the app | notes onto folders | no (`on_long_press_drag` gives moves only) | A drag source, drop targets, edge scrolling | (Dock, Tree examples; name only) | CanDrag, AllowDrop / GtkDragSource, GtkDropTarget / NSDraggingSource | 2 (a "Move to" menu covers tier 1a) |
| File drop from the system | import, restore, bookmarks, editor images | no (host non-goal) | Host drag and drop on each OS, then a drop zone | Attachment (name only) | DragDrop / GtkDropTarget / NSDraggingDestination | 2 (file dialogs, task D1, cover tier 1a) |
| Table or data grid | none (audit logs use rows) | no | Columns, sorting, resizing, selection, the table roles | DataTable, Table (page read for DataTable) | Toolkit DataGrid / GtkColumnView / NSTableView | 2 |
| Top tab strip | profile tabs | no (`tab_bar` is a bottom bar) | A strip at the top with the tab role | Tabs (name only) | TabView, SelectorBar / AdwTabBar, AdwViewSwitcher / NSTabView | 2 (profile uses `segmented` in 1a) |
| Toolbar with overflow | the toolbars | partly (`top_bar` with a capped number of `icon_button`s) | Overflow into a menu | Toolbar (name only) | CommandBar / a header bar / NSToolbar | 2 |
| Status bar | the footer status | no | A widget; a `row` composes it | StatusBar (name only) | none / none / none | 2 (composition in 1a) |
| Menu bar inside the window, and app items in the Mac's menu bar | none found | partly (the Mac's menu bar is fixed in Swift: `macOS/MainMenu.swift`) | Items an app sets from Rust; a menu bar on Windows and Linux | Menu (page read) | MenuBar / GtkPopoverMenuBar / the main menu | 2 |
| Breadcrumb, pagination, stepper, rating, carousel, description list, input group, OTP input, settings page, chart, calendar month view, diff, dock, code editor, property grid, ribbon | none | no | Everything | Breadcrumb, code editor (as such), property grid and ribbon are not in the catalogue read; Editor, Pagination, Stepper, Rating, Carousel, DescriptionList, Input Group, OtpInput, Settings, Chart, Calendar, Diff and Dock by name only | (each platform's own) | 3 |

## 4. The order of work

### 4.1 What comes from elsewhere

- **The overlay layer, lane E2** ([`2026-12-11-app-builder-essentials.md`](2026-12-11-app-builder-essentials.md), section 3.2, **checked**): the core layer (R-CORE-4) and the phone forms of the menu, dropdown, bottom sheet and pickers. It is in the 0.1.0 build list and has no plan written (no plan file in `docs/plans/` names it, **checked**). DW11 to DW19 and DW9b wait for it; DW1 to DW10 and DW9a do not. Section 4.2 lists what the desktop asks of its design, so the layer is designed once.
- **AK1, the Apple host's key table (the Apple lane's work, not this spec's).** The table hands the app Command shortcuts and Command+click on the native Mac (section 1.2, "Shortcuts on the Mac"): by mapping Command to Control for every shortcut the app may take, as it already does for A, C, X and V, or by sending `meta` and letting the app read the platform's primary modifier (question 3). The keys the system needs (Command+Q, Command+H, Command+W, the Edit menu's) keep their place in the menu bar. DW4, DW10, DW11, DW15 and DW16 depend on it on the Mac.
- **A clear-now of a sensitive copy (core).** The website clears a copied secret on lock, sign-out and page hide (`website/src/shared/lib/clipboard/secret-clipboard.ts`, lines 5, 25 and 234, **checked**); in core only the 60 s timer queues `ClearClipboard` (section 1.1). A public call that queues the clear of every sensitive copy still pending (each by its serial, so a copy of another app's is not cleared), for an app's lock and sign-out, and for the host's move to the background where the platform allows it. Its own small core task (size S, tier 1a), before DW5.
- **Sensitive copies on the Mac** ([D-SEC-21](../decisions.md#d-sec-21)): the Apple host refuses them off the iPhone. Until the maintainer decides otherwise (question 16), DW5's copy button offers no copy of a secret on the native Mac, as the field's menu offers none (`Env.secret_copies`).
- **Core roles and states** (R-CORE-24, **checked** in `roadmap.md`): the roles the menu and list box need exist; the tree, table, tooltip, splitter and toolbar roles and the `expanded` state do not.
- **The desktop hosts** ([`plans/2026-12-11-windows-linux-hosts.md`](../plans/2026-12-11-windows-linux-hosts.md)): the clipboard on Linux (L4b) and Windows (W4b), text input and secure entry (L4a, W4a), accessibility (L6, W6), the window bar (L3c), file dialogs (D1). Windows opens no window until W1a and W1b's second part.
- **Lists** (essentials lane E4, [`plans/2026-12-11-essentials-lists.md`](../plans/2026-12-11-essentials-lists.md)): measured rows (E4-5) and the lazy grid (E4-9). Which E4 tasks are built is **not checked**; the hosts plan's note says E4-1, E4-1b and E4-4 are committed (**checked** there).
- **Native twins for rule 17** (`AGENTS.md` rule 17): the SwiftUI twin builds as a Mac app (`scripts/build-apple.sh twin-mac`, **checked** in `AGENTS.md`); the GTK twin (task T1) and the WinUI twin (task T2) are not built.

### 4.2 What the desktop asks of the overlay layer's design

For lane E2's spec, so that the menus, tooltips and popovers below need no second layer:

1. **Anchors**: an entry placed at a point (a right click's release point, in the target's local dp) or against an element's edge (below a button, beside a submenu row), and moved to stay inside the window: flipped to the other side when it does not fit, then clamped.
2. **Kinds**: modal (a dialog), focus-taking but not modal (a menu, a select's list: the keyboard goes to it, a click outside closes it and is not passed on), non-focus (a tooltip: never takes the focus, never hit, and a press anywhere closes it).
3. **Light dismiss**: a press outside, Escape, the window losing activation and the anchor going away each close an entry; the focus goes back to the element that opened it.
4. **Stacking**: a submenu above its menu; one tooltip at a time; a tooltip closes when a menu opens.
5. **Building**: an entry's content is built when it opens and its scope is disposed when it closes (rule 33: through `bind_children`), so a closed menu holds no elements.
6. **Hover across entries**: the pointer moving from a menu row into its submenu does not close the submenu (a short grace path, as menus on each platform have; the exact rule is **not checked** per platform).

### 4.3 Tasks

Sizes, as the hosts plan defines them (line 85): S is a day or less of agent work, M a task with tests and docs, L several files across crates. "Mac" means the native Mac host, which has pointer, wheel, text input, accessibility and plain copies today, and lacks app shortcuts (AK1) and sensitive copies (D-SEC-21) (section 1.2).

| Task | What | Size | Tier | Depends on | Hosts needed |
| --- | --- | --- | --- | --- | --- |
| **DW1** | Pointer pass on the existing widgets: `context_menu`-ready right-click hooks on `list_row`, sidebar rows and `chip` (the hook only; the menu is DW11), the swipe row's action sheet on a right click, hover where a tappable widget lacks it, the wheel on a focused slider if the platforms do it, Escape closing a dialog on Linux (**not checked** today) | M | 1a | none | Mac; Linux (L2, built) |
| **DW2** | The mouse drag, and field mouse selection. First, run what a primary mouse drag does today in a scroll view, a swipe row, a navigator's back swipe and a field (section 1.2: it takes a finger's path), and record it. Then the rules desktop apps follow (each platform's **not checked**): a mouse drag does not drag-scroll a scroll view (the wheel, the trackpad and the scroll bar do), does not swipe a row, and in a field selects text: press and drag, double click a word, triple click a line, Shift+click, a drag past the edge scrolls the field. Core: a pan that knows a mouse from a finger (a pointer kind on `PanEvent`, or a press-and-drag handler for the mouse) | L | 1a | core change | Mac; Linux |
| **DW3** | Scroll bar on `scroll_view` and `virtual_list`: a thumb to drag, a click on the track pages, shown by the look and density (overlay bars that fade on the Mac, lasting bars on Windows and Linux by default), the Mac's "show scroll bars" setting from the host | M | 1a | a new value from host to core (an `Env` value, set by the Mac host from the system's "show scroll bars" setting; other hosts leave the look's default) | Mac (the setting); Linux |
| **DW4** | `Shortcut` (a key and modifiers, with a "primary" form) and `shortcut_label`; the platform's primary modifier (Command on the Mac, Control on Windows and Linux), by the form question 3 settles | S | 1a | question 3; AK1 on the Mac; one line in each host if an `Env` value | Mac; Linux |
| **DW5** | `copy_button` (its sources and the one-secret rule: section 5.2 and question 12), and the secret value view: `secret_field` read-only with re-mask after a time (part of R-CORE-8) | M | 1a | the clear-now (4.1); question 12; on the Mac question 16 | Mac (plain copies only today); Linux needs L4b, Windows W4b |
| **DW6** | `tag_field`: typed text into chips; Enter and comma add, Backspace removes the last; each chip removable; `MAX_TAGS` | M | 1a | none | Mac; Linux needs L4a for input methods |
| **DW7** | `badge`: a count or a short status; on `list_row` and sidebar rows | S | 1a | none | any |
| **DW8** | `expander` and `Semantics::expanded` | M | 1a | core: the expanded state (R-CORE-24) | any |
| **DW9a** | Sidebar, desktop form part 1: section headings, counts (DW7), the rail form (icons only) | M | 1a | DW7 | any |
| **DW10** | Multi-selection for lists: Ctrl or Command+click, Shift+click, Ctrl or Command+A, Shift+arrows, the selected state on rows, a selection signal the app owns | L | 1a | core: modifiers at a tap; DW4's primary modifier; AK1 on the Mac (Command+click) | Mac; Linux |
| **E2** | The overlay layer and the phone menu, dropdown, sheet and pickers (lane E2, not this spec's task) | L | (0.1.0) | E1's roles (built) | none (core) |
| **DW11** | `menu`: context menu (`context_menu` option, opened by right click, the context-menu key and an accessibility action) and dropdown menu (`menu` option on `button` and `icon_button`, and a dropdown button form): rows with icon, shortcut label (DW4), checked state, enabled, danger; separators, headings, submenus; arrows, Home, End, Enter, Space, Escape, type-ahead | L | 1a | E2, DW4, DW1; AK1 on the Mac | Mac; Linux |
| **DW12** | `tooltip`: 500 ms rest before showing, a grace of 300 ms to the next trigger (gpui-kit's numbers, page read; the platforms' numbers **not checked**), shown on keyboard focus too, never on touch, Escape hides it; the description in the accessibility tree. Core: a description field in `Semantics` | M | 1a | E2 (non-focus entries), core description | Mac; Linux; accessibility needs L6, W6 |
| **DW13** | `popover`: an anchored, light-dismissed panel with any content (notification centre, filters) | M | 1a | E2 | Mac; Linux |
| **DW14** | `select`, desktop form: E2's select (row F8) with the list opening over the selected option, type-ahead, Compact sizes | M | 1a | E2 (F8) | Mac; Linux |
| **DW15** | Suggestion list tied to a field (the combo box pattern) and the command palette built from it: the field keeps the focus, `on_menu_key` moves the highlight, Enter picks, Escape clears then closes; key hints in its footer (DW4) | M | 1a | E2, DW4; AK1 on the Mac (Command+K) | Mac; Linux needs L4a |
| **DW16** | Dialog, desktop pass: a default button Enter reaches from anywhere in the dialog, Ctrl or Command+Enter, the window-wide scrim from E2 | S | 1a | E2, DW4; AK1 on the Mac (Command+Enter) | any |
| **DW17** | Toasts, desktop placement: the bottom trailing corner, a stack of up to a named number, an alert kind and a status kind with their times | S | 1a | E2 (the snackbar moves onto the layer) | any |
| **DW9b** | Sidebar part 2: tooltips in the rail (DW12), a menu per row (DW11) | S | 1a | DW9a, DW11, DW12 | Mac; Linux |
| **DW18** | `tree`: rows with depth, expand and collapse (Right, Left, Enter), the tree roles and the expanded state, a context menu per row, virtualised through measured rows | L | 1a | core roles; DW8; DW11; E4-5 | Mac; Linux; accessibility L6, W6 |
| **RT** | The rich text editor: its own spec, shared with the phones (R-CORE-16 and more) | very large | 1b | its spec | all |
| **DW19** | Date and time fields: typed fields with a calendar dropdown, from E2's pickers (row F10) | M | 1b | E2 (F10), DW13 | Mac; Linux |
| **DW20** | `skeleton` (static), the card and avatar grid on E4-9, `color_picker` | M | 1b | E4-9 for the grid | any |
| **DW21** | `split_view` (splitter): drag, double click resets, arrows move it, Home and End; the splitter role | M | 2 | core role | Mac; Linux |
| **DW22** | Drag and drop inside the app: drag sources, drop targets, edge scrolling, a keyboard path ("Move to" through DW11) | L | 2 | core gesture work; DW18 for folder targets | Mac; Linux |
| **DW23** | File drop from the system: each host's drag and drop for files, then a `drop_zone` widget | L | 2 | new host work on all three (a non-goal of the hosts spec today) | all three |
| **DW24** | `table`: columns with widths, sorting, resizing; row selection (DW10); virtual rows; the table roles | L | 2 | core roles; DW10; DW11 | Mac; Linux |
| **DW25** | Top tab strip, toolbar with overflow (DW11), status bar, number field | M | 2 | DW11 | any |
| **DW26** | App items in the Mac's menu bar from Rust, and a menu bar inside the window on Windows and Linux | L | 2 | DW11, DW4; the Mac host's menu code | Mac; Linux; Windows |

**Tier 1a, in order** (the first list): DW1, DW4, DW2, DW3, the clear-now (4.1), DW5, DW6, DW7, DW8, DW9a, DW10; then, after E2: DW11, DW12, DW16, DW17, DW13, DW14, DW15, DW9b, DW18. Tasks before E2 can run beside each other where they share no file (DW1 and DW3 both touch the scroll and list files: one after the other).

**What the first-party app's switch also needs that is not a widget**: the Apple key table (AK1) and a decision on sensitive copies on the Mac (question 16), the window bar on Linux (L3c), the clipboard on Linux and Windows (L4b, W4b), text input and secure entry (L4a, W4a), accessibility (L6, W6), file dialogs (D1), a tray menu and close to tray (no plan names them for Framebind; the Tauri app has them), the rich text editor (RT).

### 4.4 Done for each widget

Each task meets [`component-contract.md`](../component-contract.md) (rules 1 to 9, the mouse pointer and scroll-input sections) in both looks and both densities, with a gallery page, tests through `framebind-test` (hover, right click, wheel and keys included), and a native comparison (rule 17). On the desktop the comparison is first against the SwiftUI twin built as a Mac app; the GTK and WinUI comparisons wait for tasks T1 and T2, and a results file records them as not measured until then.

## 5. The API style

### 5.1 How Framebind builds, against `gpui`

Framebind builds an element once and binds its properties to signals: a widget passes closures, each becomes a binding that re-runs only when a signal it read changes, and only `bind_children` and `bind_keyed_children` create elements after the build ([`architecture.md`](../architecture.md) §3 "No rebuild", §4; `AGENTS.md` rule 33; **checked**). `gpui` and gpui-kit re-run a view's render code to describe the frame, and keep state in entities (`SelectState`, `TableState`, `InputState`; page read). So gpui-kit's API shapes are borrowed as names and option sets, and their state objects become signals the app owns, as `dialog(open: Signal<bool>, ..)` and `SidebarPane` already do (`dialog/mod.rs:161`, `sidebar.rs:95`, **checked**).

The rules the signatures below follow (all **checked** in `AGENTS.md`):
- A widget starts from a free snake_case noun function that returns its builder; an option is named for what it sets; the same option has the same name and type on every widget (rule 82).
- Text a user sees takes `impl Into<TextValue>`; a value that follows state takes a closure (rule 82).
- A clickable part inside a widget is `button(label, f)`; a part with settings takes a closure that returns it with its settings, as `Sidebar::row(label, |r| r.icon(..))` does (`sidebar.rs:272`).
- Every cap is a named `MAX_` constant with a row in `architecture.md` §14 (guideline 36, rule 86).
- A new public enum is `#[non_exhaustive]` (guideline 40).
- Secrecy is decided by `InputKind::holds_secret` or `Channel::sensitive`, never by a new flag (guideline 37).

### 5.2 Short signatures (no bodies)

Menus. The menu's content closure runs each time the menu opens, inside the overlay entry's scope, so a closed menu holds nothing (rule 33):

```rust
pub fn menu(content: impl Fn(Menu) -> Menu + 'static) -> MenuContent;

impl Menu {
    pub fn button(self, label: impl Into<TextValue>, f: impl FnMut() + 'static) -> Self;
    pub fn row(self, label: impl Into<TextValue>, row: impl FnOnce(MenuRow) -> MenuRow,
               f: impl FnMut() + 'static) -> Self;
    pub fn separator(self) -> Self;
    pub fn heading(self, label: impl Into<TextValue>) -> Self;
    pub fn submenu(self, label: impl Into<TextValue>, content: impl Fn(Menu) -> Menu + 'static) -> Self;
}

impl MenuRow {
    pub fn icon(self, icon: IconData) -> Self;
    pub fn shortcut(self, shortcut: Shortcut) -> Self;
    pub fn checked(self, f: impl Fn() -> bool + 'static) -> Self;
    pub fn enabled(self, enabled: impl Into<EnabledValue>) -> Self;
    pub fn danger(self) -> Self;
}

// The same two options on every widget that offers them (rule 82):
impl ListRow { pub fn context_menu(self, menu: MenuContent) -> Self; }
impl Button { pub fn menu(self, menu: MenuContent) -> Self; }
impl IconButton { pub fn menu(self, menu: MenuContent) -> Self; }

// For an app's own element: right click, the context-menu key and an accessibility
// action, all three, so no input is left without the menu.
pub fn context_menu(cx: &mut BuildCx, target: ElementId, menu: MenuContent);
```

Shortcuts and their labels:

```rust
pub struct Shortcut { pub key: Key, pub mods: Modifiers, pub primary: bool }
impl Shortcut {
    pub const fn new(key: Key, mods: Modifiers) -> Self;
    /// The key with the platform's primary modifier (Env::primary_modifier).
    pub const fn primary(key: Key) -> Self;
}
pub fn shortcut_label(shortcut: Shortcut) -> ShortcutLabel; // a text widget
```

Tooltip, popover, select:

```rust
impl IconButton { pub fn tooltip(self, text: impl Into<TextValue>) -> Self; }
impl Button { pub fn tooltip(self, text: impl Into<TextValue>) -> Self; }
pub fn tooltip(text: impl Into<TextValue>) -> Tooltip;
impl Tooltip {
    pub fn shortcut(self, shortcut: Shortcut) -> Self;
    pub fn attach(self, cx: &mut BuildCx, target: ElementId);
}

// The body is built each time the popover opens and disposed when it closes (4.2 item 5),
// so it is a closure that builds the view, as `menu`'s content is.
pub fn popover<V: View + 'static>(open: Signal<bool>, anchor: ElementId,
                                  body: impl Fn() -> V + 'static) -> Popover;

// One source of truth: `selected`. The app reads a change by reading the signal (in a
// binding or an effect); the widget has no `on_change`, so a change made by the app and one
// made by the user cannot disagree. The options follow state: `options` is read in a
// binding, so a new list shows with no rebuild; a `selected` index past the new list's end
// reads as no choice.
pub fn select(selected: Signal<Option<usize>>,
              options: impl Fn() -> Rc<[String]> + 'static) -> Select;
impl Select {
    pub fn placeholder(self, text: impl Into<TextValue>) -> Self;
    pub fn label(self, label: impl Into<TextValue>) -> Self;
    pub fn enabled(self, enabled: impl Into<EnabledValue>) -> Self;
}
pub const MAX_SELECT_OPTIONS: usize = /* settled in DW14 */;
```

Copy button and tag field. The copy button reads its text when clicked, not before; what it copies, and whether as sensitive, follows from where the text lives, never from a new flag (guideline 37):

```rust
pub fn copy_button(label: impl Into<TextValue>, source: CopySource) -> CopyButton;
#[non_exhaustive]
pub enum CopySource {
    /// A field's buffer: sensitive when `kind.holds_secret(buffer.is_secret())`.
    /// A masked secret copies only under the exception of question 12.
    Field { buffer: Signal<EditBuffer>, kind: InputKind },
    /// Decrypted content the app shows with `Text::sensitive` (prompt text, a share link
    /// with its key): the same reader the `text(..).sensitive()` element reads, so the
    /// marker that keeps the shown text out of caches also marks the copy sensitive.
    Shown(Rc<dyn Fn() -> String>),
    /// Plain text read at the click (a link's address, an id): never sensitive.
    Plain(Rc<dyn Fn() -> String>),
}

pub fn tag_field(tags: Signal<Vec<String>>, buffer: Signal<EditBuffer>) -> TagField;
pub const MAX_TAGS: usize = /* settled in DW6 */;
```

Tree, table, split view, scroll bar (tier 1a and tier 2; their rows are built through the virtual list's keyed rows):

```rust
pub fn tree<V: View + 'static>(rows: Memo<Rc<[TreeRow]>>, row: impl Fn(TreeRow) -> V + 'static) -> Tree;
pub struct TreeRow { pub key: u64, pub depth: u16, pub has_children: bool, pub expanded: bool }
impl Tree {
    pub fn on_expand(self, f: impl FnMut(u64, bool) + 'static) -> Self;
    pub fn selected(self, f: impl Fn() -> Option<u64> + 'static) -> Self;
}

pub fn split_view(first: impl View + 'static, second: impl View + 'static) -> SplitView;
impl SplitView {
    pub fn vertical(self) -> Self;            // a flag, off by default (rule 82)
    pub fn position(self, dp: Signal<f32>) -> Self;
    pub fn limits(self, min_dp: f32, max_dp: f32) -> Self;
}

impl ScrollView { pub fn scroll_bar(self, bar: ScrollBar) -> Self; }
#[non_exhaustive]
pub enum ScrollBar { Look, Always, Never } // Look: the look and density decide
```

Two names here are choices for the maintainer (section 8): `Menu::button` and `Menu::row` (rule 82's word) against `item` (gpui-kit's and the platforms' word), and the host-set primary modifier.

## 6. Security and efficiency, by the four pillars

The pillars in order: security, efficiency, native feel, developer-friendly (`AGENTS.md`, "What this is"; [D-SCOPE-23](../decisions.md#d-scope-23)).

| Kind | Security | Efficiency | Native feel | Developer-friendly and accessibility |
| --- | --- | --- | --- | --- |
| Menus and the dropdown button | A field's menu offers no Copy while the secret is masked, and a revealed secret copies as sensitive (contract rule 7, `masked_secret_menu_has_no_copy`); an app's menu labels are its own strings, never a field's value. A menu over a secret field never sees its typed characters (`on_menu_key`'s rule) | Built on open, disposed on close; no frame at rest while open; a hover move over rows makes 0 heap operations (contract, "A widget under a mouse pointer") | Compact sizes, submenus, shortcut labels in the platform's form; in-window only (section 8, question 1) | `Role::Menu` and `MenuItem` exist; a menu reachable by right click, the context-menu key and an accessibility action alike |
| Tooltip | Shows only the app's label text; never a field's value; never on a secret field's content | The rest delay is a timer, not frames (whether `after` asks for frames while it waits is **not checked**: DW12 tests it); no element while hidden | 500 ms and 300 ms grace (gpui-kit's numbers; each platform's **not checked**); not on touch | A description in the accessibility tree (core gap); shown on keyboard focus |
| Popover, select, suggestion list, command palette | Options and results are plaintext by design (titles, tags; `CLAUDE.md` §7); results never hold a vault value; the type-ahead buffer is plain and short-lived | Built on open; keyed rows for long lists; `MAX_SELECT_OPTIONS` | Opens over the selected option (Mac) or below (Windows, GTK; **not checked**) | List box roles exist; the field keeps the focus while arrows move the highlight |
| Copy button and secret value view | The one-secret rule decides sensitivity (`CopySource::Field`), and `Text::sensitive`'s marker does for shown content (`CopySource::Shown`); a masked secret copies only under the exception of question 12, which the maintainer decides; no sensitive copy is offered where `Env.secret_copies` is false (the native Mac today, D-SEC-21); a sensitive copy is marked and cleared after `SENSITIVE_CLIP_MS` (60 s, the same as the website's `SECRET_CLIPBOARD_CLEAR_MS`), and at once on lock and sign-out through the clear-now of section 4.1, which core lacks today; the text is read at the click and handed to `clipboard_copy`, whose untaken requests are wiped (`App` wipe, `text_input/mod.rs:977`); re-masking after a time; `Debug` prints lengths only (rule 7) | No heap at rest; the check mark after a copy is one stepped change | The platform's concealed clipboard marker is the host's (H2's clip policy; the markers per OS **not checked** here) | Announces "Copied"; the label says what is copied, never the value |
| Tag field | Tags are plaintext by design (`CLAUDE.md` §7); the typing buffer follows the field's rules; never a secret kind | `MAX_TAGS` and a character limit (the edit filter exists, essentials C6) | Chips in the look's chip tokens; Backspace removes the last | Each chip a button named "Remove tag x"; the field's label names the list |
| Tree, table, multi-selection, lists | Row labels are the app's data; a selection is ids, never content | Virtual rows only; selection in a signal the app owns, updated in place; 0 heap per hover move and per selection step at a steady size | Extended selection keys per platform (Command on the Mac) | Tree and table roles, `expanded`, levels: core gaps (R-CORE-24) |
| Split view, scroll bar | Nothing secret | The drag writes one signal in place; no relayout of the panes' content beyond their size change; the bar's fade is stepped and ends at rest | Resize cursors exist; the Mac's overlay bars follow the system setting | Splitter role (core gap); arrows move the splitter |
| Drag and drop, file drop | An in-app drag carries an app id, never note content or a secret; a file from the system is hostile input: the host checks the path and its kind, nothing opens by itself, and a drop on a secret field is refused | No heap per drag move beyond the hit test's kept lists | Each OS's own drag image and cursor (host work) | A keyboard path for every drag ("Move to" in a menu) |
| Window bar, menu bar | Nothing secret | No frame at rest | Server-side decorations used where offered (L3c); the Mac keeps its own bar | Buttons named and reachable by keys |
| Rich text editor | Note content is user data that the app encrypts; in memory it is plain text while shown; `app!` installs `ZeroOnFree`, which zeroes freed memory (`AGENTS.md`, "Common traps", **checked** there) | Its own spec | Its own spec | Its own spec |

## 7. Proposed changes to other docs

These files hold other sessions' uncommitted edits (`git status` shows `desktop-parity.md`, `flutter-parity.md` and `roadmap.md` modified, **checked**), so this spec changes none of them. Proposed, for the maintainer:

**`desktop-parity.md`**
1. The map as it stands names neither gpui-kit nor D-SCOPE-30 (a search finds "GPUI" only as one of the seven reference frameworks, lines 5 and 541, **checked**), although D-SCOPE-13's status line says the map rates the kit on Framebind's platform. So there is nothing of gpui-kit to remove. Add one sentence to section 1: under D-SCOPE-31 the map rates Framebind's own widgets; gpui-kit is the interim option for a desktop app and is not rated.
2. Correct rows that the code has passed (**checked** in `framebind-widgets/src/lib.rs`): "Check box", "Radio button" and "Slider" are Done (`checkbox`, `radio_group`, `slider`); "Tri-state check box" is Done (`Checkbox::mixed` draws a minus, `checkbox.rs:41`); section 5's gap 2 says hover states and cursors are missing from the built-in widgets, while 14 widget modules import the hover state (`hover.rs`) and the fields set cursors; gap 8 lists check box, radio and slider as missing.
3. Add this spec's task id to the evidence cell of each row it covers (Context menus: DW11; Tooltip: DW12; Popovers and flyouts: DW13; Combo box and Drop-down button: DW14 and DW11; Auto-complete: DW15; Command palette: DW15; Scroll bar: DW3; Tree view: DW18; Table or data grid: DW24; Splitters: DW21; Selection models: DW10; Expander: DW8; Badge: DW7; Navigation sidebar: DW9a and DW9b; Menu bar inside the window: DW26; Drag to reorder and file drop: DW22, DW23), and change "Not planned" to "Planned" on those rows once the maintainer approves this spec.
4. Section 5 ("The largest gaps"): add the overlay layer as the one blocker of menus, tooltips, popovers and select, and add mouse text selection in fields.

**`roadmap.md`**
1. A new item in track G, R-DESK-7 "Framebind's desktop widget set" (this spec), with its tiers, depending on R-CORE-4 (E2), R-CORE-24 and R-DESK-3. The roadmap names neither gpui-kit, D-SCOPE-30 nor D-SCOPE-31 today (a search of the whole file finds "GPUI" only as a reference framework, line 54, and no "D-SCOPE-30" or "D-SCOPE-31"; "R-DESK-7" is free; **checked**): add both decisions to its decision index. Its section 8 question 22 (line 1787: how an app uses ready-made components from other Rust UI kits, [`component-kits.md`](../component-kits.md)) is answered for the desktop by D-SCOPE-30 and D-SCOPE-31: mark it so.
2. R-DESK-1 ("Desktop input"): hover, cursor shapes, the wheel and trackpad, and mouse buttons are built in core and fed by the Mac and Linux hosts (section 1.1 and 1.2): its status reads Partial, with the widget half moved to R-DESK-7.
3. R-OFF-18 (tooltip and table, proposed, tier 3) and R-CORE-31 (long-press context menu, scroll indicator): the desktop forms move to R-DESK-7; their phone forms stay.

**`flutter-parity.md`, the desktop rows** (the rows marked "deferred to the desktop parity map"; their status is kept, the evidence changes):
1. "Mouse hover and cursors": `on_hover_change`, `set_cursor`, `Cursor` exist; fed by the Mac and Linux hosts. The evidence "none" is out of date.
2. "Mouse buttons and right click": `PointerButton` and `on_secondary_click_at` exist (K2). "Clicks act as touches" is out of date.
3. "Scroll wheel and trackpad": `on_scroll_input`, `App::scroll_input` exist.
4. "Density": `Density::Compact` exists, with 24 dp targets; "48 dp targets everywhere" is out of date.
5. "Tooltip", "Popovers and context menus", "DataTable", "Scrollbar", "NavigationRail", "Drag and drop": add the task ids of this spec for the desktop part.

**Also**, beyond the three files above: `decisions.md` D-SCOPE-31's last sentence ("the list and its order are not written yet") can point to this spec once approved; [`component-kits.md`](../component-kits.md) (parked) can note that D-SCOPE-31 makes its option 2 (Framebind's own widgets, gpui-kit as a reference) the main path for the desktop.

## 8. Open questions for the maintainer

Five questions are **needed first**: a task in tier 1a waits on each (questions 3, 6, 7, 12 and 16). The rest **can wait** until the task named in them starts. Each has a recommended answer. The numbers stay as they are, since sections 4 to 7 cite them.

**Needed first**

- **3.** **How does a widget know the platform's primary modifier (Command or Control), and how do Command shortcuts reach the app on the Mac?** The core and widgets may not name a platform (rule 23), and the Mac host passes most Command presses on to the system today (section 1.2). Two options, both through the Apple lane's AK1:
   - (a) **The host maps Command to Control** for every shortcut the app may take, as it already does for Command+A, C, X and V. The app and the widgets write Control everywhere. Cost: a shortcut label still needs a platform value to draw ⌘ on the Mac rather than "Ctrl"; an app cannot tell Command from Control on the Mac (Control+Command+S, the sidebar's key, already needs both), and a Mac shortcut that uses Control and Command together needs a second path.
   - (b) **The host sends `meta` for Command and sets an `Env` value** (`primary_modifier`), and `Shortcut::primary` reads it. Cost: one line in each host and one `Env` value; every shortcut is written with `Shortcut::primary` rather than `ctrl`.

   **Recommended: (b)**, since a label needs the platform's form anyway and the sidebar's key already sends `meta`.

   **Taken as recommended, (b) (2026-12-18), not asked of the maintainer.**
- **6.** **Does lane E2 take the desktop's needs (section 4.2) into its overlay design?** **Recommended: yes**, so the layer is designed once for phones and the desktop.
   **Taken as recommended (2026-12-18), not asked of the maintainer.**
- **7.** **Where are desktop widgets built and checked first?** **Recommended: the native Mac host**, which has the pointer, the wheel, text input, accessibility and plain copies today, once AK1 gives it app shortcuts; the Linux container second; Windows once the PC is there. Whether 0.1.0 ships the Mac host is decided apart ([D-OSS-20](../decisions.md#d-oss-20)).
   **Answered 2026-12-18 (the maintainer): the native Mac host first**, then Linux, then Windows.
- **12.** **May a copy button copy a masked secret?** The component contract (§7, the one-secret rule) says a masked secret never copies, and a field's menu offers no Copy while masked. The first-party app copies masked vault values with a button, without showing them (`copySecret`), and that is its main use on the desktop. Options:
   - (a) **No exception**: the copy button copies a secret only while it is shown (revealed). Cost: the user reveals a password on screen to copy it, which shows it to anyone looking.
   - (b) **A named exception to §7**: a masked secret copies through its own copy button only, on a press the user makes (a pointer press, Enter or Space on the focused button, or an accessibility action), always as sensitive, only where `Env.secret_copies` is true, and with the 60 s clear and the clear-now on lock. The field's menu and Ctrl+C keep the rule as it is. Cost: the contract gains an exception and a test of it (`a_masked_secret_copies_only_by_its_button`).

   **Recommended: (b)**, since it copies without showing the secret, and the copy is a deliberate press. Content that is not a field (prompt text, share links with their key) copies through `CopySource::Shown`, tied to `Text::sensitive`; a secret the app holds outside a field (backup codes, a recovery key, a 2FA setup key) is kept in an `EditBuffer` marked secret, shown in a read-only `secret_field` and copied through `CopySource::Field`. Plain text (`CopySource::Plain`) is never sensitive. No new secrecy flag is added (guideline 37): the copy follows `InputKind::holds_secret` and the existing `TextStyle::sensitive` marker. Whether the maintainer counts `Shown` as a new flag is part of this question.

   **Waits (the maintainer, 2026-12-18):** the first-party desktop app is not built before 0.1.0, so this is decided when that app starts.
- **16.** **Sensitive copies on the native Mac.** [D-SEC-21](../decisions.md#d-sec-21) refuses every sensitive copy on the Mac and in Mac Catalyst, since the Mac's pasteboard can be recorded by clipboard managers and a clipboard history; its rejected option was the concealed and transient markers with `.localOnly` and an expiry, unproven against the history. So on the Mac the first-party app copies no password, prompt or share link. Options: (a) keep the refusal, and the Mac app copies no secret; (b) allow a sensitive copy on the native Mac with the concealed and transient markers and the 60 s clear, after the to-verify of D-SEC-21 (whether this macOS keeps a clipboard history, and whether the markers keep a clip out of it) is run. **Recommended: (b), only once that check passes**; until then (a). This is a security decision for the maintainer, and D-SEC-21 is the record it changes.
   **Answered 2026-12-18 (the maintainer): (b), allow after a check.** Recorded in D-SEC-21.

**Can wait**

- **1.** **Can a menu or popover go past the window's edge?** A native menu can; Framebind draws inside one window, and the hosts have no popup windows (a non-goal of the hosts spec). gpui-kit's popover stays inside the window too (page read). **Recommended: inside the window**, flipped and clamped to fit (section 4.2), while the hosts have no popup windows; a menu that passes the edge needs the multiple-windows work. Cost: in a small window a long menu scrolls instead of overflowing.
- **2.** **Native menus or Framebind's own?** The Mac's `NSMenu`, Windows' `TrackPopupMenu` and GTK's popover menus look exactly native; Framebind's own menus look the same on every platform and reach the same accessibility tree and secret rules. **Recommended: Framebind's own menus everywhere**, and the Mac's menu bar stays native (it exists). Cost: a menu does not match the system's exactly.
- **4.** **Menu rows: confirm rule 82, or allow one more exception?** Rule 82 already decides it: a clickable part inside a widget is `button(label, f)`, and a part with settings takes a closure, as `Sidebar::row` does. gpui-kit and the platforms say "item". **Recommended: confirm rule 82** (`Menu::button(label, f)` and `Menu::row(label, settings, f)`); an `item` name needs a sixth exception, which rule 82's five do not include.
- **5.** **Do shortcut labels in menus register the shortcut too?** Framebind has no action system (desktop map, "Command or action system": Not planned). **Recommended: no.** The app passes one `Shortcut` value to both the menu row (the label) and `on_shortcut` (the key), so the two cannot differ. An action system stays tier 3.
- **8.** **Rule 17 for desktop widgets.** Only the SwiftUI twin builds for the Mac today; the GTK and WinUI twins are tasks T1 and T2. **Recommended: compare on the Mac first, and record Windows and Linux as "not measured" until T1 and T2**, rather than hold each widget back.
- **9.** **Moving notes between folders: drag first, or a "Move to" menu first?** **Recommended: the menu first** (tier 1a, through DW11), drag and drop in tier 2 (DW22). The website has both.
- **10.** **Dropping files from the system.** The hosts spec leaves it out. **Recommended: file dialogs (task D1) for tier 1a**; file drop in tier 2 (DW23), which adds host work on all three systems.
- **11.** **The rich text editor.** The note editor is the longest piece of the first-party app's switch, and the phones need it too. **Recommended: its own spec now, in parallel**, shared by phones and desktop; the first-party desktop app moves off Tauri only once the editor covers the note screens.
- **13.** **The tray menu and close to tray.** The Tauri app has them (`desktop/src-tauri/src/tray.rs`); no Framebind plan names them. **Recommended: a host and plugin item in the hosts' plans**, outside this widget spec, needed before the first-party app switches.
- **14.** **Settings in its own window (the Mac's way) or in the main window?** **Recommended: in the main window** until multiple windows exist.
- **15.** **Tier 1a order.** Section 4.3 puts the work that needs no overlay first, so it runs while E2 is designed. **Recommended: keep that order**, unless the maintainer wants menus first, which then waits for E2.
