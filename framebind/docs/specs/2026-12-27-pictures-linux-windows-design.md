# Pictures on Linux and Windows (design)

**Status:** written on 2026-12-27. The plan, whose section 6 says what is built, is [`../plans/2026-12-27-pictures-linux-windows.md`](../plans/2026-12-27-pictures-linux-windows.md). The maintainer answered yes to all five questions of section 12 on 2026-12-26.

**What it is for.** The image element, its cache, its limits and its ports are in `framebind-core` (`src/image/`). Android and Apple install a decoder and an asset reader; Linux and Windows install neither, so an app shows no picture there. The maintainer decided on 2026-12-26 that both are part of 0.1.0. The base design is [`2026-12-12-images-design.md`](2026-12-12-images-design.md); this one adds two platforms and changes none of its limits.

**How facts are marked.** *Documented*: the vendor or the package says it, linked. *Read*: seen in the source of the named version. *Measured*: a number of 2026-12-26, section 11. *Unverified*: neither; section 13 lists each with the task that settles it.

## 1. The design in short

1. **One decoder for both systems, in Rust, inside the app:** a new crate, `framebind-image-decoder`, `#![forbid(unsafe_code)]`, over four packages: `png`, `zune-jpeg`, `image-webp` and `gif`. Windows' own decoder (WIC) is used by the comparison of rule 17 only.
2. **Formats:** PNG, JPEG, WebP, and the first frame of GIF. HEIF, AVIF and BMP answer `Unsupported`.
3. **The limits, the error words and the output** are those of Android and Apple: at most the size asked for, upright, sRGB, premultiplied.
4. **One new limit:** a decode that would need more than 256 MiB of working memory is refused before it starts.
5. **Colour:** our own small converter for the profiles photos carry.
6. **Assets** lie in `assets/` beside the program, or in `share/<app id>/assets/` when the program is in a `bin` folder.
7. **In the app's own process**, on the image pool's two threads, with a cancel and a time limit inside the decode.

## 2. Windows: what the system's decoder gives

