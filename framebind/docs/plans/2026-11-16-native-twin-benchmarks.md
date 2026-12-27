# R-DX-7 part one: native twin, one measuring script, release baselines (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A native Android twin of the gallery (`benchmarks/android/`, Kotlin, platform views), one script (`scripts/compare.sh`) that drives both apps the same way and reads the same system counters, release baselines for both, a results file per page, and the scorecard in `framework.md` rebuilt from them.

**Architecture:** The twin is a standalone Gradle project built with the framework's Gradle wrapper (`android/gradlew -p ../benchmarks/android`), one activity with a view stack, one Kotlin file per page. The script is bash, sources `measure.sh` for its parsers and focus check, taps by accessibility label, reads frame presentation from SurfaceFlinger, CPU from `/proc/<pid>/stat`, memory from `dumpsys meminfo` and `dumpsys gpu --gpumem`, and writes raw rows and summary tables.

**Tech stack:** Kotlin through AGP 9.5.1's built-in Kotlin, Gradle 9.9.0 (the existing wrapper), `compileSdk` 36, `minSdk` 30, `targetSdk` 36, JDK 17; bash and `awk` for the script; Bun for the drawable generator (no package). No new dependency in the app; JUnit 4.13.2 for the twin's JVM tests only, if decision 3 is yes.

**Spec:** [`../specs/2026-11-16-native-twin-benchmarks.md`](../specs/2026-11-16-native-twin-benchmarks.md). Read it with this plan; section numbers below are the spec's.

## Global Constraints

