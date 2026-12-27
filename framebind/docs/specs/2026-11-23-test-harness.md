# The public test harness (design)

**Date:** 2026-11-23 (written 2026-11-23 and 2026-11-24)
**Status:** approved 2026-11-24 (the maintainer: "all as recommended" to the eight questions of §11). Earlier: proposed. Task T1 of [`../plans/2026-11-22-code-quality-to-grade-a.md`](../plans/2026-11-22-code-quality-to-grade-a.md) (batch G13). The maintainer approves it before batch H1 (task T2) starts. Point E-12 of that plan is taken as answered: the harness is the `framebind-test` crate of roadmap R-DX-1, used as a dev-dependency, with the font `examples/widget-pack/tests/fixtures/` carries.
**Surfaces:** a new crate `crates/framebind-test`; `framebind-core` (three public items, §1.4); `examples/widget-pack` (one test); docs. No host, no Kotlin, no new third-party crate.
**Read first:** [`../../AGENTS.md`](../../AGENTS.md) rules 9, 11, 12, 22, 25, 39, 92 to 94, guidelines 64 to 69, naming rules 79 to 91; [`../guides/testing.md`](../guides/testing.md); the task E7 report `../../../.superpowers/sdd/2026-11-22-quality-e3-e6-e7.md` §3; [`./2026-11-22-per-app-context.md`](2026-11-22-per-app-context.md) (D-VIEW-11).

Paths are relative to `framebind/`. **(proposed)** marks a name that does not exist. Every other code name was read in the file named beside it on 2026-11-23 or 2026-11-24. Nothing in the workspace was built or run (other agents share `target/`); one scratch check was compiled outside the workspace (§5.2).

## Summary

`framebind-test` is a crate that app, widget and plugin authors add under `[dev-dependencies]`. Its main type `TestApp` (proposed) owns one `App`, a fake clock and a fixture font. It draws frames, settles with a bound, taps, drags and long-presses in dp, finds accessibility nodes by label and role, clicks them as a screen reader does, and checks rule 11 (`assert_steady`, `assert_at_rest`). An optional counting allocator gives exact heap counts. The crate uses `framebind-core` and `framebind-text` only. Core gains three public items: a value type `AppCounts` in a new `framebind_core::testing` module, which takes the place of `App`'s five test diagnostics and `pending_announcements` (criterion Api-1), and the long-press and double-tap times. No app binary grows: the crate is never a normal dependency.

## 1. Where it lives, its name and its edges

### 1.1 Recommendation: the crate `framebind-test`

- **Crate:** `crates/framebind-test`, Rust name `framebind_test`. Rule 10: the name derives from Framebind. It sits beside the other `framebind-*` crates because it is part of the framework's published set (R-DX-1, R-PKG-10's SDK).
- **Main type:** `TestApp`. Checked against the naming guide: an UpperCamelCase noun that reads without its doc (rule 83); the same `Test` prefix as `TestNative` (rule 89 keeps "native" for the platform side, and `TestApp` does not use it); no abbreviation (rule 81); no process id (rule 91). Its parameter bag is `TestAppConfig` (rule 83, `Spec`). It passes.
- **How it is used:** only as a dev-dependency. The crate carries the fixture font and test code; none of it reaches an app's `cdylib`, so app size and rule 11 in production are untouched, and no cargo feature exists.

### 1.2 Rejected

