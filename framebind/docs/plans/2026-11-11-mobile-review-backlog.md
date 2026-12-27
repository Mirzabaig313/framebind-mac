# Mobile review backlog (carried forward from 2026-11-11)

> **Note (2026-11-16):** Names and paths in this document are those of its date. On 2026-11-16 the framework was renamed Framebind and moved to `framebind/`; see `docs/decisions.md` ([D-OSS-14](../decisions.md#d-oss-14)) for the mapping.

Every open finding from the reviews of 2026-11-11, assigned to the milestone that must deal with it. Each milestone's plan takes its items from here and ticks them off; nothing here is dropped without a recorded decision.

**Sources:**
- **Overall review** of `mobile/` (Fable, 2026-11-11): 0 Critical, 11 Important (**O-I1…I11**), 42 Minor (**O-M1…M42**).
- **Final review** of Milestone 2c (Fable, 2026-11-11): 4 Important (**F-I1…I4**), 13 Minor (**F-M1…M13**).
- **Per-task reviews** of 2c (Tasks 1–9): Minors deferred during the milestone (**T*n***).

File and line references are as of 2026-11-11 and will drift; search for the named function when picking an item up.

**Already being fixed in the 2c final fix round** (not repeated below):
- F-I1: composing is finished on focus change, and a connection-reset op;
- F-I3 / part of O-I4: `keyboard|keyboardHidden|navigation` in `configChanges`;
- F-I4: guard against a very large clipboard copy;
- F-M1: focus is cleared when a page is pushed;
- F-M4 / T6: hard guarantee that `secret_field` masks;
- a long press on a field's empty area places the caret and shows Paste and Select all (maintainer's phone test).

**Decided 2026-11-11 (maintainer: "add all"):** every item below is accepted for its milestone. Items that change secret handling (O-I1) or the shell's lifecycle model (O-I4) still go through that milestone's spec and threat model before code (CLAUDE.md §3).

---

## Now (no milestone needed)

- **O-M41.** ✅ Done 2026-11-11: `mobile/` is in git since commit `03c4626c` (milestones 0 to 2c, branch `redesign`), and later work is committed milestone by milestone. The finding as written on 2026-11-11: "`mobile/` is entirely untracked in git, so none of the work has history or a second copy. Commit when the maintainer says so."

---

## Milestone 2d: accessibility, goldens and open-source preparation

### Framework model
- **O-I11.** ✅ Fixed in 2d-1. Split "focused element" from "text-input target" before AccessKit (`ui-core/src/app.rs`, `sync_input`). Add role, label and value-length to elements. `swipe_row` actions need labels and a non-gesture alternative, and `virtual_list` must report its count. Fields already keep the role, value length and secret flag (2c).
- **O-I9.** ✅ Fixed in 2d-3 (Task A). Anything a handler creates lives in its registration scope (`ui-core/src/view.rs`, also timers and tickers in `anim.rs`). Run each handler call in a child scope that is disposed before the next call.
- **O-I8.** ✅ Fixed in 2d-3 (Task D). A push or pop during a predictive back pops the wrong screen (`ui-widgets/src/nav.rs`). After an interruption, ignore Progress, Cancelled and Invoked until the next Started. Tests for push and pop mid-gesture.
- **O-I10.** ✅ Fixed in 2d-3 (Task E). Long non-Latin text lays out slowly, and every keystroke reshapes everything (`ui-text/src/fallback.rs` `font_for`/`first_covering`, `wrap.rs`).
  - Try the previous cluster's font first.
  - Precompute per-slot hints.
  - Cache shaped paragraphs so an edit reshapes one paragraph.
  - Add a scale test, for example a 100k-character Japanese note.

### ui-core
- **O-M20.** ✅ Fixed in 2d-3 (Task A). Unsubscribe and dispose are quadratic (`reactive/runtime.rs`).
- **O-M21.** ✅ Fixed in 2d-3 (Task B). `Cancel` ignores the pointer id (`gesture/arena.rs`).
- **O-M22.** ✅ Fixed in 2d-3 (Task A). A second `App` can't be created inside the first (`reactive/runtime.rs`). Desktop multi-window needs this.
- **O-M23.** ✅ Fixed in 2d-3 (Task A). A new spring or tween wastes its first frame (`anim.rs`).
- **O-M24.** ✅ Fixed in 2d-3 (Task A). `keyed_children` and `dyn_children` hang off the caller's scope, not the parent element's (`view.rs`).
- **O-M25.** ✅ Fixed in 2d-3 (Task A). Stale handles panic, and there is no fallible accessor (`reactive/runtime.rs`).
- **O-M26.** Still open after 2d-3 (desktop input). No hover, button or wheel input yet (`gesture/arena.rs`). Needed for desktop.
- **T3.** ✅ Fixed in 2d-3 (Task B).
  - `call_both` re-raises the second panic, not the first.
  - Exactly 100 dp counts as a double tap, where Android uses a strict `<`.
  - `local()` silently falls back to absolute coordinates.
  - Untested: `on_long_press_at` alone, nested on-top order, and toggling `set_on_top` after the first frame.
  - Linear hit scans on every Move.
- **T5.** ✅ Fixed in 2d-3 (Task B: the goal x, the empty-outbox test and the missing tests); the Up/Down point and the spurious HideKeyboard were fixed in 2d-1.
  - Goal-x survives a Down, Left, Right round trip.
  - Up and Down are always handled, so the D-pad can never leave a field.
  - The `tests.rs:550` test passes on an empty outbox.
  - No tests for `show_keyboard`, a panicking `on_menu`, or replacing `text_input`.
  - A spurious HideKeyboard is sent when focus was already None.
- **T7.** ✅ Fixed in 2d-3 (Task B). `Dragging` keeps frames requested while the finger rests after a long press.

### ui-text and ui-layout
- **O-M27.** ✅ Fixed in 2d-3 (Task E). A hostile system font can spin the CPU: unclamped cmap format 12/13 groups (`fallback.rs`) and the exponential COLR paint DAG walk (`colr/glyph.rs`).
- **O-M28.** ✅ Fixed in 2d-3 (Task E). Grey glyphs have no size guard and no negative cache (`layout.rs`).
- **O-M29.** ✅ Fixed in 2d-3 (Task E, host wiring in Task L). The first uncovered character reads every remaining fallback file on the UI thread (`fallback.rs`).
- **O-M30.** ✅ Fixed in 2d-3 (Task F). `ui-layout` recursion depth and `resolve_lengths` are unbounded (`flex.rs`).
- **T1.** ✅ Fixed in 2d-3 (Task E).
  - `offset_at` with x = +inf returns the line start.
  - Line height 0 gives a degenerate `offset_at`.
  - The soft-wrap check re-indexes lines clumsily.
  - No tests for caret rounding inside a grapheme, or for `selection_rects` over a soft wrap.
- **T2.** ✅ Fixed in 2d-3 (Task E). Grapheme lookups scan from the start of the text, O(n) per edit. Use a `GraphemeCursor` if profiling shows it matters.

### ui-render
- **O-M15.** ✅ Fixed in 2d-3 (Task G). Two surface-capability queries per frame in landscape (`vulkan/frame.rs`, `vulkan/mod.rs`).
- **O-M16.** ✅ Fixed in 2d-3 (Task G). Per-frame allocations in `instances()` and `batches()`, and the previous `Scene` is freed on the render thread.
- **O-M17.** ✅ Fixed in 2d-3 (Task G). Each stale redraw forces a full swapchain recreation (`vulkan/mod.rs`).
- **O-M18.** ✅ Fixed in 2d-3 (Task G). Warnings are deduplicated for the backend's whole lifetime, so a later ring overflow goes silent.
- **O-M19.** ✅ Fixed in 2d-3 (Task G). The `draw_scene`/`acquire`/`record` state machine has no tests.

### Widgets: text editing follow-ups from 2c
- **T7.** ✅ Fixed in 2d-3 (Task C). A tap outside (empty space or a plain button) does not hide the menu. Needs a ui-core outside-tap hook.
- **T7.** ✅ Fixed in 2d-3 (Task C). The menu is not clamped to the window's right edge. Widgets need the window width.
- **T7.** ✅ Fixed in 2d-3 (Task L). Handles and the menu can paint outside an ancestor scroll view's clip. Needs ancestor-clip information.
- **T7.** ✅ Fixed in 2d-3 (Task C). One-frame flash of the handles and menu at the old geometry after a long press. Hide them until the geometry matches.
- **T7.** The caret handle is a circle until the renderer can rotate shapes. Still open after 2d-3 (T7e).
- **T6.** ✅ Fixed in 2d-3 (Tasks C and D) except the hard-coded Show/Hide text, which waits for localisation (see T6/T7 below).
  - A reveal refused during a drag is never retried.
  - `reveal_does_not_fight_user_scroll` never exercises the drag guard.
  - `on_change` runs inside `buffer.with`.
  - Multiline min and max heights restate the painter's line height.
  - The eye button has hard-coded Show/Hide text and no press feedback.
  - CRLF becomes two spaces.
- **T6/T7.** The Show/Hide labels and the menu labels are hard-coded English. Strings go through localisation once it exists.
- **T4.** ✅ Fixed in 2d-3 (Task C).
  - `selection_rects` is computed twice per paint.
  - The underline-after-glyphs batch order is not asserted.
  - A second `editable()` on the same element is not guarded.
  - A new buffer with the same text leaves the painted revision stale.
  - The masked-marks effect calls `to_masked` up to 5× per selection change.
  - The `WIPES` thread-local is touched in Drop.
- **F-M5.** ✅ Fixed in 2d-3 (Task C). The selection highlight stays in an unfocused field; Android hides it.
- **F-M7.** ✅ Fixed in 2d-3 (Task H). Paste reads only `getItemAt(0).text`; use `coerceToText`. A clip over 512 Ki units is refused with no feedback.
- **F-M8.** ✅ Fixed in 2d-3 (Task I). The gallery's Email field has no Enter action. Give it Next to the password.
- **F-M9.** ✅ Fixed in 2d-3 (Task H, composed in Rust: `ime.rs` `DeadKeys`). Dead keys on a hardware keyboard are dropped (`platform-android/src/ime.rs`).
- **F-M13.** ✅ Checked in 2d-3 (Task H): no change needed, see the plan's execution notes. `imm.updateSelection` drops an unchanged selection. Probably harmless; confirm.
- **T9.** ✅ Fixed in 2d-3 (Task I). A gallery test's sanity check accepts two layouts. The echo line scrolls out of view while typing in Note.

### Widgets: general
- **O-M31.** ✅ Fixed in 2d-3 (Task D). A list goes blank when items are removed while a finger holds it (`scroll.rs`, `list.rs`).
- **O-M32.** ✅ Fixed in 2d-3 (Task D). Rows beyond `MAX_PX / row_height` are dropped silently (`list.rs`). Add a log or an assert.
- **O-M33.** ✅ Fixed in 2d-3 (Task D). A pushed screen takes input while it slides in. Shield it for the first 150 ms.
- **O-M34.** ✅ Fixed in 2d-3 (Task D, with Task L). A scroll view panics if its bound offset signal dies first (`scroll.rs`).
- **O-M35.** ✅ Fixed in 2d-3 (Task D). A back gesture the host never ends leaves the top screen shifted (`nav.rs`).
- **O-M36.** ✅ Fixed in 2d-3 (Task I). Gallery-only methods are public widget API (`text.rs`, `containers.rs`).

### Device checks that never ran (2d-3)

The maintainer does not run device checks and no phone was attached, so every item below is **unverified on device**. Each was tested in Rust against a model of the platform; none was seen working on a phone.
- **Dead keys (Task H):** a hardware keyboard's dead key composes in Rust (`ime.rs` `DeadKeys`, `Host::key`); Kotlin forwards the raw key.
- **The held accent on Gboard and FUTO (Task H):** the held accent staying through a keyboard's composing region is modelled from user reports, not observed.
- **The paste buzz (Task H):** the haptic and click on a refused paste (over 512 Ki units), and `coerceToText` on real clips.
- **Content capture (Task H):** `adb shell dumpsys content_capture` should show the surface excluded.
- **`scripts/measure.sh` (Task J):** the flow (Tab and Enter to open the List page, flings, the idle check) was checked against a stand-in `adb` only. Run it before trusting its numbers.
- **Roboto on Android 12+ (Task K):** is `/system/fonts/Roboto-Regular.ttf` a variable font? Read its `fvar`. The bold path handles both cases.
- **The look of bold text (Task K):** "Bold text" on and off, and bold styles, on a real device.

### Left open by 2d-3
- **CI release run:** the cmap/validator test (`count = u32::MAX`) ran in debug only. CI should run it in `--release` once a CI job for `mobile/` exists.
- **`is_alive` guards:** Task L left some in `field.rs`, `nav.rs`, `swipe_row` and `field_menu.rs`. Switch them to the fallible accessors where that is cleaner. Closed on 2026-11-20 (O-46): none of the seven left is cleaner that way (`status.md`).

### Open-source preparation
See the decision of 2026-11-11: framework only, MIT OR Apache-2.0, own repo, published after Android v1.
- **Release timing and extensibility (maintainer, 2026-11-12):**
  - No open-source release until the Memento app is fully working. Until then, all code stays compatible with the later split: the `ui-*` crates stay free of Memento and of app code.
  - The framework must offer **components** (a reusable widget library others can use and restyle) and **plugins** (an extension system for third-party widgets and for platform features such as camera, biometrics and notifications, with native Kotlin and later Swift sides).
  - Design both in a spec before building. They come before the release and shape the public API, so new public APIs from now on should stay open to extension.
- **O-M42.** ✅ Fixed in 2d-3 (Task J). Check the licences and maintenance status of all locked packages. `unicode-linebreak` 0.1.5 dates from 2023.
- **O-M40.** ✅ Fixed in 2d-3 (Task J): README updated, `measure.sh` adapted to the gallery (unverified on a device, see "Device checks that never ran"), `mobile/docs/` filled, `screenshots/` renamed.
  - The README still says "Milestone 2b".
  - `scripts/measure.sh` doesn't work with the gallery.
  - `mobile/docs/` is empty.
  - `mobile/screenhsots/` is misspelt and empty.
- Remove the Memento-specific text from the `ui-*` crates (`ui-text` fallback, shape, layout and wrap; gallery scripts). ✅ The text part was fixed in 2d-3 (Task J-code: neutral test strings, the toolkit name is set by the app). Still open: split `platform-android` into a generic host and the Memento app (see O-I7). ✅ Done in P1 (2026-11-13, commit `4502636d`): `platform-android` is a generic `rlib` that runs the root view an app crate declares with `platform_android::app!`; the gallery is its own `cdylib` (`gallery-android`); the Kotlin host is the `:host` module in package `ui.host`, and the JNI symbols were renamed from `Java_me_mementosite_app_NativeBridge_*` to `Java_ui_host_NativeBridge_*`.
- **Unmaintained font crates (found by cargo-deny, 2026-11-12).** `rustybuzz` 0.20.1 (RUSTSEC-2026-0206) and `ttf-parser` 0.25.1 (RUSTSEC-2026-0192) are declared unmaintained. Neither advisory reports a vulnerability. ✅ Done 2026-12-21 (R-OSS-4, [plan](2026-12-11-font-crates-move.md)): shaping on `harfrust`, font reading on `read-fonts`, no `skrifa`; both crates, `swash` and both ignores are gone. Left of the list below: real Bold files.
  - **Decision (maintainer, 2026-11-12):** migrate later, before the framework is open-sourced. Shaping moves to `harfrust` (HarfBuzz project) and font reading to `skrifa` (Google Fonts fontations).
  - **What uses the old crates:** about 11 files in `ui-text`: font.rs, shape.rs, layout.rs, fallback.rs and the COLR painter (`colr/*`), plus `weight.rs` (new in 2d-3 Task K, the `wght` variations for bold text) and `lib.rs`.
  - **Until then:** `mobile/deny.toml` ignores both advisory ids, with a reason. Remove those lines with the migration.
  - **Do in the same piece of work, since both touch `shape.rs` and the face type (from 2d-3 Task E's review):**
    - **Script itemisation:** split font runs at script changes (UAX #24) in `shape.rs`. Today a mixed Latin and Cyrillic run in one font is shaped with the script of its first letter. That is also the last font assumption behind exact chunked shaping (see the `chunk_ends` doc in `wrap.rs`). ✅ Built (font move, task 4).
    - **An explicit announce API in ui-core (from Task P, 2026-11-13).** Accessibility updates during motion are sent at most every 100 ms, as Android's views do. A change to an element marked `live` goes out at once, but text changing in a child under it is routine and may wait up to 100 ms. Add `announce(text)`, mapped to `AccessibilityEvent.TYPE_ANNOUNCEMENT` on Android today, for messages that must be spoken at once: errors, "copied" and similar. This belongs with the component and plugin design. ✅ Fixed in P2 (Task 4): `ui_core::announce(text, Urgency)` uses a live-region node in the AccessKit tree, not `TYPE_ANNOUNCEMENT` (`announceForAccessibility` is deprecated from Android 16). Each announcement is a fresh zero-size live label, which Android's adapter raises as one `TYPE_WINDOW_CONTENT_CHANGED` from a live region, sent at once; it stays in the tree, unchanged, for about a second so TalkBack can read it, then leaves. Kept only while a service is active, at most 4, cut at 1,000 characters, and wiped when its node leaves the tree or when it is dropped.
    - **Wipe the rasteriser's scratch buffers (from Task P, 2026-11-13).** swash's `ScaleContext` and zeno's `Scratch` keep glyph outlines and coverage between calls, and neither crate offers a way to wipe them. Our own copies are wiped: atlas pixels, rejected bitmaps, and ui-render's queued regions and staging buffers. When the rasteriser moves with the font-crate migration, choose one whose scratch can be cleared, or own the scratch. ✅ Built (font move, task 9); what no call reaches is listed in D-SEC-12.
      - The COLR painter's pending `Path` is overwritten as a best effort: zeno's `Command` can't use zeroize, and the crate forbids unsafe code, so a full fill kept with `black_box` is all it can do. The temporary contours in `clip_to_box` are not wiped either. Both go with the same move.
    - **Use real Bold files (from 2d-3 Task K):** a static family whose `fonts.xml` entry ships a Bold file (NotoNaskhArabic and similar) currently gets synthetic bold under "Bold text" and bold styles. Android would use the file. This needs a font id per weight in `FontCollection`, which changes itemising and `Carry`, so recheck the `chunk_ends` invariant. Minikin also falls back to synthetic bold when no matching file exists, so today's result is acceptable until then.
    - **Allow CFF2 variable fonts again (from 2d-3 Task K):**
      - The font-load pre-pass in `font.rs` checks the HVAR, VVAR, MVAR, GDEF and COLR variation stores. A CFF2 font's store would need a CFF2 top-DICT parse to check, and ttf-parser evaluates it for every CFF2 face with an fvar, even at default coordinates.
      - So, for now, any face that has both `CFF2` and `fvar` is refused, and its text falls to the next font. Android's system fonts are glyf or CFF1, so nothing real is lost.
      - With skrifa's checked parsing, allow these faces again and add a CFF2 hostile-font test. ✅ Built (font move, task 10), on read-fonts.
    - **Cache one shaping face per font:** `Font::face()` builds a new face for every font run, about 5 ms per 250 bytes of mixed text in debug (O-I10). ✅ Built (font move, task 1): one kept font model per font.
- **Android code still in the `ui-*` crates (maintainer decision, 2026-11-12: move it at the open-source split, not before).** Spec §3 says the framework never mentions Android. Three places still do:
  - `ui-text/src/fonts_xml.rs`: the parser for Android's `/system/fonts/fonts.xml`, plus the Android font-file names in the ui-text test fixtures. It moves to the generic Android platform layer, behind a font-list trait that ui-text defines.
  - `ui-render/src/vulkan/mod.rs`: `new_android` and the `cfg(target_os = "android")` surface setup. It moves behind a per-platform surface constructor.
  - `ui-widgets/src/scroll/tests.rs`: the fling-physics tests compare against Android's spline. Keep them as reference data, named after the platform behaviour they match.
- **cargo-deny 0.20.2** (approved 2026-11-12; `deny.toml` is in `mobile/` and all four checks pass). Run `cargo deny check` from `mobile/` with the config in `mobile/deny.toml`. No CI job runs it yet. Before publishing, give the workspace path dependencies a `version` and drop `allow-wildcard-paths`.

### Licence review of the locked packages (2026-11-12, O-M42)

**How.** By hand from `cargo metadata --format-version 1 --locked --offline`, before cargo-deny was approved. Afterwards (2026-11-12) cargo-deny 0.20.2 was approved and `mobile/deny.toml` enforces the licence list from here on (`cargo deny check`); cargo-about, for a generated notice file, has not been approved.
- The unfiltered call needs Windows-only crates this machine never downloaded, so it ran with `--filter-platform` for `aarch64-linux-android`, `x86_64-linux-android` and `aarch64-apple-darwin`. That gave 134 packages.
- The other 50 (Windows, WASI, and memento-core's `http-ureq` TLS stack) were read from their `Cargo.toml` in the local registry. The 22 marked `*` are not in the local cache, so their licence is upstream's and was not checked offline. All of them are Windows-only or Linux-only.
- Release dates are crates.io's `updated_at`, fetched for a few crates only.

**Result.** `Cargo.lock` holds 184 packages: our 8 crates, the vendored `accesskit_android`, and 175 from crates.io.
- **No copyleft licence anywhere:** no GPL, LGPL, AGPL, MPL or EPL. Every licence is permissive: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, and Unlicense (always offered with MIT). The one exception is a data licence, flagged below.
- **CDLA-Permissive-2.0 needs no exception.** `webpki-root-certs` 1.0.11 is Mozilla's root-certificate list as data. It is in the lock only through `rustls-platform-verifier`'s wasm32 target, which is never built, so it is in neither the framework nor any app we ship. `deny.toml` says the same in a comment and has no exception for it.
- **Apache-2.0 only, with no MIT option:**
  - `unicode-linebreak` is in the framework at runtime.
  - `codespan-reporting` and `spirv` come through naga, which compiles ui-render's shaders at build time only, so they are not in the binary.

  Both fit the framework's `MIT OR Apache-2.0`. Someone who takes ui-text under MIT still takes Apache-2.0 for `unicode-linebreak`, which means carrying its licence text (it has no NOTICE file).
- **Attribution.** An app built on the framework must carry the licence texts of the "framework" rows, including Unicode-3.0 for `unicode-properties`.
  - The vendored `accesskit_android` also carries `LICENSE.chromium` (BSD-3-Clause), which must stay with the copy.
  - A generated notice file is cargo-about's job. Until it is approved, a hand-written one belongs to Milestone 4 (store release).
- **Our crates.**
  - The six `ui-*` crates now declare `license = "MIT OR Apache-2.0"`, through `[workspace.package]` and `license.workspace = true`.
  - memento-core and platform-android declare none: they are the app (`publish = false`) and won't be open-sourced.
  - `mobile/LICENSE-MIT` (copyright Mirza, 2026) and `mobile/LICENSE-APACHE` (the standard Apache-2.0 text) hold the licence texts. They cover only the `ui-*` crates, not the app crates. When the framework moves to its own repo, the crates take copies of both files.
  - Superseded 2026-11-13 (P1 final review, commit `4502636d`): `platform-android` became the generic Android host and now declares `license.workspace = true` (`MIT OR Apache-2.0`), as do the crates added since (`gallery-android`, `plugin-demo`, `widget-pack-example`). This applies the maintainer's 2026-11-11 decision that the open-source framework includes the generic Android layer. Only `memento-core` stays unlicensed and private (`Cargo.toml` `[workspace.package]`, `deny.toml` `[licenses.private]`). The licence texts now cover all of these crates. In the table below, "app" rows for `platform-android`'s dependencies (`jni`, `ndk`, `accesskit_android` and others) now ship in the framework's Android layer too.
- **Old-style expressions.** Nine crates use `MIT/Apache-2.0` (or `Unlicense/MIT`), which reads as `MIT OR Apache-2.0` (or `Unlicense OR MIT`).

**Maintenance.** These are the crates worth watching; the rest are current releases of maintained projects.

| Crate | Last release | Pulled in by | Note |
| --- | --- | --- | --- |
| unicode-linebreak 0.1.5 | 2023-07-25 (latest) | ui-text (`wrap.rs`, one call site) | Its data is Unicode 15.0. See the decision below. |
| cesu8 1.1.0 | 2016-05-15 (latest) | jni 0.21.1, through `accesskit_android` | A small, finished crate. It goes away once AccessKit moves to jni 0.22, which uses `simd_cesu8`. |
| unicode-ccc, unicode-bidi-mirroring 0.4.0 | 2024-09-26 | rustybuzz 0.20.1 | Table crates; they follow rustybuzz (now in the harfbuzz org). |
| rustc-hash 1.1.0 | an old line (2.1.3 is current) | naga, at build time | Not in the binary; it follows naga. |
| generic-array 0.14.7 | an old line | the RustCrypto aead 0.5 generation (app) | It moves with that generation. |
| combine 4.6.9 | updated 2026-10-15 | jni (app) | Maintained. |
| core_maths 0.1.1 | 2025-02-01 | rustybuzz, ttf-parser | A thin shim over libm. |

**Decision: keep `unicode-linebreak` 0.1.5. Don't switch to `icu_segmenter` now.**
- **Why keep it:**
  - It is small, pure tables, `no_std` and has no dependencies. Its Apache-2.0 fits the framework's licence.
  - UAX #14 itself is stable, and ui-text calls it in one place (`wrap.rs`), so a later swap stays local.
  - A word too long for the line already breaks at grapheme boundaries, which `unicode-segmentation` 1.13.3 handles with current data.
- **What the old data costs:**
  - Characters added after Unicode 15.0 get class XX, which is treated as AL, so they never break between themselves.
  - Unicode 15.1's LB28a (no break inside a Brahmic orthographic syllable) is missing.
  - Neither matters for the scripts the app ships today.
  - Thai, Lao, Khmer and Myanmar (class SA) need dictionary breaking. Neither crate gives that without data: `icu_segmenter` needs its dictionary or LSTM models, which add megabytes.
- **What `icu_segmenter` 2.x would cost:**
  - About 20 new crates: icu_provider, zerovec, yoke, zerofrom, writeable, tinystr, potential_utf, icu_collections, icu_locale_core, zerotrie, litemap, displaydoc, utf8_iter, their derive crates, and icu_segmenter_data. All are Unicode-3.0.
  - More binary size.
  - 2d-3 allows no new dependencies.
- **When to revisit:**
  - localisation adds an SA script (switch then, choosing the data per shipped locale);
  - a line-breaking bug traces to the Unicode 15.0 data;
  - an advisory lands against `unicode-linebreak`.

**Licence check tool.** cargo-deny 0.20.2 (approved 2026-11-12) and `mobile/deny.toml` now check licences, bans, sources and advisories with `cargo deny check`; no CI job runs it yet. cargo-about, for the generated notice file, has not been approved: until it is, a hand-written notice belongs to Milestone 4, and the table below is updated by hand when `Cargo.lock` changes.

#### Every locked package

**Key to "Used by":**
- **framework:** in a `ui-*` crate's runtime tree, so it ships in any app built on the framework.
- **framework, build time:** a build script or proc-macro; naga compiles ui-render's shaders. Not in the binary.
- **framework, tests:** a dev-dependency only.
- **app:** memento-core or platform-android, with their build-time crates.
- **app, http-ureq:** only with memento-core's `http-ureq` feature (desktop, CLI, e2e tests), never in the Android app.
- **not built:** a target or feature we never build.

`*` marks a licence taken from upstream (the crate isn't in the local cache).

| Crate | Version | Licence | Used by | Repository |
| --- | --- | --- | --- | --- |
| accesskit | 0.25.2 | MIT OR Apache-2.0 | framework | AccessKit/accesskit |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | framework | ash-rs/ash |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | framework | bitflags/bitflags |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | framework | Lokathor/bytemuck |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | framework | rust-lang/cfg-if |
| core_maths | 0.1.1 | MIT | framework | robertbastian/core_maths |
| font-types | 0.12.7 | MIT OR Apache-2.0 | framework | googlefonts/fontations |
| libloading | 0.8.9 | ISC | framework | nagisa/rust_libloading |
| libm | 0.2.16 | MIT | framework | rust-lang/compiler-builtins |
| log | 0.4.35 | MIT OR Apache-2.0 | framework | rust-lang/log |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | framework | matklad/once_cell |
| read-fonts | 0.41.0 | MIT OR Apache-2.0 | framework | googlefonts/fontations |
| rustybuzz | 0.20.1 | MIT | framework | harfbuzz/rustybuzz |
| skrifa | 0.44.0 | MIT OR Apache-2.0 | framework | googlefonts/fontations |
| smallvec | 1.16.5 | MIT OR Apache-2.0 | framework | servo/rust-smallvec |
| swash | 0.2.10 | Apache-2.0 OR MIT | framework | dfrg/swash |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | framework | harfbuzz/ttf-parser |
| unicode-bidi-mirroring | 0.4.0 | MIT/Apache-2.0 | framework | RazrFalcon/unicode-bidi-mirroring |
| unicode-ccc | 0.4.0 | MIT/Apache-2.0 | framework | RazrFalcon/unicode-ccc |
| unicode-linebreak | 0.1.5 | Apache-2.0 | framework | axelf4/unicode-linebreak |
| unicode-properties | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 | framework | unicode-rs/unicode-properties |
| unicode-script | 0.5.9 | MIT OR Apache-2.0 | framework | unicode-rs/unicode-script |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | framework | unicode-rs/unicode-segmentation |
| uuid | 1.29.2 | Apache-2.0 OR MIT | framework | uuid-rs/uuid |
| yazi | 0.2.2 | Apache-2.0 OR MIT | framework | dfrg/yazi |
| zeno | 0.3.3 | Apache-2.0 OR MIT | framework | dfrg/zeno |
| zeroize | 1.9.1 | Apache-2.0 OR MIT | framework | RustCrypto/utils |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | framework, build time | bluss/arrayvec |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | framework, build time | cuviper/autocfg |
| bit-set | 0.10.0 | Apache-2.0 OR MIT | framework, build time | contain-rs/bit-set |
| bit-vec | 0.9.1 | Apache-2.0 OR MIT | framework, build time | contain-rs/bit-vec |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | framework, build time | Lokathor/bytemuck |
| cfg_aliases | 0.2.2 | MIT | framework, build time | katharostech/cfg_aliases |
| codespan-reporting | 0.13.1 | Apache-2.0 | framework, build time | brendanzab/codespan |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | framework, build time | indexmap-rs/equivalent |
| foldhash | 0.2.0 | Zlib | framework, build time | orlp/foldhash |
| half | 2.7.1 | MIT OR Apache-2.0 | framework, build time | VoidStarKat/half-rs |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | framework, build time | rust-lang/hashbrown |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | framework, build time | indexmap-rs/indexmap |
| naga | 30.0.1 | MIT OR Apache-2.0 | framework, build time | gfx-rs/wgpu |
| naga-types | 30.0.1 | MIT OR Apache-2.0 | framework, build time | gfx-rs/wgpu |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | framework, build time | rust-num/num-traits |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | framework, build time | dtolnay/proc-macro2 |
| quote | 1.0.47 | MIT OR Apache-2.0 | framework, build time | dtolnay/quote |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | framework, build time | rust-lang-nursery/rustc-hash |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | framework, build time | gfx-rs/rspirv |
| syn | 2.0.119, 3.0.10 | MIT OR Apache-2.0 | framework, build time | dtolnay/syn |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | framework, build time | dtolnay/thiserror |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | framework, build time | dtolnay/thiserror |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | framework, build time | dtolnay/unicode-ident |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | framework, build time | unicode-rs/unicode-width |
| zerocopy | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | framework, build time | google/zerocopy |
| zerocopy-derive | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | framework, build time | google/zerocopy |
| accesskit_consumer | 0.39.2 | MIT OR Apache-2.0 | framework, tests | AccessKit/accesskit |
| accesskit_android | 0.9.1 | MIT OR Apache-2.0 | app (vendored patch) | AccessKit/accesskit |
| aead | 0.5.2 | MIT OR Apache-2.0 | app | RustCrypto/traits |
| argon2 | 0.5.3 | MIT OR Apache-2.0 | app | RustCrypto/password-hashes |
| base64 | 0.22.1 | MIT OR Apache-2.0 | app | marshallpierce/rust-base64 |
| base64 | 0.23.1 | MIT OR Apache-2.0 | app, http-ureq | marshallpierce/rust-base64 |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | app | RustCrypto/formats |
| blake2 | 0.10.6 | MIT OR Apache-2.0 | app | RustCrypto/hashes |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | app | RustCrypto/utils |
| bytes | 1.12.1 | MIT | app | tokio-rs/bytes |
| cc | 1.9.0 | MIT OR Apache-2.0 | app, http-ureq, build time (ring) | rust-lang/cc-rs |
| cesu8 | 1.1.0 | Apache-2.0/MIT | app | emk/cesu8-rs |
| chacha20 | 0.9.1 | Apache-2.0 OR MIT | app | RustCrypto/stream-ciphers |
| chacha20poly1305 | 0.10.1 | Apache-2.0 OR MIT | app | RustCrypto/AEADs |
| cipher | 0.4.4 | MIT OR Apache-2.0 | app | RustCrypto/traits |
| combine | 4.6.9 | MIT | app | Marwes/combine |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | app, http-ureq, macOS/iOS | servo/core-foundation-rs |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | app, http-ureq, macOS/iOS | servo/core-foundation-rs |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | app | RustCrypto/utils |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | app | RustCrypto/traits |
| crypto_box | 0.9.1 | Apache-2.0 OR MIT | app | RustCrypto/nacl-compat |
| crypto_secretbox | 0.1.1 | Apache-2.0 OR MIT | app | RustCrypto/nacl-compat |
| curve25519-dalek | 4.1.3 | BSD-3-Clause | app | dalek-cryptography/curve25519-dalek |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 | app | dalek-cryptography/curve25519-dalek |
| digest | 0.10.7 | MIT OR Apache-2.0 | app | RustCrypto/traits |
| ed25519 | 2.2.3 | Apache-2.0 OR MIT | app | RustCrypto/signatures |
| ed25519-dalek | 2.2.0 | BSD-3-Clause | app | dalek-cryptography/curve25519-dalek |
| generic-array | 0.14.7 | MIT | app | fizyk20/generic-array |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | app | rust-random/getrandom |
| hmac | 0.12.1 | MIT OR Apache-2.0 | app | RustCrypto/MACs |
| http | 1.5.0 | MIT OR Apache-2.0 | app, http-ureq | hyperium/http |
| httparse | 1.10.1 | MIT OR Apache-2.0 | app, http-ureq | seanmonstar/httparse |
| inout | 0.1.4 | MIT OR Apache-2.0 | app | RustCrypto/utils |
| itoa | 1.0.19 | MIT OR Apache-2.0 | app | dtolnay/itoa |
| jni | 0.21.1 | MIT/Apache-2.0 | app | jni-rs/jni-rs |
| jni | 0.22.4 | MIT OR Apache-2.0 | app | jni-rs/jni-rs |
| jni-macros | 0.22.4 | MIT OR Apache-2.0 | app | jni-rs/jni-rs |
| jni-sys | 0.3.1, 0.4.1 | MIT OR Apache-2.0 | app | jni-rs/jni-sys |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | app | jni-rs/jni-sys |
| libc | 0.2.191 | MIT OR Apache-2.0 | app | rust-lang/libc |
| memchr | 2.8.3 | Unlicense OR MIT | app | BurntSushi/memchr |
| ndk | 0.9.0 | MIT OR Apache-2.0 | app | rust-mobile/ndk |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | app | rust-mobile/ndk |
| num_enum | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | app | illicitonion/num_enum |
| num_enum_derive | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | app | illicitonion/num_enum |
| opaque-debug | 0.3.1 | MIT OR Apache-2.0 | app | RustCrypto/utils |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 * | app, http-ureq, Linux | rustls/openssl-probe |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | app, http-ureq | servo/rust-url |
| poly1305 | 0.8.0 | Apache-2.0 OR MIT | app | RustCrypto/universal-hashes |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | app | bkchr/proc-macro-crate |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | app | rust-random/rand |
| ring | 0.17.14 | Apache-2.0 AND ISC | app, http-ureq | briansmith/ring |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | app | djc/rustc-version-rs |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | app, http-ureq | rustls/rustls |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT * | app, http-ureq, Linux | rustls/rustls-native-certs |
| rustls-pki-types | 1.15.1 | MIT OR Apache-2.0 | app, http-ureq | rustls/pki-types |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | app, http-ureq | rustls/rustls-platform-verifier |
| rustls-platform-verifier-android | 0.2.0 | MIT OR Apache-2.0 | app, http-ureq | rustls/rustls-platform-verifier |
| rustls-webpki | 0.103.16 | ISC | app, http-ureq | rustls/webpki |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | app | dtolnay/rustversion |
| salsa20 | 0.10.2 | MIT OR Apache-2.0 | app | RustCrypto/stream-ciphers |
| same-file | 1.0.6 | Unlicense/MIT | app | BurntSushi/same-file |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | app, http-ureq, macOS/iOS | kornelski/rust-security-framework |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | app, http-ureq, macOS/iOS | kornelski/rust-security-framework |
| semver | 1.0.28 | MIT OR Apache-2.0 | app | dtolnay/semver |
| serde | 1.0.229 | MIT OR Apache-2.0 | app | serde-rs/serde |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | app | serde-rs/serde |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | app | serde-rs/serde |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | app | serde-rs/json |
| sha1 | 0.10.6 | MIT OR Apache-2.0 | app | RustCrypto/hashes |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | app | RustCrypto/hashes |
| shlex | 2.0.1 | MIT OR Apache-2.0 | app, http-ureq, build time (cc) | comex/rust-shlex |
| signature | 2.2.0 | Apache-2.0 OR MIT | app | RustCrypto/traits |
| simd_cesu8 | 1.2.0 | Apache-2.0 OR MIT | app | seancroach/simd_cesu8 |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | app | rusticstuff/simdutf8 |
| subtle | 2.6.1 | BSD-3-Clause | app | dalek-cryptography/subtle |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | app | dtolnay/thiserror |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | app | dtolnay/thiserror |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | app | Lokathor/tinyvec |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | app | toml-rs/toml |
| toml_edit | 0.25.19+spec-1.1.0 | MIT OR Apache-2.0 | app | toml-rs/toml |
| toml_parser | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | app | toml-rs/toml |
| typenum | 1.20.1 | MIT OR Apache-2.0 | app | paholg/typenum |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | app | unicode-rs/unicode-normalization |
| universal-hash | 0.5.1 | MIT OR Apache-2.0 | app | RustCrypto/traits |
| untrusted | 0.9.0 | ISC | app, http-ureq | briansmith/untrusted |
| ureq | 3.5.0 | MIT OR Apache-2.0 | app, http-ureq | algesten/ureq |
| ureq-proto | 0.6.5 | MIT OR Apache-2.0 | app, http-ureq | algesten/ureq-proto |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 | app, http-ureq | algesten/utf8-zero |
| version_check | 0.9.5 | MIT/Apache-2.0 | app | SergioBenitez/version_check |
| walkdir | 2.5.0 | Unlicense/MIT | app | BurntSushi/walkdir |
| webpki-root-certs | 1.0.11 | CDLA-Permissive-2.0 | not built (rustls-platform-verifier, wasm32 only) | rustls/webpki-roots |
| winnow | 1.0.5 | MIT | app | winnow-rs/winnow |
| zmij | 1.0.23 | MIT | app | dtolnay/zmij |
| crunchy | 0.2.4 | MIT | not built (half, spirv target only) | eira-fransham/crunchy |
| fiat-crypto | 0.2.9 | MIT OR Apache-2.0 OR BSD-1-Clause | not built (curve25519-dalek fiat backend) | mit-plv/fiat-crypto |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | not built (Windows) | rust-lang/cc-rs |
| schannel | 0.1.30 | MIT * | not built (Windows) | steffengy/schannel-rs |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | not built (WASI) | bytecodealliance/wasi |
| winapi-util | 0.1.11 | Unlicense OR MIT | not built (Windows) | BurntSushi/winapi-util |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | not built (Windows) | microsoft/windows-rs |
| windows-sys | 0.45.0, 0.52.0 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | not built (Windows) | microsoft/windows-rs |
| windows-targets | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_aarch64_gnullvm | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_aarch64_msvc | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_i686_gnu | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_i686_msvc | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_x86_64_gnu | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_x86_64_gnullvm | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |
| windows_x86_64_msvc | 0.42.2, 0.52.6 | MIT OR Apache-2.0 * | not built (Windows) | microsoft/windows-rs |

---

## Milestone 2.5: first real slice (sign-in, device approval, notes list)

### UI framework (P2 Task 6 review)
- **P2 (Task 6 review).** A window-level overlay layer: dialogs, snackbars and menus placed against the window, not against the box they are built in, and ordered among themselves. It replaces the dialog scrim covering only its own box (so a dialog inside a scroll view leaves the rest of the screen uncovered), and lets a snackbar shown during a dialog sit in a defined order (above it and inside the modal, or held until it closes); today the docs tell callers not to do that, and `a_snackbar_shown_during_a_dialog_paints_above_it_but_is_out_of_reach` pins the current behaviour. The same layer should give chained dialogs a defined focus order. Since the P2 fix wave the app clears a focus on a detached element, so nothing is ever focused out of the tree, but a dialog opened from another dialog's action still depends on build order: built after the first, the first's close runs first and the original opener gets the focus back when the second closes; built before it, the second saves the first's action button, which closes with its dialog, so the focus ends on nothing (`a_dialog_gives_the_focus_back_only_to_what_is_still_there` and `a_chained_dialog_built_after_its_opener_gives_the_focus_back_to_the_first_opener` pin both).
  - Beside it (P2 final review, M7, low priority): an actionable snackbar leaves after 10 s even while an accessibility service is active, where Android keeps it longer for a screen-reader user; the widget cannot see that, because whether a service is active is not in `Env`.
  - Beside it (P2 final review, M8): `show_snackbar` targets the last live snackbar host through a thread-local, so with no host on the top screen it shows on a covered one. Revisit the API (a host handle, or the overlay layer owning snackbars) before publishing the framework.
- **P2 (Task 6, fix round 6).** Feed the thermal status (`PowerManager.getCurrentThermalStatus`, its listener) and the display's refresh rate into the same decision as `Env::power_saving`, so a hot or slow-display device also steps its animations less often.
- **P2 (Task 6, fix round 6).** Other motion could shorten or skip while `Env::power_saving` is true: navigator transitions, springs and tweens (today only the progress bar's sweep slows).
- **P2 (Task 6, fix round 4).** An absolute `Ticker::sleep_until(frame_ns)`, so stepped motion wakes exactly on its step boundaries; then the 1 ms `STEP_SLACK_NS` in `ui-widgets/src/progress.rs` (which absorbs the few ns `sleep`'s f32 ms rounding leaves) can go.
- **P2 (Task 6 review).** An allocation-free `Signal::set` notify path: reuse the runtime's mark stack and visited set instead of allocating per set (a ticker that sets a signal every frame costs about 12 UI-thread heap operations a frame, measured with the spinner). Then an allocation-free `Navigator::publish`, proved by a host heap test over a push transition. Until then the spinner keeps its phase in a `Cell`.
- **P2 (final review, M19).** Builder setters for `EditColors` and `InputConfig` (`InputConfig::new(kind).action(..).suggestions(..)`, say) before publishing the framework: their `const fn new` takes every field positionally (three colours; a kind, an action, a bool and a capitals setting), which is easy to get wrong in order; the docs state the order until then.

### Lock, wipe and the screen
- **O-I1. Wipe path. Secret handling: spec and threat model first.** Partly done in 2d-3: `GlyphAtlas::clear` and `clear_text_caches` exist (Tasks E and L). The rest stays open.
  - A sensitive text element that wipes on replace, on an equal-content early return, and on drop. The text API must accept a zeroizing type.
  - `GlyphAtlas::clear()` and `TextPainter::wipe()`.
  - `Backend::purge()`: recreate the atlases, zero staging, drop the last scene.
  - `Navigator::reset()` with no animation.
  - One `App::wipe_sensitive()` that forces a repaint.
  - Tests for each.
- **O-I2.** ✅ Fixed in 2d-3 (Task G). A skipped frame (fence or acquire timeout) is never redrawn (`ui-render/src/vulkan/mod.rs`). Add a `skipped` flag that `stale()` reads, and a `FakeBackend` retry test.
- **F-M11.** A revealed secret stays revealed after focus leaves and across background/foreground. Re-mask on focus loss and on lock.

### Host lifetime and failure
- **O-I4. Lifecycle model change: spec first.**
  - A process-scoped host that survives Activity recreation; the Activity only attaches and detaches the surface.
  - Decide on `density|locale|layoutDirection` in `configChanges`.
- **O-I3.**
  - Report a fatal state to Kotlin.
  - On a render failure, recreate the backend once.
  - On a UI-thread panic, poison and wipe the host and show a failure screen.
  - Decide whether a poisoned host may keep keys.
- **O-I7.**
  - A root-view seam: `Host::new` takes the app builder, and the gallery becomes a feature. ✅ Done differently in P1 (2026-11-13, commit `4502636d`): each app is its own `cdylib` crate that names its root view with `platform_android::app!`; the gallery is `gallery-android`, not a feature. Of the other three points, the first two are open; the third is done (part C, below).
  - A handle table or a generation-checked global host. ✅ Done 2026-11-19: `nativeCreate` hands Kotlin a handle, never the address, from a table on the UI thread (`framebind-android/src/handles.rs`, at most `MAX_LIVE_HOSTS` hosts); handles are never reused, so a destroyed host's handle finds nothing and a second `nativeDestroy` frees nothing.
  - A thread assert in `app()`. ✅ Done 2026-11-19 as a refusal, not an assert: the table is the UI thread's own, so a handle passed on another thread finds no host (`another_thread_finds_no_host`).
  - A designed channel from core threads to the UI thread (`JavaVM` attach and a wake) for the blocking `Transport`. ✅ Done by milestone 2.5 part C ([plan](2026-11-17-m25-c-ui-channel.md), committed in `965552d3`; [D-PLUGIN-13](../decisions.md#d-plugin-13)): `ui_channel` and `spawn`, woken through a flag in the plugin queue, without a `JavaVM` attach (D-PLUGIN-04).
- **O-M8.** Check for a null `Surface` before `ANativeWindow_fromSurface`. ✅ Done 2026-11-19: `surface::window_from_surface` returns no window for a null reference without the lookup (`a_null_surface_gets_no_window_and_no_lookup`).
- **O-M9 / F-M12.** If a panic hook is added, it logs only the location, never the message: `str` slice panics quote the text.
- **O-M13.** Release still logs frame statistics and ships the gallery. Gate both behind the root-view seam. ✅ Done 2026-11-19: a release build logs the `frames=` line only when the system property `debug.framebind.frame_stats` is `1` (`stats::frame_stats_logged`, read once in `nativeCreate`), which `scripts/measure.sh` and `scripts/compare.sh` set; a debug build always logs it. The gallery ships in no other app since P1: each app is its own `cdylib` with `app!`.

### Network and session
- **O-I5.** A lost refresh answer signs the user out (`memento-core/src/api/client.rs`). Retry a sent refresh at once, inside the server's 30 s reuse grace. A longer server-side grace is a backend change and needs approval.
- **O-M5.** `Instant` doesn't count deep sleep on Android. Use a boot-time clock in the Android `Clock`.
- **O-M10.** Add the network security config and `usesCleartextTraffic="false"` together with `INTERNET`.
- **O-M7.** `SignedInUser`'s `Debug` prints the email. Redact it.

### Input and screen safety
- **O-M11.** ✅ Fixed in milestone 2.5 part S task 13 ([plan](2026-11-19-m25-s-security-hardening.md); built, uncommitted on 2026-12-05; phone step not run): the Rust host drops fully obscured touches by default (`AppConfig::accept_obscured_touches` turns it off), and `HostActivity` hides other apps' overlays on API 31+ when the app holds `HIDE_OVERLAY_WINDOWS`; the gallery declares it ([D-SEC-15](../decisions.md#d-sec-15)). The finding as written: "Overlay protection: `filterTouchesWhenObscured`, or `setHideOverlayWindows` on API 31+."
- **F-M2.** A restart on the same field reopens a keyboard the user closed. StartInput should say whether focus moved, and the keyboard is shown only then. Fixed on 2026-11-20 (O-146): `StartInput::focus_moved`, `REQUEST_RESTART_INPUT`.
- **F-M3.** `KeyCommand`'s derived `Debug` prints `Insert(char)`. Replace it with a manual `Debug`.
- **F-M10.** ✅ Fixed in milestone 2.5 part S task 9 ([plan](2026-11-19-m25-s-security-hardening.md); built, uncommitted on 2026-12-05): `App`'s drop wipes the text of each `PlatformRequest::Copy` the host never took. A queued `PlatformRequest::Copy` was freed unwiped if the app dropped with it still in the outbox.
- **F-M6.** On API 30–34, `adjustResize` shrinks the SurfaceView on every keyboard open and close. (Since 2026-11-14 there is no `SurfaceView`: the host draws into the window's own surface and the IME inset reaches Rust as an inset; recheck whether this still applies.) Watch for a black or stretched frame on such a phone.

### Plugin channel (from P1's final review, 2026-11-13)
- **P1-I3.** ✅ Fixed in milestone 2.5 part B (built and reviewed, uncommitted on 2026-11-17; [plan](2026-11-17-m25-b-plugin-executors.md); D-PLUGIN-11): a pool per background plugin and the `plugin-control` thread; both tests below exist (`aBlockedOnCallOfOnePluginDoesNotDelayAnotherPlugin`, `aCancelReachesAPluginWhileItsOnCallBlocks` in `PluginExecutorsTest`). Its native comparison is open (R-DX-7). **Background plugins: decide in 2.5's spec, before the HTTPS transport.** P1 accepted one shared background thread for every plugin with `runsOnMain = false` (future spec item 10).
  - A per-plugin executor: on one shared thread, a slow HTTPS request holds back every other background plugin.
  - A cancel path of its own: `onCancel`, `onListen` and `onUnlisten` run on the same thread as `onCall`, so a background plugin blocked in `onCall` cannot be cancelled until it returns. A per-plugin executor alone does not fix that.
  - Tests: a blocked `onCall` on one plugin does not delay another plugin's call; a cancel reaches a plugin while its `onCall` blocks.
- **P1-D1.** A `BlockingChannel` is tied to one `App`: after the activity is recreated, a core thread that kept the old one gets `HostGone` for ever. Decide with O-I4 (a process-scoped host) and O-I7 (the core-thread channel) where the transport's channel lives.

### Clipboard
- **O-I6 / F-I2.** ✅ Fixed in milestone 2.5 part S task 12 ([plan](2026-11-19-m25-s-security-hardening.md); built, uncommitted on 2026-12-05; phone step not run): a copied secret was not cleared while the app was in the background, because Android hides the clip from an app without focus and the 60 s handler stops once the process is frozen. The clear is now blind when the clipboard cannot be read, an inexact `ELAPSED_REALTIME` alarm runs `ClipClearReceiver` in a frozen or ended process, and a sensitive copy is refused below API 33 ([D-SEC-13](../decisions.md#d-sec-13)). The choice still goes on the security page (task 18).
- **T8.** An empty clipboard leaves a pending clear that is re-checked on every resume. Harmless.

### From P2: component foundations (for the widgets before Milestone 3)

> Note (2026-11-15): this section and the next sit under the "Milestone 2.5" heading, but not all of their items belong to 2.5. [`roadmap.md`](../roadmap.md) now assigns each one (phases in its §5, tiers in its §4.7): the "remove animations" setting, the core refusing disabled taps and the numeric range with a meter role go with milestone 2.5 (R-CORE-6, R-CORE-10); more colour roles go with P3 and installable themes after Android v1 (R-CORE-15); the arc or path primitive after Android v1 (R-CORE-13); the `TestNative` helper with the shared test library after Android v1 (R-DX-1); column wrap and percentage children later (R-CORE-14, tier 3). The two "decided" items need no work.
- **P2 (Task 2b review).** A percentage-width child of a row with no width of its own (fit-content) is sized from its content while the row is measured, so width-dependent text at, say, 25 % can need more height than its frame gives it, with or without wrap. Pre-existing, and it matches CSS sizing only partly; fixing it changes the layout of non-wrapping rows too, so it needs its own tests over today's layouts. Until then, give such a row a width.
- **P2 (Task 6 plan).** The system's "remove animations" setting (Android's animator duration scale) is not known to the framework, so animated widgets (the spinner, transitions) always animate. Pass it from the host like the font scale, and let animations jump to their end when it is 0.
- **P2 (Task 2).** The canvas `Painter` has no arc or path primitive, so a spinner is drawn as dots, and a ring or a pie chart cannot be drawn. Add an arc (or a general path, filled and stroked) behind the `Backend` trait when a widget needs it.
- **P2 (Task 5 review).** `Semantics::disabled` takes an element out of the focus order and refuses accessibility actions, but a pointer tap still runs its `on_tap`: each widget removes or ignores its own tap handler while disabled. Consider making the core refuse a disabled element's tap and activation itself, so a widget cannot forget. Note (2026-11-17): answered no by the maintainer (decision 13 of the milestone 2.5 spec); each widget handles it, and the core has an opt-in instead, `BuildCx::enabled_while` (built in milestone 2.5 part E, uncommitted; D-A11Y-07, its update).
- **P2 (Task 5 review).** The theme-token structs (`Colors`, `TypeScale`, `TypeStyle`, `Space`, `Radius`, `Theme`) are `#[non_exhaustive]` with no constructor, so they cannot be built from scratch: copy one (`theme(dark)`, `SPACE`, `RADIUS`, `TypeScale::get`) and assign its fields, the documented way for now. Add constructors or builders when custom themes are designed. The documentation pass (2026-11-15) adds: a modified `Theme` changes nothing on screen, since widgets call `theme(dark)` themselves, so custom themes also need a way to install one (`crates/ui-widgets/src/theme.rs`).
- **P2 (Task 5, decided).** `LayoutStyle`, `Semantics`, `Edges`, `Insets` and `Modifiers` stay plain `Default` field-bag structs: struct-update syntax (`..Default::default()`) is the rule (see `docs/component-contract.md`), and adding a field to one of them is a minor change for callers that follow it. The structs that may grow without a `Default` (`ShadowStyle`, `EditColors`, `InputConfig`, `IconData`) are `#[non_exhaustive]` with a `const fn new`.
- **P2 (Task 5, decided).** Host-facing enums (`PlatformRequest`, `ImeEdit`, `InputKind`, `EnterAction`, `Capitalize`, `MenuAction`, `AccessibilityChange`) stay exhaustive, so a host must handle a new request: a new variant is a breaking change for hosts, on purpose.
- **P2 (Task 7 review).** `Semantics` has no numeric range: a value is a string only, so `progress_bar` and a strength meter reach Android as a content description ("Upload, 40%", see the patched adapter's `PATCHES.md`) and never as a range. Add an optional range (min, max, now) mapped to accesskit's numeric value, min and max, and so to Android's `RangeInfo`; serve `progress_bar` with it, and add a meter role (accesskit `Meter`) for meters.
- **P2 (Task 7 review).** `TestNative::install` sends the calls held while the app's root was built before any `answer` is set, so a test must `take` them and reply through `app.plugin_bridge().reply` by hand. Add a helper that installs with its answers already set (say `TestNative::install_answering(app, channel, f)`), so held calls are answered too.
- **P2 (Task 2b).** Column wrap is not implemented: a column with `FlexWrap::Wrap` is laid out as with `NoWrap`. Add it when a widget needs it (a grid of tiles), with the same measure and layout agreement as row wrap.

### From the documentation pass (2026-11-15)

> Note (2026-11-15, after the roadmap): owners per [`roadmap.md`](../roadmap.md). "API before publishing" and the `platform-android` API list: R-PKG-6, fixed before the first release. `build-android.sh` hard-coding the gallery and the second app's wiring: R-PKG-2, milestone 2.5. The app-author gaps: R-CORE-9, the form gaps with milestone 2.5 and the rest with P3. The Kotlin half's tests: R-PKG-5, now. The limit and sensitive flag check: R-PKG-2, then R-PKG-7. The test font from outside `mobile/`: R-OSS-5, now. Bidirectional text: R-CORE-18 (tier 3). `virtual_list` row heights: R-CORE-14 (tier 2). Scale and rotation: R-CORE-13 (tier 2). The spring's allocations: R-CORE-5, milestone 2.5.

Found while documenting every public item and writing the guides. The clean-up pass of the same day fixed the doc comments, narrowed what was public by accident, made `Painter::shadow` take one radius, removed `App::key` and `App::set_dark`, and added the focus check and GPU memory to `scripts/measure.sh`; what is below needs a decision or is feature work.

**API before publishing:**
- `SpringSpec::is_settled(displacement, velocity)` takes no `self`: it uses fixed thresholds, not the spec. Make it a method that uses the spec or a free function (`crates/ui-core/src/anim.rs`).
- `Channel::listen` returns no handle, so a listener cannot be removed before its scope goes (`crates/ui-core/src/plugin/channel.rs`).
- `Snackbar::new` is the only method-style widget constructor; every other widget is a free function (`button(..)`, `text_field(..)`) (`crates/ui-widgets/src/snackbar.rs`).
- `Direction` defaults to `Column` (CSS defaults to row); decide and document before the API is fixed (`crates/ui-layout/src/style.rs`).
- `ui_layout::Frame` is re-exported as `LayoutFrame` by `ui-core`: one type, two names (`crates/ui-core/src/lib.rs`).
- `MAX_PX` is public while the depth and pass caps are not (`crates/ui-layout/src/flex.rs`).
- `LayoutTree::node_count` scans every slot, so it costs the tree's capacity, not its node count (`crates/ui-layout/src/tree.rs`).
- `Scene` has no `new` (only `Default`), and `Quad`, `Shadow`, `Glyph` and `ColorGlyph` derive nothing (no `Clone`, `Copy`, `Debug` or `PartialEq`, which `Line` has) (`crates/ui-render/src/scene.rs`).
- The grey atlas's `TextureUpload` variants have no prefix (`Resize`, `Region`, `Clear`) while the colour atlas's have one (`ColorResize`, `ColorRegion`, ...) (`crates/ui-render/src/backend.rs`).
- The Gradle property `memento.allowScreenshots` carries the app's name, and a framework app would copy it. Renaming it is a build-config change: the maintainer decides (`android/app/build.gradle.kts`). ✅ Done 2026-11-15: the property is `ui.allowScreenshots`, the gallery's id `ui.gallery` and `rootProject.name` `ui` (D-OSS-08).
- `scripts/build-android.sh` hard-codes `gallery-android` as the app crate (`scripts/build-android.sh`). ✅ Fixed in milestone 2.5 part A (2026-12-06, [plan](2026-11-17-m25-a-app-manifest.md)): `--app <folder>` reads the crate and the Gradle root from the app's `framebind-app.properties`.
- `platform-android` has no public-API list or `public_api` test. After the clean-up pass its public surface is only `app!`, `AppSpec` and `AppSpec::new` (`crates/platform-android/src/lib.rs`, `docs/public-api/`).

**App-author gaps** (from the guides; the last four lines are the architecture writer's limits):
- `Button` has no `enabled` (`IconButton` has one) (`crates/ui-widgets/src/button.rs`). Note (2026-11-17): built in milestone 2.5 part E (`Button::enabled`, uncommitted).
- No widget shows or hides its child from a signal; the gallery's `shown_while` is private (`crates/ui-gallery/src/widgets.rs`). Note (2026-11-19): planned as `show_when`, milestone 2.5 part K task 7; not built on that date.
- `navigator(root)` gives the root screen no handle to push from (`crates/ui-widgets/src/nav.rs`). ✅ Built in milestone 2.5 part K (2026-11-19): the root closure receives the `Navigator` (D-API-15).
- No way to get a field's `ElementId` or to move the focus to the next field from code (`crates/ui-widgets/src/field.rs`, `crates/ui-core/src/app.rs`). Note (2026-11-15): this line is inaccurate. `View::build` returns the field's `ElementId` and writing `Env::focus` moves the focus (`building-an-app.md` §10; the gallery's `focus_next`). What is missing is a focus handle on `TextField` and focus scopes (roadmap R-CORE-9). Note (2026-11-17): the focus handle is built in milestone 2.5 part E (`FocusHandle`, `TextField::focus_handle`, uncommitted); focus scopes are open.
- `TextField` has no error or helper text slot (`crates/ui-widgets/src/field.rs`). Note (2026-11-17): the error slot is built in milestone 2.5 part E (`TextField::error`, uncommitted); the helper text slot is open.
- `Flex` has no width, height, min or max options (`crates/ui-widgets/src/containers.rs`).
- Every text takes a closure (`|| "Save".to_owned()`), even a fixed one; the gallery's `label()` helper is private (`crates/ui-widgets/src/text.rs`). ✅ Built in milestone 2.5 part K (2026-11-19): text arguments take `impl Into<TextValue>`, so `"Save"` works (D-API-14).
- A second app cannot be wired in without editing `scripts/build-android.sh` and the one Kotlin app module (`android/app/`). ✅ Fixed in milestone 2.5 part A (2026-12-06): the first-party app has its own manifest and Gradle root (`mobile/app/`) and edits no framework file.
- The Kotlin half of a plugin cannot be unit-tested: `PluginCall`'s constructor is internal (`android/host/src/main/java/ui/host/plugin/`).
- Nothing checks that Kotlin's `Plugin.maxMessage` and `sensitive` agree with Rust's `Channel::max_message` and `Channel::sensitive` (`crates/ui-core/src/plugin/channel.rs`, `android/host/`). Note (2026-12-06): built in milestone 2.5 part A for a plugin class with a public constructor without a parameter, through the unit test the Gradle plugin generates from the crate's `[package.metadata.framebind]` and the app's manifest; a plugin whose constructor takes arguments compares its values with the generated constants in its own test, and the rest waits for the plugin generator (R-PKG-7).
- `PluginError::Cancelled` is never produced (`crates/ui-core/src/plugin/bridge.rs`). ✅ Fixed in milestone 2.5 part B (2026-11-17, uncommitted): a cancelled `CancelToken` produces it for `BlockingChannel::call_with`.
- A sleeping ticker's callback is not given its own handle (it needs an `Rc<Cell<Option<Ticker>>>`), and its step state must live in a `Cell` (`crates/ui-core/src/anim.rs`).
- The framework crates' tests load a font from `website/public/pdf-fonts`, outside `mobile/`, which breaks when the framework moves to its own repository (`crates/ui-core/src/tests.rs` and the other crates' test helpers).
- Effects run only at a flush (by design, documented); an app that writes a signal outside `App::update` or a handler sees nothing until the next one (`crates/ui-core/src/app.rs`).
- ✅ Fixed in the clean-up pass: `scripts/measure.sh` checks the app is focused before each input and reports GPU memory (`scripts/measure.sh`).
- Text is laid out left to right only: no bidirectional text (`crates/ui-text/src/wrap.rs`).
- `virtual_list` supports fixed row heights only, and a row's content is not clipped to its row (guides and architecture writers) (`crates/ui-widgets/src/list.rs`). The first half is built: `VirtualList::measured` (2026-12-16); the clipping is open.
- `Transform` translates only: no scale or rotation (guides and architecture writers) (`crates/ui-core/src/style.rs`).
- A running spring allocates every frame: `Clock::step` returns a `Vec`, and `Signal::set` boxes (the `Signal::set` half is the P2 Task 6 item above) (`crates/ui-core/src/anim.rs`).

---

## Milestone 1d: sync, store and offline queue

- **O-M1.** Legacy plaintext fields in records are plain `String`s and are parsed through `serde_json::Value` (`api/records.rs`, `api/items.rs`). Use zeroizing strings, or document them as known residue.
- **O-M2.** One bad item fails a whole page (`api/items.rs`), so sync could stall on it forever. Skip and count bad items, or report them.
- **O-M3.** Deletes carry no version, so a replayed offline delete removes an item edited elsewhere. Decide in the 1d design.
- **O-M4.** A retried update after a lost answer looks like a conflict with itself. The queue compares `current` with what it sent before asking the user.
- **O-M6.** Fields have no AAD, and legacy plaintext is accepted from the server. This is inherited from the shared format on every client. Record it in the threat model (spec §7.3); don't fix it here.

---

## Milestone 4: hardening and the Play Store release

- **O-M12.** Fail the build if `ALLOW_SCREENSHOTS` is set together with the store signing config.
- **O-M37.** Build with `cargo ndk build --locked`.
- **O-M38.** Debug and release write the same `jniLibs` folder. Separate them.
- **O-M39.** Add Gradle dependency verification metadata.
- **O-M14.** Add an app icon; review `taskAffinity` and `launchMode`.
- Record each shipped crate's audit status (spec §10).

---

## After Android v1: desktop and iOS accessibility adapters

- **2d-1 (Task 8b review).** ui-core sends a text input's name as both its `label` and its `placeholder`, because AccessKit shows a placeholder only while the field is empty. The patched Android adapter reads the pair once. When `accesskit_macos`, `accesskit_windows` or `accesskit_unix` arrive, check each for double reading ("Email … Email") with VoiceOver, Narrator and Orca. Where it reads twice, drop `set_placeholder` for that platform or remove the duplicate in the adapter, with a test.
- **2d-1 (Task 8b).** Drop `mobile/vendor/accesskit_android` once AccessKit releases the four changes listed in its `PATCHES.md`, and pin the released version.
- **P2 (Task 4 review).** The vendored adapter's `NodeIdMap` is never pruned (its `node_removed` is a TODO, see `PATCHES.md`): every removed node, so every announcement too, leaves two map entries until accessibility is turned off (`Host::a11y_deactivate` drops the adapter). Negligible at human rates (a few entries per announcement); fix it with the upstream proposal if AccessKit takes it.
