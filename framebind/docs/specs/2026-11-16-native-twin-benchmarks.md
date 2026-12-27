# Native twin of the gallery and one measuring script (design)

**Date:** 2026-11-16
**Status:** design, not approved, not built.
**Roadmap:** R-DX-7, part one (the Android twin, the script, the first results); R-DX-5 (release baselines, the settled reading, start-up time).
**Decision it serves:** [D-TEST-09](../decisions.md#d-test-09): every feature is compared and benchmarked against a native version of the same feature, release against release, same phone, same scripted input.
**Surfaces:** new `benchmarks/android-views/` (a standalone Gradle project), new `benchmarks/results/android/`, new `scripts/compare.sh` and `scripts/compare-test.sh`, changes to `scripts/measure.sh` and `scripts/measure-test.sh`, `.gitignore`, the scorecard in `docs/framework.md`. No framework crate changes.
**Read first:** [`../plans/2026-11-14-memory-optimisation.md`](../plans/2026-11-14-memory-optimisation.md) (the earlier comparison and how it was measured), [`../framework.md`](../framework.md) ("Scorecard against the native Kotlin app"), `scripts/measure.sh`.

Paths are relative to `framebind/`. A statement marked **(to verify)** could not be checked without the phone; §6.4 lists the probe that settles each one, and nothing is built on it before the probe has run.

## Open decisions for the maintainer

Each needs a yes or no before the task that depends on it (plan task named in brackets). The recommendation comes first.

1. **The native baseline is Kotlin with the platform's own views (`android.view`, `android.widget`), not Jetpack Compose and not AndroidX.** D-TEST-09 says "platform views". Most new Android apps are written with Compose and most view-based apps use AndroidX (`RecyclerView`, Material); both are libraries the app ships, and both would add dependencies. **Recommended: yes, platform views for part one.** A Compose twin (or a `RecyclerView` variant of the List page) can be added later as a second native column, with its own dependency approval. (Plan task 2.) **Changed 2026-11-20 (the maintainer; [D-TEST-09](../decisions.md#d-test-09)):** on Android the standing native comparison is the Jetpack Compose app in `benchmarks/android-compose` (`dev.framebind.composetwin`), and new comparison pages are Compose pages. The platform-views twin designed here keeps its Home, List and Fields pages as a frozen reference of the leanest native app; no page is added to it, and its numbers stay in the results as context.
2. **The List page uses the platform `ListView`, not a hand-written recycling view.** **Recommended: `ListView`** (§3.4). (Plan task 2.)
3. **JUnit 4.13.2 for the twin's JVM unit tests** (`testImplementation` only, never in the APK), the version `:host` already uses. **Recommended: yes.** Without it the twin's pure logic (the spring, the easings, the grapheme count, the swipe decision) is tested only on the device. (Plan task 2.)
4. **ART compile state: force `speed` (full ahead-of-time compilation) for both apps before every run**, with `adb shell cmd package compile -m speed -f <package>`. This is the best case for the native app, whose code is all Kotlin; a sideloaded APK otherwise runs partly interpreted until the phone's idle-time optimisation runs, which would favour the gallery unfairly. **Recommended: yes**, plus one extra start-up row "after install, not compiled" for information only. (Plan task 4.)
5. **Refresh rate.** If the probes show the two apps run at different refresh rates during the same fling (§5.5), the comparison is void until both run at the same rate. **Recommended: record the rate in every window first; pin it (Developer options or `settings put system peak_refresh_rate` and `min_refresh_rate`, restored afterwards) only if the probes show a difference, with the maintainer's go-ahead for that phone setting.** (Plan task 1.)
6. **Spinner and indeterminate bar: the platform `ProgressBar` is the native counterpart for the verdict; the gallery's stepped design is also measured against a hand-written stepped twin, as a second row** (§4). **Recommended: yes.** (Plan task 6.)
7. **Perfetto's frame timeline is not used in part one.** Reading a Perfetto trace needs `trace_processor_shell` on the Mac, a new tool (AGENTS.md rule 3). **Recommended: no, unless both SurfaceFlinger sources fail their probes (§5.4).** (Plan task 1.)
8. **Five runs per app, interleaved, and the "level" rule of §7.2.** **Recommended: yes.** (Plan task 4.)
9. **The battery scenario switches the phone's charging state off (`dumpsys battery unplug`) for its two minutes and restores it** (`dumpsys battery reset`, also on any exit). The earlier comparison did the same. **Recommended: yes.** (Plan task 9.) **Changed 2026-11-21 (the maintainer):** the scenario no longer resets the battery statistics (`dumpsys batterystats --reset` and the `--reset-battery-stats` flag are gone); it records the difference of a reading before and a reading after its window, and on phones with power sensors saves their raw dumps (IPowerStats) before and after.
10. **The size a feature adds is reported as whole-app size, split by part, in part one** (§8); a per-feature method is part two's. **Recommended: yes.**

## 1. Goal, scope and non-goals

### 1.1 Goal

A native Android app that is the gallery written the way a competent Android developer writes it with platform views, page for page; one script that drives both apps with the same input and reads the same system counters for both; a results file per page with a verdict per measure; and release-build baselines for both apps. With these, every later feature adds a twin page and a results file instead of a one-off comparison.

### 1.2 Decided already (not reopened)

- D-TEST-09's measures: frame time (average and 99th percentile), CPU active and at rest, memory (total PSS, graphics, GPU), battery over a fixed script, start-up time, the size the feature adds. Release against release, same phone, same scripted input.
- The twin's place: `framebind/benchmarks/android-views/`, Kotlin, platform views, no third-party UI library (roadmap R-DX-7).
- On iOS, until an iPhone exists, both apps run through Mac Catalyst and the numbers are labelled Mac numbers (part two, §10).

### 1.3 In scope (part one)

- The twin app: home screen and all eight pages (§3, §4).
- `scripts/compare.sh`: one command, both apps, the states of §6, raw rows and a summary (§6, §7).
- `scripts/measure.sh`: the settled reading and the average on its `SUMMARY` line (R-DX-5; §9).
- Release baselines of both apps (§9), recorded in `benchmarks/results/android/`.
- One results file per gallery page and one for the whole app (§7), and the scorecard in `framework.md` rebuilt from them.

### 1.4 Non-goals (this spec)

- Faster code in the framework. Where a verdict is "behind", part one records it; the fix is its own item.
- A native twin of the first-party app's screens (they do not exist).
- iOS (outlined in §10).
- Golden images or visual equality checks (R-DX-2). The twin matches sizes and colours closely enough that the same work is done; it is not pixel-identical.

## 2. The twin project

### 2.1 Where and why standalone

`benchmarks/android-views/` is its own Gradle project, not a module of `android/`. `scripts/build-android.sh` runs `./gradlew assembleDebug` (or `assembleRelease`) on the whole `android/` project and the gallery's permission check; a twin module there would be built and checked on every framework build, and a twin build failure would block the framework's.

```
benchmarks/
  README.md                         how to build, install and measure; the fairness list (§5) in short
  android/
    settings.gradle.kts             rootProject.name = "framebind-native-twin"; include(":app")
    build.gradle.kts                AGP 9.5.1, apply false (as android/build.gradle.kts)
    gradle.properties               as android/gradle.properties
    app/build.gradle.kts
    app/proguard-rules.pro          empty but for a comment: the twin needs no keep rules
    app/src/main/AndroidManifest.xml
    app/src/main/res/values/{strings,themes}.xml
    app/src/main/res/drawable/ic_*.xml          generated vector drawables (§4.7)
    app/src/main/java/dev/framebind/nativetwin/ the app (§3)
    app/src/test/java/dev/framebind/nativetwin/ JVM tests (decision 3)
    tools/gen-drawables.ts          the icons' vector drawables from crates/framebind-widgets/src/icons.rs
  results/android/                  results files, raw rows, baselines (§7)
```

- **No second Gradle wrapper.** The twin is built with the framework's wrapper: `android/gradlew -p ../benchmarks/android-views assembleRelease` (from `android/`), so the wrapper jar and its checksum stay in one place. `scripts/compare.sh build` does this.
- **Versions reused, nothing new:** Gradle 9.9.0 (the wrapper), AGP 9.5.1 with its built-in Kotlin (the gallery's `:gallery` uses no Kotlin plugin either), `compileSdk` 36, `minSdk` 30, `targetSdk` 36, JDK 17, `JvmTarget.JVM_17`. No `ndkVersion`: the twin has no native code. Repositories as `android/settings.gradle.kts` (`google()`, `mavenCentral()`, `FAIL_ON_PROJECT_REPOS`).
- **`sdk.dir`:** the build reads `ANDROID_HOME`; `scripts/compare.sh build` sets it from `android/local.properties` when unset. No `local.properties` is checked in.
- **`.gitignore`** gains `benchmarks/android-views/.gradle/`, `benchmarks/android-views/build/`, `benchmarks/android-views/app/build/`, `benchmarks/android-views/.kotlin/`, `benchmarks/android-views/local.properties`.

### 2.2 Identity and build types

- Application id and namespace **`dev.framebind.nativetwin`**, label "Framebind Native Twin", activity `.MainActivity`. It sits under the framework's `dev.framebind.*` space as a benchmark of the framework; it is never published.
- `release`: `isMinifyEnabled = true`, `isShrinkResources = true`, `proguard-android-optimize.txt`, debug-signed (as the gallery's release, so it installs locally). `debug`: the default.
- **No permissions.** The merged manifest has no `<uses-permission>`; the plan's check runs `aapt2 dump permissions` on both APKs and expects only the package line.
- `android:allowBackup="false"`, no data extraction, no exported component but the launcher activity.
- Screenshots: release sets `FLAG_SECURE`, as the gallery's release does, so both apps' layers have the same flags. `-Pframebind.allowScreenshots=true` turns it off for a local test build, the same property the gallery reads.

### 2.3 The manifest

Matches the gallery's activity where the platform allows it and the difference is not the point of the comparison:

- `configChanges="orientation|screenSize|screenLayout|smallestScreenSize|uiMode|fontScale|density|fontWeightAdjustment|keyboard|keyboardHidden|navigation"`: the gallery handles these without recreating, so the twin does too (it re-applies colours and text sizes in `onConfigurationChanged`).
- `windowSoftInputMode="stateHidden|adjustResize"`, `enableOnBackInvokedCallback="true"`.
- **`hardwareAccelerated` is left at the platform default (on).** The gallery turns it off because it draws its own surface with Vulkan and the platform renderer would draw nothing (see the comment in `android/gallery/src/main/AndroidManifest.xml`). For a views app, hardware acceleration is how every competent app runs; turning it off would cripple the twin. Recorded in §5.
- Theme `@android:style/Theme.DeviceDefault.DayNight` without action bar, as the gallery's `Theme.Gallery`, with `windowBackground` set to the theme's background colour so the starting window matches.
- Edge to edge as the gallery: the twin lays out under both bars and pads its root by the system-bar insets (`WindowInsets`), as the gallery pads by its safe area.

## 3. What the twin is

### 3.1 One activity, a view stack

The gallery is one activity with a navigator (a stack of screens, each sliding in from the end edge with the `SNAPPY` spring, the screen below shifted by 25% and dimmed by 30%, Back pops). The twin is one `Activity` with the same structure: a `FrameLayout` stack in which a page `View` is pushed and popped. Not one activity per page: that would put an activity start and a window transition in the middle of every page visit, which the gallery does not do, and "settled" (§6.2) would not be the same state.

- Push: the new page view is added, slides from the end edge with the twin's spring (§3.3) at `SNAPPY`; the page below translates by −25% of the width and gets a 30% black dim view.
- Pop: Back (`OnBackInvokedCallback`, API 33+, or the Back button in the top bar) runs the reverse and removes the page view, dropping its state (as the gallery's page scope is freed on pop).
- Predictive back's in-gesture progress is out of scope for part one (the script never does a back swipe); Back is a key event.

### 3.2 Shared pieces

All in `dev.framebind.nativetwin`:

| File | What it holds |
| --- | --- |
| `Theme.kt` | The gallery's tokens, copied from `crates/framebind-widgets/src/theme.rs`: colours light and dark (§3.5), type scale, `SPACE`, `RADIUS`, `MIN_TOUCH_DP` 48 dp. A unit test compares them with values parsed from `theme.rs` so a token change in the framework fails the twin's tests. |
| `Ui.kt` | Builders matching the gallery's widgets: `card` (surface, `RADIUS.l` corners, 16 dp padding, elevation shadow), `button` (pill, 48 dp minimum height, 16 dp side padding, Label type, variants Filled, Tonal, Text, a selected state), `topBar` (Tonal "Back" button and a Headline title, 16 × 8 dp padding, 12 dp gap), `cardHeader` (Headline title, flexible space, a muted Caption status cut to one line), `countLine`, `resultLine`. |
| `FlowLayout.kt` | A small wrapping row `ViewGroup` (the platform has none): children laid out left to right with a gap, wrapping to the next line. Used where the gallery uses `row(...).wrap()`. |
| `Spring.kt` | A damped spring stepped on `Choreographer` frames with the gallery's parameters (`SNAPPY` 700 / 1.0, `GENTLE` 300 / 0.85, `BOUNCY` 400 / 0.6), unit mass, and the same "settled" test as `framebind-core`'s `SpringConfig::is_settled`. The platform has no spring animation (`SpringAnimation` is AndroidX `dynamicanimation`); a native developer without AndroidX writes one like this. |
| `Easing.kt` | The four easings of `framebind-core` (`animation.rs`) as `TimeInterpolator`s: `LinearInterpolator`; EaseOut `1 − (1 − t)³` (the platform's `DecelerateInterpolator(1.5f)` should compute this, `1 − (1 − t)^(2 × 1.5)` **(to verify** by the twin's unit test against the formula; a hand-written interpolator otherwise**)**); EaseInOut cubic (hand-written: the platform's `AccelerateDecelerateInterpolator` is a cosine curve, not the same); Standard `PathInterpolator(0.2f, 0f, 0f, 1f)`. |
| `Footer.kt` | The footer line (§3.6). |
| `MainActivity.kt` | The stack, insets, Back, theme mode, configuration changes. |
| `pages/*.kt` | One file per page (§4). |

### 3.3 Written as a competent developer would

- **No per-frame and no per-bind allocation in hot paths.** List rows are recycled views holding their child references (the view-holder pattern); binding sets precomputed strings. Custom views allocate their `Paint`, `Path` and `RectF` objects once, never in `onDraw`. Animations drive `translationX/Y` (a render property: no layout), as the gallery drives transforms.
- **Hardware acceleration on** (§2.3), the platform's own renderer, its own text stack (`TextView`, Minikin) and the system fonts.
- **No artificial handicap and no artificial help.** No debug flags, no `StrictMode`, no tracing calls left in, no frame-rate votes the gallery does not make, no `setLayerType` unless a page's look needs it.
- **Accessibility as a native app has it:** every control a platform control or a view with `contentDescription`, live regions where the gallery announces (`ACCESSIBILITY_LIVE_REGION_POLITE`), custom actions where the gallery has them (the List row's Delete). The script finds every control it taps by this text (§6.3).
- **Nothing logged.** The twin writes no log lines; its stats footer is drawn, not logged.

### 3.4 The list: `ListView`

The platform list is `android.widget.ListView` (an `AbsListView`): it recycles row views (scrap heap), flings with `OverScroller`, supports keyboard and accessibility, and needs no library. `RecyclerView` is AndroidX. A hand-written recycling view would be our own code standing in for "native", with its own bugs and its own speed, which is not what D-TEST-09 compares against. **So: `ListView`**, fixed-height rows, a `BaseAdapter` over an `ArrayList<Item>` of 10,000 items built once when the page opens (the gallery's `Vec<Item>` is built the same way), `getView` reusing `convertView` with a holder, stable ids (`hasStableIds() = true`, id = item id) so a deleted row's neighbours keep their views as the gallery keys rows by item id.

The throwaway reference app of 2026-11-14 also used `ListView`; what it lacked is listed in §3.7.

### 3.5 Theme

Colours are the gallery's (`theme.rs`), light and dark:

| Role | Light | Dark |
| --- | --- | --- |
| background | 247, 247, 250 | 14, 14, 18 |
| surface | 255, 255, 255 | 24, 24, 30 |
| surface_pressed | 232, 232, 240 | 40, 40, 50 |
| on_surface | 24, 24, 32 | 236, 236, 244 |
| on_surface_muted | 92, 92, 108 | 164, 164, 180 |
| primary | 79, 70, 229 | 165, 180, 252 |
| on_primary | 255, 255, 255 | 17, 17, 60 |
| primary_pressed | 55, 48, 163 | 129, 140, 248 |
| outline | 208, 208, 220 | 62, 62, 76 |
| danger | 185, 28, 28 | 248, 113, 113 |
| scrim (alpha) | 0, 0, 0, 82 | 0, 0, 0, 153 |

Type scale (size in sp in the twin, dp in the gallery, equal at font scale 1.0; line height as a multiple of the size, set with `TextView.setLineHeight`, `includeFontPadding = false`): Title 22 / 1.25, Headline 18 / 1.25, Body 16 / 1.3, Label 14 / 1.3, Caption 12 / 1.3; all regular weight. Spacing 4, 8, 12, 16, 24 dp; radii 8, 12, 16 dp and pill. The theme mode (follow system, light, dark) is the Home page's Theme card, as in the gallery.

### 3.6 The footer

The gallery shows a one-line footer below every page with its frame statistics, updated once a second while frames are drawn (`lib.rs` `footer`). That line is re-shaped and re-laid out once a second during every fling: work the gallery does that a twin without a footer would not. So the twin has the same footer: a Caption `TextView`, muted, one line, hidden from accessibility, below the page stack, updated at most once a second while frames are drawn, with "ui -- ms · gpu -- ms" before the first update. It is fed by `Window.addOnFrameMetricsAvailableListener` (platform API 24) on a handler thread of its own. The line shows the last frame's metrics, sampled once a second, as the gallery's shows its last frame (`host.rs` `stats_text`): the per-frame callback only checks a once-a-second gate, and when it is due reads that frame's UI-thread and render-thread times and hands the two numbers to the main thread, which sets the text on the next frame that is drawn anyway, so a new line never causes a frame. The text changes at most once a second; no string is built per frame.

### 3.7 What the throwaway reference app of 2026-11-14 lacked

Reused: one `Activity`, `ListView` with a `BaseAdapter` reusing `convertView`, R8 with `proguard-android-optimize.txt`, the same Gradle and AGP versions, debug signing for release.

Lacked, and the twin fixes:
- It was measured as a **debug** (debuggable) build against our optimised build: the first comparison mixed build types.
- It **built two strings per bind** (`"Row ${position + 1}"`), an allocation per row shown; the gallery builds its strings once.
- Its rows were not the gallery's rows: 85 dp minimum height, 16 dp padding, no divider, no pressed colour, no tap, no swipe, no header line, platform default colours.
- No theme, no dark mode, no top bar, no footer, no other pages, no navigation, so "settled" (open the List page, fling, return home) did not exist in it: it was measured on the list itself.
- No accessibility labels for the script to find, so it was driven by fixed coordinates.

## 4. Page by page

Each twin page has the gallery page's content, strings, sizes in dp and behaviour. Where the platform has no counterpart, the twin either has a hand-written native equivalent, labelled as such in every results file, or the row is listed as "no native counterpart" and left out of that comparison. Nothing is faked: no counterpart that skips the work the gallery does.

### 4.1 Home

The gallery's home screen (`home.rs`) in a `ScrollView`, 16 dp padding, 12 dp between cards: the header (Title "Widget gallery", muted Caption line); the Pages card (a `FlowLayout` of eight Tonal buttons, List … Widgets); the Counter card (a count line, a live region, "+1" Filled and "Reset" Tonal); the Buttons card ("tapped: …" status, Filled, Tonal, Plain); the Type card (the five type roles, the Caption cut with an ellipsis); the Theme card (Follow system, Light, Dark, each with a selected state, and the "system …, showing …" status).

### 4.2 List

Top bar "List"; the header line (Caption, muted, one line, a polite live region): "10000 rows · tap a row, swipe one right to delete", then "N rows · tapped Row K". Then the `ListView` (§3.4): 10,000 rows of 72 dp, each a title (Body, one line) and a subtitle "Item K of 10000 · tap, or swipe right to delete" (Caption, muted, one line), 16 × 12 dp padding, a 1 dp outline divider at the bottom, surface background and surface_pressed while pressed. Tap sets the header line.

- **Swipe right to delete: a hand-written native equivalent.** The platform has no swipe-to-dismiss for list rows (`ItemTouchHelper` is AndroidX). The row is a `FrameLayout` with a danger-coloured backing and the content on top; a horizontal drag past the touch slop is taken by the row (`requestDisallowInterceptTouchEvent`), the content follows the finger (`translationX`); the release commits when past 40% of the width or faster than 1,000 dp/s after 8 dp of travel (the constants of `swipe.rs`), animating out, then removing the item from the adapter's list and calling `notifyDataSetChanged`; otherwise it springs back with `SNAPPY`. A drag to the left is resisted (at most 15% of the width) as the gallery's is.
- Accessibility: each row's `contentDescription` is its title, with a custom "Delete" action (`AccessibilityNodeInfo.AccessibilityAction`), as the gallery exposes a Delete button per row.

### 4.3 Gestures

Top bar "Gestures", a `ScrollView`: the Taps card ("N taps", Tap and Reset); the Long press card, a target that shows "long-pressed" for 1 s after a hold; the drag card "Drag me anywhere" / "I spring back when you let go", which follows the finger anywhere on the page and springs back with `BOUNCY` from the release velocity (platform `VelocityTracker`), capped at 8,000 dp/s.

- **Long press: the platform's.** The twin uses `View.setOnLongClickListener`, whose timeout is the system's (`ViewConfiguration.getLongPressTimeout()`, 400 ms by default and user-adjustable); the gallery waits 500 ms. A native developer uses the platform's; the difference is recorded, and the script holds for 1,000 ms so both fire.

### 4.4 Motion

Top bar "Motion", a `ScrollView`: the Springs card (three lanes SNAPPY, GENTLE, BOUNCY, each a 40 dp primary square with 12 dp corners in a 140 dp track; Toggle moves all three by 100 dp with `Spring.kt`); the Tweens card (four 24 dp tracks with a 24 dp dot, Linear, EaseOut, EaseInOut, Standard, 900 ms each, a `ValueAnimator` per track with the `Easing.kt` interpolator; Run toggles the direction). Springs: hand-written native equivalent (§3.2). Tweens: platform `ValueAnimator`.

### 4.5 Text

Top bar "Text", a `ScrollView`: the Scripts card (Latin, Japanese, Chinese, Korean, Digits, Arabic, each a muted Caption name and a Body sample, the strings of `text.rs` exactly); the Emoji card (the colour line, then faces and hands, ZWJ sequences, keycap, flags); the Mixed card (the long mixed paragraph, wrapping). All `TextView` with the system fonts. The colour line reads "color emoji: yes" when `Paint.hasGlyph` finds the face emoji, "color emoji: no — an emoji could not be drawn" otherwise (the gallery's line comes from its host's report).

### 4.6 Fields

Top bar "Fields", a `ScrollView`: the Fields card with three `EditText`s: Name (`textCapWords`, `actionNext`), Email (`textEmailAddress`, `actionNext`), Password (`textPassword`, `actionDone`, with a 48 dp eye `ImageButton` that shows and hides it; Done clears focus and hides the keyboard); 360 dp of empty space; the Note card: the echo line "name N · email N <text> · note N" (lengths in graphemes, counted with `android.icu.text.BreakIterator.getCharacterInstance()`), and a multi-line Note `EditText` of 3 to 8 lines that scrolls after 8. Field boxes: 48 dp minimum, `RADIUS.m` corners, 16 × 12 dp padding, outline border, primary border when focused (a `GradientDrawable` per state). The password never reaches the echo line.

- The gallery wipes a secret buffer when it is dropped; Kotlin strings cannot be wiped. That is a security difference, not a speed one, and is not measured.
- Cut, copy and paste: the platform's floating text toolbar in the twin, the framework's own menu in the gallery. Not measured in part one.

### 4.7 Plugins

Top bar "Plugins", a `ScrollView`: the Calls card (Device info and Fail, each with a result line); the Slow card (Slow (5 s), Cancel, and the line "not started" / "waiting…" / "done" / "cancelled"); the Events card ("Ticks: N", one a second while the page is shown, restarting from 0 when the page opens again).

- **The honest native counterpart of a plugin call is a direct call.** A native app reads `Build.MODEL` itself; it does not cross a channel. So the twin calls the same platform APIs directly: Device info shows "model · OS version · app version" from `Build.MODEL`, `Build.VERSION.RELEASE` and the package's version name, read on the main thread as `DemoPlugin` does; Fail shows a fixed error text of the same shape as the gallery's `Debug` text (code 7, "demo failure"); Slow posts a `Runnable` 5 s later on a main-thread `Handler` and Cancel removes it; Ticks posts every second while the page is attached. This comparison therefore measures the **plugin channel's overhead** (codec, queue, JNI, the Rust side) against none, which is exactly the framework's cost for a plugin call. The results file says so.

### 4.8 Drawing

Top bar "Drawing", a `ScrollView`:
- **Line chart:** a custom `View` with `onDraw` on `Canvas`, 160 dp tall: four grid lines in outline, the "1.0" and "0.0" labels right-aligned (Caption, muted), a polyline 2.5 dp wide in primary (one `Path`, rebuilt only when the data changes) and a 7 dp dot at each of the 12 points. The data comes from the same xorshift32 series as `drawing.rs` `series(seed)` (ported, with a unit test against the values the gallery's tests use). "New data" changes the seed and calls `invalidate()` only (a repaint, never a relayout), as the gallery's canvas repaints without layout.
- **Shapes:** four 64 dp custom views: filled (round rect, `RADIUS.m`), stroked (2 dp), shadowed (an inset round rect over `Paint.setShadowLayer`, alpha 70 light / 160 dark, offset 3 dp, blur 3 dp, then the surface fill and a 1 dp outline), clipped (a circle clipped to its top half with `clipRect`, then a 2 dp line at the cut).
- **Icons:** every bundled icon at 24 dp in on_surface and at 32 dp in primary, in two `FlowLayout`s with 8 dp gaps, each an `ImageView` with a vector drawable and `contentDescription` = the icon's Lucide name. The drawables are generated by `benchmarks/android-views/tools/gen-drawables.ts` (Bun, no package) from the path data already in `crates/framebind-widgets/src/icons.rs` (24 × 24 view box, stroke 2, round caps and joins), the same outlines the gallery draws; the files are checked in, and the script has a `--check` mode the plan's checks run so a changed icon set fails until they are regenerated. A vector drawable is what a native developer uses for these icons (Android Studio's Vector Asset tool makes the same thing).

### 4.9 Widgets

Top bar "Widgets", a `ScrollView`, and the page's snackbar area:
- **Icons card:** a Star icon (labelled), an Info icon in primary (decorative), and three 48 dp icon buttons Add (Plain variant), Edit (Tonal), Delete (Filled), counting taps into the card's status.
- **Progress card:** a 4 dp determinate bar and the "0%" … "100%" / "unknown" status; Spinner toggles a spinner with "Loading…"; Step moves the bar by 25% (from full back to empty); Unknown makes it indeterminate.
  - **Native counterpart (decision 6):** the platform `ProgressBar` (horizontal style, tinted primary on surface_pressed, 4 dp; and the small circular indeterminate style for the spinner). The platform's spinner and indeterminate bar animate every display frame; the gallery's step on a frame clock (8 steps a second for the spinner, 32 for the bar sweep, `progress.rs`) and draw nothing in between. That is a design difference, measured as it is: the verdict row says "design differs: stepped against every frame". A second, like-for-like row uses a hand-written stepped twin (an 8-dot `View` and a stepped bar that `postInvalidateOnAnimation` only at step boundaries), selected at launch by the intent extra `--ez stepped true` so the page's layout is the same in both runs.
- **Dialog card:** "Open dialog" shows the platform `AlertDialog` (`Theme.DeviceDefault` dialog theme) "Delete note?" with the sample text, Cancel and Delete; Delete shows the snackbar "Note deleted" with Undo. **The platform dialog is a separate window with its own surface; the gallery's dialog draws in its one surface.** The script reads frames from both of the twin's layers while the dialog is open (§5.4), and memory is read with the dialog closed.
- **Snackbar card:** "Show snackbar" ("Saved", 4 s) and "With action" ("Archived", Undo, 10 s). **Hand-written native equivalent:** the platform has no snackbar (Material's `Snackbar` is a library; a `Toast` is a system window with no action and a fixed duration). The twin's snackbar is a view at the bottom of the page's `FrameLayout`, at most 560 dp wide, sliding in and out with a spring, a polite live region, swiped down 32 dp to dismiss, with the gallery's timings.
- **From an outside crate:** the strength meter (a custom `View`, four segments, "Stronger" steps it from 0 to 4 and back), the sparkline of the sample week (a custom `View`), the device badge (the model, from `Build.MODEL` directly, as in §4.7). In the twin these are ordinary custom views: the "outside crate" point (built from the public API) has no native meaning, so this card is compared as custom drawing only.

### 4.10 Summary of counterparts

| Gallery feature | Twin | Kind |
| --- | --- | --- |
| Virtual list, 10,000 rows, fling | `ListView` | platform |
| Swipe row (delete) | hand-written row swipe | hand-written native equivalent |
| Navigator push and pop, slide and dim | view stack with `Spring.kt` | hand-written (the platform's activity transitions are a different structure, §3.1) |
| Springs (Motion, drag card, snackbar) | `Spring.kt` | hand-written (`SpringAnimation` is AndroidX) |
| Tweens and easings | `ValueAnimator` + interpolators | platform |
| Text, mixed scripts, emoji | `TextView` | platform |
| Text fields, secret field | `EditText` | platform (no wipe: §4.6) |
| Plugin channel calls and events | direct platform calls | platform; measures the channel's overhead |
| Canvas (chart, shapes) | custom `View.onDraw` | platform |
| Icons | vector drawables | platform |
| Spinner, progress bar | `ProgressBar`; stepped variant | platform; hand-written like-for-like row |
| Dialog | `AlertDialog` | platform (separate window) |
| Snackbar | hand-written view | hand-written native equivalent |
| Footer statistics line | `TextView` fed by frame metrics | platform |

No gallery feature is left with "no native counterpart" in part one: each has a platform or a hand-written equivalent. The hand-written ones are labelled in every results file, so a reader knows the native column there is our Kotlin, not the platform's.

## 5. Fairness, both ways

### 5.1 The rule

Both apps are written to be as good as their platform allows, built in release, compiled the same way, run on the same phone in the same state, driven by the same input, and read through the same system counters. Where an advantage cannot be removed, it is written down here and in every results file it touches. Nothing in this design aims at a verdict.

### 5.2 Advantages and handicaps, and what is done about each

| # | Where | Favours | What is done |
| --- | --- | --- | --- |
| 1 | The gallery's activity runs with hardware acceleration off; the twin's on | gallery memory (no HWUI GPU context, about 10 MB on this phone) | **Recorded, not neutralised.** It is the gallery's design (it draws its own surface); turning the twin's off would cripple it. Results show it under "conditions". |
| 2 | Build types | whichever was optimised (the first comparison: ours) | Release against release: the gallery's `scripts/build-android.sh release` (`lto`, `codegen-units = 1`, `opt-level = 3`, `strip`) and the twin's `assembleRelease` (R8, `proguard-android-optimize.txt`, shrunk resources). The gallery's own Kotlin also goes through R8. |
| 3 | ART compilation of Kotlin | gallery (the twin is all Kotlin; a fresh sideload runs partly interpreted) | Decision 4: `cmd package compile -m speed -f` for both before each set of runs; the compile filter is read back (`dumpsys package dexopt`) and recorded. |
| 4 | Text: the gallery maps the system fonts from `fonts.xml` and shapes with its own stack; the twin uses the platform's | either | Both use the same system font files. Whether the platform's default sans-serif on this phone is the font the gallery maps first is **(to verify)** (probe 11); if not, the twin sets the same family by name and the results say so. |
| 5 | Font size units | none while both apps run at the same scale | The twin uses sp, the gallery dp scaled by the font scale; the two follow the same scale. Font scale and display size are recorded with every run, the same for both apps (the test phone runs at 0.9); they never refuse a run, and `summarise` gives no verdict for a set whose two apps ran at different ones. |
| 6 | Refresh rate | the app run at the lower rate draws fewer frames, uses less CPU and battery | Recorded per window (probe 1). The gallery's Vulkan surface makes no frame-rate vote; the twin's views may get toolkit or vendor voting. Decision 5 if they differ. |
| 7 | Accessibility services | the gallery builds its AccessKit tree only while accessibility is on | Recorded per run (bound services). On the test phone a vendor accessibility service was bound during the P1 device check; that it is bound all the time is **(to verify)** by probe 8. If so, the gallery's tree is live in every run, as the twin's node info is always available. The script never runs `uiautomator dump` inside a measured window (§6.3). |
| 8 | The footer line | twin (no footer would mean less work) | The twin has the same footer (§3.6). |
| 9 | Fling physics | the app that scrolls less per fling | Both apps run the phone's `OverScroller` since the platform fling (D-ANIM-06): the same swipe travels the same distance within 5%. Measured 2026-11-17 (debug builds, medians of three runs, [results](../../benchmarks/results/android/2026-11-17-platform-fling.md)): within 1.4% in distance and 24 ms in the last frame at 212, 424 and 636 dp swipes (the gallery 959.6, 1,931.0 and 2,900.0 dp against the twin's 969.6, 1,917.3 and 2,939.7 dp). Before that the flings did not travel alike on the test phone. Measured 2026-11-16: the gallery followed stock Android's spline (2,353 dp in 1.65 s for a 4,240 dp/s release, 699 dp in 1.0 s for a slower one); the platform list follows the phone maker's tuned `OverScroller`, distance linear in speed (measured on the twin without scrollbars: 212 dp in 0.1 s flings 982 dp, last frame 2.32 s after the release; 424 dp: 1,974 dp, 2.63 s; 636 dp: 2,906 dp, 2.83 s; earlier readings of about 3 s included the scrollbar's fade). A 3 s cadence left only about 0.2–0.4 s of rest after such a fling, so the List window flings every 4 s (§6.5). The maintainer decided the framework uses the platform's own scroller on Android (D-ANIM-06, built, and proven on the phone with debug builds on 2026-11-17; the release comparison is open, R-DX-7). Page windows with flings compare CPU time per presented frame, and `cpu_pct` (with `cpu_ticks`) carries "design differs: frames drawn". |
| 10 | Long-press timeout | none for speed | Platform 400 ms against 500 ms; the script holds 1,000 ms (§4.3). |
| 11 | The dialog is a second window in the twin | twin memory with the dialog open (no extra cost while closed) or gallery | Memory read with the dialog closed (§4.9). Until both of the twin's layers are polled, the frame rows of `page:widgets` and `page:widgets-stepped` carry "design differs: dialog layer" and no verdict. |
| 12 | Stepped spinner and bar | gallery (fewer frames by design) | Two rows: the platform's per-frame `ProgressBar` (verdict "design differs") and a stepped twin (like-for-like) (§4.9). |
| 13 | Plugin calls cross a channel in the gallery only | twin | Recorded as the channel's overhead; that is the comparison (§4.7). |
| 14 | `FLAG_SECURE` | none expected | Both release builds set it (§2.2). |
| 15 | Secret wiping, the framework's text menu | gallery does more work | Not measured in part one (§4.6). |
| 16 | `dumpsys meminfo` and `gfxinfo` run code inside the app process | whichever is read less often | No `dumpsys` that calls into an app runs during a CPU window; memory is read only between windows (§6.4). |
| 17 | Thermal state, battery level, other apps | whichever runs cooler | Runs interleaved and alternating (A, B, then B, A …), the thermal status must be 0 (none) before each run, battery saver off and the battery above 20% (the script refuses otherwise; changed on 2026-11-21 from "above 50%": the level alone slows nothing, battery saver does), brightness and theme recorded with every run, the same for both apps and never enforced (the maintainer keeps the phone's own settings; the recordings show night mode and automatic brightness), Wi-Fi as it is, no other app in front, recorded per run (§6.6). |
| 18 | APK packaging | the gallery's APK holds two ABIs | Size is compared for one phone (arm64 only, §8). |
| 19 | Typeface | either | The twin pins `Typeface.DEFAULT` (the system default sans-serif, the family the gallery's system-font lookup maps) for every role, in one place (`Ui.style`); otherwise `TextView` and `Button` take the device-default theme's text appearances, a vendor family on some phones. The controller confirms the family on the phone (row 4). |
| 20 | Scrollbars | gallery (it draws no bar); removed from the twin | **Parity choice:** the twin's `ListView` and Home `ScrollView` draw no scrollbar, because the gallery draws none and a fading scrollbar draws about 30 frames after every fling that the gallery never draws. A default native list shows a scrollbar: its absence is a missing feature on the framework's side, not a native cost. |
| 21 | Stretch overscroll (platform default since Android 12) | either | Kept, as a native list has it. The script's flings never reach an end of the list, so it does not run in a measured window. |
| 22 | Pressed state inside a scrollable | gallery | Both wait 100 ms before showing a press inside a scrollable, with no frames while waiting (the platform's tap timeout on a delayed message; the gallery's `PRESS_DELAY_MS` in `framebind-core` `gesture/recognizers.rs`, on a deadline the host wakes for). Until 2026-11-16 the gallery asked for a frame on every vsync while it waited (measured: 11 frames in the first 123 ms of a held press against the twin's 1); that was a framework defect found by this comparison and is fixed (rechecked on the phone: 1 frame when the press shows, 1 at the release). **Favours the gallery:** on a quick tap the gallery sends press-on and press-off in the same Up and never draws a press, where the platform shows the pressed state for 64 ms (`PRESSED_STATE_DURATION`), about 2 extra frames per tap. Kept as each platform does it; tap-heavy windows (Gestures, the List row tap) carry a "design differs" note in their results. |
| 23 | The twin's frame-metrics observer (the footer) | gallery | Kept (§3.6): the platform copies each frame's metrics to the observer's own thread, a small per-frame cost the gallery pays in another form (its own statistics). |
| 24 | Content capture | none (off in both) | Off in both: the gallery's host turns it off, and so does the twin, so neither reports view text to the content-capture service. |

### 5.3 What "release" means for each

| | Gallery | Twin |
| --- | --- | --- |
| Command | `scripts/build-android.sh release` | `scripts/compare.sh build` (runs `android/gradlew -p ../benchmarks/android-views assembleRelease`) |
| Code | Rust `--release` profile; Kotlin through R8 | Kotlin through R8 |
| Signing | debug key (local install) | debug key (local install) |
| `FLAG_SECURE` | on | on |
| Debuggable | no | no |

### 5.4 Frame time: what is compared

"Frame time" means two different things, and only one can be compared across the two apps:

- **Presentation timing, seen by the system (compared).** When each new buffer of the app's layer reached the screen. From it: frames presented in the window, the present-to-present interval (average and 99th percentile), and missed refreshes (intervals longer than 1.5 × the refresh period). Together with CPU ticks over the same window this gives **CPU time per presented frame**, the comparable cost of a frame.
- **Work per frame, seen by each app (not compared).** The gallery's `frames=` line (`ui_avg_us`, `ui_p99_us`, `render_avg_us`, `render_p99_us`: UI-thread and render-thread CPU time per frame, from `crates/framebind-android/src/statistics.rs`) and the twin's frame metrics (`dumpsys gfxinfo <package> framestats`, the HWUI stages). Each is kept as that app's internal second measure, recorded next to the compared columns, never set against each other: they time different stages.

#### Frame statistics: bursts, rest gaps and the input clock

A page window holds bursts of frames (a fling, a tween) separated by rests in which neither app draws. Counting a rest as one long interval would read as a missed refresh and inflate the average, so `compare.sh` classifies every present-to-present interval d, judged against the refresh period p of its later frame (the period line of the first `--latency` poll that saw that frame presented; the period line is the panel's mode at the time of the poll, which drops to 60 Hz about a second after the last frame):

- **In a burst:** d ≤ 1.5 p.
- **Rest gap:** d > 1.5 p, from frame a to frame b, with a scripted input's DOWN in (a + L, b + T], or the UP of an input that does not move (a tap, a hold, a key, typed text) there; L = T = 60 ms cover the input clock's uncertainty. It ends a burst and is reported (`rest_gaps`, `rest_ms_total`, `rest_ms_max`) without a verdict, whatever its length. The UP counts because nothing draws during a 1 s hold between the press showing and the release. **Limits of this source:** a freeze during a hold cannot be told from that rest, and a stall that starts well before an input cannot be told from a rest. A DOWN within L of the frame before is not a rest: a late frame right after a touch during motion stays a missed refresh or a stall (the recordings' smallest lead from the last frame to the next DOWN is 211 ms).
- **Input paced:** two refreshes long (round(d / p) = 2, d ≤ 2.5 p) and inside the span of a scripted gesture that moves (a swipe or a drag), [DOWN − T, UP + 40 ms + T], 100 ms past the UP. `input swipe` sends a MOVE about every 16 ms, and both apps draw one frame per event while the finger moves; in the recordings the last two-refresh intervals end at most 42 ms after the UP, and the fling's first frames after that are judged. Reported as `input_paced`; not a missed refresh and left out of the average, p99 and maximum. A tap or a hold paces nothing, and a longer interval inside a drag stays a miss or a stall. Every input-paced interval in the recordings is 16.30–16.88 ms. (With the span ending at UP + T alone, inputs placed 40 ms early would lose 7–11 of the recorded windows' paced intervals; with UP + 40 ms + T all are kept under ±40 ms shifts.)
- **Hold timed:** entirely inside a hold's span [DOWN − T, UP + T]. While the finger stays, what draws is the app's own timers (the press at about 100 ms, the long-press at the platform's 400 ms or the gallery's 500 ms): a design difference (§5.2 row 10), not jank. Counted as `hold_timed` (information), not a stall or a missed refresh, and left out of the average, p99 and maximum. A hold rests twice (at its DOWN and its UP), so it adds one rest to the bursts its page declares.
- **Stall:** d > G = 250 ms with no input in it. It ends a burst, counts as a missed refresh and is reported as `stalls` (judged, floor 1). A long stall is never dropped. An input record that could not be placed may explain one such gap (then a rest gap, and `gaps_unexplained` counts it). `gaps_unexplained` is also the difference between the rests seen and those the page's declared bursts and holds expect, either way: fewer rests mean two bursts merged (a fling that outlasts the cadence).
- **Missed refresh:** any other d > 1.5 p. It stays in its burst and in the average, p99 and maximum. `missed_vsyncs` adds round(d / p) − 1 for each missed refresh and stall, so a 100 ms jank counts 11 and a 17 ms hiccup 1.
- **Slow at a burst's start:** the missed refreshes among the first 8 intervals of a burst that follows a rest gap of 1 s or more (the window's first burst follows the quiet wait before the window) are also counted on their own information row, `slow_at_burst_start`. They are not excluded: a 16.6 ms interval while the panel is still at 60 Hz cannot be told from a missed refresh at 120 Hz with this source, and the first frames of an animation are where real jank happens, so hiding them would be wrong; the extra row shows how many of the misses could be the panel. (The gallery's recorded Motion window: 8 missed refreshes, all 8 at a burst's start.)

Also per window: `bursts`, `motion_ms` (the time inside bursts), `render_hz` (from the median interval inside bursts, input-paced ones included). The **input clock** places each input on SurfaceFlinger's clock (CLOCK_MONOTONIC): each input runs in one adb call, after the phone checks the focus itself, with `/proc/uptime` before and after it and, for gestures and keys, the dispatcher's `RecentQueue` from `dumpsys input`; an event's time is the dump's time minus its age, and `/proc/uptime` (BOOTTIME) converts with the offset Realtime − Uptime of `dumpsys meminfo 1`'s header. Each record carries its kind and duration: touches read MotionEvents and keys KeyEvents; the queue keeps 10 events, so when a long gesture (a 300 ms drag, a 1 s hold) has lost its DOWN, DOWN = UP − the duration; typed text does not use the queue and spans the command. A record that still cannot be placed falls back alone, not the window, and the window's `input_clock` is then 0. Each record's uncertainty is half the time between the uptime lines around the dump plus 10 ms; the window's largest is recorded (`input_clock_err_ms`), and a window above T is invalid. Typed text's uncertainty is its command's span (`input_text_err_ms`, information): a long text takes hundreds of ms, which would otherwise invalidate every Fields window. A record without a kind is an error and is not placed. The offset is read before and after each run; a change of more than 2 ms (the phone slept) or an unreadable offset makes the run invalid. Without the clock, every interval over G is taken as a rest gap and the gaps beyond the bursts the input declares are reported as `gaps_unexplained`. With the clock, frames are counted between the window's two `/proc` reads. Frames lost between two polls (a full ring sharing no frame with the previous poll) make the run invalid: `summarise` leaves it out. The `--timestats` total of the layer (every record of the layer summed: one record per display and render rate) is the cross-check: when it differs from the joined count by more than 3 frames or 2%, the run's frame rows are left out (`frames_mismatch`).

### 5.5 Frame-time sources (candidates)

| Source | What it measures | Works for | Limits |
| --- | --- | --- | --- |
| `dumpsys SurfaceFlinger --latency <layer>` | Per frame of one layer: desired present, actual present, frame ready (ns), for the last ~128 frames; the first line is the refresh period | Any layer that queues buffers, so both apps **(to verify for the gallery's window surface on Android 16)** | A ring of about 128 frames: about 1 s at 120 Hz, so it must be polled (every 0.5 s, joined by timestamp) or cleared (`--latency-clear`) and read within a second. Needs the exact layer name. Some layers report zeros. |
| `dumpsys SurfaceFlinger --timestats` (`-enable`, `-clear`, `-dump`, `-disable`) | Per layer: total frames, missed and janky frames, histograms of present-to-present and other intervals | Any layer the service records **(to verify: which layers it records, the bucket width)** | Histograms, so the 99th percentile has the bucket's resolution (expected 1 ms at short intervals); global state on the phone, turned on and off by the script. |
| `dumpsys SurfaceFlinger --frametimeline` (`-jank`, `-all`) | Per display frame and per surface frame: expected and actual times, jank type | Apps with a vsync id from `Choreographer` (the twin); the gallery's frames may show without predictions **(to verify)** | A small ring of recent display frames; text format not documented as stable. |
| `dumpsys gfxinfo <pkg> framestats` | HWUI stages per frame (input, animation, traversal, draw, sync, GPU), the last 120 frames, and a summary with percentiles | **The twin only.** The gallery uses no HWUI renderer, so it should report no frames **(to verify)** | Not comparable with the gallery; kept as the twin's internal measure. |
| Perfetto `android.surfaceflinger.frametimeline` | The same data as the frame timeline, complete, in a trace | Both apps, as far as the frame timeline knows them | Needs `trace_processor_shell` on the Mac to read the trace: a new tool (decision 7). |
| The gallery's `frames=` line | UI and render thread time per frame over the last 120 frames, once a second | The gallery only | `frames=120` is the window's cap, not a rate; a line appears only after about a second of unbroken frames (§11). |

**GPU time per frame (added 2026-11-30, the maintainer's request; no verdict, the two numbers measure different things).** The test phone has no GPU power counters, so GPU time per frame is the GPU measure. The scenario `page:list-gpu` runs the List page's flings (§6.5) and records `gpu_p50_ms`, `gpu_p90_ms` and `gpu_p99_ms` with the window's `frames` and the gallery's `gpu_samples` as information. The twins' values are the `<N>th gpu percentile: <M>ms` lines of `dumpsys gfxinfo <pkg>` (present since about Android 10; line format from memory of the Android source, not yet seen in a recording on the test phone, and the recorded `gfxinfo-twin.txt` is trimmed). HWUI's GPU draw time (`FrameInfo::gpuDrawTime()`) runs from the swap call to the GPU fence, so it includes the queue wait and the clock ramp-up, over every frame, in 1 ms buckets. The gallery's values come from its frame report: `debug.framebind.renderer=report=1` is set before its launch and cleared after the scenario, and the `report … gpu_ns=…` log lines (about one frame a second while it draws, so about 10 to 20 samples a window; `gpu_ns=--` skipped) give GPU execution time between timestamps in its own command buffer, as nearest-rank percentiles: p99 is the largest of the N samples, and p90 too when N is under 20. The bias favours the gallery (its number leaves out the wait HWUI's includes), so the three rows get "design differs: measured differently" instead of a verdict (§7.2), both numbers are shown, and the summary says so under the table heading. Flutter has no gfxinfo, so the measures are absent for it.

**The frame report is off in every gallery scenario (2026-11-30, the maintainer's decision).** The gallery app turns its frame report on itself (`with_frame_report(true)` in `crates/framebind-gallery-android/src/lib.rs`), so its GPU timestamps, and occlusion queries on depth frames, ran in every gallery run while the twins paid nothing. `compare.sh` now sets `debug.framebind.renderer=report=0` before the gallery's launch in every scenario (launch, settled, rest, background, every page, battery) and `report=1` only in `page:list-gpu`; the property must be empty at the start, is read back after each write and is cleared on every exit. **Gallery results recorded before 2026-11-30 ran with the report on:** the gallery paid the timestamps' cost and the twins did not, so those results are conservative for the gallery.

### 5.6 Recommendation

**Primary: `dumpsys SurfaceFlinger --latency <layer>`, polled every 0.5 s during the window and joined by actual-present timestamp.** It gives exact timestamps for every presented frame of either app's layer, from one system service, in a text format the script can parse with `awk` and test against recorded output. **Cross-check and fallback: `--timestats` per layer** (no ring limit; coarser percentiles). If both fail for the gallery's layer, stop and bring decision 7 back to the maintainer. The gallery's `frames=` line and the twin's `gfxinfo framestats` stay as internal measures (§5.4).

The probes of §6.4 confirm this before the script is built; their recorded output becomes the test fixtures of `scripts/compare-test.sh`.

## 6. The measuring method

### 6.1 One script

`scripts/compare.sh` (bash, like `measure.sh`, sourcing `measure.sh` with `MEASURE_SOURCE_ONLY=1` for its parsers and its focus check). `measure.sh` reads its first argument before the source-only return and exits on anything but `debug` or `release`, so `compare.sh` sources it with an explicit argument (`MEASURE_SOURCE_ONLY=1 source scripts/measure.sh debug`); its `require_focus`, `meminfo` and `gpu_mem` read the global `pkg`, which `compare.sh` sets to the current app's package before each call. Usage:

```
scripts/compare.sh build                       build the twin (release); the gallery is built by build-android.sh
scripts/compare.sh run <scenario> [--runs N] [--apps gallery,twin] [--variant release|debug]
scripts/compare.sh summarise <raw.tsv>          medians, spreads and verdicts as a results table
```

Scenarios: `launch`, `settled`, `rest`, `background`, `page:<name>` (one per page, §6.5), `battery`, `size`, and `all` (every scenario but `battery`, `page:list-gpu`, `page:feed`, `page:sheets` and `page:transition`). `page:list-gpu` (§5.5) and the heavy screens `page:feed`, `page:sheets` and `page:transition` (§6.5) are named on the command line (added 2026-11-30). Each app is described by one profile in the script: package, activity, APK path per variant, layer-name pattern (from probe 2).

The script never installs over the phone without being asked: `run` installs both APKs at the start (`adb install -r`, then decision 4's compile step, which `--no-compile` skips, for the debug validation run of plan task 4, whose baseline was taken without it), refuses to run with more than one device unless `ANDROID_SERIAL` is set, and on any exit force-stops both apps, resets the battery state if it changed it, disables timestats if it enabled them, and deletes any file it wrote on the phone.

### 6.2 The states, one definition for both apps

All readings are the app's process (`pidof`), the app in front unless the state says otherwise, portrait, with the phone's own theme, brightness, font scale and display size (recorded, the same for both apps, never enforced).

| State | Definition | Read |
| --- | --- | --- |
| **launch** (cold start) | `am force-stop`, 2 s, then `am start -W -n <pkg>/.MainActivity`. | Start-up time: `TotalTime` and `WaitTime` from `am start -W` (on the test phone the first presented frame on each app's layer came 23 ms (gallery) and 33 ms (twin) after the "Displayed" line, so `TotalTime` measures both alike). Memory 2 s after the start returns ("just launched"). Repeated 10 times per app, interleaved. |
| **settled** | From launch: wait for quiet; open the List page (tap "List" by label); wait for quiet; three flings (§6.4); wait for quiet; Back; wait for quiet plus 3 s. The app is on its home screen, with the List page's state freed. | Total PSS, EGL mtrack, GL mtrack, Native heap, Java heap (`dumpsys meminfo`), GPU memory (`dumpsys gpu --gpumem`). |
| **at rest** | From settled, 60 s with no input and no `dumpsys` call into the app. | CPU ticks over the 60 s; frames presented on the app's layer over the 60 s (expected 0 for the gallery); memory after the window. |
| **background** | From settled, `input keyevent KEYCODE_HOME`, 10 s. | Memory as in settled; CPU ticks over the next 30 s. |
| **active** | A page's scripted interaction (§6.5), in a window of fixed length that starts at the first input and ends when the window's time is up. | CPU ticks over the window; frames presented, present interval average and p99, missed refreshes (§5.4); CPU time per presented frame. Internal measures alongside. |
| **battery** | (Changed 2026-11-21: no reset since then; a before and after difference.) `dumpsys battery unplug`, read `dumpsys batterystats --charged <pkg>`, then 1 min of List flings (one every 3 s) and 1 min at rest, read again, then `dumpsys battery reset`. One app per run, interleaved, three runs each; also for the Compose and Flutter twins. On phones that list `android.hardware.power.stats.IPowerStats/default` (Pixel 6 and newer), that service's full output is saved raw before and after, beside the raw file (`<raw without .tsv>-powerstats-<app>-run<N>-before.txt`, `-after.txt`), not parsed. | Estimated power per app UID, after minus before (`dumpsys batterystats --charged <pkg>`: the app's mAh and its CPU part, the `cpu=` that starts the line after the UID line on Android 16; a UID with no line before counts as 0; a negative difference, a reset in between, is an error and no row; the screen's share is not on the app's lines and is not recorded). |

"Quiet" means no new presented frame on the app's layer for 2 s (read from the primary frame source, §5.6), at most 30 s; the gallery's `frames=` line is no longer needed to detect it, so the same rule works for both apps.

### 6.3 Driving both apps the same way

- **By label, not focus order.** Every tap goes to the centre of the bounds of the node whose `text` or `content-desc` equals the label (the gallery's labels are in `content-desc`, through the accessibility bridge; the twin's buttons carry `text`). Bounds come from `uiautomator dump` (written to standard output with `adb exec-out uiautomator dump /dev/tty`, or to a file on the phone that the script deletes right after, whichever probe 9 shows to work). A dump is taken **only before a measured window**, never inside one, and the script waits for quiet after it.
- **Fixed geometry for gestures.** Flings and drags are `input swipe` with coordinates from the screen size (`wm size`), the same for both apps: fling = x at half the width, from 3/4 to 1/4 of the height, 100 ms (as `measure.sh`).
- **The focus check before every input**, from `measure.sh` (`require_focus`): the script stops if the app is not the focused window.
- **Back** is `input keyevent KEYCODE_BACK` for both.
- Tab and Enter (what `measure.sh` uses today) are not used: they depend on the gallery's focus order and leave it in keyboard mode, which the twin would not be in.

### 6.4 Probes the controller runs before the script is built

Run on the test phone with the current gallery debug APK installed and in front; the twin's half of probes 1, 2, 3 and 6 is run when the twin exists (plan task 4). The exact commands are in plan task 1, in fenced blocks (the single source; a table cell cannot hold a shell pipe safely). Each probe's output is saved (with nothing in it that shows user text) as a fixture for `scripts/compare-test.sh`.

| # | Probe | Look for |
| --- | --- | --- |
| 1 | SurfaceFlinger's active mode during a fling of each app; the `peak_refresh_rate` and `min_refresh_rate` settings | The active refresh rate while each app flings. Same for both (expected 120 Hz) or not (decision 5). |
| 2 | `dumpsys SurfaceFlinger --list`, filtered to `dev.framebind` (each app in front) | The exact name of the layer that carries the app's buffers (for the gallery, the window's own layer, since it takes the window's surface; for the twin, the window's layer, plus a second one while the dialog is open). |
| 3 | `--latency-clear`, one fling, `--latency` on that layer; two polls 0.5 s apart | First line: the refresh period in ns. Then rows of three ns timestamps with a non-zero actual present (column 2); about 127 of them after one fling at 120 Hz; the two polls overlap by timestamp. Works for the gallery's layer: yes or no. |
| 4 | `--timestats -enable -clear`, one fling, `-dump`, `-disable` | A record for each app's layer (total frames, missed frames) and its present-to-present histogram; the bucket width. |
| 5 | `--frametimeline -all` after a fling | Whether the option exists on Android 16; whether the app's surface frames appear with expected and actual times. |
| 6 | `dumpsys gfxinfo <pkg> reset`, one fling, `framestats` | "Total frames rendered: 0" or no frame rows for the gallery (expected). |
| 7 | `perfetto --query` for the frame timeline data source; `trace_processor_shell` on the Mac | Whether the data source exists (decision 7); the Mac tool is expected to be missing. |
| 8 | `dumpsys accessibility`: bound and enabled services, touch exploration | Which services are bound (expected: the vendor's service, touch exploration off), and that a `uiautomator` dump leaves them unchanged. |
| 9 | `uiautomator dump` to standard output (`adb exec-out … /dev/tty`), or to a file on the phone deleted at once | The List button's node and its `bounds`, in `content-desc` or `text`. |
| 10 | `dumpsys thermalservice` | The thermal status number (0 = none) and the line format. |
| 11 | `/system/etc/fonts.xml` (and `font_fallback.xml` if present); the gallery's `fonts=` log line | Which file the default `sans-serif` family is, so the twin uses the same (§5.2 row 4). |
| 12 | `dumpsys package dexopt` (or `pm art dump`) for the gallery | The compile filter and its line format, for the check after `cmd package compile -m speed -f`. |
| 13 | `getconf CLK_TCK`; `/proc/<pid>/stat` fields 14 and 15 | Ticks per second (expected 100); utime and stime. |
| 14 | `dumpsys batterystats --charged <pkg>` | The line format that holds the app's estimated mAh on Android 16. |

### 6.5 Each page's scripted interaction

Every window is fixed length, so the two apps are compared over the same time. Labels are the visible strings; each tap waits for its effect to start.

| Page | Window | Interaction |
| --- | --- | --- |
| List | 40 s | Ten flings up, one every 4 s (with 3 s, a twin fling of 2.8 s left only 0.2–0.4 s of rest before the next input, §5.2 row 9); then the second window of 10 s, on a fresh List page: tap "Row 3", swipe a row right (from 10% to 80% of the width at the row's centre, 150 ms), so one delete. |
| Feed (`page:feed`, added 2026-11-30; not part of `all`) | 40 s | The heavy-screen twin of List: the gallery's card feed (scene S2) against the Compose or Flutter twin's Feed page (the platform-views twin has none, and the run refuses it). The gallery opens on the feed through the lab property `debug.framebind.renderer=report=0,open=s2`, the twins through the intent extra `--es open feed`; a UI dump before the window must hold "Card 1" or the run stops. Ten flings, one every 4 s, 60% to 40% of the height over 300 ms (the swipe of `battery-ab.sh`'s feed workload: shorter and slower than the List's, so one fling stays inside the feed's range), forward and back in turn. No second window. Its frame, CPU and memory rows and verdicts are the List's. |
| Sheets (`page:sheets`, added 2026-11-30; not part of `all`) | 40 s | Compose or Flutter only (the platform-views twin is refused). The card feed under an opaque sheet over its lower 60% ("Sheet", a line of text, a button "Done"); "Done" opens a dialog ("Fixture dialog", one button "Close"). The gallery opens on it with `report=0,open=s3`, the twins with `--es open sheets` after `am force-stop`. A UI dump before the window must hold "Done"; "Close" is found in a second dump taken after tapping "Done" (the dialog is another window in the Compose twin) and tapped to put the page back. Ten cycles, one every 4 s: tap "Done", 2 s, tap "Close", 2 s. Frame, CPU and memory rows and verdicts as List. |
| Transition (`page:transition`, added 2026-11-30; not part of `all`) | 40 s | Compose or Flutter only. The card feed; each card's "Open" pushes a text page and system Back pops it. The gallery opens on it with `report=0,open=s7`, the twins with `--es open transition` after `am force-stop`. The dump must hold "Card 1" and an "Open"; a dry cycle before the window (the first "Open", Back) must leave "Card 1" showing. Ten cycles, one every 4 s: tap the first "Open" (the topmost in the dump), 2 s, `input keyevent BACK`, 2 s. No `uiautomator` runs inside a window (§6.3), so the window checks only the focus before each input (a Back that left the app stops the next input) and a dump after the window must show "Card 1" again, or the run stops with an error and records no rows. |
| Gestures | 20 s | Tap "Tap" five times, 1 s apart; hold the long-press target 1,000 ms; drag the card from its centre 300 px down and right in 300 ms and release (spring back), three times, 3 s apart. |
| Motion | 20 s | "Toggle" five times, 2 s apart (springs settle); "Run" five times, 2 s apart (900 ms tweens). |
| Text | 15 s | Open (the shaping of every script is in the push); two flings down and two up, 3 s apart. |
| Fields | 25 s | Tap Name, type `abc%sdef` with `input text` (`%s` is how `input text` sends a space) (fixed ASCII sample, not user data), Next, type an email sample, Next, type a password sample, Done; tap Note, type a 60-character sample. Keyboard memory and frames included; the samples are fixed strings in the script. |
| Plugins | 20 s | Device info, Fail, Slow then Cancel after 2 s; the rest of the window idle (ticks only: one frame a second expected). |
| Drawing | 15 s | "New data" five times, 2 s apart; one fling down over the icons. |
| Widgets | 30 s | Each icon button once; Step four times; Spinner on for 5 s, off; Unknown for 5 s; Open dialog, Delete (snackbar, wait 4 s); Show snackbar (wait 5 s). The stepped variant: the same with `--ez stepped true`. |

### 6.6 Conditions recorded with every run

Phone model, Android version and OS build (`ro.build.fingerprint`), build id of each app (version name, the Git commit from `git rev-parse --short HEAD`, dirty or not), compile filter, refresh rate seen during the window, thermal status before and after, battery level and charging state, brightness setting, font scale and display size, theme, bound accessibility services, time of day. Font scale and display size are recorded, never required to be a given value. The script refuses to start a run with the battery at or below 50%, and with the thermal status above 0 and waits (up to 5 minutes, checking every 15 s) for it to fall.

## 7. Results

### 7.1 Files

- `benchmarks/results/android/raw/<date>-<scenario>.tsv`: one row per run and measure: date, app, variant, run number, scenario, measure, value, unit, then the conditions of §6.6. Machine-made, checked in (small: a few hundred rows a set).
- `benchmarks/results/android/<page>.md` for each page (`list.md`, `gestures.md`, `motion.md`, `text.md`, `fields.md`, `plugins.md`, `drawing.md`, `widgets.md`) and `app.md` for the whole-app states (launch, settled, at rest, background, battery, size). Each holds a short "what is compared" paragraph (with the counterpart kind of §4.10 and the fairness rows of §5.2 that apply), the conditions, the table, and a "history" list of earlier sets (date, commit, one line).
- `benchmarks/results/android/baselines.md`: the release baselines of both apps (§9).

Table columns:

| Measure | Unit | Native (median) | Native spread | Framebind (median) | Framebind spread | Runs | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |

Rows per page: frames presented; present interval average and p99 (ms); missed refreshes; CPU over the window (ticks and % of one core); CPU ms per presented frame; for the gallery the internal `ui_avg_us`, `ui_p99_us`, `render_avg_us`, `render_p99_us` and for the twin the `gfxinfo` 50th, 90th, 99th percentiles in a separate "internal measures" table (no verdict).

### 7.2 The verdict rule

Every measure here is lower-is-better. Each app runs N = 5 times per scenario (10 for launch), interleaved. "Spread" is the range (maximum − minimum) over the runs.

- **Level** when the difference of the medians is at most the larger of the two spreads, or at most the measure's floor: 1 MB for memory, 0.1 ms for present intervals, 1 for missed refreshes, missed vsyncs and stalls, 2 ticks for CPU over a window (as a share of one core: 2 ticks over the window), 2 ticks over the smaller frame count for CPU time per frame, 5 ms for start-up time, 0.02 mAh for battery, 1 KB for size. The GPU time percentiles of `page:list-gpu` (§5.5, 2026-11-30) have no floor and no verdict: they read "design differs: measured differently".
- **Sets and pairs.** Raw rows carry an invocation id (the run's start time and the first 12 hex digits of each APK's SHA-256); a table is one scenario, variant and invocation, and invocations are never merged. Runs pair up by run number: when one run of a pair is invalid (§5.4), the pair is left out, and when one has a timestats mismatch, the pair's frame rows are; the heading says how many pairs were dropped.
- **No verdict** below 3 pairs, with unequal run counts, with mixed app versions on a side, or when the two apps ran at different font scales or display sizes (recorded, the same for both apps, never required), or when the set ran on more than one OS build, so a run on another OS (GrapheneOS against stock) is never judged against it. The OS build is shown under each table's heading.
- **Design differs** instead of a verdict, in this order: the frame rows of the widgets pages (the twin's dialog layer is not polled); on self-paced pages (Plugins, one tick a second; Fields, the caret blinking every 500 ms in both apps; widgets-stepped once the dialog layer is polled), `present_avg_ms`, `present_p99_ms`, `missed_refreshes`, `missed_vsyncs` and `stalls` ("self-paced content"); the same interval rows when `input_clock` differs between the sides or between runs, is 0 on every run, or any run has `gaps_unexplained` > 0 ("clock differs"); the interval and per-frame rows when the two apps' `render_hz` differ by more than 10% ("refresh rate"); `missed_refreshes`, `missed_vsyncs` and `present_p99_ms` when the two sides' `slow_at_burst_start` medians differ ("rest length") or their `input_paced` medians differ by more than 10% and at least 3 ("input pacing"); CPU over a page window (`cpu_pct`, `cpu_ticks`) when the frames drawn differ by more than 10% or the window flings ("frames drawn": the two apps' flings do not travel alike, §5.2 row 9).
- Frames presented, the burst and rest rows, the timestats cross-check and each app's internal measures are information. In `rest` and `background` the interval rows and CPU time per frame are information too, while frames presented (floor 1, fewer is better) and the CPU rows are judged. The CPU rows of self-paced pages keep their verdicts. The two heaps are information too (the gallery works in its native heap, the twin in its Java heap); total PSS, graphics and GPU memory are judged.
- **Ahead** when Framebind's median is lower by more than that; **behind** when higher by more.
- A verdict with a fairness note (§5.2) carries it in the row ("ahead; hardware acceleration differs", "design differs: stepped"). On tap-heavy windows (Gestures; the List page's second window, the row tap) the frame and CPU rows keep their verdict with "; pressed state differs" appended (row 22).
- `compare.sh summarise` computes all of this; `scripts/compare-test.sh` tests it on fixed rows.

### 7.3 Feeding the scorecard

`docs/framework.md`'s "Scorecard against the native Kotlin app" is rebuilt from `app.md` and `list.md`, release against release, with one row per D-TEST-09 measure, the verdict from §7.2 and the results file as its source. The debug comparisons of 2026-11-14 move to a "history" line under the table. A new row "Pages compared" links each page's results file with its verdicts in one line each.

## 8. The size a feature adds

**Part one reports whole-app size for one phone (arm64), split by part:** the APK size minus the entries for other ABIs (`unzip -lv`, compressed sizes); within it the native library (`lib/arm64-v8a/*.so`, compressed and uncompressed), the dex files, and resources (`resources.arsc` and `res/`). Both apps, release. This is the `size` scenario.

Per feature is not measurable honestly in part one. The release library is built with `lto = true` and `strip = true`, so symbol sizes are gone, and LTO inlines across crates, so even an unstripped build attributes code only roughly. Part two's method (outline): a release build with stripping turned off through the environment (`CARGO_PROFILE_RELEASE_STRIP=false`, no file change) and the linker's map, grouped by crate and module, for the Rust side; the R8 mapping and `apkanalyzer dex packages` (Android SDK command-line tools, already installed) for the twin's side; and, where a feature is one page, the size of a build without that page, if the maintainer approves the build switch it needs.

## 9. Release baselines (R-DX-5)

- Both apps built in release (§5.3), installed, compiled `speed` (decision 4), and the scenarios `launch`, `settled`, `rest`, `background`, `page:list` and `size` run five times each (launch ten), interleaved.
- `scripts/measure.sh` gains the **settled reading** it lacks: after its idle window it sends Back (focus checked), waits until no `frames=` line has appeared for 2 s and 3 s more, and reads PSS, EGL and GL mtrack and GPU memory again, printed as `pss_settled_kb`, `egl_mtrack_settled_kb`, `gl_mtrack_settled_kb`, `gpu_settled_bytes`, `gpu_settled_mib` on its `SUMMARY` line. The `SUMMARY` line also gains `ui_avg_us` (the median of the captured lines' averages) and takes `ui_p99_us` and `render_p99_us` as the highest of the captured lines, not the last line's. `measure-test.sh` covers the new parsing. `measure.sh` keeps Tab and Enter to open the List page; it remains the framework's quick budget check, and `compare.sh` is the comparison.
- The release baselines are written to `benchmarks/results/android/baselines.md` (both apps, with conditions). AGENTS.md's budget and `status.md` "Measuring" are the controller's to update from it; the report of the plan's last task gives the lines.

## 10. Part two (outline only)

- **Per-feature catch-up.** For each feature in R-DX-7's catch-up list (the list and scrolling, text and text fields, the canvas and lines, icons, the six P2 widgets, gestures and swipe, navigation and Back, the plugin channel, stepped animation), a scenario that isolates it where a page holds several (for example the dialog alone, the snackbar alone, Back alone), a per-feature size (§8), and a results file per feature. A feature whose verdict is "behind" gets a roadmap item with the measured gap.
- **New features from then on** (D-TEST-09): each adds its twin page or scenario and its results file in its own plan.
- **iOS through Mac Catalyst.** A Swift twin at `benchmarks/ios/` (UIKit, matching the gallery's iOS build when it exists, R-IOS-*), the same scenario list driven through XCUITest or `xcrun simctl`-free Mac automation, and the Mac's own counters (Instruments' `xctrace` for frames and CPU, `footprint` or `vmmap` for memory). Every number is labelled a Mac number, repeated on an iPhone when one is available. Its own spec.
- **A second native column** (decision 1): Compose or `RecyclerView`, if the maintainer wants the common-practice native app compared too. **Changed 2026-11-20:** the Compose app is now the standing native comparison on Android, not a second column; the platform-views twin is the frozen reference (decision 1).

## 11. The existing measuring method: what is unreliable

Found while designing this; part one fixes those marked "fixed here".

1. **`frames=120` is not a frame rate.** `statistics.rs` keeps the last 120 frames (`WINDOW`), so the count is capped at 120: at 60 Hz the line still says 120, and dropped frames do not show. `framework.md` reads it as "120 frames a second". Fixed here: frame rate and missed refreshes come from SurfaceFlinger (§5.6); the scorecard's wording is corrected when it is rebuilt.
2. **`ui_avg_us` is UI-thread work, not frame time.** It cannot be compared with any native number. Fixed here: kept as an internal measure only (§5.4).
3. **A `frames=` line needs about a second of unbroken frames**, so a 900 ms tween, a tap, a dialog or a snackbar produces none, and the non-List pages had no frame measure at all. Fixed here (system source).
4. **`measure.sh`'s `pss_idle_kb` and `gpu_idle_mib` are read on the List page**, not in the settled state the budget names. Fixed here (§9).
5. **`measure.sh`'s `SUMMARY` takes the p99 values from the last line only and has no average.** Fixed here (§9).
6. **Tab and Enter depend on the gallery's focus order** and leave it in keyboard mode. `compare.sh` taps by label (§6.3); `measure.sh` keeps them as a quick check.
7. **`dumpsys meminfo` runs code in the app's process**, so CPU read while dumps run is inflated (the Flutter idle figure of 2026-11-14 was "measured while dumps ran"). Fixed here: no dumps inside CPU windows (§6.2).
8. **One run per number** in the earlier comparison, and no record of refresh rate, thermal state, compile filter or accessibility state. Fixed here (§6.6, §7.2).
9. **The native reference was debuggable and allocated per bind** (§3.7). Fixed here.
10. **`adb logcat -c` clears the whole phone's main buffer**, not only the app's lines; harmless for the numbers, but it destroys other apps' logs on the maintainer's phone. `compare.sh` does not clear logs; it reads the gallery's lines after a timestamp (`logcat -T`).
11. **`apk_bytes` is the whole APK with two ABIs**, not the size for one phone. Fixed here (§8).
12. **Battery is a model-based estimate** (`batterystats` from the power profile), not a measurement, and USB stays physically connected. Kept, labelled as an estimate; the screen's share is reported separately and is expected level.

## 12. Threat model and constraints

- **Data.** The twin collects, stores and sends nothing. No network permission, no permissions at all (§2.2), no file writes, `allowBackup="false"`. The fields page holds what the script types (fixed samples) in memory only.
- **Logs.** The twin logs nothing. `compare.sh` reads only the gallery's `frames=` lines (numbers) and system counters; it never saves a `uiautomator` dump (which holds on-screen text) beyond the run, never prints one, and deletes any dump file on the phone at once. The probe fixtures are checked for on-screen text before they are committed; a dump fixture holds only the gallery's fixed labels.
- **The phone.** All device work is the controller's, with the maintainer's go-ahead (AGENTS.md rule 16). The script checks the focus before every input, stops on more than one device, and restores what it changed (battery state, timestats, installed APKs stay but both apps are force-stopped). Phone settings (refresh rate, decision 5) are changed only with the maintainer's go-ahead and restored.
- **Naming.** Everything is under `dev.framebind.*` and `framebind-*`; the twin's label is "Framebind Native Twin". No other product name appears.
- **Dependencies.** None new in the app. JUnit 4.13.2 test-only (decision 3), already used by `:host`. The icon drawables are generated from the Lucide outlines already in the repository (ISC, approved in P2); the twin's `res/` carries the same licence note.
- **Build isolation.** The twin is never part of `scripts/build-android.sh` or the framework's checks; its own checks are listed in the plan.

## 13. Done when (part one)

- The twin builds in debug and release, requests no permission, and shows the home screen and all eight pages with the content of §4, light and dark.
- `scripts/compare.sh` runs every scenario on both apps from one command, its parsers and summariser pass `scripts/compare-test.sh` with the probes' recorded output as fixtures.
- On the gallery's debug build, `compare.sh` reproduces today's numbers (List fling `frames=120` and `ui_avg_us` in 882–936 within 10%, GPU memory 82.4 MiB within 1 MiB, graphics 23,433 + 14,112 KB within 1 MB each, settled PSS within 3 MB of 102 MB) before any new number is trusted.
- Release baselines of both apps are recorded; `measure.sh` reads the settled state.
- One results file per page and `app.md` exist with verdicts; `framework.md`'s scorecard is rebuilt from them.