| Option | Why not |
| --- | --- |
| `framebind_core::testing::TestApp`, always compiled (the audit's proposal) | Puts a test type with a 35 KB font and a settle loop into core's public surface (guideline 39), and core cannot hold the counting allocator (rule 9: core forbids `unsafe`). The font would be linked into any binary that names the module. |
| The same module behind a cargo feature of core | A `Cargo.toml` feature on a framework crate; `cargo clippy --workspace --all-targets` unifies it on, so the checks see a surface the release does not have; E-12 chose no feature. |
| The harness inside `examples/widget-pack` or each crate's `test_support` | Not reachable by an outside app; that is today's "copy the helpers" (testing.md §2). |

### 1.3 Edges (rule 22)

`framebind-test` uses `framebind-core` (the `App`, events, `Scene`, `TextPainter`, `TestNative`) and `framebind-text` (`Font::from_bytes`; core re-exports `TextPainter` but not `Font`, `crates/framebind-core/src/lib.rs:98`). It also uses the workspace's `accesskit` and, if question 2 is yes, `accesskit_consumer` (both already locked in the workspace).

It does **not** use `framebind-widgets`, for two reasons. The finders read the accessibility tree, which core builds, so nothing in widgets is needed. And `framebind-widgets` must be able to take `framebind-test` as a dev-dependency: if the harness used widgets, a widgets test build would link two copies of `framebind-widgets` (the crate under test and the harness's dependency), whose types do not match.

The same rule decides who can use it. Cargo accepts a dev-dependency cycle, but a crate's unit tests in `src/` are a second build of that crate, and the harness links the normal build, so their types do not match. So the `src/` unit tests of `framebind-core`, `framebind-text`, `framebind-layout` and `framebind-render` cannot use the harness and keep their `test_support` modules (§6). Their integration tests under `tests/` (for example `crates/framebind-core/tests/surface/`) link the normal build and can. `framebind-widgets`, `framebind-gallery`, `framebind-android`, `plugins/demo/rust`, `examples/widget-pack` and every app can use it everywhere.

Rule 22's sentence gains (H1, docs step): "`framebind-test` uses core and text, and is only ever a dev-dependency; the `src/` unit tests of core, text, layout and render do not use it."

### 1.4 New public items in core (rule 25, D-VIEW-07)

The harness is built from core's public API. Read against `docs/public-api/framebind-core.txt` and `app.rs`, it needs these and nothing else:

| Item | Why | Exists |
| --- | --- | --- |
| `App::new`, `set_viewport`, `set_safe_area`, `frame`, `pointer`, `update`, `repaint_all`, `recycle_scene`, `next_deadline_ns`, `accessibility_tree`, `accessibility_action`, `set_accessibility_active`, `key_event`; `FrameOutput`; `TestNative::install_with` | drive the app | yes |
| **`framebind_core::testing::AppCounts`** (proposed): `#[non_exhaustive] #[derive(Clone, Copy, Debug, PartialEq, Eq)]` with public fields `measure_calls: u64`, `layout_passes: u64`, `live_elements: usize`, `layout_nodes: usize`, `live_reactive_nodes: usize`, `pending_announcements: usize`, and `pub fn of(app: &App) -> AppCounts` | `assert_steady` and the tests that read these counts; replaces six `App` methods (§4) | no |
| **`framebind_core::LONG_PRESS_MS: u32`** (proposed; today `pub(crate) const LONG_PRESS_MS: f32 = 500.0` in `gesture/recognizers.rs:9`) | `long_press` holds past it without copying the number (rule 20). Made public, it takes rule 86's type for ms, `u32`; the arena's one use (`gesture/arena.rs:392`) converts. Task N13 (reduced to public constants, wave 5, only if E-7 keeps it) does not reach it while it is private, so H1 makes this change | crate-private |
| **`framebind_core::DOUBLE_TAP_NS: i64`** (proposed; today `pub(crate)`, `recognizers.rs:12`, already `i64`) | `tap` waits past it after its last tap, so two harness taps on an element with a double-tap handler stay two taps (§3.3) | crate-private |

Node bounds need no new item: the tree's window node carries the scale (`accessibility.rs:247`) and the other nodes' bounds are in dp, and the harness knows the scale it set.

## 2. The fixture font

- **File:** `MPLUS1p-Latin.ttf`, M+ 1p Regular subset to Basic Latin, Latin-1 and general punctuation (`hb-subset --unicodes="20-7E,A0-FF,2010-2027,2030-205E"`), 35,016 bytes, sha256 `fafc4395…8b71`. Checked: the copies in `examples/widget-pack/tests/fixtures/` and `crates/framebind-text/tests/fixtures/` are byte-identical (`cmp`).
- **Licence:** SIL Open Font License 1.1, "Copyright 2016 The M+ Project Authors" (`OFL.txt`, 4,389 bytes). OFL 1.1 allows bundling with software; the licence text travels with the font.
- **How the crate gets it:** H1 copies the three files into `crates/framebind-test/fonts/` (`MPLUS1p-Latin.ttf`, `OFL.txt`, a `README.md` with the source, the subset command and the hash, as the widget-pack's README has). The crate reads it with `include_bytes!("../fonts/MPLUS1p-Latin.ttf")` from `src/font.rs`. The path stays inside the crate's folder, so `cargo package` includes it and the crate builds when published alone. A path into another crate's folder (`../../framebind-text/tests/fixtures/…`) is refused: `cargo package` leaves it out and the published crate does not build.
- **Exposed as:** `framebind_test::FIXTURE_FONT: &[u8]` (proposed) and `framebind_test::painter() -> TextPainter` (proposed), so a test that builds its own `App` still copies nothing.
- **Its limit:** Latin only. Text in other scripts shapes to missing glyphs. `TestAppConfig::painter` takes the author's own `TextPainter` for that.
- **Copies in the tree:** this is the third copy of one file. The widget-pack's copy goes when the last of its tests that loads it moves to the harness (not in H1). R-OSS-5's 26 files that load `website/public/pdf-fonts/MPLUS1p-Regular.ttf` (1,758,688 bytes, outside `framebind/`) are in core, widgets, the gallery and android; widgets and the gallery can then take the harness's `FIXTURE_FONT`, core cannot (§1.3). That is R-OSS-5's work, not H1's.

## 3. The surface

All positions are in dp (rule 87); the harness converts to px with the scale it set. All times come from the fake clock (guideline 66): `now_ns` starts at 0 and only the harness moves it. Every failure is a panic whose message names what was asked and what was found; the crate has no `unwrap` (guideline 45) and its `expect`s name the invariant. Panic messages print labels the test asked for and counts; they never print a node's value (a field's text), so a test log holds no field text (rule 7).

### 3.1 Making one

```rust
pub const FRAME_NS: i64 = 16_666_667;                 // one vsync at 60 Hz
pub const MAX_SETTLE_FRAMES: u32 = 600;               // 10 s of frames
pub struct TestAppConfig {                              // field bag, rule 14
    pub width_px: u32, pub height_px: u32, pub scale: f32,  // default 1080 × 2400 at 2.75
    pub safe_area: Edges,                             // default none
    pub painter: Option<TextPainter>,                 // default: the fixture font
}
impl TestApp {
    pub fn new<V: View>(root: impl FnOnce() -> V) -> TestApp;
    pub fn from_config<V: View>(config: TestAppConfig, root: impl FnOnce() -> V) -> TestApp;
}
```

Both build the `App`, set the viewport and safe area, and draw the first frame at `FRAME_NS`, so a finder works at once. They replace the app makers `app`, `app_at`, `app_with` (E7 §3.2). The default viewport is the gallery's phone (`gallery/src/tests.rs:26-29`): a real phone's size, about 393 × 873 dp.

### 3.2 Time and frames

| Signature | Does | Fails |
| --- | --- | --- |
| `fn frame(&mut self) -> bool` | Advances the clock by `FRAME_NS`, calls `App::frame`, keeps the scene if one was drawn; true when drawn | never |
| `fn frames(&mut self, n: u32)` | `frame` `n` times | never |
| `fn advance_ms(&mut self, ms: u32)` | Moves the clock without drawing (a timer then fires at the next frame) | never |
| `fn settle(&mut self) -> &Scene` | Frames until one says `wants_next == false` or none is drawn; returns the last scene (draws one with `repaint_all` when nothing changed), as `settle_app` in `gallery/src/tests.rs:153` | after `MAX_SETTLE_FRAMES`: "the app never went idle: frames still wanted after 600 frames (10 s)" |
| `fn settle_within(&mut self, max_frames: u32) -> &Scene` | `settle` with the caller's bound, for a long animation | as `settle`, naming the bound |
| `fn now_ns(&self) -> i64` | The clock | never |

### 3.3 Pointer input

| Signature | Does | Fails |
| --- | --- | --- |
| `fn tap(&mut self, find: &Finder)` | Finds one node (§3.4); if its last tap lifted less than `DOUBLE_TAP_NS` ago, first moves the clock past it; presses at the node's middle, holds `TAP_HOLD_MS` (30, as the gallery's tap), lifts; draws no frame. The tap's handler runs at the lift (`gesture/arena.rs:296-313`) | the finder's failures |
| `fn tap_at(&mut self, x_dp: f32, y_dp: f32)` | The same at a point | never |
| `fn double_tap(&mut self, find: &Finder)` | Two taps 100 ms apart at the node's middle; an element with a double-tap handler gets `on_double_tap_at` on the second (`arena.rs:303-304`) | the finder's failures |
| `fn drag(&mut self, from: (f32, f32), to: (f32, f32), steps: u32)` | Down, `steps` moves one `FRAME_NS` apart with a frame after each, up; a pan sees start, updates and end, as `Phone::drag` (`gallery/src/tests.rs:122`) | `steps == 0`: "a drag needs at least one step" |
| `fn long_press(&mut self, find: &Finder)` | Down, frames until the clock is `LONG_PRESS_MS` plus one frame past the press, up, then one frame. The long press is an arena timer started at the `Down` (`arena.rs:391-392`) and fired from the frame it falls due in, so frames must be drawn while it is held, as `widgets/src/tests/fields.rs:2118`'s helper does | the finder's failures |

These replace `tap` in its 11 shapes, `tap_at`, `drag`, `drag_to`, `long_press`, `touch` and `middle` (E7 §3.2). Raw events stay possible through `app_mut()`.

### 3.4 Finders and the accessibility tree

```rust
pub struct Finder { /* label: Option<String>, role: Option<accesskit::Role> */ }
impl Finder {
    pub fn label(label: &str) -> Finder;
    pub fn role(role: accesskit::Role) -> Finder;
    pub fn and_role(self, role: accesskit::Role) -> Finder;
}
pub struct FoundNode { pub id: accesskit::NodeId, pub role: accesskit::Role,
                       pub label: Option<String>, pub bounds_dp: Rect, pub disabled: bool }
impl FoundNode { pub fn middle(&self) -> (f32, f32); }

impl TestApp {
    pub fn tree(&mut self) -> &accesskit::TreeUpdate;
    pub fn node(&mut self, find: &Finder) -> FoundNode;      // exactly one
    pub fn nodes(&mut self, find: &Finder) -> Vec<FoundNode>; // any number
    pub fn shows(&mut self, find: &Finder) -> bool;
    pub fn value_of(&mut self, find: &Finder) -> Option<String>;
    pub fn accessibility_click(&mut self, find: &Finder);
    pub fn accessibility_action(&mut self, find: &Finder, action: accesskit::Action) -> bool;
}
```

- `tree` builds `App::accessibility_tree` once per drawn frame and keeps it until the next one. The tree is built from the last drawn frame; a test that changed state calls `frame` or `settle` first. Building hands the waiting announcements over (the doc of `App::accessibility_tree`, `app.rs:1077-1083`), as on a phone; the guide says so.
- `node` fails with "no node with label \"Save\" and role Button; 3 nodes have role Button: \"Cancel\", \"Open\", \"Delete\"" or "2 nodes with label \"Save\"; give a role to pick one". A role is `accesskit::Role`, the role the tree carries; the crate re-exports `accesskit` so an author needs no dev-dependency of their own.
- `accessibility_click` sends `Action::Click` through `App::accessibility_action` and fails with "the click on label \"Save\" was refused" when the app refuses it. `accessibility_action` returns the app's answer for the negative tests of guideline 69.
- With question 2 answered yes, `tree` also feeds each build to an `accesskit_consumer::Tree`, which panics on a malformed tree, as the adapter would (the `tree` helper of `widgets/src/tests.rs` does this today).

These replace `labelled`, `summary`, `node`, `shows`, `texts`, `menu_buttons`, `bounds`, `click` and the widget-pack's `nodes` (E7 §3.2).

### 3.5 The scene, state and rule 11

| Signature | Does | Fails |
| --- | --- | --- |
| `fn scene(&self) -> &Scene` | The last drawn scene | never (the first frame is drawn at creation) |
| `fn app(&self) -> &App`, `fn app_mut(&mut self) -> &mut App` | The `App`, for anything the harness lacks | never |
| `fn update<R>(&mut self, f: impl FnOnce() -> R) -> R` | `App::update` | as `App::update` |
| `fn counts(&self) -> AppCounts` | `AppCounts::of(app)` | never |
| `fn assert_at_rest(&mut self)` | The next frame is not drawn and `next_deadline_ns()` is `None` | "a frame is wanted at rest" / "a deadline is set at rest: N ns" |
| `fn assert_steady(&mut self)` | As the widget-pack's `assert_steady` (`examples/widget-pack/src/tests.rs:145`): two warm-up frames with `repaint_all`, then ten, each recycled; the scene's instance counts and capacities, and `AppCounts` (reactive nodes, measures, layout passes) do not change; no frame asks for a next one; then `assert_at_rest`. With the counting allocator installed (§5), each of the ten `App::frame` calls also counts 0 heap operations | names the first count that changed and the frame number |

### 3.6 Plugins: `TestNative`

`TestNative` stays in core (`plugin/testing.rs`), where plugin crates' tests already use it; the harness re-exports it as `framebind_test::TestNative`.

```rust
impl TestApp {
    pub fn install_native(&mut self, set_answers: impl FnOnce(&TestNative)) -> Arc<TestNative>;
}
```

It calls `TestNative::install_with(app, set_answers)`, so the calls held from the root's build are answered (the trap in AGENTS.md "Common traps"), then draws one frame so the answers are delivered. This is R-DX-1's `TestNative::install_answering` (BL P2): `install_with` already does it, so no new core item is needed.

### 3.7 Two apps on one thread (rule 92)

A `TestApp` owns its `App`, clock, last scene and last tree. The crate keeps no thread-local and no static except the heap counter's (§5), which counts a thread, not an app. Two `TestApp`s on one thread each read their own tree and drive their own app; `App` enters its own runtime for every call, so `app_local` values (D-VIEW-11) stay with their app. H1 has a test for it (§8).

## 4. `App`'s test diagnostics (rule 93, criterion Api-1)

The six public methods: `measure_calls`, `layout_passes`, `live_elements`, `layout_nodes`, `live_reactive_nodes` (`app.rs:1833-1883`, each "a diagnostic for tests") and `pending_announcements` (`app.rs:1119-1126`, "For tests that check…"). Also on `App`, already `#[cfg(test)] pub(crate)`: `kept_frame_room` (`:1862`) and `input_target` (`:2562`); they stay.

**Recommendation:** a value type in a public module of core named for tests, as `plugin::testing` holds `TestNative`:

```rust
// crates/framebind-core/src/testing.rs (proposed)
pub struct AppCounts { pub measure_calls: u64, /* … the six counts … */ }
impl AppCounts { pub fn of(app: &App) -> AppCounts; }
```

`AppCounts::of` reads the same fields through `pub(crate)` accessors on `App` that take the methods' place. `App` keeps no method that exists only for tests (rule 93); Api-1's grep (`app.rs`, `app/*.rs`) prints nothing, because the type sits in `src/testing.rs`, outside `app/`. A snapshot is `Copy` and compares with `==`, so taking one inside a test's loop allocates nothing. `framebind_test::TestApp::counts` wraps it, and core's own tests reach it directly (they cannot use the harness, §1.3). It is always compiled; an app that does not name it does not link it.

| Option | Trade-off | Verdict |
| --- | --- | --- |
| `AppCounts` in `framebind_core::testing` | one small public type, documented as for tests, with a precedent (`TestNative`); the counts stay exact and cheap | **recommended** |
| `#[doc(hidden)] pub` methods on `App`, or a hidden trait implemented for `App` | still methods of a public type (rule 93's letter), still in `docs/public-api/framebind-core.txt`, invisible in the docs an author reads | rejected |
| A `#[doc(hidden)] pub mod` of free functions | the same exposure with no doc; the pattern Rust crates keep for macro support | rejected |
| A cargo feature on core (`testing`) that gates the methods | a `Cargo.toml` feature; workspace checks unify it on; E-12 chose no feature | rejected |
| Drop the counts; the harness infers steadiness from the scene alone | loses the check that no reactive node is made and nothing is measured again, which is what rule 11's step-pinning method rests on (testing.md §5) | rejected |

Callers today (`command grep -rlE '\.(name)\('` for the six names): 29 files in `framebind/` (core 13, widgets 11, gallery 3, android 1, widget-pack 1) and one in `../mobile/crates/memento-app/src/tests.rs`. H1 adds `AppCounts` beside the methods (additive); H3 moves every caller and removes the methods (breaking, with a `CHANGELOG.md` entry and a `D-API` entry).

## 5. Heap counting for app authors

### 5.1 Recommendation: yes, an opt-in counting allocator

```rust
// in the author's test crate root, or `#[cfg(test)]` in their lib.rs:
#[global_allocator]
static HEAP: framebind_test::heap::CountingAllocator = framebind_test::heap::CountingAllocator;

// in a test:
let (drawn, ops) = framebind_test::heap::count(|| app.frame(now));
```

- `CountingAllocator` (proposed) wraps `System` and counts alloc, zeroed alloc, realloc and free of the **calling thread** while it counts, as `framebind-render/src/alloc_count.rs` does: a const-initialised `thread_local!` `Cell<Option<u64>>` with no destructor, read with `try_with`. Per-thread counting keeps parallel tests apart with no lock, and the UI thread is the thread rule 11 is about.
- `heap::count(f) -> (R, u64)` (proposed) returns `f`'s value and the count. `heap::is_installed() -> bool` (proposed) reads a static flag the allocator sets on its first call; `count` panics with "framebind_test::heap::CountingAllocator is not this test binary's global allocator" when it is not set, so a test cannot pass by measuring nothing (guideline 65).
- Not a macro: the two lines say plainly that a process-wide choice is made.

### 5.2 How the counts stay exact

- Inside `assert_steady`'s measured closure the harness calls `App::frame(now)` and nothing else. The clock step, `repaint_all`, the comparison of counts, `recycle_scene` and every assertion message run outside it. The closure returns the `FrameOutput` by move. So a measured count is the app's own, and a frame that allocates nothing reads 0.
- The harness's own tests pin it: a frame with nothing to do counts 0; a canvas paint callback that pushes to a `Vec` counts at least 1 (§8, H1.5).
- Work on other threads (a `spawn` job) is not counted, as rule 11 counts the UI thread.
- Checked in a scratch crate outside the workspace (rustc 1.100.0): a crate with `#![forbid(unsafe_code)]` compiles and runs with `#[global_allocator] static G: other_crate::Counting = …`. So crates that forbid `unsafe` (the widget-pack, an app's UI crate) can install it.

### 5.3 Limits

- **`app!` installs `ZeroOnFree` as the global allocator** (`framebind-android/src/app_config.rs:340`), and a binary holds one. The counter therefore goes in the test binary of the app's UI crate (an `rlib`), not in the `cdylib` with the `app!` line, as the gallery (`framebind-gallery`) and its Android shell (`framebind-gallery-android`) are split. The guide says so.
- `framebind-test` holds `unsafe` (the `GlobalAlloc` impl). Rule 9's list gains it (question 1). The crate is `#![deny(unsafe_code)]` with one `#[expect(unsafe_code, reason = "…")]` on the `heap` module; each block has its `// SAFETY:` comment, as `alloc_count.rs` has.
- The two crate-internal counters stay: `framebind-android`'s `heap` counts marked UI and render threads of the real host, and `framebind-render`'s `alloc_count` serves its own tests (neither crate can use the harness for its own tests' allocator without a second global allocator in the binary).

### 5.4 Rejected

| Option | Why not |
| --- | --- |
| No counter; step-pinning only | Step-pinning proves no node, measure or layout is added, not that nothing allocates; a `format!` in a paint callback passes it. Authors of widgets need the exact count that the framework's own host tests have. |
| Marked threads (the `framebind-android` form) | Needs a global lock (`heap::exclusive`) so tests run one at a time; an app's UI and render are one thread in a `TestApp`. |

## 6. Where each helper family goes

From the note at the plan's line 991 and E7 §3.2. Under the scope rule (T5 to T7 dropped) nothing moves for its own sake: a new or changed test uses the place below, and an old copy goes when its file is next changed. "Harness" applies to tests that can use it (§1.3); the `src/` unit tests of core and text put the same family in their crate's own `test_support`.

| Family | Goes to | Note |
| --- | --- | --- |
| `painter`, `const FONT` (28 files) | the harness (`painter`, `FIXTURE_FONT`); in core and text, their `test_support` | core's own copies wait for R-OSS-5 |
| `tap` (11 shapes), `tap_at`, `drag`, `drag_to`, `long_press`, `touch`, `middle` | the harness | `framebind-android`'s host-level `tap`, `touch` and `settle` on `Host` stay in its `test_support` |
| `settle` (bounded), `frame`, `frames` | the harness | `swipe/tests.rs`'s `settle(&mut Swipe)` and `text/src/fallback/tests.rs`'s `settle` mean other things and stay in their files |
| `click`, `act`, finders (`labelled`, `summary`, `node`, `shows`, `texts`, `menu_buttons`, `bounds`, `announced`, `scroller`) | the harness | `android/src/accessibility/tests.rs`'s `click` builds an adapter request and stays |
| `assert_steady`, "at rest" | the harness | |
| `app`, `app_at`, `app_with` | the harness (`TestApp::new`, `from_config`) | fixtures with extra state stay per file |
| `tap_app`, `tap_button` | core's `test_support` | core-only fixtures |
| `sized`, `placed`, `lin`, `batch`, `colors`, `filled` | core's `test_support` (rule 94) | |
| `label`, `caret_x`, `dimmed`, `focused`, `write_focus`, `on_text`, `tap_eye` | a new `framebind-widgets/src/test_support.rs` (rule 94) | widgets has none today; its `src/tests.rs` top is copied from |
| `Bomb` | each crate's own (core, android) | crate-internal |
| The 27 per-file fixtures (`Fixture`, `Phone`, `Rig`, `Harness`) | stay in their file | each becomes a `TestApp` plus its own fields when its file is next changed; `Phone` keeps `open(page)`, `tonal`, `quads` (scene colour finders) |

**The gallery's `PROBE` thread-locals** (`lib.rs:116-126`, `list.rs:41-47`, `fields.rs:73-79`, all `#[cfg(test)]`, 16 uses in the gallery's tests) do not all go. Finders replace the reads of what the tree shows (the page shown, a field's echo line) when those tests are next changed. The rest read or write state the tree does not show (`home_offset`, `ListState::items` written by a test, the navigator's depth) and keep the probe. Rule 92 binds `framebind-widgets`, not the gallery, and each gallery test builds one gallery on its own test thread, so the "two apps on one thread" trap does not reach them today. If a gallery test ever builds two, the probe moves to `app_local`.

## 7. The guides after H1 (outline)

`docs/guides/testing.md`:
- §2 "Where tests live": the table drops "Helpers to reuse or copy". A new first paragraph: an app, widget or plugin crate adds `framebind-test` under `[dev-dependencies]`, and copies nothing. The font paragraph and its `painter` sample go; one line says the harness carries a Latin font and how to pass another.
- §3 "The basic shape of a test": the sample becomes `TestApp::new(..)`, `settle`, `tap(&Finder::label("Save"))`, `node(..)`. `settle` is the harness's; the copied loop goes. Raw `App` calls stay as one short subsection for what the harness lacks.
- §4: the contract table's lines name `node`, `nodes`, `accessibility_click` and `assert_steady`.
- §5: "At rest" and "step-pinning" name `assert_at_rest` and `assert_steady`; "the exact count" gains the two-line allocator for app authors, the `rlib`/`cdylib` split, and keeps the framework's host counter as the framework's own.
- §6, §7, §8: `advance_ms` and frames for timers; finders and `tree` (with the announcement handover); `install_native`.
- A short note: core, text, layout and render tests cannot use the harness (§1.3).

`docs/guides/app-agent-brief.md`:
- Rule 1's check names `assert_steady` and `assert_at_rest` from `framebind-test`.
- Rule 9 ("Tests first"): tests use `framebind-test`; no helper is copied from the framework.
- The traps table line on `TestNative` (line 277, which still says to `take` and reply by hand) becomes `install_native`.
- The verify lines and the setup section add the dev-dependency line.

`docs/reference/framebind-core.md` gains `testing::AppCounts` and `LONG_PRESS_MS`; a new `docs/reference/framebind-test.md` lists the harness by topic.

## 8. Build order

H1 is wave 6 (task T2, L), after this spec's approval and wave 5's renames. H3 is wave 7 (task T3, M, runs alone). Each step writes its tests first (rule 6) and records the break that proves each (guideline 65).

| Step | Work | Tests, and the break that must make each fail |
| --- | --- | --- |
| H1.1 (S) | Root `Cargo.toml` member; `crates/framebind-test/` with `Cargo.toml`, `fonts/` (three files), `src/lib.rs` (`#![warn(missing_docs)]`, `#![deny(unsafe_code)]`), `src/font.rs`; `TestApp::new`, `from_config`, `frame`, `frames`, `advance_ms`, `settle`, `settle_within`, `scene`, `update` | the first frame is drawn at creation (break: skip it); `settle` returns once a frame wants none (break: ignore `wants_next`, the bound trips); `settle` panics on an app whose ticker runs for ever, with the message (break: remove the idle assertion) |
| H1.2 (S) | `Finder`, `FoundNode`, `tree`, `node`, `nodes`, `shows`, `value_of`, `accessibility_click`, `accessibility_action` | a finder that matches nothing, and one that matches two, panic with the messages of §3.4 (break: return the first match); the click runs a button's handler (break: send `Focus`); a refused click on a disabled button panics (break: ignore the bool); the tree is rebuilt after a frame (break: keep the first) |
| H1.3 (S) | `tap`, `tap_at`, `double_tap`, `drag`, `long_press`; core: `LONG_PRESS_MS` (as `u32`) and `DOUBLE_TAP_NS` public | a tap on a button found by label runs its handler (break: skip the scale, the tap lands elsewhere); two `tap`s on an element with a double-tap handler run `on_tap` twice and no double tap (break: skip the wait past `DOUBLE_TAP_NS`); `double_tap` runs the double-tap handler; a press of 499 ms is not a long press and one of 500 ms is (the type change keeps the boundary); `drag` gives one pan start, updates and one end (break: no moves); `long_press` runs `on_long_press` and not `on_tap` (break: hold for 400 ms) |
| H1.4 (M) | core: `testing.rs` with `AppCounts` (additive; the `App` methods stay until H3); `counts`, `assert_steady`, `assert_at_rest`; `install_native`; two `TestApp`s on one thread | `assert_steady` fails on a root that makes a signal per frame (break: drop the reactive-node check), and on one whose frame wants a next one; `assert_at_rest` fails while a timer waits (break: skip `next_deadline_ns`); `install_native` answers a call made during the root's build (break: `install`); two apps on one thread: a tap on one changes only its own tree |
| H1.5 (S) | `heap` module: `CountingAllocator`, `count`, `is_installed`; `assert_steady` uses it when installed | in `crates/framebind-test/tests/heap.rs` (its own binary, allocator installed): a `Vec::with_capacity(1)` counts 1 (break: no bump in `alloc`); a steady frame counts 0; a canvas callback that grows a `Vec` makes `assert_steady` fail (break: skip the count); `count` panics in a binary without the allocator (a second test file, `tests/heap_missing.rs`) |
| H1.6 (S) | `examples/widget-pack`: dev-dependency and one test on the harness; `crates/framebind-test/tests/public_api.rs` and `docs/public-api/framebind-test.txt`; core's list regenerated; `CHANGELOG.md` "Added, not breaking"; docs of §7; AGENTS.md rules 9, 12, 22 and the map; `docs/architecture.md` §15 | the widget-pack test fails when its widget's label is removed; the framework checks, and `cargo package -p framebind-test --list` shows `fonts/` (no publish) |
| H3.1 (M) | Every caller of the six methods moves to `AppCounts::of` (or `TestApp::counts` where a file already uses the harness): core 13 files, widgets 11, gallery 3, android 1, widget-pack 1, `../mobile/crates/memento-app/src/tests.rs` 1 | the same test names pass with unchanged assertions (a pure move per crate) |
| H3.2 (S) | Remove the six methods from `App`; Api-1's grep prints nothing; regenerate the core list; `CHANGELOG.md` with the migration (`app.live_elements()` → `AppCounts::of(&app).live_elements`); a `D-API` entry; `../mobile/` compiles | the framework checks |

Exact `Cargo.toml` lines for H1 (the build adds them; this spec changes no `Cargo.toml`):

```toml
# framebind/Cargo.toml, [workspace] members, after "crates/framebind-render":
    # Test harness for app, widget and plugin crates; only ever a dev-dependency.
    "crates/framebind-test",

# framebind/crates/framebind-test/Cargo.toml:
[package]
name = "framebind-test"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true
license.workspace = true

[dependencies]
framebind-core = { path = "../framebind-core", version = "0.1.0" }
framebind-text = { path = "../framebind-text", version = "0.1.0" }
accesskit.workspace = true
# Only if question 2 is yes:
accesskit_consumer.workspace = true

[lints]
workspace = true

# framebind/examples/widget-pack/Cargo.toml, [dev-dependencies]:
framebind-test = { path = "../../crates/framebind-test" }
```

**Risks.**
- A `src/` unit test of core, text, layout or render that uses `framebind-test` links a second copy of its crate and fails with mismatched types (their integration tests under `tests/` can use it). The rule 22 line and the guide's note say so; a reviewer checks it.
- Building the tree in a finder hands announcements over earlier than a test that never built it; a test of announcements reads `counts().pending_announcements` before any finder.
- 600 frames is short for a long animation; `settle_within` covers it, and the message names the bound.
- A Latin-only font hides shaping bugs in other scripts; tests of other scripts pass their own painter.
- The crate becomes public API under R-PKG-6 once published; its names are reviewed against rules 79 to 91 in H1 like any public name.
- H1 depends on wave 5's renames (N tasks); a rename landing after H1 changes harness code too.

## 9. T1's constraints

- **Additive public API:** H1 adds `framebind-test` and three core items and removes nothing. Removing `App`'s six methods is H3, task T3's planned break.
- **No new dependency:** no new crate enters the lockfile. `accesskit` and `accesskit_consumer` are locked already; question 2 asks only whether `accesskit_consumer` turns from a dev-dependency of three crates into a normal dependency of a test crate.
- **Rule 11 counts stay exact:** §5.2.
- **The guide is rewritten around it:** §7.
- **The future iOS host needs nothing from it:** the harness drives `App` and `TestNative`, both host-free; it calls no host and names no platform (rule 23).

## 10. What was checked, and the inventory against the tree

Checked in the tree (2026-11-23 and 2026-11-24, `command grep`, `ls`, `cmp`, reading): AGENTS.md rules named above; plan task T1, the note at its line ~991, Test-1, Api-1, E-12; roadmap R-DX-1, R-OSS-5, R-PKG-10; testing.md §1 to §8; app-agent-brief.md's test lines; `plugin/testing.rs` (`TestNative`); `app.rs` (the diagnostics, `accessibility_tree`, `accessibility_action`); `gallery/src/tests.rs:1-200`; the gallery's `PROBE`s; `examples/widget-pack/src/tests.rs` helper list and `Cargo.toml`; both fixture folders; `alloc_count.rs`; `framebind-android/src/test_support.rs:360-400`; `app_config.rs:325-345` (`app!`'s allocator); `gesture/recognizers.rs` constants; core's `lib.rs` re-exports and `docs/public-api/framebind-core.txt`; root `Cargo.toml`.

Not checked: the contents of most test files beyond their helper names; whether every one of the 29 diagnostic callers can use `AppCounts` with no other change; `cargo package` on a new crate (no build was run); that `accesskit_consumer` builds as a normal dependency outside a test profile.

The E7 inventory against the tree:
- **Matches:** `painter` in 26 files (core 16, widgets 7, gallery, text, widget-pack 1 each); 28 `const FONT: &[u8]`, 26 of them on the website font and the other two (widget-pack, `plugins/demo`) on the Latin subset; 6 free `tap`s; 3 `assert_steady`s; 2 `middle`s.
- **Moved since:** the scan counted 157 test files; the same pattern (`tests.rs`, `tests/`, `test_support*`, `test_access.rs`) finds 174 now, with files added in `2f6922c5` and `688a4c7f` and in the working tree (for example `reactive/runtime/tests/app_local.rs`, `widgets/src/tests/builtins/two_apps.rs`, `render/src/reference/tests/*`). Their helpers are not in the inventory. Line numbers moved by a few lines: `pending_announcements` is at `app.rs:1119-1126` (inventory: 1109-1116), the five diagnostics at `1833-1883` (1825-1873), the gallery's `settle` at `tests.rs:105` with the loop in `settle_app:153` (102), `assert_steady` at `builtins.rs:28` (27).
- **Moved since (continued):** `framebind-render/src/test_support.rs` (59 lines: `rect`, `line`, shader-source helpers) was added in `2f6922c5`, after the scan, so its list of shared test modules lacks it. `fn frames(` is defined 8 times now (the inventory lists 5 `frames(n)`), and `fn tap(`, free or method, 16 times (the inventory lists 15 copies).
- **Not said in the inventory:** the `plugins/demo/rust/src/tests.rs:10` font is the Latin subset from `framebind-text/tests/fixtures/`, a path outside its crate, which the inventory lists without saying so; it has R-OSS-5's problem for a published plugin crate. I found no row of the inventory that is wrong against the tree.
- **Out of date outside the inventory:** R-DX-1's `TestNative::install_answering` (BL P2) already exists as `TestNative::install_with` (`plugin/testing.rs`); `docs/roadmap.md` R-DX-1 and app-agent-brief.md line 277 gave the old form or the workaround; both name `install_with` since 2026-11-24, and §7's change of line 277 to `install_native` still applies in H1.
- **Checked for the finders:** `accessibility::build` (`accessibility.rs:165`) starts a fresh node list from the window node on every call, and `App::accessibility_tree` returns it whole, so one build holds every shown node; `node` and `nodes` read one build.

## 11. Questions for the maintainer

1. **Rule 9 and `unsafe` in `framebind-test`.** The counting allocator needs one `unsafe impl GlobalAlloc`. Recommendation: allow it in `framebind-test`'s `heap` module only (`#![deny(unsafe_code)]` with one `#[expect]`), and add the crate to rule 9's list.
2. **`accesskit_consumer` as a normal dependency of `framebind-test`.** It is in the lockfile as a dev-dependency of core, widgets and the gallery. Recommendation: yes, so every harness tree is checked as the adapter takes it; without it, `tree` does not check well-formedness.
3. **`AppCounts` in a new public `framebind_core::testing` module** for the six counts (§4). Recommendation: yes; H1 adds it, H3 removes the `App` methods.
4. **`LONG_PRESS_MS` (as `u32`) and `DOUBLE_TAP_NS` public in core.** Task N13 (wave 5, reduced to public constants and only if point E-7 keeps it) does not touch `LONG_PRESS_MS` while it is private, so H1 changes its type from `f32` when it makes it public. Recommendation: yes to both, in H1.
5. **`TestNative` stays at `framebind_core::plugin::TestNative`**, re-exported by `framebind-test`. Recommendation: yes; moving it is a breaking change with no gain.
6. **Default viewport:** 1080 × 2400 px at 2.75, the gallery's phone. Recommendation: yes; `TestAppConfig` changes it.
7. **Rule text in H1:** rule 22 gains the `framebind-test` line, rule 12 counts six crates with `missing_docs` and a public-API list, rule 9 per question 1. Recommendation: approve with this spec.
8. **How much moves in H1.** The plan asks for one widget-pack test; R-DX-1's "done when" asks for the widget-pack and the demo plugin. Recommendation: one test in H1; the rest move when each file is next changed (the scope rule), and R-DX-1 is marked done then.
