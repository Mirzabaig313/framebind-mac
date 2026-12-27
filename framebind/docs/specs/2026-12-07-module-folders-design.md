# A folder per module with children (design)

**Status:** written on 2026-12-07 from the maintainer's decision of the same day, revised the same day with the maintainer's decisions on the path updates, the lint and the panic line, and with the coordinator's rulings on the order and the living docs (section 11); built on 2026-12-08. The plan is [`../plans/2026-12-07-module-folders.md`](../plans/2026-12-07-module-folders.md).

**Read at:** commit `cb464a1b` (`redesign`), slice B task 9 (`framebind-apple`, `framebind-gallery-apple`, the C functions of the Swift shell). Since `0e1b5ef1`, where this design was first read, `framebind/` changed by slice B's commits only: `1fb61f4d` (task 13: `framebind-core`, its public-API list and docs) and `cb464a1b` (task 9: `framebind-apple` and `framebind-gallery-apple` tracked, `framebind-host` changed with the new `page_lock/posix.rs`, `framebind-android/src/page_lock.rs`, `framebind-render/src/metal.rs`, the root `Cargo.toml` and `Cargo.lock`, and docs). Slice B tasks 10 and 15 run with uncommitted files (`apple/`, `benchmarks/apple-swiftui/`, `scripts/build-apple.sh` and shared docs). Every count below names the command that gives it, so a task re-runs it before it starts.

## 1. The decision

The maintainer asked why only tests had folders while the main code sat in long flat lists. Rule 18 puts every test module in a file of its own, and rule 84 says a module is `name.rs` with its parts in `name/part.rs` and no new `mod.rs`. So a module with tests is a file `name.rs` beside a folder `name/` that often holds only its tests: of the 175 tracked folders below `crates/*/src/` at `cb464a1b`, 95 hold only their tests (`tests.rs`, with or without `tests/`), and 87 hold `tests.rs` alone (`git ls-tree -r --name-only cb464a1b -- crates`, folders below each `src/`).

The maintainer chose this layout (2026-12-07):

- **A folder per module.** A module with children (its parts or its tests) is a folder `name/`, and its code lives in `name/mod.rs`.
- A module with no children stays `name.rs`.
- A file `name.rs` never sits beside a folder `name/` that holds its child modules.
- It replaces rule 84's "no new `mod.rs`" (the maintainer, 2026-11-24). Rule 84 and every rule that names the old form are rewritten (section 6).
- It runs beside slice B ("Metal in a Mac window", [`../plans/2026-12-06-metal-window.md`](../plans/2026-12-06-metal-window.md)). Slice B's new code is written in the new layout: `framebind-apple` (`src/ffi/mod.rs`, `src/fonts/mod.rs`, `src/log/mod.rs`, `src/page_lock/mod.rs`; `tests/header.rs` reads `src/ffi/mod.rs`) and B task 13's `framebind-core/src/scroll_input/mod.rs`.

## 2. Scope

| Folder | In scope | Why |
| --- | --- | --- |
| `crates/*` | yes | framework crates of the workspace |
| `plugins/*/rust` | yes | framework plugin crates (`framebind-plugin-demo`, `framebind-plugin-live-update`) |
| `examples/*` | yes | `framebind-widget-pack-example` |
| `fuzz/` | yes, nothing moves | its own workspace (`fuzz/Cargo.toml` has a `[workspace]`), but framework code: five `[[bin]]` targets in `fuzz/fuzz_targets/`, each a crate root named by its `path`, no `mod` declarations, and no `name.rs` beside a folder `name/`. The rule binds a module it gains later; the lint of section 5 does not reach it |
| `vendor/` | no | the patched `accesskit_android`, kept as delivered (it also does not opt into `[workspace.lints]`) |
| `../mobile/` | no | the first-party app's own workspace (`../mobile/Cargo.toml`), private and not a framework crate; its `AGENTS.md` rules its layout, and it already uses `mod.rs` for its folders (`memento-core`'s `crypto/`, `api/`, `items/`, `tests/common/`, `tests/support/`). It reads no framework source path: it names the framework crates only as path dependencies (`../../../framebind/crates/<crate>`), which do not move, and `memento-app/src/tests.rs` includes a font from `website/`, not from a framework crate. Nothing in it changes |

Crate roots keep Cargo's names: `src/lib.rs`, `src/main.rs`, `build.rs`, `tests/name.rs`, and `tests/name/main.rs` for an integration test with modules (`framebind-test`'s `tests/harness/main.rs`). A module that integration tests share is `tests/name/mod.rs` (`framebind-core`'s `tests/surface/mod.rs`, which a file `tests/surface.rs` would turn into a test binary of its own). No crate holds a `.rs` file outside `src/` beside a folder of the same name (the move script's check, section 4).

## 3. The move

Each `src/**/name.rs` that has a folder `name/` beside it becomes `name/mod.rs`. Nothing else is renamed, and no module path changes: `mod name;` in a file resolves to `name.rs` or `name/mod.rs` alike, and a `mod name;` inside `name/mod.rs` resolves to `name/name.rs` as it did inside `name.rs` (the Rust Reference, "Module source filenames"). Only the existence of both forms at once is an error (E0761), which the move script refuses before it moves anything.

**167 files in 10 crates** at `cb464a1b` (slice B's commits since `0e1b5ef1` add modules in the folder form only, and `framebind-host`'s `page_lock/posix.rs` inside a pair already counted, so the count is the one of `0e1b5ef1`; `find <crate>/src -name '*.rs'` with a folder of the same name, per crate):

| Crate | Files |
| --- | --- |
| `crates/framebind-render` | 55 |
| `crates/framebind-core` | 37 |
| `crates/framebind-host` | 18 |
| `crates/framebind-text` | 17 |
| `crates/framebind-widgets` | 17 |
| `crates/framebind-gallery` | 10 |
| `crates/framebind-android` | 9 |
| `plugins/live-update/rust` | 2 |
| `crates/framebind-test` | 1 |
| `examples/widget-pack` | 1 |
| `crates/framebind-layout`, `crates/framebind-gallery-android`, `plugins/demo/rust`, `fuzz/`, `crates/framebind-apple`, `crates/framebind-gallery-apple` | 0 |

The files, by crate, below each crate's `src/`:

**`crates/framebind-android` (9):** `accessibility.rs`, `host.rs`, `host/tests.rs`, `ime.rs`, `ime/tests.rs`, `plugin_handles.rs`, `statistics.rs`, `system_fonts.rs`, `test_support.rs`

**`crates/framebind-core` (37):** `accessibility.rs`, `accessibility/tests.rs`, `activation.rs`, `animation.rs`, `announce.rs`, `app.rs`, `canvas.rs`, `editable.rs`, `element.rs`, `fling.rs`, `focus_handle.rs`, `focus_handle/tests.rs`, `gesture/recognizers.rs`, `gesture/velocity.rs`, `icon.rs`, `plugin.rs`, `plugin/bridge.rs`, `plugin/codec.rs`, `plugin/tests.rs`, `plugin/tests/blocking.rs`, `reactive/effect.rs`, `reactive/memo.rs`, `reactive/runtime.rs`, `reactive/runtime/tests.rs`, `reactive/scope.rs`, `reactive/signal.rs`, `semantics.rs`, `style.rs`, `testing.rs`, `tests.rs`, `text_input.rs`, `text_input/key_command.rs`, `text_input/tests.rs`, `ui_channel.rs`, `ui_channel/tests.rs`, `view.rs`, `warnings.rs`

**`crates/framebind-gallery` (10):** `lab.rs`, `plugins.rs`, `plugins/live_update.rs`, `plugins/live_update/stepper.rs`, `scene_set.rs`, `tests.rs`, `tests/lab_page.rs`, `tests/scene_set.rs`, `tests/scene_set/golden.rs`, `tests/scene_set/opaque.rs`

