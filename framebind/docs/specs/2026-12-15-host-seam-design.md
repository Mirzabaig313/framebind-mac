# The host seam: a front end that is not `App` on Framebind's desktop hosts (design)

- **Date:** 2026-12-15.
- **Status:** Draft for the maintainer. Design only: no code, no build. It is task G3 of [the gpui-kit spec](2026-12-15-gpui-kit-design.md) (called "the kit spec" below).
- **Decision it serves:** [D-SCOPE-30](../decisions.md#d-scope-30): desktop apps use gpui-kit's components with Framebind's hosts underneath, and gpui-kit is supported and not bundled. This repository holds the seam only. The seam names no `gpui` type and adds no dependency.
- **Reads with:** [`AGENTS.md`](../../AGENTS.md) (rules 7 to 12, guidelines 22 to 42), [`host-contract.md`](../host-contract.md) (HC below), [the desktop host spec](2026-12-11-windows-linux-hosts-design.md) and [its plan](../plans/2026-12-11-windows-linux-hosts.md).

**What was read.** The host crates and the Swift shell at commit `ea0518cb`; `HEAD` moved to `8f0c082a` during the work and changes none of them. A line number below is of that commit. The host contract, the plan, `architecture.md` and the kit spec were read from the working tree. "(tree)" marks code that is in the working tree and not committed: the Windows crate's decoders, the Mac shell's input, the Apple wake hook. A fact about `gpui` is the kit spec's, with its section, or is marked "not checked". Nothing was compiled.

Short names: `host/mod.rs` is `crates/framebind-host/src/host/mod.rs`; `driver/mod.rs` is `crates/framebind-host/src/driver/mod.rs`; `client.rs` and `frames/mod.rs` are in `crates/framebind-linux/src/wayland/` (`wayland/frames/` for the second).

## 1. What stands in the way today

| Place | What is tied to `App` or to one window | Read at |
| --- | --- | --- |
| `HostCore` | Holds `pub app: App` and calls 46 different methods of it and its text painter (grep); builds the `TextPainter` and the plugin queue for it | `host/mod.rs:175`, `:248`, `:300` to `:330` |
| `SurfaceSlot` | `release`, `create` and `change` take `&mut HostCore`. They call only `detach`, `attach`, `resize` and `renderer_config` | `surface/mod.rs:67` to `:110` |
| `AppConfig` | Its root is `Box<dyn FnOnce(TextPainter) -> App>` | `app_config/mod.rs:55` |
| `run` | Takes `fn() -> AppConfig`; the allocator check reads that config | `run/mod.rs:64`, `app_config/mod.rs:489`, `:521` |
| `Driver` | Holds a `HostCore`. It makes no OS call, and it lives in the Linux crate | `driver/mod.rs:49` |
| `State` (Wayland) | Per-window fields (`driver`, `window`, `frames`, `ticks`, `pending`) and per-process fields (`descriptors`, `display`, `check`) in one struct, for one window | `client.rs:103` to `:118` |
| `Dispatch` | Every object's user data is `()`, so an event does not say which window it is for | `client.rs:436` to `:555` |
| The wake | The loop calls `Driver::wake`, which runs `HostCore::deliver_plugin` and nothing else. A true answer means "something ran", and asks for a frame | `driver/mod.rs:172`, `host/mod.rs:401` |
| Accessibility and dead keys | `AccessibilitySync` and `AccentHold` take `&mut App` | `host/mod.rs:107`, `:149` |
| Apple's C functions | Not generic, and the handle table casts each address to one type, `AppleHost` | `framebind-apple/src/ffi/mod.rs:136` |
| `FramePacket` | Takes Framebind's `Scene` and `TextureUpload`s. Both are public and hold nothing of `App`'s | `framebind-render/src/backend/mod.rs:394` |

**What is neutral as it is:** `RenderThread`, `VsyncArm`, `ClipPolicy`, `guard_callback`, `viewport_from_window`, `WakeLatch`, the page lock, the panic hook and `ZeroOnFree` name no `App`.

**What the existing tests fix.** The tests of the host, Android, Apple and Linux crates use a core's app as an `App` at least 151 times (`core.app`, `app()`, `app_mut()` on a receiver named `core`; counted in the working tree), write `HostCore` with no type argument, and read `core.sent`, `core.frame_due` and `core.halves`. One calls `NoAccessibility.trees_built()` on the bare value (`host/tests/mod.rs:110`), which stops compiling if `AccessibilitySync` gains a type parameter with a blanket impl. So `app` stays an `App` in the default type, and the two adapter traits stay as they are.

## 2. The shape

### 2.1 The options

- **A. One trait under the core.** `HostCore<F: FrontEnd = App>`. The core drives a `FrontEnd`; `App` is the first implementation. The shells drive the core, as today.
- **B. A second core beside `HostCore`.** A new core for other front ends over `RenderThread`, `ClipPolicy` and the rest. The shells drive a trait that both cores implement.
- **C. The other front end inside an `App`,** as one element that covers the window. Dropped early: text input, accessibility and secrecy go through core's element tree and its edit buffers, so `framebind-core` gains the seam in place of the host, and a canvas paint callback may only read (`AGENTS.md`, Common traps).

### 2.2 Compared

| | A: one trait under the core | B: a second core |
| --- | --- | --- |
| **Existing code changed** | The `impl` headers of `HostCore` (5 files), about a dozen lines that reach the text painter, the plugin queue's field and the three places that close or hand it out, the signatures of `SurfaceSlot` and `FrameSource::ask`. Bodies that call `self.app.pointer(..)` keep their text, since the trait uses `App`'s names | `HostCore` is not touched. Android's `Host` and `AppleHost` are not touched |
| **Code written twice** | None | `touch` with its filter and clock rule, `hover`, `back`, `config`, `insets`, `foreground`, `background.rs`, `attach`, `detach`, `resize`, `next_deadline_ns`: about 330 lines (counted by reading) |
| **What the shells need** | A type parameter on `Driver` and `State` | The same, and a trait over both cores with about 30 methods. So B has two new traits: that one, and the one its own core drives |
| **A frame's cost** | `App`: none, the calls stay direct. Another front end: about 10 virtual calls a frame, no heap operation | The same |
| **Security duties** | One copy of the input checks, the background sequence and the purge, so a fix reaches both front ends | Two copies. A fix to one can miss the other (rule 20) |
| **The next Linux and Windows tasks** | No effect while they call the core and not `core.app` (section 6) | Each new core method is written twice |
| **Risk to the phones** | Android and Apple compile the changed file. Their tests and the compiler cover it | None |

### 2.3 The choice: A

The duties decide it. The checks of hostile input and the order of mask, wipe and purge are the reason Framebind sits under the kit at all, and B keeps two copies of them.

**The strongest argument against A:** it edits the one file that every phone host runs, for a front end that lives outside this repository and that no test here can prove right. B costs the phones nothing. The answer is the order of work: the trait is built after 0.1.0 ships (question 1), its first step changes no behaviour, and the tests of section 8 pass unedited. Only the small changes of section 6 come before.

### 2.4 Six rules the shape rests on

1. **The trait is object-safe.** Apple's C functions cannot be generic, so another front end is a `Box<dyn FrontEnd>`. Two types of core exist in a build: `HostCore<App>` and `HostCore<Box<dyn FrontEnd>>`. `Box<T>` implements the trait by passing on every method, those with a default body too; a default left there hides the inner answer, as `FrameBackend`'s doc says of its own (`frames/mod.rs:120`).
2. **A method that shares a name with `App`'s takes the same receiver** (`&self` or `&mut self`). With equal receivers Rust picks `App`'s own method, so existing calls keep their meaning.
3. **The front end never calls the host from inside a call.** The host holds `&mut` to it. The front end queues requests, and the host drains them after the call returns, as `take_requests` does today.
4. **One way to start.** `AppConfig` gains a second kind of root, so `run`, the three `app!` macros, the allocator check, the renderer config and the page colours serve both. The cost: the choice is made at run time, so a desktop binary links both kinds of core, and an app with another front end carries `App`'s code. The size is not measured.
5. **`new` and `with_shell_plugins` stay on `HostCore<App>` alone.** Rust does not use a type parameter's default to work out an expression such as `HostCore::new(..)`. With the name on one `impl` only, the type follows from it, and the tests keep their lines.
6. **The plugin queue becomes optional.** It is built from the app's `PluginBridge` (`host/mod.rs:301`), and no code outside `framebind-core` can make a bridge (its `new` is `pub(crate)`), so a core with no `App` has none. `HostCore` gains `close_plugins`, which closes the queue and the halves where they exist. `Drop` and `Driver::close` call it, in place of `plugin_native().close()` (`driver/mod.rs:203`), so one close path serves any front end. `plugin_native` stays on `HostCore<App>`.

```rust
impl AppConfig {
    /// An app whose window is drawn by `make`'s front end and not by an `App`.
    pub fn front_end(make: impl FnOnce(FrontEndStart) -> Box<dyn FrontEnd> + 'static) -> AppConfig;
}

/// What the host hands a front end at start, once, on the UI thread.
#[non_exhaustive]
pub struct FrontEndStart {
    /// The system's fonts, as the host found them.
    pub fonts: FontCollection,
}
```

A shell branches once, where it builds the core (`client.rs:250` on Linux): `HostCore<App>` from an app root, `HostCore<Box<dyn FrontEnd>>` from the other. No `TextPainter` and no plugin queue is made for the second. Plugin halves and a lab root on such a config are refused with one fixed log line each. Android and the iPhone refuse the config whole (`render_error=FrontEndUnsupported`), since phones keep Framebind's own components.

## 3. The contract

### 3.1 The trait

A sketch. Names follow `App`'s where the meaning is the same.

```rust
/// What a host draws and feeds in one window. UI thread only.
pub trait FrontEnd {
    // No default body: leaving one out does not compile.
    fn duties(&self) -> Duties;                              // section 4
    fn set_viewport(&mut self, width_px: u32, height_px: u32, scale: f32);
    fn frame(&mut self, now_ns: i64) -> Option<FrameOutput>; // core's struct: scene, clear, wants_next
    fn take_uploads(&mut self) -> Vec<TextureUpload>;
    fn textures_lost(&mut self);                             // send every texture and the scene again
    fn set_wake(&mut self, wake: Arc<dyn Fn() + Send + Sync>);
    fn deliver(&mut self) -> bool;                           // true: a frame is wanted
    fn pointer(&mut self, event: PointerEvent) -> bool;
    fn key_event(&mut self, event: KeyEvent) -> bool;        // true: handled
    fn input_config(&self) -> Option<InputConfig>;           // the focused field, and its InputKind
    fn take_requests(&mut self) -> Vec<PlatformRequest>;
    fn set_foreground(&mut self, foreground: bool);
    fn wipe_sensitive(&mut self);

    // A default body that does nothing or answers "no".
    fn recycle_scene(&mut self, scene: Scene) { drop(scene) }
    fn next_deadline_ns(&self) -> Option<i64> { None }
    fn work_pending(&self) -> bool { false }
    fn hover(&mut self, x_px: f32, y_px: f32, time_ns: i64) -> bool { false }
    fn hover_end(&mut self) -> bool { false }
    fn cursor(&self) -> Cursor { Cursor::Default }
    fn scroll_input(&mut self, input: ScrollInput) -> bool { false }
    fn ime_edit(&mut self, edit: ImeEdit) -> bool { false }
    fn ime_text(&self, which: ImeText) -> Option<String> { None }
    fn ime_selection(&self) -> Option<(ImeSelection, usize)> { None }
    fn ime_rect(&self, start: usize, end: usize) -> Option<[f32; 4]> { None }
    fn ime_offset_at(&self, x_px: f32, y_px: f32) -> Option<usize> { None }
    fn paste(&mut self, text: &str) -> bool { false }
    fn confirm_copy(&mut self, serial: u64) -> bool { false }
    fn clear_text_caches(&mut self) {}
    fn take_purge_request(&mut self) -> bool { false }       // a lock in app code
    fn take_warnings(&mut self) -> Vec<Warning> { Vec::new() } // a fixed kind and a count
    fn take_window_requests(&mut self) -> Vec<WindowRequest> { Vec::new() } // L3c's type
    // set_system_dark, set_font_scale, set_increase_contrast and the other settings of HC §9: {}
    // back, can_go_back, and, hidden from the docs, what only App has (fonts owed, the colour
    // emoji answer, the statistics line, the plugin work, the accessibility adapter and the
    // dead-key hold).
}
```

A method joins the trait with a default body, so a bridge built against an older version still compiles. A method with no default is a breaking change and gets a `CHANGELOG.md` line (D-API-12).

### 3.2 Thread, owner and bound of each part

Every row runs on the UI thread unless it says otherwise. "Window" and "app" give the scope; with one window they are the same.

| Part | Scope | Who owns what | Bound, and what happens at it |
| --- | --- | --- | --- |
| **Size and scale.** `set_viewport`, after `viewport_from_window` checked the numbers | window | The host owns the size. The front end keeps its copy | A side of 1 to 16,384 px, a scale of 0.25 to 16 (`host/viewport.rs:13` to `:24`); outside it the call never comes |
| **Ticks.** `frame` at a tick the host's `VsyncArm` took, at the first configure, and at the move to the background | window | The host owns the frame source | One tick owed at most (`vsync_arm/mod.rs:15`). A front end at rest answers `None`, and no tick is asked |
| **Asking for a frame.** The `bool` of the call, or `wants_next`. From any other thread: the wake, then `deliver` answers true | window | The front end keeps the wish until a call returns it | While the window is hidden no tick is asked; the return asks for one (`driver/mod.rs:132`) |
| **Deadlines.** `next_deadline_ns`: the next time a frame is wanted | window | The host runs one timer | 60 s, then asked again (`MAX_DEADLINE_DELAY_MS`) |
| **Work from other threads.** The wake hook from any thread, then `deliver` | app | The front end owns its queue. The host owns the latch | Wakes before a delivery make one (`wake/mod.rs:29`). `deliver` runs what was queued when it started and no more, so a task that queues itself cannot hold the loop. The host cannot check that |
| **A timer that draws nothing.** Not in the seam: the front end runs one timer thread of its own and calls the wake | app | The front end | One thread, named, ended with the front end (guideline 29) |
| **The scene.** `frame` fills a `Scene` the host gave back through `recycle_scene` | window | The front end owns it from `recycle_scene` to the return of `frame`; then the render thread does | One packet waits, and a newer one replaces it (`render_thread/mod.rs:3`) |
| **Textures.** `take_uploads` right after `frame` | window | The front end owns its CPU copy, the render thread the GPU's | One grey and one colour atlas, and 128 picture slots (`backend/mod.rs:14`, `:37`) |
| **Pointer, hover, wheel.** After the id, finite and clock checks of `HostCore::touch` and `hover` | window | Values are passed by copy | Pointer ids 0 to 31 (`host/mod.rs:80`); the rest are dropped |
| **Keys.** `key_event` before the platform's own use of the key | window | By value | A key not handled goes on to the platform (HC §6) |
| **Text input.** `ime_edit` in; `input_config`, `ime_text`, `ime_selection`, `ime_rect` and `ime_offset_at` out; `StartInput`, `SelectionChanged` and `HideKeyboard` as requests | window | The front end owns the text. The host wipes each copy it makes | UTF-16 offsets; a text past `MAX_TEXT_UNITS` is refused |
| **Clipboard.** `Copy`, `Paste` as requests; `paste`, `confirm_copy` as answers | app | The host owns the OS clipboard, its wiped copy and the `ClipPolicy` | One sensitive clip waits, for 60 s |
| **Lifecycle.** `set_foreground`, `wipe_sensitive`, `textures_lost` | window; a locked session is every window | The host owns the sequence (section 4) | One purge a move |
| **Settings.** One setter each, before the first frame and on each change | app | The host reads the OS | The ranges of HC §9 |
| **Accessibility.** None for another front end in the first slice | window | The host owns the adapter | Kit spec §7.2 and G12 add it |
| **Window requests.** `WindowRequest` of plan task L3c, pulled through the core | window | The front end queues, the host carries out | `MAX_WINDOW_REQUESTS`; the oldest is dropped |

**Two points about frames.**
- `App`'s `deliver_plugin` answers true when anything ran. Another front end answers true only when it wants a frame. A timer that changed nothing visible then costs one wake and no tick, and the at-rest counter (`empty_ticks`, `driver/mod.rs:158`) stays at 0.
- Why timers stay out of the seam: `VsyncArm::deadline_reached` asks for a tick (`vsync_arm/mod.rs:122`), and the driver answers nothing while suspended (`driver/mod.rs:164`). A timer through `next_deadline_ns` costs an empty tick each time and stops while the window is hidden. A wake runs with or without a surface, so it needs no new host code.

**What the renderer offers.** Every backend draws the grey and the colour atlas. No backend draws a picture slot today: each drops the step (`backend/mod.rs:262`). So images larger than an atlas wait for the images lane's renderer tasks. `gpui`'s blend space (kit spec, G6a) is a renderer setting and goes in `RendererConfig`, not in the seam.

### 3.3 How each `gpui` platform item is served

The names are those of kit spec §3.2, §3.3 and §8. "Bridge" is the crate outside this repository.

| `gpui` item | Served by |
| --- | --- |
| `Platform::run`, `Application::run_embedded` | The bridge's `make` closure starts `gpui`, whose `run` returns, and keeps the `ApplicationHandle`. The loop stays the host's |
| `Platform` executors; `PlatformDispatcher::dispatch` | Bridge: a named pool with a bound |
| `dispatch_on_main_thread` | Seam: the wake, then `deliver` |
| `dispatch_after`, `now`, `is_main_thread` | Bridge: its timer thread and the wake; its own clock; the thread id taken at start |
| `open_window` | First slice: one window, made at start. A second one is refused by the bridge. Whether `gpui` lets `open_window` fail is not checked |
| `quit`, close | Seam: `WindowRequest::Close` |
| Displays, `PlatformDisplay` (4 methods) | Not served: no host gives a display list. The bridge answers one display with the window's size |
| Window bounds, scale | Seam: `set_viewport`. The position is not served (Wayland gives none) |
| Appearance | Seam: `set_system_dark` |
| `on_request_frame`, `draw(&Scene)` | Seam: the bridge calls the callback inside `frame`, translates the scene in `draw`, and returns it |
| `schedule_frame`, `frame_waker` | Seam: the answer of the call; from another thread the wake |
| Input callbacks | Seam: `pointer`, `hover`, `scroll_input`, `key_event` |
| Cursor | Seam: `cursor`, read after each hover and frame |
| `InputHandler` (18 methods, `gpui`'s side) | Seam: `ime_edit` and the five queries. Both use UTF-16 ranges |
| `TextInputConfiguration` | Seam: `input_config`. It has no secret field (kit spec §6.5), so `Duties` says so (section 4) |
| Clipboard write | Seam: `PlatformRequest::Copy` |
| Clipboard read (`read_from_clipboard`) | Seam: `Paste`, answered later by `paste`. **Open:** the kit spec names the call and not its signature. If it returns the text in the same call, `Paste` does not serve it (section 6, "The one unknown") |
| `sprite_atlas`, `PlatformAtlas`, `PlatformTextSystem` | Bridge, over `take_uploads` and `framebind-text` (G7, G8) |
| `a11y_init`, `a11y_tree_update` | Not in the first slice (G12) |
| Title, full screen | Not served: `WindowRequest` has neither. Each is one added variant when the bridge needs it (G5) |
| Minimise, zoom | Seam: `WindowRequest::Minimize`, `Maximize` |
| `HasWindowHandle`, `HasDisplayHandle`, `get_raw_handle` | Not served: the maintainer's answer (10). The bridge answers "unavailable" |
| `insets`, `set_back_handler`, `show_soft_keyboard` | Phone parts. `gpui`'s default bodies stay |
| Menus, file prompts, URLs, notifications, keyboard layout | Not served. The bridge answers none or an error (G9, G20) |
| `write_credentials`, `read_credentials` | Not served: key handling under rule 4 (lane E7). The bridge answers an error |

## 4. Security

A front end says what it can do, once, with no default:

```rust
/// What the front end does itself. It has no `Default`, and `Duties::new` takes all three.
#[non_exhaustive]
pub struct Duties {
    /// `set_foreground(false)` hides revealed secrets in the next frame.
    pub masks_secrets: bool,
    /// `input_config` says `InputKind::Secret` for every secret field.
    pub names_secret_fields: bool,
    /// `Copy::sensitive` is set for every secret copied.
    pub marks_secret_copies: bool,
}
```

These are statements about the front end, not a second secrecy flag: what is secret is still decided by `InputKind::holds_secret` and the copy's `sensitive` (guideline 37). `App` answers true three times. A `gpui` bridge answers false three times until the upstream requests land (kit spec §7, recommendation 5). A wrong "true" is not found by the host.

| Duty (HC §14) | Who holds it | When the front end says nothing, or false |
| --- | --- | --- |
| **No frame and no deadline in the background** | The host enforces it: `frame_at` returns before the front end is called (`host/mod.rs:964`) | The same |
| **Masking on the way out** | The front end where `masks_secrets`, else the host | The host does not call `frame`. It draws a cover: an empty scene in the page colour. Without it the purge presents the last drawn scene again, secrets included (`background.rs:69`, `backend/mod.rs:454`) |
| **The renderer's memory** | The host enforces it: spare scenes overwritten, instance bytes wiped, one purge | The host notes which atlases and slots the uploads made. For each one the purge's uploads do not clear, it adds the clear or the release, and calls `textures_lost` on the return. For `App` it adds none, since the painter queues both clears |
| **The front end's own memory** | Trusted: `wipe_sensitive` | Not enforced. `ZeroOnFree` zeroes what is freed. Live text in `gpui`'s and the kit's caches stays, a stated limit (kit spec §9) |
| **The 60 s clear of a secret copy** | The host enforces it once the copy is marked: the timer and the ownership check are `ClipPolicy`'s | A copy made while the focused field is `InputKind::Secret` counts as sensitive, whatever the request says. Any other unmarked copy stays, a stated limit (question 2) |
| **Secure entry** | The host, from `InputKind::holds_secret` | With `names_secret_fields` false the host sends the input method no surrounding text and asks for no suggestions, in every field. The input method stays on, or no field of the app could type Japanese. A password the bridge cannot name is seen by the input method, a stated limit |
| **The panic guard** | The host enforces it: each call runs inside `guard_dispatch`, which closes the window once and ends with code 101 (`driver/mod.rs:271`). Threads of the front end are its own | The same |
| **No panic message printed** | The host's hook, set first in `run` | A hook the front end sets later replaces it. Neither `gpui` nor the kit sets one (kit spec §6.5) |
| **The allocator** | The host enforces the declaration: `NotDeclared` is refused before `make` runs, and `off` needs its reason at build time | The same: there is one `app!` and one `AppConfig` |
| **Logging** | The seam carries no text: `take_warnings` gives a fixed kind and a count | `println!` and the `log` crate are out of reach. No code in the host crates sets a `log` logger today (grep), so the kit spec's "the host's logger receives" (§6.5) is not built. The bridge sets one that writes no message |
| **Hostile input** | The host enforces it, in `HostCore` and the decoders before it | The same |
| **The page lock** | The host installs it. Only a secret `EditBuffer` uses it | Secrets in another front end's memory are not locked, a stated limit |
| **Capture exclusion, close and session end** | The host (W3, L4c) | The same |

The opt-out `AppConfig::keep_text_in_background` works for both kinds of app: it turns off the wipe, the purge and the cover. An `App` still draws its masked frame then. On Linux the cover's present follows the rule L4c settles for a purge on a suspended surface.

## 5. Several windows

**The first slice runs one window.** A bridge refuses a second one, and the seam has no way to ask for it.

| State | One per | Today |
| --- | --- | --- |
| Front end, `HostCore`, render thread and backend, `SurfaceSlot`, `VsyncArm`, size, suspended flag, window objects, frame source, ticks | window | Right in `HostCore` and `Driver`; mixed with the rest in `State` |
| Connection or message loop, wake, timers, page lock, panic hook, settings source, seat and keyboard, `ClipPolicy`, exit code | process | Mixed with the window in `State`; the exit code is in `Driver` |

**What several windows add later,** each without a break:
1. `fn take_new_window(&mut self) -> Option<Box<dyn FrontEnd>> { None }` on the trait, read after each call. The host builds a core around the answer. The bound is `MAX_WINDOWS`, 8, the number Apple's handle table holds (`handles/mod.rs:33`); at it the host does not ask.
2. An event finds its window by the id its object carries. Keyboard, text input and pointer events carry none: they follow the surface their `enter` named.
3. A wake delivers to every window in order. For a bridge with one queue the first delivery does the work.
4. `ClipPolicy` matches a clear by serial alone (`clip_policy/mod.rs:138`). Two `App`s number their copies apart, so the window id joins the serial.
5. The app ends when its last window closes. A panic in one window ends all of them, since a bridge's windows share state.
6. Each window has a backend of its own, so a device and two atlases each. The memory is measured then. On Linux and Windows the renderer needs its Vulkan loader lock first ([the hosts' design](2026-12-11-windows-linux-hosts-design.md), section 7.5).

Two `App`s in two windows use the same steps, so Framebind's own apps gain several windows from this work too.

## 6. What to change now

Only what is dearer to change after the tasks that come next.

| Task | Change | Why now |
| --- | --- | --- |
| **L2, first step** (small: a split, then the id) | Split `State` into the process part and one `WindowState` (`driver`, `window`, `frames`, `ticks`, `pending`). Give the `wl_surface`, `xdg_surface`, `xdg_toplevel` and decoration a `WindowId(u32)` as user data in place of `()`. Pointer and keyboard handlers keep the id of the surface they entered | L2, L3a, L3c, L4a and L4b each add per-window fields and handlers. The host spec §7.5 already asks for one struct a window |
| **L2** (small, added methods) | Add `HostCore::key_event` and `HostCore::scroll_input`, with the clock rule `AppleHost::scroll` holds today (`framebind-apple/src/host.rs:334`). Switch `Driver::set_wake` to `HostCore::set_wake`, which is committed (`host/mod.rs:414`), so this part of L4c's first must can be done here. **The rule from here on: nothing in a desktop shell names `core.app`.** It calls a method of `HostCore` | Each direct call is one more place to change later, and L2 otherwise copies the clock rule |
| **L3a, L3b, L3c** | Nothing beyond the rule. L3b's settings use the setters `HostCore` has; L3c pulls window requests through a method of `HostCore` | |
| **L4a to L6** | Nothing beyond the rule. L4a adds the text queries to `HostCore` | |
| **Before W1b** (small, a pure move) | Move `driver/` with `WindowSize`, `Configure` and `Configured` from `framebind-linux` to `framebind-host`. Only `use` lines change in its tests. **Stale since 2026-12-19: needs the input seam first (§6a)** | W1b otherwise writes a second driver, and the seam changes both |
| **W1b** | One `WindowState` for each `HWND`, apart from the loop's state. A Win32 call that can send a message back at once runs only after the call into the core has returned | Win32 can re-enter the window procedure while the core is borrowed. Which calls do is not checked here |
| **The Mac host, AR5 to AR7** | The same rule for new calls: what they need of the app goes through a method of `HostCore`. `AppleHost`'s ten calls through `app()` and `app_mut()` stay until HS6. Nothing in the Swift shell changes | The Mac can be the first host of the bridge (kit spec §7). The shell's calls already pass through the C functions and `HostSession`, one for each host, so a controller for each window can wait |

**The one unknown that can touch a task built now: the clipboard read.** If `gpui` wants the text in the same call, a Wayland read (L4b) has to make the UI thread wait for the pipe, at most `MAX_PASTE_READ_MS` (2 s). Guideline 30 allows such a wait only where `architecture.md` §2 lists it; Android's paste is listed there with the same 2 s. It also has to answer from the host's own copy when the clip is ours, or the loop waits for itself. The way out is a second, blocking entry to L4b's and W4b's reader, added beside the first, so L4b is built as planned. **Before L4b starts, read that one signature** at the version the kit pins. It is one look at a source file online and takes no download of the packages.

Everything else waits: the trait, the second root of `AppConfig`, `Duties`, the cover frame and `take_new_window`.

## 6a. The driver's input seam (2026-12-20)

Reviewed once (2026-12-20), with this section's fixes. DM1 is built (2026-12-20, not committed): the notes below on DM1 are what was built. Line numbers are of `HEAD` `a0374280`. Paths are in `crates/framebind-linux/src/` unless they name another crate.

### 6a.1 Why the move of section 6 is no longer a pure move

L2's steps 2 and 3 (2026-12-15 and 2026-12-19) put the Wayland decoders' state inside `Driver`:

- `Driver` holds `seat: SeatInput` and `keyboard: KeyboardInput` (`driver/mod.rs:62`, `:63`).
  - `SeatInput` holds `wayland::pointer::PointerState`, `wayland::touch::TouchState` and `wayland::seat::Devices` (`driver/input/mod.rs:23` to `:28`).
  - `KeyboardInput` holds `wayland::keyboard::KeyboardState` (`driver/keyboard/mod.rs:29`, `:30`), behind the xkb traits `KeyLayout` and `ComposeKeys` (`:108`, `:120`).
- `driver/input/mod.rs:30` and `driver/keyboard/mod.rs:80` are `impl<W> Driver<W>` blocks that read `Driver`'s private fields (`closed`, `suspended`, `size`, `core`, `seat`, `keyboard`). Rust allows an inherent `impl` only in the crate that defines the type, so those blocks cannot stay in `framebind-linux` once `Driver` is in `framebind-host`.
- `driver/keyboard/mod.rs:140` returns `crate::event_loop::TimerSetting`, and `driver/mod.rs:39` names `crate::run::DISPATCH_PANIC_EXIT_CODE`.

Moving everything those blocks reach would move the decoder folders under `wayland/` with their tests: 4,739 lines, or 5,640 with `xkb/`. That would put Wayland and xkb decoding in `framebind-host`, which the Windows host never uses, since it has its own decoders (`framebind-windows/src/messages/`, `keys/`). So a seam comes first, as a change of its own, and the move after it.

### 6a.2 What `driver/mod.rs` reaches of the input

There are four places, and no other:

| Where | What |
| --- | --- |
| `Driver::new` (`driver/mod.rs:92`, `:93`) | `SeatInput::default()`, `KeyboardInput::default()` |
| `configure` (`:132`) and `finish` (`:241`) | `self.end_input()` (`driver/input/mod.rs:95`), which ends the keyboard, the pointer and the touches, then runs `after_app_call` |
| `input` (`:207`) and `draw` (`:218`) | `self.after_app_call()` (`driver/keyboard/mod.rs:161`): the dead key ends when its field changed, then the app's platform requests are let go (`drop_request`, `:177`) |
| `is_at_rest` (`:261`) | `self.keyboard.is_repeating()` |

The `AccentHold` is not among them. `KeyboardInput` implements it (`driver/keyboard/mod.rs:58`), and only the seat's `carry_out` passes it, to `HostCore::mouse_button` (`driver/input/mod.rs:127` to `:146`). It stays inside the Linux input type and is not part of the trait.

### 6a.3 The trait

The trait goes in `driver/mod.rs`: `pub(crate)` in `framebind-linux` in DM1, and `pub` in `framebind-host` after DM2.

```rust
/// What a desktop shell keeps of one window's input beside the driver: the presses, the held
/// key and the dead key that are open, and how it takes the app's platform requests.
pub trait ShellInput: Default {
    /// Ends everything that is open, with no tap and no fling, then does what
    /// [`ShellInput::after_app_call`] does. True when a frame is wanted.
    fn end(&mut self, core: &mut HostCore) -> bool;
    /// What follows every call into the app, a frame included. True when a frame is wanted.
    /// No heap operation of its own.
    fn after_app_call(&mut self, core: &mut HostCore) -> bool;
    /// Whether a held key repeats on a timer of the shell's, so the app is not at rest.
    fn is_repeating(&self) -> bool;
}
```

`Driver<W: SurfaceWindow, I: ShellInput>` replaces the fields `seat` and `keyboard` with one field, `shell_input: I`. The field is as visible as `core`: `pub(crate)` in DM1, `pub` after DM2. The shell's input code reaches it there, beside `core`, as two separate field borrows.

- `new` sets the field to `I::default()`, so its signature does not change in DM1 or DM2. **W1b part 2 drops the `Default` bound:** `new` takes `input: I` there, because a Windows input that holds the text services' objects (W4a) cannot come from `Default`.
- The four places of 6a.2 become:
  - `self.end_input()`, a `pub(crate)` method of the driver now, which calls `self.shell_input.end(&mut self.core)`;
  - `self.shell_input.after_app_call(&mut self.core)`;
  - `self.shell_input.is_repeating()`.
- The driver gains `is_suspended(&self)` and `viewport(&self) -> Option<Viewport>` (the last size), and `is_closed(&self)` loses its `#[cfg(test)]` (`driver/mod.rs:265`).
- `input(&mut self, wanted, now_ns)` (`driver/mod.rs:206`) is already `pub(crate)`.
- `drop_request` (`driver/keyboard/mod.rs:177` to `:182`) moves into `driver/mod.rs` unchanged. Beside it goes `drop_requests(core: &mut HostCore)`, the loop over `HostCore::next_request` that `after_app_call` ran (`:168` to `:170`). The Linux type and the tests' input type share that one copy (rule 20), and the `Copy` request's text is still wiped (`Zeroizing`).

**Pillar costs.**
- **Security:** none. What is wiped and where is unchanged.
- **Efficiency:** `I` is a type parameter, not `dyn`. Every per-event and per-frame call (`after_app_call` runs after each call into the app and after each frame) is a direct call the compiler can inline, with no vtable and no `Box`. `Driver` holds the same fields as today, regrouped. Each shell builds one `I`, so a binary gains no second copy of the driver; the test builds gain one for `TestInput`.
- **Developer-friendly:** the shells' call sites keep their method names (6a.4).
- **Public API:** after DM2, `ShellInput`, `Driver`'s `pub` items and the test fixture (6a.5) are public API of `framebind-host`, a published crate ([D-OSS-22](../decisions.md#d-oss-22) and D-OSS-18). The fixture (`framebind_host::driver::testing`) is public on the same terms as `framebind_host::testing`: always compiled, and used from tests only.

### 6a.4 The Linux side

`driver/input/` and `driver/keyboard/` leave `driver/`, so that DM2 can take the whole folder:

| From | To | Holds |
| --- | --- | --- |
| `driver/input/{mod.rs,tests.rs}` | `shell_input/seat/{mod.rs,tests.rs}` | `SeatInput`; the trait `SeatEvents` (`pointer`, `settle_hover`, `touch`, `devices`, `cursor_change`) |
| `driver/keyboard/{mod.rs,tests.rs}` | `shell_input/keyboard/{mod.rs,tests.rs}` | `KeyboardInput` and its `AccentHold`; the trait `KeyboardEvents` (`keyboard`, `key_layout`, `compose_keys`, `key_repeated`, `repeat_timer`) |
| (new) | `shell_input/mod.rs` | `LinuxInput { seat: SeatInput, keyboard: KeyboardInput }` and `impl ShellInput for LinuxInput` |

`lib.rs` declares `mod shell_input` with the same `expect(dead_code)` as `mod driver`. `seat` and `keyboard` are `pub(crate)` modules of it, and the shell imports `shell_input::seat::SeatEvents` and `shell_input::keyboard::KeyboardEvents` from them.

- **The `impl Driver` blocks become extension traits**, implemented for `Driver<W, LinuxInput>`. The method names and signatures do not change. `wayland/client.rs` and `wayland/seat_client.rs` only gain `use` lines for the two traits and `LinuxInput`, and the type `Driver<WaylandWindow, LinuxInput>`. The calls are static: each trait is implemented for one concrete type and is in scope by `use`.
- **The helpers `moment` and `after_key`** become free functions of the two modules that take the driver, not trait methods: they are private steps, and a trait method would be as visible as the trait (rule 59).
- **The bodies** change only in how they reach the driver:
  - `self.closed` becomes `self.is_closed()`, and `self.suspended` becomes `self.is_suspended()`;
  - `self.size.last()` becomes `driver.viewport()`;
  - `self.seat` and `self.keyboard` become `self.shell_input.seat` and `self.shell_input.keyboard`.
- **`ShellInput for LinuxInput`:**
  - `end` runs, in today's order, the keyboard's end, then the seat's end (the pointer, then the touches), then `after_app_call`. The seat's part is a method of `SeatInput`, since only `seat` sees its fields.
  - `after_app_call` is today's body on `KeyboardInput`, with `drop_requests(core)` for the loop.
  - `is_repeating` is the keyboard's.
- **`TimerSetting`** stays in `event_loop/`: only `KeyboardEvents::repeat_timer` returns it, and it is the Linux loop's `timerfd` setting.
- **The keyboard tests' helper `waits`** (`driver/keyboard/tests.rs:274`) keeps `&self` and reads `driver.shell_input.keyboard.state` (`:275`).
- **Intra-doc links** to methods that move to the traits change from `Driver::` to the trait's name: `driver/input/mod.rs:6` and `:7`, `:32`, `:58`, and `driver/keyboard/mod.rs:6` to `:8`, `:83`.

### 6a.5 What moves later, and where the named items go

| Item | In DM1 | In DM2 |
| --- | --- | --- |
| `driver/mod.rs`, `driver/tests.rs` | stay in `framebind-linux/src/driver/` | to `framebind-host/src/driver/` |
| `Configure` (`wayland/window/mod.rs:78`), `Configured` (`:99`), `WindowSize` (`:110`) and `default_px` (`:146`), with the five size tests and their `viewport` helper (`wayland/window/tests.rs:7` to `:66`) | to `driver/window_size/{mod.rs,tests.rs}` | with the folder |
| `DEFAULT_WIDTH_DP`, `DEFAULT_HEIGHT_DP` (`wayland/window/mod.rs:13`, `:16`) | to `driver/window_size/mod.rs`: only `WindowSize::configure` and the driver's tests read them | with the folder |
| `Guarded`, `guard_dispatch` (`driver/mod.rs:280`, `:303`) | stay | with the folder |
| `DISPATCH_PANIC_EXIT_CODE` (`run/mod.rs:47`) | to `driver/mod.rs`; nothing in `run/` reads it | with the folder. Windows' `PANIC_EXIT_CODE` (101, `framebind-windows/src/window/mod.rs:74`) repeats it then, and W1b part 2 merges the two (rule 20) |
| `UNSCALED` (`driver/mod.rs:52`) | stays | with the folder |
| the tests' window and fixture (`driver/tests.rs:27` to `:150` without `WAIT`: `FRAME_NS`, `MAX_SETTLE_FRAMES`, `TestWindow`, `sized`, `suspended`, `Fixture` with `settle`, `configure`, `submitted` and `lines`, `never`) | to `driver/testing.rs`, `#[cfg(test)]`, with `Fixture<I>` generic over the input, `fixture_of(fonts, config)`, and the tests' input type `TestInput` (no open input; `after_app_call` calls `drop_requests`; `is_repeating` is false). `Fixture::submitted`, the fields `probe` and `window`, and `TestWindow`'s fields become `pub(crate)`, since `driver/tests.rs` reads them | with the folder, as `framebind_host::driver::testing`, public and always compiled. Not under `framebind_host::testing`: rule 84 would have moved `testing.rs` to `testing/mod.rs`, a file another session had open on 2026-12-20. Only Linux's items stay `pub`; `sized`, `never`, `TestWindow`'s fields and `Fixture`'s `window` and `probe` are `pub(crate)`, and `TestInput` is `#[cfg(test)]` |
| `fixture_of(config)`, `gallery()` | `driver/tests.rs` keeps its own pair for `Fixture<TestInput>`; `test_support.rs` gains a pair for `Fixture<LinuxInput>`, which `shell_input`'s tests use, and the alias `Fixture` | the first pair moves with `tests.rs` |
| `test_support::fonts` | stays in `framebind-linux` | stays; the host's `test_support.rs` has `font()` and gains `fonts()` |
| `shell_input/`, `wayland/`, `event_loop/` | stay | stay |

`wayland/window/` keeps `WindowId`, `OnlyWindow`, `is_suspended`, `app_name` and their tests. Its test of `OnlyWindow` (`wayland/window/tests.rs:116`) imports `Configure` from `crate::driver`.

The plan's "Part 2's musts from the review (2026-12-15)", must (a) (`Configure`'s scale and the field key rules as an argument of `Driver::new`), is W1b part 2's. So is the drop of `Default` above. Neither is in DM1 or DM2.

### 6a.6 Windows fits the same trait

W1b part 2's adapter implements `WindowClient` (`framebind-windows/src/window/mod.rs`) over `Driver<W, WindowsInput>`, where `W` is the window the adapter holds. `WindowsInput` fills the trait as follows:

| Method | Windows |
| --- | --- |
| `end` | W2. It cancels the presses and the hover the pointer decoders left open, and releases held keys (W2's `losing_activation_cancels_and_releases_keys`), then does `after_app_call`. It runs on every trigger `messages/pointer.rs:178` to `:184` lists: `WM_KILLFOCUS` or `WM_ACTIVATE` with `WA_INACTIVE`, minimising, `WM_CANCELMODE` (the window menu's modal loop, and a move or resize of the window), and the session lock. It also runs on the close |
| `after_app_call` | `KeyRoute::field_changed` (`keys/route.rs:118` to `:122`) when the focused field changed since the last call, as Linux's `waits_in` check does; then the requests (below). There is no dead key of its own: Windows makes the character from the layout and sends `WM_CHAR` (`keys/mod.rs:4` to `:8`) |
| `is_repeating` | `false`: Windows repeats a held key itself (`WM_KEYDOWN` with the repeat flag, `messages/key.rs:64`), so no timer of the host's runs |

**Requests are not carried out inside the trait's calls.**
- In W1b part 2 and W2, `after_app_call` lets requests go with `drop_requests`.
- From W4a and W4b on, a request is not served inside `after_app_call` or `end`: the core is borrowed there, and W1b's must 3 forbids a Win32 call that can call back while it is. `EmptyClipboard` sends `WM_DESTROYCLIPBOARD` to our own window, and the text services call back into the text store.
- So `WindowsInput` keeps the requests: their text is wiped, and the room for them is reserved once, up front. The window state (`window/state.rs`) carries them out after the client returns.

In W1b part 2, `WindowsInput` holds no open input. W2 adds its pointer and key state, and a Windows extension trait for the message decoders' events built on the same driver methods. Its seat passes `NoAccent` (`framebind-host/src/host/mod.rs:164`) to `mouse_button`. The trait asks nothing Wayland-specific of either side.

HS1 to HS4 (section 9) later make `HostCore` and the driver generic over a front end `F`. `I` is a second parameter beside it and does not change that plan.

### 6a.7 The two changes

**DM1, the input seam, in `framebind-linux` (no new behaviour).**

**Files:**
- In `driver/`: `mod.rs`, `tests.rs`, `testing.rs` (new) and `window_size/{mod.rs,tests.rs}` (new).
- `driver/input/` and `driver/keyboard/` move to `shell_input/seat/` and `shell_input/keyboard/`; `shell_input/mod.rs` is new.
- Also `wayland/window/{mod.rs,tests.rs}`, `wayland/client.rs`, `wayland/seat_client.rs`, `run/mod.rs`, `test_support.rs` and `lib.rs`.
- Lines for shared files go to the coordinator: `AGENTS.md`'s `framebind-linux` row, and `docs/architecture.md` §15's two Linux input rows (`architecture.md:1013`, `:1014` at `HEAD`), which name `driver/input/` and `driver/keyboard/`.

**Review: tests first, then the moved code, then the bodies tests cannot catch.**
1. **Tests.** `cargo test -p framebind-linux -p framebind-host` runs the same number of tests before and after, and every one passes. No test name and no test's input changes. The changed test lines are only:
   - `use` lines;
   - the alias `type Fixture` and the type parameter in `Driver<TestWindow, TestInput>` and `Driver<PanickingWindow, TestInput>` (`driver/tests.rs:366`, `:497`);
   - the closure's `&mut Driver<_>` (`driver/input/tests.rs:536`), which becomes `Driver<_, _>`;
   - the annotation `let mut driver: Driver<_, TestInput>` in `a_backend_that_fails_releases_the_window` (`driver/tests.rs:420`), where nothing else names the input;
   - `crate::run::DISPATCH_PANIC_EXIT_CODE` inside an `assert_eq!` (`driver/input/tests.rs:721`), which becomes `crate::driver::`;
   - `waits`' read (`driver/keyboard/tests.rs:275`);
   - the wrappers `fixture_of` and `gallery` in `driver/tests.rs`, private now, whose bodies call the fixture's;
   - `use crate::shell_input::seat::SeatEvents` in the keyboard tests, which send pointer events.

   The build showed no other changed test line.
2. **Moved code**, read with `git diff -M --color-moved=dimmed-zebra`:
   - the fixture cut from `driver/tests.rs:27` to `:150`;
   - `Configure`, `Configured`, `WindowSize` and `default_px`, cut from `wayland/window/mod.rs:77` to `:150` around `is_suspended`, which stays;
   - `drop_request`;
   - the bodies of `end_input` and `after_app_call`;
   - the two test files under their new paths.
3. **Bodies tests cannot catch**, read line by line:
   - the keyboard's `Leave` (`driver/keyboard/mod.rs:88` to `:91`): `end_input` first, then `leave`, then `input`;
   - `LinuxInput::end`'s order: the keyboard, then the pointer, then the touches, then `after_app_call`;
   - `after_app_call`: the dead key first, then the requests;
   - `devices`' three ends in their order (`driver/input/mod.rs:78` to `:88`);
   - `touch`: the hover settled before the touch (`:64`, `:65`).

**Checks:** "Verify a change" steps 1, 2, 3 (the two crates), 4a, 4b (both Linux targets; the Windows lines too, since they compile `framebind-linux` on every target), 5, 7 and 7a, and step 9c (the container's `--check`) when Podman is up.

**Done when:** the tests pass at the same count, no test assertion changed, and the checks pass.

**DM2, the pure move.**
- **What moves:** `git mv crates/framebind-linux/src/driver crates/framebind-host/src/driver`, the whole folder after DM1, `driver/testing.rs` with it. `framebind-host/src/testing.rs` is not touched (6a.5).
- **Forced changes, listed in the change:**
  - `crate::` paths become `framebind_host::` paths in Linux, and `framebind_host::` becomes `crate::` inside the moved files;
  - `pub(crate)` becomes `pub` on what `framebind-linux` reaches (`Driver`, its fields `core` and `shell_input`, its methods, `ShellInput`, `Guarded`, `guard_dispatch`, `drop_requests`, `Configure` and its fields, `DISPATCH_PANIC_EXIT_CODE`, and the fixture's items), each public item with its doc;
  - the fixture loses `#[cfg(test)]` and becomes `pub mod testing` of `driver`; `TestInput` gains it;
  - `#[cfg_attr(not(test), expect(dead_code))]` on `Fixture`, whose `window` and `probe` only the host's tests read;
  - two doc links in public docs to private items become plain code (`WindowSize`, `drop_request`);
  - `framebind-host/src/lib.rs` gains `pub mod driver;`;
  - the host's `test_support.rs` gains `fonts()`;
  - the `dead_code` expectation on Linux's `mod driver` goes.
- **Docs:** `AGENTS.md`'s `framebind-host` and `framebind-linux` rows; `docs/architecture.md` §2's Linux UI row (`architecture.md:82`, which names `framebind-linux/src/driver/mod.rs`) and §15; this spec's line 10; and `framebind-windows/src/window/mod.rs:6` to `:11`, which names `framebind-linux`'s driver.
- **Review by diff:** `git diff -M` shows each file as a rename, with no change beyond the forced ones listed.
- **Checks:** DM1's, with `-p framebind-host -p framebind-linux`.
- **Done when:** the diff shows only the listed forced changes, and the two crates' test counts add up to DM1's count of the two.

W1b part 2 waits for DM2.

## 7. The threat model in short

- **New trust.** A front end is code the app's developer chose. It runs in the process with the app's rights. The seam protects the user from mistakes of a front end, not from a hostile one.
- **New data paths.** Typed text, clipboard text and pixels reach a front end that is not Framebind's. The host wipes its own copies as before.
- **What can fail open:** the three limits of section 4 (an unnamed password field, an unmarked copy, live text in caches). Each is written in HC §14 in the task that builds it.
- **What fails closed:** a missing answer does not compile; a front end that cannot mask is covered; a texture it left is cleared; a panic closes the window.

## 8. Proof

1. **The existing tests pass unedited** in `framebind-host`, `framebind-android`, `framebind-apple` and `framebind-linux`, with the heap counts. That the default type parameter compiles with them is not checked; it is the first thing task HS1 proves.
2. **A fake front end,** `FakeFrontEnd`, in an integration test of `framebind-host` (`tests/front_end.rs`). Such a test reaches public names only, as an outside bridge does. It draws two quads, records its calls, and can be told to want a frame, to panic, or to keep its textures. It uses `framebind_host::testing`'s fake backend.

| Test | Holds |
| --- | --- |
| `a_front_end_draws_through_the_core` | attach, frame, uploads and clear colour reach the backend |
| `a_steady_frame_allocates_nothing` | 0 heap operations on the UI thread over a boxed front end |
| `a_resting_front_end_asks_for_nothing` | no tick and no timer after the first frame |
| `a_wake_delivers_and_draws_nothing` | a delivery that wants no frame asks for no tick, hidden or shown |
| `bad_input_never_reaches_the_front_end` | a bad id, position or scale |
| `a_boxed_front_end_passes_every_call` | each method, the defaults too |
| `public_names_build_every_answer` | an outside crate can build a `FrameOutput`, a `StartInput` with its selection, a `Copy`, a `Warning` and `Duties`, and read each event's fields |
| `a_front_end_that_cannot_mask_is_covered` | the purge's kept scene is empty and has the page colour |
| `the_purge_clears_textures_left_behind` | an atlas and a slot the front end did not clear |
| `the_return_asks_for_every_texture` | `textures_lost` comes before the first frame |
| `a_copy_from_a_secret_field_expires` | a copy with no mark, cleared at 60 s |
| `a_panicking_front_end_closes_the_window_once` | in `frame`, `deliver` and `key_event` |
| `a_close_without_a_plugin_queue_ends_clean` | the render thread stops, then the window drops |
| `an_undeclared_front_end_is_refused` | `NotDeclared`, before `make` runs |
| `a_phone_refuses_a_front_end` | Android and the iPhone, with the fixed line |

3. **On Linux,** the container's `--check` run with a small front-end binary: one frame presented, 0 frames and 0 CPU ticks at rest, exit 0.
4. Each test is seen to fail with its guard removed (guideline 65).

Rule 17 does not apply to the seam by itself: it adds nothing a user sees. The kit pages are measured with the bridge (kit spec §6.6).

## 9. Tasks

The changes of section 6 belong to L2 and W1b. The rest, after 0.1.0 (question 1):

| Task | What | Files | Size | Waits for |
| --- | --- | --- | --- | --- |
| **HS1** | The `FrontEnd` trait; `impl FrontEnd for App` and for `Box<T>`; `HostCore<F = App>`; `SurfaceSlot` and `FrameSource::ask` over any `F`; the fake front end. No behaviour changes | `framebind-host/src/front_end/` (new), `host/`, `surface/mod.rs`, `render_thread/surface_call.rs`, `tests/front_end.rs` (new); `framebind-linux/src/wayland/frames/mod.rs` | L | 0.1.0; L2's two changes |
| **HS2** | `Duties`, the cover frame, the texture record and its clears, the copy rule | `host/background.rs`, `host/mod.rs`, `front_end/`, `clip_policy/`; HC §13 and §14 | M | HS1 |
| **HS3** | `AppConfig::front_end`, `FrontEndStart`, the refusals on phones | `app_config/`, `framebind-android/src/lib.rs`, `framebind-apple/src/ffi/mod.rs`; HC §1 | S | HS1 |
| **HS4** | Linux: `Driver`, `State` and the start over any `F`; the text rules of `names_secret_fields`; the `--check` run | the shared driver, `framebind-linux/src/` | M | HS2, HS3, L3c, L4c |
| **HS5** | Windows: the same | `framebind-windows/src/` | M | HS2, HS3, L3c, W4b; the Windows PC |
| **HS6** | The Mac: the handle table holds either kind of core; the C functions answer for both | `framebind-apple/src/ffi/mod.rs`, `host.rs` | M | HS2, HS3, AR5 |
| **HS7** | Several windows (section 5) | the driver, both desktop crates, the Mac shell | L | HS4, and a bridge that shows its first page |

**In parallel:** HS2 and HS3 (different files), then HS4, HS5 and HS6. HS1 runs alone in `framebind-host`.

**Records.** HS1 changes guidelines 26 and 32 of `AGENTS.md`, which name `App` as what the UI thread owns and as what asks for frames, and adds rows to `architecture.md` §2 and §15. Each bound gets its row in §14. The coordinator writes the decision entry. `framebind-host` has no public-API list today; the trait is its first name an outside crate builds on, so HS1 adds that list.

## 10. Questions for the maintainer

1. **When do we build this?** (Answered before it was asked: "Spike now, rest after 0.1.0", D-SCOPE-30, so as recommended.) The connection point for gpui-kit changes a piece of code that the Android and iPhone apps also run. **Recommended: after 0.1.0 is out.** Nothing in 0.1.0 needs it, and the phones then carry no risk from it. The Linux and Windows work goes on now, with a few small changes so that nothing is redone later.
2. **Passwords copied in a gpui-kit app.** Framebind clears a copied password from the clipboard after 60 seconds. In a gpui-kit app it often cannot tell a password from any other text. Either we clear nothing we are not sure about, so a copied password can stay on the clipboard, or we clear everything copied after 60 seconds, so ordinary text disappears too. **Recommended: clear only what we are sure about, and say so in the docs,** until our request to Zed's `gpui` adds a way to mark a password. **Answered 2026-12-15 (the maintainer): as recommended, clear only what is surely a password, and say so in the docs.**

## 11. Not checked

- Any compile: the default type parameter with the existing tests, the trait's object safety, the method choice of section 2.4 rule 2.
- `gpui` beyond the kit spec: whether `read_from_clipboard` answers at once, whether `open_window` may fail, whether it calls the platform again from inside a callback in a way rule 3 of section 2.4 does not cover, and what the kit opens as a second window.
- The "about 10 virtual calls" a frame and the size of a binary with both kinds of core; the largest side of an atlas a backend takes.
- The exact count of lines HS1 changes, and the 330 lines of section 2.2, which were counted by reading.
- Which Win32 and AppKit calls re-enter the host at once.
- Wayland's behaviour for a cover frame on a suspended surface (L4c's open point), and what a second backend costs in memory.
- The host contract's sections 5 to 12 were read for their needs, their API and their desktop parts. Their Android and iOS parts were read only in part.
