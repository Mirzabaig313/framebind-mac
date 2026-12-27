# Apple text input: fields, keys, Back, the safe area and fallback fonts on Mac Catalyst and iPhone (design)

**Date:** 2026-12-08
**Status:** design, approved by the maintainer on 2026-12-08 with the changes recorded in section 8 (revised the same day after plan review 1); not built. The plan is [`../plans/2026-12-08-apple-text-input.md`](../plans/2026-12-08-apple-text-input.md).
**Surfaces:** `crates/framebind-apple` (new exports, their checks and tests), `apple/FramebindHost` (the Swift shell: `Common/` and `iOS/`), `apple/Gallery/Info.plist` only if a key is found missing; additive public items in `framebind-core` and `framebind-text`; `benchmarks/apple-swiftui` (a Fields page and a Text page); `scripts/compare-apple.sh` (Fields, Japanese typing, Text and keystroke scenarios, after slice B's task 16 builds the script) and its reader `scripts/keystroke-latency.ts`; only if to-verify 8 fails, a small Catalyst AppKit bundle for Secure Event Input and its build line in `scripts/build-apple.sh` (5.16). Android behaviour unchanged.
**Decision labels:** D-IOS-19 for the slice, its order and the trackpad Back (5.13, 5.14); D-IOS-20 for the key route while a field has the focus (5.15); D-SEC-20 for what a secret field tells the platform about its geometry (5.11); D-SEC-21 for sensitive copies off the iPhone (5.12); D-SEC-22 for a secret field's traits: secure entry kept on reveal, Writing Tools off, Secure Event Input (5.16); D-TEXT-09 for the generic font chain (5.1 to 5.3, 5.6). `docs/decisions.md` ends at D-IOS-18, D-SEC-19 and D-TEXT-08.
**Read first:** the [iOS host design](2026-11-15-ios-host-design.md) §5.2, §5.4, §6, §7, §8.1, §8.2, §12, the export table of §2.5 and the state table of §7 (the brief calls it approved; its own status line reads "design, not approved, not built", and all eight of its decisions are made, D-IOS-07 to D-IOS-15; this design builds on it and lists each place where it now differs, section 11); [slice B's design](2026-12-06-metal-window-design.md) and its plan's Execution notes of tasks 9 to 14; [`../host-contract.md`](../host-contract.md) §6 to §10 and §17.

Paths are relative to `framebind/`. "iOS design §n" is the iOS host design. **(to verify)** marks a fact a builder checks before code relies on it; section 10 lists them all, each marked "on Catalyst" or "needs a device".

## 1. Why

The maintainer ran the Mac Catalyst gallery built from slice B on 2026-12-08 and reported:

1. Typing into a text field does nothing.
2. The page draws under the window's title bar: the Home header and the Back button sit under the traffic lights, where macOS takes the clicks.
3. Japanese, Chinese, Korean, Arabic and emoji text show as boxes.
4. "Is back page not built?": the Apple host has no system Back at all.

What the code holds at HEAD (slice B's task 14 is commit `6a121648`; the module-folders move of `framebind-host` is commit `fe084afd`):

| Area | Exists | Missing |
| --- | --- | --- |
| Exports (`crates/framebind-apple/src/ffi/mod.rs`, `framebind_host.h`) | create, destroy, attach, resize, detach, submitted and presented frames, page dark, frame, next deadline, foreground, touch, cancel touches, scroll, config | keys, text input, requests, clipboard, insets, Back |
| The safe area | `HostCore::insets` (`crates/framebind-host/src/host/mod.rs`) and `Env::safe_area`; the gallery's root pads by it (`crates/framebind-gallery/src/lib.rs`: `.safe_area()`) | an export, and the shell's `safeAreaInsets` |
| Fonts | the primary font, mapped from `/System/Library/Fonts` (`crates/framebind-apple/src/fonts/mod.rs`); fallback entries are decoded, their paths checked, and no file of theirs opened | a fallback chain; `FontDiscovery.swift` finds the primary only |
| Back | `HostCore::back`, `HostCore::can_go_back`, `App::back` with `BackEvent` | every export, the shell's recognizers, Escape |
| Android (the twin) | `crates/framebind-android/src/ime/` (op codes, `editor_info`, `key`, `DeadKeys`, `request.rs`), `host/mod.rs` (`key`, `ime_edit`, `ime_text`, `editor_info`, `take_request`, `paste`, `copied`, `insets`, `back`) | |

## 2. Scope

**In scope**

1. **The safe area:** `framebind_host_insets` and the shell's `safeAreaInsets`, so pages start below the Catalyst title bar and inside the iPhone's status bar and home indicator.
2. **System Back:** `framebind_host_back`, `framebind_host_can_go_back` and `framebind_host_back_swipe`; the shell's after-call step that syncs Back; the left-edge pan for iPhone; Escape and Command-[ (through the key path); the VoiceOver escape (`accessibilityPerformEscape`).
3. **Two-finger trackpad Back on Catalyst** (the maintainer, 2026-12-08: in this slice): a horizontal two-finger swipe that no scroll view takes with its direction goes back, with the same `BackEvent` sequence as the edge pan; over a horizontal scroll view at its start, the swipe goes back, as Safari does (5.13).
4. **The hardware keyboard** (iOS design §5.2): non-character keys, the Command and Option mapping, key repeat, Escape as Back, and the key route while a field has the focus or composes (5.15).
5. **Text input** (iOS design §6.1 to §6.5): `KeyInputView` with `UITextInput`; the new core queries the iOS design marks new (`ImeText::Range`, `App::ime_rect`, `App::ime_offset_at`); the traits from `InputConfig`; secure entry, kept on for a revealed secret, Writing Tools off for secrets, and Secure Event Input on Catalyst (5.16); marked text with the candidate bar placed by `firstRect`; dictation and autocorrection.
6. **The clipboard** (iOS design §6.7): copy, sensitive copy, clear-if-ours, paste, the paste prompt.
7. **The keyboard's overlap with the safe area** (iOS design §6.6), for iPhone.
8. **The fallback font chain** (iOS design §8.1 step 2): the cascade list, faces by PostScript name, the allowed folders, emoji.
9. **Rule 17:** a SwiftUI Fields page and a Text page in `benchmarks/apple-swiftui`, and a recorded comparison on Catalyst (typing, Japanese typing, the Text page's memory, keystroke to present).
10. **Docs and the closing verify.**

**Not in scope**

- The rest of I5 host state: Dynamic Type, Bold Text, Low Power Mode, Reduce Motion and dark-mode changes after start (the shell sends `config(scale, 1.0, 0, dark)` once).
- The system edit menu (`UIEditMenuInteraction`), AutoFill, `textContentType`.
- `allowsThirdPartyKeyboards` and the app-wide refusal of third-party keyboards (iOS design §12.2; milestone I10 with the privacy cover).
- VoiceOver (I9), plugins (I8), the privacy cover and capture detection (I10).
- Dead keys: iOS composes them as marked text (iOS design §5.2), so `DeadKeys` stays Android's.
- Right-to-left layout: Arabic draws in its joined forms from the right font, in left-to-right line order (the framework's right-to-left work is roadmap R-CORE-18).
- A forward swipe (two fingers to the left): the framework has no forward navigation.
- Reading the user's "Swipe between pages" setting (5.14): the swipe is always on.
- Writing Tools in fields that hold no secret: they stay as the system sets them (the maintainer, 2026-12-08).
- The background detach of iOS design §11.1 (slice B's open item 1).

## 3. Constraints

1. **Android does not change.** Every Android check of "Verify a change" passes unchanged; Android sends no new value.
2. **One rule in one place (rule 20).** Decisions that can be tested in Rust live in Rust: the key mapping, the Back swipe's thresholds, the trait policy, the request encoding. The Swift shell maps platform values to codes and back, and decides nothing.
3. **Hostile input (guideline 38, rule 69).** Every value from Swift is checked in Rust: handles, codes, bit sets, offsets and ranges, lengths, buffer capacities, finite floats, UTF-16 decoded strictly (`decode_utf16`).
4. **Secrets (rules 7 and 8, guideline 37).** The keyboard and Swift never get a secret's text from a query, nor a geometry measured from it (section 6, D-SEC-20). The one path that hands a secret's text to Swift is the sensitive copy of a revealed secret, on an iPhone only, to put it on the pasteboard (5.12, section 6). Swift logs nothing, and zeroes every `[UInt16]` it hands to or fills from Rust (5.7). Every new type that holds text has a hand-written `Debug` that prints lengths at most.
5. **Rule 11.** Every per-event path (key, edit, query, insets, the keyboard's overlap, Back, the edge pan, scroll-as-Back) has a heap-count test at its exact number and a no-frame-at-rest test; the per-frame after-call step (`can_go_back`, then the request drain) has a 0-heap test.
6. **Catalyst proves only some things** (iOS design §14). The software keyboard, iOS's fonts, secure entry's keyboard replacement and the keyboard overlap need a device.
7. **Xcode only per command,** `DEVELOPER_DIR=/Applications/Xcode-beta.app/Contents/Developer`; nothing runs `xcode-select`.
8. **Catalyst-only Swift sits behind `#if targetEnvironment(macCatalyst)`,** so the iPhone build and the `ipa` route compile the same files without it.
9. **Rule 84 and the restructure.** The module-folders move put every framework crate's modules with children into `name/mod.rs` (`framebind-host` in commit `fe084afd`); a final sweep takes the leftovers. Paths in this design and the plan name the tree as it is: `crates/framebind-host/src/host/mod.rs`, `mapped_file/mod.rs`, `mapped_file/mmap/mod.rs`, `app_config/mod.rs`.

## 4. Facts settled on this Mac (2026-12-08)

The CoreText and UIKit facts were read by throwaway Swift programs in the session's scratchpad, built with `swiftc -target arm64-apple-ios16.0-macabi` and the `iOSSupport` paths (the build line of `scripts/build-apple.sh`); the font files' faces and tables by a read-only Python script and `xxd`; all deleted after. None printed or read user text.

1. **The safe area on Catalyst.** A scene-based Catalyst app whose root view is a plain `UIView`: `safeAreaInsets` is top 32, left 0, bottom 0, right 0 points, with the view's bounds 1,024 by 768 points (the whole window) at a `nativeScale` of 2. So the view extends under the title bar, and the title bar is in the safe area: 64 px at scale 2. `UIWindowScene.titlebar` did not link with this build line (`_OBJC_CLASS_$_UITitlebar` undefined); nothing in this design uses it.
2. **The cascade list.** `CTFontCopyDefaultCascadeListForLanguages(CTFontCreateUIFontForLanguage(.system, 0, nil), languages)` gives 41 entries on Catalyst, the same list as a macOS build of the same program, for `["en"]`, `["ja", "en"]` and this Mac's preferred languages. The primary font is `.SFNS-Regular` in `/System/Library/Fonts/SFNS.ttf`.
   - 30 entries have a file URL: 19 under `/System/Library/Fonts/`, 10 under `/System/Library/Fonts/Supplemental/`, and Apple Color Emoji (`/System/Library/Fonts/Apple Color Emoji.ttc`, 192,120,460 bytes, the last entry).
   - **11 entries have no URL,** in the descriptor or in a font made from it: `.AppleSystemFallback-Regular`, `.AppleSymbolsFB`, `.AppleUrduFont-Regular`, `.AppleJapaneseFont-Regular`, the four Chinese ones (Simplified, Traditional, Hong Kong, Macao), `.AppleKoreanFont-Regular`, `.AppleThaiFont-Regular`, `.AppleIndicFont-Regular`. They are virtual fonts. Their own cascade attribute is empty, and `CTFontCreateForStringWithLanguage` on the virtual font gives the virtual font back. So the cascade list alone does not reach a Japanese, Chinese, Korean, Thai or Devanagari file.
   - **`CTFontCreateForStringWithLanguage` on the UI font** with a fixed sample character and a language reaches the files:

     | Sample, language | Face | File | Bytes |
     | --- | --- | --- | --- |
     | あ, `ja` | `.HiraKakuInterface-W4` | `/System/Library/Fonts/ヒラギノ角ゴシック W4.ttc` | 7,242,460 |
     | 个, `zh-Hans` | `.PingFangUITextSC-Regular` | `/System/Library/PrivateFrameworks/FontServices.framework/Resources/Reserved/PingFangUI.ttc` | 61,473,880 |
     | 個, `zh-Hant` | `.PingFangUITextTC-Regular` | the same file | |
     | 個, `zh-HK` | `.PingFangUITextHK-Regular` | the same file | |
     | 한, `ko` | `.AppleSDGothicNeoI-Regular` | `/System/Library/Fonts/AppleSDGothicNeo.ttc` | 55,323,000 |
     | ก, `th` | `.ThonburiUI-Regular` | `/System/Library/Fonts/ThonburiUI.ttc` | 77,008 |
     | क, `hi` | `.SFDevanagari-Regular` | `/System/Library/Fonts/SFIndia.ttc` | 2,269,684 |
     | ں, `ur` | `.NotoNastaliqUrduUI` | `/System/Library/Fonts/NotoNastaliq.ttc` | |
     | 😀, any | `.AppleColorEmojiUI` | `/System/Library/Fonts/Apple Color Emoji.ttc` | 192,120,460 |

     Without a language, the Chinese samples resolve to Hiragino, not PingFang.
   - **Faces in collections,** read from each file's `ttcf` header and each face's `name` and `fvar` tables (a read-only script): Hiragino W4 has 2 faces, name id 6 `HiraginoSans-W4` then `.HiraKakuInterface-W4`, so the UI face is face 1, not 0. `PingFangUI.ttc` has 32 faces, each a variable font (`fvar`) with 6 to 9 named instances; face 0's name id 6 is `.PingFangUITextSC-Default`, and `.PingFangUITextSC-Regular`, the name CoreText gives, is one of its named instances (TC, HK are faces 1 and 2, in the same form). `SFIndia.ttc` has 9 faces; face 1's name id 6 is `.SFDevanagari-Regular`. `AppleSDGothicNeo.ttc` has 18 faces, `.AppleSDGothicNeoI-Regular` face 1; `ThonburiUI.ttc` 2, `.ThonburiUI-Regular` face 0 (and an instance of it); Apple Color Emoji 2, `.AppleColorEmojiUI` face 1. CoreText's own descriptor lists count named instances too (268 for PingFang, 81 for SFIndia), so their order is not the face order.
   - **Links.** `/System/Library/PrivateFrameworks/FontServices.framework/Resources` is a link to `Versions/Current/Resources`, and `Versions/Current` a link to `A`: the PingFang file resolves to `/System/Library/PrivateFrameworks/FontServices.framework/Versions/A/Resources/Reserved/PingFangUI.ttc`, inside the same framework folder. No returned path under `/System/Library/Fonts` is a link.
   - **Not returned:** nothing under `/System/Library/AssetsV2` (it holds downloadable fonts here, such as `TsukushiAMaruGothic.ttc`) or `/Library/Fonts` (it holds one link, `Arial Unicode.ttf`, into `/System/Library/Fonts/Supplemental`).
3. **Font sizes against the cap.** `MAX_FONT_BYTES` is 64 MiB (`crates/framebind-host/src/mapped_file/mod.rs`). PingFang (61,473,880) and Apple SD Gothic Neo (55,323,000) fit; Apple Color Emoji (192,120,460) does not.
4. **"Swipe between pages."** A Catalyst app's `UserDefaults.standard` reads the global domain: it read `com.apple.swipescrolldirection` as 1, as `defaults read -g` does. `AppleEnableSwipeNavigateWithScrolls` is absent from the global domain on this Mac (`defaults read -g` says so, and the app reads `nil`). Whether that key is what System Settings writes for this setting is not checked: no one toggled the setting.
5. **Emoji in the framework.** Both faces of Apple Color Emoji hold `sbix`, `glyf` and `morx` tables and no `GSUB` (read from the file's table directory). `framebind-text` reads `sbix` and `CBDT` colour bitmaps (`font/mod.rs`: `ColorFormat::Bitmap`) and COLR layers (`layout/mod.rs`: the colour sources); the ignored test `system_emoji_font_draws_in_color` (`layout/tests.rs`) draws two emoji from this Mac's Apple Color Emoji. The Metal backend has a `ColorGlyph` pipeline (`metal/pipelines.rs`). COLRv1 emoji are drawn on Android since milestone 2b (`docs/status.md`). So the brief's premise that colour emoji are drawn nowhere does not hold: on Catalyst today emoji show as boxes because the chain holds the primary font alone, and the emoji file is also above the cap. What shows if the colour path fails for a glyph is not read: the `glyf` table may hold outlines (then a one-colour emoji) or empty glyphs (then nothing, since `framebind-text` gives a glyph with nothing to draw an empty bitmap); to-verify 21. ZWJ sequences and flags in this font are formed by `morx`, Apple's own substitution table, not `GSUB`; whether the shaper (rustybuzz) applies it is to-verify 20.
6. **The core's keyboard target.** `App::keyboard_input` (`app/mod.rs`) takes keys and edits for the field the app has queued a `StartInput` for (`ime.focused`, set in `sync_input`), whether or not a host drained it. So keys reach a field before the request drain exists; the drain is still needed to show the keyboard and to tell it the selection.
7. **The scroll routing** (`crates/framebind-core/src/app/scroll.rs`, re-read after commit `6a121648`). `App::scroll_input` returns whether a frame is wanted; which element took a trackpad `Begin` is private (`take_scroll`, `self.scroll.held`). `AxisScroll::Begin` carries `delta_dp`, the first move along the handler's axis, so a view at its edge refuses a `Begin` towards that edge. A `Begin` no handler takes with its delta is offered again (`offer_without_direction`) with a `delta_dp` of 0, outermost first and moving inwards, and a view that can scroll takes that one to stretch. So after `scroll_input` a horizontal scroller at its start always holds a rightward swipe, and the routing does not say whether the first pass took it.
8. **Fallback hints.** `FontCollection` looks up an emoji cluster only in slots whose `lang` tags hold `Zsye`, and a CJK, Greek, Cyrillic, Arabic, Hebrew, Devanagari, Bengali or Thai cluster first in slots with the matching tag (`fallback/mod.rs`: `Hint`, `font_for`, `emoji_font_for`). A slot with no tag is reached only by the plain chain scan, which reads every earlier unread file once. So Apple entries need a language tag.

## 5. Decisions

Each has options, a recommendation and its cost.

### 5.1 How the chain reaches the virtual cascade entries (D-TEXT-09)

| Option | Cost |
| --- | --- |
| a. The cascade entries with a URL only | Japanese, Chinese, Korean, Thai and Devanagari stay boxes (fact 4.2) |
| b. A table from Apple's virtual names (`.AppleJapaneseFont-Regular`, ...) to a sample character and a language | Keyed on private names: a rename in a later OS drops that script silently |
| c. The cascade entries with a URL, in order, then one probe per script from a fixed list of (sample character, language) pairs through `CTFontCreateForStringWithLanguage` on the UI font, the user's preferred languages first, duplicates (same file and face) removed | No private name; the list names scripts, not fonts. Order between scripts barely matters, since their coverage does not overlap, except Han: the probes for `ja`, `zh-Hans`, `zh-Hant`, `zh-HK` and `ko` are ordered by `Locale.preferredLanguages`, so a Japanese user gets Hiragino first for a shared character |

**Approved: c** (2026-12-08), with the split of decision 3 of section 8: Swift finds files, Rust decides the rest.

- **Swift** sends, after the primary, the cascade entries with a URL in CoreText's order (kind `FRAMEBIND_FONT_FALLBACK`), then one entry per probe of the fixed list, each with its probe's code in `kind` (5.6). It tags nothing, orders nothing and removes no duplicate.
- **Rust** (`framebind-apple`'s `fonts` module) maps each probe code to its tag, and `FontCollection::from_chain` (5.3) merges duplicates and orders by the user's language. The fixed list, each probe with the tag Rust gives its entry: あ `ja`, 个 `zh-Hans`, 個 `zh-Hant`, 個 `zh-Hant-HK`, 한 `ko`, ก `th-Thai`, क `hi-Deva`, and the emoji 😀 `und-Zsye`. The tags are what `Hint::of_langs` reads: the `ja`, `zh` and `ko` languages give the CJK hint, and a script subtag (`Thai`, `Deva`, `Zsye`) its own; a bare `th` or `hi` steers nothing. The table from code to tag is Apple's, so it lives in `framebind-apple`, not in `framebind-text` (guideline 23).
- **Duplicates.** Cascade entries carry no tag. The emoji probe gives the same file and face as the cascade's last entry; `from_chain` (as built, D-TEXT-09: it compares the `FaceName` as given, so both entries must reach Rust with the same PostScript name, or both without one) keeps the first entry of a file and face in its place and adds the later duplicates' tags to it, so the cascade's emoji entry carries `und-Zsye`.
- **Order between scripts** barely matters, since their coverage does not overlap, except Han. `from_chain` orders with `LocalePref`, the rule `from_fonts_xml` applies to its `prefer_lang`: entries tagged with the locale's language (and, for Chinese, its script) come first, then the same language in another script, then the rest, each group in the order sent. The locale is the one `framebind_host_create` takes, `Locale.preferredLanguages.first`. **Limit:** only the first preferred language steers, as on Android, where `prefer_lang` is the system locale; a user whose first language is English and second Chinese gets the fixed order, Japanese first, for a Han character no other entry covers. Passing the whole list needs a change to `framebind_host_create`'s signature, which this design does not make.
- Urdu is left out: SF Arabic (a cascade entry) covers its letters, and a Nastaliq entry tagged `Arab` would take every Arabic run.

### 5.2 Where a PostScript name becomes a face index (D-TEXT-09)

| Option | Cost |
| --- | --- |
| a. Swift passes an index from `CTFontManagerCreateFontDescriptorsFromURL`'s order | That order is not documented as the file's face order |
| b. Rust scans the collection's faces at create, on the main thread | 32 `name` and `fvar` tables of PingFang read before the first frame |
| c. Rust scans on the `font-reader` thread when the slot is first read, at most `MAX_COLLECTION_FACES` faces (256) | The first read of a slot costs the scan; nothing at create |

**Approved: c** (2026-12-08). The match (fact 4.2): the first face whose `name` id 6 equals the name; else the first face with an `fvar` named instance whose PostScript name (the instance's `postScriptNameID`) equals it. A match on an instance gives its face; the instance's axis values are not applied, since `framebind-text` sets the weight axis per text style (`weight/mod.rs`). A new public `FaceName::{Index(u32), PostScript(String)}` (`#[non_exhaustive]`) says which face a chain entry means; `fonts_xml` entries keep `Index`. A name no face within the bound carries makes the slot `Missing`, as an unreadable file does.

### 5.3 The generic chain constructor (D-TEXT-09)

`FontCollection::from_chain(primary: ChainFont, fallbacks: Vec<ChainFont>, prefer_lang: Option<&str>, load) -> Result<FontCollection, TextError>`, where `ChainFont { file: String, face: FaceName, langs: Vec<String> }` (`#[non_exhaustive]`, built with `pub const fn new(file: String, face: FaceName, langs: Vec<String>)`: a `const fn` may take and move owned values, checked with `rustc` on this Mac on 2026-12-08, so guideline 40 holds; an `impl Into<String>` argument cannot be `const`).

- The primary is a `ChainFont` too, read through `load` at once as `from_fonts_xml` reads its default, so a fallback equal to the primary (same file and face) is dropped as a duplicate. Its errors are `from_fonts_xml`'s: `TextError::BadFontList` when the primary cannot be read or its name names no face, `TextError::BadFont` when it does not parse.
- The steps, in order: duplicates merged (the first of a file and face stays in its place and takes the later ones' tags), the primary's duplicates dropped, then a stable sort by `LocalePref`'s rank when `prefer_lang` is given (5.1).
- `from_fonts_xml` keeps its signature, its order and its duplicate rule, and pushes its slots through the same private step, so Android's chain and its tests do not change.

**Approved** (2026-12-08) as first written; the signature above differs from the first text by the primary as a `ChainFont`, `prefer_lang` and the `Result` (review 1, decision 3 and its Minor on duplicates of the primary), and goes to the maintainer with the public-API diff (section 8, item 2). The alternative, an Apple-only constructor beside `from_fonts_xml`, copies the slot building (rule 20).

### 5.4 The allowed font folders

The rule `MappedFile::open_in` and `fonts::checked_path` already apply (`crates/framebind-host/src/mapped_file/mmap/mod.rs`: `under_folders`, `resolve_in`): the path as given lies below one of the folders, absolute, with at least one normal component below the folder and no `.` or `..`; then the path with every link resolved (`canonicalize`, in `resolve_in`) lies below one of the folders too; the file is opened with `O_NOFOLLOW` and `O_NONBLOCK` on iOS and mapped read-only. A link inside a folder that leads out is refused by the resolved check (`resolve_in`); a path outside every folder, a link from outside into a folder among them, by the as-given check.

| Option | Cost |
| --- | --- |
| a. `/System/Library/Fonts` only (today) | Chinese has no font on Catalyst |
| b. `/System/Library/Fonts` and `/System/Library/PrivateFrameworks/FontServices.framework` | PingFang passes as given (`.../Resources/Reserved/...`) and resolved (`.../Versions/A/Resources/Reserved/...`). The folder also holds the framework's code; a file there that is not a font is refused by `Font::from_data`. Both folders are on the signed, read-only system volume |
| c. As b, with the two `Reserved` folders instead of the whole framework | Narrower; a `Versions/B` in a later OS drops Chinese |

**Approved: b** (2026-12-08), with the iPhone's list read on a device (to-verify 12). `/System/Library/AssetsV2` and `/Library/Fonts` are not added: no cascade entry or probe returned a path there. Widening the list needs the maintainer's yes (slice B's design, choice 1). Option c fails closed and is narrower, but it needs both `Resources/Reserved` paths (as given and resolved) and drops Chinese at a `Versions/B`; b with the two checks and `O_NOFOLLOW` is kept (review 1).

### 5.5 The size cap for mapped fonts on Apple

| Option | Cost |
| --- | --- |
| a. Keep 64 MiB | Apple Color Emoji (192 MB) is refused: emoji stay boxes |
| b. `MAX_MAPPED_FONT_BYTES`, 256 MiB, in `framebind-apple`, passed to `open_in` for every Apple entry; Android keeps 64 MiB | Address space only: a mapping costs the pages read, and the emoji file is read glyph by glyph (`sbix` strikes) |
| c. 512 MiB, as iOS design §8.2 proposed | More room than any file measured needs |

**Approved: b** (2026-12-08). The iPhone's emoji file size is a device check (to-verify 13).

### 5.6 How the font entries carry their script (D-TEXT-09)

Fact 4.8: without tags, the first emoji reads every earlier unread file, and the emoji's colour lookup finds nothing.

| Option | Cost |
| --- | --- |
| a. `FramebindFontEntry` gains `const uint8_t *lang; size_t lang_len;` (UTF-8, at most 35 bytes, a BCP 47 tag) | The struct grows from 40 to 56 bytes, `kind` moves to byte 48; `FRAMEBIND_HOST_ABI_VERSION` becomes 2; a free-form string from Swift that Rust parses; the tagging decided in Swift |
| b. Rust guesses tags from the PostScript name | Private names again (5.1 b) |
| c. Fixed probe codes in the existing `kind` field, a closed set; Rust maps each to its tag | No new field, no ABI version change; the probe list is fixed in the header and in Rust, and a new script is a new code |

**Decided: c** (the maintainer, 2026-12-08, decision 3 of section 8; it replaces the first approval of a). The entry stays as it is: `{ const uint8_t *path; size_t path_len; const uint8_t *postscript_name; size_t postscript_name_len; int32_t kind; }`, 40 bytes, align 8, `kind` at byte 32, and `FRAMEBIND_HOST_ABI_VERSION` stays 1. `kind` becomes a closed set:

| Code | Name | Rust's tag |
| --- | --- | --- |
| 0 | `FRAMEBIND_FONT_PRIMARY` | none |
| 1 | `FRAMEBIND_FONT_FALLBACK` (a cascade entry) | none |
| 2 | `FRAMEBIND_FONT_PROBE_JAPANESE` | `ja` |
| 3 | `FRAMEBIND_FONT_PROBE_CHINESE_SIMPLIFIED` | `zh-Hans` |
| 4 | `FRAMEBIND_FONT_PROBE_CHINESE_TRADITIONAL` | `zh-Hant` |
| 5 | `FRAMEBIND_FONT_PROBE_CHINESE_HONG_KONG` | `zh-Hant-HK` |
| 6 | `FRAMEBIND_FONT_PROBE_KOREAN` | `ko` |
| 7 | `FRAMEBIND_FONT_PROBE_THAI` | `th-Thai` |
| 8 | `FRAMEBIND_FONT_PROBE_DEVANAGARI` | `hi-Deva` |
| 9 | `FRAMEBIND_FONT_PROBE_EMOJI` | `und-Zsye` |

Any other code refuses the call, as an unknown kind does today. Codes 0 and 1 keep their meaning, so the shell of today stays valid; the new codes are additive, as every other task's new codes are.

### 5.7 Text out to Swift: caller buffers

iOS design §2.5 hands text out in `FramebindText` that Swift frees with `framebind_text_free`.

| Option | Cost |
| --- | --- |
| a. `FramebindText` and `framebind_text_free` | An owned pointer across the boundary; a leak if Swift misses a free; one more export |
| b. Swift passes a buffer it owns (`uint16_t *out, size_t capacity`) and Rust writes into it, returning the units written (or -1) | Swift knows the length first: the range's length for `text(in:)`, `text_units` in the request for a copy. Rust's own copy is wiped once written |

**Approved: b** (2026-12-08). Swift zeroes its buffer (`memset_s`) after it made the `String`; the `String` itself cannot be wiped (iOS design R17). The same holds the other way: the `[UInt16]` arrays Swift makes from a `String` to hand text to Rust (`insertText`, `setMarkedText`, `replace(_:withText:)`, the paste) are zeroed with `memset_s` right after the call, the Swift twin of guideline 73.

### 5.8 Where Apple's requests are encoded

Android encodes requests in `crates/framebind-android/src/ime/request.rs` for JNI.

| Option | Cost |
| --- | --- |
| a. Move `request.rs` into `framebind-host` as a pure move and share it | A pure move inside a crate another agent restructures; Kotlin's twin tests read its path |
| b. Apple's own `request/mod.rs` in `framebind-apple`: the kinds keep Android's numbers (`REQUEST_START_INPUT` 0 to `REQUEST_RESTART_INPUT` 9) and a C struct `FramebindRequest { int32_t kind; int64_t numbers[4]; size_t text_units; }`; a copy's text is fetched by a second call | About 40 lines with the same shape as Android's (the selection's four numbers) |

**Approved: b** (2026-12-08), recorded as a rule-20 follow-up: when a third host comes, the selection numbering moves to `framebind-host`. The struct uses its padding for one more field: `FramebindRequest { int32_t kind; uint32_t flags; int64_t numbers[4]; size_t text_units; }`, still 48 bytes, with one flag, `FRAMEBIND_REQUEST_TRAITS_CHANGED` (1): set on a `START_INPUT` or `RESTART_INPUT` whose editor traits differ from the last ones Rust handed out, so on a `RESTART_INPUT` Swift reloads the keyboard only when Rust says so; every `START_INPUT` while `KeyInputView` is first responder reloads it (5.16).

### 5.9 Key repeat

UIKit sends `pressesBegan` once for a held key. The framework acts on every repeat of an arrow or Backspace (`KeyEvent::repeat`).

| Option | Cost |
| --- | --- |
| a. A `UIKeyCommand` per navigation key with `wantsPriorityOverSystemBehavior = true` (iOS design §5.2); a command that fires while its key's press is held is a repeat | UIKit decides the rate; whether a key command also stops `pressesBegan` for that key, and whether it repeats on Catalyst, is to-verify 5 |
| b. `pressesBegan` and a host repeat timer in Swift | The system's repeat rate is a user default (a required-reason read) |

**Approved: a** (2026-12-08), settled by a probe in the keyboard task's first step; b is the fallback if a does not repeat on Catalyst. While a field composes, every key command is turned off (5.15), so the input method keeps its arrows.

### 5.10 Where the key mapping lives

**Approved: Rust** (2026-12-08; `crates/framebind-apple/src/keys/mod.rs`). Swift sends a key code (`FRAMEBIND_KEY_*`, mapped from `UIKeyboardHIDUsage`), the character (a Unicode scalar, or 0), the modifier bits (`FRAMEBIND_MOD_SHIFT` 1, `_CONTROL` 2, `_OPTION` 4, `_COMMAND` 8) and the repeat flag. Rust maps them (table below), runs `App::key_event`, and turns Escape and Command-[ into Back. The alternative, mapping in Swift as iOS design §5.2 has it, puts the mapping where no test runs.

| Pressed | Sent to the app |
| --- | --- |
| Command + A, C, X, V | `Char` with `ctrl` (the framework's menu shortcuts) |
| Option + Left, Right | `Left`, `Right` with `ctrl` (word moves) |
| Command + Left, Right | `Home`, `End` |
| Command + Up, Down | `Home`, `End` with `ctrl` (the text's ends) |
| Command + [ | Back `Invoked`, when the app can go back (in a field too, a deliberate chord) and the press is not a repeat; else not handled |
| Escape, no field focused | `App::key_event` first; not handled and the app can go back: Back `Invoked`; a repeat is not handled |
| Escape, a field has the focus | not handled: the field keeps the focus, and marked text keeps it for the input method (the maintainer, 2026-12-08) |
| Option + Backspace, Command + Z, other Command and Control combinations | not handled: the shell passes them to `super` |
| Characters with Option (accents) | the text system composes them (marked text), never this path, while a field has the focus |
| A character with no Command or Control, while a field has the focus | not handled: the text system types it through `insertText` (5.15) |
| Any hardware key while the field composes | not handled: the input method takes it (5.15) |

On Catalyst the Edit menu's Copy, Cut, Paste and Select All reach the first responder as `copy(_:)` and the rest before any press (to-verify 6); `KeyInputView` maps them to `ImeEdit::Menu`, and the Command-letter rows above are the path for an iPhone's hardware keyboard. A Command-letter press is not a plain character, so the row "A character with no Command or Control" leaves it to the table's first row.

### 5.11 What a secret field tells the platform (D-SEC-20)

`firstRect(for:)`, `caretRect(for:)` and `closestPosition(to:)` measure the text. For a masked secret the layout is of bullets, so they give the length only; for a revealed one they give each glyph's width to the keyboard process and the system.

| Option | Cost |
| --- | --- |
| a. Answer from the layout always | A revealed password's glyph widths leave the app |
| b. For a field where `InputKind::holds_secret` (or its buffer `is_secret`): `App::ime_rect` answers `[0, y, 0, height]` (the window's left edge, the top of the field's border box, no width, the box's height; the same for any text), and `App::ime_offset_at` the selection's end | The candidate bar and the dictation indicator sit at the left edge of the field's row, not the caret; neither exists for a secure field (iOS turns them off) |

**Approved: b** (2026-12-08). It is the geometry form of D-SEC-12 (no position measured from a text in `Debug`).

**Why no width and no x** (review of task 4, the coordinator's ruling, 2026-12-08; it replaces the first text, which answered the field's box and said the rule held for every `framebind-widgets` field). A field's box follows its text's width when its parent does not stretch it: a `secret_field` in a row, or in a column aligned to the start or the centre, is as wide as its padding, its text and the eye's room (`field/layout.rs`, `field/geometry.rs`, `framebind-layout/src/flex.rs`). Its width leaks the text's advance, and the `x` of a centred or end-aligned field moves with that width. So nothing of the width and nothing of `x` is answered: `x` is the window's left edge and the width is 0. The height is the field's, and a one-line field's height is its padding and one line of text, or its minimum height, whatever the text (a secret is one line to the keyboard); the tests include the empty text. `y` is the top of the box, which no text decides. `ime_offset_at` answers the selection's end, a number of UTF-16 units, which is the length `ime_text` already gives as bullets. The tests use secrets of different lengths as well as different glyph widths.

### 5.12 Sensitive copies on Catalyst (D-SEC-21)

Contract §8: where the platform cannot keep a sensitive clip out of clipboard history, the host refuses the copy. On Catalyst `UIPasteboard.general` is the Mac's pasteboard, which clipboard managers and Spotlight's clipboard history (if this macOS keeps one) may record.

| Option | Cost |
| --- | --- |
| a. Refuse sensitive copies on Catalyst (Rust drops and wipes the request; no confirmation comes) until to-verify 9 shows the clip stays out of the history | A revealed password cannot be copied on the Mac, as below Android 13 |
| b. Copy with `.localOnly`, `.expirationDate` and the concealed markers (`org.nspasteboard.ConcealedType`, `org.nspasteboard.TransientType`) | Unproven against the history |

**Approved: a** (2026-12-08), with three points from review 1:

- **It fails closed.** Rust refuses a sensitive copy on every target except an iPhone: the refusal is compiled unless `all(target_os = "ios", target_env = "")`, the iPhone device target only. `rustc --print cfg` on 2026-12-08: `aarch64-apple-ios` has `target_env=""`, both simulator targets (`aarch64-apple-ios-sim`, `x86_64-apple-ios`) `"sim"` and Catalyst `"macabi"`, so the simulator refuses too, which fits: the Simulator can sync its pasteboard with the Mac's. So Catalyst refuses, and so does the Mac target the crate's tests run on, which lets the export tests see the refusal. The iPhone build copies with `.localOnly` and the 60 s expiry; its path is tested through the pure function `refuses_sensitive(on_iphone, sensitive)`. A test run built for `aarch64-apple-ios-macabi` is tried on this Mac (to-verify 22); the function test stays the standing guard.
- **The clear goes with the copy.** The core queues a `ClearClipboard` only after a sensitive copy (`clipboard_copy`, 60 s later). Where every sensitive copy is refused, every clear belongs to a refused copy, so the same refusal drops every `CLEAR_CLIPBOARD`; no serial needs remembering. A test pins that no clear reaches the drain 60 s after a refused copy.
- **Cuts.** `clipboard_cut` never cuts a secret (its doc: the copy would be plaintext and not marked sensitive) and queues every copy it makes with `sensitive: false`, so no sensitive cut exists and the refusal has no cut case.

When to-verify 9 passes with the markers, the maintainer may lift the refusal.

### 5.13 The trackpad swipe and the scroll views (D-IOS-19)

`App::scroll_input` does not say whether a `Begin` was taken, and its second pass makes a scroller at its start take a rightward `Begin` to stretch (fact 4.7). So the Back choice falls between the two passes.

| Option | Cost |
| --- | --- |
| a. A core query `App::holds_scroll_input(&self) -> bool`, asked after `scroll_input` | Reads true after the second pass: a scroller at its start holds the swipe and Back never comes (review 1, C1) |
| b. Change `App::scroll_input`'s return to say "taken" | A breaking change to an approved method, and the second pass has run by then |
| c. A host-side hit test for horizontal scroll handlers | Repeats the core's routing (rule 20) and reads private state |
| d. `App::offer_scroll_begin(&mut self, input: ScrollInput) -> bool`: the first pass only | One additive public item; the host asks it instead of `scroll_input` for a `Begin` that may be a Back swipe |
| e. A `ScrollInput` flag such as `.without_stretch()` | A flag on every input for one host's choice |

**Decided: d** (the maintainer, 2026-12-08, decision 1 of section 8; it replaces the first approval of a).

**The core method.** `App::offer_scroll_begin` takes a `Begin` and routes it like `scroll_input` with the first pass only: the handlers on the hit path with the `Begin`'s `delta_dp`, innermost first. When one takes it, it holds the scroll, as `scroll_input` would, and the method returns true; the following `Update`s and the `End` go through `scroll_input` as today. When none takes it, nothing is held, no handler gets the `delta_dp` 0 offer, and it returns false. An input of any other phase, or one `scroll_input` would refuse (not finite, or not finite in dp), runs no handler and returns false. It shares `scroll_input`'s wrapper (the clock, the effects' flush, the wipe) through a private `second_pass: bool` on `route_scroll` and `take_scroll`, so the routing is written once (rule 20). Its result is "taken", not "frame wanted"; the host reads `App::wants_frame` after it for the export's answer.

**The host's rule** (`crates/framebind-apple/src/back/mod.rs`):

1. A trackpad `Begin` is a **Back candidate** when trackpad Back is on (5.14), every value is finite in dp at the host's scale, its horizontal delta is larger than its vertical one, the content would move right (`dx_px > 0`), and the app can go back. The dp check is the twin of the core's private `ScrollInput::is_usable` (a finite px value near the largest `f32` overflows when divided by a scale below 1); `back/mod.rs` holds it once for the candidate check and the swipe's speed, and the two docs name each other.
2. A candidate goes to `offer_scroll_begin`. True: a scroll view took it with its direction (it has content to scroll that way); the scroll runs as today and never goes back. False: the gesture is a Back swipe, nothing is held and nothing stretches; Rust sends `Started { edge: Left }`. The host does not send that `Begin` through `scroll_input` again: that would end the hold or route it twice. `offer_scroll_begin` also answers false for an input the core refuses in dp; the candidate's dp check of step 1 keeps such an input from ever being offered, so a false answer always means "not taken".
3. A `Begin` that is no candidate goes to `scroll_input`, both passes, as today (and `scroll_input` refuses one that is not finite in dp).
4. The `Begin`'s delta only picks the gesture: the shell sends the same first move again as the next `Update` (the header's rule), so it is not added twice. Each `Update` adds its `dx_px` and sends `Progress { fraction }`, the sum over the layer's width, clamped to 0..=1.
5. The `End` sends `Invoked` when the fraction is at least `BACK_INVOKE_FRACTION` (0.5) or the release speed to the right is at least `MIN_BACK_RELEASE_DP_PER_S` (500 dp/s, the iOS design's "about 500 points/s"); else `Cancelled`. A new `FRAMEBIND_SCROLL_CANCEL` phase (code 4), sent for `.cancelled` and `.failed`, always ends a swipe as `Cancelled` and a held scroll as `End` with no velocity. It is still needed: without it a gesture cancelled past half reads as an `End` and goes back.
6. A vertical swipe never goes back; a swipe to the left does nothing (no forward).
7. A swipe needs a layer: with no layer attached the width is 0, so every phase but a cancel is refused, and a detach cancels a running swipe (the fraction would be NaN, and `back_event`'s finite check is not on this path).

The edge pan uses the same steps through `framebind_host_back_swipe`, so one function decides both. The navigator's predictive-back animation follows the fingers, since it reads the same `Progress` events.

**What it means for scroll views.** A horizontal scroll view at its start lets a rightward swipe through to Back, as Safari does at a page's left edge; one scrolled away from its start takes the swipe and scrolls back. With trackpad Back off, or with nothing to go back to, a scroller at its start takes the swipe in the second pass and stretches, as today.

**The direction.** "The content would move right" is the sign of `dx_px` as the shell sends it, which is UIKit's for the user's scroll-direction setting (slice B task 14: nothing inverts it). Whether two fingers moving right give a positive `dx_px` under natural scrolling, and what Safari does with natural scrolling off, is read by a person in the same session as slice B's task 14 step 4 (to-verify 3).

### 5.14 Reading "Swipe between pages"

| Option | Cost |
| --- | --- |
| a. Read the global default on Catalyst (`UserDefaults.standard.object(forKey: "AppleEnableSwipeNavigateWithScrolls")`) at start and on each foreground, under `#if targetEnvironment(macCatalyst)`; absent or true is on, false is off; send it with `framebind_host_trackpad_back(host, on)` | The key's name is not verified (fact 4.4: absent here); reading user defaults is a required-reason API (iOS design §13.4), which this read keeps out of the iPhone build |
| b. Always on | Ignores a user who turned the setting off |
| c. Off until a setting exists in the app | The maintainer asked for the swipe |
| d. Read `NSEvent.isSwipeTrackingFromScrollEventsEnabled`, the documented reader, through an AppKit bundle | A Catalyst app reaches AppKit only through a bundle: a build change for one setting |

**Decided: b** (the maintainer, 2026-12-08, decision 2 of section 8; it replaces the first approval of a). The shell calls `framebind_host_trackpad_back(host, true)` once at connect, under `#if targetEnvironment(macCatalyst)`; Rust's default with no call is off, so the iPhone build, which never calls it, never starts a trackpad swipe. Nothing reads the global user defaults and no AppKit bundle is built for this setting.

**What it costs, and why.** A user who turned "Swipe between pages" off in System Settings still goes back with a two-finger swipe in this app. Option a reads data the system writes for every app: Apple's approved reason CA92.1 for the user-defaults API covers only the app's own data, a Mac App Store Catalyst build needs the privacy manifest for it, and the key's name is not verified (fact 4.4). Option d's bundle is a build change for one setting. If the Secure Event Input bundle of 5.16 is built, reading the setting through it is a small addition, which needs the maintainer's yes (section 12).

### 5.15 The key route while a field has the focus or composes (D-IOS-20)

Review 1 (C3): `KeyPresses.swift` sat on `HostView` only, so with `KeyInputView` first responder a press had no defined path. Left to UIKit, Backspace arrives through both `pressesBegan` and `deleteBackward`, Return through both `Enter` and `insertText("\n")`, Tab is typed into the field as `insertText("\t")`, and the arrow key commands with `wantsPriorityOverSystemBehavior` take the arrows from the Japanese input method's candidate list.

**Decided** (the maintainer, 2026-12-08, decision 5 of section 8). The rule lives in Rust, in `framebind_host_key` (`keys/mod.rs` and `AppleHost::key`):

1. **While the focused field composes** (marked text exists: `App::ime_selection` has a composing range), every hardware key (`soft` false) is answered "not handled", whatever it is: the input method gets Escape, the arrows, Return, Space and Backspace. A soft key (`deleteBackward`, sent with `soft` true) is still handled. `soft` is accepted for Backspace with no modifier only; any other soft key is refused.
2. **While a field has the focus and does not compose,** a character with no Command or Control is answered "not handled": the text system types it through `insertText`. Escape is answered "not handled" too: the field keeps the focus (the maintainer, 2026-12-08; with no field focused Escape is Back). Every other key (Tab, Return, Backspace, Delete, the arrows, Home, End, the Command rows of 5.10) goes to `App::key_event` first; a handled key stops there, so `deleteBackward` and `insertText("\n")` never follow it, and an unhandled one goes to `super`.
3. **With no field focused,** every key goes to `App::key_event`, as 5.10 has it.

The Swift side is one mapping helper (`KeyPresses.swift`: a `UIPress` to the code, the character and the modifier bits) that both `HostView` and `KeyInputView` call from `pressesBegan`, and a press the answer does not mark handled goes to `super`. Swift decides nothing about the route, with one exception UIKit forces: a `UIKeyCommand` fires before any press reaches Rust, so `KeyInputView.canPerformAction(_:withSender:)` turns the navigation key commands off while its `markedTextRange` is not nil (the text system's own state, the same range Rust holds), so the input method keeps the arrows. If the repeat probe picks 5.9's option b, no key command exists and this exception goes.

A system resign (another responder, the window's editing end) is handled in `KeyInputView.resignFirstResponder`: when the drain did not ask for it, `HostView` takes first responder back, so keys still reach the app; the field keeps the focus in the app, and a tap on it brings the text view back (`SHOW_KEYBOARD`). `KeyInputView` has `accessibilityElementsHidden = true`: it is an input path, not an element.

### 5.16 A secret field's traits (D-SEC-22)

**Secure entry stays on when revealed.** The framework draws the field's text itself, so `isSecureTextEntry` decides only what the system does with the input: the system keyboard on an iPhone, no learning, no dictation, no QuickType, and on a Mac Secure Event Input. A reveal changes what the framework draws, not what the system does. So a secret field, masked or revealed, has `FRAMEBIND_EDITOR_SECURE` and `NO_SUGGESTIONS` with the `ASCII` keyboard, and a reveal changes no trait, so Swift does not reload the keyboard for it (`FRAMEBIND_REQUEST_TRAITS_CHANGED` stays clear, 5.8). This differs from iOS design §6.3, where a revealed secret drops `isSecureTextEntry` and the reveal reloads the input views (the maintainer, 2026-12-08, decision 4 of section 8).

**Writing Tools off for secrets.** A new flag bit, `FRAMEBIND_EDITOR_NO_WRITING_TOOLS` (8), set by Rust for every secret field; Swift maps it to `writingToolsBehavior = .none` under `if #available(iOS 18, *)` (macOS 15 on Catalyst). Fields that hold no secret keep the system's default (the maintainer chose "passwords only", 2026-12-08, decision 7).

**Traits on every field change.** On Next from field to field, `KeyInputView` is already first responder, so becoming first responder again does nothing and the previous field's traits would stay: a password could be typed with suggestions and learning on (review 1, C2). So on every `START_INPUT` while `KeyInputView` is already first responder, the shell calls `inputDelegate?.textWillChange`, `reloadInputViews()` and `textDidChange`, and sends `RESET`, as Android's restart does. A `RESTART_INPUT` (the same field, its config or text changed by the app) always gets the delegate calls and `RESET`, and `reloadInputViews()` only when `FRAMEBIND_REQUEST_TRAITS_CHANGED` is set.

**Secure Event Input on Catalyst.** A masked secret on a Mac is safe from other processes' keystroke taps only while macOS's Secure Event Input is on. Whether UIKit turns it on for a custom `UITextInput` with `isSecureTextEntry` is to-verify 8, read with `ioreg` for the gallery and for the SwiftUI twin's `SecureField`, the native reference. If the gallery's reading shows it off, the fallback is built (the maintainer approved this build change, 2026-12-08, decision 6); the twin's reading is the comparison, and native on with the gallery off is also a rule-17 defect:

- a small AppKit bundle, `FramebindSecureInput.bundle`, built by the `catalyst` route of `scripts/build-apple.sh` only, with `swiftc` against the macOS SDK, into the app's `Contents/PlugIns/`, and signed with the app;
- it holds one `NSObject` class with `enable()` and `disable()`, which call Carbon's `EnableSecureEventInput()` and `DisableSecureEventInput()`; the shell loads it with `Bundle(url:)?.load()` and calls the class through `NSClassFromString`, under `#if targetEnvironment(macCatalyst)`;
- the shell turns it on when `KeyInputView` becomes first responder for a field whose editor info has `FRAMEBIND_EDITOR_SECURE`, and again when the scene becomes active with such a field still first responder (after a switch to another app and back); off on resign, on a field without the flag, when the scene resigns active or goes to the background, and on destroy; a Bool keeps the calls balanced, since macOS counts them;
- a missing or unloadable bundle turns nothing on and logs nothing (Swift never logs); the `ioreg` check finds that.

## 6. Threat model

**What is secret.** The text of a field where `InputKind::holds_secret(buffer.is_secret())` is true (rule 8), masked or revealed; a sensitive copy's text; any geometry measured from a secret's text (5.11).

**Where secret text flows, and what never crosses.**

| Data | Path | Protection | What never crosses |
| --- | --- | --- | --- |
| Typed characters | system keyboard or text system → `insertText` / `setMarkedText` (a Swift `String`) → UTF-16 → `framebind_host_ime_edit` → `decode_utf16` → `App::ime_edit`; a secret's copy is wiped after the edit (`wipe` in `run_ime_edit`), and every block the app frees is zeroed (`ZeroOnFree`, installed by `framebind_apple::app!`) | Rust copies wiped; Swift holds the `String` for the call only, in no field and no log, and zeroes the `[UInt16]` it made for the call with `memset_s` right after it (5.7) | Nothing is logged on either side |
| Text queries (`text(in:)`, the tokenizer) | `framebind_host_ime_text` → `App::ime_text` → Swift's buffer | A secret answers `•` per UTF-16 unit (`App::ime_text`, `BULLET`); Rust's `String` wiped after the write; Swift zeroes its buffer after making the `String` | A secret's characters |
| Geometry | `firstRect`, `caretRect`, `closestPosition` | D-SEC-20: a secret's answers do not depend on its text, in any layout: `[0, y, 0, height]` and the selection's end (5.11) | Glyph widths and caret positions of a secret |
| The keyboard's traits | `framebind_host_editor_info`; the drain's reload on every `START_INPUT` (5.16) | A secret, masked or revealed, is `isSecureTextEntry` with no suggestions, no smart punctuation, no inline prediction and Writing Tools off; `textContentType` nil; the traits are reloaded on every move between fields | A secret never asks for suggestions, learning or Writing Tools, and never keeps the previous field's traits |
| Keystrokes on the Mac | the window server → the app | Secure Event Input while a secret field has the focus (5.16, to-verify 8; the AppKit bundle if UIKit does not turn it on) | Keystrokes of a secret to another process's event tap |
| Copies | request → `framebind_host_request_text` → `UIPasteboard` | A masked secret refuses to copy (the field's rule). A revealed secret's copy is sensitive: on iPhone its text reaches Swift's buffer (zeroed after the pasteboard took it) and the pasteboard, with `.localOnly`, 60 s `.expirationDate` and clear-if-ours; off the iPhone it is refused with its clear (5.12); Rust's copy wiped once written | A masked secret's text never reaches Swift; a sensitive copy reaches no Universal Clipboard and, on the Mac, no pasteboard |
| Pastes | `UIPasteboard` → `framebind_host_paste` → `HostCore::paste` (wiped after) | Read only for a `Paste` request; capped at `MAX_TEXT_UNITS`; Swift zeroes the `[UInt16]` after the call | |
| Fonts | paths from CoreText → Rust | Allowed folders (5.4), `O_NOFOLLOW`, no `stat` on iOS; a sensitive text sends no character to the font worker (`FontCollection`'s rule) | |
| Logs | Rust's fixed lines → `HostLog` → `Logger` (public text) | Fixed words and numbers; a test records every line while a marker password of an unusual length is typed and finds none holding it, or a `key=value` token whose value is its length | Text, offsets, lengths of a secret, positions |

**`Debug`.** `FramebindRequest`'s Rust twin, the key arguments, the edit arguments and every new struct holding text print lengths at most; a request of a secret field prints no length (as `PlatformRequest`'s `Debug`). Position arguments of `ime_rect` and `ime_offset_at` are not printed.

**Swift.** Never logs (iOS design §12.5): no `print`, `NSLog`, `os_log` or `Logger` call of its own; the `--check` mirror writes Rust's fixed lines only. `String`s it receives or makes cannot be wiped (iOS design R17): they live for one call. Every `[UInt16]` array Swift fills from Rust or makes for Rust is zeroed with `memset_s` once its call returns (5.7).

**Third-party keyboards (iPhone).** `isSecureTextEntry` asks iOS for the system keyboard on a secret, masked or revealed (5.16); whether that holds for a custom `UITextInput` needs a device (to-verify 7). The app-wide refusal stays in I10.

**Secure Event Input (Catalyst).** 5.16: to-verify 8 reads it for the gallery and the SwiftUI twin's `SecureField`; if UIKit does not turn it on for the gallery, the AppKit bundle does, and the same `ioreg` check proves it.

**Not protected:** a compromised OS, a debugger on a development build, the system keyboard process, the user's own screenshots.

## 7. Rule 17: the native twin and the comparison

The SwiftUI twin (`benchmarks/apple-swiftui`) has Home and List. This slice adds **Fields**, the twin of `crates/framebind-gallery/src/fields.rs`: a name (`TextField`, Next), an email (`TextField`, email keyboard, Next), a password (`SecureField` with an eye button that shows it, Done), Continue (disabled until email and password are filled, checks for `@`), the note card with the echo line and the note (`TextEditor` below the empty space), and the last card (a one-time code `SecureField` with its own eye, a nickname field a button disables). Its plain part (the echo text, the email check, `Continue`'s rule) is `FieldsModel.swift` with `swift test` tests; `FieldsPage.swift` joins `Package.swift`'s exclude list (the twin's package excludes its SwiftUI files by name). `--open fields` opens it.

It also adds **Text**, the twin of `crates/framebind-gallery/src/text.rs`: the same samples in SwiftUI `Text` views (Latin, Japanese, Chinese, Korean, the digits, Arabic, the emoji with a ZWJ sequence, a keycap and flags, and the mixed paragraph), drawn by the system's own font fallback. It is the native reference for the font chain: a person compares the faces by eye, and the comparison measures the memory the CJK and emoji files cost once mapped. Its strings are read from `text.rs` by a `swift test` test, as `ThemeTests` reads `theme.rs`, so the two pages draw the same text. `--open text` opens it.

**The comparison** extends slice B's `scripts/compare-apple.sh` (task 16 of slice B builds it, with the driver and the Accessibility permission; this slice waits for it) with three scenarios, release against release, in turns, three runs each. `page:fields`:

| Measure | How |
| --- | --- |
| CPU while typing | The driver clicks "Fields", clicks the name field, posts `CGEvent` key events of fixed samples (the strings `scripts/compare.sh` types on Android: `SAMPLE_NAME`, `SAMPLE_EMAIL`, `SAMPLE_PASSWORD`, `SAMPLE_NOTE`), Return between fields, then clicks the note and types into it; `ps -o time=` over the typing window |
| CPU at rest with a focused field | 20 s after typing, the note focused, the caret blinking: `ps -o time=` (both apps blink a caret, so both are self-paced, as on Android) |
| Memory | `footprint` (`phys_footprint`) on Fields after typing, and on Home after Back |
| Frames | `xctrace` "Animation Hitches" over the typing window, if slice B's to-verify 19 found it records both apps; else recorded as not measured |
| Keystroke to present | `page:keystroke` (below): from the driver's key post to the first frame the window server shows with the new glyph, the same way for both apps |

`page:fields-ime` measures Japanese input. The person selects the Japanese (Romaji) input source before the run; the driver reads the current input source (`TISCopyCurrentKeyboardInputSource`, in the driver tool, not in either app) and refuses to start unless it is Japanese. It clicks the note and types fixed romaji by virtual key codes (`n i h o n`, Space to convert, Return to commit, ten times), so the input method composes marked text in both apps. Measures: CPU over the typing window, `footprint` after it. The person restores the input source after the run.

`page:text`: launch on Home, open Text, 5 s; `footprint` on Text, and on Home after Back; CPU at rest on Text for 20 s. It is the memory of the mapped CJK and emoji files against SwiftUI's own fallback.

**Keystroke to present** (the maintainer, 2026-12-08: not an exception, "find a way to measure it"). What can time a key against the frame that shows it, the same way for both apps:

| Option | What it measures | Both apps alike? | Cost and error |
| --- | --- | --- | --- |
| a. In-process timestamps: the key's `UIPress.timestamp` against the gallery's drawable `addPresentedHandler` / `presentedTime` for the first frame after the edit; for the twin `CADisplayLink` or the transaction commit; or an `os_signpost` pair read with `xctrace`'s Points of Interest | The app's receipt of the key to its own present or commit | No. Rust knows which frame first holds an edit; SwiftUI does not say which commit holds a text change, so the twin's end point is a guess (the next tick or commit), and a caret blink frame can come first. Both apps gain timing code that the measured build carries | Code in both apps; the starting point skips the window server's delivery |
| b. A phone's 240 fps slow-motion camera on the keyboard and the screen, with a frame-counting script | Key travel to photons | Yes | A person for each run; per sample about ±2 camera frames (±8 ms), plus the moment the switch closes, which the picture shows only roughly; reading the video needs `ffmpeg`, which this Mac has from Homebrew but the toolchain does not list (a new tool) |
| c. `xctrace` templates on this Mac (read with `xctrace list templates` and `list instruments`, Xcode 27.0, 2026-12-08) | Frames: "Animation Hitches", "Display", "Frame Lifetimes", "Core Animation Commits"; no instrument records key or HID events | Only for the frame half; the key half needs a signpost (a) or the driver's own time | A key-to-frame pairing in the trace still needs to know which frame holds the glyph, the same gap as a |
| d. The driver captures the app's window with ScreenCaptureKit (`SCStream` at the display's rate) and posts the key itself | The driver's `CGEventPost` to the first composited frame in which the new glyph's pixels appear, by the frame's `SCStreamFrameInfo.displayTime` | Yes: nothing changes in either app; both are timed by the same driver on the same pixels | The Screen Recording permission (a person grants it and removes it after, as Accessibility); the capture adds window-server and GPU work while it runs, the same for both apps, so `page:keystroke` runs apart from the CPU scenarios |

**Recommended: d,** with b as an optional one-time calibration only if the maintainer wants the figure in photons. The rule-17 verdict compares the two apps, and the keyboard's own scan and the panel's response are the same for both, so d measures the part that differs.

How d works. The driver clicks the note in Fields, and for each sample: posts Backspace to clear the last glyph, waits 300 ms plus a random 0 to 17 ms (so posts fall at random phases of the display's refresh), records `mach_absolute_time()` and posts the key `M` (a wide glyph). It watches a fixed rectangle per app, measured once and recorded with the click table: the inner part of the next glyph's box, from 2 px right of the caret to 2 px before the glyph's advance, which the caret never enters, so a caret blink cannot be read as the glyph. The reading is the `displayTime` of the first captured frame in which the rectangle's count of glyph-coloured pixels passes half the count of a fully drawn `M` (measured per app at the start), minus the post time. 150 samples per app per run, three runs per app, in turns.

**Error bounds of d.**
- The post time is `mach_absolute_time` at the post: below 1 µs.
- The end is quantized to the display's refresh: a reading is the time the frame was shown, so each sample is exact to the frame grid, and a change ready just after a refresh waits one interval, as it does for a user. The interval is 16.7 ms at 60 Hz (the driver reads the display's rate and records it; this Mac's built-in Liquid Retina display is expected at 60 Hz, to-verify 26).
- Because posts fall at random phases, the mean of 150 samples carries a quantization error below 1 ms for each app; the comparison uses the mean and the 95th percentile, with the verdict rule of the other measures (level within the run-to-run spread).
- A sample whose matching frame follows a captured frame more than 1.5 intervals before it (a dropped capture frame) is marked uncertain, left out and counted; a run with more than 5% left out is repeated.
- What it leaves out: the keyboard's scan and transport (a posted event enters at the window server's session tap) and the panel's response after the frame is shown. Both are the same for the two apps.

`page:keystroke` is approved in principle by the maintainer's "find a way to measure it"; the Screen Recording grant and the driver's capture code are section 8, item 16.

The results file `benchmarks/results/apple/<date>-catalyst-fields.md` states the Mac's limits at its head, as slice B's does. A measure that reads behind the twin is an open defect (rule 17). The software keyboard and typing on an iPhone wait for the device farms (D-IOS-16).

## 8. The maintainer's decisions

**2026-12-08, first answer.** The maintainer approved the 11 items below as first written (the "As first written" column).

**2026-12-08, after plan review 1.** The maintainer accepted all seven of the review's changes, and chose Writing Tools off for password fields only:

1. `App::offer_scroll_begin` (the first pass only) replaces `App::holds_scroll_input`; the Mac host calls it only for a Back candidate, a false result makes the gesture Back and nothing stretches; the routing shares `scroll_input`'s wrapper through a private `second_pass: bool` (5.13).
2. "Swipe between pages" is always on: no read of the global user defaults and no AppKit bundle for it (5.14).
3. Font entries carry fixed probe codes in `kind`, a closed set; tagging, ordering by the user's language with `LocalePref` and duplicate removal live in Rust, in `from_chain`; the entry and the ABI version stay as they are (5.1, 5.3, 5.6).
4. A revealed secret keeps `isSecureTextEntry` on; reveal is a display matter, with no reload on reveal; this differs from iOS design §6.3 (5.16).
5. The key route while a field has the focus or composes lives in Rust: `framebind_host_key` answers "not handled" for a hardware key while composing; one Swift mapping helper serves both views (5.15).
6. If Catalyst does not turn on Secure Event Input for a masked field (to-verify 8), a small Catalyst AppKit bundle calls `EnableSecureEventInput`, and turns it off on resign, background and destroy, checked against the SwiftUI twin's `SecureField` with the same `ioreg` check. The maintainer approved this build change (5.16).
7. `writingToolsBehavior = .none` for secret fields; fields with no secret keep the system's default (5.16).

| # | Item | Grounds for asking | As first written | Now |
| --- | --- | --- | --- | --- |
| 1 | New `framebind-core` public items: `ImeText::Range { start, end }`, `App::ime_rect`, `App::ime_offset_at` (iOS design decision 7 approved them as kinds), and `App::holds_scroll_input` | Rule 12 and guideline 39: public names go to review with the public-API diff | Approved | Approved, with `App::offer_scroll_begin` in place of `holds_scroll_input` (decision 1); the names go to review with the diff |
| 2 | New `framebind-text` public items: `FontCollection::from_chain`, `ChainFont` with `ChainFont::new`, `FaceName`, `EditBuffer::text_utf16`, `EditBuffer::byte_of_utf16`, `EditBuffer::utf16_of_byte`, `MAX_COLLECTION_FACES` | As item 1 | Approved | Approved; `from_chain` takes the primary as a `ChainFont`, a `prefer_lang` and returns a `Result`, and `ChainFont::new` is a `const fn` of owned values (5.3): the changed signatures go to review with the diff |
| 3 | The allowed font folders gain `/System/Library/PrivateFrameworks/FontServices.framework` (5.4) | Slice B's design, choice 1 | Approved (option b) | Kept, with review 1's notes (5.4) |
| 4 | `MAX_MAPPED_FONT_BYTES` of 256 MiB for Apple's mapped fonts (5.5) | No rule requires it; asked because it raises a bound on outside input fourfold | Approved | Kept (address space only) |
| 5 | `FramebindFontEntry` gains `lang`; ABI version 2 (5.6) | Root `CLAUDE.md` "Ask first": a breaking change to the C ABI | Approved | Replaced by decision 3: probe codes in `kind`, no new field, ABI version 1 |
| 6 | A Catalyst-only read of the global user default for "Swipe between pages" (5.14) | Root `CLAUDE.md` "Ask first": a new data flow (a required-reason API) | Approved | Replaced by decision 2: always on, nothing read |
| 7 | Sensitive copies refused on Catalyst until to-verify 9 (5.12), D-SEC-21 | Rule 8 and contract §8 | Approved | Kept; it fails closed (refused off the iPhone) and drops the refused copies' clears (5.12) |
| 8 | D-SEC-20, a secret's geometry (5.11) | Rule 8 | Approved | Kept, with its limit stated (5.11) |
| 9 | `framebind-test` as a dev-dependency of `framebind-apple`, for its `free_spy` allocator | Guideline 22 allows it as a dev-dependency; asked because it adds an edge to the crate graph | Approved | Kept |
| 10 | `scripts/compare-apple.sh` gains `page:fields`, and the driver gains a typing sequence (`CGEvent` key events, under the Accessibility permission slice B's task 16 asks for) | The plan's rule: a script change stops for the maintainer | Approved, after slice B's task 16 | Kept; with `page:fields-ime` and `page:text` (section 7), item 14 |
| 11 | The public C names: every new `framebind_host_*` export and `FRAMEBIND_*` code of the plan's Interfaces | The header is the shell's API | Review with the header diff | Kept |
| 12 | D-IOS-20, the key route (5.15) | Root `CLAUDE.md`: a recorded decision | (new) | Approved (decision 5) |
| 13 | D-SEC-22: secure entry kept on reveal, Writing Tools off for secrets, the Secure Event Input bundle if to-verify 8 fails (5.16) | Root `CLAUDE.md` "Ask first": build configuration (the bundle) | (new) | Approved (decisions 4, 6 and 7) |
| 14 | The comparison's two new scenarios, `page:fields-ime` and `page:text` (section 7), and the driver's read of the current input source with `TISCopyCurrentKeyboardInputSource` and its typing by virtual key codes | The plan's rule: a script change stops for the maintainer; rule 17 asks for the measures | (new) | **Approved** (the maintainer, 2026-12-08). The twin's Text page is part of rule 17's twin and is built by plan task 13 |
| 15 | "Keystroke to present: not measured" on the Mac, as a recorded exception to rule 17 for this slice | Rule 17: a missing measure needs the maintainer's accepted exception | (new) | **Not accepted** (the maintainer, 2026-12-08): "Find a way to measure it." Measured by `page:keystroke` (section 7, option d; plan task 14b) |
| 16 | `page:keystroke`: the driver captures the measured app's window with ScreenCaptureKit (a system framework, no new dependency) under the Screen Recording permission, which a person grants to the terminal that runs the driver and removes after; the reader `scripts/keystroke-latency.ts` (Bun, with its tests). Optional: the 240 fps camera calibration (a person's time, and `ffmpeg` as a new tool), only if the maintainer wants the figure in photons | The plan's rule: a script change stops for the maintainer; rule 3 for a new tool (the camera option only) | (new) | **Decided (the maintainer, 2026-12-08): d, and the camera calibration too** ("Also add the camera"). `ffmpeg` 9.1, installed from Homebrew on this Mac (`/opt/homebrew/bin/ffmpeg`), is the camera reader's tool; it reads the video only and joins no build. Each camera run needs the maintainer at the keyboard with the phone filming |

No new Rust, Swift or npm dependency and no new tool is needed. `build-apple.sh` compiles the Swift folders by glob and checks every header name against `nm`; the two `nm` fixtures gain the new names as in slice B's tasks 11, 12 and 14. It changes only if to-verify 8 fails: then the `catalyst` route gains the Secure Event Input bundle's build line (item 13), with its cases in `build-apple-test.sh`.

## 9. Order

1. The safe area (small; fixes report 2 together with the gallery's own Back button, which then sits below the title bar).
2. System Back: the exports, the after-call step, the edge pan, the VoiceOver escape.
3. Trackpad Back.
4. The hardware keyboard (with Escape and Command-[ as Back).
5. The text input connection: requests, editor info, edits, `KeyInputView`, the key route while a field has the focus (5.15).
6. The text queries and geometry.
7. Secure entry and the secret audit, with to-verify 8 for the gallery and the twin; then, only if it fails, the Secure Event Input bundle (5.16).
8. The clipboard.
9. The keyboard's overlap (iPhone).
10. The font chain in `framebind-text`; then the font chain on Apple.
11. The twin's Fields and Text pages; then the comparison, with the keystroke-to-present measure.
12. Docs and the closing verify.

Back comes before the keyboard: the swipe and the edge pan need no key path, and the keyboard task adds Escape and Command-[ on top of the Back export. The core queries, the `framebind-text` chain and the twin pages touch no export file and run beside the export tasks; the plan lists which files and crates each task shares.

## 10. To verify

| # | Fact | Where | Owner task |
| --- | --- | --- | --- |
| 1 | `safeAreaInsetsDidChange` fires on Catalyst at start and on a full-screen switch (the title bar hides in full screen) | on Catalyst | safe area |
| 2 | A `UIScreenEdgePanGestureRecognizer` never fires on Catalyst from a click or a trackpad, so it cannot fight the trackpad swipe | on Catalyst | Back |
| 3 | Two fingers moving right give `dx_px > 0` under natural scrolling; what Safari does with natural scrolling off | on Catalyst (a person) | trackpad Back |
| 4 | Not needed since 5.14's decision b (2026-12-08): nothing reads the setting. The number is kept so the others stay | | |
| 5 | A `UIKeyCommand` with `wantsPriorityOverSystemBehavior` repeats while held on Catalyst, and whether it stops `pressesBegan` for its key | on Catalyst | keyboard |
| 6 | The Catalyst Edit menu's Command-C, X, V, A arrive as `copy(_:)` and the rest on the first responder, not as presses | on Catalyst | keyboard |
| 7 | `isSecureTextEntry` on a custom `UITextInput` replaces a third-party keyboard and hides the QuickType bar, masked and revealed | needs a device | secure entry |
| 8 | macOS Secure Event Input is on while a secret field has the focus, masked and revealed (`ioreg -l -w 0` shows `kCGSSessionSecureInputPID` naming the app's PID), off after a move to a plain field and after a switch to another app, on again after the switch back with the password still focused, and off after quit; the same readings for the SwiftUI twin's `SecureField`, the native reference | on Catalyst | secure entry (then the bundle task if it fails) |
| 9 | Whether this macOS keeps a clipboard history, and whether a clip with the concealed and transient markers stays out of it | on Catalyst (a person) | clipboard |
| 10 | Reading `UIPasteboard.general` inside the `paste(_:)` action shows no paste prompt; reading it for the framework's own menu Paste shows one on iPhone and what macOS 27 shows on Catalyst | on Catalyst; needs a device for iOS | clipboard |
| 11 | `.localOnly` and `.expirationDate` are honoured | needs a device (iOS) | clipboard |
| 12 | The iPhone's font paths from CoreText and the allowed folders they need; the sandbox opens them | needs a device | fonts |
| 13 | The iPhone's Apple Color Emoji size against `MAX_MAPPED_FONT_BYTES` | needs a device | fonts |
| 14 | The gallery's Text page draws Japanese, Chinese, Korean and colour emoji on Catalyst through the chain (`sbix` through swash, the Metal colour pipeline) | on Catalyst (a look) | fonts |
| 15 | The face scan finds what CoreText names: `.HiraKakuInterface-W4` as face 1 of Hiragino W4 (name id 6), `.PingFangUITextSC-Regular` as face 0 of PingFangUI (an `fvar` instance), `.SFDevanagari-Regular` as face 1 of SFIndia, through `ttf_parser` (the script read them with its own parser) | on Catalyst (a Rust test on the Mac) | fonts |
| 16 | `setMarkedText` and `firstRect` place the Japanese input method's candidate window at the caret on Catalyst | on Catalyst (a person with the Japanese input source) | text queries |
| 17 | Dictation and autocorrection reach `insertText`, `replace(_:withText:)` and marked text | on Catalyst (dictation); needs a device (the software keyboard) | text input |
| 18 | `keyboardWillChangeFrameNotification` never fires on Catalyst; the overlap on an iPhone | on Catalyst; needs a device | overlap |
| 19 | The software keyboard, Return actions, the keyboard reloaded on Next into the password (the QuickType bar goes), a reveal that keeps the secure keyboard, and the caret kept above the keyboard | needs a device | text input, overlap |
| 20 | rustybuzz applies Apple Color Emoji's `morx`, so ZWJ sequences and flags draw as one emoji, not as their parts | on Catalyst (a look, and a Rust test on the Mac's file) | fonts |
| 21 | What a glyph of Apple Color Emoji draws when its `sbix` strike is not used: an outline in one colour, or nothing | on Catalyst (a Rust test on the Mac's file) | fonts |
| 22 | `cargo test --target aarch64-apple-ios-macabi -p framebind-apple` builds and runs on this Mac (a plain `rustc` binary for that target ran here on 2026-12-08; the crate's test binary is not tried) | on Catalyst | clipboard |
| 23 | `writingToolsBehavior = .none` on a custom `UITextInput` keeps Writing Tools away from the password on Catalyst (no Writing Tools item in its context menu or the Edit menu) | on Catalyst (a person; Apple Intelligence on) | text input |
| 24 | Japanese input: the Japanese (Romaji) input source composes in the gallery's note through `setMarkedText` with no double key (Space converts, Return commits, the arrows move in the candidate list, Escape cancels the composition and does not go back) | on Catalyst (a person) | text input |
| 25 | `SCStreamFrameInfo.displayTime` is in `mach_absolute_time` units on the display's refresh grid; a capture at the display's rate drops no frame while one key a second is typed; the Catalyst gallery's and the twin's windows are both captured | on Catalyst | keystroke |
| 26 | The built-in display's refresh rate (expected 60 Hz, a MacBook Air panel), read by the driver from the display mode | on Catalyst | keystroke |
| 27 | The method can see a delay: a scratch twin build that sleeps 50 ms on each text change (not committed) reads 50 ms more, within one refresh interval | on Catalyst | keystroke |

## 11. Drift from the iOS host design

| iOS design | This design | Why |
| --- | --- | --- |
| §8.1 step 2: the cascade list is the chain | The cascade entries with a URL, then script probes through `CTFontCreateForStringWithLanguage` (5.1) | 11 of 41 entries are virtual fonts with no file (fact 4.2) |
| §8.1 step 1: an allowlist under `/System/Library/Fonts/` and the asset folders | `/System/Library/Fonts` and `FontServices.framework` on Catalyst; no asset folder (5.4) | What CoreText returned here (fact 4.2) |
| §8.1 step 3: `FramebindFontEntry { path, postscript_name, kind }`, Swift's order | The same struct; `kind` gains a closed set of probe codes, Rust tags, orders and merges duplicates (5.1, 5.6) | The fallback hints need tags (fact 4.8); the decisions stay in Rust |
| §6.3: a revealed secret drops `isSecureTextEntry`, and a reveal reloads the input views | A secret keeps `isSecureTextEntry` masked and revealed; no reload on reveal; Writing Tools off for secrets (5.16) | The framework draws the text; secure entry keeps the system's protections |
| §5.2: key presses on the host view | One key route in Rust for the host view and `KeyInputView`, with the composing and focused-field rules (5.15) | Double input and the input method's keys (review 1, C3) |
| §8.1 step 2: a `.ttc` opened by PostScript name (a helper reading each face's `name` table), at create | On the font worker, bounded; a name may also be a variable face's named instance (5.2) | PingFang's names are `fvar` instances (fact 4.2) |
| §8.2 gap 1: a 512 MiB cap for mapped files | 256 MiB (5.5) | The largest file measured is 192 MB |
| §2.5: `FramebindText` and `framebind_text_free` | Caller buffers (5.7) | No owned pointer crosses |
| §2.5: `framebind_host_key(key, mods, repeat, soft)` with Swift's mapping (§5.2) | `framebind_host_key(key, character, modifiers, repeat, soft)`, mapped in Rust (5.10) | Testable; one place |
| §5.4: Swift decides `Invoked` from the edge pan's fraction and speed | Rust decides, through `framebind_host_back_swipe` (5.13) | One rule for the edge pan and the trackpad |
| §1.4, §5.3: no trackpad Back | A two-finger horizontal swipe goes back on Catalyst, always on (5.13, 5.14) | The maintainer, 2026-12-08 |
| §6.2: `firstRect`, `caretRect`, `closestPosition` from the layout | A secret answers `[0, y, 0, height]` and its selection's end (5.11) | D-SEC-20 |
| §6.7: sensitive copies with `.localOnly` and expiry | The same on iPhone; refused on Catalyst until to-verify 9 (5.12) | Contract §8's history rule |
| §7: `safe_area` from status bar, home indicator, camera housing | Also the Catalyst title bar (fact 4.1) | Measured |
| §5.2: the navigation keys as `UIKeyCommand`s | The same, settled by a probe first (5.9) | Unverified repeat on Catalyst |
| §6.6: Swift sends the insets with `bottom = max(safe area, overlap)` | `framebind_host_keyboard_inset(host, overlap_px)`; Rust takes the max | The rule in Rust, where a test runs (plan task 10) |
| §2.5: `framebind_host_take_request(out)` | `FramebindRequest` with `flags` and `text_units`, the text by a second call (5.8) | Caller buffers; Rust says when the traits changed |
| §16: I6 and I7 as separate milestones, I4 with Back | This slice holds I6, I7, the safe area of I5 and Back of I4 | The maintainer's report |

## 12. Later

- The rest of I5 host state, then I8 to I11 (iOS design §16).
- Reading "Swipe between pages" through `NSEvent.isSwipeTrackingFromScrollEventsEnabled` in the Secure Event Input bundle, if that bundle is built (5.14); it needs the maintainer's yes.
- Ordering the Han probes by every preferred language, not the first only (5.1); it needs a change to `framebind_host_create`.
- The system edit menu (iOS design decision 6), which avoids the paste prompt.
- Lifting the Catalyst sensitive-copy refusal once to-verify 9 passes.
- The selection numbering of requests in `framebind-host` (5.8), when a third host comes.

## 13. Plan review 1: how each finding closed (2026-12-08)

The review is `.superpowers/sdd/2026-12-08-apple-text-input/plan-review-1.md`. "P" is the plan.

| Finding | Closed by |
| --- | --- |
| C1, the second pass makes a scroller hold every rightward swipe | 5.13 option d, `App::offer_scroll_begin` (decision 1); fact 4.7 re-read; P task 3's tests, among them `a_scroller_at_its_start_lets_back_through`, `a_scrolled_scroller_takes_the_swipe`, `back_off_still_stretches`, and the direction-aware `SwipePages` handler |
| C2, a move between fields keeps the old traits | 5.16: the reload, the delegate calls and `RESET` on every `START_INPUT` while first responder; P task 6's `next_into_the_password_reloads_the_traits` and its person check (QuickType gone, Secure Input on) |
| C3, keys undefined while a field has the focus | 5.15 (decision 5), the rule in Rust; one Swift helper for both views; P tasks 5 and 6: `keys_pass_on_while_composing`, `tab_in_a_field_moves_the_focus`, `escape_while_composing_passes_on` |
| Important 1, no Secure Event Input fallback | 5.16 (decision 6); to-verify 8 for the gallery and the twin; P tasks 8 and 8b |
| Important 2, the global default read | 5.14 decision b (decision 2): always on, its cost recorded; to-verify 4 retired |
| Important 3, the chain's decisions in untested Swift | 5.1, 5.3, 5.6 (decision 3): probe codes, tags, order and duplicates in Rust; no ABI change |
| Important 4, per-frame heap and at-rest tests | P: `can_go_back_allocates_nothing`, `an_empty_drain_allocates_nothing`, `changed_insets_count_their_heap`, `changed_insets_settle_to_rest`, `an_edge_swipe_move_counts_its_heap`, task 10's counts |
| Important 5, a width of 0 | 5.13 step 7; P task 2's `a_zero_width_refuses_every_phase`, `a_swipe_without_a_layer_is_refused`, `detach_cancels_a_running_swipe` |
| Important 6, code 4 in two tests | P task 3: the samples move to 5 and 6, recorded in its Execution note and in P's "Plan revisions"; `ffi/tests/mod.rs` in its files |
| Important 7, the revealed copy | Section 6's copies row: a revealed secret's text reaches Swift and the pasteboard on iPhone; P task 8's test says "a masked one never" |
| Important 8, equal-length secrets | 5.11's limit; P tasks 4 and 8 test different lengths |
| Important 9, Writing Tools | 5.16 (decision 7): `FRAMEBIND_EDITOR_NO_WRITING_TOOLS` for secrets only; to-verify 23 |
| Important 10, a system resign | 5.15: `HostView` takes first responder back; `accessibilityElementsHidden` on `KeyInputView`; P task 6 |
| Important 11, shared files of the lanes | P "Order and parallel work": the shared docs, `FrameDriver.swift`, the crates each pair builds |
| Important 12, rule 17 incomplete | Section 7: the twin's Text page, `page:text`, `page:fields-ime` (to-verify 24); the Japanese and Text scenarios approved (section 8 item 14); keystroke to present measured, not excepted (items 15 and 16; section 7, option d) |
| Important 13, Swift buffers | 5.7 and section 6: `memset_s` after every `[UInt16]` handed to or filled by Rust; P tasks 6, 7, 8 (audit), 9 |
| Important 14, the clear after a refused copy | 5.12: where copies are refused, every clear is dropped; P task 9's `a_refused_copys_clear_never_comes` |
| Minor, `typing_leaves_no_frame_at_rest` cannot fail | P task 6: the caret blink's deadline while focused, -1 after unfocus |
| Minor, `float *out_rect` | P task 7: `FramebindRect`, `_Static_assert`ed |
| Minor, refuse or clamp a long query | P task 7: it clamps, as Android's `MAX_QUERY_UNITS` does; both docs say so |
| Minor, rule-69 gaps | P: `trackpad_back_refuses_dead_handles`, `editor_info_refuses_a_null_out`, `request_text_refuses_a_null_out_with_capacity`, `rect_refuses_a_null_out`, `rect_refuses_a_reversed_range` |
| Minor, `back_event`'s neutral edge | P Global Constraints: a recorded exception (Android shares the function); `an_unknown_edge_is_neutral` |
| Minor, the Catalyst refusal never runs on Catalyst | 5.12: it fails closed (refused off the iPhone); to-verify 22 tries the macabi test run |
| Minor, sensitive cuts | 5.12: none exists (`clipboard_cut` never cuts a secret); the words removed |
| Minor, P's link check described wrongly | 5.4 and P task 12: `a_link_out_of_a_folder_is_refused` (resolved check) and `a_link_into_a_folder_is_refused` (as-given check) |
| Minor, task 10's test cannot fail first | The max moved into Rust (`framebind_host_keyboard_inset`), so P task 10's tests fail to build first and guard the rule |
| Minor, the log test's length collision | Section 6 and P task 8: a 29-unit marker, keyed `=29` tokens, a baseline run with no typing |
| Minor, 1,411 lines | P task 1: 1,479 |
| Minor, old path forms | Fact 4.3, 5.4, P task 8: `mapped_file/mod.rs`, `mapped_file/mmap/mod.rs`, `app_config/mod.rs`; also `host/mod.rs` and `weight/mod.rs` |
| Minor, `ChainFont::new` and the primary's duplicates | 5.3: a `const fn` of owned values (checked with `rustc`); the primary passed as a `ChainFont` |
| Minor, task 11's to-verify tests are not failing-first | P task 11 step 4: recorded readings, written after the code |
| Minor, section 8's rule column | Section 8: a "Grounds for asking" column; D-SEC-21 for 5.12 |
| Keep, with notes: 5.4 b, 5.5, D-SEC-20, 5.12 | Kept; 5.4's note on option c, 5.11's limit, 5.12's three points |
