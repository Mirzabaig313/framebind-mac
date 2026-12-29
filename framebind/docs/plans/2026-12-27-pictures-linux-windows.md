# Pictures on Linux and Windows (implementation plan)

**Status:** written on 2026-12-27. The maintainer answered yes to all five questions on 2026-12-26. What is built is in section 6. The design, its threat model, its sources and the five questions are in [`../specs/2026-12-27-pictures-linux-windows-design.md`](../specs/2026-12-27-pictures-linux-windows-design.md) ("the design" below).

**Goal:** an app built on Framebind 0.1.0 shows PNG, JPEG, WebP and still GIF pictures on Linux and Windows from its assets, its own files, memory and the network, with the limits, the error words and the look of the other systems.

**The maintainer gave these answers on 2026-12-26** (design, section 12): 1 yes, 2 the same decoders on Windows, 3 no HEIF, 4 a switch, 5 the safest build. If the answer to 2 is Windows' own decoder, PL9's comparison code becomes a new design and task; PL1 to PL8 stay for Linux. If 4 is no, PL5 loses the switch.

## 1. Rules for every task

- [`../../AGENTS.md`](../../AGENTS.md) binds. Here above all: rule 3 (only the packages the maintainer allowed), 6 (tests first), 9 (no new `unsafe` in any shipped crate), 12 (public records), 17, 20, 36 (each limit has a row in `docs/architecture.md` §14).
- **Machines.** Linux: `.superpowers/sdd/on-box.sh framebind '<command>'`, one crate while working, the whole suite once at the end. On 2026-12-26 $2.44 of the month's instabox use was left, so runs may go to Daytona, whose credit is not capped by a plan: look at `--status` first, stop at exit 3. Nothing is built on the maintainer's Mac.
- **Windows:** GitHub's machines through the public test repository `desktop-test-runs`. **Each push there needs the maintainer's yes.** Tasks collect their Windows tests, and one push runs several (section 4).
- **Apple:** PL1 moves code that `framebind-apple` uses. Its tests need a Mac. They join the next rented Mac day; until then the Linux run plus `cargo check` for the Apple targets stands in, and the notes say so.
- No commit without the maintainer's word. One review and one fix round a task.
- Section 6 records each departure.

## 2. Tasks

Sizes: S under half a day of a developer's work, M one day, L two to three.

### PL0: Allow the packages and record the decisions (S; coordinator)

After the maintainer's answers. **Files:** `Cargo.toml` (workspace dependencies), `Cargo.lock`, `docs/decisions.md`, `scripts/check-target-deps.sh` with its test, `crates/framebind-cli/tests/pins.rs`.

- `png = "0.18.1"`; `zune-jpeg = { version = "=0.5.19", default-features = false, features = ["std", "scaled"] }`; `image-webp = "0.2.5"`; `gif = { version = "0.14.2", default-features = false, features = ["std"] }`. Look for newer versions first, read their changes, and write down which was taken. `pins.rs` lists `zune-jpeg` as exact.
- Decisions: Rust decoders on Linux and Windows (it closes the experiment of D-RENDER-11 for these two), the assets' places, no HEIF, in the app's process.
- `check-target-deps.sh` fails when one of the four appears for an Android or Apple target. Its test comes first.
- **Done when:** `cargo deny check` passes (it also settles the licences the design did not look up) and the target check passes.

### PL1: Move the shared checks into `framebind-host` (M)

Pure moves (guideline 61), nothing behaves differently. **After PL0's decision; no package needed.**