**`crates/framebind-host` (18):** `app_config.rs`, `handles.rs`, `host.rs`, `host/tests.rs`, `lab_property.rs`, `mapped_file.rs`, `mapped_file/mmap.rs`, `page_lock.rs`, `panic_hook.rs`, `plugin_native.rs`, `plugin_native/tests.rs`, `render_thread.rs`, `render_thread/tests.rs`, `statistics.rs`, `surface.rs`, `thread_name.rs`, `utf16.rs`, `zero_on_free.rs`

**`crates/framebind-render` (55):** `backend.rs`, `clip.rs`, `color.rs`, `cost.rs`, `cost/tests.rs`, `damage.rs`, `damage/tests.rs`, `draw_plan.rs`, `frame.rs`, `identity.rs`, `instances.rs`, `lines.rs`, `metal.rs`, `metal/flow.rs`, `metal/tests.rs`, `pack.rs`, `pack/opaque.rs`, `pack/opaque/tests.rs`, `purge.rs`, `renderer_config.rs`, `report.rs`, `scene.rs`, `scene/tests.rs`, `shaders.rs`, `staging.rs`, `testing.rs`, `testing/metal.rs`, `testing/reference.rs`, `testing/reference/tests.rs`, `testing/reference/tests/damage.rs`, `upload_plan.rs`, `vulkan/choices.rs`, `vulkan/depth.rs`, `vulkan/device.rs`, `vulkan/flow.rs`, `vulkan/lab.rs`, `vulkan/lab/depth.rs`, `vulkan/lab/kept.rs`, `vulkan/lab/opaque_check.rs`, `vulkan/lab/opaque_check/modes.rs`, `vulkan/lab/partial_check.rs`, `vulkan/lab/readback.rs`, `vulkan/lab/retention.rs`, `vulkan/occlusion.rs`, `vulkan/partial.rs`, `vulkan/pipelines.rs`, `vulkan/pipelines/groups.rs`, `vulkan/pipelines/pass_b.rs`, `vulkan/present_region.rs`, `vulkan/purge.rs`, `vulkan/retire.rs`, `vulkan/select.rs`, `vulkan/staging.rs`, `vulkan/timing.rs`, `warnings.rs`

**`crates/framebind-test` (1):** `accessibility.rs`

**`crates/framebind-text` (17):** `atlas.rs`, `colr/budget.rs`, `colr/composite.rs`, `colr/glyph.rs`, `colr/path.rs`, `edit.rs`, `fallback.rs`, `font.rs`, `fonts_xml.rs`, `hash.rs`, `icon.rs`, `layout.rs`, `secret_memory.rs`, `shape.rs`, `unwind.rs`, `weight.rs`, `wrap.rs`

**`crates/framebind-widgets` (17):** `dialog.rs`, `dialog/island.rs`, `field.rs`, `icons.rs`, `list.rs`, `navigator.rs`, `scroll.rs`, `scroll/tests.rs`, `scroll/view.rs`, `scroll/view/tests.rs`, `settle.rs`, `swipe.rs`, `swipe/tests.rs`, `tests.rs`, `tests/builtins.rs`, `tests/fields.rs`, `tests/form.rs`

**`plugins/live-update/rust` (2):** `registry.rs`, `tests.rs`

**`examples/widget-pack` (1):** `tests.rs`

**The `mod.rs` files that exist** follow the new layout and stay: ten tracked ones at `cb464a1b`, `framebind-core/src/reactive/mod.rs`, `src/gesture/mod.rs`, `src/scroll_input/mod.rs`, `tests/surface/mod.rs`, `framebind-render/src/vulkan/mod.rs`, `framebind-text/src/colr/mod.rs`, and `framebind-apple`'s `src/ffi/mod.rs`, `src/fonts/mod.rs`, `src/log/mod.rs`, `src/page_lock/mod.rs`. After the moves: 177 tracked `mod.rs` files (`find . -path ./target -prune -o -path ./vendor -prune -o -path ./scripts/fixtures -prune -o -name mod.rs -print`, on a scratch copy of `cb464a1b` with every crate moved).

**`#[path]` attributes and other layout exceptions.** Eleven `#[path]` attributes exist; none sits in a moved file and none names a moved file, so none changes:

- five in `tests/public_api.rs` of `framebind-layout`, `framebind-render`, `framebind-test`, `framebind-text` and `framebind-widgets`: `#[path = "../../framebind-core/tests/surface/mod.rs"]` (the shared scanner);
- three in `framebind-render/build.rs`: `shaders/compose.rs`, `shaders/msl.rs`, `shaders/slots.rs` (the crate-root `shaders/` folder of WGSL sources, not a module folder under `src/`);
- one in `framebind-render/tests/shader_layout.rs`: `../shaders/compose.rs`;
- two in `framebind-render/src/metal/tests/msl.rs` (`../../../shaders/msl.rs`) and `src/metal/pipelines.rs` (`../../shaders/slots.rs`). Both are top-level `mod` declarations (not inside an inline module), so the path is relative to the folder of the file that holds them, and neither file moves.

The other exceptions: the generated `framebind-widgets/src/icons.rs` (section 4.4), and `framebind-text/src/lib.rs`'s inline `test_support` module, which stays (section 4.5).

## 4. What breaks when a file moves one folder down, and the fix

The dry runs behind these findings moved the files in scratch copies under the session scratchpad: first of the working tree's `crates/`, `plugins/`, `examples/`, `android/`, `benchmarks/`, `scripts/` and `docs/architecture.md` (all 167 files), then of `git archive 1fb61f4d framebind` as a scratch git repository (all 167 for the counts; `live-update` and `core` through the whole method of section 8), and last of `git archive cb464a1b framebind` (all 167, for this revision's counts). They ran `scripts/check-size.sh`, `scripts/check-doc-facts.sh` and `scripts/check-doc-facts-test.sh` on the copies. Nothing was compiled.

### 4.1 File-relative paths: `include_str!`, `include_bytes!`, `concat!(env!(...))`, `#[path]`

`include_str!` and `include_bytes!` with a literal path read relative to the file that holds the macro. A moved file sits one folder deeper, so each such path gains one `../`. **16 lines in 13 moved files** (the move script prints them):

| Crate | File after the move | Lines |
| --- | --- | --- |
| `framebind-android` | `src/test_support/mod.rs` | 10 (`../../../../website/...` to `../../../../../website/...`) |
| `framebind-core` | `src/tests/mod.rs`; `src/accessibility/tests/mod.rs`, `src/focus_handle/tests/mod.rs`, `src/plugin/tests/mod.rs`, `src/text_input/tests/mod.rs`, `src/ui_channel/tests/mod.rs` | 17; 20, 20, 19, 18, 30 (the `MPLUS1p-Regular.ttf` font) |
| `framebind-gallery` | `src/tests/mod.rs` | 24, 27, 30, 31 (the font, `MPLUS1p-Latin.ttf`, `NotoColorEmoji-COLRv1-subset.ttf`, `fonts.xml`) |
| `framebind-widgets` | `src/tests/mod.rs`, `src/scroll/tests/mod.rs`, `src/scroll/view/tests/mod.rs`, `src/swipe/tests/mod.rs` | 24, 20, 23, 17 (the font) |
| `examples/widget-pack` | `src/tests/mod.rs` | 25 (`../tests/fixtures/...` to `../../tests/fixtures/...`) |

Three files that do not move read a file that does:

