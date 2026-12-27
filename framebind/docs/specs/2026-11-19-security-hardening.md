# Part S: security hardening for apps that hold secrets (design)

**Date:** 2026-11-19
**Status:** design. The maintainer approved fixing all thirteen gaps of the audit ("implement and fix G1 to 13", 2026-11-19). The designs below are this spec's choices; the points in §17 wait for his answer. Nothing here is built. The per-upload staging wipe (D-SEC-08) is built and is an input, not part of this work.
**Surfaces:** `framebind-core`, `framebind-text`, `framebind-render`, `framebind-widgets` (docs and one behaviour), `framebind-android` and its Kotlin host, the gallery's Android module, `android/build-logic`, the repository's CI, a new fuzz crate. iOS appears only as a host-contract duty.
**Read first:** the audit, [`../../../.superpowers/sdd/2026-11-19-framebind-security-audit.md`](../../../.superpowers/sdd/2026-11-19-framebind-security-audit.md) (rows A1 to A30 and B1 to B9, gaps G1 to G13, its sections 3 and 4); the staging-wipe report, [`../../../.superpowers/sdd/2026-11-19-staging-wipe-report.md`](../../../.superpowers/sdd/2026-11-19-staging-wipe-report.md); [`../../AGENTS.md`](../../AGENTS.md) rules 7 to 9, 11, 17 to 21 and guidelines 22 to 78; [`2026-11-17-milestone-2-5-first-real-slice.md`](2026-11-17-milestone-2-5-first-real-slice.md) §11 (part H), §12 (part I), §14 and §18 (decisions 12 and 16); [`../host-contract.md`](../host-contract.md) §13 and §14.
**Plan:** [`../plans/2026-11-19-m25-s-security-hardening.md`](../plans/2026-11-19-m25-s-security-hardening.md).

Paths are relative to `framebind/` unless they start with `../`. Every code name and line below was read on 2026-11-19; the tree is being edited by other agents, so the plan's tasks read each file again first. **(proposed)** marks a name or behaviour that does not exist. **(to verify)** marks a platform fact the design relies on that no primary source confirms so far; the plan has a step for each. **(verified)** marks an audit belief that a primary source confirms (on this machine, or an official page fetched read-only by plan task 1), with the source. Task 1's report, [`../../../.superpowers/sdd/2026-11-19-m25-s-security/task-1-report.md`](../../../.superpowers/sdd/2026-11-19-m25-s-security/task-1-report.md), holds each check's full evidence.

## Summary

Security apps (password managers, encrypted vaults) need three things from a UI framework beyond what Framebind already does well (audit §4): a short life for every copy of a secret in memory, a clean break when the app goes to the background or locks, and defence against other apps on the phone. The audit found thirteen gaps. This part closes each one as far as Android allows and states plainly what stays open.

The design in one paragraph each:

