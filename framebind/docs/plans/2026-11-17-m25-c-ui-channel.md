# Milestone 2.5 part C: a value from any thread, delivered to the UI thread (implementation plan)

**Status (2026-11-19):** tasks 1a to 6 are built and reviewed, committed in `965552d3`; task 7 (the documentation) is done on 2026-11-19; task 8 (the native comparison) waits for decision 17 and R-DX-7's release baselines, so by AGENTS.md rule 17 part C is built, not done. The decision entry is [D-PLUGIN-13](../decisions.md#d-plugin-13). The plan text below is the version rescanned against `4921af62` before the build; "Execution notes" records where the build departed from it.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Any thread can hand a value to the UI thread through a `UiSender`. The value reaches a callback (or, through it, a signal) on the UI thread, in order and exactly once. The first value sent since the last delivery wakes the host, so an app at rest draws a frame when a value arrives and asks for nothing when none does. `spawn` runs short jobs on a small bounded pool and hands their results back the same way. The guide's polling workaround (extending §8.3) goes. This closes R-CORE-2 and the "designed channel from core threads" point of backlog O-I7.

**Architecture:** A new `framebind-core` module, `ui_channel`, keeps a locked inbox of type-erased values keyed by receiver; senders hold only a `Weak` to it, and `App::deliver_plugin` runs the values after the plugin replies and events. The first value sent since the last delivery calls a host hook, `App::set_wake`, on the sender's thread. The Android host's hook sets a private wake flag in the plugin queue, which the pump's `wait` returns as a one-byte message (kind 4), and Kotlin's pump already posts a delivery after every message it takes, a kind it does not know included. So the wake needs no `JavaVM` attach, no new `unsafe`, no new dependency and no Kotlin code.

**Tech stack:** Rust 1.99.0 (std threads, `Mutex`, `Condvar`, `Weak`; `zeroize`, already a dependency of `framebind-core`), Kotlin (AGP 9.5.1) for one test, JUnit 4.13.2 (already in `:host`). No new dependency.

**Spec:** [`../specs/2026-11-17-milestone-2-5-first-real-slice.md`](../specs/2026-11-17-milestone-2-5-first-real-slice.md), §6 (part C), with §3, §10.1, §11, §12, §15 to §19. Section numbers below are the spec's. This version follows the spec as revised after its reviews, and the pre-flight scan of plans B, C and E (conflicts C-1 to C-5 and X-1 to X-4, 2026-11-17). Where it still departs from the spec, "Decided in this plan" says so and why, and task 7 lists the spec lines to correct.

## Global Constraints

- All paths are relative to `framebind/`.
- **Never commit, stage or stash.** Tasks run with no commits between them, in a tree that holds earlier tasks' changes and other sessions' work. **The controller snapshots the tree before each task, and the review reads the diff between that snapshot and the one after the task.** An implementer lists every file it changed. "The diff" and "the regenerated list's diff" below always mean the diff between those two snapshots.
- **No `adb` in any implementer task.** Task 8 is the controller's and runs only after the maintainer says the phone is free. Every input then follows the focus check (`adb shell dumpsys window | grep mCurrentFocus`).
- **Tests first** (AGENTS.md rule 6). Write the test, run it, and see it fail for the expected reason (a missing item, or a wrong value). Then implement. A test marked **pin** passes before the task's code by design; it pins earlier behaviour against the task's change, and must pass both before and after. Never weaken, ignore or delete a test to make it pass.
- **Tests are deterministic.** Real threads are made deterministic with channels, `Barrier`s and `join`s, never with sleeps. A `recv_timeout(WAIT)` is allowed only as a guard against a hang (`crate::test_support::WAIT` in `framebind-android`; a local constant of the same kind in `framebind-core`), never as the thing a test waits on.
- **No new Rust, Gradle or npm dependency, and no Gradle or build-configuration edit.** Nothing in this plan needs one: the pool of task 4a is `std::thread`, `Mutex` and `Condvar`. If a task finds that it does need one, it stops and reports: that is the maintainer's call (AGENTS.md rules 3 and 4).
- **No logging** on either side of JNI. `Debug` of every new type shows ids and counts, never a value.
- **`#![forbid(unsafe_code)]` stays on `framebind-core`. No new `unsafe` anywhere.** Part C adds no JNI export and no `unsafe` block in `framebind-android`.
- **Every public item has a doc comment** (`#![warn(missing_docs)]`). A task that changes a public item regenerates the lists with the line in AGENTS.md "Commands"; the review reads the regenerated list's diff and the changed signatures (the lists record names only).
- **Nothing at rest** (AGENTS.md rule 11). There are zero UI-thread heap operations per steady frame, and no frame and no wake are asked for while no value is sent. The existing allocation and idle tests keep passing unedited, and part C adds its own (tasks 1a, 3 and 5b).
- **File and function limits** (rules 18 and 19). A source file holds at most 500 lines and a test file at most 1,000. A function holds at most 60 lines. A file listed in `scripts/size-baseline.txt` may shrink, never grow. When a task must add to a listed file, its first step moves a named, cohesive piece out as a pure move (no line changed but `mod` lines, `use` lines and the regenerated public-API paths), and every addition part C makes to that file happens in the same task. The task then sets the file's entry by hand to the length it finds. Part C's code goes into new files, with the smallest possible hook in a listed file. **Size and pure moves:** a task's size counts its changed lines without the pure move, which the review reads with `git diff --color-moved=dimmed-zebra` (between the snapshots' files) as moved, not changed.
- **Line numbers and lengths** are read from the tree at `4921af62` (parts B and E committed): `app.rs` 3,002 lines (baseline entry 3,002), `host.rs` 4,093 (entry 4,093), `lib.rs` 1,407 (entry 1,407), `PluginBridge.kt` 543 (entry 543), `bridge.rs` 764 (entry 764; part C does not touch it), `plugin_native.rs` 271 (not listed). Each task finds its piece by name and rechecks the numbers before it moves anything.
- **Parallel work.** Tasks on disjoint files may run side by side ("Order and dependencies" names them); tasks that share a file run one after the other. No task commits: the maintainer makes one combined commit for the body of work.
- **Names** follow AGENTS.md rules 10 and 21. Names the spec marks **(proposed)** are the ones to use. A better name found during the work is fine if this plan and the spec are updated in the same task.
- **Framework checks after every code task**, from `framebind/`. All must pass; report failures exactly as printed:
  ```sh
  df -h /System/Volumes/Data   # stop under 3 GB free; never delete target/ or build outputs
  CARGO_INCREMENTAL=0 cargo fmt --check
  CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings
  CARGO_INCREMENTAL=0 cargo test --workspace
  ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" CARGO_INCREMENTAL=0 \
    cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings
  RUSTDOCFLAGS='-D warnings' CARGO_INCREMENTAL=0 cargo doc --workspace --no-deps
  cargo deny check
  bash -n scripts/*.sh && scripts/measure-test.sh && scripts/check-size.sh
  (cd android && ./gradlew :host:testDebugUnitTest)
  scripts/build-android.sh debug
  ```
  Function length is checked with the clippy line of AGENTS.md rule 19 (`-W clippy::too_many_lines`, threshold 60) on the changed functions. A task that touches only `docs/` may skip the checks and must say so.
- This shell aliases `cat` to `bat`, so `cat > file` writes nothing. Write files with the editor tools or `command cat`. Do not `git stash` to see a test fail on old code; copy the file to a scratch folder.
- Clean up scratch files and anything a test left behind. Other sessions edit the tree: touch nothing outside the task's files, and re-read a file just before editing it.

## Model tiers

Each task names one: **mechanical** (the plan says exactly what to write), **prose or several files** (clear behaviour, spread over files or written from prose), **needs design judgment** (the task decides structure the spec leaves open). Device tasks are the controller's. Sizes, counted without pure moves: small (under about 150 changed lines), medium (150 to 400). No task is planned large.

## Review Focus

1. **Nothing at rest.** With a live channel and no send, there is no frame, no deadline, no wake, no pool thread and no UI-thread heap operation per steady frame. After any delivery, `App::plugin_work_pending` is false again, including when the delivered values belonged to a receiver whose scope had ended. Otherwise `Host::next_deadline_ns` keeps asking for "now" and frames never stop.
2. **Exactly once.** Each value sent is delivered once, or handed back in `Err`, or dropped once on the UI thread, never two of these and never none. That holds when it is sent during a delivery or a frame, before the first frame (while the root view is built), in the background (no surface), and while the `App` is being dropped. The closed check and the push sit under one lock, and the `App`'s drop takes the queue under that same lock.
3. **Wakes are coalesced and safe.** There is at most one wake per delivery cycle, and the wake is never refused for a full plugin queue. The hook is never called while a framework lock is held. A wake after the queue closed is a no-op. The hook is dropped with the `App`, and no reference cycle keeps `AndroidNative` alive.
4. **Lifetimes, secrets and the pool.** A sender outliving its receiver's scope or the `App` is safe and holds only a `Weak`. Undelivered values are dropped on the UI thread, so a value that wipes itself in `Drop` (`Zeroizing`) is wiped there. A value handed back in `Err` belongs to the sender. `Debug` never shows a value. Moving a value out of its box leaves its inline bytes behind (documented, task 7). The `spawn` pool is bounded in threads and queue, starts jobs in push order and promises no order between results, never strands a job when a thread retires, survives a panicking job and re-raises its panic on the UI thread, ends idle threads, and ends with the `App`.
5. **Bounds and the plain-thread use.** `UiSender<T>` is `Send + Sync + Clone` for every `T: Send + 'static`, `T: !Sync` included. It works from a plain worker thread that owns no scope and knows nothing of the UI (part D's and part G's use, review finding I5). Host tests and core tests without a hook (`TestNative`, no Kotlin) still deliver at the next frame or `deliver_plugin`.

---

## Decided in this plan

The spec leaves these open, or the code settles them differently. Each is restated in the task it shapes. Items marked **(departs)** differ from the spec's text; task 7 corrects those spec lines.

