# A folder per module with children (implementation plan)

**Status:** written on 2026-12-07 from the maintainer's decision of the same day, revised the same day with the maintainer's decisions on the path updates, the lint and the panic line, and with the coordinator's rulings on the order and the living docs; done on 2026-12-08.

**Goal:** every module with children is a folder `name/` with its code in `name/mod.rs`, a module with no children stays `name.rs`, and no `name.rs` sits beside a folder `name/` that holds its child modules in any framework crate. 167 files move in 10 crates, one pure-move commit per crate, beside slice B without touching a crate slice B is editing. The rules and docs say so first, the panic line keeps the folder of a `mod.rs` file before the first move, and a clippy lint checks the layout last.

**Architecture:** design [`../specs/2026-12-07-module-folders-design.md`](../specs/2026-12-07-module-folders-design.md): the rule (§1), the scope (§2), the files (§3), what breaks and the fix (§4, the panic line in §4.12), the lint (§5), the rule texts (§6), the order beside slice B (§7), the method (§8), the checks (§9), the decisions and the hand-over (§11).

**Tech stack:** Rust 1.100.0 and its clippy; bash 3.2 (`/bin/bash`) and BSD `sed` for the scripts; Bun for `scripts/gen-icons.ts`; Gradle for the Kotlin tests.

**Spec:** [`../specs/2026-12-07-module-folders-design.md`](../specs/2026-12-07-module-folders-design.md). Read beside it: slice B's plan, [`2026-12-06-metal-window.md`](2026-12-06-metal-window.md) (its tasks 9 to 16, Global Constraints and Execution notes), and [`../../AGENTS.md`](../../AGENTS.md).

**Inputs:** [`../../AGENTS.md`](../../AGENTS.md) (rules 1 to 7, 12, 18, 21, guidelines 42, 57, 60 to 63, 65, 77, rules 81, 84, 88, "Verify a change"); the root `CLAUDE.md`.

**Decided by the maintainer (2026-12-07):** every path update of design §4.8 and §4.11 is approved and is no stop (the Gradle line, the Kotlin tests, their comments, error texts, short forms and resource, `.gitattributes:4`, `scripts/check-size.sh:47`); the lint goes into the root `Cargo.toml` in task 11; the panic line keeps the folder of a `mod.rs` file (task 2).

**Ruled by the coordinator (2026-12-07):** task 11 (the final sweep and the lint) runs before slice B's task 16, so B's closing verify runs on the final layout; `docs/status.md` and `docs/roadmap.md` are living docs and take the new paths, dated lines included (only true records keep old paths: the details of `docs/decisions.md`, `docs/plans/`, `docs/specs/`, `learning/`, `CHANGELOG.md`, `benchmarks/results/`); D-PROC-17's wording stays as design §6 gives it.

**Where the work stands (keep this line current):** (2026-12-08) every task is done. Tasks 1 and 2 are committed (`f2f4c5da`), and so are tasks 3a (`a8cf99b5`), 3b (`50d461e1`), 4 (`26f38268`), 5 (`2f07dd8f`), 6 (`ced5a434`), 7 (`ff06e190`), 8a (`f74de12c`), 8b (`a4e8c7d7`), 9 (`4b676628`) and 10 (`fe084afd`); slice B task 14 is committed (`6a121648`). Task 11, the final sweep and the lint, is done and waits for its commit.

## Global Constraints