- `framebind-widgets/src/icons/tests.rs:16`: `include_str!("../icons.rs")` becomes `include_str!("mod.rs")`.
- `framebind-android/src/ime/tests/kotlin_twins.rs:42`: `concat!(env!("CARGO_MANIFEST_DIR"), "/../framebind-core/src/text_input.rs")` becomes `.../text_input/mod.rs`; line 402 is the label `"framebind-core/src/text_input.rs"` the test prints, and changes the same way.
- `framebind-android/src/ime/tests/request_codes.rs:207`: `"/../framebind-host/src/host.rs"` becomes `.../host/mod.rs`; the doc comment at line 226 names the same file.

`concat!(env!("CARGO_MANIFEST_DIR"), ...)` paths are relative to the crate folder, so a moved file that holds one needs no change; only the ones that name a moved file change (the two above). `concat!(env!("OUT_DIR"), ...)` (`shaders.rs`, `metal/pipelines.rs`) names build output and does not change. No `include!`, `file!()`, `line!()`-based path or `Location::caller` in a moved file depends on its path (`command grep` of the moved files; `framebind-host/src/panic_hook/tests.rs` uses `line!()` for its own lines only). The panic hook prints a file's name, which changes for a moved file: section 4.12.

### 4.2 `build.rs`

The two build scripts read no `src/` path. `framebind-gallery-android/build.rs` passes a link flag. `framebind-render/build.rs` reads `shaders/` (`cargo:rerun-if-changed=shaders`) and includes three files from it by `#[path]`. Its crate doc names `src/shaders.rs` (line 2), which becomes `src/shaders/mod.rs`: a comment change only.

### 4.3 Tests and scripts that read source files by path

| Reader | Reads | Fix |
| --- | --- | --- |
| `framebind-android/src/ime/tests/kotlin_twins.rs:42`, `request_codes.rs:207` | core's `text_input.rs`, host's `host.rs` | section 4.1 |
| `framebind-widgets/src/icons/tests.rs:16` | `icons.rs` | section 4.1 |
| `scripts/lab-energy-test.sh:834` | `crates/framebind-host/src/lab_property.rs` (twice on the line) | `lab_property/mod.rs`, by hand (the `$here/../crates/` form is not crate-qualified for `docs.sed`) |
| `scripts/lab-energy-test.sh:988` | `crates/framebind-gallery/src/plugins/live_update.rs` | `live_update/mod.rs`, by hand |
| `android/host/.../JniTwinsTest.kt`, `benchmarks/android-views/.../FieldsSourceTest.kt` | Rust files by path | section 4.8 (approved) |
| `scripts/check-doc-facts-test.sh` | its own fixture tree, `scripts/fixtures/doc-facts/tree/` (core `app.rs` at lines 60, 72, 152, 258, 264, 321; android `ime.rs` at 122, 142, 322) | none: the fixture keeps its paths, and `path-pass.sh` leaves the file out (it would otherwise rewrite those lines and fail the test). In the scratch run after the core move and the path pass, the test passes (265 checks `ok`, none `FAIL`) |
| `framebind-host/src/panic_hook/tests.rs:72, 112, 145` | nothing: `"crates/framebind-text/src/edit.rs"` is a sample location string for the panic line's format, never opened | none (a test's data); `path-pass.sh` leaves the file out |

**The public-API scanner** (`crates/framebind-core/tests/surface/mod.rs`, used by the `public_api` tests of `framebind-core`, `-widgets`, `-layout`, `-text`, `-render` and `-test`) already handles `mod.rs`: `collect` walks folders and skips the stems `tests` and `test_support`, and `test_modules_declared_for(dir)` reads `lib.rs`, `main.rs` and `mod.rs` inside the folder as well as `<dir>.rs` beside it. The scanner does not change. Each line of `docs/public-api/<crate>.txt` is `file: item` with the file relative to `src/`, so a moved file's lines change their path only (`app.rs: App::frame` becomes `app/mod.rs: App::frame`), and their order changes, as the list is a `BTreeSet` in byte order (`.` sorts before `/`). For `framebind-core` at `cb464a1b` (the list is unchanged since `1fb61f4d`), 539 of the 827 recorded lines change path.

How the list is checked: regenerate it (`UPDATE_PUBLIC_API=1 cargo test -p <crate> --test public_api`), then map the list at HEAD through the crate's move table and compare:

```sh
diff <(git show HEAD:./docs/public-api/<crate>.txt | command grep '^#') <(command grep '^#' docs/public-api/<crate>.txt)
diff <(git show HEAD:./docs/public-api/<crate>.txt | command grep -v '^#' | sed -E -f "$S/<crate>/lists.sed" | LC_ALL=C sort) \
     <(command grep -v '^#' docs/public-api/<crate>.txt)
```

Both print nothing. `lists.sed` (written by `move-maps.sh`) holds one rule per moved file, `s#^app\.rs: #app/mod.rs: #`. The recorded list is in byte order already (`LC_ALL=C sort -c` passes on `framebind-core.txt`), so a sorted mapped list equals the regenerated one exactly when only paths changed. The check needs a list with no other uncommitted change: `git diff --quiet -- docs/public-api/<crate>.txt` before the task starts (slice B task 14 changes the `framebind-test` list).

**Test names.** Unit and integration test names are module paths and do not change. Doc-test names hold the file path: `cargo test -p framebind-text --doc -- --list` prints `crates/framebind-text/src/edit.rs - edit::EditBuffer::to_masked_all (line 480): test` (run on 2026-12-07); 11 moved files hold doc-comment code blocks (`element.rs`, `reactive/runtime.rs`, `reactive/signal.rs`, `ui_channel.rs`, `view.rs` in core; `app_config.rs`, `zero_on_free.rs` in host; `backend.rs`, `renderer_config.rs` in render; `edit.rs` in text; `navigator.rs` in widgets), so their doc-test names change path. `lists.sed` maps those too (`s#(^|[ /])src/edit\.rs - #\1src/edit/mod.rs - #` turns that name into `crates/framebind-text/src/edit/mod.rs - ...`), and the test-name check compares the sorted `cargo test -p <crate> -- --list` output before the move, mapped, with the one after.

### 4.4 `scripts/check-size.sh` and `scripts/size-baseline.txt`

- **The baseline is empty**: `scripts/size-baseline.txt` holds its two comment lines and no entry, so nothing is renamed and nothing is added.
- **The generated file's exclusion.** `list_files` leaves out `crates/framebind-widgets/src/icons.rs` by path (line 47). It becomes `crates/framebind-widgets/src/icons/mod.rs` in the widgets task (approved). The file has 455 lines, so a stale exclusion would not fail the check, but it would count a generated file.
- **The report of source files over 1,500 lines** changes by path only. The dry run's only difference in the check's output: `app.rs` (3,061 at `0e1b5ef1`), `reactive/runtime.rs` (1,756), `wrap.rs` (1,551) and `animation.rs` (1,538) are listed as `app/mod.rs`, `reactive/runtime/mod.rs`, `wrap/mod.rs` and `animation/mod.rs`. Exit 0 before and after.
- **`is_test_file`** matches `*/tests/*`, `*/tests.rs` and `*/test_support.rs`. A moved `tests.rs` becomes `tests/mod.rs`, still a test file. `framebind-android/src/test_support.rs` becomes `test_support/mod.rs`, which no pattern matches, so the check counts it as a source file. It has 39 lines, under both aims, so no output changes. The pattern list stays as it is.
- `scripts/check-size-test.sh` builds its own trees (`crates/demo/src/...`) and does not change.

### 4.5 The inline-module allowlist

`KNOWN_INLINE_TEST_MODULES` holds one entry, `crates/framebind-text/src/lib.rs:test_support`. `lib.rs` is a crate root and does not move, so the entry stays. The dry run's check passes after the move.

### 4.6 `scripts/check-doc-facts.sh` and `docs/architecture.md` §14