- **G3 first: freed memory is wiped.** `framebind-android` gains `ZeroOnFree`, a global allocator wrapper that zeroes every block it frees and never lets `realloc` leave an old copy. The `app!` macro installs it in every app by default; an app with its own allocator says so and can wrap its own in `ZeroOnFree`. The framework's library crates never set an allocator. This one change covers every "NOT WIPED" row of the audit that lives in the Rust heap, third-party copies (AccessKit, rustybuzz) included.
- **G1 and G5: one wipe for lock and background.** `App::wipe_sensitive` (the name part H planned) wipes the text caches, glyph atlases, kept layouts, accessibility copies and recycled scenes, and asks the host for a renderer purge. An `app!` app, which holds no `App`, calls the free function `wipe_sensitive()`. The renderer purge (`Backend::purge`) runs on the render thread as a message, never as a frame: it applies the atlas clear the wipe queued and presents the masked frame into the remaining swapchain images, waits for the GPU, wipes the instance ring and the staging bytes, and wipes the scenes it keeps (on lock it keeps the lock screen's scene for a redraw). The backend also clears both GPU atlases before it frees them. The host runs the whole wipe on every move to the background, then draws nothing until the app returns. No frame comes at rest.
- **G2: layouts of secret text wipe themselves.** `TextLayout` and the text engine's paragraph records remember whether their text was sensitive and wipe glyph ids, positions and caret offsets when they drop. The shaper's own buffer cannot be reached through rustybuzz's API; `ZeroOnFree` is its only cover.
- **G4: the clipboard clear works when the user never returns.** The 60 s clear no longer gives up when the clipboard cannot be read: it clears blindly. An inexact alarm to a receiver of the host's own (not exported) backs the clear up when the process is frozen. Below API 33, where the system honours no sensitive mark, the host refuses to copy a revealed secret (§8.2; §17 question 4 names an alternative).
- **G6, G7, G8, G9: traps and small copies.** A field of a secret kind turns its buffer into a secret buffer before its first edit. Touches whose window is obscured are dropped by the Rust host (the audit's `filterTouchesWhenObscured` on `HostView` would not reach them, §18), and overlays are hidden on API 31+ when the app declares the permission. The keyboard text dropped with no field, queued clipboard copies and the dead-key character are wiped. A panic hook prints the file name and line only.
- **G10 to G13: tooling and hardening.** Fuzz targets for the decoders of outside input (cargo-fuzz on a pinned nightly, outside the stable workspace). A CI job for `cargo deny` and Gradle dependency verification. `memtagMode` in the gallery and a build-logic rule that a release build makes an explicit choice. Locked pages for secret buffers through a port, with a status the app can read and no failure when the platform refuses.

What no framework can do on Android is in §15, written for the public security page.

## 1. Scope and the decisions already made

| Decision | Source |
| --- | --- |
| All of G1 to G13 are in scope, G13 (locked memory for secret buffers) included | The maintainer, 2026-11-19 |
| G3: a zero-on-free global allocator. The framework crates are libraries and do not set a global allocator themselves; this spec designs how an app gets it | The maintainer, through the controller, 2026-11-19 |
| G4: the clipboard clear works when the user never returns to the app; this spec picks the safest option and states its tradeoff | Same |
| G10 adds fuzz tooling as a dev tool; G11 adds a CI job and Gradle dependency verification. Both approved in principle; the exact tool, version and files wait for a yes | Same |
| No claim of being "airtight" or "forensic-proof" anywhere; a section on what the framework cannot protect, for a public page | Same |
| The per-upload staging wipe is built (D-SEC-08). Its open item, the last upload's bytes kept at rest, is closed here by the purge (§7) | Staging-wipe report, concern 1 |

Out of this part: the sensitive text element, `Navigator::reset`, the re-mask on lock and the `ui_channel` inbox wipe (part H); the fatal hook that ends a session after a panic (part I1a); key storage (milestone 1d). §4 says where each joins.

## 2. Threat model

The audit ranks gaps under three threats. They are defined here; the attackers of the 2.5 spec's §14.4 map onto them.

| Threat | Who | What they can do | What part S changes |
| --- | --- | --- | --- |
| (a) Another app on the same phone | An installed app with an overlay, a clipboard reader, an accessibility service or a keyboard | Draw over the app to mislead taps; read the clipboard when it has focus; read what accessibility exposes (API 30 to 33: any enabled service); read what a keyboard is typed | Obscured touches dropped, overlays hidden on API 31+ (G7); the clipboard cleared even when the app never returns, no unmarked secret clip below API 33 (G4) |
| (b) A person with the unlocked phone for a moment | Someone who picks up the phone, looks at clipboard history or previews, or the app switcher | Paste the clipboard; read a clip preview or a keyboard's clipboard history | G4 as above; `FLAG_SECURE` already blanks the app switcher and screenshots |
| (c) Someone with a memory image of the app's process | Root, a forensic extraction of a phone unlocked since boot, a crash dump or bug report, swap to flash on phones with "RAM extension" | Read every byte the process holds, freed heap included, at the moment of the image | Freed heap wiped (G3); caches, atlases, scenes, ring and staging wiped on background and lock (G1, G5); secret layouts wiped (G2); small copies wiped (G6, G8, G9); secret buffers kept out of swap where the platform allows (G13); memory-safety bugs caught on MTE phones (G12); decoders fuzzed (G10); dependencies audited (G11) |

Out of scope, as in the client spec's §7.3: a rooted phone or compromised OS while the app runs (it reads live memory at any time; wiping only shortens how long data is there), a malicious keyboard, the network and the server (the app's transport and `memento-core` handle those), and copies held by other processes (system_server, the keyboard, an accessibility service). §15 lists these for the public page.

## 3. Where secret bytes live, before and after part S

Condensed from the audit's section 1. "Wiped" means overwritten before the memory is released or reused; "G3" means covered by `ZeroOnFree` when the app keeps the default allocator.

| Rows | What | Today | After part S |
| --- | --- | --- | --- |
| A1, A2, A24, A26, B4, B5 | Keyboard process, Java `String`s and arrays, the system clipboard | Cannot be wiped | Unchanged (§15) |
| A3, A6, A7, A8, A9, A12, A13, A14, A21, A23, B1 to B3, B6, B7, B9 | JNI copies, secret buffer, revealed text, `with_text`, fallback scan, CPU atlases, uploads, plugin buffers | Wiped | Unchanged; the secret buffer's pages are also locked where allowed (G13) |
| A4 | `ImeEdit` text with no field focused | Not wiped | Wiped on the early return (G8); G3 |
| A5 | Dead-key accent and composed character | Not wiped | No heap copy at all: a stack buffer, wiped (G8) |
| A6b | A secret field over a plain buffer | Not wiped | The buffer turns secret before its first edit (G6); earlier copies G3 |
| A10 | rustybuzz buffer of a revealed secret | Not wiped | G3 only (§6.2) |
| A11 | `Run`, `Para`, `TextLayout` of a revealed secret | Not wiped | Wiped on drop (G2) |
| A15 | Scenes: the App's spare, the render thread's spares, the backend's kept scene | Not wiped | Wiped by the purge and at each drop site (G1, G5); G3 |
| A16 | Instance ring | Wiped late (backend drop) | Wiped whole by the purge on background and lock (G5) |
| A17 | Staging | Wiped at the slot's next use (D-SEC-08) | Also wiped by the purge, so nothing stays at rest after lock or background (G5) |
| A18 | GPU atlas images | Cleared on `clear_glyphs` only with a frame; freed uncleared | The clear the wipe queues reaches the GPU with the purge's first present on background, or with the lock screen's frame on lock; cleared before the backend frees them (G5) |
| A19 | Swapchain images | Cannot be wiped by the app | The masked frame is presented into each image the presentation engine hands back, best effort (G5) |
| A20 | AccessKit tree | Dropped only when accessibility turns off | The adapter is replaced by a fresh one on every wipe (G1); its Java strings in the service's process cannot be wiped |
| A22 | `PlatformRequest::Copy` queued at `App` drop | Not wiped | Wiped by `App`'s drop (G8, backlog F-M10) |
| A25 | System clipboard | Cleared only on return | Cleared after 60 s while the process runs, by alarm when frozen (G4) |
| A29 | Panic message and payload | Printed to stderr (which is `/dev/null` in an app process, **verified**, §11.2); payload not wiped | Message never printed (G9). std still formats it into the payload before any hook runs (**verified**, §11.2); the payload is wiped when freed (G3) |
| A30 | Freed Rust heap | Not wiped | Wiped (G3) |
| B8 | Plugin error message | Not wiped | G3 (§6.8) |

## 4. How part S fits with the work already planned

| Planned item | Where it was planned | Part S |
| --- | --- | --- |
| `App::wipe_sensitive`, `TextPainter::wipe`, `Backend::purge` (backlog O-I1) | 2.5 spec §11.2 (part H) | **Delivers them** under those names, for the text and renderer layers. Part H extends `App::wipe_sensitive` with what it designs: the re-mask on lock (F-M11) and the `ui_channel` inbox (its question 6). One API, not two |
| The sensitive text element, `Navigator::reset` | Part H | Left to part H; G3 and G2 cover the element's layouts and freed copies once it exists |
| F-M10, queued requests wiped at `App` drop | Part H | **Delivers it** (G8) |
| O-M11, overlay protection; decision 16 | Part H; 2.5 spec §18 | **Delivers it** (G7), with a different mechanism than the spec's option (a), because the view filter does not reach the activity's touches (§18) |
| O-I6, the clipboard clear in the background; decision 12 | 2.5 spec §18 recommended moving it to milestone 3 | **Delivers it** (G4). The maintainer's approval of G4 answers decision 12 with "design it now". D-SEC-07's cost line and the open-decisions row change with it |
| A panic hook that logs the location only | Part I1a (2.5 spec §12, §14.3) | **Delivers the hook** (G9). Part I1a's fatal hook, which ends the session after a UI-thread panic, is a different thing and builds on it |
| CI | D-TEST-08: CI only on the public repository, from the release | G11 adds one job to this repository. It needs a decision entry that supersedes D-TEST-08 in part (§17, question 10) |

Part H's spec (not written) takes §5 and §7 here as given and answers its questions 1, 3 and 8 from them.

## 5. G3: a zero-on-free global allocator

### 5.1 Design

`framebind-android` gains one public type, in a new file `src/zero_on_free.rs` **(proposed)**:

```rust
/// A global allocator that zeroes every block before it frees it, over an inner allocator.
pub struct ZeroOnFree<A = std::alloc::System> { inner: A }

impl ZeroOnFree<std::alloc::System> {
    /// Over the system allocator (Scudo on Android 11 and later).
    pub const fn system() -> Self;
}
impl<A> ZeroOnFree<A> {
    /// Over `inner`, for an app that keeps an allocator of its own.
    pub const fn new(inner: A) -> Self;
}
unsafe impl<A: GlobalAlloc> GlobalAlloc for ZeroOnFree<A> { /* below */ }
```

Behaviour:

- `alloc` and `alloc_zeroed` go to the inner allocator unchanged.
- `dealloc(ptr, layout)` zeroes `layout.size()` bytes with `ptr::write_bytes`, then calls `zeroize::optimization_barrier` on that range, then frees. The barrier is an `asm!` statement that takes the pointer as input (zeroize 1.9.1, `barrier.rs`), so under LTO the compiler cannot remove the zeroing as a dead store before `free`. `zeroize`'s slice `zeroize` is not used: it writes one byte at a time with `write_volatile` (`volatile_set`, zeroize 1.9.1 `lib.rs`), which is slow for large blocks. `zeroize` is already a dependency of `framebind-android`.
- `realloc(ptr, layout, new_size)` never calls the inner `realloc`: it allocates the new block, copies `min(old, new)` bytes, zeroes and frees the old block. The system `realloc` may move a block and free the old one without zeroing it, or shrink in place and leave the tail outside the size a later `dealloc` reports. If the new allocation fails, it returns null and leaves the old block untouched, as `GlobalAlloc` requires.

How an app gets it: `app!` emits it.

```rust
framebind_android::app!(|| AppConfig::new(root));                 // installs ZeroOnFree::system()
framebind_android::app!(|| AppConfig::new(root), own_allocator);  // installs nothing
```

The first form expands to the exported function as today and to `#[global_allocator] static __FRAMEBIND_ALLOCATOR: ::framebind_android::ZeroOnFree = ::framebind_android::ZeroOnFree::system();`. The second form, for an app that sets its own `#[global_allocator]`, emits only the function; such an app keeps the protection by declaring `static A: ZeroOnFree<MyAlloc> = ZeroOnFree::new(MyAlloc);`. Two global allocators in one binary are a compile error, so a missed opt-out cannot pass silently.

**Superseded on 2026-11-22 by [D-SEC-09](../decisions.md#d-sec-09):** the maintainer decided that zeroing on free is on by default and that turning it off is explicit. `app!` has three forms: `app!(config)` (`ZeroOnFree` over the system allocator), `app!(config, allocator: Type = value)` (`ZeroOnFree` over the app's allocator) and `app!(config, zero_on_free = off)` (no allocator, a marker function the Gradle plugin refuses unless `framebind-app.properties` carries `security.off.zero-on-free = <reason>`, and a `zero_on_free=off` log line at start). The `own_allocator` form above was not built.

### 5.2 Why this shape

- **Emitted by `app!`, on by default.** The framework's first purpose is security apps; a protection an app must remember to add is missed. `app!` is already the one line every app crate has, and the `#[unsafe(no_mangle)]` it carries is the precedent for `unsafe` in its expansion (rule 9).
- **The type in `framebind-android`.** The `unsafe impl` needs a crate that allows `unsafe` (rule 9). The core, text, layout and widget crates forbid it. `framebind-render` allows it but is the renderer. The iOS host needs the same type; whether it moves to a shared crate then is §17, question 6.
- **Rejected: a framework crate setting the allocator.** A library that sets `#[global_allocator]` takes the choice away from every binary that links it and clashes with test allocators. The maintainer excluded it.
- **Rejected: only a type the app names.** (The `own_allocator` form named here was superseded by D-SEC-09 on 2026-11-22; §5.1.) It works, and it is what `own_allocator` apps do, but as the default it relies on every app author knowing.
- **Rejected: Scudo or Bionic options.** `nativeHeapZeroInitialized` zeroes on allocation, not on free (**verified**: `ApplicationInfo.java`, android-36 sources, "Enable automatic zero-initialization of native heap memory allocations"). Scudo has no free-time zeroing option (**verified**, plan task 1: `standalone/flags.inc` in AOSP's `platform/external/scudo` at `android16-release`, and in LLVM's `compiler-rt` at the NDK clang's base revision `2d287f51`, lists only `zero_contents` and `pattern_fill_contents`, both on allocation). Scudo's in-place shrink in `realloc` fills the freed tail only when such a fill mode is on (`combined.h`, same revision), which supports the `realloc` rule above. A manifest attribute would also cover only Android.
- **Rejected: delegating `realloc` to the system.** See above; it would leave copies.

### 5.3 Tests

- In `framebind-android`, the type is generic over its inner allocator. Unit tests wrap a recording fake whose `dealloc` checks that every byte it receives is zero before it records the free. No test reads freed memory. Cases: `dealloc` zeroes the whole size; `realloc` growing copies the old bytes and zeroes the old block; `realloc` shrinking copies the prefix and zeroes all of the old block; a failed `realloc` returns null and leaves the old block unwiped and valid; `alloc_zeroed` passes through. Each fails when its line is removed (guideline 65).
- `test_support::heap::Counting` calls `ZeroOnFree::system()` in place of `System`, so every `framebind-android` test runs on the wiping allocator. The counter stays the outer layer, so one `realloc` still counts as one operation and every pinned heap count stays as it is.
- `framebind-render`'s `alloc_count` keeps calling `System`: `framebind-render` cannot depend on `framebind-android` (guideline 22), and its own wipes are tested directly.
- The macro: a doctest of each `app!` form compiles; the second form with a user allocator compiles; a `compile_fail` doctest shows the first form beside a user allocator failing.
- Release code: one check with the NDK's `llvm-objdump -d` that the release library's `dealloc` path still calls `memset` (or zeroes inline) before `free`. No new tool.

### 5.4 Cost

- **Steady frames:** none. Rule 11 already means no heap operation then, and the existing heap-count tests pin it at 0.
- **Other frames:** each free costs a memset of the block. A fling or a spring writes signals and allocates (architecture's terms table), so the fling's frames pay for its frees; the plan measures the List page fling against the budget (`ui_avg_us` under 1,000) and against the native twin.
- **`realloc`:** no in-place growth. A growing `Vec` or `String` copies and wipes at each doubling, as `splice_secret` already does for secret buffers.
- **Memory:** zeroing touches every page of a block, including capacity that was reserved and never written; such pages are faulted in just before the free. The plan measures settled PSS against the 3 MB budget.

**Needs:** the maintainer's yes on §17 questions 6 (`app!` emits it, with `own_allocator`) and the type's place. No new dependency. No build-file change.

## 6. G2: layouts of revealed secrets wipe themselves

### 6.1 `TextLayout`, `Para` and `Run`

- `TextLayout` gains a private field `sensitive: bool`, set by `TextPainter::layout` from `TextStyle::sensitive` (the layout holds no style today: `wrap.rs`, `TextLayout`). A `Drop` for `TextLayout` overwrites, when `sensitive`, every line's glyph ids, glyph positions, caret offsets and x values, and its byte range. `Clone` keeps the flag, so a clone wipes too. `Rc<TextLayout>` shares in `TextContent::layouts` and the editor's painted layout wipe when the last one goes.
- `Para` (`wrap.rs`, private) gains the same flag, set by `Ctx::para` from `self.sensitive`, and a `Drop` that calls `Run::wipe` and overwrites `bounds` and `xs`. A sensitive paragraph never enters the cache (`wrap.rs`: `if !self.sensitive`), so it drops at the end of the layout.
- The cache path (`Cached::drop`) is unchanged.

`TextContent`'s doc (`element/text_content.rs`), which says cached layouts of a secret "are dropped unwiped", changes with it.

**Public API:** no new name. A `Drop` on a public struct with public fields is a breaking change for a caller that moves a field out (`let lines = layout.lines;`). No code in `framebind/` or `../mobile/` does that (grep, 2026-11-19); it gets a changelog line under "Unreleased (before 0.1.0)" (D-API-12) and a `D-API` entry. The derived `PartialEq` includes the new field, so a sensitive and a plain layout of the same text compare unequal; the plan checks the tests that compare layouts.

**Rejected:** a `TextLayout::wipe` method each owner calls (layouts are shared through `Rc`; an owner cannot know it holds the last one, and a missed owner is silent); a newtype for `glyphs` (a larger break).

### 6.2 The shaper's buffer

rustybuzz 0.20.1's `UnicodeBuffer` and `GlyphBuffer` keep `info` and `pos` behind a `pub(crate)` field. There is no public `reserve`, and `GlyphBuffer::clear` only truncates (`src/hb/buffer.rs`). No public call can overwrite the memory, and no test could observe such an overwrite, so an explicit wipe would be a check that cannot fail (guideline 65). The audit's claim that the buffer reallocates during `push_str` does not hold (§18): `push_str` sizes the buffer once to the text's length; reallocation can happen during shaping, when output grows. **G3 is the only cover for the shaper.** The shaper is not vendored to add a wipe: the move to harfrust is planned (D-TEXT-05), and a second vendored crate would need its own upkeep. An app that turns G3 off keeps this residue; the reference docs say so.

**Frame cost:** sensitive text only, and only when a sensitive layout drops (an edit, a re-mask, a width change). A revealed field at rest keeps its layouts and drops nothing. **Tests:** a test-only wipe counter in `framebind-text` (the pattern of `text_content.rs`: `WipeCount`): a sensitive layout and its clone wipe once at the last drop; a plain layout never wipes; a sensitive paragraph wipes at the end of its layout. **Needs:** the changelog entry; no approval beyond the gap's.

## 7. G1 and G5: one wipe for lock and background

### 7.1 What the wipe covers

`App::wipe_sensitive(&mut self)` **(proposed)**, in a new file `framebind-core/src/app/wipe.rs` (`app.rs` stays as it is apart from the call sites):

1. Everything `App::clear_text_caches` does today: announcements dropped and wiped, the paint walk's and hit lists' room released, the painter's paragraphs wiped, both CPU atlases wiped with a GPU clear queued (`TextPainter::clear_glyphs`), every element's cached layouts dropped (now wiped by G2 when sensitive), the accessibility copies wiped.
2. The App's spare scene is wiped (`Scene::wipe`, below) before it drops. `clear_text_caches` also gains this step.
3. A purge request is set for the host to take (`App::take_purge_request(&mut self) -> bool`, host-facing).

`TextPainter::wipe(&mut self)` **(proposed)** is the one call for step 1's text part: `clear_text_caches` then `clear_glyphs`, as part H named it.

`Scene::wipe(&mut self)` **(proposed)**, in `framebind-render`: each instance vector, the layer and clip lists are cleared, refilled with zeroed values to their capacity, passed through `zeroize::optimization_barrier` and cleared again. It allocates nothing (no growth past capacity) and needs no `unsafe`: the instance types are `bytemuck::Zeroable`.

The free function for app code, in `framebind-core` beside `reveal_focus_again` **(proposed)**:

```rust
/// Wipes what the app has shown: laid-out text, glyph atlases, accessibility copies and
/// recycled scenes, and asks the host to purge the renderer. Runs when the current handler,
/// effect or timer returns; the next frame lays out what is on screen again.
/// # Panics
/// Outside `Runtime::enter`, like the other runtime functions.
pub fn wipe_sensitive();
```

It sets a flag in the runtime's state; the `App` runs `wipe_sensitive` once the flush that the call happened in has finished (guideline 34: no tree borrow while user code runs). A second call before then does nothing more. This is how an `app!` app locks: its lock handler navigates to the lock screen and calls `wipe_sensitive()`.

### 7.2 The renderer purge

`Backend` (`framebind-render/src/backend.rs`) gains one method with a default that does nothing, so the trait change is additive:

```rust
/// What a purge does (a field bag, built with `..Default::default()`).
#[derive(Default)]
pub struct Purge {
    /// Uploads not drawn so far (the atlas clear a wipe queued), applied with the first present.
    pub uploads: Vec<TextureUpload>,
    /// How many times to present the last scene again (capped, below).
    pub presents: u32,
    /// Keep the last scene for a later redraw (the lock screen); otherwise wipe it too.
    pub keep_last: bool,
}

/// Wipes what earlier frames left in the backend's memory (see `Purge`).
fn purge(&mut self, purge: Purge) -> Result<(), RenderError> { Ok(()) }
```

`VulkanBackend::purge`, in order:

1. Presents the kept last scene `min(presents, image count − 1, PURGE_PRESENTS_MAX)` times, as forced draws (not the stale-only `redraw`), the first carrying `uploads`. With uploads and `presents` 0, it draws once. With no kept scene, the uploads stay queued for the next draw, as a skipped frame's do. A draw error ends the presents; the wipes below still run. A fatal error ends the backend as any draw does, and its `Drop` wipes.
2. `device_wait_idle`.
3. Wipes the instance ring whole (`HostBuffer::wipe`) and every staging slot's last upload (`staging::wipe_used_in_all`).
4. Wipes and drops the backend's spare scene, and the kept last scene unless `keep_last` (`Scene::wipe`).

The purge never clears the GPU atlases itself. The atlas clear travels as an upload, in order with the glyph uploads after it: on lock, the lock screen's packet carries the clear and then the lock screen's glyphs, and a purge-time clear after that packet would erase glyphs the CPU atlas counts as uploaded. On background, the clear is in `uploads` and reaches the GPU with the first present.

`Drop for VulkanBackend` clears both GPU atlas images (`cmd_clear_color_image`, the call `atlas_texture.rs` already records on a clear) in a one-off submission after its `device_wait_idle`, before it frees them (A18).

The sequence is pure logic over a `PurgeOps` trait (present the last scene, wait idle, wipe the ring, wipe staging, wipe the kept scenes), as `FrameLoop` is over `FrameOps`, so a fake records the order and a test fails when a step is removed. This answers the staging report's concern 2 for the new call sites; the Vulkan calls behind each step stay one line each. `frame.rs: record` is 140 lines (rule 19's limit is 60); the forced draw reuses it, so the plan splits it first, as a pure move.

`RenderThread::purge(&self, purge: Purge)` **(proposed)** hands the purge over as a message: the inbox gains one pending purge (a second purge before the first ran merges into it: uploads appended, the larger `presents` kept, `keep_last` only when both keep it). The render thread runs packets and purges in the order the UI thread handed them over: a packet submitted after a purge waits until the purge has run. This order matters: the purge's uploads hold the atlas clear, and a later packet's uploads hold glyphs drawn after it. The render thread's spare scenes freed after `drop_spare_scenes` (the epoch) are wiped as they drop.

### 7.3 When the wipe runs

| Event | Sequence | Who calls it |
| --- | --- | --- |
| The app goes to the background (`onStop` → `nativeForeground(false)`) | (1) `App::set_foreground(false)`: revealed secrets re-mask (existing). (2) One frame is drawn at once and the accessibility tree goes to the adapter (existing, `Host::foreground`). (3) `App::wipe_sensitive`. (4) `RenderThread::drop_spare_scenes`; the accessibility adapter is replaced by a fresh one, still active. (5) `RenderThread::purge` with the uploads taken from the painter (the atlas clear), `presents: PURGE_PRESENTS_MAX` and `keep_last: false`. (6) From now until `nativeForeground(true)`, `Host::frame` draws nothing and returns false, and `Host::next_deadline_ns` reports no deadline | `Host::foreground` |
| An app locks (a handler calls `wipe_sensitive()`) | The flag is taken after the flush; `App::wipe_sensitive` runs; the next frame lays out the lock screen and is submitted; then `Host` takes the purge request and calls (4) and `purge` with any uploads left, no presents and `keep_last: true`: the lock screen keeps its scene for a stale redraw after a rotation, and its atlas glyphs stay valid | `App`, then `Host::draw_frame` |
| Memory pressure (`onTrimMemory`) | `App::clear_text_caches` and the spare scenes, as today; no purge | `Host::trim_memory` |
| The surface goes (`surfaceDestroyed`) | The backend drops: it waits idle, clears the atlases (new), wipes the ring, staging and scenes | `Host::detach` |

Step (6) is the host contract's "No GPU work and no frames in the background" (`host-contract.md` §13), made true while the surface lives on after `onStop`. Without it, a frame drawn in the background would lay the text out again and refill the caches the wipe emptied. Timers and stepped animations wait; on return, `onStart` asks for a frame (existing) and time steps are capped (`MAX_STEP_NS`). Plugin work still runs in the background: today, with a surface, it is delivered at the start of a frame (`Host::next_deadline_ns` reports "now" while it waits); with no surface, `HostActivity.scheduleFrame` posts a delivery instead (`deliverSoon`). In the background the host takes the no-surface path whatever the surface: `next_deadline_ns` reports none, and `scheduleFrame` posts the delivery when the activity is stopped or has no surface (one condition in `HostActivity.kt`), which runs `Host::deliver_plugin` without a frame. What a delivery changes is painted on return. Part H's timed sign-out (2.5 spec §10.6, iii) depends on this path.

**Setting.** `AppConfig::keep_text_in_background(self) -> Self` **(proposed)** turns steps (3) to (5) and the frame block off for an app that shows nothing sensitive and wants the fastest return. The default wipes (§17, question 1).

**Changed 2026-12-05 (the maintainer):** on lock the purge presents the lock screen `PURGE_PRESENTS_MAX` (built as `MAX_PURGE_PRESENTS`, 2) times, with `keep_last: true`, in place of "no presents" in the table above, so no older frame of the vault stays in another swapchain image (D-SEC-10).

### 7.4 What "clear" covers, and what it leaves

| Layer | Wiped by the wipe | Left |
| --- | --- | --- |
| Painter paragraphs, CPU atlases | Yes (existing `clear_text_caches`, `clear_glyphs`) | |
| Element layouts, editor's painted layout | Dropped; sensitive ones wiped (G2) | Plain layouts' freed memory: G3 |
| Accessibility copies in `App` | Yes (existing) | |
| AccessKit adapter tree | Replaced; the old one drops (its strings freed: G3) | Copies in the accessibility service's process (§15) |
| App spare scene, render-thread spares, kept scene, backend spare | Wiped (`Scene::wipe`) | |
| Instance ring, staging | Wiped after idle | |
| GPU atlases | Cleared by the queued clear, which reaches the GPU with the purge's first present (background) or the lock screen's frame (lock); cleared again before the backend frees them | |
| Swapchain images | Masked frame presented into each image handed back | Images the presentation engine did not hand back; buffers in SurfaceFlinger (§15) |
| The app's own signals (a decrypted note in a `Signal<String>`) | Not touched | The app's (part H's sensitive text element) |

**Changed 2026-12-05 (the maintainer):** on lock too, the lock screen is presented into each swapchain image handed back, up to 2 more, best effort, as the masked frame is on background (§7.3).

### 7.5 Cost

- At rest: nothing. The wipe is one event-driven call; the purge is one message; neither schedules a frame or a timer (rule 11, D-PERF-04).
- On background: one existing masked frame, up to `PURGE_PRESENTS_MAX` (2) re-presentations of it (the first with the atlas clear), one `device_wait_idle`, and memsets of the ring (4 MiB) and staging's used bytes. Measured on the phone.
- On lock: the frame of the lock screen, then the purge without presents; the lock screen's scene is kept.
- **The first frame after return** lays out every visible text again, rasterises its glyphs and uploads them. That frame is the cost of this design; the plan measures it on the List page and the Fields page against the native twin's first frame after return, and records the numbers in the decision.

### 7.6 Tests and phone checks

- `framebind-core`: `wipe_sensitive()` inside a handler runs after the handler (a probe in the handler sees the caches intact); it empties the painter's paragraph count, the atlases and the spare scene; it sets the purge request once; a second call adds nothing; outside the runtime it panics with the named message.
- `framebind-render`: `Scene::wipe` leaves every vector empty with its capacity, and allocates nothing (`alloc_count`); the purge sequence over a fake `PurgeOps` in order, with each step's removal failing a test; presents capped at the image count minus one and at `PURGE_PRESENTS_MAX`; uploads with no kept scene stay queued.
- `framebind-android` (`host/tests/`): background runs the wipe and the purge after the masked frame (fake backend records order); a frame asked for in the background draws nothing and allocates nothing; no deadline is reported in the background; return draws; a packet submitted after a purge is drawn after it; a lock via `wipe_sensitive()` purges after the lock screen's packet, keeps the lock screen's scene, and the frame after the purge still draws the lock screen's glyphs; a stale redraw after a lock purge draws the lock screen; a plugin delivery in the background runs its handler with frames blocked and the surface alive; `keep_text_in_background` keeps today's behaviour; steady frames still allocate 0.
- Phone: the purge's cost on background; the first frame after return; that the surface goes after `onStop` (the staging report's open check); that nothing draws between `onStop` and `surfaceDestroyed`.

**Needs:** the maintainer's yes on §17 questions 1 and 3. Public API added: `wipe_sensitive`, `App::wipe_sensitive`, `App::take_purge_request`, `TextPainter::wipe`, `Scene::wipe`, `Backend::purge`, `Purge`, `AppConfig::keep_text_in_background`. Host contract §13 and §19 change.

## 8. G4: the clipboard clear when the user never returns

### 8.1 What happens today

`Clipboard.copy` marks a revealed secret's clip sensitive on API 33+ and posts a clear 60 s later (`Clipboard.kt`). `clearIfOurs` reads `primaryClipDescription` and returns early when it is null (`Clipboard.kt`, the `?: return`). An app without input focus gets null from that read (**verified**: `ClipboardManager.java`, android-36 sources: "If the application is not the default IME or does not have input focus this return null"). So the clear does nothing while the user is in another app, and runs only when the user comes back (`clearExpired` on resume and focus). Two more limits: a process frozen in the background runs no handler (backlog O-I6), and leaving the app is when a copied password is most likely pasted, so clearing at `onStop` defeats the copy.

### 8.2 Design

1. **Blind clear.** When the description cannot be read, `clearIfOurs` calls `clearPrimaryClip()` without the timestamp check, then forgets the clip. `clearPrimaryClip` carries no focus note in its javadoc. In AOSP it checks only the write app op, and writing is allowed without focus (**verified**: `ClipboardService.java`, `clearPrimaryClip` and `clipboardAccessAllowed`, AOSP `android16-release`); that HyperOS keeps this is **(to verify)** on the phone (task 12).
2. **A backstop that survives the freezer.** When a sensitive clip is copied, `Clipboard` also sets one inexact alarm, `AlarmManager.set(ELAPSED_REALTIME, copiedAt + 60 s, …)`, to a broadcast receiver of the host, `ClipClearReceiver` **(proposed)**, declared in `:host`'s manifest with `android:exported="false"`. The alarm's delivery starts or thaws the process; the receiver runs the same clear (blind when it cannot read). The intent carries the clip's timestamp, which is not secret, so a process started fresh still knows the clip. A later sensitive copy replaces the alarm (one request code); a clear that already ran cancels it. An inexact alarm needs no permission.
3. **No secret clip below API 33.** Below API 33 `Clipboard.copy` refuses a sensitive copy and returns false. The reason, as checked (plan task 1): the system shows no copy preview below API 33 (it starts in Android 13, developer guide "Copy and paste"), and an app can still attach the `android.content.extra.IS_SENSITIVE` extra there (`ClipDescription.setExtras` is API 24; the named constant is API 33), but no part of the system honours it there, and whether a keyboard's or an OEM's clipboard history hides a marked clip is **(to verify)** per keyboard (an API 32 emulator check). Clipboard history that keeps the text is the risk the refusal removes. The core is unchanged: the host answers the copy as refused, as it does today for a clip too large. A cut of a secret does not exist (the one-secret rule).

**Tradeoff, stated for the user:** a blind clear may also clear something the user copied in another app after copying the secret and before the clear ran. The inexact alarm (**verified**, plan task 1: `AlarmManager.java` and AOSP's `AlarmManagerService.java`) is due 60 s after the copy and runs within 75% of that delay after it, so between 60 s and 105 s, while the phone is awake. An `ELAPSED_REALTIME` alarm does not wake the phone: one that falls due while the phone is asleep runs at the next wake (a phone with its screen off is not always asleep, for example on a charger). In Doze it waits for a maintenance window, and app standby buckets limit how many alarms an app gets an hour. The clip stays until then; the system itself clears a clip after one hour where the device keeps the AOSP default (`ClipboardService.java`, `DEFAULT_CLIPBOARD_TIMEOUT_MILLIS`). Below API 33 a revealed secret cannot be copied at all.

**Rejected:** clearing at `onStop` (the moment the user pastes elsewhere); an exact alarm (`SCHEDULE_EXACT_ALARM` is a special permission the user grants on API 33+, and `USE_EXACT_ALARM` is for alarm and calendar apps); a short foreground service (a notification, a permission per service type on API 34+, and limits on starting one from the background); WorkManager (a new dependency, and also inexact); keeping today's clear-on-return only (the maintainer asked for a clear without a return).

**Frame cost:** none; all of it is Kotlin outside frames. **Tests:** the decision (clear, keep, clear blindly, refuse) moves into a pure Kotlin function of the API level, the focus read, the serial and the clock, with JVM unit tests (`:host:testDebugUnitTest`), each failing when its branch is removed. **Phone:** a revealed secret copied, then another app opened for 2 minutes, then a paste there (empty); the same after `adb shell am kill`; the blind clear's removal of a later clip, recorded as the tradeoff; API 30 to 32 on the emulator: Copy refused. **Needs:** a manifest change in `:host` (every app gets the receiver), the maintainer's yes on §17 question 4. Part A's merged-manifest check accepts a non-exported receiver.

## 9. G6: a secret field over a plain buffer

Today `secret_field(buffer)` takes any `Signal<EditBuffer>`; its doc says the buffer "should come from `EditBuffer::new_secret`" (`field.rs`). Over a plain buffer the keyboard still gets bullets (the kind decides that), but the text is not wiped on edit, replace or drop.

**Design.** The core turns the buffer secret itself. `EditBuffer::make_secret(&mut self)` **(proposed)** moves a plain buffer's text into a new `String` of the same length, wipes the old one and sets the flag; on a secret buffer it does nothing. The core calls it on a text input whose kind holds a secret (`InputKind::Secret`, the kind half of `InputKind::holds_secret`) when the field takes the keyboard (`StartInput`) and before every edit it applies: the keyboard's (`App::keyboard_edit`), the field's commands, cut and paste. The plan lists each `buffer.update` in the core's text-input paths and routes them through one helper. The one-secret rule is unchanged: after the call, the kind and the buffer agree. Copies the plain buffer made before (a reallocation while the app filled it) are covered by G3.

**Built (2026-12-05):** the calls are in the flush's `report` step, `keyboard_edit`, before a menu action reaches `on_menu` and in `confirm_copy`, and the widget calls `make_secret` before a one-line field collapses a line break (the plan's list of buffer writes is in its task 10 notes). A cut from a field of a secret kind is refused: the flush withdraws the queued copy and `confirm_copy` keeps the text.

**Rejected:** a `debug_assert!` in `secret_field` (release builds stay open, and guideline 46 does not allow it as the only check); a constructor that owns `EditBuffer::new_secret()` (a signature change, and an app that sets a new plain value into the signal later is back to the trap); a panic on a plain buffer (an app's slip ends the app in release).

**Public API:** `EditBuffer::make_secret`. The widget's doc changes. **Frame cost:** one check per edit; one copy at the first edit of a plain buffer. **Tests:** a secret field over `EditBuffer::new("abc")` reports `is_secret()` after focus and after the first typed character; a text field over a plain buffer stays plain; the gallery's Fields page test covers the widget (rule 13).

## 10. G7: overlays and tapjacking

### 10.1 Why the audit's first fix does not work here

Touches reach Rust from `HostActivity.onTouchEvent` (`HostActivity.kt`). `Activity.dispatchTouchEvent` calls `onTouchEvent` when the window's views do not consume the event (android-36 `Activity.java`). `View.setFilterTouchesWhenObscured` makes the view's own dispatch drop an obscured event (`View.onFilterTouchEventForSecurity`); the view then reports it as not consumed, and the activity receives it anyway. The view filter also checks only `FLAG_WINDOW_IS_OBSCURED`, never `FLAG_WINDOW_IS_PARTIALLY_OBSCURED` (both read in android-36 `View.java` and `MotionEvent.java`).

### 10.2 Design

1. **Rust decides.** `nativeTouch` gains the event's flags (`MotionEvent.getFlags()`), passed as they are. `Host` keeps two bits, `FLAG_WINDOW_IS_OBSCURED` (`0x1`, API 9) and `FLAG_WINDOW_IS_PARTIALLY_OBSCURED` (`0x2`, API 29) (**verified**: `javap -constants` on the android-36 `android.jar`, and `api-versions.xml`; the NDK's `input.h` names only `0x1`), and ignores the rest (guideline 38).
2. **Default policy.** A pointer whose `DOWN` arrives with the window obscured starts no gesture: the host drops that pointer's events until its `UP`. A dropped `DOWN` still ends a gesture an earlier `DOWN` left open, with a `Cancel`, and leaves a held accent alone. A pointer that started clean and then arrives obscured is cancelled (the app gets `Cancel`, which ends every pointer's gesture) and its later events are dropped. Partly obscured events pass: the overlay is elsewhere on screen. The platform computes the flags when a pointer goes down and keeps them for the gesture (AOSP `android16-release`, `InputDispatcher.cpp` and `TouchState.cpp`, read 2026-12-05; the plan's task 13 note quotes the lines), so a single finger stays clean from `DOWN` to `UP`; a pointer arrives "clean, then obscured" only when a second finger goes down under a covering window, which marks the window's later events. The host handles the case in any event, which costs nothing.
3. **Opt-out.** `AppConfig::accept_obscured_touches(self) -> Self` **(proposed)** turns the policy off, for an app whose users rely on screen dimmers or chat bubbles.
4. **Hidden overlays.** On API 31+, `HostActivity.onCreate` calls `window.setHideOverlayWindows(true)` when the app holds `android.permission.HIDE_OVERLAY_WINDOWS` (`checkSelfPermission`). An app opts in by declaring the permission in its manifest and listing it in its `framebind-app.properties`. The permission's protection level is "normal", so it is granted at install, and it exists from API 31 (**verified**: AOSP `android16-release` `core/res/AndroidManifest.xml`; `api-versions.xml`). `setHideOverlayWindows` throws `SecurityException` without it (android-36 `Window.java`), so the permission check before the call is required. With it, other apps' non-system overlay windows disappear while the app is in front; that removes the partly-obscured case for them too.

| API level | What protects |
| --- | --- |
| 30 | The flag policy only; Android 30 does not block touches through other apps' overlays |
| 31 to 36 | Android blocks touches that pass through another app's untrusted window, except overlays of one app whose combined opacity is at most 0.8 (**verified**: android-36 `WindowManager.java`, `FLAG_NOT_TOUCHABLE`; `InputSettings.java`); the flag policy drops what still arrives obscured; hidden overlays when the app declares the permission |

**Rejected:** `HostView.filterTouchesWhenObscured` (§10.1); the check in Kotlin (policy belongs in Rust, D-ANDROID-01); a per-element refusal of partly obscured taps (a new core API; worth it with the confirm dialogs of milestone 3, §17 question 5); the 2.5 spec's option (a) as written (it relied on the view filter on API 30).

**Frame cost:** two bit tests per touch event. **Tests:** host tests with synthetic flags: obscured down dropped, clean down then obscured move cancelled, partly obscured passes, unknown bits ignored, the opt-out keeps today's behaviour; the JNI signature in `RustBridge.kt`. **Phone:** needs an app that draws an overlay; if none is on the phone, the check is recorded as not run. **Needs:** the gallery's manifest and `framebind-app.properties` if the gallery opts in (§17 question 5); the JNI change is internal.

## 11. G8 and G9: small copies and panic messages

### 11.1 G8: which copies still get an explicit wipe with G3

`ZeroOnFree` wipes every freed Rust block, so an explicit wipe is defence in depth. The rule: **an explicit wipe stays where the bytes are secret by the framework's own rule (rule 8, guideline 37) or come from a secret field's path**, because an app may turn G3 off (`own_allocator` without `ZeroOnFree`), the iOS host has no such allocator, and the library crates' tests run without it. Everything else relies on G3.

| Item | Explicit wipe | Why |
| --- | --- | --- |
| `ImeEdit` text dropped when no field has the keyboard (`App::ime_edit`'s early return) | Yes: wiped on that return | Keyboard text, possibly typed into a secret field a moment before. A `Drop` on `ImeEdit` was rejected: it is a public exhaustive enum, and the core itself moves `text` out of it (`run_ime_edit`), which a `Drop` forbids |
| `PlatformRequest::Copy` text queued when the `App` drops (backlog F-M10) | Yes: `App`'s drop takes the outbox and wipes each copy's text | A revealed secret. A `Drop` on `PlatformRequest` was rejected for the same reason: the host's encoder moves out of it |
| The dead-key accent and the composed character (`host.rs`: `accent.to_string()`, `c.to_string()`) | Yes, by allocating nothing: the character is encoded into a stack buffer (`char::encode_utf8`) that is wiped after the call | A hardware keyboard's character in a password; no heap copy is better than a wiped one |
| The plugin error message (`lib.rs`: `String::from_utf16_lossy`) | No: G3 | `PluginCall.error` lets a plugin put any text there, but its doc and `Plugin.kt` say it is never a payload; the host itself sends only an exception's class name. A `Drop` on `PluginError` would break callers that match on it |
| Panic payloads | No: G3 (open for the maintainer) | §11.2 keeps the message out of every log, but std has already formatted it into the payload `String` before the hook runs (plan task 1), and `drop_panic_payload` drops that `String` unwiped, so without G3 it stays in freed memory. An option for the maintainer: `drop_panic_payload` wipes a `String` or `&'static str` payload's bytes when it can downcast it (a `String` it owns; a `&'static str` cannot be wiped). Not decided here |

### 11.2 G9: the panic hook

A library that sets a panic hook sets a process global, so the hook belongs to the host, which owns the process on Android as it owns JNI. `framebind-android` installs it once (`std::sync::Once`), first thing in `nativeCreate`, before the app is built.

- **What it prints:** one logcat line, `panic_at=<file name>:<line>`. The file name only, never its directory: a path from the build machine carries a home folder. Never the message (which can quote a character of a secret, **verified** in the 1.99.0 `core/src/str/mod.rs`: "it is inside {ch:?}"), never the thread name. It formats into a fixed stack buffer and allocates nothing itself.
- **What it does not change** (**verified**, plan task 1): std formats a formatted panic's message into a heap `String` before any hook runs (Rust 1.99.0 `std/src/panicking.rs`: `FormatStringPayload::fill`, called by `get`, which the hook call passes), and with unwinding that `String` is the payload `drop_panic_payload` frees, wiped by G3. Today's default hook writes the message to file descriptor 2, which in an app process is `/dev/null` (AOSP `android16-release`: init's `SetupStdio` in `init/service_utils.cpp` for a service with no console, which zygote is, and apps inherit zygote's descriptors), so the message reaches no log on a phone today; the hook adds a location line to logcat and keeps the message out when a host or a `wrap.sh` sends stderr to a log. Built with `panic = "abort"`, std also copies the message to `android_set_abort_message` (`panic_abort/src/android.rs`), which a tombstone prints; neither workspace sets `panic`, and the plan's task 11 adds a line to the host's docs that an app keeps unwinding **(proposed)**.
- **Who replaces it:** an app that sets its own hook later replaces this one; the host's docs say that it then owns rule 7. Part I1a's fatal hook (`App::set_fatal_hook`) is called by the host after a caught UI-thread panic; it is a different mechanism and keeps working.
- **Tests:** the hook is not installed in any test binary (it would hide the messages of failing tests). The line's formatter is a pure function, tested on the host: a path gives its file name, a long name is cut to the buffer, and it allocates nothing (`test_support::heap::ops_here`). The install call in `nativeCreate` is compiled by the NDK clippy line.

**Frame cost:** none. **Needs:** nothing beyond the gap.

## 12. G10 and G11: fuzzing and dependency checks

### 12.1 G10: fuzz targets

- **Tool:** cargo-fuzz 0.13.2 with libfuzzer-sys 0.4.13 and arbitrary 1.5.0 (versions on crates.io and in this machine's registry on 2026-11-19), on a dated nightly toolchain pinned in `fuzz/rust-toolchain.toml` (`nightly-2026-11-15` proposed): libFuzzer's coverage needs nightly-only compiler flags, and the workspace stays on 1.100.0.
- **Place:** `framebind/fuzz/`, its own Cargo package with its own `[workspace]` table, lock file and the root's `[patch.crates-io]` entry for the vendored adapter (needed by every workspace that depends on `framebind-android`), so nothing in it reaches the framework's build, `cargo deny` of the workspace, or an APK.
- **Targets:** `codec_reader` (`framebind_core::plugin::codec`, public), `fonts_xml` (`framebind-text`, crate-private), `colr` (the COLRv1 paint walk, crate-private), `ime_edit` and `decode_utf16` (`framebind-android`, private modules). The private ones are reached through a `#[cfg(fuzzing)] #[doc(hidden)] pub mod fuzz_entry` in each crate: cargo-fuzz builds with `--cfg fuzzing`, so the entries exist only in fuzz builds and never in the public-API lists. The root `Cargo.toml` declares the cfg for the `unexpected_cfgs` lint (`check-cfg = ['cfg(fuzzing)']`).
- **Seeds:** `plugins/codec-vectors.txt`, the text crate's fonts.xml fixtures, the system's emoji font for `colr`.
- **Use:** run by hand for a fixed time (`cargo fuzz run <target> -- -max_total_time=600`). A crash becomes a unit test in the stable workspace first (rule 6), then the fix.

**Needs:** the maintainer's yes on the exact versions and the nightly date (rule 3, §17 question 9), and on the one line in the root `Cargo.toml` (rule 4).

### 12.2 G11: CI and Gradle dependency verification

- **CI:** a workflow file `.github/workflows/framebind.yml` at the repository root, on pull requests and pushes that touch `framebind/**` and weekly (new advisories appear without a code change). Job one: `cargo install cargo-deny --version 0.20.2 --locked`, then `cargo deny check` in `framebind/`. Job two: `./gradlew --dependency-verification strict :host:testDebugUnitTest :plugin-demo:testDebugUnitTest` in `framebind/android`, on JDK 17. `permissions: contents: read`; actions pinned by full commit SHA, chosen when the file is written; no secrets.
- **Gradle:** `android/gradle/verification-metadata.xml`, written with `./gradlew --write-verification-metadata sha256` over the tasks that resolve every configuration the build uses (both APKs, the unit tests, build-logic's tests). SHA-256 only: PGP keys would need key servers at build time. The root file covers the included `build-logic` build, and a file of `build-logic`'s own would be ignored (**verified**: Gradle 9.9.0 user guide, "Securing dependencies", "Scope of Dependency Verification"), so one file covers every root build. Run with `-p build-logic` (how part A runs build-logic's own tests), `build-logic` is the current build and the root file does not apply: its tests run under verification either from the root build or with a second file in `android/build-logic/gradle/` (plan task 17 decides). The benchmarks project and the first-party app's Gradle project are separate roots and get their files in their own work.
- **Decision:** D-TEST-08 keeps CI off this repository until the public release. This job supersedes it in part (§17 question 10).

**Needs:** the maintainer's yes on the workflow file and the action SHAs (rules 3 and 4).

## 13. G12 and G13: memory tagging and locked pages

### 13.1 G12: `memtagMode`

`android:memtagMode` takes `off`, `default`, `async` or `sync` (`ApplicationInfo.MEMTAG_*`, android-36). It is the app's manifest, not the framework's.

- **The gallery:** `async` in release builds, `sync` in debug builds, through one manifest placeholder set per build type in `android/gallery/build.gradle.kts`. Async costs little at run time; sync reports the faulting access exactly, which debug builds want.
- **What build-logic enforces:** a release variant names `memtagMode` explicitly, any value, `off` included, in the merged manifest and in the app module's own manifests (the manifest merger copies a library's value in when the app sets none, so the merged manifest alone cannot show that the app chose). A missing attribute fails the build through `FailureMessage.of(file, "application.android:memtagMode", …)`. It offers no default and writes nothing (the convention checks, it does not generate: 2.5 spec §4.4). This follows the `FLAG_SECURE` check: an app may turn a protection off, but not by forgetting it.
- **Where it acts:** only on phones that run with MTE turned on (**verified**: the NDK guide "Arm Memory Tagging Extension" lists Pixel 8 to Pixel 10 models, some behind Developer options > Memory Tagging Extension; android-36 `AdvancedProtectionManager.java` has the feature "ENABLE_MTE"). It catches memory-safety bugs in the `unsafe` and C paths; it wipes nothing. The test phone (Poco X8 Pro, MediaTek MT6899, Android 16, HyperOS 3.0) has no MTE: no `mte` in `/proc/cpuinfo`, `ro.arm64.memtag.bootctl_supported` empty. On it, the plan checks the manifest value and the build rule only; a run with tags needs a Pixel 8 or newer. HWASan is the nearest check on a phone without MTE (Android 14 and later run a debuggable app under it through `wrap.sh`, NDK guide "HWAddress Sanitizer"), but it needs a nightly Rust (`-Zsanitizer=hwaddress`; the `-Z` flags are refused on 1.99.0) and a `wrap.sh` in the APK, so it is a separate item for the maintainer (rules 3 and 4).

**Needs:** a Gradle change in `:gallery` and a build-logic rule (rule 4), after part A's merged-manifest fix round lands (§17 question 7). Built on 2026-12-05 as task 14 ([D-SEC-17](../decisions.md#d-sec-17)); the rule also checks each `<process>`'s mode against the application's (a process's `default` means unset and is not compared), which this section does not mention.

### 13.2 G13: locked pages for secret buffers

A `String` cannot live in a custom arena on stable Rust (the allocator API is unstable), and `framebind-text` forbids `unsafe` and platform names (rule 9, guideline 23). So the text crate asks a port to lock the pages that hold a secret buffer's bytes, wherever the allocator put them.

- **Port**, in `framebind-text/src/secret_memory.rs` **(proposed)**:

```rust
/// Keeps pages in RAM (out of swap) for a host that can.
pub trait PageLock: Send + Sync {
    /// Locks the pages under `start..start + len`; false when it cannot.
    fn lock(&self, start: usize, len: usize) -> bool;
    /// Undoes one `lock` of the same range.
    fn unlock(&self, start: usize, len: usize);
}
/// Installs the process's page lock once; false when one is installed already.
pub fn install_page_lock(lock: &'static dyn PageLock) -> bool;
/// Whether secret buffers are kept in RAM.
#[non_exhaustive]
pub enum LockedMemory { NotAvailable, Locked, Partial }
pub fn locked_memory() -> LockedMemory;
```

Addresses cross as numbers (`String::as_ptr() as usize`), which needs no `unsafe`. `framebind-core` re-exports `locked_memory` and `LockedMemory` for apps.
- **Users:** a secret `EditBuffer` locks its `String`'s capacity when it first allocates and after each regrowth in `splice_secret` (new block locked, old block wiped then unlocked), after `make_secret` (G6), and in a clone; it wipes then unlocks on drop. Plain buffers never call it.
- **Host:** `framebind-android/src/page_lock.rs` **(proposed)** implements it with `mlock` and `munlock`, declared in an `extern "C"` block as `mapped_file/mmap.rs` declares `mmap`. `mlock` does not nest, so the host counts locks per page in a map bounded by `MAX_LOCKED_PAGES` (64) and by `RLIMIT_MEMLOCK` read once at install (`getrlimit`). A request that would pass the bound, or an `mlock` that fails, is refused as a whole; the buffer works unlocked and the status reads `Partial`. Nothing fails, nothing panics, nothing is logged per call. One line at install gives the limit as a number (`memlock_kib=…`), which rule 7 allows.
- **Why it is worth it:** on phones that swap to flash ("RAM extension", **(to verify)** on the test phone with `/proc/swaps`), an unlocked page holding a password can be written to storage. Zram keeps compressed copies in RAM. A locked page is never paged to swap, and zram is a swap device (**verified**: `mlock(2)` on man7.org; the kernel's `zram.rst`), so a locked page enters neither. AOSP sets `RLIMIT_MEMLOCK` to 64 KiB, soft and hard, in `init.rc` (**verified**, `android16-release` `rootdir/init.rc`: `setrlimit memlock 65536 65536`), and apps inherit it; the test phone's value is **(to verify)** (an OEM can change it). 64 KiB is 16 pages of 4 KiB (the test phone) but 4 pages of 16 KiB, so the host reads the page size at run time and counts the bound in bytes. It is enough for the secret buffers of a few fields.
- **Rejected:** `madvise(MADV_DONTDUMP)` (Android writes tombstones from `crash_dump` through `ptrace`, not kernel core dumps, with 256 bytes around each register: **verified**, AOSP `debuggerd/crash_dump.cpp` and `libdebuggerd/tombstone_proto.cpp`, source.android.com "Diagnosing native crashes"); `mlockall` (passes the limit at once); a public lock type for an app's own keys (§17 question 8: `memento-core`'s keys can use the same port later; 0.1 keeps the surface small).

**Frame cost:** a syscall only when a secret buffer grows or drops. **Tests:** `framebind-text` with a recording fake port (growth locks new and unlocks old, drop unlocks after the wipe, a refusal reads `Partial`, no port reads `NotAvailable`, a plain buffer never calls); `framebind-android`'s page counting as pure logic (overlap, the bound, unlock to zero). **Phone:** the status after typing a password; the logged limit. **Needs:** the maintainer's yes on §17 question 8. New public names: `PageLock`, `install_page_lock`, `LockedMemory`, `locked_memory`. Built on 2026-12-05 as task 15 ([D-SEC-18](../decisions.md#d-sec-18)); `secret_memory` is a private module whose four public items are re-exported at the root, `LockedMemory` is `Partial` only while a refused block is alive, and the lock is also taken in `collapse_line_breaks`.

## 14. Rules applied, and `TextValue`

### 14.1 `TextValue` never carries a secret

Part K's `TextValue` (`framebind-widgets/src/text_value.rs`) holds label text as a `&'static str`, an `Rc<str>` or a closure. Its doc already says it is for labels, is not wiped on drop, and reaches the accessibility tree. The rule stays as it is, with no new flag (guideline 37): **a `TextValue` never carries text that `InputKind::holds_secret` or `TextStyle::sensitive` would cover.** A secret goes in a field whose kind holds a secret; decrypted content goes through part H's sensitive text element. With G3 its freed copies are wiped like any other, which does not make it a place for secrets: an `Rc<str>` lives as long as the widget, and the accessibility tree reads it. The component contract gains this sentence.

### 14.2 AGENTS.md rules

| Rule | How part S keeps it |
| --- | --- |
| 7 | New log lines carry numbers or a file name and line only (`panic_at=`, `memlock_kib=`); Kotlin adds no log; the new `Debug`-bearing types print lengths |
| 8 | Explicit wipes stay where the bytes are secret (§11.1); the one-secret rule is unchanged (G6 aligns the buffer with the kind) |
| 9 | New `unsafe` only in `framebind-android` (`ZeroOnFree`, `page_lock.rs`, the hook's logcat call) and `framebind-render` (the purge's Vulkan calls), each with `// SAFETY:` |
| 11 | No new per-frame work; the wipe and purge are events; the background frame block removes frames, never adds one; each new path has a heap-count test and a no-frame-at-rest test |
| 12 to 14 | Every new public name in its list; `framebind-android` has no list (R-PKG-6), so `reference/framebind-android.md` records `ZeroOnFree`, `AppConfig::keep_text_in_background`, `AppConfig::accept_obscured_touches` and the `app!` forms |
| 17 | §16.3 |
| 18, 19 | `app.rs` takes no new code beyond call sites (`app/wipe.rs`); `record` is split before the purge reuses it; tests in their own files |
| 22 to 25 | The purge goes through the `Backend` port; the page lock is a port; no platform name in core or text |
| 36 | §16.1 |

## 15. What the framework cannot protect

This section is written for the public security page (`docs/security.md`), as it stands after part S. Several lines rest on platform behaviour the audit marked as believed; plan task 1 checks each against a source or on the phone, and task 18 softens or drops a line whose check does not confirm it.

Framebind wipes the copies of your secrets that it makes, keeps them out of logs, and limits how long they stay in memory. It runs inside an operating system and next to other apps, and some copies are out of its reach. On Android:

- **The keyboard.** The keyboard app sees every character you type. Framebind asks it not to learn or suggest from secret fields; a keyboard may ignore that request. The text passes between the keyboard and the app through system memory the app cannot clear.
- **Stack slots.** A character typed on a hardware keyboard is encoded into a stack buffer that Framebind wipes after the edit. It also passes through other stack slots (the JNI arguments, the key event) that nothing wipes, until later calls overwrite them.
- **Java strings.** Text that passes through the Android runtime as a string cannot be wiped: what the keyboard sends, what you paste, what you copy, what accessibility services read, and text a plugin decodes as a string.
- **Java arrays.** Framebind zero-fills byte arrays that held sensitive data. The runtime's garbage collector can move an array and leave an older copy behind for a time; in the Android 16 runtime source the collectors clear the space they moved from when the collection ends (plan task 1, read in part; task 18 settles the public wording).
- **The clipboard.** A copied secret lives in a system service and in any clipboard-history app or keyboard that read it. Framebind marks it sensitive (Android 13 and later), clears it about a minute after the copy even when you do not come back to the app (later when the phone sleeps or saves power: §8.2), and refuses to copy a revealed secret on older versions. It cannot recall a copy another app already made.
- **Accessibility services.** An active accessibility service receives the text of a revealed secret in its own process. Android 14 and later limit this to real accessibility tools; Android 11 to 13 do not.
- **The screen.** The final pixels belong to the system's compositor. Framebind blocks screenshots, screen recording and the app-switcher preview (`FLAG_SECURE`), and draws the masked screen when the app leaves. The masked screen is drawn at `onStop`, after Android has taken the app-switcher preview, so it does not reach the preview: in a build that allows screenshots the preview shows the screen as it was, a revealed secret included (seen on the Poco on 2026-12-05; the maintainer chose to state the limit, not to change it). It cannot stop a person looking or a camera, and a rooted phone can get around `FLAG_SECURE`.
- **Root and live memory.** A rooted phone, or a forensic tool on a phone unlocked since it started, can read the app's memory while it runs. Wiping shortens how long data is there; it does not stop a reader who is already inside.
- **Crashes.** A native crash report can hold the bytes that were in use at that moment.
- **Freed graphics memory.** Framebind clears its glyph textures before it frees them. Whether the graphics driver clears other freed memory before giving it to another app depends on the driver.
- **Swap.** On phones that swap memory to storage, Framebind keeps the pages of secret text fields in RAM where Android's limit allows, and reports when it could not. Other memory can be swapped.
- **Overlays on Android 11.** Framebind ignores touches that arrive while another app's window covers the app. On Android 11 an overlay that only redraws part of the screen, without taking a touch, is not detected.
- **An overlay that appears after a touch began.** The system decides whether a window is covered when a finger goes down and keeps the answer for that gesture. An overlay that appears after the finger is down does not make the gesture's later events obscured, so the touch that was already under way, its lift included, still reaches the app. Android 12 and later block touches through an untrusted overlay, and hiding overlays (an app that holds `HIDE_OVERLAY_WINDOWS`) stops one from appearing.
- **Apps that turn protections off.** An app built on Framebind can turn off the wiping allocator, the wipe on leaving the app, the touch filter or memory tagging. Each is on by default, or required to be chosen explicitly.

## 16. Limits, decisions and the native comparison

### 16.1 Rows for architecture §14

| Name | Value | File | When exceeded |
| --- | --- | --- | --- |
| `PURGE_PRESENTS_MAX` | 2, and at most the swapchain's image count minus one | `framebind-render/src/vulkan/purge.rs` | no more presents; the remaining images keep what they last showed |
| Pending purge | 1 | `framebind-android/src/render_thread.rs` | a second purge merges into the first (uploads appended, the larger `presents` kept, `keep_last` only when both keep it) |
| Clipboard clear alarm | 1 pending | `Clipboard.kt` | a newer sensitive copy replaces it |
| `MAX_LOCKED_PAGES` | 64 pages, and no more than `RLIMIT_MEMLOCK` | `framebind-android/src/page_lock.rs` | the lock is refused whole; the buffer works unlocked; `LockedMemory::Partial` |

### 16.2 Decision entries

The ids below are the next free ones on 2026-11-19; other work adds entries too, so each task takes the next free id when it writes its entry, and the plan uses these names only as labels. D-SEC-09 (`ZeroOnFree` through `app!`), D-SEC-10 (the wipe on background and lock; no frames in the background), D-SEC-11 (the renderer purge), D-SEC-12 (sensitive layouts wipe themselves; the shaper relies on G3), D-SEC-13 (the clipboard clear without a return), D-SEC-14 (a secret kind turns its buffer secret), D-SEC-15 (obscured touches and hidden overlays), D-SEC-16 (the panic hook), D-SEC-17 (`memtagMode` chosen explicitly), D-SEC-18 (locked pages through a port), D-TEST-11 (fuzz targets outside the workspace; D-TEST-10 was taken on 2026-11-19 by part K's twin-screen decision), D-API-16 (`TextLayout`'s `Drop`, a breaking change before 0.1.0). D-SEC-07's cost line and the open-decisions row "Clearing a copied secret while the app is in the background" change when D-SEC-13 lands. The CI job's entry is not written: no CI in this repository until the framework has its own (the maintainer, 2026-11-19); D-TEST-08 stands.

### 16.3 The native comparison (rule 17)

| Gap | Native twin | Measured |
| --- | --- | --- |
| G3 | The twin's List page, as it is | Fling `ui_avg_us`, settled PSS and start-up time, release against release, with `ZeroOnFree` |
| G1, G5 | The twin's List and Fields pages, sent to the background and back | The first frame after return; the background purge's render time has no native counterpart and is recorded on its own |
| G4 | A twin page that copies a sensitive clip the way a native app does (`EXTRA_IS_SENSITIVE`, a 60 s handler) | Behaviour: is the clip gone after 2 minutes away |
| G7 | A twin page with a button under `filterTouchesWhenObscured` | Behaviour with an overlay, where one is available |

G2, G6, G8 to G13 add no frame-path work and no behaviour a person sees beside the tested wipes; they are listed for the maintainer as exceptions to rule 17 (§17 question 11).

## 17. Open questions for the maintainer

Each has a recommendation; "yes" accepts it.

1. **Wipe on background by default** (G1). The host runs the wipe and the purge every time the app leaves the screen and draws nothing until it returns; `AppConfig::keep_text_in_background` turns it off. What a user sees: the first frame after return lays out the screen again (measured in the plan). **Recommended: yes**, because a security framework protects by default, and the host contract already says no frames in the background.
2. **One API with part H** (§4). Part S builds `App::wipe_sensitive`, `wipe_sensitive()`, `TextPainter::wipe`, `Backend::purge`, F-M10, O-I6, O-M11 and the panic hook; part H extends `App::wipe_sensitive` with the re-mask on lock and the inbox, and builds the sensitive text element and `Navigator::reset`; part I1a builds the fatal hook on this panic hook. This answers 2.5 decision 12 with "design it now" and replaces decision 16's option (a) with §10. **Recommended: yes.**
3. **The masked frame into the other swapchain images** (G5). Up to 2 extra presents on background, best effort, not observable on the phone. **Recommended: yes**: it costs two frames once per background, and it is the only way the app can reach those images.
4. **The clipboard** (G4). A blind clear, an inexact alarm to a non-exported receiver in `:host`'s manifest, and no copy of a revealed secret below API 33. **Recommended: yes to all three**, with the tradeoff in §8.2 on the security page. Plan task 1 found two facts that open alternatives (§8.2): (a) the inexact `ELAPSED_REALTIME` alarm does not run while the phone is asleep or in Doze; `ELAPSED_REALTIME_WAKEUP` would wake the phone to run when due (one wake per sensitive copy), and `setAndAllowWhileIdle` would also run in Doze (rate-limited by the system); (b) below API 33 the clip can carry the sensitive extra by its string, so Copy could be allowed with the extra in place of the refusal, if the emulator check shows the default keyboard's clipboard history hides a marked clip. The recommendation stays as written until the maintainer picks. **Answered 2026-11-19: yes** to the three as recommended (the inexact `ELAPSED_REALTIME` alarm, and the refusal below API 33; `.superpowers/sdd/milestone-2-5-decisions.md`). Built by plan task 12 on 2026-12-05 ([D-SEC-13](../decisions.md#d-sec-13)); `clearExpired` (on resume) waits for the focus instead of clearing blind; that does not make every return a timestamp-checked clear (the overdue handler and Rust's request can run blind before the focus, and an app resumed without focus keeps an expired clip until it gets focus or the alarm runs, which Doze can delay). A plain copy or cut ends the wait, and a copy whose timestamp cannot be read back still arms a blind clear.
5. **Overlays** (G7). Drop fully obscured touches by default, with `AppConfig::accept_obscured_touches` to turn it off; hide overlays on API 31+ when the app declares `HIDE_OVERLAY_WINDOWS`; the gallery declares it, so the path runs on the phone. A per-element refusal of partly obscured taps waits for milestone 3's confirm dialogs. **Recommended: yes.**
6. **The allocator** (G3). `app!` installs `ZeroOnFree` unless the app writes `own_allocator`; the type lives in `framebind-android` until the iOS host starts, when it moves to a crate both hosts use. **Recommended: yes.** **Superseded 2026-11-22:** the maintainer chose zeroing on by default with a named opt-out, `zero_on_free = off`, in place of `own_allocator` ([D-SEC-09](../decisions.md#d-sec-09)).
7. **`memtagMode`** (G12). The gallery: `async` in release, `sync` in debug; build-logic fails a release build whose merged manifest has no `memtagMode`. **Recommended: yes**, after part A's fix round.
8. **Locked pages** (G13). The port, the host's `mlock`, and `locked_memory()` for apps; no public lock type for an app's own buffers in 0.1. **Recommended: yes.** **Answered 2026-11-19: yes.** The port, the host's `mlock`, and `locked_memory()` for apps (`.superpowers/sdd/milestone-2-5-decisions.md`).
9. **Fuzzing** (G10). cargo-fuzz 0.13.2, libfuzzer-sys 0.4.13, arbitrary 1.5.0, the nightly `nightly-2026-11-15` in `fuzz/rust-toolchain.toml` (or the nearest earlier date that installs), `#[cfg(fuzzing)]` entries, and one `check-cfg` line in the root `Cargo.toml`. **Recommended: yes.** **Answered 2026-11-19: yes.** cargo-fuzz 0.13.2, libfuzzer-sys 0.4.13, arbitrary 1.5.0, and `nightly-2026-11-15` for fuzzing only (`.superpowers/sdd/milestone-2-5-decisions.md`).
10. **CI** (G11). `.github/workflows/framebind.yml` in this repository (cargo-deny 0.20.2 with `--locked`; the Kotlin unit tests under strict dependency verification, with the NDK and Rust on the runner only if configuring the build needs them), `actions/checkout` and `actions/setup-java` at their newest v4 releases, pinned by commit SHA, and D-TEST-11 superseding D-TEST-08 in part; `verification-metadata.xml` with SHA-256 only. **Recommended: yes.** **Answered 2026-11-19: no CI.** The maintainer adds no CI or CD to this repository before the framework is separated into its own; D-TEST-08 stands. G11 keeps the local parts only: Gradle dependency verification and `cargo deny check` in the local check list. The CI text in §12 and the D-TEST-11 label are out of scope until then.
11. **Rule 17 exceptions** for G2, G6 and G8 to G13 (§16.3). **Recommended: accept**, since none has a frame path or a visible behaviour to compare.

**Settled, not open (the open-items sweep, 2026-11-19): the panic hook against part C's review.** Part C's guideline-fixes review (finding m8) says "the library must not set a global hook", and G9 installs one in `nativeCreate`. Both hold, and §11.2 already decides between them: the framework's library crates (`framebind-core`, `framebind-widgets`, `framebind-text` and the others an app links) set no hook; the host, which owns the process as it owns JNI, installs it once at its entry point (`framebind-android`'s `nativeCreate`), as m8's own fix asks of a host's entry point ("its entry point installs a hook that prints only `location()`"). Tests keep the default hook in both. What G9 adds to m8 is the Android host: m8 saw no exposure there because stderr goes nowhere, and G9 installs the hook there too so that the location reaches logcat with no message.

## 18. Where the audit and the code disagree

Checked on 2026-11-19. The audit's design proposals are inputs; where one does not fit the code, the design above follows the code.

| Audit claim | What the code shows |
| --- | --- |
| G7: set `HostView.filterTouchesWhenObscured` | Touches are handled in `HostActivity.onTouchEvent`; `Activity.dispatchTouchEvent` calls it when the views decline, and the view filter only drops the view's own dispatch. The filter also ignores the partly-obscured flag (android-36 `Activity.java`, `View.java`) |
| A10: the rustybuzz buffer "grows by reallocation during `push_str`" | `push_str` calls `ensure(len + chars().count())` once, so an empty buffer is allocated once at its final size; reallocation can happen during shaping, not during `push_str` (rustybuzz 0.20.1 `src/hb/buffer.rs`) |
| G2: `UnicodeBuffer::reserve` before `push_str`, then overwrite | No public `reserve` exists; `GlyphBuffer::clear` truncates and does not overwrite; `info` and `pos` are behind a `pub(crate)` field |
| G2: a `Drop` on `TextLayout` "keyed on `style.sensitive`" | `TextLayout` holds no style; a private flag is needed, and a `Drop` on a struct with public fields is a breaking change |
| G8: give `ImeEdit` a `Drop` | The core moves `text` out of `ImeEdit` in `run_ime_edit`, which a `Drop` forbids; `ImeEdit` is a public exhaustive enum (D-API-02) |
| G4: the alternative "clear on `onStop` once 60 s have passed" | At `onStop` the app has lost focus, so the description read returns null there too; and neither proposal runs while the process is frozen |
| G13: "a locked arena for secret `EditBuffer`s" | A `String` cannot use a custom allocator on stable Rust, and `framebind-text` forbids `unsafe` |
| G10: fuzz `ime::ime_edit`, `decode_utf16`, `fonts_xml` | All three are private to their crates; an outside fuzz crate reaches them only through a `cfg(fuzzing)` entry. cargo-fuzz needs a nightly toolchain; this machine has stable, 1.99.0 and 1.100.0 only |
| G11: add a CI job | D-TEST-08 records the opposite for this repository; a superseding decision is needed |
| G5: the per-upload staging wipe is approved and not built | Built (D-SEC-08, `vulkan/staging.rs`) |
| A15: `clear_text_caches` leaves scenes | Partly: after `drop_spare_scenes`, scenes from earlier packets are freed once the render thread is done with them (the epoch); the backend's kept last scene and its spare stay, and `redraw` needs the last one |
| Line numbers in `vulkan/mod.rs` (80-81, 125, 374-390) | Moved by the staging change: `Kept` is at 79 to 88, `ring_buffer` at 119, `Drop` at 381 to 405 |
| Audit §4: "The permission allowlist is checked too" | It is: the keys now live in the gallery module's `framebind-app.properties`; its `permissions.allowlist` is deleted. `AGENTS.md`'s repository map and architecture §13 still name the old file |

Beliefs the audit marked and this spec checked: the clipboard read without focus (verified, §8.1), `nativeHeapZeroInitialized` zeroing on allocation (verified, §5.2), the panic message quoting a character (verified, §11.2), `memtagMode`'s values (verified, §13.1).

Plan task 1 (2026-11-19) checked the rest; its report holds the evidence. Verified: Scudo has no free-time zeroing (§5.2); `clearPrimaryClip` works without focus in AOSP (§8.2); the inexact alarm's delivery (§8.2, stated more exactly than before); the flag values (§10.2); `HIDE_OVERLAY_WINDOWS` is normal and API 31 (§10.2); Android 12's block of untrusted touches, with the opacity exception (§10.2); stderr goes to `/dev/null` in an app process (§11.2); the root Gradle verification file covers `build-logic` as an included build, not in a `-p build-logic` run (§12.2); MTE devices (§13.1); tombstones through `ptrace` with memory near registers (§13.2, §15); `mlock` keeps pages out of swap, zram included (§13.2); AOSP's 64 KiB `RLIMIT_MEMLOCK` (§13.2); undefined contents of new Vulkan memory (§15). Corrected: §3 row A29 said the panic message is never formatted, but std formats it into the payload before a hook runs (§11.2); "a clip cannot be marked sensitive below API 33" and "previews show it" do not hold, as the system has no preview below 33 and the extra can be set (§8.2); in the ART source read, the collector's older copy of a moved array lasts until that collection ends (§15, worded for task 18 to settle); §11.1's "Panic payloads" row lost its reason and now offers the maintainer an explicit wipe. Still to verify: the phone's `RLIMIT_MEMLOCK` and swap type, HyperOS's blind clear, and keyboard clipboard history at API 30 to 32 (device checks in the report); that a rooted phone gets around `FLAG_SECURE` (the reference says nothing about root; §15 "The screen" states it as part of the root threat, and task 18 words it so). Not covered by task 1: §15 "Accessibility services" (the API 34 limit applies only to nodes marked data-sensitive; task 18 checks that the host marks them).

## 19. Sources

- The audit and the staging-wipe report (above).
- Code read on 2026-11-19: `framebind-core/src/app.rs` (`clear_text_caches`, `ime_edit`, `run_ime_edit`, `keyboard_edit`, `is_secret_input`), `app/host_settings.rs`, `element/text_content.rs`, `text_input.rs`, `plugin/bridge.rs`; `framebind-text/src/shape.rs`, `wrap.rs`, `edit.rs`, `layout.rs`; `framebind-render/src/backend.rs`, `scene.rs`, `vulkan/mod.rs`, `vulkan/staging.rs`, `alloc_count.rs`; `framebind-android/src/host.rs`, `lib.rs`, `render_thread.rs`, `accessibility.rs`, `app_config.rs`, `test_support.rs`, `Cargo.toml`; `framebind-widgets/src/field.rs`, `text_value.rs`; `android/host/.../HostActivity.kt`, `HostView.kt`, `Clipboard.kt`, `RustInputConnection.kt`, `plugin/PluginBridge.kt`, `plugin/Plugin.kt`; `android/host/src/main/AndroidManifest.xml`, `android/gallery/src/main/AndroidManifest.xml`, `android/gallery/build.gradle.kts`, `android/gallery/framebind-app.properties`; `android/build-logic/.../MergedManifestRules.java`; `Cargo.toml`, `deny.toml`, `scripts/size-baseline.txt`; `.github/workflows/ci.yml`.
- Platform sources on this machine: `~/Library/Android/sdk/sources/android-36`: `android/content/ClipboardManager.java`, `android/content/pm/ApplicationInfo.java`, `android/view/View.java`, `android/view/Window.java`, `android/view/MotionEvent.java`, `android/app/Activity.java`.
- Crate sources: rustybuzz 0.20.1 (`src/hb/buffer.rs`), zeroize 1.9.1 (`src/lib.rs`, `src/barrier.rs`); the Rust 1.99.0 library source (`core/src/str/mod.rs`, `std/src/panicking.rs`, `panic_abort/src/android.rs`).
- Read by plan task 1 (2026-11-19), in its report with lines: the android-36 sources (`MotionEvent.java`, `Window.java`, `WindowManager.java`, `Display.java`, `AlarmManager.java`, `InputManager.java`, `InputSettings.java`, `AdvancedProtectionManager.java`), `android.jar` and `data/api-versions.xml`; the NDK's `input.h` and `AndroidVersion.txt`; AOSP `android16-release` (`external/scudo` `flags.inc`; `frameworks/base` `core/res/AndroidManifest.xml`, `ClipboardService.java`, `AlarmManagerService.java`; `system/core` `init/service_utils.cpp`, `rootdir/init.rc`, `rootdir/init.zygote64.rc`, `debuggerd/crash_dump.cpp`, `debuggerd/libdebuggerd/tombstone_proto.cpp`; `art` `region_space.cc`, `mem_map.cc`, `mark_compact.cc`); LLVM `compiler-rt/lib/scudo/standalone` at `2d287f51`; the Gradle 9.9.0 user guide ("Securing dependencies"); developer.android.com ("Copy and paste", "Arm Memory Tagging Extension", "HWAddress Sanitizer"); source.android.com ("Diagnosing native crashes"); man7.org `mlock(2)`; the kernel's `zram.rst`; the Vulkan specification (device memory allocation).
- Versions: `cargo search` on 2026-11-19 (cargo-fuzz 0.13.2, libfuzzer-sys 0.4.13, proptest 1.12.0); arbitrary 1.5.0 from this machine's registry.
