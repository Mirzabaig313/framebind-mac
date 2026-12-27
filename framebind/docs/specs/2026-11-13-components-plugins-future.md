# Components and plugins: future implementation

Date: 2026-11-13. Companion to `2026-11-13-components-plugins-design.md`.

**Since 2026-11-15, [`docs/roadmap.md`](../roadmap.md) is the complete, ordered roadmap.** It places every item below in a track and a phase, gives each a new id (its section 4.5 maps items 1 to 11 to those ids), and adds the package path and the rest of what an app needs. This file keeps the detailed write-ups of its numbered items; where the two differ on order or status, `roadmap.md` is the newer one.

This is the roadmap of what will be built after the first components and plugins work. Each item says what will be built, how it is expected to work, what it needs first, and when. Each gets its own spec and plan when its turn comes.

## Roadmap

| # | To build | When | Depends on |
| --- | --- | --- | --- |
| 1 | Images | Before milestone 3 if Memento's screens need them; otherwise right after Android v1 | Custom drawing and icons (P2) |
| 2 | Slider, date picker, time picker | After milestone 3 | The component contract (P2) |
| 3 | Code generator for plugin interfaces | After Android v1, before the open-source release | The plugin channel (P1) |
| 4 | Embedded native views (WebView, maps, video) | After Android v1 | The plugin channel (P1) |
| 5 | Camera, image picker, permissions, notifications plugins | After Android v1 | Images (1) for camera and picker |
| 6 | The framework's public name and the rename | Done 2026-11-16 (Framebind; [`roadmap.md`](../roadmap.md) R-OSS-1); clearance before the release (R-OSS-10) | — |
| 7 | Package listing for components and plugins | With the open-source release | The rename (6) |
| 8 | Swift / iOS side of plugins | With the iOS host, right after Android v1 (changed 2026-11-15: iOS now comes before desktop) | The iOS spec, `2026-11-15-ios-host-design.md` |
| 9 | Payments and maps plugins | After the open-source release | Embedded native views (4) for maps |
| 10 | Per-plugin executors and a cancel path for background plugins | With milestone 2.5 (its HTTPS transport) | The plugin channel (P1) |
| 11 | A frame-rate hint for the display | Right after P2 is committed, before milestone 2.5 | Stepped animation (`Ticker::sleep`, P2) |
| 12 | A window-level overlay layer (design note, 2026-11-19) | Tier 1 ([`roadmap.md`](../roadmap.md) R-CORE-4), before P3's menus and pickers | The element tree's on-top paint and hit order (P2) |

One thing is not planned: moving the keyboard path onto the plugin channel (see the last section).

## 1. Images

**What will be built:** an `image(...)` widget that shows PNG, JPEG and WebP pictures from the app bundle, a file or the network, with a placeholder while loading and an error state.

**How:**
- A texture primitive in `framebind-render`, behind the `Backend` trait, beside quads, shadows and glyphs.
- Decoding on a worker thread, never on the UI thread, with size limits checked before any pixel is allocated.
- A picture cache with a memory budget and eviction, modelled on the glyph atlas.
- Pictures that may be secret (an attachment in a note) are wiped when evicted or freed, under the same rules as glyph pixels.
- Network images go through a plugin, so the app decides which transport and which hosts are allowed.

**Needs first:** a spec with a threat model. Decoders are new third-party dependencies and a classic source of security bugs, so each one goes through the dependency rules of the root `CLAUDE.md` §5 and `cargo deny`, and gets fuzzed input tests.

## 2. Slider, date picker and time picker

**What will be built:** the three widgets, in `framebind-widgets`, under the component contract: theme roles only, accessibility role and label, keyboard support, 48 dp targets, tests and a gallery page.

**How:** the slider uses the pan gesture and the canvas. The pickers are built from the dialog, the virtual list and the theme; they follow the system locale for week start and 12/24-hour time.

## 3. A code generator for plugin interfaces

**What will be built:** a tool that reads one interface description and writes the Rust wrapper and the Kotlin handler (later Swift), so plugin authors never encode messages by hand. Flutter's Pigeon is the model.

**How:** the generator's output uses the same message codec and must pass the codec's shared test vectors. It sits on top of the plugin channel and changes nothing below it; hand-written plugins keep working.