A File cell's path token is matched by its end against the files under `crates/`, `android/` and `plugins/` and must match exactly one file (`resolve_path`). A token that names a moved file then matches nothing. At `cb464a1b` the check prints "151 rows, 192 constants agree"; in the dry run of that revision, **90 of the 151 rows** fail with "file ... does not exist" after the move: `framebind-render` 36, `framebind-core` 28, `framebind-host` 14, `framebind-android` 6, `framebind-text` 5, `framebind-gallery` 1. With each crate-qualified path rewritten to the folder form (`docs.sed`, section 4.7), the check passes again with every row (the scratch run at `1fb61f4d` after the core move and the path pass printed "147 rows, 185 constants agree", that tree's count). The script itself does not change: it reads paths, and `mod.rs` tokens are unique once crate-qualified. `files_of_type` matches a `Type.NAME` token by file stem; no row uses a Rust file named for a type.

### 4.7 Paths in the docs and the code

**Living docs** (these change): the tracked `.md` files of `framebind/` except the dated records and the delivered ones:

```sh
git ls-files -- '*.md' | command grep -vE '^(docs/(plans|specs|brand)/|learning/|benchmarks/results/|scripts/fixtures/|vendor/)|^(docs/decisions\.md|CHANGELOG\.md)$'
```

That is `AGENTS.md`, `README.md`, `docs/architecture.md` (its §14 rows and §15 "Where to change what" included), `docs/host-contract.md`, `docs/component-contract.md`, `docs/status.md`, `docs/roadmap.md`, the guides, the references, the parity documents and the READMEs of the benchmarks and the crates' assets and fixtures. An untracked doc of the other stream (`docs/component-kits.md`, `benchmarks/apple-swiftui/README.md` at this writing) is not passed; `path-pass.sh` prints each one for a hand check.

