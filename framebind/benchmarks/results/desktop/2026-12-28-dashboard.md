# One dashboard in five frameworks, 2026-12-28

The app of [`benchmarks/desktop/SPEC.md`](../../desktop/SPEC.md) in Framebind 0.1.0 (e18f4d8bd), GPUI 0.3.0, Rune (`dev`, e63df0ba87b8), AwAUI 0.3.29 and One 3.27.1, measured by [`benchmarks/desktop/runner`](../../desktop/runner/README.md) on a MacBook Air with an Apple M4, 16 GB, macOS 27.3, 60 Hz. Three runs of each case, the apps taking turns; 260 runs with the warm-ups, none failed.

**The Mac was not quiet:** other programs used the processor in 159 of the runs, so numbers that lie close together say nothing. Raw rows: [`raw/2026-12-28-dashboard.tsv`](raw/2026-12-28-dashboard.tsv).

## Processor time, in seconds

The median, with the smallest and the largest run. 10 s of scrolling, sorting and searching 20 times, 10 s of live numbers.

| Case | Framebind | GPUI | Rune | AwAUI | One |
| --- | ---: | ---: | ---: | ---: | ---: |
| scroll, 1,000 rows | 0.36 (0.34 to 0.37) | 0.54 (0.36 to 0.72) | 0.82 (0.79 to 0.90) | 0.59 (0.55 to 0.72) | 0.49 (0.46 to 0.54) |
| sort, 1,000 rows | 0.04 (0.03 to 0.08) | 0.04 (0.04 to 0.09) | 0.26 (0.25 to 0.27) | 0.06 (0.04 to 0.10) | 0.32 (0.26 to 0.40) |
| search, 1,000 rows | 0.08 (0.04 to 0.08) | 0.09 (0.04 to 0.10) | 0.25 (0.20 to 0.26) | 0.08 (0.05 to 0.09) | 0.41 (0.23 to 0.59) |
| live, 1,000 rows | 0.19 (0.11 to 0.22) | 0.26 (0.14 to 0.29) | 0.45 (0.45 to 0.47) | 0.20 (0.15 to 0.21) | 0.22 (0.16 to 0.23) |
| scroll, 100,000 rows | 0.70 (0.27 to 0.76) | 1.06 (0.53 to 1.14) | 0.80 (0.79 to 1.12) | 1.04 (0.42 to 1.30) | 0.82 (0.37 to 1.20) |
| sort, 100,000 rows | 0.09 (0.04 to 0.14) | 0.13 (0.05 to 0.13) | 0.48 (0.44 to 0.53) | 0.17 (0.11 to 0.26) | 0.39 (0.36 to 0.78) |
| search, 100,000 rows | 0.14 (0.09 to 0.22) | 0.13 (0.04 to 0.14) | 0.37 (0.34 to 0.39) | 0.17 (0.07 to 0.20) | 0.73 (0.39 to 0.88) |
| live, 100,000 rows | 0.15 (0.10 to 0.24) | 0.13 (0.12 to 0.29) | 0.35 (0.34 to 0.50) | 0.19 (0.12 to 0.23) | 0.12 (0.12 to 0.29) |
| scroll, 1,000 rows, every one built | 0.77 (0.42 to 0.80) | 4.21 (3.97 to 4.22) | 1.03 (0.81 to 1.05) | 1.52 (0.61 to 1.60) | 0.93 (0.41 to 1.21) |
| sort, 1,000 rows, every one built | 0.06 (0.04 to 0.09) | 0.46 (0.28 to 0.48) | 0.34 (0.31 to 0.35) | 0.20 (0.13 to 0.25) | 0.31 (0.24 to 0.47) |
| search, 1,000 rows, every one built | 0.51 (0.29 to 0.51) | 0.51 (0.27 to 0.54) | 0.36 (0.34 to 0.37) | 0.14 (0.13 to 0.32) | 1.39 (1.18 to 1.43) |
| live, 1,000 rows, every one built | 0.12 (0.10 to 0.19) | 0.99 (0.75 to 1.49) | 0.85 (0.78 to 0.85) | 0.15 (0.13 to 0.30) | 0.15 (0.14 to 0.29) |
| scroll, 1,000,000 rows * | 0.37 (0.28 to 0.67) | 0.87 (0.69 to 1.04) | 0.96 (0.93 to 0.97) | 0.65 (0.36 to 0.92) | 0.71 (0.46 to 1.05) |

\* A list of Framebind holds 262,144 rows of this height at most, so it showed only those. This row is no fair comparison.

## Memory, start, frames and size

| | Framebind | GPUI | Rune | AwAUI | One |
| --- | ---: | ---: | ---: | ---: | ---: |
| Memory after 10 s at rest, MB | 88 | 75 | 62 | 70 | 50 |
| Highest memory of that run, MB | 172 | 126 | 117 | 129 | 50 |
| Memory after scrolling, MB | 137 | 142 | 135 | 188 | 60 |
| Memory with every row built, MB | 205 | 189 | 147 | 188 | 158 |
| Start to the first frame, ms | 120 | 156 | 129 | 100 | 117 |
| Frames on the screen in 10 s of scrolling | 576 | 599 | 597 | 557 | 598 |
| Time of the graphics chip while scrolling, s | 0.60 | 0.47 | 0.79 | 2.06 | not seen |
| Size of the app, MB | 5.5 | 7.4 | 35.4 | 9.7 | 82.8 |

All five are at rest when nothing happens: at most 0.02 s of processor time in 10 s.

## What it says

- **Processor:** Framebind needs the least for scrolling in each comparable case. At 100,000 rows the runs of the five overlap, so the order there is not certain. With every row built, GPUI needs several times as much as the others.
- **Memory:** Framebind needs the most at rest and has the highest peak, which comes at the start. One needs the least.
- **Frames:** Framebind and AwAUI miss frames while scrolling; GPUI, Rune and One hardly any.
- **Start:** AwAUI is the fastest. The frameworks offer different moments for their first frame, so small differences say nothing.
- One lets the system draw, so the graphics chip's work is in no number of the app.
- The apps differ in small things that their frameworks decide: Rune's chart has axes, for example, and One puts about 100 frames on the screen for the 20 searches, the others 20 to 30.
