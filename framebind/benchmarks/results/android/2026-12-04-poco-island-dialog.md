# The island dialog against the Compose island twin, tuned on the phone: Poco X8 Pro, 2026-12-04

Task 8 of [the island dialog plan](../../../docs/plans/2026-12-03-island-dialog.md), the phone half: the look, the spring's tuning by eye, and `page:sheets-island` against the Compose island twin. The maintainer's word that the phone was free (4:49 PM to 5:41 PM, cable in, Do Not Disturb off). Thermal status 0 throughout.

## The spring, tuned by eye

The maintainer opened and closed the island dialog in the gallery's release build several times at each setting:

| Stiffness (damping ratio 0.7) | First reach of full size | The maintainer |
| --- | --- | --- |
| 600 (the design's proposal) | about 0.13 s | "just too fast" |
| 160 (Apple's "bouncy" spring: 0.5 s response) | about 0.27 s | "better now, but still fast" |
| **100** | about 0.33 s | **"good now"** |

The island is tuned to stiffness 100, damping ratio 0.7; the content's fades (150 ms in, 90 ms out) are unchanged. The maintainer also could not reach the island from the gallery's Home page (only `open=s9` opened it): the gallery's Widgets page gained an "Open island dialog" button beside "Open dialog" for this session (committed with the tuning and its tests in `84a13133`).

## `page:sheets-island`, 3 runs each

`scripts/compare.sh run page:sheets-island --apps gallery,compose --runs 3` (5:33 PM). Builds: the gallery's release build of 5:07 PM (`109d0a50` plus the uncommitted tuning: stiffness 100 and the Widgets page button), the Compose twin's release build of 5:30 PM (the island at stiffness 100, the same spring). Each app opens and closes its island dialog ten times, drawn in its own window. A first attempt at 5:20 PM was refused by `compare.sh` with the battery at 18% (it needs more than 20%). Raw: `raw/2026-12-04-compose-page-sheets-island.tsv`.

| Measure | Compose (median) | Framebind (median) | Verdict |
| --- | --- | --- | --- |
| Frames | 2,023 | 1,681 | |
| Bursts | 20 | 20 | |
| Time in motion | 16,604 ms | 13,812 ms | |
| CPU per frame | 6.601 ms | **4.028 ms** | ahead |
| CPU, % of one core | 32.96% | 16.09% | design differs: frames drawn |
| Present interval, p99 | 8.43 ms | 8.45 ms | design differs: rest length |
| Stalls | 0 | 0 | level |
| Dropped frames (SurfaceFlinger) | 0 | 0 | |

- **Ahead on CPU per frame** (39% less) with no stall and no dropped frame in either app. The twin draws more frames for the same ten opens and closes (its motion runs 2.8 s longer over the window). Both springs end by the same rule: the twin's `visibilityThreshold` is half a physical pixel of the largest edge's travel, the gallery's settle rule (`benchmarks/android-compose/README.md`). The likely cause, not proven, is Compose's duration estimate: Compose ends a spring at the time `estimateAnimationDurationMillis` gives for it to come within that threshold, then snaps, where the gallery steps by frame time and ends on the first frame that meets the rule.
- With [the Test Lab run of the same day](2026-12-04-pixel8-probe5-island.md) (GPU 10.6 against 13.8 mW, on the first spring, stiffness 600), the island reads ahead of the Compose island twin on both CPU and GPU. The GPU on the tuned spring is not measured.

## Not run, and open

- Not run in this session: `scripts/compare.sh run page:sheets --apps gallery,compose` (the platform motion beside the island, context only, design section 13), `scripts/measure.sh release` (settled memory with the island), and probe 8 on the Test Lab Pixel 8 (the frames each app's layer presents and the compositor's work per frame).
- The island's GPU at stiffness 100 is not measured: the Test Lab figures are from stiffness 600.
- Not judged by eye on the phone: the pill against the camera cutout and the status bar, whether the overshoot cap flattens the bounce at its peak (design section 15), dark mode and reduce motion. The maintainer judged the speed only.
- The iOS half of rule 17 (a SwiftUI twin of the island) is open: there is no iOS host.

## Values changed and restored

Recorded at 4:49 PM: both renderer properties and `debug.vulkan.layers` empty, brightness automatic (101), screen timeout 600,000 ms, rotation locked at 0, Do Not Disturb off, airplane mode off, animation scales 1.0, battery saver off, night mode yes, thermal status 0. Changed: the installed gallery (four release builds: the island at 600, then 160 and 100 with the Widgets page button) and Compose twin (the island at 100); the renderer property (`report=0,open=s9` for the first look, then cleared); `debug.framebind.frame_stats` (set and restored by `compare.sh`); SurfaceFlinger's timestats (left enabled, as found). The phone was off the cable for part of the wait for the battery. Read back at 5:41 PM: every recorded setting as before except the automatic brightness level (101, then 81) and the two installed builds.