| From | To |
| --- | --- |
| `framebind-apple/src/image_decoder/whole.rs` | `framebind-host/src/picture_format/` (`check_whole`, `Format`); Apple's type names stay in `framebind-apple` |
| the size arithmetic of `framebind-android/src/image_decoder/plan.rs` (`Sides`, `Plan`'s target) | `framebind-host/src/picture_size/`; Android's result codes, sample and stride stay |
| `read_in` of `framebind-apple/src/assets/mod.rs` | `framebind-host/src/assets/` |

- The tests of each part move with it. The fuzz target `image_plan` keeps its name and seeds.
- **New tests:** none but the moved ones; each caller's own tests stay green.
- **Files:** the above, `docs/public-api/framebind-host.txt`, the two reference docs, `AGENTS.md` (map).
- **Checks:** `cargo test -p framebind-host -p framebind-android` on Linux, `cargo check` for the Apple targets, the NDK clippy line where a machine has the NDK, the fuzz build.

### PL2: The decoder crate (L)

**After PL0 and PL1.** **Files:** `crates/framebind-image-decoder/` (new): `Cargo.toml`, `README.md`, the two licence files, `src/lib.rs` (`RustDecoder`), `src/jpeg.rs`, `src/png.rs`, `src/webp.rs`, `src/gif.rs`, `src/scale.rs` (rows into the target), `src/budget.rs` (the memory estimate, the cancel and time check), `src/fuzz_entry.rs`, `src/tests/`, `tests/public_api.rs`; `docs/public-api/framebind-image-decoder.txt`; `docs/architecture.md` §14 (`MAX_DECODE_WORK_BYTES`, `MAX_DECODE_MS`, `MAX_JPEG_SCANS`, `MAX_PROFILE_BYTES`); `AGENTS.md` (map, rule 9's `forbid` list, guideline 22's graph, the public-API line).

Colour and orientation are two functions with fixed names that PL3 fills in; here they answer "sRGB" and "upright".

**Tests first.** The cases the other two decoders have, by the same names where they fit:

- *Right pictures:* `a_png_decodes_premultiplied_srgb` (byte for byte), `an_opaque_jpeg_is_marked_opaque`, `every_offered_format_decodes`, `an_ask_scales_down_keeping_the_aspect`, `the_target_never_scales_up`, `a_target_past_the_byte_cap_shrinks`, `a_transparent_edge_keeps_no_dark_rim`, `an_interlaced_png_equals_the_plain_one`, `a_16_bit_png_decodes`, `a_palette_png_keeps_its_transparency`, `the_first_gif_frame_sits_on_its_screen`, `an_animated_webp_shows_its_first_frame`, `a_cmyk_jpeg_decodes`.
- *Refused files:* `an_empty_file_is_refused`, `a_cut_file_is_refused` (each format, cut at every 64th byte and at each of its last 32), `an_unknown_format_is_unsupported`, `heif_avif_and_bmp_are_unsupported`, `zero_sides_are_refused`, `sides_past_the_cap_are_refused_before_decoding`.
- *Limits:* `a_png_that_unpacks_past_its_size_is_refused`, `the_memory_estimate_refuses_before_allocating` (each format, just under and just over), `the_estimate_covers_the_measured_peak` (a counting allocator over each kind of file: baseline and progressive JPEG, lossy and lossless WebP with and without alpha, plain and interlaced PNG, GIF), `a_jpeg_with_too_many_scans_is_refused`, `a_long_profile_is_dropped`.
- *Ending:* `a_cancelled_token_stops_each_format`, `a_decode_past_its_time_is_refused` (a test clock), `a_panicking_package_is_malformed`, `a_thousand_decodes_leave_the_heap_flat`.
- *Secrets:* `no_freed_block_holds_a_pixel_marker` (`free_spy` under `ZeroOnFree`), `errors_hold_no_bytes`, `the_crate_never_logs`.

**Recorded breaks:** strict mode off; the estimate after the allocation; `finish` left out; averaging without premultiplying.

**Fuzzing:** targets `image_decode` (header and decode at a small and a large ask, with the contract checks of `image_io`) and one for each format, seeded from the fixtures and from the crafted files linked in `zune-image` 218 and 409, read as hostile data. Ten minutes for each target on a Linux machine, once. A hang or a process that ends is a finding; a panic inside a package counts too, though we catch it: report it to its authors only with the maintainer's word.

**If fuzzing ends the process, or hangs past the time limit, in `zune-jpeg`:** stop and tell the coordinator. The choices are a fix sent upstream, `jpeg-decoder`, or JPEG held back.

### PL3: Colour profiles and orientation (M)

**After PL0, beside PL2**, in files of its own: `src/color.rs`, `src/orientation.rs`, `src/tests/color.rs`, `src/tests/orientation.rs`. PL2's agent makes the two calls.

- **Tests first:** `an_srgb_profile_changes_nothing`, `a_display_p3_red_becomes_clipped_srgb`, `a_grey_profile_decodes`, `a_version_4_curve_matches_its_formula`, `an_unknown_profile_reads_as_srgb`, `every_offset_past_the_end_is_ignored`, `a_curve_with_no_points_is_the_identity`, `each_of_the_eight_turns_is_upright`, `an_exif_block_in_both_byte_orders`, `a_looping_exif_offset_ends`. Expected colours come from the ICC formulas worked out in the test's comment, never from our own code.
- Fuzz target `image_profile` (profile and EXIF bytes).
- **Recorded breaks:** the clip left out; turns 5 to 8 without swapping the sides.
- Colours are compared with ImageIO's answers for the same files on the next Mac day (a difference of at most 2 levels, else it is looked at).

### PL4: Files and assets on both systems (M)

**After PL1; no package needed; beside PL2 and PL3.** **Files:** `framebind-core/src/image/path.rs` with tests, `framebind-host/src/files/` (a Windows half), `framebind-host/src/assets/` (`places.rs`: which folder; the Windows additions), `docs/security.md`, `docs/public-api/`.

- **Tests first, everywhere:** `a_drive_path_is_a_file_path`, `a_relative_drive_path_is_refused` (`C:x`), `a_program_in_bin_reads_share`, `a_program_elsewhere_reads_beside_itself`, `no_variable_moves_the_folder`, `a_missing_folder_has_no_assets`, `a_backslash_in_an_asset_is_refused_on_windows`, and the moved cases for a climb, a link out, the cap, a cancel.
- **On Windows only:** `a_network_path_is_refused_before_the_open` (a recording opener: no open is made), `a_device_name_is_refused`, `a_stream_name_is_refused`, `another_case_is_not_found`, `a_trailing_dot_is_not_found`, `a_junction_out_of_the_folder_is_refused`, `a_folder_is_not_a_file`.
- The pure decisions take plain strings, so Linux tests them; only the opens wait for Windows.
- **Recorded breaks:** the second check (links resolved) removed; the case check removed.

### PL5: The hosts install them, and the switch (S)

**After PL2 and PL4.** **Files:** `framebind-linux/src/wayland/client.rs`, `framebind-windows/src/start/win32.rs`, the three desktop crates' `Cargo.toml`, `framebind-desktop/src/lib.rs`, `docs/host-contract.md`, tests.

- Right after `start_core`: decoder, file reader, asset reader. The feature `pictures`, on by default in `framebind-desktop`, passes down; without it no decoder is installed and `Unavailable` answers.
- **Tests first:** `the_host_installs_the_three_ports` (both hosts), `an_app_without_pictures_links_no_decoder` (`cargo tree` through `check-target-deps.sh`), `the_background_drops_the_pictures` (the shared path runs on both).
- **`win32.rs` and `framebind-windows/Cargo.toml` hold another session's uncommitted work (Direct3D).** Its owner is asked first, or the lines wait for its commit.

### PL6: The builds carry the assets (M)

**After PL4's table is fixed; beside PL2, PL3 and PL5.** **Files:** `scripts/build-desktop.sh` with its test and fixtures; `crates/framebind-cli/src/desktop/` (`route.rs`, `linux.rs`, a new `assets.rs`), `src/project/`, the template `framebind-desktop.properties`, their tests; `docs/guides/building-an-app.md`.

- The script copies `android/gallery/src/main/assets/`, then `crates/framebind-gallery-desktop/assets/` over it, beside the gallery's program, with `build-apple.sh`'s refusals. That copy function becomes one shared shell file (rule 20).
- The tool: the key `desktop.assets`, the copy into the output folder and the archive, for `build` and `run`. The Windows part follows task SD5b of [the SDK's desktop plan](2026-12-20-framebind-sdk-desktop.md), which is not built; the copy is written for both and wired in there.
- **Tests first:** `the_folder_holds_the_assets`, `a_link_in_the_assets_fails`, `two_names_that_differ_in_case_fail`, `a_path_the_rules_refuse_fails`, `no_assets_folder_makes_none`, `a_given_folder_that_is_missing_fails`, `the_archive_holds_the_assets`, `an_asset_folder_outside_the_app_is_refused`.
- The SDK's owner (claude2) agrees before these files are touched. Tell that session too: the Apple routes of the tool copy no assets today.

### PL7: The gallery's Images page on the desktop (M)

**After PL5 and PL6.** **Files:** `framebind-gallery/src/images/{photos,sources,hostile}.rs` and their tests, `crates/framebind-gallery-desktop/assets/images/` (four JPEG files with their lines in a `SOURCES.txt`).

- On Linux and Windows the four HEIF photos (`machu-picchu`, `canyon`, `mountain-lake`, `maldives`) are asked for as `.jpg`; one constant decides, in `photos.rs`. The phones keep HEIF. The network card asks for the `.jpg` too, and the lab's server serves both.
- The four files are made once by the coordinator on the Mac with `sips`, at the HEIF files' own sizes. New assets need the maintainer's yes (rule 3); the photos are CC0.
- The card of hostile files gains the row "HEIF" with a bundled HEIF as its bytes, on the desktop only, so the phones' page and its twin stay as they are.
- **Tests first:** `every_photo_has_a_file_on_each_system`, `no_desktop_photo_is_heif`, and on Linux with the real decoder and the real folder: `every_photo_decodes`, `every_hostile_row_is_refused_with_its_word`.

### PL8: Proof on Linux (S)

**After PL7.** A script in `scripts/desktop/` opens the gallery on the Images page (`FRAMEBIND_RENDERER=open=images`) under the headless weston, saves pictures of the top, the thumbnails and the hostile card, and stops the program. Weston's `weston-screenshooter` needs weston started with its debug protocol; if the machine's weston does not allow it, use `sway` and `grim`, as the test repository's `picture` job does.

- A person or the coordinator looks at them: 36 photos, upright, no wrong colours beside the Mac's page, every hostile row refused. The files stay out of git.
- `build-desktop.sh linux --check` still reads `rest_frames=0 rest_cpu_ticks=0`.
- Settled memory on the page, and after it is left, go into the results file of PL9.

### PL9: The comparison with the systems' own decoders (rule 17) (L)

**Linux after PL5; Windows after its push.** **Files:** `benchmarks/desktop-pictures/` (new, a workspace of its own, never shipped), `benchmarks/results/desktop/<date>-pictures.md`, `benchmarks/README.md`.

- **Linux:** gdk-pixbuf called directly (`gdk_pixbuf_new_from_stream_at_scale`), through `dlopen`, so no new package. Debian 13 has 2.42.12 on the machine. It names which loader ran. GTK 4's own loader is written down as "not measured" until the GTK twin (task T1 of the hosts' plan) exists.
- **Windows:** WIC with `CoCreateInstance` on the class ids, `IWICBitmapScaler`, `IWICColorTransform`, in a multi-threaded apartment, through the `windows` crate with its `Win32_Graphics_Imaging` feature in this workspace only. Its `unsafe` is in the benchmark. It also answers the design's open points on WIC: what a cut file gives, whether JPEG scales natively, whether WebP is there.
- **Measured:** time, CPU time and peak memory for the gallery's JPEG, PNG and WebP photos at thumbnail and full size, and a picture of 12 megapixels in each format, taking turns, release builds; the largest colour difference; which cut files each side accepts; the size of the template app with and without `pictures`, on both systems.
- **"Behind" is a defect** (rule 17). First steps for JPEG: the scale steps, then the faster build of question 5 with its numbers put to the maintainer. For the others: `opt-level` for the package, then a report upstream. What stays behind is an exception the maintainer accepts or not.

### PL10: Proof on Windows (S; coordinator)

**After PL7, with the maintainer's yes for the push.** The test repository runs: the tests of PL2, PL3, PL4 and PL5; the gallery's check run; PL9's Windows half; screenshots of the Images page.

- The window hides itself from screen capture, so the picture is taken with a debug build that has the feature `allow-screenshots`.
- **Two pushes at most:** one with PL4's open questions as soon as PL4 is done, one with everything.
- With Vulkan (SwiftShader) this waits for nobody. The run on Direct3D's software driver waits for the other session's commit of `framebind-render/src/d3d/`, whose tests already draw pictures against the reference; then it is one more start of the gallery.

### PL11: The docs (S)

**After all.** The guide's images section (the table of design section 5, where assets lie, `cargo run`, network paths on Windows, the switch), `extending.md` (it still says there is no picture support), `docs/security.md` (the threat table, "a flaw is fixed by a new release of the app"), `docs/status.md`, `docs/roadmap.md`, `docs/desktop-parity.md`, `docs/architecture.md` §2 and §15, `docs/reference/`, `CHANGELOG.md`, a third-party notice for the packages, the release notes' lines (no HEIF, still GIF only, which decoders). Checks: `check-doc-facts.sh`, `cargo doc`.

## 3. Models

By `~/.claude/model-tiers.md`.

| Task | Size | Model, effort | Machine | Waits for |
| --- | --- | --- | --- | --- |
| PL0 packages, records | S | coordinator | Linux | the maintainer's answers |
| PL1 the moves | M | `sonnet`, `medium` | Linux; a Mac day later | the answers |
| PL2 the decoder | L | `opus`, `low`, then `xhigh` for the limits | Linux | PL0, PL1 |
| PL3 colour, orientation | M | `opus`, `low` | Linux | PL0 |
| PL4 files, assets | M | `opus`, `low` | Linux, then a push | PL1 |
| PL5 the hosts | S | `sonnet`, `medium` | Linux | PL2, PL4; the Direct3D session's files |
| PL6 the builds | M | `opus`, `low` | Linux | the places table; claude2's word |
| PL7 the gallery | M | `sonnet`, `medium` | Linux | PL5, PL6; four files allowed |
| PL8 proof on Linux | S | `sonnet`, `medium` | Linux | PL7 |
| PL9 the comparison | L | `opus`, `low` | Linux, then a push | PL5 |
| PL10 proof on Windows | S | coordinator | GitHub | PL7, PL9; a yes for each push |
| PL11 the docs | S | `sonnet`, `medium` | Linux | all |
| Review of PL2, PL3 and PL4 | | `opus`, `medium` (security) | | each task |
| Other reviews | | `opus`, `low` | | each task |

## 4. Order and parallel work

1. PL0.
2. PL1, and beside it PL3, whose files are its own.
3. PL2, PL4 and PL6 together, with PL3 if it is still open. No two write the same file: PL2 and PL3 share a crate, and PL2 owns its `lib.rs` and `Cargo.toml`.
4. First push to the test repository: PL4's Windows cases.
5. PL5, then PL7 and the Linux half of PL9 together.
6. PL8.
7. Second push: PL10 with PL9's Windows half.
8. PL11.

The longest line is PL0, PL1, PL2, PL5, PL7, PL10, PL11. Nothing in it waits for the Direct3D work except the few lines of PL5 in two files, and the last extra run of PL10.

## 5. Done when

- The gallery's Images page shows its 36 photos and refuses its hostile files on Linux and on Windows, with screenshots looked at.
- Every fuzz target ran its ten minutes with no process that ended and no hang.
- The comparison is recorded for both systems, with each "behind" fixed or accepted.
- `cargo deny check`, the whole suite on Linux and the two pushes' runs are green, and `framebind-apple`'s moved code has run on a Mac.
- The size an app gains is recorded for both systems.

## 6. Execution notes

**PL0 and PL3 (2026-12-27).**

- **Versions.** The four versions of the plan are the newest releases on crates.io, so there were no newer changes to read. `gif`, `image-webp` and `zune-jpeg` (exact) are in the workspace.
- **`png` is left out.** It brings one lock entry the design's table does not name: `zlib-rs` 0.6.10 (Zlib licence, 509 lines with `unsafe`), so the lock grows by 16 entries, not 15. The cause is `flate2` 1.1.11, whose default feature `runtime_detection` names `zlib-rs` as an optional package (`zlib-rs?/std`): Cargo then lists it in the lock file and does not compile it (`cargo tree` for every target shows none). With `png` in a copy, `cargo deny check` passes. The maintainer or the coordinator decides. After a yes: `png = "0.18.1"` in the workspace, `png.workspace = true` in the crate, a `use png as _;` or its first use, both lock files.
- **The target check reads the phones' trees without `framebind-image-decoder`** (`--workspace --exclude`): the crate is a workspace member that builds everywhere, so its packages are in every whole tree. It refuses all four names, `png` too. It has no line for the Mac's own target, as before.
- **The crate came with PL3**, not PL2: manifest, licences, README, an empty public record. `lib.rs` names the packages with `use ... as _;`, since no code calls them; PL2 deletes those lines and the two `expect(dead_code)`.
- **For PL2:** `ColorConversion::from_profile(profile, StoredColor)` answers `None` when there is nothing to convert, and `convert_row` takes whole RGBA pixels that are not premultiplied. `Orientation::from_exif(block)` always answers; `turned_sides` turns the stored sides into the upright ones and back, `upright_position` places one stored pixel. When `RustDecoder` is public, `PROMISED_ONLY` in `crates/framebind-core/tests/surface/mod.rs` needs the crate.
- **`MAX_EXIF_BYTES`** (64 KiB) joins `MAX_PROFILE_BYTES` in `docs/architecture.md` §14.
- **Fuzzing:** `image_profile` ran 601 s on Linux, 33 million runs, no crash and no hang.
- **Not in the plan's words:** a grey profile in a coloured picture is ignored; a profile within a rounding of sRGB counts as sRGB, so no pixel changes.
- **PL4 (2026-12-27; its tests and both breaks ran on Windows Server 2022 and 2025 the same day, all as wanted).** Departures: on Windows the asset reader refuses every link and junction below the folder before it is followed, also one that stays inside, since following one to a share makes Windows sign in there; the file reader there also refuses a path that starts with one `/` or `\`, whose drive or share comes from the working folder; `HostFiles` on Unix refuses the drive path `FilePath` now takes; `read_in` is private behind the new `FolderAssets`, which Apple's reader uses too (it needs its Mac run).
- **PL2 (2026-12-27; not committed).** `RustDecoder` is built, with `png = "0.18.1"`; all checks pass on Linux, and it type-checks for both Windows targets. Its tests had not run on Windows then (they did on 2026-12-28, PL10 below), and `cargo deny` was not run again.
  - **Modules** beyond the plan's list: `src/canvas.rs` (in place of `scale.rs`), `src/pieces.rs` (the reader the packages read through) and `src/webp/tables.rs`. One fuzz target, `image_decode`, with a byte for the format, in place of one for each format.
  - **Test names that differ:** `a_png_past_its_size_stops_there` in place of `a_png_that_unpacks_past_its_size_is_refused`: `png` unpacks no more than the picture's size, so the file is shown and the rest is never unpacked. `the_memory_estimate_refuses_before_allocating` is two tests, `the_memory_estimate_refuses_past_the_limit` and `a_refused_decode_makes_no_buffers`.
  - **Memory:** the estimate held for every kind of file measured. `image-webp` 0.2.5 makes a table for every group of codes a lossless file names, however small the picture (its open report 197), so `webp/tables.rs` reads the data up to the pixels first and counts them, in both ways that a code of two symbols can be read. A JPEG whose components come in scans of their own keeps 4 bytes a sample, not the 2 the design says.
  - **Time:** the decode of a lossy WebP has no point to stop once its data is read. A file made to be slow took 3.5 s (25.6 megapixels, 32.6 MB), so a picture that could take more than 1 s is now refused (`MAX_LOSSY_MS`, from its pixels and its bytes).
  - **A progressive JPEG that was cut and given an end mark again** decodes, unfinished, also in strict mode; the walk's doc allows it on the other platforms. A file cut in transfer is refused.
  - **Left out:** a PNG's `gAMA`, `cHRM` and `cICP`, and a GIF's colour profile, are not read. A 16-bit sample keeps its high byte.
  - **Fuzzing:** `image_decode` ran at least 610 s for each format on Linux with AddressSanitizer, files of at most 16 KiB, no crash, no hang and no memory past the estimate. `PROMISED_ONLY` needed no change: the type's doc places it outside the promise.
  - **Size:** 809,312 bytes on a release program that has the core and the container walk already.
- **PL2 after its review (2026-12-27).** `image-webp` is exact (`"=0.2.5"`), with `zune-jpeg` in `pins.rs`. Of the decodes that need more than 64 MiB one runs at a time inside `RustDecoder` (`LARGE_WORK_BYTES`), so two hold at most 320 MiB. The table counter no longer follows copied runs, their distances and the colour cache: none of them can change how many groups a file names. An interlaced GIF is read row by row, with a look at each. A colour profile no longer refuses a wide PNG, and nothing behind a PNG's end is read. The fuzz target holds a refused decode to 2 MiB, and draws no picture past 24 megapixels, which a GIF of 100 bytes can name. It ran again for 5 minutes a format, with files of up to 300 KB and 5 s for each: no crash and no memory past the estimate.
- **PL5 (2026-12-27).** `driver::start_core` installs the three ports for both hosts; each host puts the decoder into the app's config (`prepared`), so `wayland/client.rs` did not change. The hosts have the feature `pictures` off and `framebind-desktop` has it on by default; their own tests always have the decoder. `check-target-deps.sh` holds both: a desktop app has the decoder's crate, and none of the four packages without the feature. The Windows host ran with it on 2026-12-28 (PL10 below). No build carries an app's assets (PL6).
- **PL10, a part (2026-12-28).** On Windows Server 2022, Server 2025 and a Windows 11 on Arm, at commit `8689082f1`: the tests of `framebind-image-decoder` (140) and `framebind-host` (813, the readers of files and assets among them) pass, the host decodes a whole PNG and refuses a cut one, and the gallery's check run presents a frame and rests. **Open:** the gallery's Images page with its photos (PL7), a screenshot of it, and PL9's Windows half. No picture file was drawn in a window.
- **PL7 (2026-12-28).** The maintainer allowed the four JPEG copies. They are in `crates/framebind-gallery-desktop/assets/images/` (366 KB), made with `sips` from our own HEIF files, sRGB, with no metadata, and no phone and no Apple app carries them. `READS_HEIF` in `photos.rs` decides which name is asked for. The lab's server serves both folders. Without its photos the page shows one notice in their place and keeps what needs none. The hostile card has the row "HEIF" on Linux and Windows. The desktop gallery's tests lay both folders over each other, as PL6 has to: all 36 photos decode with the real decoder, the four HEIF files are refused, the page shows its 48 pictures and every hostile row its word. **For PL6:** leave the four `.heic` files out of a desktop build; nothing there asks for them (244 KB). **Open:** no build carries the folder, so a real window shows the notice (PL6, PL8, PL10).