**Needs first:** enough real plugins (Memento's) to know which interface shapes matter.

## 4. Embedded native views

**What will be built:** a widget that shows an Android view (WebView, a map, a video player) inside the GPU-drawn screen, scrolling and clipping with it. Flutter calls these platform views.

**How:** the spec will choose between placing the native view above or below our surface with a hole cut for it, or rendering it into a texture. Whichever is chosen must handle touch routing, the accessibility tree, and `FLAG_SECURE`.

**Until then:** a plugin can open a full-screen native activity (a browser tab through "open URL") and return.

## 5. More framework plugins

**What will be built:** camera, image picker, a shared permissions plugin, and local notifications, each as one Rust crate plus one Kotlin module under `framebind/plugins/`.

**How:** on the plugin channel from P1. Camera and image picker hand pictures over as files and show them through the image widget (item 1). The permissions plugin gives every other plugin one way to ask for a runtime permission and report the answer.

## 6. The framework's public name and the rename

**What will be done:** choose the name, then rename crates, the Kotlin package of the host module, and the channel-name prefixes in one mechanical change.

**How the current design prepares for it:** no Memento name appears in the generic host's behaviour, and the Memento-only parts live with the Memento app.

**Done on 2026-11-16:** the name is Framebind, and every crate, Kotlin package and channel prefix was renamed in one pass ([`decisions.md`](../decisions.md#d-oss-14) D-OSS-14; [`roadmap.md`](../roadmap.md) R-OSS-1). What remains is in R-OSS-10.

## 7. A package listing

**What will be built:** a place to find components and plugins. First a curated list in the repository's README; later a small website if the ecosystem grows.

**How:** Rust crates are published on crates.io and Android modules on Maven, so the listing only points to them.

## 8. The Swift / iOS side of plugins

**What will be built:** the iOS bridge for the plugin channel and the Swift half of each framework plugin.

**How the current design prepares for it:** `framebind_core::plugin` has no JNI and no Android types, the message codec is platform-neutral with shared test vectors, and the native end of a channel is a Rust trait any host can implement.

**When:** with the iOS host, which comes right after Android v1 and before desktop (maintainer, 2026-11-15). Its design is in `2026-11-15-ios-host-design.md`.

## 9. Payments and maps plugins

**What will be built:** in-app purchases and a map view.

**How:** both wrap vendor SDKs with their own store rules. Maps needs embedded native views (item 4). They are good candidates for community plugins after the release.

## 10. Per-plugin executors and a cancel path for background plugins

**What will be built:** each plugin that runs off the main thread gets an executor of its own, and a cancel (with listen and unlisten) reaches a plugin on a path of its own.

**Why:** P1 runs every plugin with `runsOnMain = false` on the bridge's one background thread, in order. That was accepted for P1 only. The HTTPS transport of milestone 2.5 is a background plugin whose calls take seconds, and on one shared thread each slow request holds back every other background plugin. A per-plugin executor alone is not enough: `onCancel`, `onListen` and `onUnlisten` run on the same thread as `onCall`, so a plugin blocked in `onCall` cannot be cancelled until `onCall` returns.

**How:** the spec will choose the executor per plugin (a single thread each, or a bounded pool for plugins that allow concurrent calls) and deliver cancels off the thread that runs the plugin's calls, with the plugin told that `onCancel` may run while its `onCall` is still running. The bridge's shutdown budget and its gate then cover several executors.

**Needs first:** nothing beyond P1. It must land with the HTTPS transport, in milestone 2.5's plan (also listed in the 2.5 section of the mobile review backlog).

## 11. A frame-rate hint for the display

**What will be built:** the host tells Android how often the app's picture really changes, so a variable-refresh (LTPO) panel can slow down with it. While only a stepped animation moves (a spinner at 8 frames a second, an indeterminate bar at 32, or 16 while the device saves power), the host asks for that rate; the moment a finger touches, a fling starts or any frame-rate animation runs, it asks for the display's full rate again; at rest it asks for nothing.

**Why:** P2 made stepped animations ask for a frame only when their picture changes, which cut the spinner from about 52% of one core to about 7% on the test phone (120 Hz). That saves CPU and GPU work, but the panel may still refresh at 120 Hz: Android only guesses a window's rate from how often it presents, and the guess is not guaranteed. Flagship panels can go down to 10 Hz or lower, and the panel is a large part of the power used while a loading indicator shows.

**How:** `framebind-core` already knows what is driving frames (a sleeping ticker's wake time against a ticker that wants every frame, a touch, a fling). It reports a wanted content rate to the host beside `wants_next` and the deadline; the Android host passes it on with the platform's frame-rate call for the surface (Android 11 and later; older versions do nothing), only when the rate changes. The spec will settle the hysteresis (no mode switch for a one-second animation), what several animations at different rates ask for, and how the rate is measured on a device (the display's active mode while the spinner shows).

**Needs first:** P2. To do before the spec: on the test phone, read the panel's real refresh rate while the spinner and the bar show, to see how much Android already lowers it without a hint. Done on 2026-11-15 (Xiaomi 2511FPC34I): the panel has four fixed modes (30, 60, 90 and 120 Hz) and no variable refresh; it stayed in the 120 Hz mode with only the bar moving and at rest, so Android lowered nothing by itself. Corrected 2026-11-16 (measured with the compositor's records): without a hint the panel is at 60 Hz at rest, dropping about a second after the last frame, and at 120 Hz during a fling and while the spinner or the bar shows. The 2026-11-15 reading "120 Hz at rest" was wrong. The design is in [`2026-11-16-frame-rate-hint.md`](2026-11-16-frame-rate-hint.md).

## 12. A window-level overlay layer

Design note, 2026-11-19 (open item O-62). The work is [`roadmap.md`](../roadmap.md) R-CORE-4; this note is what that entry builds.

**What it is.** One layer at the root of the window, above every screen, that the app's dialogs, snackbars and (later) menus, sheets and pickers are placed in, whatever element built them. Each entry has a kind (modal or not), an order among the entries, a box against the window (not against the box of the element that built it), and the element the focus returns to when it goes. The layer, not each widget, decides what is on top, what takes input, what accessibility services see, and where the focus goes.

**The three defects it removes** (the three `AGENTS.md` traps about dialogs and snackbars):
1. A dialog is placed in the box of the element that built it, and its scrim covers only that box. Inside a scroll view the scrim covers only the dialog's own box, while the rest of the screen is still hidden from accessibility services. In the layer, a scrim covers the window, whatever built the dialog.
2. A snackbar shown during a dialog paints above the scrim but cannot be reached by the keyboard or accessibility services, and `show_snackbar` goes to the last live snackbar host even when a dialog covers it. In the layer, the order of the two is defined (the snackbar shows above the modal entry and is reachable, or waits until it closes; the spec chooses), and `show_snackbar` reaches the layer, not the last host.
3. Chained dialogs give the focus back by build order: a dialog built before its opener's dialog leaves the focus on nothing when it closes. In the layer, each entry records the element to return to when it opens, and the layer gives the focus back in the order the entries close.

**The core API it needs** (all in `framebind-core`, since widgets build on it and it decides paint, hit and focus order):
- an overlay root: an element the `App` keeps above its root, laid out at the window's size, with its children in the paint, hit-test and accessibility order of their entries;
- `BuildCx::overlay_entry(kind, build) -> OverlayEntry`: a handle that inserts and removes one entry (its element tree built in the scope of the element that asked, so it goes when that element goes);
- modal entries: everything below them hidden from accessibility services and refused input (today's `Semantics::modal` and the scrim, moved to the layer);
- focus return kept by the layer per entry, and Back delivered to the top entry first.

**Its size:** medium. The core part is the overlay root, the entry handle, and the paint, hit, focus and accessibility order (about 400 to 600 lines with tests). Then `dialog` and `snackbar_host` move onto it, and the tests that pin today's behaviour (`a_snackbar_shown_during_a_dialog_paints_above_it_but_is_out_of_reach`, the chained-dialog tests) become tests of the defined order. Until it is built, the widgets raise a warning for the host's log when one of the three happens (`DialogInScrollView`, `SnackbarUnderDialog`, `DialogOverDialog`; `docs/reference/framebind-widgets.md`, "Warnings the widgets raise").

## Not planned: the keyboard path on the plugin channel

The keyboard (IME) and clipboard requests stay a built-in contract between the host and `framebind-core`. The path is synchronous in places, runs on every keystroke, and was the hardest part of milestone 2 to get right. Moving it would risk regressions for no visible gain. It is revisited only if a second host (desktop or iOS) shows the built-in contract doesn't fit.