- All paths are relative to `framebind/`.
- **Never commit, stage or stash.** Each task ends by listing the changed files.
- **No `adb` in any implementer task.** Tasks marked **(controller, device)** are the controller's, run only with the maintainer's go-ahead for the phone; every input they send is preceded by the focus check (`adb shell dumpsys window | grep mCurrentFocus`, or the script's `require_focus`).
- No new Rust or Gradle dependency, and no third-party library in the twin app: platform `android.*` APIs only. JUnit 4.13.2 test-only needs decision 3. Ask the controller (NEEDS_CONTEXT) if anything else seems needed.
- The twin's Gradle files are new build configuration (AGENTS.md rule 4): they exist because the maintainer approved R-DX-7 part one; they must not touch `android/` or `scripts/build-android.sh`.
- Names: application id and package `dev.framebind.nativetwin`, label "Framebind Native Twin", Gradle root project `framebind-native-twin`. No other product name anywhere.
- The twin logs nothing, requests no permission, collects and sends nothing (spec §12). The script never prints or keeps a `uiautomator` dump and deletes any dump file it writes on the phone.
- No framework crate changes. Framework checks still pass after every task:
  ```sh
  cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
  ANDROID_NDK_HOME="$HOME/Library/Android/sdk/ndk/30.0.16248370" \
    cargo ndk -t arm64-v8a clippy -p framebind-android -p framebind-render -p framebind-gallery-android --all-targets -- -D warnings
  RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps
  bash -n scripts/*.sh && scripts/measure-test.sh
  (cd android && ./gradlew :host:testDebugUnitTest)
  scripts/build-android.sh debug
  ```
  A task that touches only `benchmarks/` or `docs/` may skip the cargo lines (nothing they check changed) but must say so.
- Twin checks after every task that touches it (from `framebind/`):
  ```sh
  (cd android && ./gradlew -p ../benchmarks/android :app:testDebugUnitTest :app:assembleDebug :app:assembleRelease)
  bun benchmarks/android/tools/gen-drawables.ts --check          # from task 5 on
  "$HOME/Library/Android/sdk/build-tools/36.1.0/aapt2" dump permissions \
    benchmarks/android/app/build/outputs/apk/release/app-release.apk   # prints the package line only
  ```
- Script checks after every task that touches `scripts/`: `bash -n scripts/*.sh && scripts/measure-test.sh && scripts/compare-test.sh`.
- Disk: `CARGO_INCREMENTAL=0`; check `df -h /System/Volumes/Data` before builds; stop under 3 GB free.
- This shell aliases `cat` to `bat`: write files with the editor tools or `command cat`.
- Clean up: delete scratch files, probe outputs not kept as fixtures, and anything written on the phone; `git status` shows only intended changes.

## Review Focus

1. **Fairness in code.** The twin must not be a straw man (per-bind allocation, `onDraw` allocation, layout where a render property would do, leftover debug work) nor helped (missing work the gallery does: the footer, the divider, pressed states, the live regions). Reviewers compare each twin page with its gallery page file and spec §4 and §5.2.
2. **The script's measurement windows.** No `dumpsys meminfo`, `gfxinfo` or `uiautomator dump` inside a CPU or frame window; windows of fixed length; both apps through the same code path; the frame source joined correctly across polls (no frame counted twice, none lost between polls).
3. **Phone safety.** Focus check before every input; one device only; every change to the phone (battery state, timestats, files) undone on every exit path, including Ctrl-C and errors.
4. **Statistics.** Medians, ranges, p99 by nearest rank as `stats.rs` does, the level rule of spec §7.2 and its floors, all tested on fixed rows.
5. **No text leaks.** No on-screen text in logs, fixtures or results; the fields' typed samples are fixed strings in the script.

---

## File Structure

| Path | Responsibility |
| --- | --- |
| `benchmarks/README.md` | Build, install, measure; the fairness list in short (task 2) |
| `benchmarks/android/{settings,build}.gradle.kts`, `gradle.properties`, `app/build.gradle.kts`, `app/proguard-rules.pro` | The standalone project (task 2) |
| `benchmarks/android/app/src/main/AndroidManifest.xml`, `res/values/{strings,themes}.xml` | Manifest and theme (task 2) |
| `benchmarks/android/app/src/main/java/dev/framebind/nativetwin/{MainActivity,Theme,Ui,FlowLayout,Spring,Easing,Footer}.kt` | Shell and shared pieces (task 2; `Spring`, `Easing` used from task 2 on) |
| `.../nativetwin/pages/{HomePage,ListPage}.kt`, `.../nativetwin/SwipeRow.kt` | Home and List (task 2) |
| `.../nativetwin/pages/{GesturesPage,MotionPage}.kt` | Task 6a |
| `.../nativetwin/pages/{TextPage,FieldsPage}.kt` | Task 6b |
| `.../nativetwin/pages/{PluginsPage,DrawingPage}.kt`, `ChartView.kt`, `ShapeView.kt`, `res/drawable/ic_*.xml`, `benchmarks/android/tools/gen-drawables.ts` | Task 5 (drawables), task 6c |
| `.../nativetwin/pages/WidgetsPage.kt`, `Snackbar.kt`, `SteppedSpinner.kt`, `SteppedBar.kt`, `StrengthMeterView.kt`, `SparklineView.kt` | Task 6d |
| `benchmarks/android/app/src/test/java/dev/framebind/nativetwin/*Test.kt` | JVM tests (each task) |
| `scripts/compare.sh`, `scripts/compare-test.sh`, `scripts/fixtures/compare/*.txt` | The script, its tests, recorded probe output (task 3) |
| `scripts/measure.sh`, `scripts/measure-test.sh` | Settled reading, `ui_avg_us` and max p99 on `SUMMARY` (task 7) |
| `benchmarks/results/android/{app,list,gestures,motion,text,fields,plugins,drawing,widgets,baselines}.md`, `raw/*.tsv` | Results (tasks 4, 8, 9, 10) |
| `.gitignore` | The twin's build folders (task 2) |
| `docs/framework.md` | The scorecard rebuilt (task 10) |

---

### Task 1: Phone probes for the frame source and the conditions **(controller, device)**

**Files:** none in the repository yet; outputs saved to a scratch folder, then copied as fixtures in task 3.

Runs the probes of spec §6.4 with the current gallery debug APK (`scripts/build-android.sh debug`, installed) in front. The twin's half of probes 1, 2, 3 and 6 is run in task 4, when the twin exists.

- [ ] **Step 1: Conditions.** Thermal status, accessibility services, refresh settings, `CLK_TCK`, the compile filter, the fonts:
  ```sh
  adb shell dumpsys thermalservice | grep -iE 'Thermal Status|mStatus'
  adb shell dumpsys accessibility | grep -E 'Bound services|Enabled services|touchExplorationEnabled'
  adb shell settings get system peak_refresh_rate; adb shell settings get system min_refresh_rate
  adb shell getconf CLK_TCK
  adb shell dumpsys package dexopt | grep -A4 'dev.framebind.gallery'
  adb shell cat /system/etc/fonts.xml | grep -m 5 -E '<family|<font'
  adb logcat -d -s Framebind:I | grep -m1 'fonts='
  ```
  Look for: status 0; the vendor service bound, touch exploration off; `CLK_TCK` 100; the filter's line format; the default `sans-serif` file.
- [ ] **Step 2: `uiautomator` and the accessibility state.**
  ```sh
  adb exec-out uiautomator dump /dev/tty | tr '>' '\n' | grep -E 'content-desc="List|text="List"'
  # if empty:
  adb shell uiautomator dump /sdcard/fb-probe.xml && adb shell cat /sdcard/fb-probe.xml | tr '>' '\n' | grep 'List'; adb shell rm /sdcard/fb-probe.xml
  adb shell dumpsys accessibility | grep -E 'Bound services|touchExplorationEnabled'
  ```
  Look for: the List button's node with `bounds="[x1,y1][x2,y2]"`, in `content-desc` or `text`; the bound services unchanged after the dump.
- [ ] **Step 3: Layer name.** Open the List page (tap the bounds found in step 2's dump, after the focus check), then `adb shell dumpsys SurfaceFlinger --list | grep -F dev.framebind`. Look for: one layer named after `dev.framebind.gallery/dev.framebind.gallery.MainActivity`, the exact string (with any `#n` suffix and `(BLAST)` part).
- [ ] **Step 4: `--latency`.**
  ```sh
  L='<layer from step 2>'
  adb shell dumpsys SurfaceFlinger --latency-clear "$L"
  # focus check, then one fling
  adb shell input swipe 634 2067 634 689 100
  adb shell dumpsys SurfaceFlinger --latency "$L" | head -5
  adb shell dumpsys SurfaceFlinger --latency "$L" | awk 'NR>1 && $2>0' | wc -l
  ```
  (634, 2067, 689 are half the width and 3/4 and 1/4 of the height for 1268 × 2756; use `wm size` if it differs.) Look for: line 1 the refresh period in ns (8333333 at 120 Hz); three ns columns; about 127 non-zero rows. Then run `--latency` twice 0.5 s apart during one fling and check the rows overlap by timestamp (the join the script relies on).
- [ ] **Step 5: `--timestats`, `--frametimeline`, `gfxinfo`, Perfetto, refresh rate during a fling.**
  ```sh
  adb shell dumpsys SurfaceFlinger --timestats -enable -clear
  # focus check, one fling, wait 4 s
  adb shell dumpsys SurfaceFlinger --timestats -dump > timestats.txt
  adb shell dumpsys SurfaceFlinger --timestats -disable
  adb shell dumpsys SurfaceFlinger --frametimeline -all | head -100 > frametimeline.txt
  adb shell dumpsys gfxinfo dev.framebind.gallery reset
  # focus check, one fling
  adb shell dumpsys gfxinfo dev.framebind.gallery framestats | head -30
  adb shell perfetto --query | grep -i frametimeline
  command -v trace_processor_shell || echo "no trace_processor_shell"
  # during a fling:
  adb shell dumpsys SurfaceFlinger | grep -iE 'refresh|vsync|activeMode|fps' | head -20
  adb shell settings get system peak_refresh_rate; adb shell settings get system min_refresh_rate
  ```
  Look for: a timestats record for the gallery's layer with total and missed frames and a present-to-present histogram (note the bucket width); whether `--frametimeline` exists and lists the gallery's frames; "Total frames rendered: 0" from `gfxinfo`; the Perfetto data source; the active rate during the fling.
- [ ] **Step 6: CPU and battery formats.**
  ```sh
  adb shell cat /proc/$(adb shell pidof dev.framebind.gallery)/stat | awk '{print $14, $15}'
  adb shell dumpsys batterystats --charged dev.framebind.gallery | grep -iE 'Estimated power use|UID u0a|Uid u0a' | head
  ```
- [ ] **Step 7: Decide and record.** Write in the plan's "Execution notes" below: the layer name pattern, whether `--latency` works for the gallery (primary source) or timestats must be used, the refresh rate seen, the formats. If neither SurfaceFlinger source sees the gallery's frames, stop and take decision 7 back to the maintainer. Save the raw outputs (no on-screen text in them; check by eye) for task 3's fixtures, and delete the rest.

**Done when:** the frame source is chosen with evidence, every format the script parses has a recorded sample, the phone is left as found (timestats disabled, no files on `/sdcard`).

---

### Task 2: The twin project, the shell, Home and List

**Files:** `benchmarks/README.md`, `benchmarks/android/**` as in the File Structure for task 2, `.gitignore`.

**Interfaces:**
- `Theme.kt`: `object Tokens { val light: Colors; val dark: Colors; val type: TypeScale; val space: Space; val radius: Radius; const val MIN_TOUCH_DP = 48f }`, values from spec §3.5.
- `Spring.kt`: `class Spring(stiffness: Float, dampingRatio: Float)` with `SNAPPY`, `GENTLE`, `BOUNCY`; `fun step(dtSeconds: Float)`, `position`, `velocity`, `target`, `isSettled()` with `framebind-core`'s threshold (read `SpringSpec::is_settled` in `crates/framebind-core/src/anim.rs`); a `SpringDriver` that steps on `Choreographer` frame callbacks and stops when settled (no frame callback at rest).
- `Easing.kt`: the four `TimeInterpolator`s of spec §3.2.
- `FlowLayout.kt`: `class FlowLayout(context, gapPx: Int) : ViewGroup`.
- `Ui.kt`: `card`, `button(label, variant, onTap)`, `topBar(title, onBack)`, `cardHeader`, `countLine`, `resultLine`, `text(role, colorRole)`.
- `MainActivity`: `push(page: () -> View)`, `pop()`, the footer, insets, Back, theme mode.

- [ ] **Step 1: Write failing JVM tests** (decision 3; without it, skip to step 3 and say so): `ThemeTest.tokens_match_theme_rs` (parses `crates/framebind-widgets/src/theme.rs` from the test's working directory up, compares every colour and size), `SpringTest.snappy_settles_like_the_core` (time to settle from 0 to 100 within 1 frame of the value computed by the core's formula at 120 Hz), `SpringTest.bouncy_overshoots`, `EasingTest.ease_out_matches_cubic`, `EasingTest.ease_in_out_matches_cubic`, `EasingTest.standard_hits_known_points` (values at 0.25, 0.5, 0.75 from `anim.rs`'s `cubic_bezier` test values), `ListModelTest.items_are_built_once_with_the_gallery_strings`, `ListModelTest.header_line_matches_list_rs` (both forms), `SwipeDecisionTest` (commit past 40% width; commit at 1,000 dp/s after 8 dp; no commit at 7 dp; left drag resisted to 15%). Keep the logic these test in plain Kotlin classes with no `android.*` imports: JVM tests cannot construct views without Robolectric, which is a new dependency and not planned.
- [ ] **Step 2: Run** `(cd android && ./gradlew -p ../benchmarks/android :app:testDebugUnitTest)` and see them fail.
- [ ] **Step 3: The project.** Gradle files as spec §2.1 and §2.2 (AGP 9.5.1, built-in Kotlin, `JvmTarget.JVM_17`, release R8 with `isShrinkResources`, debug signing, `buildConfigField` `ALLOW_SCREENSHOTS` from `framebind.allowScreenshots`), the manifest of spec §2.3 (no `hardwareAccelerated` attribute), `.gitignore` lines of spec §2.1.
- [ ] **Step 4: The shell and shared pieces** (spec §3.1, §3.2, §3.6): view stack with spring push and pop, dim, Back, edge-to-edge insets, `FLAG_SECURE` unless `ALLOW_SCREENSHOTS`, theme mode applied without recreating, the footer fed by `addOnFrameMetricsAvailableListener` on a `HandlerThread` (two `long` accumulators, the text set at most once a second, nothing allocated per frame).
- [ ] **Step 5: Home and List** (spec §4.1, §4.2, §3.4): `ListView` with a holder, items built once, stable ids, the hand-written `SwipeRow`, the header live region, the row's `contentDescription` and Delete action. Read `home.rs`, `list.rs`, `swipe.rs`, `containers.rs` and `button.rs` for every size.
- [ ] **Step 6: Run the tests and the twin checks.** Then inspect by reading: no allocation in `getView` beyond the first inflation per recycled view, none in `onDraw`, none per frame in the footer listener.
- [ ] **Step 7: `benchmarks/README.md`:** what the twin is, how to build it, how to run `compare.sh`, the fairness table of spec §5.2 in short, links to the spec and results.
- [ ] **Step 8: List the changed files.** Say that the look and the numbers are checked in task 4.

**Done when:** debug and release APKs build; the release APK requests no permission; the tests pass; Home and List are complete per spec.

---

### Task 3: `scripts/compare.sh` and its tests

**Files:** `scripts/compare.sh` (new), `scripts/compare-test.sh` (new), `scripts/fixtures/compare/*.txt` (new: the recorded probe outputs of task 1, trimmed).

**Interfaces:**
- `compare.sh build | run <scenario> [--runs N] [--apps gallery,twin] [--variant release|debug] [--no-compile] | summarise <raw.tsv>` (spec §6.1). `--no-compile` skips the `cmd package compile -m speed -f` step (task 4's validation). Sources `measure.sh` as `MEASURE_SOURCE_ONLY=1 source "$dir/measure.sh" debug`: `measure.sh` checks its first argument before the source-only return and would exit on `run` or `build`. `measure.sh`'s `require_focus`, `meminfo` and `gpu_mem` read the global `pkg`; `compare.sh` sets `pkg` to the current app's package before each call. `COMPARE_SOURCE_ONLY=1` lets the test source `compare.sh`.
- App profiles: `gallery` (`dev.framebind.gallery`, `android/app/build/outputs/apk/<variant>/app-<variant>.apk`) and `twin` (`dev.framebind.nativetwin`, `benchmarks/android/app/build/outputs/apk/<variant>/app-<variant>.apk`), each with the layer pattern from task 1.
- Parsers (stdin to stdout, whole input read, as `measure.sh`'s): `parse_bounds <label>` (centre of the first node whose `text` or `content-desc` equals the label, from a dump), `parse_latency` (rows `desired actual ready` with actual > 0), `join_latency` (several polls → unique actual-present times, sorted), `present_stats <period_ns>` (frames, interval average and p99 by nearest rank, missed refreshes > 1.5 × period), `parse_ticks` (utime + stime from `/proc/<pid>/stat`), `parse_am_start` (`TotalTime`, `WaitTime`), `parse_thermal`, `parse_compile_filter`, `parse_battery_mah <uid>`, `parse_meminfo_row <row>` (Native Heap, Java Heap; `parse_mtrack` and `parse_pss` reused), `apk_one_abi_bytes` (from `unzip -lv`), and `summarise` (median, range, verdict per spec §7.2 with the floors).
- Scenarios per spec §6.2 and §6.5; the conditions of §6.6 in every row; raw rows to `benchmarks/results/android/raw/<date>-<scenario>.tsv`.
- Safety: `require_focus` before every input; one device or `ANDROID_SERIAL`; an `EXIT` and `INT` trap that force-stops both apps, runs `dumpsys battery reset` if the run unplugged, `--timestats -disable` if it enabled it, and removes any file it wrote on the phone; thermal wait (status 0, up to 5 min).
- No `adb logcat -c`: the gallery's lines are read with `adb logcat -d -T '<time at window start>' -s Framebind:I`.

- [ ] **Step 1: Write `compare-test.sh` first**, in the style of `measure-test.sh`: each parser against its fixture (the task 1 outputs) and against hand-made edge cases: a label that appears as a prefix of another ("List" against "Listen") is not matched; a dump with the label in `content-desc` and one with it in `text`; two latency polls that overlap → each frame once; a poll with zero rows → no frames; p99 of 100 known intervals; missed refreshes at exactly 1.5 × period not counted; `summarise` on fixed rows giving "level" inside the spread, "level" inside the floor, "ahead" and "behind"; large-input pipes do not SIGPIPE (as `measure-test.sh` does).
- [ ] **Step 2: Run** `scripts/compare-test.sh` and see it fail (the script does not exist).
- [ ] **Step 3: Implement** `compare.sh`. Keep each scenario a function; one function per app-independent step (`open_page <label>`, `fling`, `window <seconds> <fn>`, `read_memory`, `read_ticks`, `poll_frames`), so both apps go through the same code.
- [ ] **Step 4: Run the script checks** (`bash -n scripts/*.sh && scripts/measure-test.sh && scripts/compare-test.sh`) and the framework checks' script lines.
- [ ] **Step 5: List the changed files.** Say the script is unproven on the phone until task 4.

**Done when:** every parser and the summariser pass on recorded and edge-case input; no device was used.

---

### Task 4: Prove the method on the List page **(controller, device)**

**Files:** `benchmarks/results/android/raw/<date>-validation.tsv`, the "Execution notes" below.

The script must reproduce today's gallery numbers before anything new is trusted.

- [ ] **Step 1: Gallery debug, today's state.** `scripts/build-android.sh debug`, then `scripts/compare.sh run settled --apps gallery --variant debug --runs 3 --no-compile` and `scripts/compare.sh run page:list --apps gallery --variant debug --runs 3 --no-compile` (today's numbers were taken without a forced compile). Pass: the `frames=` lines read in the List window show `frames=120` and `ui_avg_us` within 10% of 882–936 (and under 1,000); settled GPU memory 82.4 MiB ± 1; settled EGL mtrack 23,433 KB and GL mtrack 14,112 KB, each ± 1 MB; settled PSS within 3 MB of 102 MB. The SurfaceFlinger frame count over the 30 s window is plausible (about 120 a second while flinging).
- [ ] **Step 2: On a miss,** run `scripts/measure.sh debug` back to back with `compare.sh`. If `measure.sh` also misses, the phone's state changed (thermal, refresh rate, a system update): record it and ask the maintainer whether to re-baseline. If only `compare.sh` misses, it is a script bug: back to task 3 with the evidence. Note that `compare.sh` opens the page by tap and `measure.sh` by Tab and Enter (keyboard mode); a difference in `ui_avg_us` within the spread is expected.
- [ ] **Step 3: The twin's probes.** Install the twin debug and release APKs; run task 1's probes 1, 2, 3 and 6 for `dev.framebind.nativetwin` (layer name, `--latency` rows, the refresh rate during its fling, `gfxinfo framestats` rows present). If the two apps fling at different refresh rates, stop for decision 5.
- [ ] **Step 4: The twin's List page.** Look at it beside the gallery (light and dark): same row height, text sizes, colours, header line; tap a row; swipe one right. Then `scripts/compare.sh run page:list --apps gallery,twin --variant debug --runs 3` to see both go through the script end to end. These debug numbers are not results.
- [ ] **Step 5: Record** in "Execution notes": the validation numbers, any fixture added to `compare-test.sh` (task 3 is reopened by the implementer if a format differed), the twin's layer pattern.

**Done when:** the script reproduces today's gallery numbers within the bounds, and drives both apps.

---

### Task 5: The icons' vector drawables

**Files:** `benchmarks/android/tools/gen-drawables.ts` (new), `benchmarks/android/app/src/main/res/drawable/ic_*.xml` (generated), a licence note in `benchmarks/android/app/src/main/res/README.md` or the twin README's licence section (Lucide, ISC, as `crates/framebind-widgets/assets/lucide/LICENSE`).

- [ ] **Step 1: Write the check first:** `gen-drawables.ts --check` regenerates in memory and fails, naming the file, when any checked-in drawable differs or is missing or extra. Run it; it fails (nothing generated).
- [ ] **Step 2: Implement:** read `crates/framebind-widgets/src/icons.rs` (the path data `gen-icons.ts` already produced from the Lucide sources), write one `<vector>` per icon: 24 dp × 24 dp, viewport 24 × 24, one `<path>` per shape with `strokeWidth="2"`, `strokeLineCap="round"`, `strokeLineJoin="round"`, `fillColor="@android:color/transparent"`, `strokeColor="#FF000000"` (tinted at use). File names `ic_<lucide name with - as _>.xml`. Deterministic output. Refuse input it cannot parse.
- [ ] **Step 3: Run** it, then `--check`, then the twin checks (the release build's resource shrinker must keep them: they are referenced from code by name through a fixed array, not `getIdentifier`).
- [ ] **Step 4: List the changed files.**

**Done when:** every bundled icon has a drawable; `--check` passes and fails on a hand-edited file (try, then restore).

---

### Tasks 6a–6d: The other pages

Independent of each other; run in parallel if the controller wants. Each follows the same steps: failing JVM tests for the page's pure logic, the page per spec §4, the twin checks, a read-through for allocation in `onDraw`, per frame and per bind, the changed files listed. Read the gallery page's `.rs` file and every widget it uses for sizes and strings.

**6a: Gestures and Motion** (`GesturesPage.kt`, `MotionPage.kt`; spec §4.3, §4.4). Tests: `ReleaseVelocityTest` (ports `gestures.rs` `release_velocity`: NaN → 0, cap at 8,000 dp/s keeping direction; the gallery's test cases), `TweenTrackTest` (position at t for each easing). Drag uses `translationX/Y`, the spring from the release velocity; long press is the platform's.

**6b: Text and Fields** (`TextPage.kt`, `FieldsPage.kt`; spec §4.5, §4.6). Tests: `GraphemeTest` (the echo counts for a ZWJ family, a flag, a keycap and Latin: the same counts as the gallery's tests), `EchoLineTest` (format; the password never reaches it). The strings of `scripts.rs` copied byte for byte (a test compares them with the `.rs` file's literals).

**6c: Plugins and Drawing** (`PluginsPage.kt`, `DrawingPage.kt`, `ChartView.kt`, `ShapeView.kt`; spec §4.7, §4.8). Depends on task 5. Tests: `SeriesTest` (the xorshift32 series equals `drawing.rs` `series` for seeds 1, 2 and 1,000, values taken from the gallery's tests), `PlotTest` (ports `plot`), `SlowCancelTest` (the Slow/Cancel state machine as a plain Kotlin class with an injected scheduler: Slow then Cancel shows "cancelled" and a late completion does not change it). Ticks stop when the page is detached and restart from 0. "New data" calls `invalidate()` only: JVM tests cannot construct an `android.view.View` without Robolectric (a new dependency), so this is checked by reading the code in review and on the device in task 4's look check (no layout pass: the footer's frame metrics show no layout stage on that frame).

**6d: Widgets** (`WidgetsPage.kt`, `Snackbar.kt`, `SteppedSpinner.kt`, `SteppedBar.kt`, `StrengthMeterView.kt`, `SparklineView.kt`; spec §4.9). Tests: `ProgressStepTest` (0 → 25 → 50 → 75 → 100 → 0; Unknown), `SnackbarTimingTest` (4 s, 10 s with an action, a new one replaces the shown one as the gallery's rule in `snackbar.rs` says), `SteppedClockTest` (the step clock as a plain Kotlin class, no `android.*`: given frame times, it reports a step 8 times a second for the spinner and 32 times for the bar, none between steps, none once stopped). The views that use it are checked by review and on the device (SurfaceFlinger frame count while the stepped spinner shows: about 8 a second). The intent extra `stepped` (boolean) picks the stepped variants; the default is the platform `ProgressBar`.

**Done when (each):** the page matches spec §4 and its gallery page; tests and twin checks pass.

---

### Task 7: `measure.sh` settled reading and a better `SUMMARY` (R-DX-5)

**Files:** `scripts/measure.sh`, `scripts/measure-test.sh`.

- [ ] **Step 1: Failing tests in `measure-test.sh`:** a new `summary_ui` helper (stdin: `frames=` lines) prints the median `ui_avg_us` and the highest `ui_p99_us` and `render_p99_us`; cases: one line, three lines, lines in any order, no line (empty output).
- [ ] **Step 2: Run** `scripts/measure-test.sh`; it fails.
- [ ] **Step 3: Implement** spec §9: after the idle window, `require_focus`, `KEYCODE_BACK`, wait until no new `frames=` line for 2 s and then 3 s more, read meminfo and GPU memory; add `ui_avg_us`, `pss_settled_kb`, `egl_mtrack_settled_kb`, `gl_mtrack_settled_kb`, `gpu_settled_bytes`, `gpu_settled_mib` to `SUMMARY`; p99 values from `summary_ui`. Keep every existing `SUMMARY` key and its meaning, except that the p99 keys now come from all captured lines (say so in the script's header comment).
- [ ] **Step 4: Run the script checks. List the changed files.** The device check is in task 8.

**Done when:** tests pass; `SUMMARY` carries the settled reading.

---

### Task 8: Release baselines of both apps **(controller, device)**

**Files:** `benchmarks/results/android/baselines.md` (new), `benchmarks/results/android/raw/<date>-*.tsv`.

- [ ] **Step 1: Build** `scripts/build-android.sh release` and `scripts/compare.sh build`. Record both APKs' version names and the commit (`git rev-parse --short HEAD`, dirty or not).
- [ ] **Step 2: Compile state** (decision 4): `compare.sh run` does `cmd package compile -m speed -f` for both and reads the filter back. Once, before that: a `launch` set with `--runs 10` on the freshly installed, uncompiled twin and gallery, recorded as the information row "after install, not compiled".
- [ ] **Step 3: Run** `scripts/compare.sh run launch --runs 10`, then `settled`, `rest`, `background`, `page:list`, `size` with `--runs 5`, both apps, release. Check the thermal waits happened and the refresh rate matched in every window.
- [ ] **Step 4: `measure.sh release`** once, for the framework's own budget line (its settled reading from task 7).
- [ ] **Step 5: Write `baselines.md`:** for each app the medians and ranges of every measure, the conditions, and `measure.sh release`'s `SUMMARY` line. Draft the lines for AGENTS.md's budget and `status.md` "Measuring" in the task report (the controller edits those files).

**Done when:** both apps have release baselines with five runs (ten for launch) and recorded conditions.

---

### Task 9: Every page and the battery scenario **(controller, device)**

**Files:** `benchmarks/results/android/raw/<date>-page-*.tsv`, `raw/<date>-battery.tsv`.

- [ ] **Step 1:** For each page, `scripts/compare.sh run page:<name> --runs 5`, both apps, release. Widgets twice: default and with the stepped variant.
- [ ] **Step 2:** `scripts/compare.sh run battery --runs 3` (decision 9; the script restores the battery state on exit; check `adb shell dumpsys battery | grep -E 'AC powered|USB powered'` afterwards).
- [ ] **Step 3:** Check every raw file: conditions present, refresh rate the same for both apps in every window, no window with a thermal status above 0, no crash lines (`adb logcat -b crash -d | grep -F dev.framebind`).

**Done when:** every page and the battery scenario have five (three) runs per app on release builds.

---

### Task 10: Results files and the scorecard

**Files:** `benchmarks/results/android/{app,list,gestures,motion,text,fields,plugins,drawing,widgets}.md` (new), `docs/framework.md` (the scorecard section only).

- [ ] **Step 1:** `scripts/compare.sh summarise` on each raw file; write each results file per spec §7.1: what is compared (the counterpart kind from spec §4.10 and the fairness rows from §5.2 that apply), conditions, the compared table with verdicts, the internal measures table, history.
- [ ] **Step 2:** Rebuild `framework.md`'s "Scorecard against the native Kotlin app" per spec §7.3: release against release, one row per D-TEST-09 measure with its verdict and results file; the 2026-11-14 debug numbers as a history line; "Pages compared" with one line per page; correct the wording that reads `frames=120` as a frame rate.
- [ ] **Step 3:** Check every number in the scorecard against its results file; check no results file holds on-screen text beyond the gallery's fixed labels.
- [ ] **Step 4: List the changed files**, and give the controller the lines for `status.md` ("Measuring" done; the open verdicts), `roadmap.md` (R-DX-7 part one done, R-DX-5's baselines recorded), `docs/README.md` (the spec, the plan, `benchmarks/README.md`) and AGENTS.md (the twin's commands; the repository map row for `benchmarks/`; the release budget once the maintainer accepts it).

**Done when:** every page has a results file with verdicts; the scorecard is rebuilt from them; the controller has the shared-doc lines.

---

## Order and dependencies

```
Task 1 (device) ─► Task 3 ─► Task 4 (device) ─► Task 8 (device) ─► Task 9 (device) ─► Task 10
Task 2 ──────────────────────┘        │
Task 5 ─► Task 6c                      └─ Tasks 6a, 6b, 6c, 6d (after task 4 proves the List pair) ─► Task 9
Task 7 ─► Task 8
```

Task 2 and task 5 need no device and can start at once, beside task 1. Tasks 6a–6d start after task 4, so a page is not built on a method that has not been proven.

## Execution notes

(Filled in during execution.)

- **Where the work stands (2026-11-19):** task 2 (the twin project, the shell, Home and List) is built and reviewed, committed in `2e256cb7`; task 3 (`scripts/compare.sh` and its tests) is built and reviewed with three fix rounds, committed in `4d1fd94e`; task 6b's Fields half is built, reviewed and fixed twice, committed in `29c2e434`; the scoped re-review of its second fix round (2026-11-19) approves it with Minor findings only. Its phone checks have not run on the twin: on 2026-11-19 the phone's autofill window opened over the twin's Fields page and stopped the run (see the autofill note below). Task 1 (the phone probes), tasks 4 and 5, the other pages of 6a to 6d (the Text half of 6b included) and tasks 7 to 10 are not built. The task checkboxes above were not kept up to date; this line is the record.

- **Task 6b, Fields half (2026-11-18): built, not run on the phone.** `pages/FieldsPage.kt` (views only), `FieldBox.kt` (the `EditText` subclass, the box look, the eye), `FieldsModel.kt` and `EchoLine.kt` (plain Kotlin rules), with `FieldsRulesTest`, `FieldsSourceTest` and `EchoLineTest` (25 tests; the twin's count went from 34 to 59). Home's Fields button opens it. The page follows `fields.rs` as it is today (after milestone 2.5 part E), not spec §4.6, where the two differ:
  - the space above the Note card is `NOTE_DROP`, 360 − (48 + 8) = 304 dp, not 360 dp;
  - the page has Continue (enabled while the email and the password hold text, 38% opacity while disabled) and the email's error line, and a Form states card (Code, a secret whose eye is named "Show code" and that never copies; Nickname, which a Disable/Enable button switches);
  - the eye is the text "Show"/"Hide" in Label type and `Primary` in a 48 dp square, as the widget draws it, not an `ImageButton` with an icon; its accessible name is fixed ("Show password", "Show code") and its checked state tells whether the secret shows;
  - the error is a `Danger` Caption line 4 dp under the email, as the widget draws it, not `EditText.setError` (form-gaps plan task 11), whose popup is a second window.
  - `GraphemeTest` is not written: the counter is injected (`GraphemeCounter`), the page counts with `android.icu.text.BreakIterator`, and the JVM's break iterator (JDK 17) is not the phone's, so the ZWJ, flag and keycap counts are a phone check. The Text half of 6b is not built.
  - `FieldsSourceTest` reads `fields.rs`, `field/eye.rs`, `button.rs` and the Android host's `ime.rs` with comments and white space dropped, so a changed string, size or keyboard setting there fails the test when the twin's tests run. The five `.rs` files that `FieldsSourceTest` and `ThemeTest` read (with `theme.rs`) are declared as inputs of the unit-test task in `app/build.gradle.kts` (property `framebindSources`, relative paths; approved 2026-11-19), so an edit to one of them alone reruns the tests.
  - `FieldsWiringTest` reads the twin's own `FieldBox.kt`, `pages/FieldsPage.kt` and `MainActivity.kt` (comments and white space dropped) and pins, one call a test, that each hook's body holds the call that applies its rule: the toolbars remove exactly the ids `TextGate.menuItemsToRemove` returns, and both action-mode callbacks are set; `onTextContextMenuItem` asks `TextGate.onMenuItem`, answers a refused item with `false` and makes a shown password's copy through `SensitiveClipboard.copy`; that copy marks the clip `EXTRA_IS_SENSITIVE`, records the system's stamp, restarts its timer (`removeCallbacks`, then `postDelayed` with `CLEAR_AFTER_MS`), and `clearIfDue` calls `clearPrimaryClip` only when `SensitiveClip.shouldClear` says so; `MainActivity` runs `clearIfDue` on resume and on window focus; the accessibility copy and cut ask `TextGate.refusesAccessibility`; the long-click listener asks `TextGate.consumeLongPress`; `onTouchEvent` builds the mouse move from `SOURCE_MOUSE` and `ACTION_MOVE` and asks `TextGate.consumeMouseMove`; a secret field is not saved, not offered to autofill or content capture, and has the `NO_OP` text classifier (no smart actions); the page root and the eye draw no focus highlight; `onContinue` returns while Continue is disabled; the Enter listener asks `EnterChain.decide` with `enterSource(event)`; the masking asks `MaskRule` and `Reveal.on`. Nineteen of these calls were each broken by hand once and their test failed (the long press and the focus masking in fix round 1; in fix round 2 the refused item, the mouse move, the id removal, the five clip calls, the two activity calls, the four secret settings, the two focus highlights and the Continue return). The test checks the source only: that the platform calls each hook, and what the phone then does, is checked on the phone.
  - Each field asks for the keyboard the gallery's host asks for (`ime.rs` `editor_info`: no extract UI, no fullscreen; secrets with no suggestions and no learning). No field of the twin takes part in autofill, as the gallery's host gives autofill an empty structure: `FieldEditText.getAutofillType()` returns `AUTOFILL_TYPE_NONE`, and the activity root and the page root set `IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS`. The page root's flag alone was in the build run on 2026-11-19, and a tap on Name still opened the phone's autofill window: from API 34 a view that is not important for autofill can still start a fill request (`View.isAutofillable`), while no autofill type stops it first. `FieldsWiringTest` pins both lines. Not confirmed on the phone.
  - The script's Next and Done arrive as `KEYCODE_ENTER` events. The listener takes the key's down and runs the action on its up: `TextView` (API 36 source) gives the up to the listener only when it took the down, and only on the view focused at the up, so an action run on the down moved the focus to Email, whose `TextView` then moved it on to Password by itself. `FieldsRulesTest.enter_runs_the_action_once_per_press` first asserted the down; it was changed to the up, seen failing, then fixed.
  - Share of a selection is refused on both secrets, shown or not (the gallery's menu has no Share). A shown password's copy is a sensitive clip (`EXTRA_IS_SENSITIVE` on API 33+), cleared after 60 s while the clipboard still holds it, as the host's `Clipboard.kt` does. A drag of a secret's selection is blocked at both places the API 36 editor starts one (a long press, a mouse move). An editor action other than the field's own, such as Previous, does nothing.
  - Screenshots: no manifest change. `MainActivity` sets `FLAG_SECURE` on the window unless a local build opts in, as before.
  - The Fields page's taps in `compare.sh` use the label form `hint:<text>`, which matches a node's `hint` attribute only: `FIELDS_NAME` is `hint:Name` and `FIELDS_NOTE` is `hint:Note` (`resolve_labels`, `input_fields`). A plain "Note" matches the Note card's title first in both apps, since the title comes before the field and an empty twin field reports its hint as its text too. Both apps' Fields pages were dumped on the phone on 2026-11-19 (release builds, nothing typed) and kept as fixtures, `scripts/fixtures/compare/ui-dump-fields-gallery.xml` and `ui-dump-fields-twin.xml`; `compare-test.sh` checks on them that the plain label finds the title and `hint:Name` and `hint:Note` find the fields, in both apps. Not confirmed on the phone: that a tap at `hint:Note` focuses the Note field. The field is a strip 24 px (gallery) and 13 px (twin) tall at the bottom edge of the scroll view, and the phone check stopped first.