| Question | Answer | Source |
| --- | --- | --- |
| Formats in every Windows | Microsoft lists BMP, DDS, DNG, GIF, HD Photo (JPEG XR), ICO, JPEG, PNG and TIFF as native | [WIC codecs from Microsoft](https://learn.microsoft.com/en-us/windows/win32/wic/native-wic-codecs) |
| WebP and HEIF | "extension codecs downloadable from the Microsoft Store". For WebP the page points to the Store. So an app cannot count on either. Which editions come with them is unverified | the same page |
| AVIF | The page does not name it. Unverified | |
| COM on the decode threads | The built-in codecs support a multi-threaded apartment since Windows 7, so each pool thread would call `CoInitializeEx` with `COINIT_MULTITHREADED` and balance it at its end | [How WIC works](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-howwicworks) |
| Scaled decoding | `IWICBitmapSourceTransform` is "implemented by codecs which can natively scale". Whether the JPEG codec has it, and in which steps, is unverified | [the interface](https://learn.microsoft.com/en-us/windows/win32/api/wincodec/nn-wincodec-iwicbitmapsourcetransform) |
| Colour profiles | `IWICColorTransform` maps a source's colour context to another. The caller has to ask for it | [the interface](https://learn.microsoft.com/en-us/windows/win32/api/wincodec/nn-wincodec-iwiccolortransform) |
| A cut file | The pages read do not say. Unverified; the comparison's test shows it | |

### 2.1 Can another company's codec run inside the app? Yes

- WIC finds a decoder at run time by matching the file's first bytes with patterns in the registry, and creates the one that matches. With several matches it asks each through `QueryCapability` ([How WIC works, "Discovery and arbitration"](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-howwicworks); [decoder registry entries](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-decoderregentries)). A codec is a COM library. So `CreateDecoderFromStream` on a hostile file can load an installed codec's DLL into the app's process and hand it the file, and the file's first bytes choose which one.
- `GUID_VendorMicrosoft` and `GUID_VendorMicrosoftBuiltIn` do not close this: Microsoft's page describes the parameter as a *preferred* vendor ([`CreateDecoder`](https://learn.microsoft.com/en-us/windows/win32/api/wincodec/nf-wincodec-iwicimagingfactory-createdecoder)).
- **By class id.** `CoCreateInstance` of `CLSID_WICPngDecoder`, `CLSID_WICJpegDecoder`, `CLSID_WICGifDecoder` and `CLSID_WICBmpDecoder` ([the ids](https://learn.microsoft.com/en-us/windows/win32/wic/-wic-guids-clsids)), then `Initialize`, skips the pattern search. Two gaps stay:
  1. COM finds the DLL of a class id in the registry, and a user's own entries in `HKEY_CURRENT_USER\Software\Classes` "have priority over the default settings" ([HKEY_CLASSES_ROOT](https://learn.microsoft.com/en-us/windows/win32/sysinfo/hkey-classes-root-key)). A program with the user's rights can put its DLL there. That program could harm the user in other ways too, so this is a smaller risk than the first. Loading `windowscodecs.dll` from System32 and asking its `DllGetClassObject` for the class would go round the registry; whether it answers these class ids is unverified, and no page read promises it.
  2. WIC looks up *metadata* readers "the same way it does for codecs" (How WIC works). Reading a photo's orientation or profile can therefore run another company's reader even when the decoder is Microsoft's. We would have to read both ourselves.
- `MicrosoftSignedOnly` stops a process from loading any DLL not signed by Microsoft ([the policy](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-process_mitigation_binary_signature_policy)). It counts for the whole process, so a GPU maker's driver would be refused as well unless Microsoft signed it. A framework cannot set it for every app.

### 2.2 The verdict on WIC

WIC adds nothing to the app's size and Windows Update keeps it patched. Against it, for this release:

- no WebP and no HEIF that an app can count on;
- the ways for foreign code in 2.1;
- C and C++ behind the call. A recent flaw in this library, [CVE-2025-50165](https://www.cve.org/CVERecord?id=CVE-2025-50165), was patched in August 2025. ESET's analysis puts it in *writing* a JPEG, [not in reading one](https://www.welivesecurity.com/en/eset-research/revisiting-cve-2025-50165-critical-flaw-windows-imaging-component/), so it is a sign of what the library is, not a hole in reading;
- its buffers are not wiped, and a call in progress cannot be cancelled;
- one more `unsafe` module, and behaviour that only a Windows machine can test.

## 3. Linux: system libraries or Rust

| Way | For | Against |
| --- | --- | --- |
| `dlopen` of libpng, libjpeg-turbo, libwebp | no size; the distribution patches them | none is sure to be there, and their file names change with their versions; C on hostile files ([CVE-2023-4863](https://www.cve.org/CVERecord?id=CVE-2023-4863) in libwebp, [CVE-2026-25646](https://www.cve.org/CVERecord?id=CVE-2026-25646) in libpng); libjpeg and libpng leave through `longjmp` by default, which Rust code must never be jumped over |
| gdk-pixbuf | one library, most formats | it comes with GTK desktops, not with every Linux; its older loaders run C in the app's process ([CVE-2026-5201](https://www.cve.org/CVERecord?id=CVE-2026-5201), its JPEG loader, 2026). Debian 13 has version 2.42.12 (seen on our machine). Loaders are modules, so which code runs is the machine's choice |
| glycin | Rust decoders, each in a sandbox of its own: the strongest separation of all | "loader binaries must also be installed" ([its README](https://docs.rs/crate/glycin/4.0.5/source/README.md)), so an app on a system without them shows no picture; it starts processes. GNOME offers it below gdk-pixbuf since 2.43.2 ([its author](https://blogs.gnome.org/sophieh/2025/06/13/making-gnomes-gdkpixbuf-image-loading-safer/)) |
| Rust packages in the app | the same result on every Linux; no `unsafe` in the four decoders as we build them; wiped, cancellable, testable on any machine | app size; a flaw is fixed by a new release of the app, not by the system |

Rust it is. [D-RENDER-11](../decisions.md#d-render-11) allows this for "platforms with no system decoder", after an experiment. Section 11 has its size, memory and speed; the plan's tasks do the hostile files and the comparison.

### 3.1 The packages

Read from crates.io, the published sources and the [RustSec database](https://github.com/RustSec/advisory-db) on 2026-12-26.

| Package | Version, date | Licence | `unsafe` | Pulls in | RustSec | Upkeep, last six months | Adds to a release program |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [`png`](https://crates.io/crates/png) | 0.18.1, 2026-02-14 | MIT OR Apache-2.0 | none (`forbid`) | `bitflags` and `cfg-if` (both already in our lock), `crc32fast`, `fdeflate`, `simd-adler32`, `flate2`, `miniz_oxide` twice (0.8.9 and 0.9.1), `adler2` | none | 27 commits | 123 KB |
| [`zune-jpeg`](https://crates.io/crates/zune-jpeg) without its `x86` and `neon` features | 0.5.19, 2026-12-23 | MIT OR Apache-2.0 OR Zlib | none (`forbid` when both are off) | `zune-core` | none | 100 or more commits in the shared repository | 376 KB (411 KB with them) |
| [`image-webp`](https://crates.io/crates/image-webp) | 0.2.5, 2026-12-02 | MIT OR Apache-2.0 | none (`forbid`) | `byteorder-lite`, `quick-error` | none | 10 commits | 230 KB |
| [`gif`](https://crates.io/crates/gif) without `color_quant` | 0.14.2, 2026-04-09 | MIT OR Apache-2.0 | none (`forbid`) | `weezl` 0.1.12 (`forbid` read in 0.2.1) | none | none | 29 KB |
| **All four** | | | | 15 entries new in our lock file | | | **755 KB** (788 KB with the JPEG features) |

- **Licences.** Those we read all have a choice in `deny.toml`'s list (`byteorder-lite` is Unlicense OR MIT, `simd-adler32` MIT). `adler2`'s and `weezl` 0.1.12's were not looked up; `cargo deny check` is the gate.
- **`unsafe` below them.** `crc32fast` (26 lines with the word) and `simd-adler32` (36) use it for the processor's checksum instructions, `flate2` (37) mostly for other back ends. All three run over a PNG's bytes. So the claim is "no `unsafe` in the decoders", not "none at all".
- **`png` is what Chromium uses.** Chromium [dropped libpng for it](https://chromium.googlesource.com/chromium/src/+/32b26f051b8dc7c2ff94f0e207b718761eece3e6) on 2025-11-21, and it is in [OSS-Fuzz](https://github.com/google/oss-fuzz/tree/master/projects/image-png).
- **`zune-jpeg` is the one to watch.** For it: it decodes at n/8 of the size, polls a cancel function, has a strict mode that refuses a cut file, and lets us cap the scans and the profile's size (all read in 0.5.19). Against it: the scaled decode and the cancel are new and 0.5.19 is three days old; its tracker has open reports of crafted files that make it panic ([218](https://github.com/etemesi254/zune-image/issues/218), 2024; [409](https://github.com/etemesi254/zune-image/issues/409) for 0.5.15, 2026); and an experiment with it in Chromium was [taken back](https://github.com/etemesi254/zune-image/issues/523), with memory and speed regressions reported. With no `unsafe` code of its own a panic is a refused picture, not a breach. It is pinned exactly (`"=0.5.19"`), an exception to [D-PROC-19](../decisions.md#d-proc-19) of the kind `harfrust` has, and task PL2 fuzzes it before anything ships.
- **`image-webp` is pinned exactly too** (`"=0.2.5"`): what a lossless picture's code tables take, and how long a lossy picture takes, are worked out from this version's code before it decodes. Its next release changes how a code of two symbols is read ([228](https://github.com/image-rs/image-webp/pull/228)). The count holds for both readings, and what to check before the pin moves is at the head of `webp/tables.rs`.
- **`jpeg-decoder`**, the older package, had its last release in June 2025. Not chosen.

### 3.2 One bundle or single packages

[`image`](https://crates.io/crates/image) 0.25.10 with the same four formats adds 917 KB, against 755 KB, and 25 packages. It uses the same four decoders and always brings `moxcms` (colour) and `bytemuck`. Its common interface hides what we need most: the scaled JPEG decode, the cancel, and rows in place of whole pictures. In the measure it needed 88 MB for a 12-megapixel JPEG where the package itself needed 51. Single packages.

### 3.3 Colour, orientation, and the framework's own PNG decoder

- **Colour profiles.** Of the gallery's 32 JPEG, PNG and WebP photos 17 carry one: 16 are "three primaries and three curves", one is a grey curve. So `color.rs` is our own: matrix and curve profiles of versions 2 and 4, RGB and grey, at most 64 KiB, a fixed list of tags, every offset checked. A profile of another kind (tables, CMYK) or a malformed one is ignored and the picture is read as sRGB. The package for this, [`moxcms`](https://crates.io/crates/moxcms) (BSD-3-Clause OR Apache-2.0), adds 175 KB without its fast paths and brings `pxfm`, which has `unsafe` code. Our own converter's size is an estimate, 10 to 20 KB.
- **Orientation.** Our own reader of one EXIF tag (0x0112) in JPEG, PNG (`eXIf`) and WebP (`EXIF`). [`kamadak-exif`](https://crates.io/crates/kamadak-exif) is BSD-2-Clause, which `deny.toml` does not allow.
- **`framebind-text` has a PNG decoder of its own** for emoji (`src/raster/png/`). It refuses 16-bit, interlaced and small grey pictures, holds the whole picture in memory and is bounded to 1 MiB. It could replace `png` and its eight packages once it becomes its own crate after 0.1.0. Not now: a general PNG decoder is weeks of hostile cases that `png` already has behind it.

### 3.4 HEIF and AVIF: no

- **HEIF.** No pure Rust decoder that is maintained and carries a fitting licence was found (the search was short), and HEVC is under patents, so a decoder in the app is a legal question as well. **Not in 0.1.0, and left open for later** (the maintainer, 2026-12-26; roadmap R-CORE-34). Nothing has to change for an app when it comes: such a picture answers `Unsupported` today, the format is told by the container walk that already names HEIF, and a decoder is one more arm behind the same port. What it needs first: a decoder whose licence and patents fit, or the system's own in a process apart from the app.
- **AVIF.** [`rav1d`](https://crates.io/crates/rav1d) is BSD-2-Clause, a translation of a C program with much `unsafe`, last released in May 2025. [`avif-parse`](https://crates.io/crates/avif-parse) is MPL-2.0. `deny.toml` allows neither licence.

## 4. The same decoder on Windows

| | Rust on both | WIC on Windows |
| --- | --- | --- |
| Size of a Windows app | about 0.8 MB more (measured on Linux; Windows unverified) | about nothing |
| WebP | always | only where the Store's extension is |
| Foreign code in the process | none | possible (section 2.1) |
| Wiping and cancelling | as in sections 6 and 9 | no |
| Tests | every machine, the maintainer's Mac too | Windows only |
| Who patches a flaw | the app's maker, with a new release | Microsoft |

The template app's Linux release program is 6,518,832 bytes ([the SDK's plan](../plans/2026-12-20-framebind-sdk-desktop.md), execution notes), so 755 KB is about 12 % more. Security comes first and size second ([D-SCOPE-23](../decisions.md#d-scope-23)), so: Rust on both. The cost to say aloud: an app that is not updated keeps an old decoder. The release notes name the packages, and `cargo deny check` reads the advisories.

An app that shows no picture still carries the decoder, because the host installs it. A Cargo feature that leaves it out (`pictures`, on by default, in `framebind-desktop`) gives those 0.8 MB back; an app without it gets `Unavailable`. Question 4.

## 5. One behaviour on all five systems

| | Android | iPhone and Mac | Linux and Windows |
| --- | --- | --- | --- |
| PNG, JPEG, WebP | yes | yes | yes |
| GIF, first frame | not in our tests | yes | yes |
| HEIF | yes | yes | **`Unsupported`** |
| AVIF, BMP | the phone's choice | yes | **`Unsupported`** |
| Header and output limits | `core::image` | the same | the same |
| Working memory | the platform's; no limit of ours | ImageIO, up to about 432 MB | **at most 256 MiB, else `TooManyPixels`** |
| Time of one decode | no limit | no limit | **10 s, then `TooManyPixels`**; a lossy WebP that could take more than about 1 s is refused at once |
| Cancel in the middle | no | no | yes, but for the decode of a lossy WebP, about 1 s at most |
| A cut file | `Malformed` | `Malformed` | `Malformed` |
| Orientation | applied | applied | applied |
| Wide colours | to sRGB | to sRGB | to sRGB, clipped |
| Colour profiles made of tables | the platform's converter | the platform's converter | **read as sRGB** |
| Lossless WebP files crafted to stray from the format | the platform's reading | the platform's reading | may show other pixels than libwebp: predictor modes 14 and 15 and the order of two symbols ([209](https://github.com/image-rs/image-webp/pull/209), [228](https://github.com/image-rs/image-webp/pull/228)) |
| CMYK JPEG | not in our tests | not in our tests | the package's plain conversion, without the profile |
| Output | premultiplied RGBA, at most the ask | the same | the same |

**How an app learns it.** A format the system does not read answers `ImageState::Failed(ImageError::Unsupported)`, as on every platform; `on_state` tells the app. The guide's section on images gets the table above and one sentence: *PNG, JPEG and WebP work everywhere; use one of them for a picture that comes with the app.* No new API: a "which formats" question would have to be kept true for every Android version.

**The gallery meets this at once.** Four of its 36 photos are HEIF, and one is the hero, the page's first picture. Its desktop build shows JPEG copies of those four, and its card of hostile files gains the row "HEIF", which reads "refused (not a picture format)" there.

## 6. The decoder

`crates/framebind-image-decoder` builds on every target and is used for Linux and Windows only. Uses: `framebind-core` (the port), `framebind-host` (the shared checks) and `framebind-text` (`drop_panic_payload`). One public type, `RustDecoder`, an `ImageDecoder`; public because the two hosts are other crates, and marked outside the version promise.

**The steps of a decode:**

1. **The container walk** of `framebind-apple/src/image_decoder/whole.rs`, moved to `framebind-host` (rule 20) and used by both. It names the format and refuses a file whose own lengths pass its end. Boxes (HEIF, AVIF) and BMP are `Unsupported` here.
2. **The header**, through the format's package, with its own limits set first: width and height at most 32,768, JPEG scans at most 100, profile and EXIF at most 64 KiB. Sides turned by the orientation, then `ImageHeader::new`.
3. **The memory estimate**, from the header alone, against `MAX_DECODE_WORK_BYTES` (256 MiB). Past it: `TooManyPixels`, nothing allocated.
4. **The decode, scaled as it goes:**
   - *JPEG:* the smallest of 1/8 to 8/8 that is no smaller than the target, by the package's reduced decode; then the averaging of step 5.
   - *PNG:* row by row, never the whole picture. An interlaced one is held whole. 16 bits become 8.
   - *WebP:* the package gives the whole picture, so its size counts in step 3.
   - *GIF:* the first frame as palette numbers, one byte a pixel, placed on the logical screen, transparent elsewhere.
5. **Rows into the target:** premultiply, average the source pixels each target pixel covers, un-premultiply, convert the colour, premultiply, turn upright. The target's sides come from the same arithmetic as Android's `plan.rs`, which moves to `framebind-host`.
6. **The end:** `png`'s `finish`, so a file whose tail is missing is refused; opaque when no pixel had alpha; `DecodedImage::new`.

**Working memory**, by format (bytes for one source pixel): baseline JPEG in rows, small; a JPEG that keeps all its coefficients (`buffers_all_coefficients`, progressive files mostly) 2 for each sample, so 3 to 6, or 4 when each component has a scan of its own; WebP up to 7 (12 megapixels took 93 MB); interlaced PNG 4; GIF 1. At 256 MiB that allows about 38 megapixels for any WebP, 44 for a progressive JPEG with halved colours at its own size (28 with full ones, and 17 to 29 with a scan for each component), and the full 108 for a plain JPEG or PNG. A lossless WebP can need any amount at any size, for its code tables, so those are counted from its data. The cache's permit lets one decode above 16 megapixels run at a time, which says nothing about such a file: two of them would hold 512 MiB. So the decoder has a rule of its own: of the decodes that need more than 64 MiB one runs at a time, and the next one waits before it makes a buffer, within its own 10 s. Both threads together hold at most 320 MiB, the two files themselves (at most 32 MiB each) left out.

**Cancel and time.** One check function, polled by `zune-jpeg` itself, between PNG rows, and for WebP and GIF inside the reader that hands them the file: it fails once the token is cancelled or 10 s have passed on a clock that tests replace. A lossy WebP reads its data early, and its decode then runs to its end: 25.6 megapixels in 32.6 MB, made to be slow, took 3.5 s. Its time follows its pixels and its data, at most 27 ns a pixel and 91 ns a byte on the Linux machine, so a picture past 1 s by that count is refused `TooManyPixels` before its decode (`MAX_LOSSY_MS`). No lossy WebP past 37 megapixels is shown, and none of 24 megapixels past 3.9 MB or of 12 past 7.4 MB. A lossless one runs its last transforms to their end, about half a second for 60 megapixels.

**Panics.** The decoder catches a panic of a package at its own border, drops the payload with `drop_panic_payload` and answers `Malformed`. The cache's own catch stays behind it.

**Refused memory.** Our own large buffers use `try_reserve_exact` and answer `Platform`. An allocation inside a package that fails ends the process, as in every Rust program ([`handle_alloc_error`](https://doc.rust-lang.org/std/alloc/fn.handle_alloc_error.html)); step 3 is what keeps that away.

**What the hosts do.** `framebind-linux` (`wayland/client.rs`) and `framebind-windows` (`start/win32.rs`) install the decoder, the asset reader and the file reader right after `start_core`. No `unsafe` and no rule 9 entry are added.

## 7. Files an app names

- **Linux:** `HostFiles`, as on Android and the Mac.
- **Windows:** `HostFiles` gains a Windows half on std alone. Today `FilePath` refuses `C:\x` and passes `//server/share/x`.
  - `FilePath::new` also takes a drive path: one letter, `:`, then `\` or `/`. An addition, not a break.
  - The Windows reader refuses before the open: a path that starts with two separators (a network share, `\\?\`, `\\.\`) or with one (it lies on the working folder's drive, or on its share), a second `:` (an NTFS stream), a `..` part, and a part that is a device's name (`CON`, `NUL.txt`; [Naming files](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)) or ends in a dot or a space.
  - Network paths are refused because opening one makes Windows sign in to that machine: a path that came from outside could send the user's sign-in proof to a stranger. (Commonly known; no source was read for it.) An app that wants such a file reads it itself and uses the bytes.
  - After the open: a regular file, its size against the limit, as on Linux.

## 8. Assets

### 8.1 Where they lie

The program asks for its own path once, at start (`std::env::current_exe`), with links resolved.

| The program is in | Assets are in | Covers |
| --- | --- | --- |
| a folder named `bin` (Linux only) | `../share/<app id>/assets/` | `/usr`, `/usr/local`; an AppImage's `usr/bin`; Flatpak's `/app/bin` ([Flatpak's folders](https://docs.flatpak.org/en/latest/conventions.html)) |
| any other folder | `assets/` beside it | the archive that `framebind build` makes, `/opt`, a folder in the user's home, every Windows app |

- One rule gives one folder. There is no second place to look, so nothing can be put in front of the real one.
- No environment variable is read, neither `APPDIR` nor `XDG_DATA_DIRS`: whoever starts the app could set it.
- No such folder: every read answers `NotFound`, and one fixed line at start says `assets=0`, with no path in it.
- 0.1.0 ships archives only (the SDK plan's C8). The `bin` row is there so that a distribution's packager needs no patch.

### 8.2 The path rules

`AssetPath` refuses a climb, an absolute path, `:` and control characters already. `read_in` of `framebind-apple` (checked as written, then again with links resolved, then `HostFiles`) moves to `framebind-host`, and Apple, Linux and Windows use the one copy.

Windows adds three things, so an asset that loads there loads everywhere:

- **`\` in an asset's path is refused.** On Linux it is part of a name.
- **The case has to match.** Windows would open `Photo.PNG` for `photo.png`. The reader compares the resolved path with the one asked for and answers `NotFound` when they differ. That Windows answers the case as stored is unverified (task PL4).
- **No device names, no trailing dots.** `canonicalize` gives the folder in its `\\?\` form, which tells Windows "to disable all string parsing" (Naming files). The path is joined to that form.

### 8.3 Who can change them

Whoever can write the assets folder can nearly always write the program beside it, and with that own the app. So the host does not refuse a folder that others can write. The fonts have a stricter rule because they are *mapped*, and a mapped file that shrinks crashes the process; assets are read. The reader treats every asset as hostile input: the same limits and the same decoder as a picture from the network. The gap between the check and the open is the one the Apple reader states: someone who can use it can also replace the picture itself. On Windows a part swapped for a link to a share in that gap also makes Windows sign in to that machine.

A picture that must not be swapped belongs in the program: `Image::from_static`.

### 8.4 In development

- `framebind build linux`, `build windows` and `run` copy the app's assets folder into the output folder as `assets/`, on every build. The source is the new optional key `desktop.assets` in `framebind-desktop.properties`; without it the folder the Android half packs (`android/app/src/main/assets/`), so one folder serves all systems, as `scripts/build-apple.sh` does for the gallery. The checks are the script's: no link, no special file, no path the rules refuse, no two paths that differ only in case.
- **A plain `cargo run` shows no asset picture**, since cargo copies nothing. The guide says so and names `framebind run`. Rejected: the source folder's path compiled into a debug program (a home folder's name in a file people pass on), and a variable (8.1).
- **A gap found on the way:** the tool's Apple routes do not copy an app's assets; only the gallery's script does. No file of `crates/framebind-cli/src/apple/` names them. Task PL6 reports it to the SDK's session and does not fix it.

## 9. Pictures an app decrypts itself

A vault's own photos come as bytes in memory: `Image::from_bytes` or a loader.

- **No file, no cache of the system, no log.** The decoder takes a slice and answers a buffer. It calls nothing of the system: no temporary file, no thumbnail store, no other process. WIC, gdk-pixbuf and glycin would each add code we do not control to that sentence.
- **Wiped.** The encoded bytes and the result are `Zeroizing`. The packages' own buffers are plain vectors, but they come from the app's allocator, and `app!` installs `ZeroOnFree` by default ([D-SEC-09](../decisions.md#d-sec-09)): every block is zeroed as it is freed. Neither Android's nor Apple's decoder gives this; both keep buffers of their own that nobody wipes. With `zero_on_free = off` the packages' buffers are not wiped.
- **What stays:** the texture on the GPU until the picture is released, and pages the system wrote to its swap file while they were in use. Both are as on the other systems (the base design, 13.3 and 13.7).
- **Error messages** of the packages are dropped at the border; only `ImageError` leaves. `zune-jpeg`'s and `zune-core`'s `log` features stay off.

## 10. Threat model

**What is protected:** the pixels and bytes of every picture, and the app's process, which in a vault holds keys.

**Who attacks:** a hostile file from the network, a picker, a share or the user's disk; someone who can write the assets folder; another program that installs a codec (Windows).

| Attack | What stops it | What is left |
| --- | --- | --- |
| A file that breaks a decoder's memory | no `unsafe` in the four decoders | `unsafe` in `crc32fast`, `simd-adler32`, `flate2`; a fault of the compiler |
| A small file that unpacks to gigabytes | the header's limits, then the 256 MiB estimate, before the first pixel; PNG stops at the picture's size | an estimate that is wrong for a kind of file: task PL2 measures the peak for each kind |
| A file that decodes for minutes | at most 100 scans; the 10 s limit; two threads, not the app's | about 1 s of a lossy WebP, more on a slow computer. A shown picture is asked for again only as the cache already bounds it |
| A decoder that panics | caught, `Malformed`; the pool's thread lives on | the panic hook logs a file name and a line, never the message ([D-SEC-16](../decisions.md#d-sec-16)) |
| A stack overflow | none of the four was seen to recurse on input; the fuzz run is the check | it would end the process |
| Many pictures at once | two threads, one large decode, by pixels in the cache and by memory in the decoder, the cache's bounds | none new |
| A hostile colour profile or EXIF block | 64 KiB, a fixed list of tags, checked offsets, their own fuzz target | wrong colours |
| An asset path that climbs, or a link that leads out | `AssetPath`, then the two checks of `read_in` | none known |
| A swapped asset | nothing: it is hostile input and meets the limits | another picture is shown; on Windows a part swapped for a link to a share between the check and the open makes Windows sign in there |
| A foreign codec in the process (Windows) | no WIC | none |
| A network path that makes Windows sign in | refused before the open | a link on the disk that points to a share is followed |
| A swapped package on crates.io | `Cargo.lock` with checksums, `cargo deny check`, `zune-jpeg` and `image-webp` pinned | an app builds with newer patches of the other two (D-PROC-19) |

**A process of its own for the decoder: not in 0.1.0.** What it would give: a broken decoder could not read the app's memory. What it costs: a second program or a second start of our own; a sandbox for each system, all of it `unsafe` or a new package; pixels handed over in shared memory; a start of some milliseconds and some megabytes for each process (estimates); a design for what an app sees when it dies. Its worth is highest for C decoders, and these are not C. It becomes worth it with HEIF or AVIF, or once a flaw is found in the `unsafe` parts. The port allows it later with no change for apps.

## 11. What was measured

On 2026-12-26, on the shared Linux machine (Debian 13, x86_64, 8 processors), in a scratch crate outside the repository, since deleted. Release build with LTO, one codegen unit and stripped, as ours. The compiler was the machine's default, Rust 1.99.0, not the version our `rust-toolchain.toml` pins. The machine is shared, and each time is the best of several turns, so times are a guide and sizes are firm. The empty program is 311,552 bytes.

| Added | Bytes |
| --- | --- |
| `png` | 123,448 |
| `zune-jpeg`, plain | 375,912 |
| `zune-jpeg` with processor instructions | 411,160 |
| `image-webp` | 230,496 |
| `gif` | 28,776 |
| the four, plain | 754,688 |
| the four, JPEG with instructions | 788,000 |
| `moxcms`, plain | 174,976 |
| the four and `moxcms`, plain | 924,120 |
| `image` with the four formats | 917,032 |

A picture of 4,000 by 3,000 pixels made from a gallery photo:

| Decode | Time | Peak memory of the process, with the file |
| --- | --- | --- |
| JPEG, full size, plain | 79 ms | 51 MB |
| JPEG, full size, with instructions | 41 ms | 51 MB |
| JPEG at a quarter of each side, plain | 28 ms | 11 MB |
| JPEG at a quarter of each side, with instructions | 28 ms | 11 MB |
| PNG, whole | 128 ms | 62 MB |
| PNG, row by row | 114 ms | 15 MB |
| WebP, lossless | 181 ms | 93 MB |

- The gallery's photos at their own size: the 22 JPEG 1.6 ms in the mean (0.7 with instructions), the 6 PNG 0.8 ms, the 4 WebP 9 to 17 ms.
- **Cut files.** The three large ones and one GIF, each cut in half and each without its last 20 bytes: all eight were refused with an error, JPEG in strict mode.
- **Not measured:** any system's own decoder, Windows, ARM, a progressive JPEG, a lossy WebP of that size, our own code. The plan does each.

## 12. Questions for the maintainer

**Answered on 2026-12-26: yes to all five as recommended.** Four packages in the app, the same decoder on Windows, no HEIC in 0.1.0, a switch, the safest JPEG build. HEIC is to be named in the docs as not in 0.1.0, so that it can be added later (section 3.4).

1. **May the app carry its own picture decoders on Linux and Windows?** Today the framework ships none and uses the system's. Linux has none that is always there. *Yes* adds four packages (section 3.1; 15 entries in the lock file, all free licences) and about 0.75 MB to an app of about 6.5 MB. PNG, JPEG, WebP and still GIF then work on every machine. *No* means pictures on Linux depend on what the user has installed. **Recommended: yes.** No memory-unsafe code of the decoders themselves meets a stranger's file.
2. **Should Windows use the same decoders, or Windows' own?** Windows' own costs no size and Microsoft patches it. But it reads WebP only on machines that have an extra from the Store, and another company's decoder installed on the PC could run inside your app, a vault among them. **Recommended: the same as Linux,** about 0.8 MB, one code path that is tested everywhere.
3. **Is it fine that iPhone photos (HEIC) do not show on Linux and Windows in 0.1.0?** The app gets a clear "not supported" and can say so. Adding them needs a decoder with patent questions, or Windows' own with the risks above. **Recommended: yes, leave them out,** say it in the release notes, and take it up after 0.1.0.
4. **Should an app without pictures be able to leave the decoders out?** A switch in the app's build file saves it the 0.75 MB. It is on by default, so nobody has to know of it. It costs one more setting to test and explain. **Recommended: yes.**
5. **The safest JPEG build or the fastest?** The fast one uses special processor instructions through code the compiler cannot check, about 220 lines with `unsafe`. A photo at its full 12 megapixels takes 41 ms with it and 79 without; shown at a quarter of its size, as pictures mostly are, both take 28 ms. The size differs by 35 KB. Rule 17 may show the plain build behind the system's own decoder. **Recommended: the safest,** and look again if the comparison shows a gap people can see.

**The colour converter and the EXIF reader** need no package if the design is accepted as it is (section 3.3).

## 13. Unverified

| What | Settled by |
| --- | --- |
| Size and speed on Windows and on ARM | PL9 (Windows). ARM: no task; recorded as not measured |
| Whether the Store's WebP and HEIF extensions come with some editions of Windows; AVIF in WIC | not needed with the answers recommended |
| Whether `windowscodecs.dll` hands out its decoders directly; WIC on a cut file; WIC's scaled JPEG | PL9, for the comparison only |
| That `canonicalize` answers the stored case on Windows | PL4 |
| Peak memory of each kind of file against the estimate | PL2 |
| That GIF, AVIF, BMP and CMYK behave on Android as the table of section 5 says | no phone is used; the table says "not in our tests" |
| How the decoders do on hostile files of our own making | PL2 (tests, fuzzing) |
| That no other HEIF decoder in Rust fits | the search was short |
| That the crate's name is free on crates.io | not asked: the question would have sent an unpublished name to an outside service. The maintainer or the release lane checks it |