- **Never commit, stage, stash or push** (rule 1). Each task ends with "Hand over to the coordinator"; the coordinator commits each crate as one commit with a temporary index (`GIT_INDEX_FILE`) holding only that crate's move and its listed files, then re-syncs the shared index for the committed paths (crate procedure C10). No `git add`, `git commit`, `git stash`, `git mv`, `git reset` or `git push` in any implementer step. Moves use plain `mv`, through the move script only.
- **The scratchpad.** `S=/private/tmp/claude-501/-Users-mirza-Documents-Memento-/fef3e7eb-62ac-4034-9ae5-63360a48246b/scratchpad`. Task 1 writes the five scripts there from this plan's text; each crate task keeps its logs in `$S/<key>/` (`<key>` is the short name the task gives). Nothing under `$S` is committed. If the folder is gone, task 1 step 2 writes the scripts again.
- **The shared folder.** Slice B's sessions edit `framebind/` at the same time.
  - A crate moves only when `git status --porcelain -- <crate folder>` prints nothing and the coordinator confirms that no slice B task edits it (the order in "Tasks" and design §7). Otherwise the task stops.
  - Before editing any file outside the crate by hand, `git diff -U0 -- <file>`. Where it shows changes this plan did not make, change only lines that hold none of them; a line that both streams change is left as it is and added to the crate's `kept.txt`. `path-pass.sh` reads the other session's changes when it runs, keeps each line that differs from HEAD in a tracked file outside the crate, does not change the other session's untracked files, and lists both in `kept.txt`.
  - Never run `cargo fmt` (it rewrites other sessions' files). Run `CARGO_INCREMENTAL=0 cargo fmt --check`.
  - No file swaps: never overwrite a working file to compare with HEAD; `move-review.sh` reads HEAD with `git show`.
- **One crate at a time.** Two crate tasks never run at once: they share `docs/architecture.md`, the Gradle daemon and the build.
- **Disk.** About 13 GiB is free (`df -h`, 2026-12-07) and `target/` is shared: `CARGO_INCREMENTAL=0` on every cargo command; never delete anything under `target/`; the only scratch target is the fuzzing check of task 11, deleted when it ends.
- **Pure moves** (guideline 61, design §8). A crate's commit holds the moves and only these other lines, each listed in the task's Execution note: a file-relative path that gains one `../`; a path or label that names a moved file (in Rust, Kotlin, Swift, shell, TypeScript, Gradle, `.gitattributes` and docs); the regenerated public-API list (paths only, checked); `icons/mod.rs`'s one regenerated hash line (task 8); `docs/status.md`'s progress line; this plan's "Where the work stands" line and Execution note. No rename of an item or a test, no reformat, no behaviour change. Tests keep their names; doc-test names change by path only. The panic line (task 2) is a behaviour change and has a commit of its own.
- **Shell.** `cat` is aliased to `bat` on this machine: use `command cat` and `command grep`. Scripts run with `bash`; they pass `bash -n` and `shellcheck` (task 1 step 2).
- **Gradle.** One Gradle build of one root at a time (`AGENTS.md`, "Common traps"); the coordinator serialises this plan's Gradle runs with slice B's.
- **Words.** Plain present tense for facts; no "will", "yet", "soon" or "should" for facts; no em dashes; no plan-task id in a code comment (guidelines 62, 63).
- **Command lines**, run from `framebind/`, each passing with `Finished` and no warning or error line:
  - the host clippy line: `CARGO_INCREMENTAL=0 cargo clippy --workspace --all-targets -- -D warnings`;
  - the NDK clippy line: `CARGO_INCREMENTAL=0 ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-host -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings`;
  - the function-limit lines: `CLIPPY_CONF_DIR=lints CARGO_INCREMENTAL=0 cargo clippy --workspace --exclude accesskit_android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity` and `CLIPPY_CONF_DIR=lints CARGO_INCREMENTAL=0 ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-host -p framebind-render -p framebind-gallery-android --no-deps -- -D clippy::too_many_lines -D clippy::excessive_nesting -D clippy::cognitive_complexity`;
  - the Apple clippy lines: `CARGO_INCREMENTAL=0 cargo clippy --target aarch64-apple-ios-macabi -p framebind-render -p framebind-host -p framebind-apple -p framebind-gallery-apple --all-targets -- -D warnings` and the same with `--target aarch64-apple-ios`;
  - the docs line: `RUSTDOCFLAGS='-D warnings' CARGO_INCREMENTAL=0 cargo doc --workspace --no-deps`;
  - the Kotlin line: `(cd android && ./gradlew :host:testDebugUnitTest --rerun :plugin-demo:testDebugUnitTest --rerun :plugin-live-update:testDebugUnitTest --rerun :gallery:testDebugUnitTest --rerun)` (`BUILD SUCCESSFUL`);
  - the twin lines (with `ANDROID_HOME` set): `(cd android && ./gradlew -p ../benchmarks/android-views :app:testDebugUnitTest :app:assembleDebug :app:assembleRelease)` and the same with `-p ../benchmarks/android-compose`;
  - the Android build: `scripts/build-android.sh debug` (`BUILD SUCCESSFUL`, the gallery APK written).

## The crate procedure

Every crate task runs these steps with its own values: `<crate>` (the folder, such as `crates/framebind-core`), `<package>` (the Cargo package, such as `framebind-core`), `<key>` (such as `core`) and `<count>` (the files it moves).

- [ ] **C1. Preconditions.** Each failing line stops the task for the coordinator.
  ```sh
  S=/private/tmp/claude-501/-Users-mirza-Documents-Memento-/fef3e7eb-62ac-4034-9ae5-63360a48246b/scratchpad
  K=<key>; mkdir -p "$S/$K"
  git status --porcelain -- <crate>                          # prints nothing
  git diff --quiet -- docs/public-api/<package>.txt          # only for a crate with a list
  bash "$S/module-folders.sh" <crate> --dry-run | tee "$S/$K/dry.log"   # "moved: <count>"
  ```
  The coordinator confirms that no slice B task edits `<crate>` now. A count that differs from `<count>` (a pair slice B added or removed) is recorded in the Execution note and sent to the coordinator before the move.
- [ ] **C2. Record the test list.**
  ```sh
  CARGO_INCREMENTAL=0 cargo test -p <package> -- --list 2>/dev/null | command grep -E ': (test|benchmark)$' | LC_ALL=C sort >"$S/$K/tests-before.txt"
  wc -l <"$S/$K/tests-before.txt"
  ```
- [ ] **C3. Move.**
  ```sh
  bash "$S/module-folders.sh" <crate> | tee "$S/$K/move.log"   # "moved: <count>", no "outside src/" block
  bash "$S/move-maps.sh" "$S/$K/move.log" "$S/$K"
  ```
- [ ] **C4. The file-relative paths** the script printed: each gains one `../` (the task lists them). Edit with the editor, one line each.
- [ ] **C5. Hand edits outside the moved files** the task lists: reader lines with a path after a `/` (which `docs.sed` does not rewrite), the Gradle line, and the short forms already known. Each with the editor, after `git diff -U0 -- <file>`.
- [ ] **C6. The path pass.** `bash "$S/path-pass.sh" "$S/$K" <crate> | tee "$S/$K/pass.log"`. It prints the untracked docs it does not pass (check each by hand for this crate's paths), each file it changed, each file where it kept lines (in `$S/$K/kept.txt`), and the short-form candidates. For each kept line, change by hand the paths that hold none of the other session's words, or leave it in `kept.txt` for the final sweep. For each short-form candidate, decide: a short form that means one of this crate's moved files is rewritten to the folder form (`src/app.rs` to `src/app/mod.rs`, `vulkan/flow.rs` to `vulkan/flow/mod.rs`, a bare `host.rs` to `host/mod.rs`); a name of another crate's file, a `tests.rs` that stays a file, or a dated record stays. Record the count of each in the Execution note. Then `git diff --stat` lists only this task's files beside the other session's.
- [ ] **C7. The public-API list** (a crate with one):
  ```sh
  UPDATE_PUBLIC_API=1 CARGO_INCREMENTAL=0 cargo test -p <package> --test public_api
  diff <(git show HEAD:./docs/public-api/<package>.txt | command grep '^#') <(command grep '^#' docs/public-api/<package>.txt)
  diff <(git show HEAD:./docs/public-api/<package>.txt | command grep -v '^#' | sed -E -f "$S/$K/lists.sed" | LC_ALL=C sort) \
       <(command grep -v '^#' docs/public-api/<package>.txt)
  ```
  Both `diff`s print nothing.
- [ ] **C8. The test list and the tests.**
  ```sh
  CARGO_INCREMENTAL=0 cargo test -p <package> -- --list 2>/dev/null | command grep -E ': (test|benchmark)$' | LC_ALL=C sort >"$S/$K/tests-after.txt"
  sed -E -f "$S/$K/lists.sed" "$S/$K/tests-before.txt" | LC_ALL=C sort | diff - "$S/$K/tests-after.txt"   # prints nothing
  CARGO_INCREMENTAL=0 cargo test -p <package>                                                              # every binary ok
  ```
- [ ] **C9. Verify**: `CARGO_INCREMENTAL=0 cargo fmt --check`, the host clippy line, the NDK clippy line, both function-limit lines, the docs line, `scripts/check-doc-facts.sh` (its summary line equals the one before the task) and `scripts/check-doc-facts-test.sh`, `scripts/check-size.sh` (exit 0; its report differs from the one before only by path), and the task's own extra lines.
- [ ] **C10. Review and hand over.**
  ```sh
  bash "$S/move-review.sh" "$S/$K/move.log"
  ```
  It prints "identical: N; with non-rename lines: M" and each non-rename line; every one is a kind the Global Constraints allow. Update `docs/status.md`'s "Module folders" entry (the crates moved so far) and "Where the work stands", write the Execution note (counts, the non-rename lines by kind, the short-form decisions, the kept lines, the checks run), and hand the coordinator: the move log `$S/$K/move.log` (`moved <old> -> <new>`), `$S/$K/kept.txt`, the other changed files, and a commit message `refactor(framebind): module folders: <package>'s modules with children move to name/mod.rs, a pure move`.

  The coordinator's steps, never an implementer's:
  - The review on a temporary index (the shared index is not written):
    ```sh
    idx="$S/$K/index"; GIT_INDEX_FILE="$idx" git read-tree HEAD
    GIT_INDEX_FILE="$idx" git add -A -- <crate> <the task's other files>
    GIT_INDEX_FILE="$idx" git diff --cached -M --name-status HEAD
    ```
    Each move is a rename (`R100`, or a little below for a file with an include or comment line).
  - The commit from that index, then the re-sync of the shared index for the committed paths only (a commit from a temporary index leaves the shared index at the old tree, which shows as a staged reverse rename):
    ```sh
    git -C "$(git rev-parse --show-toplevel)" reset -q -- $(git show --name-only --no-renames --format= HEAD)
    git diff --cached --name-status HEAD    # prints nothing for this commit's paths
    rm -f "$idx"
    ```
  - The move log goes to every slice B task that starts after this commit, and slice B's plan text is updated where it names a moved path (design §11.3); the kept lines go into the final sweep's list.

## File Structure

| File | Change |
| --- | --- |
| `AGENTS.md` (rules 18, 84, guideline 60; at the end rule 84's lint sentence and the "Coding guidelines" base paragraph), `docs/decisions.md` (D-PROC-17, a dated line under D-PROC-15, a dated line under D-SEC-16), `docs/architecture.md` §15 "Add a widget", `docs/README.md`, `docs/status.md` | the rule and its records (tasks 1, 2, 11) |
| `crates/framebind-host/src/panic_hook.rs`, `panic_hook/tests.rs`, `crates/framebind-apple/src/log/tests.rs`, `docs/host-contract.md`, `docs/reference/framebind-android.md`, `docs/architecture.md` | the panic line (task 2) |
| the 167 files of design §3 | `name.rs` to `name/mod.rs` (tasks 3 to 10) |
| the 13 files with file-relative paths (design §4.1), `framebind-widgets/src/icons/tests.rs`, `framebind-android/src/ime/tests/kotlin_twins.rs`, `request_codes.rs` | one `../` more, or the moved file's new path |
| `scripts/lab-energy-test.sh`, `scripts/gen-icons.ts`, `scripts/check-size.sh`, `.gitattributes` | paths (tasks 4, 8, 10) |
| `docs/public-api/framebind-{core,widgets,text,render,test}.txt` | regenerated, paths only |
| the living docs and code files (design §4.7), the comments of design §4.11, the Kotlin and Gradle lines of design §4.8 | paths, per crate |
| `Cargo.toml` (`[workspace.lints.clippy]`) | `self_named_module_files = "warn"` and its comment (task 11) |

## Tasks

The order (design §7). "Beside" names the slice B tasks a task may run beside. Every task here comes before B task 16, so its whole verify runs on the final layout.

| Task | Work | Files moved | Beside slice B |
| --- | --- | --- | --- |
| 1 | rules, docs, decision, scripts | 0 | any |
| 2 | the panic line (a behaviour change) | 0 | any (B task 9 is committed) |
| 3 | `plugins/live-update/rust`, `examples/widget-pack` | 2, 1 | after task 2; any |
| 4 | `framebind-gallery` | 10 | after task 2; any |
| 5 | `framebind-text` | 17 | after task 2; any |
| 6 | `framebind-android` | 9 | after task 2; any |
| 7 | `framebind-core` | 37 | after task 2; any (B task 13 is committed; B tasks 14 to 16 edit no file of the crate) |
| 8 | `framebind-widgets`, `framebind-test` | 17, 1 | after task 2; before B task 14 starts or after its commit |
| 9 | `framebind-render` | 55 | after task 2; any |
| 10 | `framebind-host` | 18 | after task 2; any |
| 11 | final sweep, the lint | 0 | before B task 16, in a gap among B tasks 10 to 15 that the coordinator names |

Tasks 3 to 10 may run in another order when the coordinator's gaps call for it; task 1 comes first, task 2 before the first move, and task 11 last.

### Task 1: The rule, the decision, the docs and the scripts (size: S)

**Files:**
- Modify: `AGENTS.md` (rule 18's test-module sentence, guideline 60, rule 84), `docs/decisions.md` (D-PROC-17 after D-PROC-15; a dated line under D-PROC-15), `docs/architecture.md` (§15, the "Add a widget" row), `docs/README.md` (a specs line, a plans row), `docs/status.md` (a "Module folders" entry under "In progress now")
- Create (not committed): `$S/module-folders.sh`, `$S/move-maps.sh`, `$S/path-pass.sh`, `$S/short-forms.sh`, `$S/move-review.sh`

**Beside:** any slice B task. `AGENTS.md`, `docs/architecture.md`, `docs/decisions.md`, `docs/README.md` and `docs/status.md` may hold slice B's uncommitted lines (tasks 10 and 15 run at `cb464a1b`): edit by line.

- [ ] **Step 1: The other session's lines.** `git diff -U0 -- AGENTS.md docs/decisions.md docs/architecture.md docs/README.md docs/status.md`; note the lines with changes this plan did not make.

- [ ] **Step 2: Write the scripts** into `$S` with the Write tool, exactly as below; then `bash -n` and `shellcheck` each (both pass). Never run one on the real tree before its task's step says so.

  `module-folders.sh`:
  ```bash
  #!/usr/bin/env bash
  # Moves each `src/**/name.rs` that has a folder `name/` beside it to `name/mod.rs`, in one crate
  # folder, with plain `mv` (nothing is staged). Prints each move, the count, and the lines of the
  # moved files that hold a file-relative path (`include_str!`, `include_bytes!`, `#[path]`),
  # which now sit one folder deeper. With --dry-run it prints the same and moves nothing.
  # Every target is checked before the first move: an existing `name/mod.rs` stops it with
  # nothing moved.
  #
  # Usage: module-folders.sh <crate folder> [--dry-run]   (run from framebind/)
  set -euo pipefail

  crate="${1:?usage: module-folders.sh <crate folder> [--dry-run]}"
  crate="${crate%/}"
  dry="${2:-}"
  if [ ! -d "$crate/src" ]; then
    echo "error: no $crate/src" >&2
    exit 2
  fi

  # The pairs, listed before anything moves.
  pairs=""
  while IFS= read -r file; do
    if [ -d "${file%.rs}" ]; then pairs+="$file"$'\n'; fi
  done < <(find "$crate/src" -type f -name '*.rs' | LC_ALL=C sort)

  # No target may exist: checked for all of them before the first `mv`.
  clash=0
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    if [ -e "${file%.rs}/mod.rs" ]; then
      echo "error: ${file%.rs}/mod.rs exists beside $file" >&2
      clash=1
    fi
  done <<<"$pairs"
  if [ "$clash" -ne 0 ]; then
    echo "error: nothing was moved" >&2
    exit 1
  fi

  count=0
  moved=""
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    target="${file%.rs}/mod.rs"
    echo "moved $file -> $target"
    if [ "$dry" != "--dry-run" ]; then mv "$file" "$target"; fi
    moved+="$target"$'\n'
    count=$((count + 1))
  done <<<"$pairs"
  echo "moved: $count"
  if [ "$dry" = "--dry-run" ]; then echo "(dry run: nothing was moved)"; fi

  # A file outside src/ with a folder of the same name (a test crate root, build.rs) is not a
  # module: the rule does not move it, and the task stops to ask.
  outside="$(find "$crate" -path "$crate/target" -prune -o -path "$crate/src" -prune -o -type f -name '*.rs' -print |
    while IFS= read -r file; do if [ -d "${file%.rs}" ]; then echo "$file"; fi; done)"
  if [ -n "$outside" ]; then
    echo "outside src/, not moved (stop and ask):"
    printf '%s\n' "$outside"
  fi

  echo "file-relative paths in the moved files (each gains one ../):"
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    [ "$dry" = "--dry-run" ] && file="${file%/mod.rs}.rs"
    # A call whose path string starts on the next line prints that line too.
    awk -v f="$file" '
      held { print "  " f ":" NR ": " $0; held = 0 }
      /include_(str|bytes)!\([ \t]*"|#\[path/ { print "  " f ":" NR ": " $0 }
      /include_(str|bytes)!\([ \t]*$/ { print "  " f ":" NR ": " $0; held = 1 }
    ' "$file"
  done <<<"$moved"
  ```

  `move-maps.sh`:
  ```bash
  #!/usr/bin/env bash
  # Writes two sed programs from the output of module-folders.sh (the "moved <old> -> <new>" lines):
  #   <out>/docs.sed   rewrites each crate-qualified path of a moved file in prose, with or without
  #                    a leading crates/, plugins/ or examples/ (`framebind-core/src/app.rs` becomes
  #                    `framebind-core/src/app/mod.rs`); run it twice, as two paths one character
  #                    apart share that character.
  #   <out>/lists.sed  rewrites the src-relative path at the start of a public-API list line
  #                    (`app.rs: App::frame`) and the path in a doc test's name (`src/app.rs - `).
  #
  # Usage: move-maps.sh <move log> <out folder>
  set -euo pipefail

  log="${1:?usage: move-maps.sh <move log> <out folder>}"
  out="${2:?usage: move-maps.sh <move log> <out folder>}"
  mkdir -p "$out"

  # "<crate-qualified path without .rs> <src-relative path without .rs>", dots escaped for sed.
  pairs="$(sed -nE 's#^moved (crates/|plugins/|examples/)?(([^ ]+/)?src/([^ ]+))\.rs -> .*#\2 \4#p' "$log" | sed 's/[.]/\\./g')"

  : >"$out/docs.sed"
  : >"$out/lists.sed"
  while read -r qualified relative; do
    [ -n "$qualified" ] || continue
    printf 's#(^|[^A-Za-z0-9_./-])((crates/|plugins/|examples/)?%s)\\.rs([^A-Za-z0-9_/]|$)#\\1\\2/mod.rs\\4#g\n' \
      "$qualified" >>"$out/docs.sed"
    printf 's#^%s\\.rs: #%s/mod.rs: #\n' "$relative" "$relative" >>"$out/lists.sed"
    printf 's#(^|[ /])src/%s\\.rs - #\\1src/%s/mod.rs - #\n' "$relative" "$relative" >>"$out/lists.sed"
  done <<<"$pairs"
  echo "wrote $out/docs.sed and $out/lists.sed ($(grep -c . "$out/docs.sed") moved files)"
  ```

  `path-pass.sh`:
  ```bash
  #!/usr/bin/env bash
  # Rewrites the crate-qualified paths of one crate's moved files (docs.sed, run twice) in the
  # living docs and the code files, then prints the short-form candidates (short-forms.sh) of the
  # same files. docs.sed changes words inside lines and never adds or removes a line, so a file is
  # rewritten line by line:
  #   - a line that already differs from HEAD in a file outside the crate (another session's
  #     uncommitted change, read when the pass runs) is kept as it is and listed in <dir>/kept.txt
  #     as `file:line`, for a hand edit or the final sweep;
  #   - an untracked file outside the crate (another session's new file) is not changed, and its
  #     candidate lines are listed in <dir>/kept.txt;
  #   - the files left out below are never passed.
  # It also prints the untracked docs it does not pass. Run from framebind/.
  #
  # Usage: path-pass.sh <dir holding move.log and docs.sed> <crate folder>
  set -euo pipefail

  dir="${1:?usage: path-pass.sh <dir> <crate folder>}"
  crate="${2:?usage: path-pass.sh <dir> <crate folder>}"
  crate="${crate%/}"
  here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  : >"$dir/kept.txt"

  # Dated records, delivered files and fixtures keep their paths.
  records='^(docs/(plans|specs|brand)/|learning/|benchmarks/results/|scripts/fixtures/|vendor/)|^(docs/decisions\.md|CHANGELOG\.md)$'
  living_docs() {
    git ls-files -- '*.md' | command grep -vE "$records" || true
  }
  untracked_docs() {
    git ls-files --others --exclude-standard -- '*.md' | command grep -vE "$records" || true
  }
  # Left out: the public-API lists (regenerated), Gradle scripts (by hand), the panic hook's test
  # (its paths are sample strings) and the doc-facts test (its paths name its fixture tree).
  code_files() {
    git ls-files --cached --others --exclude-standard -- '*.rs' '*.kt' '*.kts' '*.java' '*.sh' '*.ts' \
      '*.toml' '*.txt' '*.properties' '*.swift' '*.h' '*.plist' '*.xml' '*.yml' '*.yaml' '*.json' '*.py' \
      '*.mjs' '.gitattributes' |
      command grep -vE "$records"'|^docs/public-api/|\.gradle\.kts$|^crates/framebind-host/src/panic_hook/tests\.rs$|^scripts/check-doc-facts-test\.sh$' || true
  }

  # The line numbers of file $1 that differ from HEAD.
  changed_lines() {
    git diff -U0 HEAD -- "$1" | sed -nE 's/^@@ -[0-9]+(,[0-9]+)? \+([0-9]+)(,([0-9]+))? @@.*/\2 \4/p' |
      awk '{ n = ($2 == "") ? 1 : $2; for (i = $1; i < $1 + n; i++) print i }'
  }

  # Rewrites file $1 with docs.sed, keeping the lines whose numbers are in the comma list $2.
  rewrite_except() {
    local file="$1" keep="$2" new out
    new="$(mktemp "${TMPDIR:-/tmp}/path-pass.XXXXXX")"
    out="$(mktemp "${TMPDIR:-/tmp}/path-pass.XXXXXX")"
    sed -E -f "$dir/docs.sed" "$file" | sed -E -f "$dir/docs.sed" >"$new"
    awk -v keep="$keep" '
      BEGIN { n = split(keep, k, ","); for (i = 1; i <= n; i++) skip[k[i]] = 1 }
      FNR == NR { line[FNR] = $0; next }
      { print ((FNR in skip) ? $0 : line[FNR]) }
    ' "$new" "$file" >"$out"
    cp "$out" "$file"
    rm -f "$new" "$out"
  }

  echo "untracked docs, not passed (check by hand):"
  untracked_docs | sed 's/^/  /'

  files="$({ living_docs; code_files; } | LC_ALL=C sort -u)"
  checked=""
  while IFS= read -r f; do
    [ -f "$f" ] || continue
    checked+="$f"$'\n'
    # The line numbers docs.sed changes in this file (a `c` hunk of diff: same count of lines).
    hits="$(sed -E -f "$dir/docs.sed" "$f" | sed -E -f "$dir/docs.sed" | diff "$f" - |
      sed -nE 's/^([0-9]+)(,([0-9]+))?c.*/\1 \3/p' |
      awk '{ e = ($2 == "") ? $1 : $2; for (i = $1; i <= e; i++) print i }' || true)"
    [ -n "$hits" ] || continue
    case "$f" in "$crate"/*)
      rewrite_except "$f" ""
      echo "changed: $f"
      continue
      ;;
    esac
    if ! git ls-files --error-unmatch -- "$f" >/dev/null 2>&1; then
      printf '%s\n' "$hits" | sed "s|^|$f:|" >>"$dir/kept.txt"
      echo "not changed (another session's untracked file): $f"
      continue
    fi
    both="$(comm -12 <(printf '%s\n' "$hits" | LC_ALL=C sort) <(changed_lines "$f" | LC_ALL=C sort) |
      LC_ALL=C sort -n | paste -sd, -)"
    rewrite_except "$f" "$both"
    if [ -n "$both" ]; then
      printf '%s\n' "$both" | tr ',' '\n' | sed "s|^|$f:|" >>"$dir/kept.txt"
      echo "changed, except lines $both (another session changed them): $f"
    else
      echo "changed: $f"
    fi
  done <<<"$files"
  echo "kept lines (hand edit or the final sweep): $(grep -c . "$dir/kept.txt" || true), in $dir/kept.txt"

  echo "short-form candidates (decide each):"
  # shellcheck disable=SC2046 # one path per line, none with a space
  bash "$here/short-forms.sh" "$dir/move.log" $(printf '%s' "$checked")
  ```

  `short-forms.sh`:
  ```bash
  #!/usr/bin/env bash
  # Prints the lines of the given files that name a file of the move log by a short form: its path
  # below src/ or any end of it (`vulkan/flow.rs`, `flow.rs`), as `file:line: text`. Each line is
  # a candidate: the reader decides whether it means the moved file (rewrite it to the folder form)
  # or a file of the same name elsewhere (leave it). Run it after docs.sed.
  #
  # Usage: short-forms.sh <move log> <file>...
  set -euo pipefail

  log="${1:?usage: short-forms.sh <move log> <file>...}"
  shift
  tails="$(sed -nE 's#^moved [^ ]*/src/([^ ]+)\.rs -> .*#\1#p' "$log")"
  [ -n "$tails" ] || exit 0
  alternation="$(printf '%s\n' "$tails" |
    awk -F/ '{ for (i = 1; i <= NF; i++) { s = $i; for (j = i + 1; j <= NF; j++) s = s "/" $j; print s } }' |
    LC_ALL=C sort -u | sed 's/[.]/\\./g' | paste -sd'|' -)"
  command grep -nHE "(^|[^A-Za-z0-9_./-])(src/)?($alternation)\.rs([^A-Za-z0-9_/]|$)" "$@" || true
  ```

  `move-review.sh`:
  ```bash
  #!/usr/bin/env bash
  # Compares each moved file with its old self at HEAD, without staging anything: prints the count
  # of byte-identical moves, then for each moved file that differs its non-rename lines (a unified
  # diff with no context). Run from framebind/ after the move and the path fixes.
  #
  # Usage: move-review.sh <move log> [<tree root, default .>]
  set -euo pipefail

  log="${1:?usage: move-review.sh <move log> [<tree root>]}"
  root="${2:-.}"
  scratch="$(mktemp -d "${TMPDIR:-/tmp}/move-review.XXXXXX")"
  trap 'rm -rf "$scratch"' EXIT

  same=0
  changed=0
  while read -r _ old _ new; do
    [ -n "$new" ] || continue
    git show "HEAD:./$old" >"$scratch/old.rs"
    if cmp -s "$scratch/old.rs" "$root/$new"; then
      same=$((same + 1))
    else
      changed=$((changed + 1))
      echo "== $old -> $new"
      git diff --no-index -U0 -- "$scratch/old.rs" "$root/$new" |
        command grep -vE '^(diff |index |--- |\+\+\+ |@@ )' || true
    fi
  done < <(command grep '^moved .* -> ' "$log")
  echo "identical: $same; with non-rename lines: $changed"
  ```

- [ ] **Step 3: The count**, without running a script on the tree: `for c in crates/* plugins/*/rust examples/*; do find "$c/src" -type f -name '*.rs' | while read -r f; do [ -d "${f%.rs}" ] && echo "$f"; done; done | wc -l` prints 167. A different count is recorded with the crates it changes.

- [ ] **Step 4: `AGENTS.md`.** Replace rule 84 with the text of design §6 (without the lint sentence, which task 11 adds). Replace rule 18's sentence "A test module is always a file of its own (`mod tests;` with the tests in `tests.rs` or under `tests/`), never written inline in a source file." with design §6's. Replace guideline 60 with design §6's. Nothing else in `AGENTS.md` changes in this task.

- [ ] **Step 5: `docs/decisions.md`.** Add D-PROC-17, the text of design §6, as a new `###` entry after D-PROC-15's last line (its "Detail" line) and before the `---` above "Open decisions". Under D-PROC-15, after its "Changed 2026-11-24" line, add the dated line of design §6: "- **Changed 2026-12-07:** files, see D-PROC-17 (a module with children is a folder with `mod.rs`)." No other line of a dated entry changes.

- [ ] **Step 6: `docs/architecture.md` §15.** In the "Add a widget" row, "new `framebind-widgets/src/<name>.rs`" becomes "new `framebind-widgets/src/<name>.rs` (a folder `<name>/` with `mod.rs` once the widget has parts or tests of its own, rule 84)".

- [ ] **Step 7: `docs/README.md` and `docs/status.md`.** `docs/README.md`: after the "Metal slice A" specs line, "- [A folder per module with children](specs/2026-12-07-module-folders-design.md): the layout rule of 2026-12-07 (a module with children is a folder with `mod.rs`), the 167 files it moves in 10 crates, what each move breaks and its fix, the panic line of a `mod.rs` file, the order beside slice B. Not built."; after the "Metal A" plans row, "| Folders | [A folder per module with children](plans/2026-12-07-module-folders.md): the rule and its records, the panic line, one pure-move commit per crate, the clippy lint last |". `docs/status.md`: a `### Module folders (2026-12-07)` entry under "In progress now", after slice B's entry: "[Design](specs/2026-12-07-module-folders-design.md), [plan](plans/2026-12-07-module-folders.md); [D-PROC-17](decisions.md#d-proc-17). Rule 84 is in force for new and changed code; no crate has moved."

- [ ] **Step 8: Verify.** `scripts/check-doc-facts.sh` (the same summary line before and after this task) and `scripts/check-size.sh` (exit 0). The new lines follow guidelines 62 and 63 (review).

- [ ] **Step 9: Hand over to the coordinator**: the changed files (by hunk in the shared docs).

### Task 2: The panic line keeps the folder of a `mod.rs` file (size: S; a behaviour change)

Design §4.12. Its own commit, not a pure move.

**Files:**
- Modify: `crates/framebind-host/src/panic_hook.rs` (`panic_line`, the crate doc's sentence at line 7, the doc of `PanicLine`), `crates/framebind-host/src/panic_hook/tests.rs` (new tests), `crates/framebind-apple/src/log/tests.rs:54`, `docs/host-contract.md:366`, `docs/reference/framebind-android.md:405, 429`, `docs/architecture.md:554, 559` (line numbers at `cb464a1b`; find them by "without its directory" and `panic_at=<file name>`), `docs/decisions.md` (a dated line under D-SEC-16)

**Beside:** any slice B task; B task 9, which had `panic_hook.rs` open, is committed (`cb464a1b`), so this task waits on nothing. Before task 3, the first move. Beside B tasks 10 to 15: B tasks 11, 12 and 14 edit `framebind-apple`'s `ffi.rs`, `codes.rs` and `ffi/tests.rs`, not `log/tests.rs`; edit line 54 by line.

- [ ] **Step 1: Preconditions.** `git status --porcelain -- crates/framebind-host/src/panic_hook.rs crates/framebind-host/src/panic_hook crates/framebind-apple/src/log` prints nothing; `git diff -U0` of the four docs shows which lines the other stream holds.

- [ ] **Step 2: The failing tests** in `panic_hook/tests.rs` (names within rule 88):
  - `a_mod_file_keeps_its_folder`: `panic_line(Some(("crates/framebind-core/src/app/mod.rs", 42)))` gives `panic_at=app/mod.rs:42` (the regression test);
  - `a_windows_mod_file_keeps_its_folder`: `panic_line(Some((r"C:\Users\someone\work\src\app\mod.rs", 9)))` gives `panic_at=app/mod.rs:9`;
  - `a_bare_mod_file_has_no_folder`: `("mod.rs", 1)` gives `panic_at=mod.rs:1`;
  - `a_long_folder_is_cut_to_fit`: a folder of 200 ASCII bytes gives a line of at most `MAX_LINE_BYTES` bytes that ends with `/mod.rs:7`;
  - `a_mod_file_line_allocates_nothing`: as `formatting_allocates_nothing`, with a `mod.rs` path (0 heap operations).
  `CARGO_INCREMENTAL=0 cargo test -p framebind-host panic_hook`: the first, second and fourth fail (they print `panic_at=mod.rs:...`); record it. The existing tests (`the_line_names_the_file_and_line_only`, `a_windows_path_gives_its_file_name`, `formatting_allocates_nothing`) stay as they are: another file's line does not change.

- [ ] **Step 3: The change.** In `panic_line`: take the last path piece (split at `/` and `\`); when it is `mod.rs` and a non-empty piece comes before it, write `{PREFIX}{folder}/mod.rs:{number}` with the folder cut to fit `MAX_LINE_BYTES - PREFIX.len() - LINE_NUMBER_BYTES - "/mod.rs".len()`; otherwise write the name as today. No allocation; no other piece of the path is read. Within rules 19 and 96 (a helper for the folder is fine). The crate doc's "It prints the file's name without its directory" becomes "It prints the file's name, with its folder for a `mod.rs` file (`panic_at=app/mod.rs:42`), never the full path".

- [ ] **Step 4: Run the tests.** `CARGO_INCREMENTAL=0 cargo test -p framebind-host panic_hook`: all pass. The recorded break (rule 65): return the plain name for `mod.rs` as before; `a_mod_file_keeps_its_folder` fails; undo at once.

- [ ] **Step 5: The Apple test.** `crates/framebind-apple/src/log/tests.rs:54`: the expected `"panic_at=mod.rs:42"` for `ffi/mod.rs` becomes `"panic_at=ffi/mod.rs:42"`. `CARGO_INCREMENTAL=0 cargo test -p framebind-apple`: all pass.

- [ ] **Step 6: Docs.** In `docs/host-contract.md:366`, `docs/reference/framebind-android.md:429` and `docs/architecture.md:559`, "the file's name without its directory" becomes "the file's name, with its folder for a `mod.rs` file (`panic_at=app/mod.rs:42`), never the full path"; in `docs/reference/framebind-android.md:405` and `docs/architecture.md:554`, after `panic_at=<file name>:<line>`, add "(a `mod.rs` file with its folder)". Under D-SEC-16 in `docs/decisions.md`, after its "Detail" line and before `<a id="d-sec-17">`, append the dated line of design §4.12; the entry's other lines stay.

- [ ] **Step 7: Verify.** `CARGO_INCREMENTAL=0 cargo fmt --check`, the host clippy line, the NDK clippy line, the Apple clippy lines, both function-limit lines, the docs line, `CARGO_INCREMENTAL=0 cargo test -p framebind-host -p framebind-android -p framebind-apple`, `scripts/check-doc-facts.sh`, `scripts/check-size.sh`, `scripts/build-android.sh debug`.

- [ ] **Step 8: Hand over to the coordinator**: the changed files and a commit message `fix(framebind): the panic line names a mod.rs file with its folder`.

### Task 3: `plugins/live-update/rust`, then `examples/widget-pack` (size: S; two commits)

**Files:**
- Move: `plugins/live-update/rust/src/registry.rs`, `src/tests.rs`; `examples/widget-pack/src/tests.rs` (design §3)
- Modify: `examples/widget-pack/src/tests/mod.rs` (one include line); `crates/framebind-widgets/src/tests/builtins.rs:31`, `src/tests/form.rs:71` (comments, path pass); `docs/guides/writing-a-plugin.md`, `docs/guides/testing.md:40` and what the path pass finds

**Beside:** after task 2; any slice B task. Each crate runs the crate procedure on its own and is handed over as its own commit.

**3a. `plugins/live-update/rust`**: `<crate>` `plugins/live-update/rust`, `<package>` `framebind-plugin-live-update`, `<key>` `live-update`, `<count>` 2 (`registry.rs`, `tests.rs`).
- C4: none (no file-relative path in the two files; `src/tests/vectors.rs` and `src/tests/calls.rs` do not move).
- C5: none known. The path pass finds the rest.
- No public-API list. C9 as in the procedure (the NDK lines included: the gallery's Android library holds the plugin).

**3b. `examples/widget-pack`**: `<crate>` `examples/widget-pack`, `<package>` `framebind-widget-pack-example`, `<key>` `widget-pack`, `<count>` 1 (`tests.rs`).
- C4: `src/tests/mod.rs:25`: `include_bytes!("../tests/fixtures/MPLUS1p-Latin.ttf")` becomes `include_bytes!("../../tests/fixtures/MPLUS1p-Latin.ttf")`.
- C5: `docs/guides/testing.md:40` names `src/tests.rs` (short form: rewrite). The path pass changes `crates/framebind-widgets/src/tests/builtins.rs:31`, `src/tests/form.rs:71` and `docs/guides/writing-a-plugin.md` (twice).
- No public-API list.

- [ ] **Step: Hand over to the coordinator**, per crate (C10).

### Task 4: `framebind-gallery` (size: S)

`<crate>` `crates/framebind-gallery`, `<package>` `framebind-gallery`, `<key>` `gallery`, `<count>` 10.

**Files:**
- Move: the 10 files of design §3, `crates/framebind-gallery`
- Modify: `crates/framebind-gallery/src/tests/mod.rs` (four include lines), `scripts/lab-energy-test.sh:988`, `crates/framebind-render/src/frame/tests.rs:9` (a message), `benchmarks/android-compose/.../LiveUpdateModel.kt:8`, `LiveUpdateScreen.kt:31` (comments), `benchmarks/android-compose/app/src/test/java/dev/framebind/composetwin/LiveUpdateModelTest.kt:11` (a comment), `plugins/live-update/rust/src/lib.rs:99`, `scripts/battery-ab-device.sh:100` (comments), `benchmarks/android-compose/README.md`, `docs/architecture.md` (one §14 row, §15) and what the path pass finds

**Beside:** after task 2; any slice B task. B task 15 reads the gallery's Home and List pages (`home.rs`, `list.rs`, which do not move).

- C4: `src/tests/mod.rs` lines 24 (`../../../../website/...` to `../../../../../website/...`), 27, 30 and 31 (`../../framebind-text/tests/fixtures/...` to `../../../framebind-text/tests/fixtures/...`).
- C5 (by hand):
  - `scripts/lab-energy-test.sh:988`: `crates/framebind-gallery/src/plugins/live_update.rs` becomes `crates/framebind-gallery/src/plugins/live_update/mod.rs`.
  - Short forms: `benchmarks/android-compose/.../LiveUpdateScreen.kt:31` and `LiveUpdateModelTest.kt:11` (`live_update.rs`, `plugins/live_update.rs`: rewrite), `plugins/live-update/rust/src/lib.rs:99` (`stepper.rs`: rewrite to `stepper/mod.rs`), `scripts/battery-ab-device.sh:100` (`lab.rs`: rewrite), `docs/guides/testing.md:39` (`src/tests.rs`: rewrite).
- The path pass changes `crates/framebind-render/src/frame/tests.rs:9`, `LiveUpdateModel.kt:8`, `benchmarks/android-compose/README.md` and the docs.
- No public-API list. `docs/architecture.md` §14: one row (`MAX_QUEUED_COMMANDS`, `stepper.rs`).
- C9 adds: `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/lab-energy-test.sh`; the Metal scene set, `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery every_frame_stays_within_the_metal_bound -- --ignored` ("Verify a change" 3b: `scene_set` moved); `CARGO_INCREMENTAL=0 cargo test -p framebind-render` (its `frame/tests.rs` message changed); the Compose twin line.
- [ ] **Step: Hand over to the coordinator** (C10).

### Task 5: `framebind-text` (size: S)

`<crate>` `crates/framebind-text`, `<package>` `framebind-text`, `<key>` `text`, `<count>` 17.

**Files:**
- Move: the 17 files of design §3, `crates/framebind-text`
- Modify: `android/host/src/test/java/dev/framebind/host/JniTwinsTest.kt:30` (path pass), `docs/public-api/framebind-text.txt` (regenerated), `docs/architecture.md` (five §14 rows) and what the path pass finds

**Beside:** after task 2; any slice B task.

- C4: none (no moved file of the crate holds a file-relative path; `src/lib.rs`'s includes stay, as `lib.rs` does not move).
- C5: none. `crates/framebind-host/src/panic_hook/tests.rs:72, 112, 145` stay (sample strings; the pass leaves the file out). The path pass changes `JniTwinsTest.kt:30` (`crates/framebind-text/src/edit.rs` to `crates/framebind-text/src/edit/mod.rs`).
- C7: `docs/public-api/framebind-text.txt`.
- C9 adds the Kotlin line (`JniTwinsTest` reads `edit.rs`).
- The `cfg(fuzzing)` entry `src/fuzz_entry.rs` does not move; task 11 runs its check.
- [ ] **Step: Hand over to the coordinator** (C10).

### Task 6: `framebind-android` (size: S)

`<crate>` `crates/framebind-android`, `<package>` `framebind-android`, `<key>` `android`, `<count>` 9.

**Files:**
- Move: the 9 files of design §3, `crates/framebind-android`
- Modify: `crates/framebind-android/src/test_support/mod.rs` (one include line), `benchmarks/android-views/app/build.gradle.kts:68` (by hand), `android/host/src/test/java/dev/framebind/host/JniTwinsTest.kt:22, 24` (path pass) and `:298` (by hand), `benchmarks/android-views/app/src/test/java/dev/framebind/nativetwin/FieldsSourceTest.kt:18, 170` (path pass) and `:9, 140, 143` (by hand), `FooterTest.kt:6` (by hand), `android/host/src/main/java/dev/framebind/host/RustBridge.kt:343`, `benchmarks/android-compose/.../FooterText.kt:7` (by hand), `benchmarks/android-views/.../FieldsModel.kt:237` (path pass), `AGENTS.md` (guideline 48), `docs/component-contract.md:47, 331`, `docs/guides/testing.md:42`, `docs/host-contract.md`, `docs/reference/framebind-android.md`, `docs/architecture.md` (six §14 rows) and what the path pass finds

**Beside:** after task 2; any slice B task (slice B's tasks 10 to 16 read `framebind-android` and edit none of its files).

- C4: `src/test_support/mod.rs:10`: `../../../../website/...` becomes `../../../../../website/...`.
- C5 (by hand, approved):
  - Gradle: `benchmarks/android-views/app/build.gradle.kts:68`: `rootProject.file("../../crates/framebind-android/src/ime.rs")` becomes `rootProject.file("../../crates/framebind-android/src/ime/mod.rs")`.
  - Short forms: `FieldsSourceTest.kt:9, 140, 143` (`ime.rs` to `ime/mod.rs`, in the comment and the error text), `FooterTest.kt:6` and `FooterText.kt:7` ("framebind-android host.rs" to `host/mod.rs`), `JniTwinsTest.kt:298` (the error text "host.rs has no `editor_info`" to `host/mod.rs`), `RustBridge.kt:343` (`plugin_handles.rs` to `plugin_handles/mod.rs`), `docs/guides/testing.md:42` ("a `tests.rs` beside each module" becomes "a `tests.rs` in each module's folder", and its `src/host/tests.rs` and `src/test_support.rs` take the folder form).
- The path pass changes `JniTwinsTest.kt:22, 24`, `FieldsSourceTest.kt:18, 170`, `FieldsModel.kt:237`, guideline 48, `docs/component-contract.md`, `docs/host-contract.md` and `docs/reference/framebind-android.md`. It leaves `scripts/check-doc-facts-test.sh` alone: its `framebind-android/src/ime.rs` at lines 122, 142 and 322 name the fixture tree (design §4.3).
- No public-API list.
- C9 adds: the Kotlin line, the platform-views twin line, the Compose twin line (`FooterText.kt`), `scripts/build-android.sh debug`.
- [ ] **Step: Hand over to the coordinator** (C10).

### Task 7: `framebind-core` (size: M)

`<crate>` `crates/framebind-core`, `<package>` `framebind-core`, `<key>` `core`, `<count>` 37.

**Files:**
- Move: the 37 files of design §3, `crates/framebind-core`
- Modify: six include lines (C4), `crates/framebind-android/src/ime/tests/kotlin_twins.rs:42` (by hand) and `:402` (path pass), `android/host/src/test/java/dev/framebind/host/JniTwinsTest.kt:29` (path pass), `android/host/src/main/java/dev/framebind/host/plugin/PluginExecutors.kt:186` (path pass), `plugin/ListenClaim.kt:22` (by hand), `benchmarks/android-views/.../FieldsModel.kt:40, 43, 46` (by hand), `docs/public-api/framebind-core.txt` (regenerated), `docs/guides/testing.md:37`, `docs/architecture.md` (28 §14 rows, §3's `reactive/` list) and what the path pass finds

**Beside:** after task 2; any slice B task. B tasks 13 and 9 are committed (`1fb61f4d`, `cb464a1b`); B tasks 10 to 16 edit no file of the crate.

- C1 also: B task 13 wrote `src/scroll_input/mod.rs` in the new layout, so the count is 37; `src/app/scroll.rs` has no folder beside it.
- C4: `src/tests/mod.rs:17` (`../../../../website/...` to `../../../../../website/...`), `src/accessibility/tests/mod.rs:20`, `src/focus_handle/tests/mod.rs:20`, `src/plugin/tests/mod.rs:19`, `src/text_input/tests/mod.rs:18`, `src/ui_channel/tests/mod.rs:30` (`../../../../../website/...` to `../../../../../../website/...`). The script prints the current line numbers.
- C5 (by hand):
  - `crates/framebind-android/src/ime/tests/kotlin_twins.rs:42`: `"/../framebind-core/src/text_input.rs"` becomes `"/../framebind-core/src/text_input/mod.rs"`.
  - Short forms: `ListenClaim.kt:22` (`bridge.rs` to `bridge/mod.rs`), `FieldsModel.kt:40, 43, 46` ("framebind-core text_input.rs" to `text_input/mod.rs`), `docs/guides/testing.md:37` ("a `tests.rs` beside each module" becomes "a `tests.rs` in each module's folder"; `src/tests.rs` takes the folder form), `docs/architecture.md:110` (the `reactive/` file list: `runtime.rs`, `signal.rs`, `memo.rs`, `effect.rs`, `scope.rs` take the folder form).
- The path pass changes `kotlin_twins.rs:402` (the label), `JniTwinsTest.kt:29`, `PluginExecutors.kt:186` and the docs. It leaves `scripts/check-doc-facts-test.sh` alone: its `framebind-core/src/app.rs` at lines 60, 72, 152, 258, 264 and 321 name the fixture tree (design §4.3). In the scratch run of this task, `scripts/check-doc-facts-test.sh` passed after the move and the pass (265 `ok`, no `FAIL`), and `scripts/check-doc-facts.sh` printed "147 rows, 185 constants agree" (that tree's count; `cb464a1b` has 151 rows).
- C7: `docs/public-api/framebind-core.txt` (539 of its 827 lines at `cb464a1b` change path; the list is unchanged since `1fb61f4d`).
- C8 also: `CARGO_INCREMENTAL=0 cargo test -p framebind-android` (its `kotlin_twins.rs` changed; its test names do not). Until the C5 line is fixed, `framebind-android`'s test build fails on the moved `text_input.rs` (design §7).
- C9 adds: the Kotlin line, the platform-views twin line (`FieldsModel.kt`).
- [ ] **Step: Hand over to the coordinator** (C10).

### Task 8: `framebind-widgets`, then `framebind-test` (size: M; two commits)

**Files:**
- Move: the 17 files of design §3 in `crates/framebind-widgets` (`icons.rs` among them); `crates/framebind-test/src/accessibility.rs`
- Modify: four include lines (8a C4), `crates/framebind-widgets/src/icons/tests.rs`, `src/icons/mod.rs` (regenerated: one hash line), `scripts/gen-icons.ts`, `.gitattributes:4`, `scripts/check-size.sh:47`, the Kotlin comments of 8a C5, `crates/framebind-gallery/src/tests/scene_set/island.rs:15`, `AGENTS.md` (the icons trap), `README.md`, `crates/framebind-widgets/assets/lucide/README.md`, `docs/component-contract.md:11`, `docs/guides/testing.md`, `docs/reference/framebind-text.md`, `docs/public-api/framebind-widgets.txt` and `framebind-test.txt` (regenerated) and what the path pass finds

**Beside:** after task 2; before slice B task 14 starts, or after its commit; beside any other B task. Task 14 edits `framebind-widgets/src/scroll/`, `framebind-test/src/pointer.rs` and `docs/public-api/framebind-test.txt`.

**8a. `framebind-widgets`**: `<crate>` `crates/framebind-widgets`, `<package>` `framebind-widgets`, `<key>` `widgets`, `<count>` 17.
- C4: `src/tests/mod.rs:24` (`../../../../website/...` to `../../../../../website/...`), `src/scroll/tests/mod.rs:20` and `src/swipe/tests/mod.rs:17` (`../../../../../website/...` to `../../../../../../website/...`), `src/scroll/view/tests/mod.rs:23` (`../../../../../../website/...` to `../../../../../../../website/...`).
- C5, the generated icons (by hand, `.gitattributes:4` and `check-size.sh:47` approved):
  - `src/icons/tests.rs:16`: `include_str!("../icons.rs")` becomes `include_str!("mod.rs")`; its line 1 ("`icons.rs` is what ..."), lines 118 and 127, and the messages at lines 153 and 161 name the file `icons/mod.rs`. The test name `icons_rs_is_up_to_date` stays. Until line 16 is fixed, the crate's test build fails (design §7).
  - `scripts/gen-icons.ts:1, 21, 335`: `crates/framebind-widgets/src/icons.rs` becomes `crates/framebind-widgets/src/icons/mod.rs` (the pass also covers `.ts`; check the three lines). Then `bun scripts/gen-icons.ts`: it writes `src/icons/mod.rs`; `git diff --no-index` of the old file (`git show HEAD:./crates/framebind-widgets/src/icons.rs`) and the new one shows the `// gen-icons inputs: fnv1a64` line only, as the script's bytes are among the inputs.
  - `.gitattributes:4` (the pass covers it) and `scripts/check-size.sh:47` (the pass covers it): `crates/framebind-widgets/src/icons.rs` becomes `crates/framebind-widgets/src/icons/mod.rs`; check both lines.
  - Short forms: `crates/framebind-widgets/assets/lucide/README.md:3, 43` (`src/icons.rs`), `benchmarks/android-compose/.../ListModelTest.kt:47`, `ListModel.kt:19`, `ListScreen.kt:82` and `benchmarks/android-views/.../SwipeRow.kt:31` (`swipe.rs` to `swipe/mod.rs`), `benchmarks/android-compose/.../PushLookTest.kt:9` (`navigator.rs` to `navigator/mod.rs`).
- The path pass changes `AGENTS.md` (the icons trap), `README.md`, `docs/guides/testing.md:249`, `docs/reference/framebind-text.md:700`, `docs/component-contract.md:11`, `benchmarks/android-views/.../SwipeDecision.kt:7`, `SwipeDecisionTest.kt:8`, `FieldBox.kt:35`, `benchmarks/android-compose/.../PushLook.kt:4`, `IslandModel.kt:29` and `crates/framebind-gallery/src/tests/scene_set/island.rs:15`.
- C7: `docs/public-api/framebind-widgets.txt`.
- C9 adds: `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/check-size-test.sh` (`check-size.sh` changed), both twin lines. `scripts/check-size.sh` still leaves the generated file out: its 455 lines are not counted.

**8b. `framebind-test`**: `<crate>` `crates/framebind-test`, `<package>` `framebind-test`, `<key>` `test`, `<count>` 1 (`accessibility.rs`).
- C1 also: `git diff --quiet -- docs/public-api/framebind-test.txt` (B task 14 changes it).
- C4, C5: none known; the path pass finds the rest (`docs/architecture.md` §15's "Change the test harness" row names `accessibility.rs`: decide).
- C7: `docs/public-api/framebind-test.txt`.
- [ ] **Step: Hand over to the coordinator**, per crate (C10).

### Task 9: `framebind-render` (size: M)

`<crate>` `crates/framebind-render`, `<package>` `framebind-render`, `<key>` `render`, `<count>` 55.

**Files:**
- Move: the 55 files of design §3, `crates/framebind-render`
- Modify: `crates/framebind-render/build.rs:2`, `src/shaders/mod.rs:132`, `src/vulkan/depth/mod.rs:33`, `tests/shader_layout.rs:564, 702` (comments, by hand), `crates/framebind-gallery/src/tests/scene_set/metal.rs:33, 951` (comments, by hand), `crates/framebind-host/src/zero_on_free.rs:49` (path pass), `scripts/compare.sh:775` (by hand), `AGENTS.md` ("Verify a change" step 3b), `docs/public-api/framebind-render.txt` (regenerated), `docs/architecture.md` (36 §14 rows) and what the path pass finds

**Beside:** after task 2; any slice B task. B task 9, which edited `src/metal.rs`, is committed (`cb464a1b`); B tasks 10 to 16 edit no file of the crate. B task 16 edits "Verify a change" step 3b: after this commit, the coordinator gives it the move log (design §11.3).

- C4: none (no moved file of the crate holds a file-relative path). The `#[path]` attributes in `build.rs`, `tests/shader_layout.rs`, `src/metal/tests/msl.rs` and `src/metal/pipelines.rs` stay (none of those files moves; design §3).
- C5 (by hand):
  - Crate-relative short forms: `build.rs:2` (`src/shaders.rs`), `src/shaders/mod.rs:132` and `src/vulkan/depth/mod.rs:33` (`src/pack/opaque.rs`), `tests/shader_layout.rs:564` (`src/instances.rs`) and `:702` (`src/vulkan/pipelines.rs`): each to its folder form.
  - `crates/framebind-gallery/src/tests/scene_set/metal.rs:33, 951` (`framebind-render`'s `src/metal/tests.rs`): to `src/metal/tests/mod.rs`.
  - `AGENTS.md` "Verify a change" step 3b: the short forms `src/testing/metal.rs`, `src/instances.rs`, `src/scene.rs` become `src/testing/metal/mod.rs`, `src/instances/mod.rs`, `src/scene/mod.rs` (the pass changes `crates/framebind-render/src/metal.rs`).
  - `scripts/compare.sh:775` (`report.rs` to `report/mod.rs`).
- The path pass changes `crates/framebind-host/src/zero_on_free.rs:49` and the docs.
- C7: `docs/public-api/framebind-render.txt`.
- C9 adds: the Apple clippy lines; the release heap test `CARGO_INCREMENTAL=0 cargo test -p framebind-render --release a_steady_frame_allocates_nothing` (`1 passed`); the Metal scene set (3b); `CARGO_INCREMENTAL=0 cargo test -p framebind-gallery -p framebind-host` (their comments changed); the Kotlin line; `scripts/build-android.sh debug`. The word tests (`words_are_unchanged`, in `src/shaders/tests.rs`, which does not move) pass inside `cargo test -p framebind-render`.
- [ ] **Step: Hand over to the coordinator** (C10).

### Task 10: `framebind-host` (size: M)

`<crate>` `crates/framebind-host`, `<package>` `framebind-host`, `<key>` `host`, `<count>` 18 (with `mapped_file/mmap.rs` and `page_lock.rs`, which have folders).

**Files:**
- Move: the 18 files of design §3, `crates/framebind-host`
- Modify: `crates/framebind-android/src/ime/tests/request_codes.rs:207` (by hand) and `:226` (path pass), `scripts/lab-energy-test.sh:834` (by hand), `android/host/src/test/java/dev/framebind/host/JniTwinsTest.kt:26, 27`, `RequestAndBackCodesTest.kt:10`, `plugin/PluginBridgeWakeTest.kt:26`, `android/host/src/test/resources/request-and-back-codes.txt:3` (path pass), `JniTwinsTest.kt:334`, `android/host/src/main/java/dev/framebind/host/HostActivity.kt:1067` (by hand), `plugin/PluginExecutors.kt:30, 54` (path pass), `AGENTS.md` (the `fuzz/` map row), `docs/host-contract.md`, `docs/reference/framebind-android.md`, `docs/architecture.md` (14 §14 rows) and what the path pass finds

**Beside:** after task 2; any slice B task. B task 9, which edited `handles.rs`, `host.rs`, `mapped_file.rs`, `mapped_file/mmap.rs` with its tests, `page_lock.rs` (adding `page_lock/posix.rs`), `panic_hook.rs` and `surface.rs`, is committed (`cb464a1b`); B tasks 10 to 16 edit no file of the crate.

- C4: none (no moved file of the crate holds a file-relative path).
- C5 (by hand):
  - `crates/framebind-android/src/ime/tests/request_codes.rs:207`: `"/../framebind-host/src/host.rs"` becomes `"/../framebind-host/src/host/mod.rs"`. Until it is fixed, `framebind-android`'s test build fails (design §7).
  - `scripts/lab-energy-test.sh:834`: both `crates/framebind-host/src/lab_property.rs` become `crates/framebind-host/src/lab_property/mod.rs`.
  - Short forms: `JniTwinsTest.kt:334` (`plugin_native.rs` to `plugin_native/mod.rs`), `HostActivity.kt:1067` (`host.rs` to `host/mod.rs`; `ime/request.rs` stays).
- The path pass changes `request_codes.rs:226`, `JniTwinsTest.kt:26, 27`, `RequestAndBackCodesTest.kt:10`, `PluginBridgeWakeTest.kt:26`, `request-and-back-codes.txt:3`, `PluginExecutors.kt:30, 54`, the `fuzz/` map row (`framebind-host/src/utf16.rs`) and the docs. `crates/framebind-host/src/panic_hook/tests.rs` does not move (`panic_hook.rs` becomes `panic_hook/mod.rs` beside it), and the pass leaves its sample strings alone.
- No public-API list.
- C8 also: `CARGO_INCREMENTAL=0 cargo test -p framebind-android -p framebind-apple` (`request_codes.rs` changed; `framebind-apple` builds on the host).
- C9 adds: the Apple clippy lines, the Kotlin line, `bash -n scripts/*.sh`, `shellcheck scripts/*.sh`, `scripts/lab-energy-test.sh`, `scripts/build-android.sh debug`.
- [ ] **Step: Hand over to the coordinator** (C10).

### Task 11: The final sweep and the lint (size: S)

**Files:**
- Modify: `Cargo.toml` (`[workspace.lints.clippy]`, two lines of their own), `AGENTS.md` (rule 84's last sentence, the "Coding guidelines" base paragraph), `docs/decisions.md` (D-PROC-17's Status line), `docs/status.md` (the entry closes), this plan ("Where the work stands", Execution notes), and the lines of the kept list

**Beside:** before slice B task 16 (the coordinator's ruling, 2026-12-07), so B's closing verify runs on the final layout; in a gap among B tasks 10 to 15 that the coordinator names; no slice B task edits a crate while it runs.

- [ ] **Step 1: No pair is left.** `for c in crates/* plugins/*/rust examples/*; do bash "$S/module-folders.sh" "$c" --dry-run; done | command grep -c '^moved .* -> '` prints 0, with no "outside src/" block. A pair that a slice B commit added after its crate moved is moved now, with the crate procedure, as a commit of its own.

- [ ] **Step 2: No old path is left.** For every old path in the move logs:
  ```sh
  sed -nE 's#^moved (crates/|plugins/|examples/)?([^ ]+) -> .*#\2#p' "$S"/*/move.log | LC_ALL=C sort -u >"$S/old-paths.txt"
  git ls-files --cached --others --exclude-standard | command grep -vE '^(docs/(plans|specs|brand)/|learning/|benchmarks/results/|scripts/fixtures/|vendor/)|^(docs/decisions\.md|CHANGELOG\.md)$|^crates/framebind-host/src/panic_hook/tests\.rs$|^scripts/check-doc-facts-test\.sh$' |
    xargs command grep -nF -f "$S/old-paths.txt" 2>/dev/null
  ```
  Each line it prints is fixed by line; the lines of every crate's `kept.txt` (`command cat "$S"/*/kept.txt`) are fixed the same way now that the other stream's change is committed, each after `git diff -U0 -- <file>`.

- [ ] **Step 3: The lint** (decided). `git diff -U0 -- Cargo.toml` first. In `Cargo.toml`, under `[workspace.lints.clippy]`, after `allow_attributes_without_reason = "warn"`, add these lines and touch no other line:
  ```toml
  # A module with children is a folder with `mod.rs` (AGENTS.md rule 84): a `name.rs` that declares
  # a child module is refused.
  self_named_module_files = "warn"
  ```
  The host clippy line, the NDK clippy line and the Apple clippy lines pass; the host clippy output shows `Checking` lines for the workspace crates (the changed lints re-check them). The recorded break (rule 65): the scratch crate of design §5, made again under `$S/lintprobe/` with its own `[lints.clippy] self_named_module_files = "warn"` (a `src/flat.rs` that declares `mod part;` beside `src/flat/part.rs`) and a scratch target, fails `cargo clippy -- -D warnings` with "`mod.rs` files are required, found `src/flat.rs`"; delete `$S/lintprobe/` after. Then `AGENTS.md` rule 84 gains the sentence of design §6 ("Clippy's `self_named_module_files` lint ... does not reach `fuzz/` ..."), and the "Coding guidelines" base paragraph's "plus `clippy::allow_attributes_without_reason` from `[workspace.lints]`" becomes "plus `clippy::allow_attributes_without_reason` and `clippy::self_named_module_files` (rule 84) from `[workspace.lints]`".

- [ ] **Step 4: The whole "Verify a change"**, steps 1 to 12 with 3a, 3b and 7a (the `cargo fmt` of step 1 as `--check`), with the Apple clippy lines and both twin lines.

- [ ] **Step 5: The `cfg(fuzzing)` check**, in a scratch target deleted after: `RUSTFLAGS="--cfg fuzzing" CARGO_TARGET_DIR="$S/fuzz-target" CARGO_INCREMENTAL=0 cargo check -p framebind-text -p framebind-android`, then `rm -rf "$S/fuzz-target"`.

- [ ] **Step 6: Records.** `docs/decisions.md` D-PROC-17's Status line becomes "In force; every framework crate moved by <date>; clippy's `self_named_module_files` in `[workspace.lints]` checks it." `docs/status.md`'s entry moves to "Finished". Delete `$S/*/index`, the logs and the five scripts once the coordinator has the commits.

- [ ] **Step 7: Hand over to the coordinator**: the changed files (the root `Cargo.toml` by hunk).

## Notes for the coordinator

1. **Decided (2026-12-07), no stop left:** every path update of design §4.8 and §4.11; the lint in task 11; the panic line in task 2.
2. **The order.** B task 9 is committed (`cb464a1b`), so tasks 1 and 2 may start now; every move comes after task 2 (each move turns panic lines of the crate into `mod.rs` lines); task 11 comes before B task 16 (ruled 2026-12-07).
3. **The hand-over to slice B** (design §11.3). Each crate task hands over its move log (`moved <old> -> <new>`). Pass it to every slice B task that starts after that move, B task 16 included (it edits "Verify a change" step 3b, which names `src/metal.rs`, `src/testing/metal.rs`, `src/instances.rs`, `src/scene.rs`), and update slice B's plan text at those points: it names `scroll/view.rs` and `scroll/tests.rs` (B task 14) and the "no new `mod.rs` (rules 81, 84)" rule in its Global Constraints. B task 13 already wrote `scroll_input/mod.rs`.
4. **The kept list.** Every line `path-pass.sh` keeps because both streams changed it is in a crate's `kept.txt`; collect them for task 11 step 2.
5. **The gaps.** Task 8 must not overlap B task 14; task 11 runs before B task 16 starts. The coordinator names each gap.
6. **The review and the shared index** (C10) are the coordinator's steps: a scratch index under `$S` for the review and the commit, then `git reset -q --` on the committed paths only, which re-syncs the shared index to HEAD for them and touches nothing else (seen in a scratch repository: the reverse renames cleared, the other session's uncommitted change and untracked file kept).
7. **Living docs** (ruled 2026-12-07): `docs/status.md` and `docs/roadmap.md` take the new paths, dated lines included, as `path-pass.sh` does; only true records keep old paths (design §4.7).
8. **The counts at `cb464a1b`** (design §1, §3): 95 of the 175 tracked folders below `crates/*/src/` hold only their tests (`tests.rs`, with or without `tests/`), and 87 hold `tests.rs` alone; 167 files move; 10 `mod.rs` files are tracked today and 177 after the moves; `scripts/check-doc-facts.sh` reads 151 rows.
9. **D-PROC-17's wording** stays as design §6 gives it (ruled 2026-12-07).

Nothing is left open.

## Execution notes

- **Task 1 (2026-12-07).** The five scripts in the scratchpad are byte-identical to the plan's fenced blocks (extracted and compared with `cmp`), and each passes `bash -n` and `shellcheck`; none was run on the tree. The count of step 3 is 167. `AGENTS.md`: rule 84, rule 18's test-module sentence and guideline 60 take the text of design section 6. `docs/decisions.md`: D-PROC-17 (with the anchor `d-proc-17` above it, as the entries before it have) and the dated "Changed 2026-12-07" line under D-PROC-15. `docs/architecture.md`: the "Add a widget" row. `docs/README.md`: the specs line and the plans row. `docs/status.md`: the "Module folders (2026-12-07)" entry before "The native comparison". The other session's uncommitted lines in `AGENTS.md`, `docs/README.md` and `docs/status.md` (slice B task 10, `docs/component-kits.md`) were left as they were, and the edits were made by exact text, not by line number. `scripts/check-doc-facts.sh`: `check-doc-facts: 151 rows, 192 constants agree`, exit 0; `scripts/check-size.sh` exit 0.
- **Task 2 (2026-12-07).** `panic_line` reads the last two path pieces (split at `/` and `\`): for a `mod.rs` file with a non-empty folder piece before it, it writes `panic_at=<folder>/mod.rs:<line>`, the folder cut to fit (69 bytes at most); every other name is written as before. The new helper `folder_and_name` allocates nothing. Tests seen failing first: `a_mod_file_keeps_its_folder`, `a_windows_mod_file_keeps_its_folder`, `a_long_folder_is_cut_to_fit` and `a_mod_file_line_allocates_nothing` (its length assertion, as it prints the plain name; the brief named three of the four). The recorded break (rule 65): `folder_and_name` returning no folder for every name made the same four tests fail; it was undone at once and the file compared equal to the fixed one. `crates/framebind-apple/src/log/tests.rs:54` now expects `panic_at=ffi/mod.rs:42`. The docs name the folder rule in `docs/host-contract.md`, `docs/reference/framebind-android.md`, `docs/architecture.md` and the crate doc; `docs/decisions.md` has the dated line under D-SEC-16. Fix round 1 (2026-12-07): `a_long_folder_is_cut_to_fit` now uses `u32::MAX` and asserts the full length; the new tests `a_folder_cut_never_splits_a_character` (2- and 4-byte characters) and `an_empty_folder_gives_the_bare_name` each fail when their guard is removed (the `"/".len()` term, a raw byte cut, and the empty-folder filter were each dropped in turn and the matching test failed; each was undone). `CHANGELOG.md` has a top entry for the change of text (its line for the hook's first version keeps its record wording); `docs/security.md` and `docs/reference/framebind-android.md:429` name the folder rule; D-PROC-17's count reads "the ten in the crates"; `a_null_callback_keeps_the_earlier_sink` reads the process sink through `test_support::process_sink_address`, which takes the same lock as `with_process_sink`; the anchors `d-proc-15` and `d-proc-16` sit above their own entries, and D-OSS-16 has `d-oss-16`.
- **Task 3a, `plugins/live-update/rust` (2026-12-08).** The dry run and the move both printed `moved: 2` (`src/registry.rs` and `src/tests.rs`, as planned), with no file-relative path in either file (C4: none) and no hand edit of C5. The test list is 145 lines (143 unit tests and 2 doc tests) before and after, and the `lists.sed` diff is empty; `cargo test -p framebind-plugin-live-update` passes (143 and 2). No public-API list. The path pass changed no file and kept no line (`kept.txt` is empty); it listed two untracked docs it does not pass (`benchmarks/apple-swiftui/README.md`, `docs/component-kits.md`, neither names this crate's files) and 24 short-form candidates. One is rewritten: `docs/guides/writing-a-plugin.md:30`, `registry.rs` to `registry/mod.rs` (the crate's own file). The rest stay: `src/tests.rs` of `plugins/demo/rust`, `framebind-gallery` and the other crates (`docs/guides/testing.md`, `writing-a-plugin.md:566`, which describes the demo plugin's tests), other crates' `tests.rs` in comments, and `AGENTS.md`, `docs/host-contract.md` and `docs/status.md` sentences that name no file of this crate. Dated records (`docs/plans/2026-12-03-live-updates-plugin.md`, `docs/specs/2026-12-03-live-updates-plugin.md`) stay. The review prints "identical: 2; with non-rename lines: 0". Checks (all as printed `Finished` or exit 0): `cargo fmt --check`, the host clippy line, the NDK clippy line, both function-limit lines, the docs line, `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh`, `scripts/check-size.sh` (exit 0, no entry for this crate).
- **Task 3b, `examples/widget-pack` (2026-12-08).** The dry run and the move both printed `moved: 1` (`src/tests.rs`, as planned). C4: `src/tests/mod.rs:25`, `include_bytes!("../tests/fixtures/MPLUS1p-Latin.ttf")` gains one `../`. C5 by hand: `docs/guides/testing.md:40`, `src/tests.rs` to `src/tests/mod.rs` (the short form). The path pass changed `crates/framebind-widgets/src/tests/builtins.rs:31` and `src/tests/form.rs:71` (comments), `docs/guides/writing-a-plugin.md` (two lines), `docs/guides/testing.md` (one more line, the "Dark, font scale, bold" row at line 93) and `docs/architecture.md` (the "Add a custom-drawn widget" row, which names the moved file); it kept no line (`kept.txt` is empty) and listed the same two untracked docs as 3a, which do not name this crate's files. The 15 short-form candidates all name other crates' `tests.rs` files or sentences with no file of this crate (`plugins/demo/rust`, `framebind-gallery`, `framebind-core`, `framebind-widgets`, `framebind-android`), so none is rewritten. The test list is 33 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-widget-pack-example` passes (33; 0 doc tests), and `cargo test -p framebind-widgets` passes after its two comment changes. No public-API list. The review prints "identical: 0; with non-rename lines: 1" (the one include line, a file-relative path). Checks: `cargo fmt --check` (exit 0), the host and NDK clippy lines, both function-limit lines and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0).
- **Task 4, `framebind-gallery` (2026-12-08).** The dry run and the move both printed `moved: 10`, as planned (`lab.rs`, `plugins.rs`, `plugins/live_update.rs`, `plugins/live_update/stepper.rs`, `scene_set.rs`, `tests.rs`, `tests/lab_page.rs`, `tests/scene_set.rs`, `tests/scene_set/golden.rs`, `tests/scene_set/opaque.rs`). C4: `src/tests/mod.rs` lines 24, 27, 30 and 31, each `include_bytes!` or `include_str!` path gains one `../` (the four files exist at the new paths). C5 by hand: `scripts/lab-energy-test.sh:988` (`plugins/live_update.rs` to `plugins/live_update/mod.rs`); the short forms `LiveUpdateScreen.kt:31` and `LiveUpdateModelTest.kt:11` (`live_update.rs`), `plugins/live-update/rust/src/lib.rs:99` (`stepper/mod.rs`), `scripts/battery-ab-device.sh:100` (`lab/mod.rs`) and `docs/guides/testing.md:39` (`src/tests/mod.rs`). Two more short forms found in the candidate list and rewritten: `docs/architecture.md:792` and `docs/guides/testing.md:270`, the gallery's `tests/scene_set/opaque.rs` to `tests/scene_set/opaque/mod.rs`. The path pass changed `benchmarks/android-compose/README.md`, `LiveUpdateModel.kt:8`, `crates/framebind-render/src/frame/tests.rs:9` (a message), `docs/architecture.md` (the `gallery-steps` row, the `plugins/mod.rs` step, the `RING_BYTES` row and the `MAX_QUEUED_COMMANDS` row), `docs/guides/building-an-app.md` (two lines), `docs/guides/testing.md` (five lines), `docs/guides/writing-a-plugin.md` (one line), `docs/reference/framebind-text.md` and `docs/status.md` (two lines of its own); it kept no line (`kept.txt` is empty) and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). Of the other 17 short-form candidates, the ones that name `tests.rs` or `opaque.rs` of another crate (`framebind-core`, `framebind-widgets`, `framebind-render`, `plugins/demo/rust`, `framebind-android`, `framebind-gallery-android/Cargo.toml:21`, whose `src/tests.rs` is that crate's own file) stay. `docs/decisions.md` and `learning/` hold records the pass leaves alone and name the old `scene_set/golden.rs` and `opaque.rs` paths; they go into the final sweep. The test list is 279 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-gallery` passes (277 passed, 2 ignored). The review prints "identical: 9; with non-rename lines: 1" (the four include lines of `src/tests/mod.rs`, a file-relative path each). Checks: `cargo fmt --check` (exit 0), the host and NDK clippy lines, both function-limit lines and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0, report identical to the one before), `bash -n scripts/*.sh` and `shellcheck scripts/*.sh` (exit 0), `scripts/lab-energy-test.sh` (all cases passed), the Metal scene set `every_frame_stays_within_the_metal_bound` (1 passed, 31.6 s), `cargo test -p framebind-render` (1059 passed, 5 ignored, and the other binaries), and the Compose twin line (`BUILD SUCCESSFUL`, with `ANDROID_HOME` set to `$HOME/Library/Android/sdk`).
- **Task 5, `framebind-text` (2026-12-08).** The dry run and the move both printed `moved: 17`, as planned. C4: none (no moved file holds a file-relative path). C5 by hand: none listed; the short forms below were decided from the path pass's candidate list. The path pass changed `android/host/src/test/java/dev/framebind/host/JniTwinsTest.kt:30` (`crates/framebind-text/src/edit/mod.rs`), `docs/architecture.md`, `docs/flutter-parity.md` (two rows), `docs/host-contract.md` (the `framebind-text API` paragraph and two lines), `docs/parity-triage.md`, `docs/reference/framebind-text.md` and `docs/status.md`; it kept no line (`kept.txt` is empty) and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). Short forms rewritten to the folder form because they mean this crate's files: `docs/architecture.md` lines 258 to 292 (the framebind-text section, 22 names), the five "Public enums" rows at 767 to 771 (`AtlasKey`, `AtlasUpload`, `Motion`, `TextError`, `IconProblem`) and `edit.rs` in the row at 810; `crates/framebind-text/src/fuzz_entry.rs:45` (`layout.rs`) and `crates/framebind-text/src/weight/mod.rs:8` (`shape.rs`, `layout.rs`, a comment in a moved file). Short forms that stay: `docs/architecture.md:785` (`font.rs` of `framebind-test`), `:794` (the Metal renderer's `layout.rs` and `atlas.rs`), `crates/framebind-test/fonts/README.md:4` (`src/font.rs` of `framebind-test`), and the dated records `docs/roadmap.md:1356` (`icon.rs`, `layout.rs`) and `docs/status.md:335` (`shape.rs`, `wrap.rs`); the two records go into the final sweep. `crates/framebind-host/src/panic_hook/tests.rs:72, 112, 145` stay (sample strings). The public-API list is regenerated: both `diff`s of C7 print nothing (the `#` lines are equal, and the other lines equal HEAD's after `lists.sed`). The test list is 290 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-text` passes (278 passed and 3 ignored, then 1, 6 and 2). The review prints "identical: 16; with non-rename lines: 1" (`weight/mod.rs:8`, a comment that names moved files). Checks: `cargo fmt --check` (exit 0), the host and NDK clippy lines, both function-limit lines and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0; its report differs from the one before only in the path `crates/framebind-text/src/wrap/mod.rs`), and the Kotlin line (`BUILD SUCCESSFUL`; `JniTwinsTest` ran fresh, 16 tests, 0 failures).
- **Task 6, `framebind-android` (2026-12-08).** The dry run and the move both printed `moved: 9`, as planned (`accessibility.rs`, `host.rs`, `host/tests.rs`, `ime.rs`, `ime/tests.rs`, `plugin_handles.rs`, `statistics.rs`, `system_fonts.rs`, `test_support.rs`). C4: `src/test_support/mod.rs:10`, the `website/public/pdf-fonts` include gains one `../`. C5 by hand (approved): `benchmarks/android-views/app/build.gradle.kts:68` (`src/ime/mod.rs`); `FieldsSourceTest.kt:9, 140, 143` (`ime/mod.rs`); `FooterTest.kt:6` and `FooterText.kt:7` of the Compose twin (`host/mod.rs`); `JniTwinsTest.kt:298` (the error text); `RustBridge.kt:343` (`plugin_handles/mod.rs`); `docs/guides/testing.md:42` ("a `tests.rs` in each module's folder", `src/host/tests/mod.rs`, `src/test_support/mod.rs`). The path pass changed `JniTwinsTest.kt:22, 24`, `FieldsSourceTest.kt:18, 170`, `FieldsModel.kt:237`, `AGENTS.md` (guideline 48), `docs/component-contract.md`, `docs/host-contract.md`, `docs/parity-completion.md`, `docs/reference/framebind-text.md` and `docs/architecture.md`; it kept no line (`kept.txt` is empty) and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). Short forms rewritten to the folder form because they mean this crate's files: `HostActivity.kt:1067` (`host.rs`), `benchmarks/android-views/.../FooterText.kt:8` (`host.rs`), `docs/architecture.md` lines 56, 295, 492, 797 and 807 (the Android wrapper's `host.rs`, `ime.rs`, `accessibility.rs`) and the crate's file table at 525 to 533, `docs/host-contract.md` lines 48, 100, 143, 177, 178, 226, 330, 343, 360 to 363, 391, 403 and 518, `docs/guides/testing.md:149` and `docs/reference/framebind-android.md:142` (`test_support.rs`), and `docs/status.md:341` (`plugin_handles.rs`, a dated line of a living doc). Short forms that stay because they name another crate's file: `framebind-host`'s `host.rs` and `statistics.rs` (`docs/architecture.md` lines 539 and 551, `crates/framebind-host/src/host.rs:80`, `crates/framebind-apple/src/lib.rs:55`), `framebind-apple`'s `host.rs` (`AGENTS.md:114`, `docs/architecture.md:795`), `framebind-core`'s `accessibility.rs` (`docs/architecture.md` lines 416, 426, 801), `framebind-test`'s `accessibility.rs` (`:785`), the example name in `AGENTS.md:243`, the test file `host/tests/accessibility.rs` and `accessibility/tests.rs` in `docs/host-contract.md:391`, `docs/status.md:298` (`tests/accessibility.rs` of `framebind-widgets`), and the other crates' `tests.rs` and `test_support.rs` in `docs/guides/testing.md` lines 32, 37, 38, 41 and 43. `scripts/check-doc-facts-test.sh` is not changed (its `framebind-android/src/ime.rs` at lines 122, 142 and 322 name the fixture tree). Two dated lines of living docs name `framebind-text` paths that task 5 moved and are not this crate's: `docs/roadmap.md:1356` and `docs/status.md:335`; they are left for the final sweep. The test list is 191 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-android` passes (183, 1 and 7). The review prints "identical: 8; with non-rename lines: 1" (the include line of `test_support/mod.rs`). Checks: `cargo fmt --check` (exit 0), the host and NDK clippy lines, both function-limit lines and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0, report identical to the one before), the Kotlin line (`BUILD SUCCESSFUL`; `JniTwinsTest` 16 tests, 0 failures), the platform-views twin line (`BUILD SUCCESSFUL`; `FieldsSourceTest` 7 and `FooterTest` 3, 0 failures), the Compose twin line (`BUILD SUCCESSFUL`) and `scripts/build-android.sh debug` (`BUILD SUCCESSFUL`, the gallery APK written).
- **Task 7, `framebind-core` (2026-12-08).** The dry run and the move both printed `moved: 37`, as planned, and `git status` of the crate was clean. C4: the six `include_bytes!` lines gain one `../` (`src/tests/mod.rs:17`, and `src/{accessibility,focus_handle,plugin,text_input,ui_channel}/tests/mod.rs`). `cargo fmt --check` refuses the five lines that reach 101 columns (`accessibility`, `focus_handle`, `plugin`, `text_input` and `ui_channel` tests): each is wrapped after `=` as rustfmt prints it (no `cargo fmt` run), which is a reformat of those five lines only. C5 by hand: `crates/framebind-android/src/ime/tests/kotlin_twins.rs:42` (`text_input/mod.rs`), `ListenClaim.kt:22` (`bridge/mod.rs`), `FieldsModel.kt:40, 43, 46` (`text_input/mod.rs`; line 40 is wrapped onto three lines of KDoc to stay within 100 columns), `docs/guides/testing.md:37` ("a `tests.rs` in each module's folder", and the folder form of `src/tests`, `src/text_input/tests`, `src/plugin/tests`, `src/focus_handle/tests` and `src/ui_channel/tests`), `docs/architecture.md:110` (the `reactive/` list). The path pass changed `kotlin_twins.rs:402`, `JniTwinsTest.kt:29`, `PluginExecutors.kt:186`, `docs/architecture.md`, `docs/guides/testing.md`, `docs/host-contract.md`, `docs/reference/framebind-core.md`, `docs/reference/framebind-render.md`, `docs/roadmap.md` and `docs/status.md`; it kept no line (`kept.txt` is empty) and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). Short forms rewritten to the folder form because they mean this crate's files: `docs/architecture.md` (the `reactive/` list and the core sections at lines 72 to 166, 184, 221, 253, 271, 297, 374 to 426, 461 to 467, 572, 797 to 811, the 22 "Public enums" rows of `framebind-core` at 725 to 752, and `text_input/tests` at 803), `docs/guides/testing.md` lines 32 (with a note that `framebind-core` has `src/tests/mod.rs`; the other crates there keep `src/tests.rs`) and 217, `docs/host-contract.md` lines 81, 174 and 528, `docs/reference/framebind-core.md:501` (`view.rs`), and the Kotlin comments `Curves.kt:7`, `Spring.kt:10` and `SpringRun.kt:7` of the platform-views twin (`animation.rs`; the three comments are re-wrapped by a few words to stay within 100 columns). Dated lines of the living docs, rewritten as the coordinator ruled: `docs/status.md` lines 333 to 335 (`element.rs`, `text_input.rs`, and the `framebind-text` paths `shape.rs` and `wrap.rs` that task 5 left) and `docs/roadmap.md:1356` (core's `app.rs` and `editable.rs`, and the `framebind-text` paths `icon.rs`, `layout.rs` and `font.rs`). Short forms that stay because they name another crate's file or a generic example: `framebind-layout`'s `style.rs` (`docs/architecture.md:228` and rows 753 to 758), `framebind-host`'s `testing.rs` (556, 557), `framebind-test`'s `app.rs` and `accessibility.rs` (785) and its `src/accessibility/tests.rs` (`docs/guides/testing.md:36`), the Metal renderer's `layout.rs`, `atlas.rs` and `warnings.rs` (794, `docs/reference/framebind-render.md:1055`), `framebind-android`'s `accessibility/tests.rs` (`docs/host-contract.md` lines 343 and 404), `framebind-widgets`' and `plugins/demo/rust`'s `tests.rs`, `AGENTS.md` lines 129 and 243, `crates/framebind-android/src/lib.rs:19` (`jni_exports/fling.rs`), `crates/framebind-host/src/lib.rs:14`, the `panic_at=` sample strings in `crates/framebind-host/src/panic_hook/tests.rs` (no core file quotes one), and `scripts/check-doc-facts-test.sh` (its `framebind-core/src/app.rs` at lines 60, 72, 152, 258, 264 and 321 name the fixture tree). The public-API list is regenerated: both `diff`s of C7 print nothing. The test list is 876 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-core` passes (852, 14, 5 and 5) and `cargo test -p framebind-android` passes (183, 1 and 7). The review prints "identical: 31; with non-rename lines: 6" (the six include lines). Checks: `cargo fmt --check` (exit 0), the host and NDK clippy lines, both function-limit lines and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0; its report differs from the one before only in the paths of `app/mod.rs`, `reactive/runtime/mod.rs` and `animation/mod.rs`), the Kotlin line (`BUILD SUCCESSFUL`; `JniTwinsTest` 16 tests, 0 failures) and the platform-views twin line (`BUILD SUCCESSFUL`; `FieldsSourceTest` 7 tests, 0 failures).
- **Task 9, `framebind-render` (2026-12-08).** The dry run and the move both printed `moved: 55`, as planned, and `git status` of the crate was clean (core's uncommitted move was in the working tree, so the pass saw its lines as other lines and kept none of them: `kept.txt` is empty). C4: none. C5 by hand: `build.rs:2` (`src/shaders/mod.rs`), `src/shaders/mod.rs:132` and `src/vulkan/depth/mod.rs:33` (`src/pack/opaque/mod.rs`), `tests/shader_layout.rs:564` (`src/instances/mod.rs`) and `:702` (`src/vulkan/pipelines/mod.rs`), `crates/framebind-gallery/src/tests/scene_set/metal.rs:33, 951` (`src/metal/tests/mod.rs`), `scripts/compare.sh:775` (`report/mod.rs`) and `AGENTS.md` step 3b (`src/testing/metal/mod.rs`, `src/instances/mod.rs`, `src/scene/mod.rs`). The path pass changed `AGENTS.md` (`src/metal/mod.rs`), `crates/framebind-host/src/zero_on_free.rs:49`, `docs/architecture.md`, `docs/guides/testing.md`, `docs/host-contract.md`, `docs/reference/framebind-android.md` and `docs/status.md`, and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). The directory-qualified short forms (`vulkan/flow.rs`, `pack/opaque.rs`, `lab/depth.rs`, `pipelines/groups.rs`, `src/metal/tests.rs` and the like) were rewritten from the move log to the folder form in the render sources, `docs/architecture.md`, `docs/reference/framebind-render.md`, `docs/host-contract.md:127, 381`, `docs/guides/testing.md:429, 431` and `docs/status.md:184, 294`. Bare names that mean this crate's root files were rewritten where the context is the render crate (`pack.rs`, `cost.rs`, `clip.rs`, `lines.rs`, `identity.rs`, `instances.rs`, `draw_plan.rs`, `upload_plan.rs`, `staging.rs`, `purge.rs`, `backend.rs`, `renderer_config.rs`, `scene.rs`, `shaders.rs`, `frame.rs` at the crate root and `metal/flow.rs`), in `docs/architecture.md` (the render sections at 311 to 356, 631, 632, 663, the 8 "Public enums" rows of `framebind-render` at 759 to 766, and 787 to 794), `docs/reference/framebind-render.md` (435, 1032, 1042, 1055, 1175), `docs/host-contract.md:516`, `docs/status.md:192`, the comments of the render sources, `crates/framebind-apple/src/lib.rs:49` and `crates/framebind-core/tests/surface/mod.rs:26`, and the assertion message in `crates/framebind-render/src/instances/tests.rs:192`. Short forms that stay because they name a file that does not move: the crate root `pipelines.rs` (the layout tables; `docs/architecture.md:319, 793`, `metal/layout.rs:40`), `vulkan/frame.rs` (`src/draw_plan/mod.rs:4`, `src/vulkan/partial/mod.rs:13`, `docs/architecture.md:337`), `testing/reference/shaders.rs` (`testing/reference/tests/clamp.rs:172`, `position.rs:28`), the `metal/` files `backend.rs`, `device.rs`, `pipelines.rs`, `atlas.rs`, `staging.rs` (`docs/architecture.md:794`), `framebind-host`'s `testing.rs`, `purge.rs` and `host.rs` (`docs/architecture.md:556, 557`, `docs/host-contract.md:391`), the data file `crates/framebind-render/src/testing/reference/tests/seeds.txt:11, 12` ("fixed in scene.rs", a dated note in a file a test reads), `AGENTS.md:129`, and the `tests.rs` of other crates. The public-API list is regenerated: both `diff`s of C7 print nothing. The test list is 1,095 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-render` passes (1,059 with 5 ignored, then 6, 22, 2 and 1). The review prints "identical: 41; with non-rename lines: 14" (the 14 files are comments that name moved files). Checks: `cargo fmt --check -p` for render, host, core, text, android and gallery (exit 0), the release heap test (`1 passed`), the Metal scene set (`every_frame_stays_within_the_metal_bound`, 1 passed), `cargo test -p framebind-gallery -p framebind-host` (277 and 310 passed; one earlier run failed once in the `framebind-host` library, and three reruns of the host tests, alone and with the gallery, passed), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0, report identical to the one before), the function-limit lines (host and NDK, `Finished`), the docs line (`Finished`), the Kotlin line (`BUILD SUCCESSFUL`, `JniTwinsTest` 16 tests, 0 failures) and `scripts/build-android.sh debug` (`BUILD SUCCESSFUL`, the gallery APK written). The workspace-wide clippy lines and the whole-workspace `cargo fmt --check` fail on slice B task 14's uncommitted work in `framebind-widgets` (`scroll/physics.rs:366` `neg_cmp_op_on_partial_ord`, an unused `release` and a complex type in `scroll/tests/wheel.rs`, and formatting in `scroll/tests.rs` and `scroll/tests/wheel.rs`), which is not part of this move; so the host, NDK and Apple clippy lines ran as `cargo clippy --no-deps -p framebind-render -p framebind-host ...` (host and NDK also for core, text and android; Apple for `aarch64-apple-ios-macabi` and `aarch64-apple-ios`) with `--all-targets -- -D warnings`, each `Finished`. The Apple lines did not include `framebind-apple` and `framebind-gallery-apple`, which task 14 is editing.
- **Task 8a, `framebind-widgets` (2026-12-08).** The dry run and the move both printed `moved: 17`, as planned, with `scroll.rs`, `scroll/tests.rs` and `scroll/view.rs` (slice B task 14's files) among them; `git status` of the crate was clean and `scroll/decay.rs`, `scroll/tests/decay.rs` and `scroll/tests/wheel.rs` stay files. C4: the four `include_bytes!` lines gain one `../` (`src/tests/mod.rs:24`, `scroll/tests/mod.rs:20`, `swipe/tests/mod.rs:17`, `scroll/view/tests/mod.rs:23`); two of them (`scroll/tests` and `swipe/tests`) reach 101 columns and are wrapped after `=` as rustfmt prints it (no `cargo fmt` run), the same one-line reformat as in task 7. C5 by hand: `src/icons/tests.rs` (`include_str!("mod.rs")` for the generated file, and its line 1, 118, 127 and the two messages at 153 and 161 name `icons/mod.rs`; the test name `icons_rs_is_up_to_date` stays), `crates/framebind-widgets/assets/lucide/README.md:3, 43`, `SwipeRow.kt:31`, the Compose twin's `ListModelTest.kt:47`, `ListScreen.kt:82`, `ListModel.kt:19` (`swipe/mod.rs`) and `PushLookTest.kt:9` (`navigator/mod.rs`). `bun scripts/gen-icons.ts` then wrote `src/icons/mod.rs`: it differs from the old `icons.rs` in the `// gen-icons inputs: fnv1a64` line only (`1f144f225227cc3b` to `fbd1d2320d23a6ce`, as the script's bytes are among the inputs), and `icons_rs_is_up_to_date` passes. The path pass changed `.gitattributes:4`, `scripts/check-size.sh:47`, `scripts/gen-icons.ts` (lines 1, 21, 335), `AGENTS.md` (the icons trap), `README.md`, `docs/guides/testing.md:249`, `docs/component-contract.md`, `docs/flutter-parity.md`, `docs/reference/framebind-text.md`, `docs/architecture.md`, `docs/host-contract.md`, `docs/status.md`, `FieldBox.kt`, `SwipeDecision.kt`, `SwipeDecisionTest.kt`, `PushLook.kt`, `IslandModel.kt` and `crates/framebind-gallery/src/tests/scene_set/island.rs:15`; it kept no line (`kept.txt` is empty) and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). Short forms rewritten to the folder form because they mean this crate's files: `FieldBox.kt:152` and `FieldsPage.kt:332` (`field.rs`), `crates/framebind-gallery/src/tests/scene_set/dim_gate.rs:17` (`navigator.rs`), `benchmarks/android-compose/README.md:66, 70` and `benchmarks/android-flutter/README.md:15, 58` (`swipe.rs`, `navigator.rs`, `dialog.rs`), the comments `scroll/mod.rs:23`, `scroll/physics.rs:426`, `scroll/tests/settle.rs:2`, `scroll/view/tests/settle.rs:2`, `swipe/tests/settle.rs:1`, `scroll/view/tests/mod.rs:432` and `theme.rs:2`, `docs/reference/framebind-widgets.md:40` and `docs/reference/framebind-core.md:1289`, `docs/architecture.md` lines 773, 774 and 783, `docs/guides/testing.md:38`, `docs/host-contract.md:528` (`field.rs`) and `docs/status.md` lines 124, 198, 300, 332 and 337. Short forms that stay: the gallery's `fields.rs` and `list.rs` (`benchmarks/README.md:20`, `EchoLine.kt:5`, `FieldsModel.kt`, `FieldsSourceTest.kt`, `ListModel.kt:3` of both twins, `docs/parity-completion.md:343`), `AGENTS.md:129`, the other crates' `tests.rs`, and `docs/host-contract.md:528`'s stale `field_menu.rs`. The public-API list is regenerated: both `diff`s of C7 print nothing. The test list is 638 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-widgets` passes (625, 6, 2, 3 and 2). The review prints "identical: 11; with non-rename lines: 6" (the four include lines, the `tests/mod.rs` comment of `scroll/mod.rs` and the hash line of `icons/mod.rs`). Checks: `cargo fmt --check` (exit 0), the workspace host clippy line, the NDK line, both function-limit lines, the Apple lines for both targets (`framebind-render`, `-host`, `-apple`, `-gallery-apple`) and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0, report identical to the one before), `bash -n scripts/*.sh` and `shellcheck scripts/*.sh` (exit 0), `scripts/check-size-test.sh` (95 checks passed), and the platform-views and Compose twin lines (`BUILD SUCCESSFUL`).
- **Task 8b, `framebind-test` (2026-12-08).** The dry run and the move both printed `moved: 1` (`src/accessibility.rs`), as planned; `git status` of the crate and of `docs/public-api/framebind-test.txt` was clean, and `tests/harness/scroll.rs` (slice B task 14's file in an integration test's folder) stays as it is. C4 and C5: none. The path pass changed no file, kept no line (`kept.txt` is empty) and listed `docs/component-kits.md` (no file of this crate). `docs/architecture.md:785` ("Change the test harness") names `accessibility.rs` for the finders: rewritten to `accessibility/mod.rs`; `src/accessibility/tests.rs` there and in `docs/guides/testing.md:36` stays (a file in the folder), and `AGENTS.md:243` and `docs/host-contract.md:391` name other files or an example. The public-API list is regenerated: both `diff`s of C7 print nothing. The test list is 105 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-test` passes (3, 2, 66, 15, 3, 6, 4, 4 and 2) and `cargo test -p framebind-gallery-android` passes (11). The review prints "identical: 1; with non-rename lines: 0". Checks: the `cargo fmt --check`, workspace host clippy, NDK, function-limit, Apple and docs lines (exit 0 or `Finished`), `scripts/check-doc-facts.sh` and its test, and `scripts/check-size.sh` (exit 0, report identical).
- **Task 10, `framebind-host` (2026-12-08).** The dry run and the move both printed `moved: 18`, as planned (`app_config.rs`, `handles.rs`, `host.rs`, `host/tests.rs`, `lab_property.rs`, `mapped_file.rs`, `mapped_file/mmap.rs`, `page_lock.rs`, `panic_hook.rs`, `plugin_native.rs`, `plugin_native/tests.rs`, `render_thread.rs`, `render_thread/tests.rs`, `statistics.rs`, `surface.rs`, `thread_name.rs`, `utf16.rs`, `zero_on_free.rs`), and `git status` of the crate was clean. C4: none (no moved file holds a file-relative path). C5 by hand: `crates/framebind-android/src/ime/tests/request_codes.rs:207` (`framebind-host/src/host/mod.rs`), `scripts/lab-energy-test.sh:834` (both `lab_property/mod.rs`) and `JniTwinsTest.kt:334` (`plugin_native/mod.rs`); `HostActivity.kt:1067` names `framebind-android`'s `host/mod.rs` (task 6 wrote it), so it needs no change. The path pass changed `AGENTS.md` (the `fuzz/` row), `PluginExecutors.kt:30, 54`, `JniTwinsTest.kt:26, 27`, `RequestAndBackCodesTest.kt:10`, `PluginBridgeWakeTest.kt:26`, `request-and-back-codes.txt:3`, `request_codes.rs:226`, `docs/architecture.md`, `docs/host-contract.md` and `docs/reference/framebind-android.md`; it kept no line (`kept.txt` is empty) and listed one untracked doc it does not pass (`docs/component-kits.md`, which names no file of this crate). Short forms rewritten to the folder form because they mean this crate's files: `crates/framebind-host/src/lib.rs:12 to 15` (the four file names, the comment re-wrapped to stay within 100 columns), `crates/framebind-apple/src/lib.rs:57` (`DENSITY_RANGE` in `host/mod.rs`), `README.md:35` (`mapped_file/mod.rs`), `docs/architecture.md` lines 263 (`mapped_file/mmap/mod.rs`), 396 (`render_thread/tests/mod.rs`, twice), 805 (`plugin_native/tests/mod.rs`) and the crate's file table at 539 to 556 (the first column of the 14 moved files' rows takes the folder form, and so does `app_config/mod.rs` inside the `lab_property` row; `host/event_time.rs`, `host/touch_input.rs`, `host/background.rs`, `host/init.rs` and `page_lock/posix.rs` stay), `docs/host-contract.md` lines 287 (`mapped_file/mmap/mod.rs`), 391, 395, 398 and 406 (`render_thread/tests/mod.rs`, `plugin_native/tests/mod.rs`), `docs/reference/framebind-android.md:128` (`mapped_file/mmap/mod.rs`) and `docs/status.md:215` (`render_thread/mod.rs`, a dated line of a living doc). Two lines named `framebind-android/src/plugin_native/tests.rs`, a path that has no file at HEAD (the tests live in `framebind-host`): `docs/host-contract.md:406` and `docs/guides/testing.md:217` now name `framebind-host/src/plugin_native/tests/mod.rs`, where the named tests are. Short forms that stay: `framebind-apple`'s `host.rs` (`AGENTS.md:114`, `docs/architecture.md:795`, `crates/framebind-host/src/host/mod.rs:80`), `framebind-android`'s `page_lock.rs`, `panic_hook.rs` (`docs/architecture.md:530, 531`, `crates/framebind-android/src/lib.rs:19`) and `page_lock.rs` in the dated line `docs/status.md:247`, the other crates' `tests.rs` (`AGENTS.md:129`, `crates/framebind-core/tests/surface/mod.rs:17`, `crates/framebind-gallery-android/Cargo.toml:21`, `docs/guides/testing.md` lines 32, 37, 41, 42, `docs/guides/writing-a-plugin.md:566`), and `crates/framebind-host/src/panic_hook/tests.rs` (sample strings; the pass leaves the file out). The test list is 317 lines before and after, with an empty `lists.sed` diff; `cargo test -p framebind-host` passes (310, 6 and 1) and `cargo test -p framebind-android -p framebind-apple` passes (183, 78, 9, 2, 1, 7 and 3). No public-API list. The review prints "identical: 18; with non-rename lines: 0". Checks: `cargo fmt --check` (exit 0), the host, NDK and both Apple clippy lines, both function-limit lines and the docs line (each `Finished`), `scripts/check-doc-facts.sh` ("151 rows, 192 constants agree") and `scripts/check-doc-facts-test.sh` (exit 0), `scripts/check-size.sh` (exit 0, no entry for this crate), `bash -n scripts/*.sh` and `shellcheck scripts/*.sh` (exit 0), `scripts/lab-energy-test.sh` (all cases passed), the Kotlin line (`BUILD SUCCESSFUL`; `JniTwinsTest` 16, `RequestAndBackCodesTest` 4, `PluginBridgeWakeTest` 6 tests, 0 failures) and `scripts/build-android.sh debug` (`BUILD SUCCESSFUL`, the gallery APK written).
- **Task 11, the final sweep and the lint (2026-12-08).** Step 1: the dry run over `crates/*`, `plugins/*/rust` and `examples/*` prints 0 moves and no "outside src/" block, and `fuzz/` holds no `name.rs` beside a folder `name/`. Step 2: the 167 old paths of the ten move logs have no hit in the 1,361 tracked and untracked files outside the dated records, the panic hook's test and the doc-facts test (searched with `grep -F` through `xargs -0`; the same search finds 36 lines in `docs/decisions.md` and 19 in the design, so it does read old paths). Every `kept.txt` is empty, so no kept line is left. A second search for the directory-qualified short forms of all moved files (`vulkan/flow.rs` and the like) found one line to fix: `docs/status.md:338`, a dated line of a living doc, named `plugin/bridge.rs` (twice) and `plugin/codec.rs`, which are `plugin/bridge/mod.rs` and `plugin/codec/mod.rs` now (`element/text_content.rs` stays a file). Step 3: `Cargo.toml` `[workspace.lints.clippy]` gains `self_named_module_files = "warn"` and its two-line comment; the host, NDK and both Apple clippy lines pass with `Checking` lines for the workspace crates. The recorded break (rule 65): a scratch crate with its own `[lints.clippy] self_named_module_files = "warn"`, a `src/flat.rs` that declares `mod part;` beside `src/flat/part.rs`, fails `cargo clippy -- -D warnings` with "`mod.rs` files are required, found `src/flat.rs`", and passes once `flat.rs` is `flat/mod.rs`; the scratch crate and its target are deleted. `AGENTS.md` rule 84 has the sentence of design section 6 and the "Coding guidelines" base paragraph names the lint. Step 4, the whole "Verify a change": `cargo fmt --check` (exit 0), the host clippy line, the NDK clippy line, both function-limit lines and the Apple clippy lines (each `Finished`), `cargo test --workspace` (52 test binaries, 4,168 passed, 0 failed, 10 ignored), the release heap test (`1 passed`), the Metal scene set `every_frame_stays_within_the_metal_bound` (`1 passed`, 35 s), the docs line (`Finished`), `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`), `bash -n` and `shellcheck` over `scripts/*.sh` (exit 0), `scripts/measure-test.sh`, `compare-test.sh`, `check-size-test.sh` (95 checks passed), `check-size.sh` (exit 0), `check-doc-facts-test.sh`, `check-doc-facts.sh` ("151 rows, 192 constants agree"), `battery-ab-test.sh`, `lab-energy-test.sh`, `build-apple-test.sh` (all cases pass), `bun test scripts/` (171 pass, 0 fail), `check-target-deps-test.sh` (63 checks passed) and `check-target-deps.sh` (exit 0), the Kotlin line, the platform-views and Compose twin lines (`BUILD SUCCESSFUL`; their unit tests were up to date, so they were run again with `--rerun`, `BUILD SUCCESSFUL`), `scripts/build-android.sh debug` (`BUILD SUCCESSFUL`, the gallery APK written) and `scripts/build-apple.sh catalyst --check` (exit 0; the log lines `fonts=1` and `metal=apple9`). `android/build-logic` did not change, so its tests were not run; no public item changed, so no public-API list is regenerated; step 11 (the phone) was not run. Step 5: `RUSTFLAGS="--cfg fuzzing"` with a scratch target, `cargo check -p framebind-text -p framebind-android` is `Finished`, and the scratch target is deleted. Step 6: D-PROC-17's Status line reads "In force; every framework crate moved by 2026-12-08; clippy's `self_named_module_files` in `[workspace.lints]` checks it."; `docs/status.md`'s entry moved from "In progress now" to "Finished"; `docs/README.md`, this plan's and the design's status lines say the work is built. `framebind/target` was deleted by a process outside this task once more, between 12:55:15 and 12:57:33, during `cargo doc --workspace --no-deps` (it failed with "failed to write column to disk: No such file or directory" for `framebind-gallery-apple`; a rerun at 12:57:54 passed); a second `build-apple-test.sh` of the other session started at 12:57:28, and the run of `build-apple.sh catalyst --check` at 13:07:23 stopped with "line 444: ice: command not found" while that script was being edited, and passed at 13:09:41.