1. **The wake is a private flag in `AndroidNative`'s queue**, as spec §6.2 now says, never refused when `MAX_QUEUED` (1,024) messages wait, since it takes no room. The Rust kind constant `KIND_WAKE = 4` is private to `plugin_native`, as the spec proposes.
2. **(departs, §6.2: "returned before the queue is read and the flag cleared then") The wake is returned after the queued messages, and only returning the wake clears it.** `wait` returns queued messages first, oldest first, as it reads the queue today, and the one-byte wake `[4]` when nothing else is queued. Either order delivers the values, since Kotlin posts a delivery after every message it takes. The rule the code does require is that taking another message must not clear the wake: `nativePluginWait`'s retry loop (`lib.rs`) takes a message and calls `wait` again without returning to Kotlin when Java cannot make an array, and a message taken there posts no delivery. The order is kept as the reconcile round of 2026-11-17 confirmed. The out-of-memory case that loses the wake byte itself leaves its values for the next frame or delivery, as a lost listen is today; that is documented, not fixed (`lib.rs` is at its baseline). Spec §6.7's test that the wake comes "even with 1,024 messages waiting" is kept: the wake comes after them.
3. **(departs, §6.6 and §15.1: "`encode` to a submodule") No move out of `plugin_native.rs` in part C.** Part B's task 1b moved `plugin_native.rs`'s tests into `plugin_native/tests.rs` and removed its baseline entry (pre-flight X-1). The file is 271 lines and not on the baseline, so the wake goes into it directly, and moving `encode` would be a move for nothing.
4. **No Kotlin `KIND_WAKE`.** Part B left `PluginBridge.kt` at 543 lines with a baseline entry of 543, so a Kotlin constant or branch would grow the file, and spec §6.2 and §15.1 change no Kotlin code. Read at `4921af62`: `pumpLoop` (line 329) still calls `postDeliver()` in its `finally` (line 341) after every message, and `handle`'s `when (kind)` (line 354) still ends with the line `// A kind this bridge does not know: dropped.` (line 385), so a kind it does not know falls through and still gets one delivery. Kotlin treats kind 4 as a kind it does not know: it drops the message, and the pump's `finally` posts the delivery that runs the values. Task 6 pins that with a test, rewords the one existing comment line in `handle` in place to name kind 4, and documents the kind in `NativeBridge.kt`'s KDoc. The Rust constant stays (decision 1).
5. **(departs, §6.3: "inside the current scope (as a plugin reply's callback does)") `on_value`'s scope.** The receiver belongs to `lasting_owner()`, as `Channel::call` does, and each run of `on_value` gets a fresh call scope below it (`CallScopes`), as `Channel::listen` does. The spec's words fit two code paths (`call` uses `lasting_owner()`, `call_signal` uses `Scope::current()`). A channel made in a tap handler must not be closed by the next tap, and `on_value` is an `FnMut` that runs many times, so what one run makes lives until the next run instead of piling up.
6. **A whole-inbox bound:** `MAX_INBOX_VALUES = 4_096`, crate-private, documented on `UiSendError::Full`. The spec bounds the inbox "per receiver and as a whole" but names no total. 4,096 is sixteen receivers at `UI_CHANNEL_CAPACITY` (256, the spec's placeholder, kept for the spec's reason).
7. **Made in a disposed scope:** `ui_channel` returns a sender that is closed from the start, and `spawn` returns false and runs nothing (its `work` and `done` drop at once on the UI thread). This is the rule `Channel::call` keeps (`never_made`).
8. **Every sender dropped:** nothing happens. The receiver stays registered, costing nothing at rest, until its scope ends. The spec defines no notification.
9. **A send from the UI thread** is allowed (a `UiSender` is a plain value). The value waits for the next delivery and is never delivered inside `send`.
10. **`set_wake` with values already waiting** calls the new hook once at once. A value sent while the root view is built, before `Host::new` can set the hook, would otherwise wait for a frame that a surfaceless app never draws.
11. **`App`'s drop** closes the inbox and the `spawn` pool, takes the queued values, jobs and hook under their locks, and drops them on the UI thread. That releases the hook's `Arc<AndroidNative>`, so nothing keeps the queue alive through the inbox. `Drop` stays in `app.rs` (the spec moves only the three delivery methods) and gains one line, in task 1a.
12. **`spawn`'s pool, as spec §6.3 designs it**, with what the spec leaves open:
    - One pool per `App`, held by the inbox and made at the first job. Threads are named `framebind-spawn` and made on demand: only when a job waits, no pool thread is idle, and fewer than `SPAWN_THREADS` live. An idle thread ends after `SPAWN_KEEP_ALIVE` (30 s, crate-private). `SPAWN_QUEUE_CAPACITY` counts jobs waiting, not running.
    - **Order** (the lesson of part B's task 4a, where a retiring lone worker let a later call overtake a queued one): every job goes into one FIFO queue, and a thread takes from its front under the lock, so **jobs start in the order `spawn` queued them**. A thread ends only under that lock, when no job waits, and it stops counting as live in the same step, so a push either finds it (and its job is taken) or finds it gone (and starts a thread): no job is stranded or overtaken by a retirement. With two threads, two jobs run at once, so **`spawn` promises no order between results or between `done` calls**. The doc comment says so, and sends work whose results must arrive in order to one worker thread with a `ui_channel`, which delivers in order.
    - **A panic in `work`** is caught per job with `catch_unwind`, so the thread lives on for the next job. It is not swallowed: its payload is sent to the UI thread in place of the result, `done` does not run, and the delivery re-raises it after its flush, as it does a panicking `on_value` (the first panic of a delivery wins). Nothing is logged. **An abort** (out of memory, a stack overflow, a panic while panicking, or a build with `panic = "abort"`; the workspace's profiles set none) ends the process as it would on any thread: nothing in the pool can catch or hide it. This is part B's lesson about an executor that stores a failure in a future and so swallows it: the pool keeps no failure and stores no future.
    - `spawn` returns false, and nothing runs, when the queue is full, when the scope was already disposed (decision 7), and when no pool thread lives and the OS refuses to start one. The spec's doc names only the full queue; the plan widens "false" to every case where nothing was queued, instead of panicking or leaving a job no thread will run.
13. **`UiSendError<T>`** gets a manual `Debug` (`Closed(..)`, `Full(..)`, never the value), `Display` (a fixed sentence per variant) and `std::error::Error`, so `expect` and `?` work on it.
14. **The delivery keeps a spare queue.** The UI side swaps the shared queue with an empty one it keeps, so neither the senders nor the UI thread grow a queue in steady use. By design, a delivery's only UI-thread heap operations are the freed boxes, one per value; that is a target, not a measurement. Task 5b measures it, pins what it measures, and stops and reports if a delivery with no value queued touches the heap at all. Since part E, reading an up-to-date memo allocates nothing, so an `on_value` that reads a memo adds nothing for the read.
15. **(departs, §6.6 and §6.3: "`App`'s new field and calls go into `app/plugins.rs`") The field's declaration and its creation stay in `app.rs`:** a struct's fields cannot be declared in another file. The calls (`set_wake`, the delivery) go into `app/plugins.rs`; `app.rs` gains the field, its creation and one line in `Drop`, after the move.
16. **(departs, §6.3: the doc comments are "not `lib.rs`") `lib.rs`'s two doc comments on `nativePluginWait` and `nativePluginDeliver` are also reworded, in place.** Left alone they would say what is no longer true; a rewording within the same number of lines keeps `lib.rs` at its baseline, which is the spec's reason to avoid it. `NativeBridge.kt`'s KDoc and `App::deliver_plugin`'s doc, the spec's two, are updated as well.
17. **(departs, §6.6: "`Host::new`'s one new line") `Host::new` gains two lines and changes one** (`let mut app`, a clone of the queue and the `set_wake` call). The spec's move, `init_guarded` out of `host.rs`, frees enough room for them and for the new test module's `mod` line.
18. **No gallery page and no twin page in this plan.** The spec asks for neither for part C itself. The native comparison of spec §15.2 needs both, and it waits on decision 17 and R-DX-7's release baselines (task 8, not planned in detail). Until it exists, part C is "built, native comparison open", never "done" (AGENTS.md rule 17).
19. **A delivery's place against the focus requests of part E** (`FocusHandle`, `crate::focus_handle`): a `FocusHandle::focus()` call only records a request, and the app applies it in `sync_input`, inside the flush (`App::flush_rounds`). `deliver_plugin` runs the plugin replies and events, then the values, then one `flush`. So a focus request made in a plugin callback or in `on_value` is applied in that same delivery, after every callback and value of the delivery ran (one request is kept; a later one replaces an earlier one), and the two never interleave. Task 1b pins it.

---

## File Structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `crates/framebind-core/src/app/plugins.rs` (new) | `App::plugin_bridge`, `deliver_plugin`, `plugin_work_pending`, moved out of `app.rs`; then the value delivery and `App::set_wake` | 1a, 3 |
| `crates/framebind-core/src/app.rs` | the pure move out; the field `ui_inbox: Rc<UiInbox>`, its creation in `App::new`, and one line in `impl Drop for App` | 1a |
| `crates/framebind-core/src/ui_channel.rs` (new) | public API: `UiSender`, `UiSendError`, `ui_channel`, `spawn`, `UI_CHANNEL_CAPACITY`, `SPAWN_THREADS`, `SPAWN_QUEUE_CAPACITY` | 1a, 1b, 2, 4b |
| `crates/framebind-core/src/ui_channel/inbox.rs` (new) | `UiInbox` (UI side, a runtime extension), `InboxShared` (the lock, the values, the open receivers, the wake flag and hook), delivery, close | 1a, 1b, 2, 3, 4a |
| `crates/framebind-core/src/ui_channel/pool.rs` (new) | `spawn`'s bounded pool | 4a, 4b |
| `crates/framebind-core/src/ui_channel/tests.rs` (new) | core tests of the channel; `mod wake; mod pool; mod spawn;` | 1a to 4b |
| `crates/framebind-core/src/ui_channel/tests/wake.rs` (new) | the wake hook's tests | 3 |
| `crates/framebind-core/src/ui_channel/tests/pool.rs` (new) | the pool's tests | 4a |
| `crates/framebind-core/src/ui_channel/tests/spawn.rs` (new) | `spawn`'s tests | 4b |
| `crates/framebind-core/src/lib.rs` | `mod ui_channel;` and its `pub use` | 1a, 4b |
| `crates/framebind-core/src/plugin.rs` | `Delivered` added to the existing `pub(crate) use channel::{…}` line | 1a |
| `crates/framebind-core/tests/public_api.rs` | the hand-kept `mod paths` list of public paths gains the new names | 1a, 4b |
| `docs/public-api/framebind-core.txt` | regenerated | 1a, 2, 3, 4b |
| `crates/framebind-android/src/plugin_native.rs` | `KIND_WAKE`, the wake flag, `AndroidNative::wake`, `wait` (its tests were moved out by part B's task 1b) | 5a |
| `crates/framebind-android/src/plugin_native/tests.rs` | the wake's queue tests, beside part B's moved tests and heap test | 5a |
| `crates/framebind-android/src/host.rs` | `init_guarded` moved out; `Host::new` sets the hook; one test `mod` line; doc rewording | 5b |
| `crates/framebind-android/src/host/init.rs` (new) | `init_guarded`, moved unchanged | 5b |
| `crates/framebind-android/src/host/tests/ui_channel.rs` (new) | the host's wake, delivery and heap tests | 5b |
| `crates/framebind-android/src/lib.rs` | `nativePluginWait`'s and `nativePluginDeliver`'s doc comments reworded within the same lines | 5b |
| `android/host/src/main/java/dev/framebind/host/plugin/PluginBridge.kt` | one comment line in `handle` reworded in place | 6 |
| `android/host/src/main/java/dev/framebind/host/NativeBridge.kt` | KDoc of `nativePluginWait` and `nativePluginDeliver` | 6 |
| `android/host/src/test/java/dev/framebind/host/plugin/PluginBridgeWakeTest.kt` (new) | the pump posts one delivery for a wake and for an unknown kind | 6 |
| `scripts/size-baseline.txt` | entries of `app.rs` and `host.rs` set to their new lengths | 1a, 5b |
| `docs/…` (list in task 7) | documentation | 7 |

Not touched: `crates/framebind-core/src/plugin/bridge.rs`, `plugin/channel.rs`, `plugin/blocking.rs` (part B's), `plugin/tests.rs`, and every Kotlin file part B changes except the one comment line of task 6. Part C adds no JNI export, no `Outgoing` variant and no wire change to `plugins/codec-vectors.txt`.

---

### Task 1a: The inbox, `ui_channel`, delivery and close (tier: needs design judgment; size: medium, about 400 changed lines plus a pure move of about 35)

**Files:** `crates/framebind-core/src/app.rs`, `app/plugins.rs` (new), `ui_channel.rs` (new), `ui_channel/inbox.rs` (new), `ui_channel/tests.rs` (new), `lib.rs`, `plugin.rs`, `crates/framebind-core/tests/public_api.rs`, `docs/public-api/framebind-core.txt`, `scripts/size-baseline.txt`.

Every change part C makes to `app.rs` is in this task (rule 18): the move, the field, its creation and the line in `Drop`.

**Behaviour (spec §6.3, §6.4, §6.6; decisions 9, 11, 14, 15):**
- **Making room first:** `app.rs` (3,002 lines at `4921af62`, baseline entry 3,002) moves `App::plugin_bridge`, `App::deliver_plugin` and `App::plugin_work_pending` with their doc comments (lines 2636 to 2669 at `4921af62`, 34 lines) into `app/plugins.rs`, declared by `mod plugins;` among `mod hit_path;`, `mod host_settings;` and `mod slots;` (lines 4 to 6). A child module sees `App`'s private fields, as `app/host_settings.rs` and `app/slots.rs` do. `impl Drop for App` (line 2722) stays in `app.rs`. After the move, the field, its creation and the `Drop` line, `app.rs` ends about 27 lines shorter than 3,002.
- **Order inside a delivery** (decision 19): `deliver_plugin` keeps its single `flush()` after both the plugin callbacks and the values, so effects and any `FocusHandle` request a value made run in that flush, as they do for a plugin reply today.
- `pub struct UiSender<T: Send + 'static>`: a `Weak<InboxShared>`, the receiver's id (`u64`, from 1, never reused within an app) and `PhantomData<fn(T)>`. It is `Send + Sync` for every `T: Send + 'static` (the sender only moves values in) and `Clone` by a manual impl with no `T: Clone` bound. Its manual `Debug` is `UiSender { id: N }` (spec §6.5).
- `UiSender::send(&self, value: T) -> Result<(), UiSendError<T>>`, any thread. It takes no runtime and touches no thread-local. Under the inbox lock it checks that the inbox is open and the receiver registered, then pushes `(id, Box::new(value) as Box<dyn Any + Send>)`. Otherwise it returns `Err(UiSendError::Closed(value))` with the value. The bounds come in task 2 and the wake in task 3 (a `// Task 3` marker where it goes).
- `UiSender::is_closed(&self) -> bool`: the `Weak` cannot be upgraded, the inbox is closed, or the receiver is no longer registered.
- `pub enum UiSendError<T> { Closed(T), Full(T) }`, documented per variant, with a manual `Debug` (`Closed(..)`, `Full(..)`, never the value), so tests and callers can `unwrap` and `assert_eq!` a send's `Result`. `Full` is produced from task 2 on; `Display` and `Error` come in task 2.
- `pub fn ui_channel<T: Send + 'static>(on_value: impl FnMut(T) + 'static) -> UiSender<T>`, UI thread, inside the runtime (`# Panics` outside `Runtime::enter`). It registers a receiver: an id in the shared side's set of open receivers, and on the UI side `(CallScopes, Box<dyn FnMut(Box<dyn Any + Send>)>)` behind an `Rc<RefCell<…>>`, as `Channel::listen` holds its listener. The erased closure downcasts to `T` (a mismatch cannot happen, since an id has one type; it drops the value). In this task the receiver belongs to a child scope of `Scope::current()` (or a root scope with none), whose `on_cleanup` unregisters it on both sides and drops the closure with no borrow held, and each run of `on_value` runs in that scope (`Scope::run`). Task 1b moves it to decision 5's owner and call scopes.
- `pub const UI_CHANNEL_CAPACITY: usize = 256` (used from task 2).
- `UiInbox` (crate-private, `Default`, a runtime extension like `PluginUi`) holds an `Arc<InboxShared>`, the UI-side receivers by id, the next id, and a spare `VecDeque` (decision 14). `InboxShared` holds one `Mutex` around `closed`, the queued `(id, box)` pairs, and the open receivers with their queued counts. A poisoned lock is taken over (`unwrap_or_else(PoisonError::into_inner)`), as in `bridge.rs`: no user code runs under it.
- `UiInbox::deliver(&self) -> Delivered`, inside the runtime. Under the lock it swaps the queued values with the spare queue and resets the per-receiver counts. Without the lock it runs each value in order: it finds the receiver, clones its `Rc` out of the map, lets go of the borrow, `try_borrow_mut`s it (a receiver whose own run is delivering is skipped, as a listener is), and runs it inside `catch_unwind`. A value whose receiver is gone drops there, on the UI thread. The emptied queue becomes the next spare. It returns `Delivered { ran, panic }`, the plugin channel's type, re-exported `pub(crate)` from `plugin.rs`. `UiInbox::has_values(&self) -> bool` reads the queue's length under the lock.
- `UiInbox::close(&self)`, UI thread: under the lock it sets `closed`, takes the queued values and clears the open receivers; outside the lock it drops the values. Tasks 3 and 4 extend it to the hook and the pool.
- `App` gains one field, `ui_inbox: Rc<UiInbox>`, placed before `rt` with a comment like `plugins`'s (dropped before the runtime, so the runtime drops the receivers while it is current), made in `App::new` with `rt.enter(ui_inbox)` beside `rt.enter(outbox)`. `impl Drop for App` calls `self.ui_inbox.close()` after its two bridge lines.
- In `app/plugins.rs`: `deliver_plugin` runs `plugins.deliver()`, then `ui_inbox.deliver()`, inside one `rt.enter`, then `self.flush()`. It re-raises the first panic, the plugin channel's before the values', and returns `plugin ran || values ran`. Its doc says it runs values too. `plugin_work_pending` is `bridge.has_work() || ui_inbox.has_values()`.
- `lib.rs`: `mod ui_channel;` and `pub use ui_channel::{UI_CHANNEL_CAPACITY, UiSendError, UiSender, ui_channel};` (`spawn` and its constants join in task 4b).

- [ ] **Step 1: Pure move.** Move the three methods into `app/plugins.rs` unchanged. Run `CARGO_INCREMENTAL=0 cargo test -p framebind-core` and see the same test count pass. Regenerate the public-API lists: the list's diff is only `app.rs: App::deliver_plugin` (and the other two) becoming `app/plugins.rs: …`.
- [ ] **Step 2: Tests first** in `ui_channel/tests.rs`, with an app like `anim/tests.rs`'s `app_with`:
  - `values_from_one_sender_arrive_in_order`: a thread sends 0 to 99 and is joined; one `deliver_plugin` sees 0 to 99 in order. Proves order from one sender.
  - `several_senders_each_keep_their_order`: four threads, each with a clone, start on a `Barrier` and send 50 values `(thread, n)`, then are joined. One delivery sees each of the 200 values once, and each thread's values in increasing `n`. Proves several senders and exactly once.
  - `a_worker_that_owns_no_scope_sends_from_a_plain_thread` (review I5): the test makes a long-lived worker thread that receives commands on a `std::sync::mpsc::sync_channel(8)`, as part G's session worker will, and holds a sender made by `ui_channel` in the root's build. For each of three commands it sends one result. The UI side sees the three results in order after deliveries. Dropping the command channel ends the worker, which is joined. Proves the plain-thread use with no scope and no runtime on the worker.
  - `a_value_waits_for_a_delivery`: after a send, nothing has run, and `plugin_work_pending()` is true. `deliver_plugin()` returns true and runs it, and `plugin_work_pending()` is false. Proves values are never delivered inside `send`.
  - `a_send_from_the_ui_thread_waits_for_the_next_delivery`: the first value's `on_value` sends a second through a clone. The second runs at the next `deliver_plugin`, not in the same one. Proves decision 9.
  - `a_send_after_the_scope_ends_is_closed_and_returns_the_value`: the scope is disposed, `send` from a joined thread returns `Closed` with the same bytes, and `is_closed()` is true. Proves a sender outliving its receiver's scope gets its value back.
  - `a_send_after_the_app_is_gone_is_closed_and_returns_the_value`: the app is dropped, a thread's `send` returns `Closed`, and `is_closed()` is true. Dropping the sender afterwards is safe (it held a `Weak` only). Proves a sender outliving the `App`.
  - `values_for_an_ended_scope_are_dropped_and_nothing_waits_after`: two values are queued, the receiver's scope is disposed, then `deliver_plugin()` returns false, `on_value` did not run, and `plugin_work_pending()` is false. Proves Review Focus 1.
  - `a_panicking_on_value_does_not_stop_the_others`: the first value's `on_value` panics. The second still runs and its signal write is flushed, and `deliver_plugin` re-raises the first panic (caught with `catch_unwind` in the test). Proves spec §6.4's panic row.
  - `plugin_replies_run_before_values`: with `TestNative`, a reply and a value are queued, and one delivery runs the reply's callback first. Proves spec §6.3's order.
  - `debug_shows_no_value`: `format!("{sender:?}")` is `UiSender { id: 1 }`, and the `Debug` of a `Closed` error holding a secret's bytes is `Closed(..)`. Proves AGENTS.md rule 7 for the new types.
  - `ui_sender_is_send_and_sync`: compile-time checks, `fn send_sync<S: Send + Sync>() {}`, for `UiSender<Vec<u8>>`, `UiSender<std::cell::Cell<u8>>` (a `!Sync` value) and `UiSendError<Vec<u8>>` (`Send`).
- [ ] **Step 3: Run** `CARGO_INCREMENTAL=0 cargo test -p framebind-core ui_channel` and see the tests fail (missing items).
- [ ] **Step 3b: Public paths.** Add `UI_CHANNEL_CAPACITY`, `UiSendError`, `UiSender` and `ui_channel` to the `use framebind_core::{…}` list of `mod paths` in `crates/framebind-core/tests/public_api.rs` (a hand-kept, compile-time check that each public path exists).
- [ ] **Step 4: Implement.** `ui_channel.rs` holds the public API and docs; `ui_channel/inbox.rs` the shared state, delivery and close, so each stays well under 500 lines. Doc comments on every item: the thread each runs on, what each error means, and that a value is moved, never copied or logged.
- [ ] **Step 5: Regenerate** the public-API lists. The review reads the list's diff: step 1's moved paths and the new names.
- [ ] **Step 6:** Set `app.rs`'s entry in `scripts/size-baseline.txt` to its new length (shorter than before the task). Run the framework checks. List the changed files.

**Done when:** the twelve tests pass, every existing test passes unedited, `app.rs` is shorter than when the task started and its entry is set, and no wake exists yet (values wait for a frame or `deliver_plugin`).

---

### Task 1b: The receiver's owner, its call scopes, and a disposed scope (tier: needs design judgment; size: small)

**Files:** `crates/framebind-core/src/ui_channel.rs`, `ui_channel/inbox.rs`, `ui_channel/tests.rs`.

**Behaviour (spec §6.3; decisions 5, 7, 19):**
- The receiver belongs to a child scope of `lasting_owner()`, or a root scope with none (decision 5), instead of task 1a's `Scope::current()`. Each run of `on_value` gets a fresh call scope (`CallScopes::run`), as `Channel::listen`'s runs do, instead of task 1a's plain `Scope::run`.
- Made with a disposed owner (`owner_disposed()`), `ui_channel` registers nothing and returns a sender that is closed from the start (decision 7). With task 1a's code it registers an id whose cleanup never runs, so a send succeeds.

- [ ] **Step 1: Tests first** (`ui_channel/tests.rs`):
  - `a_channel_made_in_a_handler_outlives_the_next_call`: a channel made in a tap handler still delivers after a second tap. Proves decision 5's owner (fails with task 1a's `Scope::current()`, the handler's call scope, which the second tap disposes).
  - `what_on_value_makes_lives_until_its_next_run`: `on_value` creates a signal each run, and `app.live_reactive_nodes()` does not grow over ten values. Proves decision 5's call scopes (fails with task 1a's plain `Scope::run`, where each run's signal stays in the receiver's scope).
  - `made_in_a_disposed_scope_the_sender_is_closed`: `ui_channel` called by code still running in a disposed scope returns a sender whose `send` is `Closed` and whose `is_closed()` is true, and registers nothing. Proves decision 7.
  - `a_focus_request_made_in_on_value_is_applied_in_the_same_delivery` (**pin**: task 1a's single flush already gives it; it pins decision 19 against this task's change to how `on_value` runs): two text fields, each bound to a `FocusHandle` (`BuildCx::bind_focus_handle`); a value's `on_value` calls `focus()` on the second handle. After one `deliver_plugin`, `Env::focus` names the second field, and a second value in the same delivery that focuses the first field wins instead. Proves a value's focus request is applied in the delivery's own flush, after every value ran.
- [ ] **Step 2: Run** them and see the first three fail; the pin passes. If the pin fails, task 1a's delivery is wrong: fix that first, as a regression of task 1a.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run the framework checks.** List the changed files.

**Done when:** the four tests and every task 1a test pass.

---

### Task 2: Bounds, exact drops, and `Display` (tier: needs design judgment; size: medium)

**Files:** `crates/framebind-core/src/ui_channel.rs`, `ui_channel/inbox.rs`, `ui_channel/tests.rs`, `docs/public-api/framebind-core.txt` (only if a public item changed).

**Behaviour (spec §6.3, §6.4, §6.5; decisions 6, 11, 13):**
- `Full`: a send finds `UI_CHANNEL_CAPACITY` values queued for its receiver, or `MAX_INBOX_VALUES` (4,096, crate-private) queued in all, and gets `Err(UiSendError::Full(value))`. Counts drop to 0 at each delivery. `Full`'s doc names both bounds. The bound checks sit in the same lock as the closed check and the push, so the exactly-once rule of task 1a holds unchanged.
- A value queued for a receiver whose scope ended is dropped at the next delivery or with the app, on the UI thread, never in the scope's cleanup (spec §6.4). The cleanup runs inside the runtime's dispose, where no user `Drop` should run.
- `UiSendError<T>` gains `Display` ("the receiving scope or the app is gone", "the UI thread's queue for this receiver is full") and `impl<T> std::error::Error for UiSendError<T>` (its manual `Debug` came in task 1a).

- [ ] **Step 1: Pins first** in `ui_channel/tests.rs`. They exercise task 1a's close and delivery, which already behave this way; written and run before anything else in this task, they pin the rule against this task's changes to the same lock. The test type `Counted` holds a `Vec<u8>`, an `Arc<AtomicUsize>` and an `Arc<Mutex<Vec<ThreadId>>>`, and its `Drop` zeroizes the bytes (`zeroize::Zeroize`), counts, and records the thread:
  - `undelivered_values_are_dropped_once_on_the_ui_thread` (**pin**): values queued for an ended scope drop at the next delivery, and values queued at the app's drop drop in the drop. Each is counted once, every recorded thread is the UI thread's, and its bytes were wiped by its own `Drop` (spec §6.7's "a `Zeroizing` one is wiped").
  - `a_send_racing_the_app_drop_is_handed_back_or_dropped_once` (**pin**): a thread starts on a `Barrier` with the UI thread and sends `Counted` values in a loop until `send` returns `Closed`, counting what came back. The UI thread drops the app after the barrier, and the thread is joined. Then sent = dropped on the UI thread + handed back, the total drop count equals sent, and no drop outside the handed-back ones happened on the sender's thread. Proves Review Focus 2 without a sleep.
- [ ] **Step 2: Run** them and see both pass. If one fails, task 1a's close or delivery is wrong: fix that first, as a regression of task 1a, before going on.
- [ ] **Step 3: Tests first:**
  - `a_receivers_queue_is_full_at_capacity_and_frees_at_delivery`: 256 sends succeed, the 257th returns `Full` with its value, and after `deliver_plugin` a send succeeds again. Proves the per-receiver bound and its reset.
  - `the_inbox_is_full_at_its_total`: sixteen receivers take 256 values each, then a seventeenth receiver's first send is `Full`. Proves the whole-inbox bound (decision 6).
  - `display_is_a_fixed_sentence`: the `Display` of each variant holding a secret's bytes is its fixed sentence, and a `UiSendError` is usable as a `Box<dyn std::error::Error>`. Proves decision 13 and AGENTS.md rule 7.
- [ ] **Step 4: Run** them and see them fail (no bound; `Display` missing does not compile).
- [ ] **Step 5: Implement.** No user code (no value's `Drop`) runs under the lock or inside a scope's cleanup.
- [ ] **Step 6:** Run the pins and the new tests together; all pass. Regenerate the public-API lists if anything public changed (trait impls are not listed). Run the framework checks. List the changed files.

**Done when:** the five tests and every earlier test pass, and every undelivered value is dropped once, on the UI thread, or handed back.

---

### Task 3: The wake hook, `App::set_wake` (tier: prose or several files; size: medium)

**Files:** `crates/framebind-core/src/ui_channel/inbox.rs`, `ui_channel.rs` (docs), `app/plugins.rs`, `ui_channel/tests.rs` (one `mod wake;` line), `ui_channel/tests/wake.rs` (new), `docs/public-api/framebind-core.txt`.

**Behaviour (spec §6.3 "The wake is a host hook", §6.4; decisions 10, 11):**
- `pub fn set_wake(&mut self, wake: Arc<dyn Fn() + Send + Sync>)` on `App`, UI thread, in `app/plugins.rs`. It stores the hook in `InboxShared`, replacing any earlier one. If values are queued, it sets the wake flag and calls the new hook once, outside the lock (decision 10).
- In `send`, under the lock and after the push: `let wake = !state.woken; state.woken = true;`. After letting go, if `wake`, it clones the hook's `Arc` out (a short lock of its own) and calls it on the sender's thread. The delivery's swap sets `woken = false` in the same lock. A send after that wakes again, and a send before it is in the swapped queue. So there is at most one wake per delivery cycle, and none without a send.
- The hook's doc: it is called on any thread, at most once per delivery cycle, never under a framework lock. It must return promptly, must not panic and must not call into the `App`. It arranges one `App::deliver_plugin` on the UI thread soon. With no hook, values wait for the next `deliver_plugin` or `App::frame` (tests, `TestNative`, a host that sets none).
- `UiInbox::close` (the `App`'s drop) also takes the hook and drops it on the UI thread (decision 11).
- Not in part C: the host's lifetime. The hook may be set again (part I2 may keep one `App` across activities, spec §12), and `ui_channel` assumes nothing about when the `App` drops or whether a pump runs.

- [ ] **Step 1: Tests first** (`ui_channel/tests/wake.rs`, declared by `mod wake;` in `ui_channel/tests.rs`, so the channel's test file stays well under 1,000 lines). The test hook counts its calls in an `AtomicUsize` and, where a test needs to wait for a worker, also sends `()` on an `mpsc` channel:
  - `no_send_no_wake`: a live channel, 10 frames at rest and 3 `deliver_plugin`s make 0 hook calls, `frame` returns `None` and `next_deadline_ns()` is `None`. Proves nothing at rest.
  - `several_sends_before_a_delivery_wake_once`: five sends from a joined thread make 1 call. After `deliver_plugin`, one more send makes 2. Proves the coalescing and its reset.
  - `a_send_during_a_delivery_wakes_again_and_waits_for_the_next`: the first value's `on_value` sends a second. That makes 2 calls in all, and the second value runs only at the next delivery. Proves a value sent during a delivery (or a frame) is not lost.
  - `set_wake_wakes_at_once_when_values_wait`: a value sent in the root's build, before any hook, gets one call at `set_wake`. A `set_wake` with nothing queued makes none. Proves decision 10 (a value sent before the first frame).
  - `replacing_the_hook_calls_only_the_new_one`. Proves the hook can be set again (part I2).
  - `a_value_at_rest_wants_one_frame_then_none` (roadmap R-CORE-2 "Done when", at the core's level): an app at rest shows a signal in a text. A thread sends a value that `on_value` writes to the signal. After the hook's message is received, `app.frame(t)` delivers it and returns `Some` (drawn), and the next `frame` returns `None`.
  - `a_value_that_changes_nothing_draws_nothing`: `on_value` writes nothing. `deliver_plugin()` returns true (a callback ran, so the host asks for a frame), and `app.frame(t)` returns `None`. This pins the spec's "at most one frame": a frame is wanted, and only `App::frame` decides whether anything is drawn.
  - `the_apps_drop_releases_the_hook`: the hook captures an `Arc<()>`. After the app drops, `Arc::strong_count` is 1. Proves decision 11.
  - `the_hook_may_send_and_read_without_deadlock`: a hook that calls `is_closed()` and `send` on a clone finishes. Proves Review Focus 3 (never called under the lock).
- [ ] **Step 2: Run** them and see them fail.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Regenerate** the public-API lists; the review reads the list's diff (`app/plugins.rs: App::set_wake`). Run the framework checks. List the changed files.

**Done when:** the nine tests and every earlier test pass, and with no send no hook is ever called.

---

### Task 4a: The bounded pool (tier: needs design judgment; size: medium)

**Files:** `crates/framebind-core/src/ui_channel/pool.rs` (new), `ui_channel/inbox.rs` (the pool's handle and its close), `ui_channel/tests.rs` (one `mod pool;` line), `ui_channel/tests/pool.rs` (new).

**Behaviour (spec §6.3; decisions 11, 12):** crate-private; nothing public changes in this task.
- `SpawnPool`, one per `App`, held by `UiInbox` and made lazily at its first job, so an app that never spawns has no pool thread. One `Mutex` around the waiting jobs (a `VecDeque<Box<dyn FnOnce() + Send>>`, at most `SPAWN_QUEUE_CAPACITY`), the numbers of live and idle threads, and `closed`; one `Condvar`. `SPAWN_THREADS` (2) and `SPAWN_QUEUE_CAPACITY` (64) are defined in this task, crate-private, and made public in task 4b.
- `SpawnPool::push(&self, job) -> Result<(), Job>`, UI thread. Under the lock: a closed pool or a full queue hands the job back. Otherwise the job is queued and, **with an idle thread, the push claims it under the same lock** (the idle count drops by one and one waiter is notified), so two pushes in a row never count on the same idle thread. With none idle and fewer than `SPAWN_THREADS` live, the push counts a new live thread, lets go of the lock, and starts it with `std::thread::Builder::new().name("framebind-spawn".into()).spawn`. If the OS refuses and no other pool thread lives, the push takes its job back out of the queue and hands it back (decision 12); if another lives, the job waits for it.
- A pool thread takes jobs from the front of the one queue, under the lock, so jobs start in push order (decision 12). With none waiting it counts itself idle and waits on the `Condvar` up to `SPAWN_KEEP_ALIVE` (30 s, crate-private). Whenever its wait ends (notified, timed out or spurious) it looks at the queue under the lock first: a waiting job is taken, whether or not this thread was the one a push claimed. It ends only when, under that lock, no job waits (timed out) or the pool is closed and no job waits, and it stops counting as live in the same locked step. So a push that runs as a thread retires either sees it live and idle (and the thread then finds the job) or sees it gone (and starts a thread): no job is stranded, and none overtakes another. Each job runs outside the lock inside `catch_unwind(AssertUnwindSafe(job))`, so a panic leaves the thread running for the next job; the job of task 4b catches `work`'s own panic first and hands it on. An abort ends the process and is not the pool's to handle (decision 12).
- `SpawnPool::close(&self)`, UI thread (from `UiInbox::close`, the `App`'s drop): under the lock it sets `closed` and takes the waiting jobs; it wakes every idle thread; outside the lock it drops the taken jobs on the UI thread. A running job finishes, and its thread then ends.
- Test seam (crate-private, `#[cfg(test)]`): a pool made with another keep-alive (tests use zero, so an idle thread ends at once), the counts of live threads and waiting jobs, and the join handles of the threads it started, so a test waits for a thread's end by joining it, never by sleeping.
- No job runs or drops under the lock.

- [ ] **Step 1: Tests first** in `ui_channel/tests/pool.rs` (declared by `mod pool;` in `ui_channel/tests.rs`), on a pool made directly through the seam. Jobs signal their start and thread id on an `mpsc` and, where a test says so, block on a channel of their own:
  - `no_thread_before_the_first_job`: a new pool has 0 live threads. Proves nothing at rest.
  - `threads_are_made_on_demand_up_to_the_limit`: two blocking jobs start on 2 live threads (both start signals received); a third push succeeds and waits (1 waiting, still 2 live); releasing one job lets the third start. Proves `SPAWN_THREADS` and on-demand threads.
  - `two_pushes_with_one_idle_thread_both_start`: after one job has run, the pool has 1 live, idle thread. Two blocking jobs pushed back to back both start (two start signals arrive; 2 live). Proves the push claims the idle thread under the lock (with a shared idle count, the second push would wait behind the first job).
  - `a_full_queue_hands_the_job_back`: two blocking running jobs and 64 waiting; the next push returns `Err` with its job, which has not run. Proves `SPAWN_QUEUE_CAPACITY`.
  - `a_panicking_job_leaves_its_thread_for_the_next`: the first job records its thread id, then panics; the next job runs on the same thread id, and there is still 1 live thread. Proves the pool survives a panic.
  - `jobs_start_in_push_order_while_a_thread_retires`: a one-thread pool (through the seam) with a zero keep-alive, so its thread retires as soon as the queue is empty. For 1,000 rounds, two jobs are pushed back to back, each appending its round and letter to a shared `Mutex<Vec<_>>` and signalling done; the test waits for both signals each round. At the end every round is present once, as `A` then `B`. Proves no job is stranded or overtaken when a push races a retiring thread (part B's task 4a defect), without a sleep.
  - `an_idle_thread_ends`: with a zero keep-alive, after one job ends, its thread ends: the test joins it through the seam's handles, and the live count is 0. Proves "ends when idle" (spec §6.3) without a sleep.
  - `close_drops_waiting_jobs_on_the_closing_thread_and_ends_the_threads`: two blocking running jobs and one waiting job holding a `Counted`; `close()` drops the waiting job on the calling thread (its recorded thread); releasing the running jobs lets them finish, and both threads end (joined). A push after `close()` hands its job back. Proves decision 11 for the pool.
- [ ] **Step 2: Run** `CARGO_INCREMENTAL=0 cargo test -p framebind-core pool` and see them fail (missing items).
- [ ] **Step 3: Implement.** If the pool cannot be built with `std` alone and without `unsafe`, stop and report.
- [ ] **Step 4: Run the framework checks.** List the changed files.

**Done when:** the eight tests pass and no public item changed.

---

### Task 4b: `spawn` on the pool (tier: prose or several files; size: small to medium)

**Files:** `crates/framebind-core/src/ui_channel.rs`, `ui_channel/tests.rs` (one `mod spawn;` line), `ui_channel/tests/spawn.rs` (new), `lib.rs`, `crates/framebind-core/tests/public_api.rs`, `docs/public-api/framebind-core.txt`.

**Behaviour (spec §6.3, §6.7; decisions 7, 12):**
- `pub fn spawn<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(T) + 'static) -> bool`, UI thread, inside the runtime (`# Panics` outside `Runtime::enter`). It makes a child scope of `lasting_owner()` (or a root scope), and in it a `ui_channel::<Result<T, Box<dyn Any + Send>>>` whose `on_value` runs `done` once for `Ok`, and for `Err` re-raises the panic with `std::panic::resume_unwind`, which the delivery catches and re-raises after its flush, as for any panicking `on_value` (decision 12). It then disposes that scope after the run, so the receiver is freed in the same delivery either way. It pushes one job onto the app's pool (task 4a): the job runs `catch_unwind(AssertUnwindSafe(work))` and sends the result, a panic's payload included; a `Closed` result (the scope ended first) drops on the pool thread, and a self-wiping `T` wipes itself there (the doc says so).
- It returns false, with nothing queued and nothing registered, when the pool hands the job back (the queue is full, or no thread could start) and when the scope was already disposed; in each case `work` and `done` drop on the UI thread before `spawn` returns (decisions 7, 12).
- `pub const SPAWN_THREADS: usize = 2` and `pub const SPAWN_QUEUE_CAPACITY: usize = 64` become public, the spec's placeholders, with the spec's reasons in their docs.
- The doc says: at most `SPAWN_THREADS` jobs run at once and `SPAWN_QUEUE_CAPACITY` wait; jobs start in the order they were queued, but two may run at once, so no order is promised between their results or their `done` calls; a panic in `work` is re-raised on the UI thread by the delivery that would have run `done`; an abort ends the process. For results that must arrive in order, or for repeated or long-lived work, make one worker thread and give it a `ui_channel` sender, as part G's session worker does.
- `lib.rs`: `spawn`, `SPAWN_THREADS` and `SPAWN_QUEUE_CAPACITY` join the `pub use ui_channel::{…}`, and the same three join `mod paths` in `crates/framebind-core/tests/public_api.rs`.

- [ ] **Step 1: Tests first** in `ui_channel/tests/spawn.rs` (declared by `mod spawn;` in `ui_channel/tests.rs`). Each waits for a pool thread through the counting hook's `mpsc` message, or through channels the jobs hold, then calls `deliver_plugin`:
  - `spawn_runs_work_off_the_ui_thread_and_done_on_it`: `work` records its thread's id and name (`framebind-spawn`), and `done` gets the value on the UI thread. Proves the threads.
  - `spawn_returns_false_when_the_queue_is_full`: two blocked running jobs and 64 waiting ones; the 67th `spawn` returns false, its `work` and `done` (each holding a `Counted`) are dropped on the UI thread before it returns, and the inbox's receiver count is unchanged. After all are released, each of the 66 `done`s runs once. Proves spec §6.7's "`spawn` returns false with a full queue".
  - `a_panicking_work_is_re_raised_by_the_delivery_and_runs_no_done`: `work` panics with a known payload. The `deliver_plugin` that takes its result panics (caught with `catch_unwind` in the test) with that payload; `done` has not run, the receiver count is back, and a next `spawn`'s `done` runs on a pool thread that is still live. Proves decision 12: the panic is neither swallowed nor fatal to the pool.
  - `results_carry_no_promised_order`: two jobs, the first blocked until the second's `done` has run; both `done`s run, the second first. Proves the doc's "no order between results" is what the code does, so no caller may rely on more.
  - `spawn_frees_its_receiver`: after `done` runs, `live_reactive_nodes()` and the inbox's receiver count are back to their values before `spawn`. Proves no leak per call.
  - `done_does_not_run_after_the_scope_ends`: `work` blocks on a channel the test holds. The test disposes the scope, then releases `work`. The `Counted` result is handed back and drops on the pool thread (its recorded thread), and `done` never runs. Proves spec §6.3's "unless the scope ended first".
  - `spawn_in_a_disposed_scope_returns_false_and_runs_nothing`: `work` and `done` each hold a `Counted`. `spawn` returns false, both are dropped on the UI thread before it returns, and `work` never ran. Proves decision 7.
  - `the_apps_drop_ends_the_pool`: two blocked running jobs and one waiting job (holding a `Counted`). Dropping the app drops the waiting job on the UI thread; releasing the running jobs lets them finish (their sends are `Closed`), and both threads end (joined through the seam). Proves decision 11 through the `App`.
- [ ] **Step 2: Run** `CARGO_INCREMENTAL=0 cargo test -p framebind-core spawn` and see the tests fail (missing items).
- [ ] **Step 3: Implement.** No `work` and no `done` runs or drops under a lock.
- [ ] **Step 4: Regenerate** the public-API lists; the review reads the list's diff (`spawn`, `SPAWN_THREADS`, `SPAWN_QUEUE_CAPACITY`). Run the framework checks. List the changed files.

**Done when:** the eight tests pass, a finished `spawn` leaves nothing registered, and an app that never calls `spawn` has no pool thread.

---

### Task 5a: The wake message in the plugin queue (tier: prose or several files; size: small)

**Files:** `crates/framebind-android/src/plugin_native.rs`, `plugin_native/tests.rs`.

**Behaviour (spec §6.2 (a); decisions 1, 2, 3):**
- **Room was made by part B's task 1b** (pre-flight X-1; committed in `4921af62`): `plugin_native.rs`'s tests are in `plugin_native/tests.rs` (311 lines, with part B's heap test `cancelling_a_token_makes_no_heap_operation_on_the_ui_thread`), and `plugin_native.rs` (271 lines, kinds at lines 44 to 47, `Queue` at 61, `wait` at 87) has left the size list. This task makes no move; the five new tests bring the test file to about 430 lines.
- `const KIND_WAKE: u8 = 4;` beside the other kinds, private to `plugin_native`, and a field `wake: bool` in `Queue` ("a wake is owed: `wait` returns it once nothing else is queued").
- `pub fn wake(&self)` on `AndroidNative`, any thread: under the queue lock, nothing if `closed` or a wake is already owed. Otherwise it sets `wake` and, after letting go, `notify_one`. It never refuses for a full queue (decision 1). It does not panic.
- `wait`: inside the existing inner loop, `closed` returns `None` first, as today. A queued message comes before the wake, as today. With none queued and a wake owed, it clears the flag and returns `Some(vec![KIND_WAKE])` straight away, past the empty-encoding skip. A message taken leaves the wake owed (decision 2).
- The module doc and `encode`'s doc list kind 4 ("the wake: one byte, no body; only `wait` makes it, for a value waiting for the UI thread"). `AndroidNative`'s `Debug` is unchanged: two existing tests pin it exactly (`close_drops_what_is_queued_and_everything_sent_later`, `a_full_queue_answers_new_calls_host_gone`).

- [ ] **Step 1: Check** that the tree still matches: `plugin_native.rs` has `#[cfg(test)] mod tests;` and no entry in `scripts/size-baseline.txt`, `AndroidNative`'s two `Debug` pins still read `AndroidNative { queued: …, closed: …, .. }`, and `scripts/check-size.sh` passes. If not, stop and report.
- [ ] **Step 2: Tests first** in `plugin_native/tests.rs`. The first three run a pump thread that loops on `native.wait()` and forwards each result on an `mpsc`, until `None`:
  - `several_wakes_make_one_message_of_one_byte`: three `wake()`s, then the test receives `[4]`. It queues a call and receives its bytes, then closes the queue and joins the pump. The received list is exactly `[[4], call]`. Proves the coalescing: no second wake was owed.
  - `a_wake_waits_behind_queued_messages`: a call is queued, then `wake()`, then the pump starts. It receives `[call, [4]]`. Proves decision 2's order, and that a message taken leaves the wake owed.
  - `wake_wakes_a_waiting_pump`: the pump is already blocked in `wait` (it signalled before waiting, as `close_wakes_a_waiting_thread` does), and `wake()` makes it return `[4]`. Proves the `notify_one`.
  - `a_wake_comes_even_with_a_full_queue` (spec §6.7): `MAX_QUEUED` calls are queued, as in `a_full_queue_answers_new_calls_host_gone`, then `wake()`. With no pump thread, 1,024 calls to `wait()` return the calls in order and the next returns `[4]`. Proves decision 1 (never refused) with decision 2's order.
  - `a_wake_after_close_is_dropped`: `close()` then `wake()`. `wait()` returns `None`. Proves a wake after the queue closed is a no-op.
- [ ] **Step 3: Run** `CARGO_INCREMENTAL=0 cargo test -p framebind-android plugin_native` and see the new tests fail.
- [ ] **Step 4: Implement.** `plugin_native.rs` stays under 500 lines.
- [ ] **Step 5: Run the framework checks.** List the changed files.

**Done when:** the five new tests pass and every earlier test in the file passes unedited.

---

### Task 5b: The host sets the hook (tier: prose or several files; size: medium, plus a pure move of about 10 lines)

**Files:** `crates/framebind-android/src/host.rs`, `host/init.rs` (new), `host/tests/ui_channel.rs` (new), `lib.rs` (two doc comments, same line count), `scripts/size-baseline.txt`.

Every change part C makes to `host.rs` is in this task.

**Behaviour (spec §6.3, §6.4, §6.6; decisions 10, 11, 14, 16, 17):**
- **Making room first** (the spec's move): `init_guarded` (`host.rs` lines 1174 to 1181 at `4921af62`, with its doc comment; `host.rs` is 4,093 lines with an entry of 4,093) moves unchanged to `host/init.rs`, declared by `mod init;` and re-exported by `pub use init::init_guarded;` so `lib.rs`'s `use crate::host::{Host, init_guarded}` and the host test that calls it, `app_init_failure_is_logged_as_app_init` (line 1469, through `use super::*`), are unchanged. `host.rs`'s `use std::panic::{AssertUnwindSafe, catch_unwind};` (line 9) goes with it (`init_guarded` is its only user; checked with `grep`). Net, `host.rs` loses about eight lines.
- `Host::new` (line 187: `let app = spec.build(…)`): `let mut app = spec.build(…)`, and after `set_native`, `let wake = Arc::clone(&plugins); app.set_wake(Arc::new(move || wake.wake()));` (decision 17). There is no cycle: the inbox holds the queue, the queue holds the bridge, and neither the queue nor the bridge holds the inbox. `App`'s drop releases the hook (task 3). `Host::deliver_plugin`'s doc says it delivers values too, reworded within its lines.
- The new tests live in `host/tests/ui_channel.rs`, declared by `mod ui_channel;` beside `mod fling;`. They build their own hosts with the parent's `attached_with(AppSpec::new(…))`, `draw`, `host()` and `FRAME_NS` through `use super::*;`, as `host/tests/fling.rs` does.
- `lib.rs` (1,407 lines, listed): `nativePluginDeliver`'s doc comment says it runs the plugin replies and events and the values sent through `ui_channel`, and `nativePluginWait`'s says the message may be the one-byte wake. Both are reworded within their current number of lines (decision 16). `scripts/check-size.sh` must show no growth, and no other line of `lib.rs` changes.

- [ ] **Step 1: Pure move.** Run `CARGO_INCREMENTAL=0 cargo test -p framebind-android` before and after: the same count passes, `app_init_failure_is_logged_as_app_init` (which calls `init_guarded` twice) included.
- [ ] **Step 2: Tests first** in `host/tests/ui_channel.rs` (no Kotlin; the queue stands in for the pump):
  - `a_value_from_another_thread_wakes_the_queue_and_reaches_the_app`: the root makes a channel. A thread sends and is joined. `host.plugin_native().wait()` returns `[4]`, then `host.deliver_plugin()` is true and the value was seen. Proves the Android wake end to end on the Rust side.
  - `a_value_sent_while_the_root_is_built_wakes_the_queue_at_start`: the root's build sends a value on the UI thread before `Host::new` sets the hook. The first `wait()` returns `[4]`. Proves decision 10 on the real host.
  - `values_are_delivered_without_a_surface`: with a surfaceless `host()`, a joined thread's value is not run by `host.frame(0)` and is run by `host.deliver_plugin()`. Proves the background case of spec §6.4.
  - `a_live_channel_at_rest_wants_no_frame_and_no_deadline`: an idle attached host whose root holds a channel. `next_deadline_ns()` is `None`, and frames want nothing. Proves nothing at rest on the host.
  - `a_value_at_rest_wants_one_frame_then_none`: in the same host, after a joined thread's send, `next_deadline_ns()` is "now" (`<= last_frame_ns.max(last_touch_ns)`). `host.frame` delivers and draws the changed text once, then `next_deadline_ns()` is `None` and the next frame wants nothing. Proves one frame after a send at rest (roadmap R-CORE-2 "Done when").
  - `dropping_the_host_closes_its_senders`: after `drop(host)`, a thread's `send` returns `Closed`, and the queue's `wait()` returns `None`. Proves the `App`'s drop closes senders on the real host.
  - `steady_frames_with_a_live_channel_touch_no_heap`: the shape of `a_steady_canvas_touches_the_heap_on_neither_thread` (`test_support::heap`, `exclusive`, `mark(Role::Ui)`, a `FakeBackend` that recycles). 120 frames are measured with the channel live, and `ui == 0`. Proves AGENTS.md rule 11 holds with a channel.
  - `a_delivery_frees_one_box_per_value_and_nothing_else`: the values are `u64`s (a zero-sized value would allocate no box). After one warm-up delivery of 8 values, 8 more are sent from a joined, unmarked thread. `heap::measure(|| { host.deliver_plugin(); })` on the UI thread is expected by design to give `ui == 8` (each value's box freed; `on_value` adds to a `Cell`, and may read a memo, which costs no heap since part E), and an empty `deliver_plugin` `ui == 0`. These are targets, not measurements: **measure first, then pin the numbers measured**, and write each operation beyond one box per value into the test's comment and this plan's Execution notes with its cause. Do not bend the code to hit a guessed number. **Stop and report if a delivery with no value queued makes any UI-thread heap operation**: that would be a cost on every frame's delivery, against AGENTS.md rule 11. Proves decision 14.
- [ ] **Step 3: Run** `CARGO_INCREMENTAL=0 cargo test -p framebind-android ui_channel` and see the new tests fail.
- [ ] **Step 4: Implement.** Then run the NDK clippy line (the JNI layer compiles only there; no export changes).
- [ ] **Step 5:** Set `host.rs`'s entry in `scripts/size-baseline.txt` to its new length (shorter than before the task). `lib.rs`'s entry is unchanged and its length the same. Run the framework checks. List the changed files.

**Done when:** the eight new tests pass, every earlier host test passes unedited, `scripts/check-size.sh` passes with `lib.rs` at 1,407 lines, and the debug APK builds.

---

### Task 6: Kotlin: pin the wake in the pump (tier: mechanical; size: small)

**Files:** `android/host/src/test/java/dev/framebind/host/plugin/PluginBridgeWakeTest.kt` (new), `android/host/src/main/java/dev/framebind/host/plugin/PluginBridge.kt` (one comment line, in place), `android/host/src/main/java/dev/framebind/host/NativeBridge.kt` (KDoc).

**Written against the pump as part B left it** (committed in `4921af62`, after part B's task 5, the last edit of `PluginBridge.kt`). Read there: `PluginBridge.kt` is 543 lines with a baseline entry of 543; `pumpLoop` (line 329) calls `postDeliver()` in its `finally` (line 341) after every message, whatever `handle` did; `handle`'s `when (kind)` (line 354) has branches for kinds 0 to 3 only and ends with the comment line `// A kind this bridge does not know: dropped.` (line 385). So kind 4 gets exactly one delivery and reaches no plugin, and rewording that one comment line in place leaves the file at 543 lines. The fakes are in `PluginBridgeFakes.kt` (`internal class FakeNative`, `FakePlatform` with its `delivered` counter, `TestPlugin`).

**Behaviour (spec §6.2; decision 4):** Kotlin's pump takes the one-byte message `[4]`, finds no plugin for the kind, drops it, and posts exactly one delivery in `pumpLoop`'s `finally`, as for every message. No plugin hook runs for it. No Kotlin code changes, and there is no Kotlin `KIND_WAKE`. The test pins the behaviour, so a later change cannot drop the wake by accident.

- [ ] **Step 1: Read** `PluginBridge.kt`'s `pumpLoop` and `handle` as part B left them. Confirm the four facts above are unchanged since `4921af62`. If a message of a kind the bridge does not know no longer posts exactly one delivery, stop and report: decision 4 then needs the maintainer's word on a Kotlin branch and the pure move it would need.
- [ ] **Step 2: Test first**, `PluginBridgeWakeTest.kt` (JUnit 4, in package `dev.framebind.host.plugin`). It has its own small `NativePlugin` fake, named `WakeCountingNative` (not `FakeNative`, which part B's `PluginBridgeFakes.kt` declares in the same package): it releases a `java.util.concurrent.Semaphore` each time the pump enters `wait()`, takes messages from a `LinkedBlockingQueue`, and counts `deliver()`. It uses `FakePlatform` and `TestPlugin` from `PluginBridgeFakes.kt`, with a direct main executor as in `PluginBridgeTest`, and `PluginBridge.start(plugins, direct, { background }, platform, …) { native }` as `PluginBridgeTest`'s `start` helper calls it (the third argument is part B's `backgroundFor` seam). The sync point is the pump's next entry into `wait()`: with a direct main executor, the delivery runs in `pumpLoop`'s `finally` before that entry, so the counts are exact.
  - `aWakePostsExactlyOneDelivery`: after start, acquire (the first wait), queue `byteArrayOf(4)`, acquire again. `platform.delivered` is 1 and the fake's deliver count is 1.
  - `anUnknownKindPostsExactlyOneDeliveryToo`: the same with `byteArrayOf(9)`.
  - `aWakeReachesNoPlugin`: a `TestPlugin` sees only `attach` after a wake, and no call, cancel, listen or unlisten.
- [ ] **Step 3: Run** `(cd android && ./gradlew :host:testDebugUnitTest)`. These tests pin today's behaviour, so they must pass at once. If one fails, stop and report: the wake's basis is gone.
- [ ] **Step 4: Comment and KDoc.** In `handle`, reword the existing line `// A kind this bridge does not know: dropped.` in place to name kind 4 (Rust's wake: nothing to hand on, and `pumpLoop`'s delivery runs the waiting values). One line in, one line out: `PluginBridge.kt` must not grow past its baseline entry. In `NativeBridge.kt`, `nativePluginWait`'s KDoc lists the wake ("a call, a cancel, a listen, an unlisten, or the one-byte wake, kind 4, which needs no handling: the delivery posted after it runs the values"), and `nativePluginDeliver`'s says it also runs the values sent to the UI thread through `ui_channel`.
- [ ] **Step 5: Run the framework checks.** List the changed files.

**Done when:** the three Kotlin tests pass, `PluginBridge.kt` is no longer than its baseline entry, and no Kotlin behaviour changed.

---

### Task 7: Documentation (tier: prose or several files; size: medium)

**Files:** the documents below. No code. The framework checks may be skipped (say so). Re-read each file before editing it: part B's task 6 edited several of the same documents first, and other sessions edit some of them. Every name written is checked with `grep` against the code as built. The list was built from `grep -rn 'R-CORE-2\b\|O-I7\|§8\.3\|polling' docs` on 2026-11-17. Run it again first.

- [ ] [`../guides/extending.md`](../guides/extending.md) §8.3: the table's rows "Your own Rust thread returning a result to the UI" and "A wake of the UI thread from another thread" become "Yes", through `ui_channel` and `spawn`. The `Background` polling pattern, its example and its test (an unbacked guide example: no code in the repository holds it, checked with `grep -rl 'struct Background' --include='*.rs' .`) are replaced by a `spawn` example (with what its `false` means), a long-lived worker with `ui_channel`, and a deterministic test with a counting wake hook. The "Limits of the pattern" paragraph becomes the limits of `ui_channel` and `spawn`: the capacity and the inbox bound, `Full` and `Closed`, the pool's two threads and 64 waiting jobs, values dropped on the UI thread, and the inline-secret note (send secrets in a heap-owning zeroizing type such as `Zeroizing<Vec<u8>>`, so a move copies only a pointer; an inline array's bytes stay in the freed box). §8.4's mistakes list gets "a `Signal` or `Rc` in a value: it does not compile; send plain data". The row at line 1629 today ("No supported way to return a result…") goes.
- [ ] [`../architecture.md`](../architecture.md): §2's thread table ("Any other thread" holds a `UiSender` too, in the row part B's task 6 edited; a `framebind-spawn` row: made by `spawn`, at most `SPAWN_THREADS`, ends when idle or with the `App`) and its cross-thread table (a row "Any thread → UI: values, `UiSender::send` → the inbox → the hook → `AndroidNative::wake` → `nativePluginWait` returns `[4]` → the pump posts `nativePluginDeliver` → `App::deliver_plugin`"). §8 "Inside the app" and "In the Android host": who asks for a frame when a value arrives, and that `plugin_work_pending` covers values. §12: the wake kind and `KIND_WAKE` in the Android end (Rust only). §14: `UI_CHANNEL_CAPACITY` 256, the inbox's 4,096, `SPAWN_THREADS` 2, `SPAWN_QUEUE_CAPACITY` 64, the 30 s keep-alive.
- [ ] [`../host-contract.md`](../host-contract.md): §3 Needs gains the wake duty (a hook from `App::set_wake` that, from any thread and at most once per delivery, arranges one `deliver_plugin` on the UI thread soon, with or without a surface). The Android form is the wake flag through the plugin queue; the iOS form is a main-queue dispatch (spec §6.7). §3's API list: `App::set_wake`, and `plugin_work_pending` covering values. §12: kind 4. §17 item 14: the new host tests (`host/tests/ui_channel.rs`, the queue's wake tests). §18: a checklist line. §19: a row for `App::set_wake`.
- [ ] [`../reference/framebind-core.md`](../reference/framebind-core.md): §1's "UI thread only" sentence names `UiSender` among the thread-safe types. §2 `App`: `set_wake`, and `deliver_plugin` and `plugin_work_pending` covering values. A new section "Values from other threads" (`UiSender`, `UiSendError`, `ui_channel`, `spawn`, `UI_CHANNEL_CAPACITY`, `SPAWN_THREADS`, `SPAWN_QUEUE_CAPACITY`, the bounds, threads and lifetimes of spec §6.4), linked from the contents.
- [ ] [`../reference/framebind-android.md`](../reference/framebind-android.md): the plugin channel row (the wake message, and `nativePluginDeliver` running values).
- [ ] [`../guides/testing.md`](../guides/testing.md): §5 (the delivery's heap count in task 5b's shape), §8 (a value from a thread in a test: a joined thread or a `Barrier`, a counting hook that also sends on an `mpsc`, never a sleep; the pool's test seam), §12 (`PluginBridgeWakeTest`).
- [ ] [`../roadmap.md`](../roadmap.md): R-CORE-2's row (line 138 today) and section (lines 968 to 986 today): status "Built; the native comparison is open (R-DX-7, rule 17)", with the shape as built and the "Open choices" answered (a bounded pool of two for `spawn`, a long-lived worker for repeated work, `is_closed` as the worker's cancel signal, no async runtime). Lines 77, 100, 101 and 355 today (the polling pattern and "no supported way back") and the parity table rows at 407 and 471.
- [ ] [`../status.md`](../status.md): "Next, in order" item 1 (part C built, after part B's line), line 135's "core-thread channel work (O-I7)" (that point done), and an open item: part C's native comparison (task 8).
- [ ] [`../decisions.md`](../decisions.md): a new `D-PLUGIN-` entry with the next free number (grep `### D-PLUGIN-` first; part B took D-PLUGIN-11, so expect D-PLUGIN-12). It records the spec's decisions for C (§18: the wake through the plugin queue, option (a) of §6.2; the `ui_channel` and `spawn` shapes, the pool included) and this plan's decisions 2, 4, 5 and 12, each with its reason, the rejected options of spec §6.2 (a file descriptor on the looper; a `JavaVM` attach, against D-PLUGIN-04) and its cost. Add it to the index table. The "Open decisions" row at line 2133 today keeps only its `BlockingChannel` half (P1-D1).
- [ ] [`2026-11-11-mobile-review-backlog.md`](2026-11-11-mobile-review-backlog.md): O-I7's fourth point ("A designed channel from core threads to the UI thread (`JavaVM` attach and a wake)") is marked done by part C, with this plan's link, and with the note that it was done without an attach (D-PLUGIN-04).
- [ ] [`../flutter-parity.md`](../flutter-parity.md) rows "Async results" and "Background work" (303, 305 today) and lines 618 and 639. [`../parity-completion.md`](../parity-completion.md) lines 207, 366 and 367. [`../parity-triage.md`](../parity-triage.md) row 16 (MP-WAKE) and rows 99, 129 and 61 (lines 121, 327, 331, 430 today). Each changes only as far as part C changes the status: a capability stays "Partial" if other parts of it are missing.
- [ ] [`../specs/2026-11-16-frame-rate-hint.md`](../specs/2026-11-16-frame-rate-hint.md) line 132: the polling example's row says the pattern was replaced by `ui_channel` (R-CORE-2).
- [ ] **The spec**, as part B's task 6 left it (re-read first). §6 "As built" notes, and the lines that say otherwise corrected, each with a §19 row (code against spec, "this design follows the code"):
  - §6.2, "the wake is returned before the queue is read and the flag cleared then": returned after the queued messages, and cleared only when the wake itself is returned, never by taking another message (decision 2; the reason is `nativePluginWait`'s retry loop in `lib.rs`).
  - §6.2, "the Kotlin bridge itself is not changed" and §15.1's "C changes no Kotlin source": no Kotlin code changes, but one comment line in `PluginBridge.kt`'s `handle` is reworded in place and `NativeBridge.kt`'s KDoc names kind 4 (decision 4, task 6).
  - §6.3's `ui_channel` doc, "inside the current scope (as a plugin reply's callback does)": `lasting_owner()` and a call scope per run (decision 5).
  - §6.3's `spawn` doc, "False … when `SPAWN_QUEUE_CAPACITY` jobs already wait": false whenever nothing was queued, a disposed scope and a refused thread included (decisions 7 and 12), and the pool's details as built (one per `App`, made at the first job, the idle claim, the 30 s keep-alive, the thread name, jobs started in push order with no order promised between results, a panic in `work` re-raised by the delivery instead of `done`).
  - §6.3, the doc comments "not `lib.rs`": `lib.rs`'s two are reworded in place too (decision 16).
  - §6.3 and §6.6, "`App`'s new field and calls go into `app/plugins.rs`": the field and its creation stay in `app.rs`, and `Drop` gains one line there (decisions 11, 15).
  - §6.6 and §15.1's rule 18 row, "`plugin_native.rs` (537): `encode` to a submodule (C)": no move in C; part B's task 1b took the file off the baseline (decision 3).
  - §6.6, "`Host::new`'s one new line": two lines and `let mut` (decision 17).
  - §6.4, "a frame follows only if `on_value` changed what is drawn": a delivery that ran a callback asks for a frame, and `App::frame` draws only a change (task 3's `a_value_that_changes_nothing_draws_nothing`).
  - §6.1, `Host::next_deadline_ns` asks for "now" while plugin work waits: only while a surface draws.
  Its status line is the controller's.
- [ ] **Rule 17, the native comparison:** spec §15.2 classes R-CORE-2 as a framework feature, so part C needs one. It is a twin page where a worker thread hands a value to a `TextView` through `Handler.post`, against a gallery page where a worker hands a value through `ui_channel` to a text, measuring the time from the send to the frame that shows it, and frames and CPU at rest, release against release on the test phone. Neither page exists (the twin has Home and List only, review M16), and no release baseline exists. It waits for decision 17 and R-DX-7 part one (task 8). Until its results file exists, every document says "built, native comparison open", never "done". The iOS half of rule 17 comes with the iOS host (spec §15.2).
- [ ] This plan's "Execution notes". List the changed files.

**Done when:** every document above says what the code does, and no document still offers polling as the way back to the UI thread.

---

### Task 8: The native comparison (controller, device; waits for decision 17 and R-DX-7's release baselines; size: medium)

**Files:** a twin page in `benchmarks/android` (**Changed 2026-11-20, [D-TEST-09](../decisions.md#d-test-09):** this is a Compose page in `benchmarks/android-compose` now; the platform-views twin is frozen.), a gallery page or a line on an existing page, and a results file `benchmarks/results/android/<date of the run>-ui-channel.md`. Not planned in detail here. The gallery has no page that uses `ui_channel`, and the twin has no page of this kind, so both need a short design of their own once the maintainer answers decision 17 (spec §18). The measures are those of spec §15.2: the time from the send to the frame that shows the value, and frames and CPU at rest. Every input follows the focus check.

**Done when:** the results file exists and reads level with or ahead of native, or the maintainer accepts a recorded exception (AGENTS.md rule 17).

---

## Order and dependencies

Part B and part E are committed (`4921af62`), so nothing of part C waits on them any more.

```
Task 1a ─► Task 1b ─► Task 2 ─► Task 3 ─┬─► Task 4a ─► Task 4b ─────┐
Task 5a ────────────────────────────────┴─► Task 5b ────────────────┼─► Task 7
Task 6 ─────────────────────────────────────────────────────────────┘
                              Task 8 (device, after decision 17 and R-DX-7's baselines)
```

**Serial, because they share files.** Tasks 1a, 1b, 2, 3, 4a and 4b all edit `ui_channel.rs`, `ui_channel/inbox.rs` and `ui_channel/tests.rs`, and 1a, 2, 3 and 4b regenerate `docs/public-api/framebind-core.txt`: they run one after the other, in that order. Task 1b and task 2 build on task 1a's inbox; task 3's wake flag sits in the same lock as the close and the bounds; task 4a extends the close to the pool, and task 4b puts `spawn` on the pool and uses the wake hook in its tests. Task 5b needs `App::set_wake` (task 3) and the wake (task 5a). Task 7 comes last: it describes what the code tasks built, and its documents are shared with each other.

**Side by side, on disjoint files.** Three lines of work touch no file in common and may run at the same time:
- the core chain (tasks 1a to 4b): `crates/framebind-core/` only, plus `docs/public-api/framebind-core.txt` and, in task 1a, `scripts/size-baseline.txt`;
- task 5a: `crates/framebind-android/src/plugin_native.rs` and `plugin_native/tests.rs` only;
- task 6: three Kotlin files under `android/host/` only.
Task 5b may run beside tasks 4a and 4b (its files are `host.rs`, `host/init.rs`, `host/tests/ui_channel.rs` and `framebind-android/src/lib.rs`), once tasks 3 and 5a are done. Tasks 1a and 5b both set lines of `scripts/size-baseline.txt` (`app.rs`, `host.rs`); they cannot overlap anyway, since 5b follows 3, which follows 1a. Running tests side by side shares `target/`: a parallel build may force a rebuild mid-run (AGENTS.md "Common traps"), and the disk check comes before each build.

**What part C shares with part B, as committed.**
- `crates/framebind-android/src/plugin_native.rs` and `plugin_native/tests.rs`: part B moved the tests and added a heap test; task 5a adds the wake and its five tests.
- `crates/framebind-core/src/plugin.rs`: task 1a adds `Delivered` to the existing `pub(crate) use channel::{PluginUi, plugin_ui};` line, beside part B's `mod blocking;` and `pub use blocking::{BlockingChannel, CancelToken};`.
- `android/host/src/main/java/dev/framebind/host/plugin/PluginBridge.kt`: task 6 rewords one comment line in place (line 385), and the file stays at 543 lines.
- `android/host/src/test/java/dev/framebind/host/plugin/PluginBridgeFakes.kt`: used, not changed, by task 6.
- Documents: `host-contract.md` §12, §17 and §18, `architecture.md` §2, §12 and §14, `reference/framebind-core.md`, `reference/framebind-android.md`, `guides/testing.md` §8 and §12, `guides/extending.md`, `decisions.md` (part B took D-PLUGIN-11), `roadmap.md`, `status.md`, the backlog and the spec. Task 7 re-reads each file as part B left it.

C stays out of `bridge.rs` (764 lines, entry 764), `channel.rs`, `plugin/blocking.rs`, `plugin/bridge/blocking.rs` and `plugin/tests.rs`. Part E's files that part C also edits (`app.rs`, `host.rs`, `lib.rs` of `framebind-core`, `tests/public_api.rs`) are read as committed; nothing of part E is in flight.

**After part C.** Part D (the transport, a later plan) and part G (the app slice) use part C from plain worker threads (review I5). Part H's spec decides how `App::wipe_sensitive` drops and wipes values still queued in the inbox (spec §11.3, question 6). Part C leaves that to H.

## Execution notes

- **Where the work stands (2026-11-19):** tasks 1a, 1b, 2, 3, 4a, 4b, 5a, 5b and 6 are built and reviewed (ledger `.superpowers/sdd/2026-11-17-m25-c-ui-channel/progress.md`), and committed in `965552d3` with the guideline fixes that followed them. Task 7 is done (2026-11-19, a docs-only pass; no cargo or Gradle run). Task 8 is open.
- **The decision number.** The plan expected D-PLUGIN-12 for task 7's entry; the queue bounds of 2026-11-18 took it, so part C's entry is [D-PLUGIN-13](../decisions.md#d-plugin-13).
- **`impl Drop for UiInbox` (task 1a).** Not in the plan: `UiInbox`'s drop calls `close()`. `UiInbox` is an `Rc` and drops on the UI thread, but the shared inbox's last `Arc` can be released on a sender's thread (a sender upgraded its `Weak` while the runtime dropped); without the close, a later push could leave a value to drop on that thread. Kept by the review.
- **A sender closed from the start has id 0 (task 1b).** The plan names no id. Real ids start at 1, so 0 marks a sender with no receiver, and its `Debug` shows it.
- **The pool's `claims` count (task 4a).** Beside the idle count, the pool keeps a count of idle threads a push claimed that have not woken. A thread that wakes takes a claim if one is outstanding, or else uncounts itself, so spurious wakeups and a claimed thread waking second keep the counts right. The `park_workers` test seam (guideline 67) came with it.
- **A panic in `work` (task 4b, review I-2).** Decision 12 says the delivery re-raises it. As built it is dropped with its result, not re-raised, in three cases: the scope that owns `done` ended before its value ran, the app is being dropped, or the inbox is full (4,096 values) when `work` ends; only the first panic of a delivery is re-raised. The `spawn` doc and D-PLUGIN-13 state it. `done` runs as a call of the owner captured at `spawn` (task 4b fix round, review I-1), so what it makes to last outlives it.
- **`spawn` results and the inbox bound (task 4b).** Whether `spawn` results are exempt from the 4,096 bound was put to the maintainer on 2026-11-18, with "no" as the default; no answer is recorded, so decision 6 stands and the `spawn` doc states that a result is lost when the inbox is full as `work` ends (sweep row O-9, closed with this note).
- **The panic payload helper.** The guideline fixes after task 4b put every caught panic payload's drop through one helper, `framebind_text::unwind::drop_panic_payload`. It lives in `framebind-text`, not `framebind-core`, because the font reader's thread needs it and `framebind-text` cannot depend on the core.
- **The host split (after task 5b).** On the maintainer's word of 2026-11-18, `host.rs`'s inline test module (about 2,850 lines) moved to `host/tests.rs` and topic files under `host/tests/` as a pure move; `host.rs` is 1,238 lines with its code unchanged, and part C's host tests are `host/tests/ui_channel.rs`. The plan's "`host.rs` (4,093)" and its baseline entry no longer apply.
- **The inline-test move.** On the same day every inline `#[cfg(test)] mod tests { .. }` in the framework moved to its own file (AGENTS.md rule 18 as changed on 2026-11-18), `ui_channel`'s tests among them; `scripts/size-baseline.txt` is empty since.
- **The delivery's heap cost (task 5b, decision 14).** Measured on 2026-11-18 in `a_delivery_frees_one_box_per_value_and_nothing_else`: one UI-thread heap operation per value (the free of its box), pinned for 8 and for 3 values, and 0 for an empty delivery. Nothing beyond one box per value was found, so no further entry was needed. `steady_frames_with_a_live_channel_touch_no_heap` pins 0 over 120 invalidated frames.
- **A lost wake (task 5b, review m4).** When Java cannot make the one-byte `[4]` array, the wake is not owed again (re-owing it would spin the pump while the VM is out of memory); the values wait for the next frame or delivery. Documented, untested (it needs a real VM).
- **Task 7 (2026-11-19).** Done in the open-items sweep: architecture §2, §8, §12, §14; the host contract; both references; the testing, extending and agent-brief guides; the roadmap (R-CORE-2); `status.md`; D-PLUGIN-13 and the open-decisions row; the backlog's O-I7; the parity documents; the frame-rate spec's polling row; and the spec's §6 "As built" with its §19 rows. The new guide examples were not compiled ([`../README.md`](../README.md), "Guide examples compiled").