**Living docs take the new paths, dated lines included.** `docs/status.md` and `docs/roadmap.md` are living docs (the coordinator's ruling, 2026-12-07): every line that names a moved file takes its new path, a line that records a past event with its date included, as `path-pass.sh` does. **Only true records keep their old paths:** the details of `docs/decisions.md` (apart from the new D-PROC-17 entry and the dated lines of section 6), `docs/plans/`, `docs/specs/`, `learning/`, `CHANGELOG.md` and `benchmarks/results/`.

**Code files** the pass covers: tracked and untracked (not ignored) files ending in `.rs`, `.kt`, `.kts`, `.java`, `.sh`, `.ts`, `.toml`, `.txt`, `.properties`, `.swift`, `.h`, `.plist`, `.xml`, `.yml`, `.yaml`, `.json`, `.py` and `.mjs`, and `.gitattributes`. Slice B's Swift (tasks 10, 14 and 16) names Rust paths in its comments. Left out: the records above, `docs/public-api/` (regenerated), Gradle scripts (`*.gradle.kts`, edited by hand), `crates/framebind-host/src/panic_hook/tests.rs` and `scripts/check-doc-facts-test.sh` (section 4.3). The Kotlin tests and their resources are in the pass (section 4.8).

Two passes per crate:

1. `docs.sed` rewrites every crate-qualified path of the crate's moved files, with or without `crates/`, `plugins/` or `examples/` in front (`framebind-core/src/app.rs` becomes `framebind-core/src/app/mod.rs`). It runs twice, as two paths one character apart share that character. A path after a `/` (`$here/../crates/...`, `"/../framebind-core/..."`, `rootProject.file("../../crates/...")`) is not rewritten; those lines are listed per crate for a hand edit. Applied to the living docs for all 167 moves, it changes about 230 lines, 149 of them in `docs/architecture.md`.
2. `short-forms.sh` lists the lines that name a moved file by a shorter form (`src/app.rs`, `vulkan/flow.rs`, `host.rs`): each is a candidate, and the implementer rewrites the ones that mean the moved file and leaves the ones that mean a file of the same name elsewhere. For all 167 moves the finder prints about 250 candidate lines in the living docs, 163 of them in `docs/architecture.md`, most of them `tests.rs`, `mod.rs` or another crate's file of the same name.

**The other stream's lines.** `path-pass.sh` reads the other session's changes when it runs, not from a snapshot: a line that differs from HEAD in a tracked file outside the crate is kept as it is, and every other line of the file is rewritten (`docs.sed` changes words inside lines and never adds or removes one, so the file is merged line by line from the rewritten text and the kept lines). An untracked file outside the crate (the other session's new file) is not changed. Each kept line goes into the crate's `kept.txt` (`file:line`), for a hand edit where the line holds none of the other session's words, or for the final sweep. In the scratch run, a foreign change on line 58 of `docs/architecture.md` kept that line, and the file's other lines that name core's files were rewritten.

### 4.8 Gradle and Kotlin that name Rust source paths (approved)

The maintainer approved every update below on 2026-12-07. None is a stop; each crate task makes its own.

`android/host/build.gradle.kts` (lines 67 to 71) declares each of `framebind-android`, `framebind-core`, `framebind-host` and `framebind-text` as an input folder (`inputs.dir(.../crates/$crate/src)`), so it covers the moved files with no change.

**The one Gradle line** (by hand, in the android task): `benchmarks/android-views/app/build.gradle.kts:68`: `rootProject.file("../../crates/framebind-android/src/ime.rs")` becomes `.../src/ime/mod.rs`. Lines 64 to 67 name `framebind-widgets/src/theme.rs`, `button.rs`, `field/eye.rs` and `framebind-gallery/src/fields.rs`, none of which moves. `benchmarks/android-compose/app/build.gradle.kts:70` names `theme.rs` only.

**Kotlin tests that read a moved Rust file at test time** (`docs.sed` rewrites them in the pass, as each path follows a `"`):

- `android/host/src/test/java/dev/framebind/host/JniTwinsTest.kt` (`RepositoryFile`): line 22 `crates/framebind-android/src/ime.rs`, 24 `crates/framebind-android/src/host.rs`, 26 `crates/framebind-host/src/plugin_native.rs`, 27 `crates/framebind-host/src/utf16.rs`, 29 `crates/framebind-core/src/text_input.rs`, 30 `crates/framebind-text/src/edit.rs`. Lines 23, 25 and 28 (`ime/request.rs`, `host/fling.rs`, `fling/host.rs`) name files that do not move.
- `benchmarks/android-views/app/src/test/java/dev/framebind/nativetwin/FieldsSourceTest.kt:18` (`RepoSource.read`): `crates/framebind-android/src/ime.rs`. Lines 15 to 17 name files that do not move.

**Kotlin test comments, error texts and resources that name a moved file**, crate-qualified (the pass rewrites them): `FieldsSourceTest.kt:170` (android `ime.rs`), `benchmarks/android-views/.../SwipeDecisionTest.kt:8` (widgets `swipe.rs`), `android/host/.../RequestAndBackCodesTest.kt:10` (host `host.rs`), `android/host/.../plugin/PluginBridgeWakeTest.kt:26` (host `plugin_native.rs`), and `android/host/src/test/resources/request-and-back-codes.txt:3` (a `#` line naming host `host.rs`).

**Short forms in Kotlin test sources** (the short-form finder lists them; each is edited by hand in its crate's task):

| Line | Names | Crate task |
| --- | --- | --- |
| `benchmarks/android-views/.../FieldsSourceTest.kt:9, 140, 143` | `ime.rs` | android |
| `benchmarks/android-views/.../FooterTest.kt:6` | android `host.rs` | android |
| `android/host/.../JniTwinsTest.kt:298` | android `host.rs` (`editor_info`) | android |
| `android/host/.../JniTwinsTest.kt:334` | `plugin_native.rs` | host |
| `benchmarks/android-compose/.../ListModelTest.kt:47` | `swipe.rs` | widgets |
| `benchmarks/android-compose/.../LiveUpdateModelTest.kt:11` | `live_update.rs` | gallery |
| `benchmarks/android-compose/.../PushLookTest.kt:9` | `navigator.rs` | widgets |

**Kotlin main sources whose comments name a moved file.** Crate-qualified (the pass rewrites them): `android/host/src/main/.../plugin/PluginExecutors.kt:30, 54` (host `plugin_native.rs`) and `:186` (core `plugin/bridge.rs`); `benchmarks/android-views/.../FieldsModel.kt:237` (android `ime.rs`), `FieldBox.kt:35` (widgets `field.rs`), `SwipeDecision.kt:7` (widgets `swipe.rs`); `benchmarks/android-compose/.../IslandModel.kt:29` (widgets `dialog/island.rs`), `LiveUpdateModel.kt:8` (gallery `plugins/live_update.rs`), `PushLook.kt:4` (widgets `navigator.rs`). Short forms (by hand): `android/host/.../HostActivity.kt:1067` (host `host.rs`, `BACK_*` and `EDGE_NONE`), `RustBridge.kt:343` (android `plugin_handles.rs`), `plugin/ListenClaim.kt:22` (core `bridge.rs`), `benchmarks/android-compose/.../FooterText.kt:7` (android `host.rs`), `ListModel.kt:19` and `ListScreen.kt:82` (widgets `swipe.rs`), `benchmarks/android-views/.../SwipeRow.kt:31` (widgets `swipe.rs`), `FieldsModel.kt:40, 43, 46` (core `text_input.rs`), `benchmarks/android-compose/.../LiveUpdateScreen.kt:31` (gallery `plugins/live_update.rs`).

So the pass covers `android/host/src/test/` and `benchmarks/*/app/src/test/` like any code file (they were left out while the updates waited for the maintainer), and the short forms and the Gradle line are hand edits, each listed in its crate's task.

### 4.9 `fuzz/` and `cfg(fuzzing)`

The fuzz crate reaches `framebind-text`, `framebind-core` and `framebind-android` by package path (`fuzz/Cargo.toml` lines 17 to 19) and the private decoders through `#[cfg(fuzzing)] pub mod fuzz_entry;` in `framebind-text/src/lib.rs:24` and `framebind-android/src/lib.rs:84`. Neither `fuzz_entry.rs` moves (no folder beside it), and the module paths they `use` do not change, so no fuzz file and no `fuzz/Cargo.lock` line changes. The scanner already skips `cfg(fuzzing)` modules. The plan's last task runs the `cfg(fuzzing)` check of "Fuzz a decoder" once, in a scratch target folder deleted after.

### 4.10 `../mobile/`

Nothing changes (section 2). Its dated plans (`../mobile/docs/plans/2026-12-06-m25-d-https-transport.md`, `2026-12-06-m25-g-app-slice.md`) name framework files and stay as written.

### 4.11 Anything else

- **`.gitattributes`** line 4 (approved): `crates/framebind-widgets/src/icons.rs text eol=lf` becomes `icons/mod.rs`. Without it a CRLF checkout breaks `icons_rs_is_up_to_date`. The pass covers `.gitattributes`.
- **`scripts/gen-icons.ts`** writes `crates/framebind-widgets/src/icons.rs` (line 21) and names it at lines 1 and 335. The three lines change to `icons/mod.rs`. The generated file records an FNV-1a hash of its inputs, which include the script's own bytes, so after the script changes, `bun scripts/gen-icons.ts` regenerates the file and its `// gen-icons inputs: fnv1a64` line changes. That is the one moved file whose content changes beyond a path: one hash line. `icons/tests.rs` lines 1, 118, 127 and its two failure messages (153, 161) name `icons.rs` and change with it; the test name `icons_rs_is_up_to_date` stays (no rename in a pure move, guideline 61).
- **Comments in other crates' Rust files** that name a moved file: `framebind-gallery/src/tests/scene_set/island.rs:15` (widgets' `dialog/island.rs`), `framebind-gallery/src/tests/scene_set/metal.rs:33, 951` (render's `src/metal/tests.rs`), `framebind-host/src/zero_on_free.rs:49` (render's `vulkan/staging.rs`), `framebind-render/src/frame/tests.rs:9` (a test message naming gallery's `tests/scene_set/opaque.rs`), `framebind-render/tests/shader_layout.rs:564, 702` (`src/instances.rs`, `src/vulkan/pipelines.rs`), `framebind-render/src/shaders.rs:132` and `src/vulkan/depth.rs:33` (`src/pack/opaque.rs`), `framebind-widgets/src/tests/builtins.rs:31` and `tests/form.rs:71` (widget-pack's `src/tests.rs`), `plugins/live-update/rust/src/lib.rs:99` (gallery's `stepper.rs`).
- **Script comments**: `scripts/compare.sh:775` (`report.rs`), `scripts/battery-ab-device.sh:100` (`lab.rs`) name moved files by base name; the short-form pass decides each.
- **Not affected**: `Cargo.lock` (no manifest names a module file; the root `Cargo.toml` changes only by the lint line, section 5), `fuzz/Cargo.lock`, `deny.toml`, `rust-toolchain.toml`, `lints/clippy.toml`, the Gradle build-logic (it reads `cargo metadata` and app crates' `src/lib.rs`), `scripts/build-android.sh`, `.github/` (no workflow names `framebind`), the golden file `screenshots/reference/scene-set.txt`, rustfmt (`rustfmt.toml` is empty; it follows module resolution), and editor settings (none is tracked in `framebind/`).
- **No two moved files have the same bytes** (`git hash-object` of the 167), so git's rename detection pairs each old path with its own new path, and `git log --follow` takes each file across its move.

### 4.12 The panic line (decided 2026-12-07; a behaviour change)

`framebind-host/src/panic_hook.rs`'s `panic_line` prints `panic_at=<file name>:<line>`, the file's name without its directory (`path.rsplit(['/', '\\']).next()`). After the moves, a panic in a moved file prints `panic_at=mod.rs:42`, which no longer says which module. The maintainer's decision: a `mod.rs` file keeps its folder, `panic_at=app/mod.rs:42`; every other file is unchanged, `panic_at=layout.rs:42`; never a full path. On a Windows path the folder is read the same way (`\` or `/`), and the line uses `/`. A bare `mod.rs` with no folder prints `panic_at=mod.rs:42`. The folder is cut to fit the 96-byte buffer, as the name is today; the line allocates nothing.

It is a behaviour change, so it is a task and a commit of its own, not part of a pure move:

- the regression test in `framebind-host/src/panic_hook/tests.rs` (a `mod.rs` path gives `panic_at=app/mod.rs:42`; it fails before the change), with the Windows path, the bare `mod.rs`, a folder cut to fit, and the no-allocation count for a `mod.rs` path;
- `framebind-apple/src/log/tests.rs:54`: its expected `panic_at=mod.rs:42` for `ffi/mod.rs` becomes `panic_at=ffi/mod.rs:42`;
- the wording "the file's name without its directory" in `panic_hook.rs`'s crate doc (line 7), `docs/host-contract.md:366`, `docs/reference/framebind-android.md:429` and `docs/architecture.md:559`, and the format `panic_at=<file name>:<line>` in `docs/reference/framebind-android.md:405` and `docs/architecture.md:554` (line numbers at `cb464a1b`); each says "the file's name, with its folder for a `mod.rs` file (`panic_at=app/mod.rs:42`), never the full path";
- a dated line appended under D-SEC-16 (dated records are never rewritten): "- **2026-12-07 (the maintainer):** A file named `mod.rs` is printed with its folder (`panic_at=app/mod.rs:42`), since module folders (D-PROC-17) give many files that name; any other file is printed by its name alone (`panic_at=layout.rs:42`), and no line holds a full path."

Slice B task 9, which had `panic_hook.rs` open, is committed (`cb464a1b`), so the task waits on nothing. It runs before the first crate move: every move turns some of the crate's panic lines into `mod.rs` lines.

## 5. Enforcement: clippy's `self_named_module_files` (decided)

Clippy has a restriction lint for exactly this rule. In a scratch crate under the session scratchpad, on this toolchain's clippy (1.100.0), `self_named_module_files = "warn"` in `[lints.clippy]` warns on `src/flat.rs` (declares `mod part;`, beside `src/flat/`) and on `src/tests.rs` (declares `mod more;`), with "`mod.rs` files are required, found `src/flat.rs`" and "help: move `src/flat.rs` to `src/flat/mod.rs`", and passes `src/folder/mod.rs` and a leaf `src/leaf.rs`. Three more probes on 2026-12-07:

- **No name clash.** A second scratch crate with a conforming `src/tests/mod.rs` and a flat `src/a/tests.rs` (declaring `mod z;`, beside `src/a/tests/z.rs`): `--all-targets` warns on `src/a/tests.rs`, so a folder `tests/` with `mod.rs` elsewhere in the crate hides nothing. The same crate's `tests/public_api.rs` includes a `#[path]` module `../../shared/tests/surface/mod.rs` with its own `tests.rs`, as the six `public_api` targets do: no warning.
- **The shared scanner.** `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<scratch> cargo clippy -p framebind-layout --all-targets -- -W clippy::self_named_module_files` on the real tree: no warning. `framebind-layout` has no pair, and its `public_api` target compiles `framebind-core/tests/surface/mod.rs` and `surface/tests.rs`, so the lint reads that module correctly.
- **Which pairs a build sees.** `CARGO_INCREMENTAL=0 cargo clippy -p framebind-test --all-targets -- -W clippy::self_named_module_files` warns on `framebind-render`'s `cost.rs`, `damage.rs`, `metal.rs`, `pack.rs` and `testing/reference.rs`: clippy lints workspace path dependencies too, and in their library build it sees only the pairs whose children are compiled there (`cost.rs` declares `mod opaque;`). A `name.rs` whose only child is `#[cfg(test)] mod tests;` is seen in the crate's own test build, which `--all-targets` compiles.

Every framework crate opts into `[workspace.lints]` (`[lints] workspace = true` in all 15 crate manifests, the two Apple crates included); `vendor/accesskit_android` does not, and `fuzz/` is its own workspace, which the lint does not reach.

The maintainer decided (2026-12-07): `self_named_module_files = "warn"` goes into the root `Cargo.toml`'s `[workspace.lints.clippy]` in the plan's last task, which steps 2 and 4 of "Verify a change" (`-D warnings`) turn into an error. The root `Cargo.toml` may hold slice B's uncommitted lines, so the task adds the lint and its comment as lines of their own, touching no other line, and the coordinator commits them by hunk. It covers `#[cfg(test)]` modules (the host clippy runs `--workspace --all-targets`, so every crate's test build) and Android-only modules (the NDK line). The function-limit lines run without `--all-targets` and see only the pairs with non-test children; they are not the check. It goes in last because it fails while any crate is flat.

`scripts/check-size.sh` does not change its behaviour (only the approved path of its line 47), so the "File-length limit" row of `AGENTS.md` keeps its wording. The lint is named where the other workspace lint is: the "Coding guidelines" base paragraph (section 6).

## 6. Rules and docs to rewrite

Plan task 1 writes these, except the lines marked "final task".

**`AGENTS.md` rule 84**, new text:

> 84. **Modules and files.** A file is named for its one subject (guideline 60), never for a milestone, a review round or an order (no `follow_ups.rs`, no `first_widgets.rs`). A module with no children is a file `name.rs`. A module with children (its parts or its tests) is a folder `name/`: its code is in `name/mod.rs`, its parts in `name/part.rs`, its tests in `name/tests.rs` or under `name/tests/` (rule 18). A file `name.rs` never sits beside a folder `name/` that holds its child modules: a module that gains its first child moves to `name/mod.rs` in that change, and one that loses its last child moves back to `name.rs`. Crate roots keep Cargo's names (`src/lib.rs`, `src/main.rs`, `build.rs`, `tests/name.rs`, and `tests/name/main.rs` for an integration test with modules); a module that integration tests share is `tests/name/mod.rs`. The rule binds every framework crate: `crates/*`, `plugins/*/rust`, `examples/*` and `fuzz/`; `vendor/` is kept as delivered (the maintainer, 2026-12-07, [D-PROC-17](docs/decisions.md#d-proc-17); it replaces "no new `mod.rs`" of 2026-11-24).

The final task appends: "Clippy's `self_named_module_files` lint, set in `[workspace.lints]`, refuses a `name.rs` that declares a child module; it does not reach `fuzz/`, which is a workspace of its own, so review checks the rule there."

**`AGENTS.md` rule 18**, its test-module sentence:

> A test module is always a file of its own (`mod tests;`, with the tests in `tests.rs` in the folder of the module they test, or in `tests/mod.rs` there with their parts under `tests/`; rule 84), never written inline in a source file.

The rest of rule 18 stays.

**`AGENTS.md` guideline 60:**

> 60. One subject per file; split at a subject boundary into a folder `name/` that holds `name/mod.rs` and `name/part.rs` (rule 84). Rule 18 gives the limits.

**The naming guide** (rules 79 to 91) names the layout only in rule 84. Its introduction ("spell out rule 21 and guideline 60") and rule 81 (short full-word file, folder and module names) stay.

**`AGENTS.md` "Coding guidelines" base paragraph** (final task): "plus `clippy::allow_attributes_without_reason` from `[workspace.lints]`" becomes "plus `clippy::allow_attributes_without_reason` and `clippy::self_named_module_files` (rule 84) from `[workspace.lints]`".

**`AGENTS.md` "File-length limit" row**: unchanged (section 5).

**`docs/component-contract.md`** names no file layout. It names three moved files by path (`crates/framebind-widgets/src/tests.rs` at line 11, `crates/framebind-android/src/host.rs` at lines 47 and 331 at `cb464a1b`), which change with their crates.

**`docs/architecture.md` §15, "Add a widget"**: "new `framebind-widgets/src/<name>.rs`" becomes "new `framebind-widgets/src/<name>.rs` (a folder `<name>/` with `mod.rs` once the widget has parts or tests of its own, rule 84)".

**`docs/guides/testing.md`** lines 37 and 42 say "a `tests.rs` beside each module". They become "a `tests.rs` in each module's folder" with the core and Android tasks, whose paths those rows list.

**`docs/decisions.md`**, a new entry after D-PROC-15 (the last entry of "Process"; D-PROC-16 is the highest number in use, so D-PROC-17 is the next free id):

> ### D-PROC-17: A module with children is a folder with `mod.rs`
>
> - **Date:** 2026-12-07 (the maintainer)
> - **Decision:** A module with children (its parts or its tests) is a folder `name/`, with its code in `name/mod.rs`; a module with no children is a file `name.rs`; a file `name.rs` never sits beside a folder `name/` that holds its child modules. It binds every framework crate (`crates/*`, `plugins/*/rust`, `examples/*`, `fuzz/`); `vendor/` stays as delivered, and `../mobile/` follows its own `AGENTS.md`. It replaces rule 84's "no new `mod.rs`" of 2026-11-24 and the file part of D-PROC-15. The 167 files `name.rs` that had a folder `name/` at commit `cb464a1b` move to `name/mod.rs`, one pure-move commit per crate. Clippy's `self_named_module_files`, in `[workspace.lints]`, checks it once every crate has moved. A panic in a `mod.rs` file is logged with its folder (D-SEC-16, 2026-12-07).
> - **Why:** The maintainer asked why only tests had folders while the main code sat in long flat lists. Rule 18 puts every test module in a file of its own, so every module with tests already has a folder; with the module's code beside that folder as `name.rs`, 95 of the 175 tracked folders below the crates' `src/` hold only their tests (`tests.rs`, with or without `tests/`), and 87 hold `tests.rs` alone. With the code inside the folder, a module and all that belongs to it sit in one place.
> - **Rejected:** Keeping `name.rs` beside `name/` (rule 84 as of 2026-11-24): every module with tests shows up twice in a listing, as a file and as a folder, and its code sits outside the folder that holds its tests.
> - **Cost:** 167 files move in 10 crates, and 177 tracked files are named `mod.rs` (the 167 and the ten that existed), so an editor needs the folder name to tell open files apart. Every doc path to a moved file changes; the dated records keep the old paths. Seven lines of two Kotlin tests and one Gradle input line read Rust files by path and change (approved 2026-12-07). The panic line changes for `mod.rs` files. `git log --follow` and `git blame` follow each file across its move commit.
> - **Status:** In force for new and changed code from 2026-12-07; the moves follow the plan.
> - **Detail:** [spec](specs/2026-12-07-module-folders-design.md), [plan](plans/2026-12-07-module-folders.md); `AGENTS.md` rules 18 and 84, guideline 60.

A dated line under D-PROC-15, after its "Changed 2026-11-24" line: "- **Changed 2026-12-07:** files, see D-PROC-17 (a module with children is a folder with `mod.rs`)."

The final task changes D-PROC-17's Status line to "In force; every framework crate moved by <date>; clippy's `self_named_module_files` in `[workspace.lints]` checks it."

The panic task appends the D-SEC-16 line of section 4.12.

**`docs/README.md`**: one line in the specs list and one row in the plans table. **`docs/status.md`**: an entry under "In progress now", kept current per task, and closed by the final task.

## 7. Order, and safety beside slice B

**What slice B's tasks still to commit touch** (its plan, each task's **Files** and **Docs** steps; tasks 13 and 9 are committed as `1fb61f4d` and `cb464a1b`):

| B task | Crates it edits | Shared docs it edits |
| --- | --- | --- |
| 10 (running) | none (Swift, `scripts/build-apple.sh`) | `AGENTS.md`, `docs/guides/testing.md`, `docs/host-contract.md`, `docs/status.md` |
| 11, 12 | `framebind-apple` | `docs/host-contract.md`, `docs/status.md` |
| 14 | `framebind-widgets` (`scroll/`), `framebind-test` (`pointer.rs`), `framebind-apple`, `docs/public-api/framebind-test.txt` | `docs/reference/framebind-widgets.md`, `docs/reference/framebind-test.md`, `docs/host-contract.md`, `docs/status.md`, `CHANGELOG.md` |
| 15 (running) | none (reads the gallery; writes `benchmarks/apple-swiftui/`) | `AGENTS.md`, `benchmarks/README.md` |
| 16 | none (reads all; runs the whole verify) | `AGENTS.md` (including "Verify a change" step 3b, which names `src/metal.rs`, `src/testing/metal.rs`, `src/instances.rs`, `src/scene.rs`), `docs/status.md`, `docs/decisions.md`, `docs/README.md` |

**The order.** One crate at a time, never two at once (they share `docs/architecture.md` and the build). Each crate is one pure-move commit (guideline 61), verified alone:

1. Rules, docs and the decision: beside any B task.
2. The panic line (section 4.12): waits on nothing (B task 9 is committed); a commit of its own.
3. `plugins/live-update/rust` (2), then `examples/widget-pack` (1): two commits.
4. `framebind-gallery` (10).
5. `framebind-text` (17).
6. `framebind-android` (9).
7. `framebind-core` (37): B task 13 is committed, so its gate is open; B tasks 14 to 16 edit no file of `framebind-core`.
8. `framebind-widgets` (17), then `framebind-test` (1): two commits, before B task 14 starts or after its commit.
9. `framebind-render` (55): beside any B task; B tasks 10 to 16 edit no file of the crate.
10. `framebind-host` (18): beside any B task; B tasks 10 to 16 edit no file of the crate.
11. The final sweep: the lint, the whole "Verify a change", the status close. Before slice B task 16 (the coordinator's ruling, 2026-12-07), so B's closing verify runs on the final layout; in a gap among B tasks 10 to 15 that the coordinator names.

Tasks 3 to 10 come after task 2; among themselves they may run in another order when the coordinator's gaps call for it. `framebind-layout`, `framebind-gallery-android`, `plugins/demo/rust`, `fuzz/` and the two Apple crates move nothing; the final sweep confirms each.

All eleven tasks come before B task 16, so its whole verify runs on the final layout and no task of this plan runs during it. A crate with uncommitted changes from anyone else does not move (`git status --porcelain -- <crate folder>` prints nothing, or the task stops).

**Shared docs.** `AGENTS.md`, `docs/architecture.md`, `docs/host-contract.md`, `docs/status.md`, `docs/README.md`, `docs/reference/framebind-android.md` and `docs/guides/testing.md` are edited by both streams. `path-pass.sh` keeps every line the other stream has changed and rewrites the rest (section 4.7); a hand edit changes only lines that hold none of the other stream's changes. The coordinator commits shared docs by hunk.

**While a crate moves.** A crate's library build stays green throughout: each `mv` is atomic, and a module resolves from `name.rs` or `name/mod.rs` alike, so another session that builds the crate as a dependency is not broken. Between the move and the fixes (minutes), these test builds break, and the other stream's `--all-targets` clippy and `cargo test` runs fail on them:

- the moved crate's own test build, until its include lines are fixed;
- `framebind-android`'s test build during the core move (`ime/tests/kotlin_twins.rs` includes core's `text_input.rs`) and during the host move (`ime/tests/request_codes.rs` includes host's `host.rs`), until the reader line is fixed;
- `framebind-widgets`' test build during the widgets move, until `icons/tests.rs`'s `include_str!` is fixed;
- `:host:testDebugUnitTest` during the text, android, core and host moves, until `JniTwinsTest.kt`'s path changes (the pass changes it).

A rerun of the move script after an interruption finds the pairs left and continues.

**Gradle**: one Gradle build of one root at a time (`AGENTS.md`, "Common traps"); the coordinator serialises this plan's Gradle runs with slice B's.

## 8. How the move is done

Per crate, after the preconditions (the crate clean, B not in it, its public-API list clean, the test list recorded):

1. **The script.** `module-folders.sh <crate folder>` under the session scratchpad (`/private/tmp/claude-501/-Users-mirza-Documents-Memento-/fef3e7eb-62ac-4034-9ae5-63360a48246b/scratchpad/`, not committed; the plan holds its text) takes the crate folder with or without a trailing `/`, lists the pairs under its `src/`, checks that no target `name/mod.rs` exists before the first `mv` (a collision stops it with nothing moved), moves each with plain `mv` (never `git mv`: implementers never stage), prints each move and the count, lists any `.rs` outside `src/` beside a same-named folder (a stop), and prints the file-relative path lines of the moved files. `--dry-run` prints the same and moves nothing. Its output is the crate's move log.
2. **The maps.** `move-maps.sh <move log> <folder>` writes `docs.sed` and `lists.sed` (sections 4.3 and 4.7).
3. **The fixes**: the include lines the script printed (one more `../` each), the readers, Gradle line and short forms the plan lists for the crate, then `path-pass.sh <folder> <crate folder>` over the living docs and the code files (section 4.7), and a decision per short-form candidate it prints.
4. **The checks**: section 9.
5. **The review.** `move-review.sh <move log>` compares each moved file with `git show HEAD:./<old path>` byte for byte, with nothing staged, and prints the count of identical moves and every non-rename line of the others. The expected non-rename lines are the include lines (16 in all), the comment and label lines that name moved files, and `icons/mod.rs`'s hash line. A line of any other kind fails the review. Then the coordinator sees the moves as renames with `git diff --cached -M --name-status HEAD` on a temporary index (`GIT_INDEX_FILE` under the scratchpad, read from HEAD, given the crate folder and the task's other files): each move a rename, `R100` or a little below for a file with an include or comment line. `git diff -M` on the working tree alone cannot show it: with nothing staged, each `name/mod.rs` is untracked and shows nowhere, and each `name.rs` shows as deleted. In the scratch run, the 2 `live-update` moves and the 37 `core` moves each read `R100` right after the move; after the core includes were fixed, `move-review.sh` printed "identical: 31; with non-rename lines: 6" (the six include lines). The scratch repository's own index was not written by the review (its checksum unchanged).
6. **After the commit.** A commit made from a temporary index leaves the shared index at the old tree: `git diff --cached HEAD` then shows each move as a staged reverse rename (seen in the scratch run). The coordinator re-syncs the shared index for the committed paths only, from the repository's root: `git -C "$(git rev-parse --show-toplevel)" reset -q -- $(git show --name-only --no-renames --format= HEAD)`. In the scratch run this cleared both reverse renames and left the other session's uncommitted change and untracked file as they were.
7. **The hand-over.** Each crate task gives the coordinator its move log (`moved <old> -> <new>`) and its `kept.txt`. The coordinator passes the move log to every slice B task that starts after the move (section 11.3) and collects the kept lines for the final sweep.

## 9. Verification per crate

From `framebind/`, each passing with `Finished` and no warning or error line:

| Check | Command | Which tasks |
| --- | --- | --- |
| Format | `CARGO_INCREMENTAL=0 cargo fmt --check` | all |
| Host clippy | `CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings` | all |
| NDK clippy | `CARGO_INCREMENTAL=0 ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-host -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings` | all except `framebind-test` (every other moved crate is built into the gallery's Android library) |
| Apple clippy | `CARGO_INCREMENTAL=0 cargo clippy --target aarch64-apple-ios-macabi -p framebind-render -p framebind-host -p framebind-apple -p framebind-gallery-apple --all-targets -- -D warnings`, and the same with `--target aarch64-apple-ios` | panic line, `framebind-render`, `framebind-host`, final (the crates with Apple-only code: `cfg(target_vendor = "apple")` or `target_os = "ios"`) |
| Function limits | `CLIPPY_CONF_DIR=lints CARGO_INCREMENTAL=0 cargo clippy --workspace --exclude accesskit_android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity` and the NDK form of "Verify a change" step 4a | all |
| Tests, names and counts | `CARGO_INCREMENTAL=0 cargo test -p <package> -- --list 2>/dev/null \| command grep -E ': (test\|benchmark)$' \| LC_ALL=C sort`, before the move (mapped through `lists.sed`, sorted) and after: `diff` prints nothing. Then `CARGO_INCREMENTAL=0 cargo test -p <package>`: every binary `ok` | all crate tasks |
| Public-API list | regenerate, then the two `diff` lines of section 4.3 print nothing | `framebind-core`, `-widgets`, `-text`, `-render`, `-test` |
| API docs | `RUSTDOCFLAGS='-D warnings' CARGO_INCREMENTAL=0 cargo doc --workspace --no-deps` | all |
| Doc facts | `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree" at `cb464a1b`, or the counts the tree has then, unchanged by the task) and `scripts/check-doc-facts-test.sh` | all |
| Size | `scripts/check-size.sh` (exit 0; its report differs only by path); `scripts/check-size-test.sh` when `check-size.sh` changed | all; the test in the widgets task |
| Scripts | `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/lab-energy-test.sh` | gallery, host |
| Metal | `CARGO_INCREMENTAL=0 cargo test -p framebind-render --release a_steady_frame_allocates_nothing` and `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored` ("Verify a change" 3a, 3b: `metal.rs`, `testing/metal.rs`, `instances.rs`, `scene.rs` and the gallery's `scene_set` move) | render, gallery |
| Kotlin | `(cd android && ./gradlew :host:testDebugUnitTest --rerun :plugin-demo:testDebugUnitTest --rerun :plugin-live-update:testDebugUnitTest --rerun :gallery:testDebugUnitTest --rerun)` | text, android, core, host (Kotlin readers), render, final |
| Twins | `(cd android && ./gradlew -p ../benchmarks/android-views :app:testDebugUnitTest :app:assembleDebug :app:assembleRelease)` and the same with `../benchmarks/android-compose`, with `ANDROID_HOME` set | where a twin's file changed (gallery, android, core, widgets) |
| Android build | `scripts/build-android.sh debug` | panic line, android, host, render, final |

"Verify a change" step 6 (`cargo deny check`) and step 7a (`scripts/check-target-deps.sh`) depend on manifests and the lock, which no crate task changes; the final task runs them.

## 10. Cost and risks

- **Files moved**: 167 (render 55, core 37, host 18, text 17, widgets 17, gallery 10, android 9, live-update 2, test 1, widget-pack 1). Other lines: 16 include lines, 3 reader lines in Rust tests, 2 in `scripts/lab-energy-test.sh`, 4 in `gen-icons.ts` and `.gitattributes`, 1 in `check-size.sh`, one regenerated hash line, the comment lines of section 4.11, about 230 doc lines from `docs.sed` and the short-form lines the implementer judges, 5 public-API lists, the Kotlin and Gradle lines of section 4.8, and the panic task's code, tests and docs.
- **`mod.rs` tabs.** 177 tracked files named `mod.rs` in the framework crates after the moves (the 167 and the ten that existed). Editors show the folder name beside a repeated file name; a search by file name needs the folder (`app/mod.rs`). The panic line keeps the folder for the same reason (section 4.12).
- **rust-analyzer** reads both forms natively; it re-indexes once per moved crate. Open editor tabs on the old paths go stale.
- **History.** `git log --follow -- <crate>/src/<name>/mod.rs` follows the file across its move commit, because each move is a rename far above git's 50% threshold (most files byte for byte, the others one or two lines apart; no two moved files share their bytes, section 4.11); a plain `git log -- <new path>` stops at the move. `git blame` follows renames on its own.
- **Risk: a collision with slice B.** Mitigated by the order (section 7), the clean-crate precondition, the pass that keeps the other stream's lines, and the coordinator's gaps.
- **Risk: a stale path in a doc or comment.** Mitigated by the doc-facts check (which fails on a stale §14 path), `docs.sed`, the short-form finder, the kept list, and the final sweep's grep for every old path.

## 11. Decisions and the hand-over to slice B

1. **Decided by the maintainer, 2026-12-07:** every path update of sections 4.8 and 4.11 (the Gradle line, the Kotlin tests, their comments, error texts, short forms and the test resource, `.gitattributes:4`, `scripts/check-size.sh:47`); the lint in the last task (section 5); the panic line (section 4.12).
2. **Ruled by the coordinator, 2026-12-07:** this plan's final task (the sweep and the lint) runs before slice B's task 16, so B's closing verify runs on the final layout; `docs/status.md` and `docs/roadmap.md` are living docs and take the new paths, dated lines included (section 4.7); D-PROC-17's wording stays as section 6 gives it.
3. **The hand-over to slice B.** Each crate task hands the coordinator its move log (`moved <old> -> <new>`). The coordinator passes it to every slice B task that starts after that move, B task 16 included (it edits "Verify a change" step 3b, which names `src/metal.rs`, `src/testing/metal.rs`, `src/instances.rs` and `src/scene.rs`), and updates slice B's plan text at those points, which this design may not edit: it names `scroll/view.rs` and `scroll/tests.rs` (B task 14) and the "no new `mod.rs` (rules 81, 84)" rule in its Global Constraints. Every line `path-pass.sh` keeps because both streams changed it goes into one list (the crates' `kept.txt` files), which the final sweep works through.

Nothing is left open.
