# A per-app context in core (design)

**Date:** 2026-11-22 (written 2026-11-22 and 2026-11-23)
**Status:** approved by the maintainer on 2026-11-23 with every recommendation of §15; built on 2026-11-23 (tasks A3a, A4a, A4b, A3b, A3c; the decision is [D-VIEW-11](../decisions.md#d-view-11), and the departures are in the plan's "Execution notes"). The rest of this line is the design's status as written. Task A1 of [`../plans/2026-11-22-code-quality-to-grade-a.md`](../plans/2026-11-22-code-quality-to-grade-a.md). The maintainer approves it before task A3 starts. Its reason under the plan's scope rule (Global Constraints, 2026-11-23): a bug (the snackbar panic, audit finding I-2) and a rule that guards users of the framework (`AGENTS.md` rule 92).
**Surfaces:** `framebind-core` (one public function), `framebind-widgets` (`snackbar.rs`, `overlay_warnings.rs`), `examples/widget-pack` (one use), docs. No host, no Kotlin, no new dependency.
**Read first:** [`../../AGENTS.md`](../../AGENTS.md) rules 9, 11, 12, 92, guidelines 25, 26, 31, 33, 34, 36, 39, 40, 44, 65; [`../architecture.md`](../architecture.md) §2, §3; [`../component-contract.md`](../component-contract.md); the audit `../../../.superpowers/sdd/2026-11-22-code-quality-audit.md` (I-2, I-3); [D-SEC-09](../decisions.md#d-sec-09).

Paths are relative to `framebind/`. **(proposed)** marks a name or behaviour that does not exist. Every other code name was read in the file named beside it on 2026-11-22 or 2026-11-23. Nothing here was run: cargo was not run (other agents build in the shared `target/`), and no phone was used.

## Summary

Core keeps per-app services in a typed slot list on the runtime (`RuntimeInner::extensions`, reached with the crate-private `extension::<T>()`, `reactive/runtime.rs:987`). Widgets cannot reach it, so `framebind-widgets` keeps its per-app registries in thread-locals, and with two `App`s on one thread one app's call reaches the other app's state and panics (§1). This spec makes that one existing mechanism public as one function:

```rust
/// (proposed) framebind_core::app_local
pub fn app_local<T: Default + 'static>() -> Rc<T>
```

It returns the current app's value of type `T`, made with `T::default()` on first use. The current app is the runtime entered on this thread; outside `Runtime::enter` it panics with the existing named message. The value drops with its app's runtime, after the graph, while that runtime is current. It is `!Send` (an `Rc`). A read after the first allocates nothing. The snackbar's `HOSTS` and the overlay checks' `DIALOGS` and `SCROLL_BUILDS` move onto it, which ends the panic and leaves `framebind-widgets` with no production thread-local. `Signal::is_alive_here` (task A2's proposal) is not needed and is not added. Task A2 is skipped; its failing test is written first in the build (§10, §13).

## 1. The problem, traced

### 1.1 The panic path

Two `App`s, A (older) and B (newer), on one thread; each shows a screen inside a `snackbar_host`. A handler of A calls `show_snackbar`.

1. `show_snackbar` (`framebind-widgets/src/snackbar.rs:200`) calls `Snackbar::show` (`:190`). It first calls `overlay_warnings::note_snackbar_shown()` (an `after(0.0, ..)` timer in A's runtime), then `host()` (`:141`).
2. `host()` borrows the thread-local `HOSTS` (`:29-32`, a `Vec<Weak<Host>>` of every host built on this thread, oldest first), drops dead `Weak`s, and walks the list newest first (`.rev()`). B's host comes first. `Weak::upgrade` succeeds while B's `App` lives.
3. It calls `h.current.is_alive()` (`:146`) on B's `Signal`. `Signal::is_alive` (`framebind-core/src/reactive/signal.rs:197`) calls `with_runtime_of` (`reactive/runtime.rs:944`), which finds A's runtime current, sees `id.runtime != rt.id`, and panics with `FOREIGN_HANDLE`: "framebind-core handle used outside the Runtime that made it" (`runtime.rs:40-41`, `:947`).
4. The panic unwinds out of the handler. `App::call_at` (`app.rs:815`) leaves the runtime on unwind (`LeaveGuard`), `App`'s handler call catches it and re-raises it after the second handler (`app.rs:792-800`), and on Android the JNI export's `guarded` (`framebind-android/src/lib.rs:255`) catches it, logs `panic=nativeTouch` (for a tap), and returns its fallback. The app goes on running; the snackbar does not show; the rest of the handler after `show_snackbar` did not run.

The rule in one line: `show_snackbar` panics whenever the newest live host on the thread belongs to another app than the one whose code calls it. So it also panics in the other direction: B with no host of its own calls `show_snackbar` while A has one, and reaches A's host.

### 1.2 Is it reachable in the shipped Android host today

Yes, by reading; not run. Each `HostActivity` calls `nativeCreate` in `onCreate` (`HostActivity.kt:201`), which makes its own `App` and registers it in the per-thread handle table (`handles.rs`, at most `MAX_LIVE_HOSTS` = 8 per thread). All activities of a process run on the one main thread, so two live activities are two `App`s on one thread. The gallery's `MainActivity` is `exported="true"` with the default launch mode (`android/gallery/src/main/AndroidManifest.xml`), so any app on the phone can start a second instance of it in its own task with an explicit intent, while the first instance stays alive and stopped in the gallery's task. The gallery builds its Widgets page inside a `snackbar_host` (`crates/framebind-gallery/src/widgets.rs:27`, built when the page opens). Steps: open the Widgets page in instance A; start instance B from another app and open its Widgets page; go back to A through Recents; tap "Saved" (`widgets.rs:154`): the panic of §1.1, logged as `panic=nativeTouch`, no snackbar. A tap from the launcher alone does not make the second instance (it brings the task forward), and a configuration change that recreates the activity destroys the old `App` before the new one is made, so the common paths do not reach it. The first-party app's shell in `../mobile/` builds no snackbar host today.

### 1.3 Every `thread_local!`, with its verdict

From `command grep -rln 'thread_local!' crates examples plugins` on 2026-11-23 (the hits in each crate's `lib.rs` are the comment above the Android lint gate, not thread-locals). "Per thread" means the value is about the thread or the current call stack, not about one app.

| Key | File | Built in | Holds | Kind | Verdict |
| --- | --- | --- | --- | --- | --- |
| `HOSTS` | `framebind-widgets/src/snackbar.rs:31` | all builds | `Weak<Host>` per snackbar host; a `Host` holds the shown message and action label (in its signal, in the app's arena) | per app | **Moves** (§8) |
| `DIALOGS` | `framebind-widgets/src/overlay_warnings.rs:24` | all builds | `Weak<DialogState>` per dialog; a `DialogState` holds one `Cell<bool>` | per app | **Moves** (§8) |
| `SCROLL_BUILDS` | `overlay_warnings.rs:20` | all builds | a count of scroll views building their content now | per app (one app's build); seen by another app only when that app is built inside the first app's scroll content | **Moves** (§8) |
| `DEAD_HOSTS_SKIPPED` | `snackbar.rs:127` | `cfg(test)` | a counter | test only | Stays (open question 3) |
| `CURRENT` | `framebind-core/src/reactive/runtime.rs:61` | all builds | the stack of entered runtimes (`Rc` pointers) | per thread by nature: it is what defines "the current app" | Stays |
| `READ_ONLY` | `runtime.rs:68` | debug builds | the kind of paint callback running now (`&'static str`) | per call stack | Stays |
| `SENDING_WITH` | `framebind-core/src/plugin/blocking.rs:144` | debug builds | the number of the token whose lock this thread holds | per thread (any thread, not only the UI thread) | Stays |
| `NODE_COMPARES` | `runtime.rs:137` | `cfg(test)` | a counter | test only | Stays |
| `PLACEMENT_SCANS` | `framebind-core/src/app/hit_path.rs:54` | `cfg(test)` | a counter | test only | Stays |
| `WIPED` | `framebind-core/src/plugin/bridge.rs:820`, `plugin/codec.rs:354` | `cfg(test)` | byte counters | test only | Stay |
| `WIPES` | `framebind-core/src/element/text_content.rs:100` | `cfg(test)` | a counter | test only | Stays |
| `SELECTION_RECTS`, `RUNS_CUT` | `framebind-core/src/editable.rs:761`, `:992` | `cfg(test)` | counters | test only | Stay |
| `STATS` | `framebind-core/src/canvas.rs:642` | `cfg(test)` | counters | test only | Stays |
| `LIVE`, `NEXT` | `framebind-android/src/handles.rs:36`, `:38` | all builds | each live host's handle and address; the next handle | per thread on purpose: a handle passed on another thread finds nothing (O-I7) | Stay |
| `ROLE`, `HERE` | `framebind-android/src/test_support.rs:370`, `:372` | `cfg(test)` | the counting allocator's marks | test only | Stay |
| `COUNT` | `framebind-render/src/alloc_count.rs:17` | `cfg(test)` | a heap counter | test only | Stays |
| `SCENE_WIPES`, `WIPED` | `framebind-render/src/scene.rs:787`, `backend.rs:173` | `cfg(test)` | counters | test only | Stay |
| `WALKED`, `INDEX_READS`, `CMAP_WORK`, `WIPED`, `WORK`, `WIPES` | `framebind-text/src/edit.rs:802`, `font.rs:404`, `fallback.rs:299`, `atlas.rs:679`, `wrap.rs:1434`, `:1437` | `cfg(test)` | counters | test only | Stay |
| `PROBE` (three) | `framebind-gallery/src/lib.rs:116`, `list.rs:41`, `fields.rs:73` | `cfg(test)` | the gallery's state handles for tests | test only | Stay |

No production thread-local of `framebind-core` holds per-app state: `CURRENT` is the root the context hangs from (§3). After the move, the production thread-locals of the framework are `CURRENT`, `LIVE` and `NEXT`, plus the debug-only `READ_ONLY` and `SENDING_WITH`. None of them holds user content: `CURRENT`'s inline bytes are a `Vec` header whose buffer and the runtimes it points to are heap memory, which `ZeroOnFree` wipes when freed (D-SEC-09); the others hold numbers, addresses and fixed strings. This list is the table criterion Arch-2 checks (§12).

### 1.4 The privacy side

What a cross-app reach could touch today: through `HOSTS`, another app's `Host`, whose signal holds the snackbar text shown now (app text, which may name user content: "Note 'Bank' deleted") and the action closure. The `is_alive` panic is the only thing between a call from one app and a write of its message into the other app's host; no read of the other app's text happens on any path today. Through `DIALOGS`, whether another app's dialog shows (one bit, which surfaces as a `SnackbarUnderDialog` or `DialogOverDialog` warning kind in the wrong app's log, never text). Through `SCROLL_BUILDS`, a count. The trust boundary is the process: two `App`s on one thread are two windows or activities of one program, and code in one process can read all of its memory, so per-app isolation is a correctness and least-reach property, not a defence against hostile code in the same process. No other Android app's process reaches any of it.

## 2. Goals and non-goals

Goals: state that lives exactly as long as one `App`'s runtime, reachable by widget code in a build, a handler, an effect, a timer, a plugin reply and a `ui_channel` delivery, with no handle passed in; usable by an outside crate (guideline 25, shown by `examples/widget-pack`); no allocation on a read after the first (rule 11); `!Send` (guideline 26); additive public API (guideline 40); nothing new for any host.

Non-goals: a context scoped to a subtree (a value provided by an ancestor and read by its descendants, as `provide_context` in other reactive libraries; §9.4); cross-app shared state (an app passes an `Rc` to both roots itself); a wipe hook for app-local values (§10); changes to how `Signal` treats a foreign handle (§7).

## 3. The design

### 3.1 What it is

A typed slot map on the runtime, keyed by type: the existing `RuntimeInner::extensions` (`runtime.rs:651`, `RefCell<Vec<Rc<dyn Any>>>`, at most one value per type), reached by a public function:

```rust
/// (proposed) In `framebind-core/src/reactive/runtime.rs`, re-exported at the crate root.
///
/// The current app's value of type `T`, made with `T::default()` on first use and kept until
/// the app's runtime drops. ...
///
/// # Panics
///
/// Outside [`Runtime::enter`].
pub fn app_local<T: Default + 'static>() -> Rc<T> {
    with_runtime(|rt| rt.with_context(None, None, extension::<T>))
}
```

`extension::<T>()` stays `pub(crate)` and is unchanged; core's eleven existing uses keep calling it (the scope rule: no rename campaign). `app_local` is the public door to the same list.

- **The key is the type.** A widget keys its state with a private type (`struct SnackbarHosts(..)`), so no other crate can name it, read it or replace it. Core's own entries (`Clock`, `PluginUi`, `Announcer`, `Warnings`, ...) are private types, so `app_local` cannot reach them. The doc tells authors to key with a private newtype, never with a shared type such as `String` or `Vec<u8>`, which two crates could both pick.
- **`T: Default`.** The value is made on first use, by whoever asks first. A value that needs arguments keeps an `Option` or a `Cell` inside and is filled by its owner.
- **Made with no observer and no owner** (proposed; the `with_context(None, None, ..)` above). `T::default()` runs untracked, so the effect or memo that happens to ask first does not subscribe to what `Default` reads, and a signal or scope it makes is a root node of the runtime, which lives as long as the app instead of dying with the first caller's scope. Core's existing `extension` does not do this; its eleven callers are unchanged.
- **One value per type per app**, so the list is bounded by the number of distinct types in the program, fixed at compile time (guideline 36: no limit constant is needed, and §14 of `architecture.md` gets no row; the spec says so in the D-VIEW entry).

### 3.2 How code reaches it

There is one way: call `app_local::<T>()` from any code that runs inside `Runtime::enter`. Every place widget code runs is inside it: a view's `build` (`App::new` enters for the root build, `app.rs:347`; `bind_children` and `bind_keyed_children` builds run inside effects), handlers (`App::call_at` enters, `app.rs:821`), timers and tickers (`app.rs:1531`, `:1564`), effects and memos (during `Runtime::flush`), plugin replies and `ui_channel` deliveries (`App::deliver_plugin`), and `App::update`. `BuildCx` gets no method of its own: a second path to the same value adds a name and nothing else (guideline 39). A `spawn` job's work closure runs on a pool thread with no runtime: it cannot take the `Rc` there (it is `!Send`), and a call there panics with the named message.

### 3.3 "The current app"

The current app is the innermost runtime entered on this thread (`CURRENT`, the stack `Runtime::enter` pushes). A second app built and driven from inside a handler of the first is current while its `enter` runs; the first is current again after (`Runtime::enter` docs, `runtime.rs:702-708`). So a free function such as `show_snackbar` needs no argument: inside a handler of app A, `app_local` answers A's value. Outside `Runtime::enter` it panics with `OUTSIDE_ENTER` ("framebind-core reactive API used outside Runtime::enter", `runtime.rs:39`), as every reactive call does; `show_snackbar` panics there today too (through `warn`, which reaches `extension::<Warnings>`). No `try_app_local` is added: every caller in this spec runs inside the runtime, and none is `Drop` code (guideline 39; open question 4).

### 3.4 Lifetime and teardown order

The value lives as long as the app's runtime. `Runtime`'s `Drop` (`runtime.rs:848-875`) enters the runtime, drops the graph's contents, then drops the extension list while the runtime is still current and no borrow is held. So:

- An app-local value drops **after** every signal, memo, effect, scope and `on_cleanup` closure of its app, and its `Drop` may call the reactive API: it sees its own runtime, with every handle dead (`try_*` answers `None`).
- In `App`'s drop today, the runtime (`rt` field) drops after the clones kept for that reason (`clock`, `outbox`, `flings`, `plugins`, `ui_inbox`) and before `tree` (`app.rs`, `struct App`). A value whose last `Rc` is the list's drops there. A strong clone kept in a closure stored in the tree (an element handler) keeps the value until the tree drops, when no runtime is current: such a value's `Drop` must not call the reactive API. The doc says: keep a `Weak`, or call `app_local` again, in place of a strong clone in a long-lived closure. The snackbar already keeps `Weak`s (§8.1).
- Task A5's spec (the `App` split) writes the teardown order down and task A12 tests it; this spec adds one line to that order: "app-local values drop with the runtime, after its graph, while it is current".
- A value's `Drop` that calls `app_local` for a type not in the list during that teardown makes a new value in the emptied list, which drops later with the runtime's inner state, when no runtime is current. The doc forbids `app_local` in the `Drop` of an app-local value, and a debug assertion catches it (proposed: `Runtime`'s drop sets a `tearing_down` flag on `RuntimeInner`; `app_local` `debug_assert!`s it is clear, guideline 46).

### 3.5 `!Send` by design

`app_local` returns `Rc<T>`, which is `!Send` and `!Sync` for every `T`, so the value never leaves the UI thread, whatever `T` is. A `compile_fail` doctest pins it, as `Signal`'s does (`signal.rs:20-26`):

```rust
/// ```compile_fail,E0277
/// // app_local_is_not_send
/// fn assert_send<T: Send>(_: T) {}
/// #[derive(Default)] struct S;
/// let rt = framebind_core::Runtime::new();
/// rt.enter(|| assert_send(framebind_core::app_local::<S>()));
/// ```
```

### 3.6 Re-entrancy (guideline 34)

`extension` holds a shared borrow of the list only to search it, and a mutable borrow only to push a value already made; `T::default()` runs with no borrow held (`runtime.rs:989-997`). So a `Default` that calls `app_local` for another type works. A `Default` that asks for its own type recurses without end; the doc says so. The caller gets an `Rc`, not a borrow: a widget that keeps a `RefCell` inside its value borrows it only to read or change the list and never across user code (the snackbar's `host()` already follows this: it returns the `Rc<Host>` after its borrow ends).

## 4. The smallest surface, proved on paper

One public function, `framebind_core::app_local`. No type, no trait, no `BuildCx` method, no new item on `Signal` or `Scope`.

### 4.1 The snackbar

```rust
/// The app's snackbar hosts, oldest first: a snackbar goes to the last live one.
#[derive(Default)]
struct SnackbarHosts(RefCell<Vec<Weak<Host>>>);

fn host() -> Option<Rc<Host>> {
    let hosts = app_local::<SnackbarHosts>();
    let mut hosts = hosts.0.borrow_mut();
    hosts.retain(|h| h.strong_count() > 0);
    hosts.iter().rev().filter_map(Weak::upgrade).find(|h| h.current.is_alive())
}
// In `SnackbarHost::build`, in place of `HOSTS.with(..)`:
let hosts = app_local::<SnackbarHosts>();
let mut hosts = hosts.0.borrow_mut();
hosts.retain(|h| h.strong_count() > 0);
hosts.push(Rc::downgrade(&host));
```

Every host in the list was built while its own app's runtime was current, so every `Host::current` in it belongs to the app that calls `host()`; `is_alive` meets no foreign handle and the panic of §1.1 cannot happen. The `#[cfg(test)]` counter stays as it is. `host_entries()` (test only) reads the list through `app_local` inside the test's `App::update`. Behaviour within one app does not change: "the last live host built", including the covered-host trap in `AGENTS.md` "Common traps", which stays.

### 4.2 The dialog registry

```rust
/// The app's dialogs whose state is still held, and its scroll views building content now.
#[derive(Default)]
struct OverlayChecks {
    scroll_builds: Cell<u32>,
    dialogs: RefCell<Vec<Weak<DialogState>>>,
}
```

`building_scroll_content`, `ScrollBuild`'s `Drop`, `note_dialog_build`, `any_dialog` call `app_local::<OverlayChecks>()` in place of the two `with` calls. `ScrollBuild` keeps the `Rc<OverlayChecks>` it was made with, so its `Drop` (which runs on unwind too) needs no runtime lookup. `note_snackbar_shown`'s `after(0.0, ..)` closure runs in the same app's runtime (a timer fires in its own runtime's `enter`), so it reads the same app's dialogs. The module comment that says "two apps alive on one thread (only in tests) see each other's open dialogs" goes, and `DialogState::shown` can stay a plain `Cell` (its comment's reason, foreign signals, no longer holds; the cell stays because the scope rule gives no reason to change it).

### 4.3 What `examples/widget-pack` does with it (proposed)

The device badge (`examples/widget-pack/src/badge.rs`) calls the demo plugin's `device_info` in every build, so two badges on one screen, or a badge rebuilt by `bind_children`, ask the plugin again for an answer that does not change while the app runs. With `app_local`, the badge keeps the model per app:

```rust
#[derive(Default)]
struct KnownModel(RefCell<Option<String>>);
// In `build`: if `app_local::<KnownModel>()` holds a model, show it and make no call;
// otherwise call as today and store the model when the answer comes.
```

That is an outside crate keeping per-app state with the public API only, with a reason of its own, and the pack's tests show it: a second badge built after the answer makes no plugin call (`TestNative` records one call), and a badge in a second `App` on the same thread makes its own call (the cache does not cross apps). The model is a device name, not user content.

## 5. Rule 11: reads allocate nothing

A read is: `CURRENT.with` and a borrow of the stack, one `Rc::clone` of the current `RuntimeInner` (a count, no heap), `with_context` (two `Cell` writes and a guard), and a linear scan of the extension list, where each probe is `Rc::clone(e).downcast::<T>()` (a count up and down and a `TypeId` comparison, no heap). The list holds about a dozen entries (core's types, plus the three of this spec), so a scan is a dozen comparisons; no hash map is added, which would add a heap operation per insert and gain nothing at this size. Only the first read of a type in an app allocates: one `Rc` for the value and, when the list's room runs out, its growth.

None of the moved state sits on a per-frame path: a snackbar host is found when a snackbar is shown, a dialog is noted when it is built and when its overlay goes in or out, a scroll view's count changes when its content builds. So no existing heap count changes; the build task runs them all and records them unchanged.

The tests (in `crates/framebind-android/src/host/tests/`, where the counting allocator is, as task A3 step 1 says):

- `an_app_local_read_after_the_first_allocates_nothing`: inside `app.update`, read `app_local::<Probe>()` once, then `heap::ops_here(|| { let _ = app_local::<Probe>(); })` equals 0, exactly. Break: make the read clone a `Vec` (or box the found value): the count is above 0.
- `the_first_app_local_read_allocates`: the same count for a type the list does not hold is above 0, so the counter sees this path at all (guideline 65).

## 6. Rejected and kept alternatives

| Alternative | Verdict | Why |
| --- | --- | --- |
| A context passed explicitly (`show_snackbar(cx, ..)`, or a handle taken from `BuildCx` at build) | Rejected | Handlers are `Fn()` closures with no context argument, so every caller would capture a handle by hand; it breaks `show_snackbar` and `Snackbar::show` for every app; and the handle itself needs a per-app place to live. A widget that wants a handle may still capture an `Rc` from `app_local` at build: that pattern works with this design |
| Signals in a root scope | Rejected as the mechanism, kept as a building block | A signal is found only through its handle, and the handle needs a per-app place to live: the problem again. A value in `app_local` may hold signals of a root scope (§3.1 makes `Default` run with no owner), so the two combine |
| An `Env` value (a typed slot map on `Env`) | Rejected | `Env` is the host's state, set only by `App` setters (guideline 25: a host decides nothing an app sees beyond `Env` values); a widget registry is not host state. A type map on `Env` is this design under a misleading name, and `Env` is `Copy`, so it holds handles, not values |
| Make `extension` public under its own name | Rejected for the name, kept for the mechanism | "Extension" says nothing to an outside author, and core's own callers are crate-internal; `app_local` reads beside `thread_local` and says what it is |
| A thread-local map keyed by runtime id, kept in `framebind-widgets` | Rejected | Rule 92 forbids per-app state in a thread-local; its entries need a drop hook from core to go when an app goes; and on Android a thread-local's inline bytes are freed unwiped (D-SEC-09) |
| A context scoped to a subtree (provide and read, by owner chain) | Rejected now, recorded | It would let `show_snackbar` find the nearest host above the caller, which also ends the covered-host trap, but it changes the snackbar's semantics, adds an owner-chain walk to each lookup, and is more than the bug and rule 92 need (scope rule). It can be built later on top of this list (open question 5) |
| `Signal::is_alive_here` (task A2) | Not added | §7 |

## 7. The foreign-handle question

**Do `Signal::try_*`, `Signal::is_alive` and `Scope::is_alive` answer instead of panic for a handle of another runtime?** No, as its own decision. A foreign handle is a caller's programming error (guideline 44 names it), and the panic is what exposes it: I-2 was found because of it. A `None` there would turn this bug into a snackbar that silently shows nowhere. The `try_*` reads answer for a dead handle, which a caller cannot know about in advance; a foreign handle is one the caller holds by mistake.

**`Signal::is_alive_here`.** Task A2 proposes it so that `host()` can skip foreign hosts before the context exists. With the context, `host()` never meets a foreign signal (§4.1), and no other caller in the framework, the gallery, `examples/widget-pack` or `../mobile/` needs it. A public item is kept only when an outside crate needs it (guideline 39), so it is not added. If the maintainer wants A2 anyway (§13), the item has to be public (its caller, the snackbar, is in another crate), and it stays public with no caller once A4 lands; that is the reason to skip A2.

**What stays from A2:** its doc fix. The `# Panics` sections of `Signal::is_alive` (`signal.rs:193-196`), `Scope::is_alive` (`scope.rs:160-163`) and the `try_*` reads name only "outside `Runtime::enter`"; they also panic for another runtime's handle. The build task fixes those docs (§16, task A3a).

## 8. Migration, one by one

- **`HOSTS`** (`snackbar.rs`): moves to `app_local::<SnackbarHosts>()` (§4.1). Reason: the bug, and rule 92.
- **`DIALOGS`** (`overlay_warnings.rs`): moves to `app_local::<OverlayChecks>()` (§4.2). Reason: rule 92; a dialog in one app raises `SnackbarUnderDialog` and `DialogOverDialog` in another.
- **`SCROLL_BUILDS`** (`overlay_warnings.rs`): moves with `DIALOGS`, into the same struct. Reason: rule 92 (it is one app's build state), and a nested app built inside another app's scroll content warns `DialogInScrollView` wrongly. The cost is one lookup per scroll view's content build, which is not a per-frame path. If the maintainer prefers to keep it per thread, rule 92 names it as an exception (open question 2).
- **`DEAD_HOSTS_SKIPPED`** (`snackbar.rs`, `cfg(test)`): stays. It is a test counter, not app state; the plan's task A4 allows it.
- **Core and host thread-locals:** none moves (§1.3).

Nothing else changes: the scope rule keeps the migration to what the bug and rule 92 need.

## 9. Security

- **Per-app state holding user text is wiped by the existing rules.** An app-local value is heap memory reached through an `Rc`; when it drops (with its runtime), its memory is freed through the app's global allocator, which `app!` sets to `ZeroOnFree` by default (D-SEC-09), so it is zeroed. Text that is secret follows rule 8 as anywhere else (`InputKind::holds_secret`; a buffer that holds it wipes itself on drop and replace). The moved registries hold `Weak` pointers, a flag and a count, never text: the snackbar's message stays in its host's signal in the app's arena, which `Runtime`'s drop frees first. The doc of `app_local` says to keep text in signals, not in an app-local value, and that an app-local value is not reached by `App::wipe_sensitive`.
- **Not inline in a thread-local.** On Android, std frees a thread-local's inline bytes unwiped (D-SEC-09). The context is not a thread-local: the only thread-local on its path is `CURRENT`, whose inline bytes are a `Vec` header; the stack's buffer and the runtimes are heap memory.
- **No cross-app reach.** `app_local` answers only the current runtime's list; there is no public way to name another runtime's list, and a key is a type the owning crate keeps private. After the move, no state of one `App` is reachable from another `App`'s code through the widgets.
- **What it does not protect:** two `App`s in one process share memory; per-app isolation is not a boundary against code in the same process (§1.4).

## 10. Tests

Written first, each seen failing for the stated reason, and each broken once after the fix to see it fail again (guideline 65; the break is recorded in the task's report).

Core (`crates/framebind-core/src/reactive/tests.rs` or a new `tests/app_local.rs` beside it, by its size):

1. `two_apps_on_one_thread_each_see_their_own_value`: two runtimes; each sets a `Cell` in its `app_local::<Probe>()`; each reads back its own. Fails to compile today (no `app_local`).
2. `app_local_makes_the_value_once`: `Default` counts its calls; two reads give `Rc::ptr_eq` values and one call.
3. `an_app_local_value_drops_with_its_runtime_while_it_is_current`: the value's `Drop` reads a signal of its runtime with `try_get` and records `None` without a panic (it was current, the graph was gone). Break: drop the list before entering in `Runtime::drop`: the read panics with `OUTSIDE_ENTER`.
4. `app_local_outside_runtime_enter_panics_with_the_named_message` (negative, guideline 69): `#[should_panic(expected = "used outside Runtime::enter")]`.
5. `a_nested_app_sees_its_own_value_and_the_outer_app_its_own_after`: `app_local` inside a nested `enter` answers the inner runtime, and the outer one after it returns.
6. `a_signal_made_by_an_app_local_default_lives_as_long_as_the_app`: the first `app_local` call comes from inside a scope that is then disposed; the signal its `Default` made is still alive. Break: drop the `with_context(None, None, ..)`: the signal dies with the scope.
7. `app_local_is_not_send`: the `compile_fail` doctest (§3.5).

Host (`crates/framebind-android/src/host/tests/`): the two heap tests of §5.

Widgets (`crates/framebind-widgets/src/tests/builtins/overlay_traps.rs`, or a new `tests/two_apps.rs`), two `App`s on one thread, each built by the tests' usual helper:

8. `show_snackbar_from_an_older_app_reaches_its_own_host` (task A2's test, written first): A and B each with a host; a tap in A runs `show_snackbar("A")`; after A's frame, A's accessibility tree has the label "A" and B's has no snackbar. Today it panics with `FOREIGN_HANDLE`.
9. `a_snackbar_from_an_app_without_a_host_shows_in_no_other_app` (negative): only A has a host; B's handler calls `show_snackbar`; B gets `SnackbarWithoutHost` from `take_warnings`, A shows nothing. Today it panics with `FOREIGN_HANDLE`.
10. `a_dialog_in_one_app_raises_no_warning_in_another` (task A4's): a dialog open in A; B shows a snackbar; B's warnings hold no `SnackbarUnderDialog`. Today they do.
11. `a_dialog_opening_in_one_app_raises_no_dialog_over_dialog_in_another`: a dialog open in A; a dialog opens in B; B's warnings hold no `DialogOverDialog`. Today they do.
12. `a_dialog_of_an_app_built_inside_another_apps_scroll_content_raises_no_warning`: A's scroll view content builds B (whose root holds a dialog) with `App::new`; B's warnings hold no `DialogInScrollView`. Today they do.
13. The existing snackbar and overlay tests pass unchanged, with their heap counts.

Widget pack (`examples/widget-pack/src/tests.rs`): `a_second_badge_after_the_answer_makes_no_plugin_call` and `a_badge_in_another_app_makes_its_own_call`.

## 11. Public API and docs

- **Added, not breaking:** `framebind_core::app_local`. `docs/public-api/framebind-core.txt` regenerated; the path in `crates/framebind-core/tests/public_api.rs` `mod paths`; `CHANGELOG.md` "Added, not breaking"; `docs/reference/framebind-core.md` (the reactive section).
- **Decision:** a `D-VIEW-11` entry (the next free id; D-VIEW-10 is the last used on 2026-11-23). Draft: "Per-app state for widgets: `framebind_core::app_local::<T>()` returns the current app's value of type `T`, made with `T::default()` (untracked, with no owner) on first use and dropped with the app's runtime after its graph, while current. Keyed by a private type. Why: widgets kept per-app registries in thread-locals, which panicked with two apps on one thread (I-2). Rejected: an explicit context argument, signals in a root scope, a slot map on `Env`, a thread-local keyed by runtime, a subtree context (for now), `Signal::is_alive_here`. Cost: one public function. Status: approved on <date>."
- **Doc fixes:** the `# Panics` sections of §7.
- **`docs/architecture.md`:** §3 "Extensions" says the list is public through `app_local` for widget state; a new short table of the framework's production thread-locals (§1.3's five) with one line each on why it is per thread (criterion Arch-2).
- **`docs/component-contract.md`:** "A widget keeps per-app state in `app_local` with a private key type, or in its own signals; never in a thread-local."
- **`docs/guides/extending.md`:** a short section with §4.3's pattern and the two traps (a shared key type; a strong `Rc` in a long-lived closure).
- **`snackbar_host` and `show_snackbar` docs:** "the host built last in this app" in place of "built last" (`snackbar.rs:3`, `:185-188`, `:220-222`).
- **`AGENTS.md` rule 92 (needs the maintainer's word, plan part R):** its "Keep such state in the widget's signals" does not cover a registry that a free function finds with no handle (the snackbar's hosts, the dialog list): a signal can be found only through its handle, and the handle needs a per-app place. Proposed wording: "`framebind-widgets` keeps no per-app state in a thread-local: tests and Android run two `App`s on one thread. Keep such state in the widget's signals, or, when code must find it with no handle, in `app_local` under a private key type." The last sentence of the rule (the two that move with tasks A2 to A4) changes to name tasks A3 and A4 once A2 is skipped. Until the maintainer agrees, the design satisfies the rule's first sentence, which is the one a check enforces.
- **`AGENTS.md` "Common traps":** the snackbar line gains "in this app".

## 12. Criterion Arch-2's check

The plan's check is file-based (`command grep -rlE '^\s*thread_local!' ...` minus test files). After the move, `snackbar.rs` still contains the `#[cfg(test)]` `thread_local!` of `DEAD_HOSTS_SKIPPED`, so a file-based check lists it. Two ways out: move the counter into `SnackbarHosts` as a `#[cfg(test)]` field, or check by key and skip blocks under `#[cfg(test)]`. This spec recommends the second (open question 3): the coordinator's review already lists keys, and keys are what the table in `architecture.md` names.

## 13. Task A2: skip it

Verdict: skip A2. A2 adds a public core item (`Signal::is_alive_here`) whose only caller goes away in A4 of the same plan, and removing it later is a breaking change (cheap before 0.1.0, but churn in the public list, the changelog and a decision). A2 and A3 both wait for the maintainer's word (A2 on the item's name, A3 on this spec), so A2 does not land the fix sooner unless the spec waits much longer than a name. The defect is not urgent: it needs a second activity instance started from outside (§1.2), and the panic is caught at the JNI boundary and logged, not a crash. The smallest fix is this design itself: `app_local` is a one-function wrapper over existing code, and the snackbar's move is about ten lines.

A2's failing test either way: `show_snackbar_from_an_older_app_reaches_its_own_host` (§10, test 8), written first in task A4a below. Two `App`s on one thread, each with a `snackbar_host`; A's handler calls `show_snackbar`; it fails today with the panic message "framebind-core handle used outside the Runtime that made it", and passes once `HOSTS` is per app. Its break: put `HOSTS` back as a thread-local; the test panics again.

If the maintainer wants A2 anyway (the spec's approval is far off): the test as above, and `Signal::is_alive_here` as the plan's step 2 describes, documented as "for code that may meet another runtime's handle"; A4 then removes its call, and the item stays public with no caller.

## 14. iOS and desktop

Nothing new in any host. The context is in core and hangs off the runtime, which every host already makes through `App`. The iOS host (`docs/specs/2026-11-15-ios-host-design.md`) runs one `App` per window scene on the main thread, and iPadOS opens several scenes of one app: several `App`s on one thread, the case this spec fixes. A desktop host with several windows on one thread is the same case (`Runtime`'s docs name it). Each window keeps its own app-local values; an app that wants state shared between windows passes its own `Rc` to both roots. `host-contract.md` gains no line.

## 15. Open questions for the maintainer

1. **The name.** `app_local` (proposed: it reads beside `thread_local` and says the value is per app), or `per_app`, or `app_state`. Recommendation: `app_local`.
2. **`SCROLL_BUILDS` moves too.** Recommendation: yes (§8), so rule 92 has no exception. If not, rule 92 names it.
3. **Arch-2's check by key, not by file**, with `DEAD_HOSTS_SKIPPED` left as a test thread-local. Recommendation: yes (§12). The other way: a `#[cfg(test)]` field on `SnackbarHosts`.
4. **No `try_app_local`.** Recommendation: none until a caller in `Drop` code needs it (guideline 39); `Drop` code of an app-local value must not call `app_local` anyway (§3.4).
5. **A subtree context later** (the nearest snackbar host above the caller, which would end the covered-host trap). Recommendation: record it under the window-level overlay item (O-62) and do not build it in this plan.
6. **`Default` runs untracked and with no owner** (§3.1), unlike core's own `extension`. Recommendation: yes for `app_local`; leave `extension` as it is (no reason under the scope rule to change its callers).
7. **Rule 92's wording** (§11). Recommendation: the proposed wording, through task R2.
8. **Skip task A2** (§13). Recommendation: skip.

## 16. Build tasks this implies

Sizes as the plan's model tiers (S under about 150 changed lines). They replace A2 and fill A3 and A4; A3's "M" holds for A3a, A3b and A3c together; A4 is A4a and A4b (task ids of this spec; the plan's part B ids, B1 to B6, are other tasks).

| Task | What | Files | Size | Tier | Word |
| --- | --- | --- | --- | --- | --- |
| A3a | `app_local`, its `with_context` and the debug teardown check; tests 1 to 7 first; the two heap tests; the `# Panics` doc fixes of §7; public list, `mod paths`, `CHANGELOG.md`, reference, `D-VIEW-11` | `reactive/runtime.rs`, `reactive/mod.rs`, `lib.rs`, `reactive/tests.rs` (or a new test file), `signal.rs`, `scope.rs` (docs), `tests/public_api.rs`, `framebind-android/src/host/tests/` (one test file), docs | S to M | needs design judgment | this spec's approval |
| A4a (A4 step 2) | Tests 8 and 9 first; `HOSTS` onto `app_local`; `host_entries` reads through it; the snackbar docs "in this app"; break and restore | `snackbar.rs`, widgets tests | S | prose or several files | none |
| A4b (A4 step 3) | Tests 10 to 12 first; `DIALOGS` and `SCROLL_BUILDS` into `OverlayChecks`; the module comment | `overlay_warnings.rs`, widgets tests | S | prose or several files | none (question 2 decides `SCROLL_BUILDS`) |
| A3b (A3 step 3) | The badge's per-app model and its two tests | `examples/widget-pack/src/badge.rs`, `tests.rs` | S | prose or several files | none |
| A3c (A3 and A4 docs) | `architecture.md` §3 and the thread-local table; `component-contract.md`; `extending.md`; "Common traps"; rule 92's wording | docs, `AGENTS.md` | S | prose or several files | rule 92: the maintainer's word (task R2) |

Order: A3a, then A4a and A4b (independent of each other, both after A3a), A3b after A3a, A3c last. Each code task ends with the framework checks of the plan's Global Constraints and lists its files.
