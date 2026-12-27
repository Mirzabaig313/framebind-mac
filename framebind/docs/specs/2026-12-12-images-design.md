# Images: pictures, network pictures, illustrations, photo pick and camera capture (design)

**Status:** written on 2026-12-12 (task E5-1 of [the images plan](../plans/2026-12-11-essentials-images.md)); the maintainer answered its first five questions on 2026-12-12 (section 16), and the design below carries the answers; a security fix round the same day (2 critical, 14 important and 9 minor findings of an independent review) changed sections 2, 3, 5, 6, 7, 8, 10, 11, 12, 13 and 14 and added question 6, answered the same day. **Approved by the maintainer on 2026-12-12.** A design, nothing built. It turns the plan, the maintainer's answers to its questions Q1 to Q46 ([D-SCOPE-29](../decisions.md#d-scope-29)) and the desk probes of task E5-0 (the plan's section 11, P1 to P9) into one design with its threat model. Its decisions go into `docs/decisions.md` in task E5-23, not before. Section 16 holds the questions this design raised, each with its answer; question 1's answer changes the camera plugin of task E5-18.

**Scope:** rows I2, I3, I4, X9 and X11 of the inventory [`2026-12-11-app-builder-essentials.md`](2026-12-11-app-builder-essentials.md), section 3.2. Out of scope, as the plan states: animated images (the first frame draws), density variants, the Rust decoder experiment of D-RENDER-11, a rounded clip of children, HDR and wide-gamut output, an encrypted disk cache, in-app video playback, the plugins' Apple and desktop halves, the SwiftUI twin.

**Sources.** File and line references name the tree at HEAD `827569a9` (2026-12-12) unless a line names another source; the lines the security fix round cites (the background, the wipe, staging, the plugin host) were read again at HEAD `bb7522f5` the same day. Platform claims cite a header, an SDK source, an AOSP file or a developer page, read on 2026-12-12; a claim with no source is marked unchecked.

## Contents

1. What the probes changed in the plan
2. The picture primitive
3. The two A/B stages
4. Opaque pictures and per-picture damage
5. The decoder and asset ports
6. The image cache
7. The element, the canvas and the widgets
8. The sources
9. The HTTPS image loader
10. The photo picker plugin
11. The camera plugin
12. The platform decoders and asset readers
13. Threat model
14. Limits
15. Follow-up specs
16. Questions for the maintainer

## 1. What the probes changed in the plan

The desk probes of task E5-0 (the plan's section 11) confirm most of the plan's platform claims. Five results change its text:

1. **A pending MediaStore item cannot be the camera's output.** While `IS_PENDING` is set, only the item's owner can open its file, and MediaProvider rejects other apps (`MediaStore.java:1880-1882`, android-36 sources). MediaProvider checks ownership on the open path after the access check, so a write grant does not lift it: `requireOwnershipForItem` throws `IllegalStateException` for any caller but the owner (`MediaProvider.java:9957-9960`, `:9809-9816` on AOSP `main`; `:5976-5979`, `:5886-5893` on `android11-release`). The one exception, a file made pending through the FUSE file path (`isPendingFromFuse`, `MediaProvider.java:10411-10415`), does not apply: an item inserted pending through `ContentResolver` gets the file name `.pending-<expires>-<name>` (`util/FileUtils.java:1401-1410`), which matches the pending pattern (`:911-912`), so the check runs. E5-18's design (insert a pending item, hand it to the camera app with `EXTRA_OUTPUT`) fails in the camera app. Section 11 gives the camera plugin's design under the maintainer's answer to question 1.
2. **EXIF orientation is applied on Android 11 too.** The header says nothing, but the NDK wrapper of `android11-release` builds its codec with `SkAndroidCodec::ExifOrientationBehavior::kRespect` (`native/graphics/jni/imagedecoder.cpp:68-69`), and later releases apply the origin in hwui's `ImageDecoder` (`libs/hwui/hwui/ImageDecoder.cpp:216-227`, `:338-342` on `main`). The reported header sides are the upright sides. A phone check stays in E5-22.
3. **The asset manager needs no lock.** "A native AAssetManager pointer may be shared across multiple threads"; "AAsset objects are NOT thread-safe" (`asset_manager.h:56`, `:74-75`). Each read opens, reads and closes its own `AAsset` on one pool thread; the lock of E5-12b's fallback is not built.
4. **A picker URI's authority is `media`.** Its path is `picker/<user>/<authority>/media/<id>` or `picker_get_content/<user>/<authority>/media/<id>` (`MediaStore.java:5017-5023`); `com.android.providers.media.photopicker` is a path segment there. The picker check of section 10 matches the path, not only the authority.
5. **Two corrections for E5-13 and E5-13b.** `AImageDecoder_resultToString` is API 31 (`imagedecoder.h:144`), so the Android decoder maps result codes itself. The `CGImageAlphaInfo` enum is `CGImage.h:22-31`, not `:18-27`; and `CGFloat` comes from `CFCGTypes.h:45` (a `double` under `__LP64__`), not from `CGBase.h`, whose definition steps aside.

## 2. The picture primitive

### 2.1 The scene's picture

A sixth primitive kind joins the scene: `scene::Picture`.

| Field | Type | Meaning |
| --- | --- | --- |
| `bounds` | `Rect` (physical px) | Where the picture draws |
| `uv` | `Rect` (texels of the slot) | The source rectangle; the fit's crop |
| `radii` | `[f32; 4]` (px) | Corner radii, top-left first, clockwise |
| `opacity` | `u8` | The fade, 255 opaque |
| `texture` | `TextureSlot` | The slot the pixels live in |
| `generation` | `u32` | The slot's upload count, for damage (section 4.2) |
| `opaque` | `bool` | The decoder found no alpha (section 4.1) |

`Scene::push_picture` adds one. `Kind::Picture` sits after `Kind::Quad` in paint order (Q3): `Kind` derives `Ord` (`scene/mod.rs:164-178`), so the order of `INSTANCE_KINDS` (6) and of `instance_counts` and `instance_capacities` changes, a breaking change with a `CHANGELOG.md` entry. Within a layer, pictures draw after quads, so a card's background draws under its cover picture. A quad pushed after a picture starts a new layer only when its drawn area overlaps the area a later kind (the picture among them) already drew in the current layer; a quad elsewhere stays in the layer, as for every kind (`scene/mod.rs:711-716`).

A picture is dropped, not drawn, when a bound, `uv` value or radius is not finite, when `uv` has no area, or when `texture` is past `MAX_PICTURE_TEXTURES`. A dropped picture draws nothing and asks for nothing.

The instance is `instances::PictureInstance`, 80 bytes: `bounds`, `uv`, `radii`, `clip`, `opacity`, `sequence`, `color_factor` (the scene's darken, which scales colour only) and `generation` in its last word. No shader reads `generation`; the damage hash does. `PICTURE_LAYOUT` sits beside `COLOR_GLYPH_LAYOUT` in `pipelines.rs`, and `tests/shader_layout.rs` pins it against the WGSL.

### 2.2 Slots and upload steps

The core's unit is the slot. The core creates and releases slots; whether a slot is a texture of its own or a region of an atlas is the backend's choice (section 3.1). So the A/B removal of E5-24 changes one backend path and nothing in core.

Pixels reach the renderer through the frame packet's upload stream (`FramePacket::uploads`, `backend/mod.rs:196-203`), which gains one variant, `TextureUpload::Picture(PictureUpload)`:

- `PictureUpload::Create { slot, width, height, opaque, pixels }`: tight rows of premultiplied sRGB-encoded RGBA, `width × height × 4` bytes. `pixels` is wiped on drop.
- `PictureUpload::Release { slot }`.

`PictureUpload` is `#[non_exhaustive]` and not `Clone`, so no copy of the pixels exists by accident; `TextureUpload` loses `Clone` when no code outside tests clones it, and `target()` becomes `atlas() -> Option<Atlas>` (Q2). `backend::TextureSlot` is a slot index below `MAX_PICTURE_TEXTURES`; `backend::SlotSet` is a fixed bit set of 128 bits, `Copy`, with no heap.

### 2.3 The picture plan

`framebind-render/src/picture_plan/` checks every step before a backend sees it, the same plan for Vulkan, Metal and the reference:

| Step | Check | On failure |
| --- | --- | --- |
| `Create` | slot below the bound and free; each side 1 to `MAX_PICTURE_SIDE_PX`; `pixels.len()` equals `width × height × 4` | dropped, pixels wiped, warning `PictureUploadInvalid`, slot marked failed |
| `Release` | slot below the bound and in use | dropped, warning `PictureUploadInvalid` |
| `Create` then `Release` of one slot in one list | both cancel | the pixels wiped, nothing reaches the GPU |
| Any `Create` | pending bytes (creates waiting across skipped frames, `vulkan/flow/mod.rs:82`, and across replaced packets, `framebind-host/src/render_thread/mod.rs:398-421`) plus this one at most `MAX_PENDING_PICTURE_BYTES` | dropped, pixels wiped, warning `PicturePendingFull`, slot marked failed |

Steps keep their order. The failed slots of a frame travel back in `FrameStats` (section 6.4).

The pending creates are not memory on top of the cache's: a create's pixels are an entry's decoded pixels moved out of the cache (no copy), and the cache counts each entry's decoded size once, whether its pixels wait in the cache, in a frame packet, in the renderer's pending list or live on the GPU (section 6.3). That count does not cover one case: a create the host has taken, whose picture the cache then releases, stays in the render thread's inbox with no byte bound until the render thread takes its packet, and replaced packets keep such creates. E5-12 makes the bound whole the first way of two: when `RenderThread::submit_at` merges a replaced packet, it cancels a `Create` that a later `Release` of the same slot follows, with that release, and drops both after the inbox's lock is let go. The other way, not calling `App::take_picture_uploads` while a packet sits untaken, was not taken: the frame's scene still draws the slots the cache gave out, so their creates must ride with it. `MAX_PENDING_PICTURE_BYTES` (the same 32 MiB) bounds the creates the render thread has taken, and a backend fed by any other client of the render crate.

### 2.4 How a picture draws

The fragment maths is one function, written once in WGSL and once in the reference renderer (`testing/reference/shaders.rs`), held equal by the reference tests:

1. The clip test of every kind (`common.wgsl`).
2. Rounded coverage from `bounds` and `radii`, the same coverage `quad.wgsl` computes (one shared function, rule 20).
3. The texel position mapped from `bounds` to `uv`, clamped to `uv` inset by half a texel (a side under one texel to its middle), so filtering reads no texel outside the source rectangle with a weight above zero when each side is at least one texel. A side under one texel, drawn scaled, reads the texel next to its middle.
4. Nearest sampling when the picture draws at 1:1, bilinear otherwise (as `color_glyph.wgsl:52`, `:64-68`).
5. The colour form (section 3.2).
6. The result times `color_factor`, times `opacity`, times coverage, blended premultiplied over (`ONE`, `ONE_MINUS_SRC_ALPHA`).

A picture's texture size rides in `pc.atlas_size`; E5 takes none of the reserved push-constant words (`common.wgsl:10-17`), which E10's turned variants read.

The draw plan binds the picture layout with no atlas set (`draw_plan/mod.rs:465-488`) and inserts `Step::Texture(slot)` before each run of one slot (`Step`, `:491-499`); a slot change splits the batch. A slot with no texture draws nothing, warns `PictureMissing` once a frame and is marked failed.

### 2.5 Backends

- **Vulkan** (`vulkan/pictures/`, new): the slot table, made once; per slot a `VkImage`, its memory, view and a descriptor set from a pool of `MAX_PICTURE_TEXTURES` sets beside the atlases'. A create copies from staging; staging's wipe range (D-SEC-08) grows by the bytes the create wrote. A release records a clear of the image, then destroys it after the slot's fence, through a deferred list of `MAX_PICTURE_TEXTURES` entries made once. The list cannot overflow: a slot holds at most one image waiting for its fence, because the picture plan refuses a release of a slot not in use, and a create into a slot whose old image still waits keeps the old one in the list until its fence and the new one in the slot; so the list holds at most one entry a slot. A failed create counts `PictureCreateFailed` and marks the slot. The purge and the drop clear and free every slot; a lost device frees without the clear (D-SEC-11).
- **Vulkan as built (E5-6, 2026-12-19, the controller's rulings):** a descriptor set travels with its image into the deferred list, so a create never rewrites a set a pending command buffer bound; the pool holds `PICTURE_DESCRIPTOR_SETS` (256: one for each slot, one for each deferred entry), not `MAX_PICTURE_TEXTURES`. One slot can wait in the list twice (a release and a create in one frame, a release again in the next, with two frames in flight), so a release that finds the list (`MAX_DEFERRED_PICTURES`, 128) full first waits for the fence of the oldest entry's frame and destroys that frame's entries. The purge frees the deferred images and clears and frees the slots whose `Release` is still queued; a live slot the core did not release keeps its texture (as D-SEC-11 keeps the atlases).
- **Metal** (`metal/pictures.rs`, new): one `MTLTexture` per slot, `RGBA8Unorm`, a create through the shared staging and a blit, a release that clears and frees after the last command buffer that used it. Metal has no opaque path and no partial redraw (`metal/backend.rs:250-256`) and refuses both picture stages through the same check, which counts the existing warning. E5-24 ports the kept forms to Metal when they are not its default.
- **The CPU reference** (`testing/reference/pictures.rs`, new): CPU textures fed by the same upload stream and plan, wiped on release, replace and drop (as `testing/reference/atlas.rs:13-18`). It is the oracle of both GPU backends in every stage.

## 3. The two A/B stages

Both stages follow the renderer's stage pattern (`renderer_config/mod.rs:21-60`): off by default, chosen per run by the lab property (`framebind-host/src/lab_property/mod.rs`), never by an app. Both draw the pixels of the default within the bounds the reference states. E5-22 measures both on the phone; the maintainer keeps one form of each; E5-24 removes the other (Q1, Q13).

### 3.1 Texture form: one texture per slot, or an image atlas

| | Default: a texture per slot | `RendererStage::PictureAtlas` (`picture_atlas=1`) |
| --- | --- | --- |
| Storage | One image per slot, the decoded size | One RGBA image, side `PICTURE_ATLAS_INITIAL_PX` 1,024, doubling to `MAX_PICTURE_ATLAS_PX` 4,096 (64 MiB) |
| Placement | None | Shelves, a one-texel transparent gutter round each region |
| Binding | A descriptor set per slot, a `Step::Texture` per run | One set; `Step::Texture` binds once a layer |
| `uv` | As the core wrote it | Rewritten at pack time to the slot's region |
| Release | Clear, then free after the fence | Clear the region, then free it |
| Full | Not applicable (bounded by slots and cache bytes) | Repack the live regions on the GPU into a new atlas (image-to-image copies, no CPU copy), clear and free the old after its fence, then grow; past 4,096 the slot fails `OutOfMemory` |
| Peak GPU memory | The cache's bytes, at most 32 MiB | 64 MiB at the largest side; 128 MiB for the length of a repack at the largest side (the old and the new 4,096 atlas live until the old one's fence), four times the cache's bound (question 5) |

A region needs its side plus the gutter on both sides, so the largest picture the atlas holds is `MAX_PICTURE_ATLAS_PX` − 2 = 4,094 px on a side. In the atlas stage a create with a side of 4,095 or 4,096 px (allowed by `MAX_PICTURE_SIDE_PX` and the default stage) fails `OutOfMemory` and marks its slot; the stage's tests hold this (`a_side_past_the_atlas_room_fails`), and E5-22's photos decode at their drawn size, far below it on the phone. The stage exists to be measured; the failure is one of the costs E5-24 weighs.

The gutter and the inset clamp keep a neighbour's texels out of a filtered sample when each side of the source rectangle is at least one texel, so the atlas draws what textures draw, within one level; the reference holds that by placing the same pictures in an emulated atlas (`the_atlas_draws_what_textures_draw`). A side under one texel at the picture's edge, drawn scaled, reads the gutter in the atlas and the edge texel from a texture of its own, and the test pins that difference.

### 3.2 Colour form: the shader's sRGB decode, or the GPU's

| | Form U (default) | Form S (`RendererStage::PictureSrgbTexture`, `picture_srgb=1`) |
| --- | --- | --- |
| Texture format | `R8G8B8A8_UNORM` (Metal `RGBA8Unorm`) | `R8G8B8A8_SRGB` |
| Shader | Divides by alpha, decodes sRGB by the formula the reference's decode table is built from (`color::srgb_to_linear`), multiplies by alpha again | No decode: the sampler returns linear values |
| Filtering | Blends premultiplied encoded values | Blends linear values |
| Exact for | Every pixel at 1:1 | Opaque pixels; partial alpha is an approximation, because the format decodes premultiplied encoded channels |

Form U's divide means a transparent edge does not darken under filtering. Form S costs no shader decode. The reference models both; `form_s_differs_only_at_partial_alpha` counts and prints the pixels that differ, which is the input to the maintainer's look at partial alpha in E5-22 step 2. Form S's shader variants are composed from form U's without the decode (`shaders/compose.rs`), not copied.

## 4. Opaque pictures and per-picture damage

### 4.1 Opaque pictures in pass A

A picture goes to the opaque path when all three hold: `opaque` is set (the decoder reported no alpha: `AImageDecoderHeaderInfo_getAlphaFlags` gives `ANDROID_BITMAP_FLAGS_ALPHA_OPAQUE`, or ImageIO's alpha info is `kCGImageAlphaNone` or a skip form), `opacity` is 255, and its source rectangle lies inside the decoded image. `pack/opaque/` then splits it as it splits a quad: the interior inside the corner radii and the antialiased edge, in whole pixels, draws in pass A as a textured opaque instance (depth test and write, no blending, `shaders/picture_opaque.wgsl`); the edge strips draw in pass B. In runs mode the same split applies per run. The reference's ordered render draws both modes. Metal draws no opaque path, so its pictures draw in pass B whole.

### 4.2 An upload damages only its own pictures

Each create bumps its slot's generation (a `u32` per slot in the cache, wrapping). The picture carries it into its instance's last word, which the damage hash reads with the rest of the instance's bytes. A picture upload is not a full-damage fact: a new generation changes the hash of exactly the pictures of that slot, so partial redraw repaints only them. A picture that moved damages its old and new rectangles, as every kind does; in the atlas stage a repacked region changes the instance's `uv`, which damages it too.

## 5. The decoder and asset ports

Core reaches the platform only through ports (guideline 24). Three join `framebind_core::image`:

```rust
pub trait ImageDecoder: Send + Sync {
    fn header(&self, encoded: &[u8], cancel: &CancelToken) -> Result<ImageHeader, ImageError>;
    fn decode(&self, encoded: &[u8], ask: DecodeAsk, cancel: &CancelToken)
        -> Result<DecodedImage, ImageError>;
}

pub trait AssetReader: Send + Sync {
    fn read(&self, path: &AssetPath, max_bytes: usize, cancel: &CancelToken)
        -> Result<Zeroizing<Vec<u8>>, ImageError>;
}

pub trait FileReader: Send + Sync {
    fn read(&self, path: &FilePath, max_bytes: usize, cancel: &CancelToken)
        -> Result<Zeroizing<Vec<u8>>, ImageError>;
}
```

- `ImageHeader { width_px, height_px }`: the upright sides the decoder reads from the header, checked against `MAX_SOURCE_SIDE_PX` and `MAX_SOURCE_PIXELS` by the decoder and again by the cache. The cache reads the header first so a large source can wait for the large-decode permit (section 6.3) before any pixel is decoded; `decode` checks the header again, since the bytes are the same but the call is separate.
- `DecodeAsk { max_width_px, max_height_px }`: the drawn size rounded up to `IMAGE_SIZE_STEP_PX` (64), at most `MAX_IMAGE_SIDE_PX`. A decoder never scales up past the source.
- `DecodedImage`: width, height, `opaque`, and `Zeroizing` rows of premultiplied sRGB-encoded RGBA. Its constructor refuses a length other than `width × height × 4`, a side of 0 or past `MAX_IMAGE_SIDE_PX`, and a size past `MAX_DECODED_IMAGE_BYTES`. Its `Debug` prints the sides and the length only.
- `AssetPath`: checked when made. Relative, UTF-8, no empty, `.` or `..` component, no leading `/` or `\`, no NUL and no control character (U+0000 to U+001F and U+007F), no `:` (on Windows, `C:x` or `C:\x` joined to the asset folder replaces it, and `a.png:s` names an NTFS stream), at most `MAX_ASSET_PATH_BYTES` (1,024). Its `Debug` prints the length only, and it is wiped on drop. Names compare as written: an APK's assets are case-sensitive, while the Apple bundle sits on APFS, which is case-insensitive by default, so `Photo.jpg` and `photo.jpg` name one file on a Mac and two in an APK; `build-apple.sh`'s copy refuses two names that differ only in case (section 12.4), and the docs tell apps to name assets in one case.
- `FilePath`: the path of `from_file`, checked when made: absolute, UTF-8, no NUL, at most `MAX_FILE_PATH_BYTES` (4,096). Wiped on drop; its `Debug` prints the length only. The file port lives in the host, not in core, because a safe open needs the platform's flags (`O_NONBLOCK`, `O_CLOEXEC`) and `fstat`, which core cannot reach (`#![forbid(unsafe_code)]`, guideline 23); `framebind-host` implements it once for Android and Apple (section 12.5).
- `ImageError` (`#[non_exhaustive]`, a fixed `Display` sentence each, no payload): `TooLarge`, `TooManyPixels`, `Malformed`, `Unsupported`, `Platform`, `OutOfMemory`, `Unavailable` (no decoder or asset reader installed), `NotFound`, `Io`, `Load`, `Cancelled`, `CacheFull`.
- `App::set_image_decoder`, `App::set_asset_reader` and `App::set_file_reader` are the hosts' calls. With none installed, every source that needs one fails `Unavailable`; `from_rgba` needs none.
- `framebind_test::images::{FakeDecoder, FakeAssets}` (scripted results and errors, a gate a test opens, a small test format) and `TestApp::with_decoder` let app and widget tests run without a platform.

The ports run on the cache's pool threads, never on the UI thread; each call takes its job's `CancelToken` (`framebind_core::plugin`'s, the token the HTTPS loader passes to `Https::send`), the token section 6.2 has the ports check.

## 6. The image cache

The cache (`image/cache.rs`, `app/images.rs`) owns every decoded picture of an `App`: what is waiting, what decodes, what is on the GPU.

### 6.1 Entries, keys and states

| Source | Key | The key's bytes |
| --- | --- | --- |
| Asset | the `AssetPath` | wiped on drop |
| Bundled slice | address and length of the `&'static [u8]` | numbers only |
| File | the `FilePath` | `Zeroizing`, wiped on drop |
| Memory (`from_bytes`) or pixels (`from_rgba`) | the handle's id | a number; the bytes stay behind the handle's `Arc` until its last clone drops |
| Loader | the app's key, at most `MAX_IMAGE_KEY_BYTES` (8,192), compared whole | `Zeroizing`, wiped on drop |

An entry is in one state: waiting, decoding, decoded (pixels waiting for upload), on the GPU (a slot and a generation), lost (its texture is gone; its source is kept), or failed (an `ImageError`). The element reads the state as a `Memo<ImageState>`: `Loading` for waiting, decoding, decoded and lost; `Shown`; `Failed(error)`.

**Lifetimes.** The cache holds two things apart: the app's `Image` handles, which are the app's own values and carry their source (a path, a key, bytes), and the cache's entries, which carry a copy of the key and the decoded state. An entry is made the first time an element or a canvas draws its handle, and it drops, its key wiped, at the first of:
- the frame after the last `Image` handle of that source drops (the handle's drop sends a release note through a `Cell` the cache reads at the next frame; no frame is asked for, so an app at rest keeps the entry, without pixels on the CPU, until its next frame);
- eviction at a bound (section 6.3);
- a lock (`wipe_sensitive`): every entry drops with its key, its pixels and its kept bytes. The app's handles live on, so the next draw after the lock makes a new entry from the handle's own source. The framework cannot drop the paths, URLs and bytes the app's handles keep; an app that must forget them drops its handles.
- the move to the background without the keep switch (section 6.5), which drops entries as a lock does.

**All entries are bounded,** not only those with a slot: `MAX_IMAGE_ENTRIES` (512) counts every entry, waiting, decoding, decoded, on the GPU, lost or failed. At the bound a new entry first evicts the least recently drawn entry not drawn in the last two frames (failed and lost entries first, then the rest), its key wiped; with none to evict, the new entry is not made and its element shows `Failed(CacheFull)`, with one `ImagesOverBudget` warning.

### 6.2 The pool

The cache runs its work on a `SpawnPool` of its own (`ui_channel/pool.rs:50`), named `framebind-image`, `MAX_IMAGE_DECODE_THREADS` (2) threads, each ended after 30 s idle (`SPAWN_KEEP_ALIVE`, `pool.rs:27`) and all with the app. The app's `spawn` pool (`SPAWN_THREADS` 2, `ui_channel/mod.rs:43`) stays free: a network fetch can hold a thread for up to its 30 s deadline (`plugins/https/rust/src/limits.rs:33`), and two such fetches on the app's pool would stall the app's own work.

A job reads its source (an asset through the asset reader, a file through the file reader, each with the encoded cap; a loader's call, whose result past `MAX_ENCODED_IMAGE_BYTES` is refused `TooLarge` and wiped), reads the header, takes the large-decode permit when the source needs it (section 6.3), decodes, and returns the result on a channel of the cache's own. The encoded bytes drop wiped on the pool thread when the decode ends, unless the keep switch holds them (section 6.5). A `from_rgba` source runs a job too, with no decode: the job copies the handle's pixels into the create's own buffer (up to 16 MiB), so the copy runs on a pool thread, not on the UI thread; the copy is wiped like every create's pixels, and the handle keeps its own until its last clone drops. The in-flight count lives in a drop guard (guideline 54), so a panicking decoder does not strand the count.

**Deliveries are never refused.** The result channel holds `MAX_IMAGE_DECODE_THREADS` results, and a job starts only after it reserves a place in it; so a finished job's send always finds room and no entry waits for a frame that, at rest, does not come (rule 11). When the app is gone (the channel closed), the result drops wiped on the pool thread.

**Cancelling.** A job holds a cancel token the cache can fire (a lock, the background move, an eviction of its entry). The decoder ports and the asset and file readers check it between steps; a platform decode in progress runs to its end, and its result is then dropped wiped. A loader is the app's code: one that does not check its token holds a pool thread until it returns, and with two such loaders running the pool decodes nothing else. The HTTPS loader checks its token (section 9).

No frame is asked for while a job runs (guideline 32): the delivery wakes the host through the wake hook.

### 6.3 Bounds and the behaviour at each

| Bound | Value | At the bound |
| --- | --- | --- |
| `MAX_IMAGE_DECODE_THREADS` | 2 | jobs wait in the queue |
| `MAX_PENDING_IMAGES` | 64 jobs queued | taken newest first. A job is queued only for an entry drawn in the last two frames. At the bound a new job replaces the oldest queued job whose entry was not drawn this frame; that entry goes back to waiting with no job and gets one when next drawn. When all 64 queued entries were drawn this frame, the new entry stays waiting with no job, and the cache queues it when a job ends (the delivery's handling fills the freed place, with no frame needed) |
| `MAX_ENCODED_IMAGE_BYTES` | 32 MiB | refused `TooLarge`: before the read (asset, file, picker, camera), by the client's body cap (network), when the handle is made (`from_bytes`, `from_static`: both return `Result`), or when a loader returns more |
| `MAX_SOURCE_SIDE_PX`, `MAX_SOURCE_PIXELS` | 32,768; 108,000,000 | refused `TooManyPixels` from the header, before any pixel buffer |
| `LARGE_DECODE_PIXELS` | 16,777,216 source pixels (16 MP) | a source above it decodes only while it holds the one large-decode permit; a second large source waits for the permit on its pool thread, so at most one large decode runs at a time |
| `MAX_IMAGE_ENTRIES` | 512 entries of every state | section 6.1 |
| `MAX_DECODED_IMAGE_BYTES`, `MAX_IMAGE_SIDE_PX` | 16 MiB; 4,096 | the ask is scaled down to fit; a decoder that cannot fit refuses `TooManyPixels` |
| `MAX_IMAGE_CACHE_BYTES` | 32 MiB of decoded pixels on the GPU or waiting | the least recently drawn entries not drawn in the last two frames are released; when every entry left is shown, a new entry fails `CacheFull` and one `ImagesOverBudget` warning counts; `CacheFull` passes: the entry decodes again at a later draw once room was freed since or the entries no longer shown hold enough to make room, and decodes nothing until then |
| `MAX_IMAGES` | 128 entries (the slots) | as the byte bound |
| `MAX_IMAGE_UPLOAD_BYTES` | 8 MiB a frame | the rest waits for the next frame; a create larger than the bound goes alone in a frame |
| `MAX_PENDING_PICTURE_BYTES` | 32 MiB in the renderer | section 2.3; a subset of the cache's bytes |
| `MAX_KEPT_ENCODED_BYTES` | 32 MiB, only with the switch, in the foreground and the background | the least recently drawn kept bytes are dropped, wiped |
| `MAX_IMAGE_KEY_BYTES` | 8,192 | the loader source is refused `TooLarge` when made |

**Arrivals and canvases.** No list is kept of the canvases waiting for a picture: an arrival already asks for a frame (a decoded picture waits for its slot, or a failure is noted, and both make `ImageCache::wants_frame` true), every frame that is drawn paints the whole tree, and the frame's `begin_frame` gives the picture its slot before the paint, so a canvas that drew the picture while it loaded draws it in the arrival's own frame; partial redraw finds the changed picture through its instance's generation (section 4.2). Cost if this is wrong: if core later keeps a canvas's paint output between frames, a repaint mark per canvas comes back with that change.

**Memory at the bounds.** One total, with the switch on (the larger case) and the texture-per-slot stage:

| Holder | Foreground peak | Background peak | Notes |
| --- | --- | --- | --- |
| Decode jobs, the framework's own buffers | 96 MiB | 0 | two jobs, each at most 32 MiB encoded and 16 MiB decoded; the background move cancels them |
| Platform decoder working memory | about 496 MiB | 0 | not bounded by the framework: a decode at 108 MP is about 432 MiB of RGBA where the platform decodes the full image before scaling (PNG, WebP; unchecked per format), plus one decode below `LARGE_DECODE_PIXELS` (about 64 MiB) on the other thread. Without the large-decode permit two large decodes reach about 864 MiB |
| Decoded pixels: cache, frame packets, the renderer's pending creates, the result channel | 32 MiB | 0 | counted once, by the cache (section 2.3) |
| GPU textures | 32 MiB | 0 | the same entries' pixels after upload; the atlas stage holds up to 64 MiB, and 128 MiB during a repack at its largest side (a known risk the maintainer chose to measure, question 5) |
| Staging | 32 MiB | 0 | a frame slot's staging grows to the next power of two of its largest upload (`staging::staging_size`, `staging/mod.rs:26-34`): 8 MiB for a frame at the upload budget, 16 MiB for a lone create. It shrinks only at a later upload after 120 frames of small ones (`KEEP_STAGING_BYTES`, `STAGING_SHRINK_AFTER_FRAMES`, `:12-20`), so at rest two slots can hold 32 MiB; D-SEC-08 wipes the used range, and the background's purge wipes it |
| Kept encoded bytes | 32 MiB | 32 MiB | only with `keep_pictures_in_background` |
| A picked or captured photo in flight | up to 4 copies of 32 MiB | the call runs on | the Kotlin array, the codec's reply buffer, the JNI copy and the Rust `Zeroizing` buffer; each is wiped once handed on. One pick and one capture can run at once, so up to 256 MiB for a moment. A Java `OutOfMemoryError` on this path answers the call with a plugin error, which the Rust half maps to `Unreadable`, and then goes on to the thread's handler (`PluginBridge.kt:30-32`) |
| The app's handles (`from_bytes`, `from_rgba`, `from_static`) | the app's | the app's | each capped at `MAX_ENCODED_IMAGE_BYTES` or 16 MiB of pixels; their number is the app's |

So the framework's own picture memory peaks near 352 MiB in the foreground (decode buffers 96, pixels 32, GPU 32, staging 32, kept bytes 32, one plugin read 128), 480 MiB with a pick and a capture in flight at once, plus the platform's working memory of up to about 496 MiB with the permit; in the background, 32 MiB of kept bytes with the switch, otherwise nothing but the app's handles.

**The large-decode permit** keeps the maintainer's 108 MP bound (Q4) and halves the worst platform peak: no answer changes. A decode below 16 MP needs no permit, so thumbnails of a list keep both threads.

### 6.4 Uploads, generations and failures

A decoded entry takes a free slot, the slot's next generation and a `Create` with its pixels moved in (no copy) and its `opaque` flag. An eviction queues a `Release`. The failed slots the renderer reports (section 2.3, Q41) come back through `App::pictures_failed(SlotSet)`: the cache retries each entry once, then marks it failed `OutOfMemory`. The render thread gathers each draw's and redraw's set until the UI thread takes it, which it does before each frame and in each plugin delivery; after a draw that failed a slot it calls the host's wake, so a failure reaches the cache when no frame comes.

### 6.5 Background, lock and the keep switch

Today the move to the background calls `App::wipe_sensitive` (`framebind-host/src/host/background.rs:22-23`), the same wipe a lock runs, and with `keep_text_in_background` set the host skips the wipe, the purge and the frame block whole (`host/mod.rs:698-707`). Pictures cannot ride on that: if `wipe_sensitive` drops pictures, the background drops them too and `keep_pictures_in_background` keeps nothing; if it does not, a lock keeps photo bytes (against Q11); and with `keep_text_in_background` alone every picture would stay through the background. So pictures get their own entry point, and the background calls it in every case:

- **`App::release_pictures(keep_encoded: bool)`** (host-facing, new): fires the cancel token of every running job, drops the waiting ones and every late delivery, wiped; queues a `Release` for every slot; with `keep_encoded` it keeps the encoded bytes of the entries drawn in the last two frames, wiped and bounded by `MAX_KEPT_ENCODED_BYTES`, and drops every other entry with its key; without it, it drops every entry with its key. When it queued any release it asks for a purge (`App::take_purge_request`), so the releases reach the renderer in a purge even when no text purge runs, and the purge wipes staging (D-SEC-08, D-SEC-11).
- **`App::wipe_sensitive`** (the lock, unchanged for apps) runs the text wipe it runs today and then `release_pictures(false)`, whatever the switches.
- **`App::wipe_text`** (host-facing, new) is today's `wipe_sensitive` without pictures: the background calls it in place of `wipe_sensitive`, so the background's text wipe stays what it is and the lock's stays whole. This refines D-SEC-10's "one wipe for lock and background" for pictures only; E5-23 records it.

The four cases of the two switches (`keep_text_in_background`, `keep_pictures_in_background`):

| Text kept | Pictures kept | The move to the background |
| --- | --- | --- |
| no | no | the masked frame; `wipe_text`; `release_pictures(false)`; a fresh accessibility adapter; the spare scenes dropped; one purge carrying the atlas clear and the picture releases; the frame block |
| no | yes | the same with `release_pictures(true)`: textures released, the shown entries' encoded bytes kept |
| yes | no | as today, no text wipe, no frame block, frames go on; and `release_pictures(false)` with one purge that carries the picture releases (`Purge { presents: 0, keep_last: true }`: it draws the kept scene once with the releases applied, so the pictures' places draw empty, and wipes staging and the instance ring) |
| yes | yes | the same with `release_pictures(true)` |

A lock in any case: `wipe_sensitive`, so every picture, entry, key and kept byte drops, and the lock's purge carries the releases (D-SEC-10's lock path).

The host contract's §13 duty changes with this (E5-12 edits `docs/host-contract.md`): "On every move to the background: unless the app keeps its text, the masked frame, `App::wipe_text`, a fresh accessibility adapter, the recycled scenes dropped; in every case `App::release_pictures(keep)`, with `keep` from `AppConfig::keep_pictures_in_background`; and one renderer purge whenever either asked for one (`App::take_purge_request`), which carries the atlas clear and the picture releases. After a lock (`App::wipe_sensitive`) the lock's purge carries the picture releases too."

- `App::clear_text_caches` (`app/mod.rs:3014` at `bb7522f5`, memory pressure) evicts what the last frame did not draw and drops kept bytes.
- **A new surface** (`App::images_lost`, the host's call on attach and on frames it could not draw): every entry on the GPU becomes lost and decodes again from its source, or from kept bytes, when next drawn. A network loader runs again through the HTTPS plugin's one queue and fails offline.

### 6.6 Statistics

The host's `images=` line, logged with the frame statistics (`statistics/mod.rs:8-13`) and not in the frame report, prints decodes, p50 and p95 decode time in µs, bytes held and evictions (Q35): `images=<decodes> decode_p50_us=<n> decode_p95_us=<n> bytes_held=<n> evictions=<n>`, after the `frames=` and `report` lines, once the cache has done anything. It reads counters the cache keeps in place, with no allocation. The upload time is not in it: the frame report has no upload time, and `compare.sh` runs with the report off (E5-12).

## 7. The element, the canvas and the widgets

### 7.1 `BuildCx::image`

`BuildCx::image(image, fit) -> ElementId` (`view/image.rs`, new), shaped as `BuildCx::icon` (`view/mod.rs:463-490`):

- A layout leaf with no intrinsic size (Q36): the app's layout sizes it, and after E10's L1 its `aspect_ratio` can.
- Its paint (beside `paint_icon`, `paint.rs:627`) pushes one `Picture`: the style's radii (`Flex::radius`), the fit's `uv`, the fade's opacity (`paint.rs:639-645`), the slot's generation and the `opaque` flag; it marks the entry drawn this frame. No allocation.
- `ImageFit::Cover` crops through `uv` to fill the box, centred; `Contain` letterboxes inside the box, centred; `Fill` stretches.
- While the entry is not on the GPU it draws nothing; a placeholder is the widget's (section 7.3).
- No accessibility node of its own (`view/mod.rs:459-461`); the widget gives one.

### 7.2 `Painter::image`

`Painter::image(&mut self, image: &Image, rect: PaintRect, radii: [f32; 4], fit: ImageFit)` beside `Painter::icon` (`canvas/mod.rs:320`), over the same primitive and cache. A paint callback only reads (no signal made or set), so the painter asks the cache through a path that touches no signal (`ImageCache::draw`, as the element's paint does). A picture still loading draws nothing; its arrival asks for a frame, which paints the whole tree, so the canvas draws the picture in the arrival's own frame with no list of waiting canvases (section 6.3, "Arrivals and canvases"). At most `MAX_PAINTER_IMAGES` (64) a paint; later ones draw nothing and count one `CanvasImagesCut` warning, as `MAX_PAINTER_TEXTS` (256, `canvas/mod.rs:49`) does for text.

### 7.3 The widgets

- `image(image) -> ImageView` (`framebind-widgets/src/image.rs`): `fit`, `radius`, `circle()`, `aspect(ratio)` (through E10's `aspect_ratio`), `label` (role `Image`; hidden from accessibility without a label, as `avatar.rs:48-50`), `placeholder(ColorRole)` (`ColorRole::Fill` by default, painted while the entry is loading or failed, recoloured without a rebuild in dark mode), `on_state`.
- `Avatar::picture(image)`: initials while the picture loads or fails, the picture once shown.
- Names as built (E5-14, 2026-12-19, the controller applying rule 82): `content_fit(ImageFit)` for `fit` and `placeholder_color(ColorRole)` for `placeholder`, because `ScrollView::fit()` is a flag and `TextField::placeholder` takes a text, and one option name has one meaning on every widget; `aspect_ratio(f32)` for `aspect`, as `Flex::aspect_ratio`.
- `Illustration` (`framebind-widgets/src/illustration.rs`, Q31): up to `MAX_ILLUSTRATION_LAYERS` (8) single-colour `IconData` layers, each with a `ColorRole`, drawn as stacked `BuildCx::icon` elements, `DEFAULT_ILLUSTRATION_DP` (128) on a side unless given a size, with no size cap (the maintainer, 2026-12-18): each layer's mask is at most `MAX_ILLUSTRATION_MASK_PX` (512) a side, and a larger illustration draws that mask scaled up through a transform, a little softer, never blank; layers past 8 are cut with one warning. No core, text or render change. Its pixels are icon pixels in the grey atlas, wiped on eviction by rule 8.

## 8. The sources

`Image` is a cheap `Clone` handle; its `Debug` prints the source kind and a length only.

| Constructor | Source | Needs | Notes |
| --- | --- | --- | --- |
| `from_asset(path) -> Result<Image, ImageError>` | The APK's `assets/` (Android), the bundle's `assets/` (Apple) | an asset reader, a decoder | the path checked when made (Q15, Q46) |
| `from_static(&'static [u8]) -> Result<Image, ImageError>` | Bytes in the app's library | a decoder | no platform port for the read; tests, the Apple gallery, an app's few built-in pictures; refused `TooLarge` past `MAX_ENCODED_IMAGE_BYTES` |
| `from_file(path) -> Result<Image, ImageError>` | A regular file the process can read | a file reader, a decoder | the path checked when made; the host's reader opens it non-blocking and refuses anything but a regular file (section 12.5) |
| `from_bytes(bytes) -> Result<Image, ImageError>` | Encoded bytes in memory | a decoder | refused `TooLarge` past `MAX_ENCODED_IMAGE_BYTES`; the handle keeps them behind an `Arc`, wiped when its last clone drops |
| `from_rgba(width, height, pixels) -> Result<Image, ImageError>` and its opaque form | Premultiplied sRGB RGBA the app made | nothing | refused when the length or a side is wrong (Q16); the handle keeps the pixels behind an `Arc`, and each upload copies them on a pool thread (section 6.2) |
| `from_loader(key, loader)` | The app's own fetch, run on the pool | a decoder | the network loader of section 9 is one |

## 9. The HTTPS image loader

`framebind_plugin_https::image_loader(https, url, user_agent: Option<&str>) -> Result<Image, ImageError>` (`plugins/https/rust/src/image.rs`, new) returns the `Image` it makes through `Image::from_loader`, keyed by the URL (core's loader type is crate-private, and the URL is passed once): a `GET` through `Https::send` with the job's cancel token. Its client's `max_body_bytes` is at most `MAX_ENCODED_IMAGE_BYTES`. A status outside 200 to 299 is `Load`; the plugin's `Cancelled` and `TooLarge` stay; every other `HttpsError` is `Load`. The URL is the key, wiped, never printed; it is the bare URL, so loaders of one URL share one entry and the first one fetches it, across different `user_agent` values too. With `Some(user_agent)` every fetch sends it as the `User-Agent` header, checked as a header value the plugin accepts when the image is made (`Malformed` otherwise). With `None` the request carries no header and the platform's own applies: on Android a `User-Agent` naming the device's model and build (`Dalvik/2.1.0 (Linux; U; Android <version>; <model> Build/<id>)`), sent to the picture's host. `TooLarge` is the platform half's report of a body over the cap; a reply that carries one anyway is refused by the reply decoder (`Malformed`), so `Load`. A failed entry is not fetched again while a handle lives: a new `Image` made after every clone of the failed one dropped fetches again.

The wire is the HTTPS plugin's own (`plugins/https/wire-vectors.txt`): the channel is sensitive, so the request and the reply are wiped on both sides of the bridge. The Android half opens connections with `useCaches = false` (`Connector.kt:146`) and answers a call `PLATFORM_STORES` while a process-wide `CookieHandler` or `ResponseCache` is installed (`HttpsPlugin.kt:104`, `:207-208`; `Connector.kt:116-119`), so the platform keeps no copy on disk. Nothing persists (Q17). I3 is measured against the twin's direct `HttpsURLConnection` and `ImageDecoder` from a local test server (Q42, E5-21b).

## 10. The photo picker plugin

Crate `framebind-plugin-photo-picker`, channel `framebind.photo_picker`, sensitive, `max_message` `MAX_ENCODED_IMAGE_BYTES` + 64 KiB; Gradle module `:plugin-photo-picker`, Kotlin class `dev.framebind.plugin.photopicker.PhotoPickerPlugin`. No permission.

### 10.1 Rust half

`PhotoPicker::pick(&self, cancel: &CancelToken) -> Result<Option<Zeroizing<Vec<u8>>>, PickError>`, from a worker thread: `Ok(None)` when the user closes the picker, the encoded bytes otherwise, for `Image::from_bytes`. `PickError` (`#[non_exhaustive]`): `TooLarge`, `Unreadable`, `Refused` (the URI failed a check), `Busy` (a pick runs), `Unavailable` (no platform half), `Closed`.

### 10.2 Kotlin half

1. One pick at a time; a second answers `BUSY`.
2. `ACTION_PICK_IMAGES` with the image MIME type when the platform has it (API 33, or the SDK extension R 2, S 2 or T 2: `api-versions.xml:54178`, read through `SdkExtensions.getExtensionVersion`), otherwise `ACTION_GET_CONTENT` with `image/*` and `CATEGORY_OPENABLE`, through `PluginHost.startForResult` (`PluginHost.kt:44`).
3. **Exactly one URI.** The result's URI comes from `getData()`, or from `getClipData()` when that holds exactly one item; a result with more than one URI, or with a `getData()` and a different clip item, answers `REFUSED`, since the plugin asked for one picture.
4. **The URI check**, before any read: scheme `content`; the authority resolves to a provider (`PackageManager.resolveContentProvider(authority, 0)`) whose `applicationInfo.uid` is not `Process.myUid()`, so neither the app's own provider nor one it shares a uid with is read; an authority that does not resolve is refused; after `ACTION_PICK_IMAGES`, authority `media` and a path that starts `picker/` or `picker_get_content/` (`MediaStore.java:5017-5023`). A failed check answers `REFUSED`.
5. **The read** runs on the plugin's own executor `framebind-photo-picker` (one thread, a queue of one), with `ContentResolver.openFileDescriptor(uri, "r", signal)` (API 19, `api-versions.xml:14202`). `MediaStore.openFileDescriptor(resolver, uri, mode, signal)`, which the SDK's docs suggest for picker URIs (`MediaStore.java:926-932`), is API 36 or SDK extension 15 (`api-versions.xml:54168`), so it is not used at `minSdk` 30.
   - The `CancellationSignal` covers the open only. A `read()` blocked on a pipe that never writes is ended by closing the `ParcelFileDescriptor` from another thread: the call's cancel (`Plugin.onCancel`) closes it, and so does a read deadline, `MAX_PICK_READ_MS` (30,000), armed with `PluginHost.schedule` (`PluginHost.kt:64`) when the read starts and cancelled when it ends. A closed descriptor makes the read throw; the plugin answers `CANCELLED` (Rust's cancel) or `UNREADABLE` (the deadline).
   - `statSize` is checked against the cap first; a `statSize` below 0 (unknown, a pipe or a stream) is allowed and the read is capped all the same. The read is capped at the cap plus one byte, so a size that lied is caught; past the cap answers `TOO_LARGE`.
6. **Exceptions.** Every exception but a `VirtualMachineError` on the open, read, query and MediaStore paths is caught and mapped to a fixed code (`UNREADABLE`, or `REFUSED` for a `SecurityException`); its message, which can quote the URI, is never rethrown, kept or put in a reply (rule 7, guideline 70). A `VirtualMachineError` goes on after the call is answered, as the bridge does (`PluginBridge.kt:30-32`).
7. The bytes go to Rust in the reply; the Kotlin array is zero-filled once handed on (guideline 73). Nothing is logged. The URI is a Java `String` inside `Uri` and cannot be wiped (section 13.7); the plugin keeps no field that holds it after the call.

### 10.3 Wire

One method, `PICK` (0), with the plugin codec's types. The request: `u8` version 1. The reply: `u8` version 1, then `u8` result (0 closed, 1 picked), then, for 1, `bytes` encoded image of at most `MAX_ENCODED_IMAGE_BYTES`; nothing may follow. Error codes in place of a reply: `TOO_LARGE`, `UNREADABLE`, `REFUSED`, `BUSY`, `CANCELLED`, each with a fixed message that holds no URI. The reply decoder is strict and refuses, and wipes, a wrong version, an unknown result byte, an over-length body, an early end or a trailing byte; the fuzz target `photo_picker_reply` reaches it. The vectors live in `plugins/photo-picker/wire-vectors.txt`, read by both halves' tests.

## 11. The camera plugin

Crate `framebind-plugin-camera`, channel `framebind.camera`, sensitive, `max_message` `MAX_ENCODED_IMAGE_BYTES` + 64 KiB; Gradle module `:plugin-camera`, Kotlin class `dev.framebind.plugin.camera.CameraPlugin`. The plugin declares no permission (Q21). This section follows the maintainer's answers to questions 1, 3 and 4 (section 16): a published item with a marker name, a sweep inside the plugin's own folder, and size and duration limits that are documented requests. The plan's first pending-item design does not work (section 1, item 1).

### 11.1 Rust half

- `Camera::take_photo(&self, cancel) -> Result<Option<CapturedPhoto>, CaptureError>`: `CapturedPhoto` holds the capped encoded bytes and a `MediaHandle`. The call is two plugin calls: `TAKE_PHOTO`, whose reply carries the photo and the handle of an item that still carries the marker, then `KEEP` with that handle, which renames it. `take_photo` sends `KEEP` only while its caller is live (the token not fired); when the token fired while the reply was on its way, it sends `DELETE` instead and returns `Ok(None)`. A failed `KEEP` sends `DELETE` and returns its error. So an item is renamed only for a caller that takes the result, and every other path deletes it.
- `Camera::record_video(&self, options: VideoOptions, cancel) -> Result<Option<MediaHandle>, CaptureError>`: `VideoOptions` holds an optional duration limit (s) and size limit (bytes), passed as `EXTRA_DURATION_LIMIT` (an `int`, `MediaStore.java:885`) and `EXTRA_SIZE_LIMIT` (a `long`, `:880`). Both are requests to the camera app, which may ignore them; the docs of `VideoOptions` say so, and the reply carries no size (question 4). A video comes back as a handle only: no video byte crosses the channel. It goes through `KEEP` as a photo does.
- `Camera::delete(&self, handle) -> Result<(), CaptureError>`: removes the app's own item (Q44).
- `MediaHandle` holds the item's content URI as a wiped string; its `Debug` prints nothing of it. It has no public constructor: only the plugin's replies make one, so an app cannot hand the plugin a URI of its own choosing; it lives in the process and is not saved. It is the input of a later share, of lane E6's open and of the playback spec (section 15).
- `CaptureError` (`#[non_exhaustive]`): `TooLarge`, `Unreadable`, `NoCamera`, `PermissionDenied`, `Busy`, `Refused` (a handle the Kotlin half refused), `Unavailable`, `Closed`.

### 11.2 Kotlin half

1. One capture at a time; a second answers `BUSY`. **`NO_CAMERA`:** before anything is inserted, the plugin asks `packageManager.resolveActivity(intent, 0)`; a `null` answers `NO_CAMERA`. Under package visibility (API 30) that query sees a camera only when the plugin's manifest declares it, so `:plugin-camera`'s `AndroidManifest.xml` holds `<queries>` with two `<intent>` entries, `<action android:name="android.media.action.IMAGE_CAPTURE" />` and `<action android:name="android.media.action.VIDEO_CAPTURE" />`, merged into the app's manifest. Without this check the host turns an `ActivityNotFoundException` into a cancelled result (`HostActivity.kt:326-333`), which would answer "cancelled", not "no camera". Whether `resolveActivity` filters to the system camera the same way the launch does (P4 (e)) is unchecked; a phone with no system camera is E5-22's to find.
2. When the app's manifest declares `CAMERA` and the app does not hold it, the plugin asks for it first through `PluginHost.requestPermission`; the capture intent throws `SecurityException` in that state otherwise (`MediaStore.java:692-695`, `:807-810`). A refusal answers `PERMISSION_DENIED`.
3. On `framebind-camera` (its executor: one thread, a queue of one), the plugin inserts an item it owns into `MediaStore.Images` or `MediaStore.Video`, **published** (`IS_PENDING` 0), under the capture folder (`Pictures/<folder>/` or `Movies/<folder>/`), with a display name that carries a fixed marker stem (`framebind-capture-` and a random suffix). The folder is a fixed name, not the app's label: a label is localized, changes with the language, can hold `/` or characters MediaStore rewrites, and two apps can share one. Question 6 decides the name; the recommended form is a name the app passes to `CameraPlugin`'s constructor, `Captures` by default, checked at construction against `[A-Za-z0-9 _-]{1,64}` with no leading space or dot. A pending item is not used, because the camera app could not open it (section 1, item 1).
4. It starts `ACTION_IMAGE_CAPTURE` or `ACTION_VIDEO_CAPTURE` with `EXTRA_OUTPUT` set to the item and the same URI in `ClipData` (`MediaStore.java:683-687`), with `FLAG_GRANT_WRITE_URI_PERMISSION`, through `startForResult`. The intent names no package: for an app that targets API 30 or higher (the gallery targets 36, `android/gallery/build.gradle.kts:53`), only pre-installed system camera apps answer these actions ([Android 11 behaviour changes](https://developer.android.com/about/versions/11/behavior-changes-11), "Media intent actions require system default camera"). An app that names a third-party camera package explicitly is not served by this plugin.
5. **On a result**, every step on `framebind-camera`, with the marker still on the item until `KEEP`:
   1. The call is dead (Rust cancelled it, `PluginCall.isCancelled`, or the plugin detached): delete the item, answer nothing.
   2. The camera cancelled or failed: delete the item, answer `CANCELLED` (result 0).
   3. Revoke the grant: `revokeUriPermission(uri, write)` (`Context.java:7092-7112`). Whether it reaches a grant on a MediaProvider URI is unchecked, and it may throw `SecurityException`; that is caught and ignored, because the grant ends anyway when the camera activity finishes ([content-provider-basics](https://developer.android.com/guide/topics/providers/content-provider-basics), "Get access with temporary permissions").
   4. Query the item's size. A size of 0 deletes the item and answers `UNREADABLE`. For a photo, a size past `MAX_ENCODED_IMAGE_BYTES` deletes it and answers `TOO_LARGE`; otherwise the photo is read as the picker reads (`ContentResolver.openFileDescriptor` with a signal, the descriptor closed by the call's cancel or by the read deadline `MAX_CAPTURE_READ_MS`, 30,000, a read capped at the cap plus one byte). Any read failure deletes the item and answers `UNREADABLE` or `TOO_LARGE`.
   5. Reply with the handle (and the photo's bytes), the item still marked.
6. **`KEEP` and the claim deadline.** `KEEP` renames the item to its final name without the marker and answers; a failed rename deletes the item and answers `UNREADABLE`. A `DELETE` deletes it. An item replied but neither kept nor deleted within `MAX_UNCLAIMED_CAPTURE_MS` (60,000, armed with `PluginHost.schedule` at the reply) is deleted, which covers a reply Rust dropped because its caller's token fired. `onDetach` deletes every item still in flight or unclaimed. A Rust-side cancel while the camera is on screen cannot close the camera: `PluginHost` offers no `finishActivity`, so the camera stays until the user leaves it, and the result then finds the call dead (step 5.1) and deletes the item.
7. **The sweep** (question 3), once per process: a flag in the plugin class's companion object makes it run at the first attach in the process only, never again when the activity is recreated or a second activity attaches. It runs as the first task on `framebind-camera`, off the main thread; a capture's insert runs on the same one-thread executor after it, so the sweep never runs while a capture of this process is in flight. It deletes the items whose relative path is exactly the capture folder, whose display name starts with the marker stem, and whose `OWNER_PACKAGE_NAME` is the app's own package (in the query's selection, so an app that holds all-files access, whose deletes MediaProvider does not limit by owner, still deletes only its own items). An item outside that folder, without the marker or of another owner is never deleted. Nothing about a capture in flight is stored on disk. **A capture interrupted by process death is lost:** the system can end the app's process while the camera is in front, and the photo the user just took is then a marked item, which the next start's sweep deletes. Until the sweep a leftover is a published item in the shared library (section 13.4).
8. **`DELETE`'s check.** Kotlin checks every handle again before it deletes (guideline 38): scheme `content`, authority `media`, a path of the form `<volume>/images/media/<id>` or `<volume>/video/media/<id>` with a decimal id, and `OWNER_PACKAGE_NAME` the app's own package; anything else answers `REFUSED` without a delete. `KEEP` checks the same and that the item still carries the marker.
9. **Exceptions.** Every exception but a `VirtualMachineError` on the insert, query, open, read, rename and delete paths is caught and mapped to a fixed code; its message, which can quote the URI, is never rethrown, kept or put in a reply (rule 7, guideline 70). A path that caught one after the insert deletes the item first (a failing delete is caught too, and the sweep is the last resort).
10. Arrays zero-filled once handed on; nothing logged; no provider; no `build-logic` change. URIs live in Java `String`s, which cannot be wiped (section 13.7); the plugin keeps the in-flight item's URI in a field only until the item is kept or deleted.

What the platform does with an owner's insert, rename and delete without a prompt rests on the developer page's "you don't need storage-related permissions to access and modify media files that your app owns" ([media page](https://developer.android.com/training/data-storage/shared/media), "Access your own media files"); a delete with no prompt is unchecked on a phone and is E5-22 step 8's first check. After an uninstall and a reinstall the items belong to the old install ("App attribution of media files"), so `Camera::delete` of such an item fails `PermissionDenied`.

### 11.3 Wire

Four methods: `TAKE_PHOTO` (0), `RECORD_VIDEO` (1), `DELETE` (2), `KEEP` (3).

- `TAKE_PHOTO` request: `u8` version 1. Reply: `u8` version 1, `u8` result (0 cancelled, 1 taken), then for 1: `str` handle (a `content://media/` URI of at most `MAX_MEDIA_HANDLE_BYTES`, 1,024) and `bytes` photo of at most `MAX_ENCODED_IMAGE_BYTES`.
- `RECORD_VIDEO` request: `u8` version 1, option `u32` duration limit in s (the platform's extra is an `int`), option `u64` size limit in bytes (the platform's extra is a `long`; Kotlin refuses a value above `Long.MAX_VALUE`). Reply: `u8` version 1, `u8` result, then for 1: `str` handle.
- `DELETE` and `KEEP` requests: `u8` version 1, `str` handle. Reply: `u8` version 1.
- Error codes: `TOO_LARGE`, `UNREADABLE`, `NO_CAMERA`, `PERMISSION_DENIED`, `BUSY`, `CANCELLED`, `REFUSED`, with fixed messages that hold no URI.

The Rust decoder refuses, and wipes, a wrong version, an unknown result byte, a handle that is not UTF-8, longer than 1,024 bytes or not of scheme `content` and authority `media`, an over-length photo, an early end or a trailing byte. The fuzz target `camera_reply` reaches it; the vectors live in `plugins/camera/wire-vectors.txt`.

## 12. The platform decoders and asset readers

### 12.1 Android: `AImageDecoder`, linked directly

`framebind-android/src/image_decoder/` calls `ndk-sys`'s functions directly; task E5-1a builds with `--platform 30` and the `bitmap` feature, which links `libjnigraphics` (`ndk-sys` `lib.rs:51-53`). Every function used is API 30 (`imagedecoder.h`, `__INTRODUCED_IN(30)`); `AImageDecoder_resultToString` (API 31) is not used. One decode runs on the calling pool thread; a decoder object is used by one thread (`imagedecoder.h:163-164`):

1. `AImageDecoder_createFromBuffer` over the encoded bytes, which stay alive for the decoder's life (`:236-237`). Its result maps: `INCOMPLETE`, `ERROR` and `INVALID_INPUT` to `Malformed`, `UNSUPPORTED_FORMAT` to `Unsupported`, `INTERNAL_ERROR` to `Platform`, any other code to `Malformed`; on any of them no decoder exists to delete. `header` (section 5) is steps 1 and 2 only.
2. The header's width and height (EXIF-upright, section 1 item 2) checked against `MAX_SOURCE_SIDE_PX` and `MAX_SOURCE_PIXELS` before any allocation.
3. `getAlphaFlags` gives `opaque`.
4. `setAndroidBitmapFormat(RGBA_8888)`, then `setDataSpace(ADATASPACE_SRGB)` (142,671,872; `data_space.h:430`); premultiplied output stays the default, and a downscaled decode refuses unpremultiplied output anyway (`:300-320`). A setter that does not answer `SUCCESS` (`BAD_PARAMETER`, `INVALID_CONVERSION`) maps to `Platform`: our own arguments are fixed, so a refusal is the platform's.
5. The target from the ask, never above the source; `computeSampledSize` where it lands within a 64 px step; the byte cap checked on the sampled size and on `getMinimumStride × height`; scaled again, or refused `TooManyPixels`. `setTargetSize` answering `INVALID_SCALE` is retried once with `computeSampledSize`'s own answer for the nearest sample size, then maps to `Unsupported`; any other failure maps to `Platform`. A sampled size stands in for the target only when each of its sides is short of the target's side by less than 64 px and by at most an eighth of the target's side; otherwise the target is set, so a small picture is scaled rather than sampled.
6. A `Zeroizing` buffer of exactly stride × height; `decodeImage`. Any result but success wipes it and maps: `INCOMPLETE`, `ERROR` and `INVALID_INPUT` to `Malformed` (an incomplete decode leaves zeroed lines, `:648-650`, so it is refused); `UNSUPPORTED_FORMAT` to `Unsupported`; `INTERNAL_ERROR` to `Platform`; every other code to `Malformed`. The buffer is made only for a stride of exactly 4 bytes a pixel of the width: a stride whose rows pass the byte cap is refused `TooManyPixels`, and any other stride, padded rows included, is refused `Platform`.
7. `AImageDecoder_delete` on every path, through a drop guard.

The pure parts (the header checks, the size and step arithmetic, the result mapping) live in `image_decoder/plan.rs`, reached by the fuzz target `image_plan`.

### 12.2 Android: the asset reader

`RustBridge.nativeSetAssets(handle, assets)`, called once from `HostActivity.onCreate` on the main thread, hands the `AssetManager` to Rust. The JNI entry checks its input before anything else (guideline 38): the handle is a live host of the handle table, the object is not null and `IsInstanceOf` `android.content.res.AssetManager`, and the host holds no asset reader before this call; any failure is refused with a fixed log line and installs nothing. Rust then takes a JNI global reference (`asset_manager_jni.h:36-41`: the caller holds the Java object while the native pointer is used) and `AAssetManager_fromJava`.

**Lifetime against the pool.** `AndroidAssets: AssetReader` holds the native pointer and the global reference; the host keeps the one owner and gives the app's cache an `Arc` of it. At destroy, on the main thread, the host first removes the reader from the app (`App::set_asset_reader(None)`), closes the image pool, and waits for every read already inside `AAssetManager_open` or `AAsset_read` to return: an in-use count kept by a drop guard (guideline 54), each read bounded by the 32 MiB cap. Only then does it delete the global reference, on the main thread, which is attached to the JVM; a pool thread never deletes it.

**The read.** It opens the path with `AAssetManager_open` in `AASSET_MODE_STREAMING` (2), not `BUFFER`: a compressed entry opened in `BUFFER` mode can be inflated whole into a platform buffer before the length check, and that buffer is not wiped (unchecked in the platform source; `STREAMING` inflates in chunks as it is read). It checks `AAsset_getLength64` (the uncompressed length) against the cap before reading, reads capped into a `Zeroizing` buffer and closes through a drop guard, each `AAsset` on the one pool thread that opened it (section 1 item 3). The `AssetPath` rules already refuse a climbing path; `AAssetManager_open` resolves inside `assets/`.

### 12.3 Apple: ImageIO through hand-written bindings

`framebind-apple/src/image_decoder/` declares each ImageIO, Core Graphics and Core Foundation function, type and constant it uses as `extern "C"` in `bindings.rs`, each with its header, line and availability as task E5-0 P8 recorded them, with `#[link(kind = "framework")]` lines for ImageIO, Core Graphics and Core Foundation. No new crate (Q43). The types follow the headers: `CGFloat` is `f64`, `CGRect` 32 bytes, `CFIndex` an `isize`, `Boolean` a `u8`, `CGBitmapInfo` and `CGImageAlphaInfo` `u32`, `CGImageSourceStatus` `i32`.

The decode:

1. `CFDataCreateWithBytesNoCopy` with `kCFAllocatorNull` borrows the encoded bytes for the call. **Its duty:** the bytes must outlive every object that holds the `CFData`. The decode releases the image source and the thumbnail before it returns, and the `// SAFETY:` comment of the call names that order; a test reads `CFGetRetainCount` (`CFBase.h:787`) on the `CFData` after those releases and asserts 1, so no object of ImageIO still holds it when the bytes go.
2. `CGImageSourceCreateWithData`, then `CGImageSourceGetStatusAtIndex(source, 0)`: anything but `kCGImageStatusComplete` (0, `CGImageSource.h:59`) is refused, `kCGImageStatusUnexpectedEOF` (-5) and `kCGImageStatusIncomplete` (-1) as `Malformed`, `kCGImageStatusUnknownType` (-3) as `Unsupported`, the rest as `Malformed`. ImageIO otherwise returns a partial image for truncated data, which this check refuses.
3. `CGImageSourceCopyPropertiesAtIndex` for `kCGImagePropertyPixelWidth` and `PixelHeight`, checked against the caps before any pixel. `header` (section 5) is steps 1 to 3 only.
4. `CGImageSourceCreateThumbnailAtIndex` with `kCGImageSourceThumbnailMaxPixelSize` from the ask, `kCGImageSourceCreateThumbnailFromImageAlways` true, `kCGImageSourceCreateThumbnailWithTransform` true (EXIF orientation, `CGImageSource.h:212-222`) and `kCGImageSourceShouldCache` false.
5. **The thumbnail's real size is the one checked.** `CGImageGetWidth` and `CGImageGetHeight` of the thumbnail (not the header, not the ask) are checked against `MAX_IMAGE_SIDE_PX` and `MAX_DECODED_IMAGE_BYTES` before the bitmap buffer is allocated, and the buffer is sized from them; a thumbnail larger than the ask is refused `TooManyPixels`.
6. `CGImageGetAlphaInfo` gives `opaque` (`None`, `NoneSkipLast`, `NoneSkipFirst`).
7. A `CGBitmapContext` over a `Zeroizing` buffer: sRGB (`CGColorSpaceCreateWithName(kCGColorSpaceSRGB)`), 8 bits a component, `kCGImageAlphaPremultipliedLast` with the default byte order (`CGBitmapInfo` 1); the image drawn with `CGContextDrawImage`.
8. Every Core Foundation and Core Graphics object is released on every path by one owner type with a `Drop`.

**Autorelease pools.** The decode calls C functions only and makes no Objective-C message itself. Whether ImageIO autoreleases objects inside these C calls is unchecked; the public SDK declares no C function to push a pool (`objc_autoreleasePoolPush` is in no header of `MacOSX.sdk/usr/include`), so the pool threads run without one. E5-13b's test decodes 1,000 pictures on one thread and checks that the process's footprint (`task_info`'s `phys_footprint`) returns to within a set margin, which an autoreleased leak on a pool-less thread fails.

Each `unsafe` call has a `// SAFETY:` comment; rule 9's list gains the calls declared in `bindings.rs`. A test decodes a known 2 by 2 PNG byte for byte, which pins the declarations and the RGBA byte order together; a truncated PNG and a truncated JPEG are refused by step 2; an ignored test reads the SDK headers and finds each declared name with its recorded availability. ImageIO exists on the Mac, so the tests and the fuzz target `image_io` run there.

**The link line.** A static library's `#[link(kind = "framework")]` lines do not reach the gallery's executable, which `swiftc` links in `build-apple.sh` with Metal, QuartzCore, UIKit and Foundation only (`build-apple.sh:239`). So that line gains `-framework ImageIO -framework CoreGraphics`, with a `build-apple-test.sh` case that checks the call carries them (question 2, the plan's Q47; rule 4's yes, 2026-12-12).

### 12.4 Apple: the asset reader and the bundle step

`build-apple.sh` copies an app's asset folder (the gallery's `android/gallery/src/main/assets/`, or `--assets <dir>`) into the bundle as `assets/` (`Contents/Resources/assets/` for Catalyst, `assets/` at the bundle root for the iPhone and simulator routes), before the signature, so the files are sealed with the bundle. The copy refuses a symbolic link, a name outside the `AssetPath` rules, and two paths that differ only in case (APFS folds them into one file; section 5).

`AppleAssets: AssetReader` finds the bundle's resources folder once with `CFBundleGetMainBundle` (`CFBundle.h:53`), `CFBundleCopyResourcesDirectoryURL` (`:118`) and `CFURLGetFileSystemRepresentation` (`CFURL.h:118`), then `assets/`. It opens a path through `framebind-host`'s `MappedFile::open_in` with that folder as the one allowed folder: the path is checked as given and again with its links resolved, as fonts are. The length is checked against the cap before a capped read into a `Zeroizing` buffer. The Swift shell and `framebind_host.h` do not change.

### 12.5 The file reader (both hosts)

`framebind-host`'s `HostFiles: FileReader`, installed by both hosts, reads `from_file`'s path in one place:
1. `open` with `O_RDONLY | O_NONBLOCK | O_CLOEXEC | O_NOCTTY`, so opening a FIFO never blocks the pool thread.
2. `fstat` on the open descriptor: anything but a regular file (`S_ISREG`) is refused `Io`: a FIFO, a socket, a character or block device. `/proc` and `/sys` files report a regular type with a size of 0 or a size unrelated to their content, so a regular file whose `st_size` is 0 is refused too, and a path under `/proc/` or `/sys/` is refused before the open. As built (E5-12, the controller's ruling of 2026-12-20) a path with a `..` component is refused before the open too, and on the targets that keep the `fstat` check a file on the device of `/proc` or `/sys` (each device id read once with `std::fs::metadata` when the reader is made) is refused after it, which catches a symbolic link into either folder with no gap between check and open; a folder mounted below them with a device of its own (debugfs, a cgroup tree) is left to the size checks. On iOS targets (the iPhone and Mac Catalyst) the reader makes no `fstat` call: it is a required-reason API there, and `build-apple.sh ipa` and `sim` refuse a new caller of it. The size comes from a seek to the end, as for a mapped font: a FIFO or a socket fails the seek, a character device reads a size of 0 and is refused as empty, and a folder fails the read; a block device of some size, which only root can open there, is read up to the cap (the controller's ruling, 2026-12-20). Android, Linux and the native Mac keep the `fstat` check.
3. `st_size` checked against the cap before reading; the read is capped at the cap plus one byte (a file that grows past its `st_size` is caught) and goes into a `Zeroizing` buffer; the descriptor is closed through a drop guard.
4. The path itself is the app's choice: the reader reads any regular file the process can read. That is the app's trust decision, and the docs say so; the framework adds no folder rule for `from_file`.

As built (E5-12) every call is std's (`OpenOptions` with `custom_flags`, `File::metadata`, `Seek`, `Read`, `File`'s drop), so no `unsafe` is added and rule 9's list is unchanged.

## 13. Threat model

### 13.1 Assets and attackers

What E5 protects: the pixels and encoded bytes of every picture an app shows (every picture is user content, Q10: no secrecy flag), the keys that name them (paths, URLs, app keys, media URIs), and the app's process against hostile input.

Who can attack:

- **A hostile file** the app is given: a network reply, a file the user saved, a photo from the picker, a capture.
- **A hostile picker app**: on API 30 to 32 without the SDK extension, `ACTION_GET_CONTENT` lets any document provider answer.
- **A faulty or compromised camera app**: the pre-installed system camera that answers `ACTION_IMAGE_CAPTURE` or `ACTION_VIDEO_CAPTURE`. For an app that targets API 30 or higher no other app answers an intent with no package ([Android 11 behaviour changes](https://developer.android.com/about/versions/11/behavior-changes-11), "Media intent actions require system default camera"), so a third-party camera app reaches the plugin's item only on a phone whose maker pre-installed it.
- **Other apps on the phone** with media access (`READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO`, or the user's selected-photos grant) and backups of the shared library.
- **Someone with the unlocked phone**, or a memory read of the app's process after a lock.
- **A hostile asset**: assets ship inside the app's signed APK or bundle, so a hostile asset is a hostile build of the app itself; E5 only keeps a path from leaving the asset folder.

### 13.2 What each path touches

| Path | Reads | Crosses | Writes |
| --- | --- | --- | --- |
| Asset | the APK's `assets/` (Android), the bundle's `assets/` (Apple) | no process boundary | nothing |
| Bundled slice | the library's read-only data | nothing | nothing |
| File | a regular file at the path the app names, as the process can read it (section 12.5) | nothing | nothing |
| Memory, app pixels | the app's buffers | nothing | nothing |
| Network | the HTTPS plugin's allowed hosts | the JNI plugin channel (sensitive), the platform's TLS stack | nothing on disk (`useCaches = false`) |
| Picker | the picked item, through a read-only picker URI or a provider's URI | the picker app (system or a document provider), the JNI channel | nothing |
| Camera | the item the plugin inserted | the camera app (write grant), MediaProvider, the JNI channel | **one item in the user's shared library** |

Every path then shares the same chain: pool thread (decode), UI thread (the cache), the frame packet, the render thread, staging, the GPU texture.

### 13.3 What stays in memory, and for how long

| What | Where | From | Until |
| --- | --- | --- | --- |
| A path, URL, app key or media URI, the cache's copy | the cache entry | the entry's first draw | the entry drops (section 6.1: the last handle, eviction, a lock, the background move without the switch); wiped |
| The same, the app's copy | the app's `Image` handle, a `MediaHandle` | the app makes it | the app drops it (wiped). A lock does not drop it: it is the app's |
| The same, as a Java `String` (picker and camera URIs, the HTTPS URL in Kotlin) | the Java heap | the call | the garbage collector; never wiped (section 13.7) |
| Encoded bytes of an asset, file, network or picker read | a pool thread | the read | the decode's end (wiped); with the keep switch, kept wiped until a lock, memory pressure or the kept bound |
| Encoded bytes of `from_bytes`, pixels of `from_rgba` | the app's handle (`Arc`) | the app makes it | its last clone drops (wiped). A lock does not drop them: they are the app's |
| A bundled slice | the library image | process start | process end; never wiped |
| Decoded pixels | a `DecodedImage`, the cache, the frame packet | the decode | moved into a `Create`; wiped when the renderer has copied them to staging, or when the create is dropped or cancelled |
| Staging bytes of a create | the render thread's staging buffer | the upload | the slot's next use, a swapchain teardown, a purge or the backend's drop (D-SEC-08); at rest on screen the last upload stays in staging until then, and the buffer itself (up to 16 MiB a frame slot) stays allocated until a later small upload shrinks it (section 6.3) |
| The GPU texture or atlas region | GPU memory | the upload | eviction, a lock, the move to the background (default), a new surface, the drop; cleared before it is freed, except after a lost device |
| The picked or captured photo's bytes in Kotlin | a `ByteArray` | the read | zero-filled once handed to Rust (guideline 73); the bytes `ParcelFileDescriptor` reads pass through kernel and platform buffers this design does not control |
| The peak of a decode | pool thread | | 48 MiB per decode (32 MiB encoded, 16 MiB decoded), 96 MiB for two, plus the platform decoder's own buffers; the whole budget is section 6.3's table |

`ZeroOnFree` (D-SEC-09) zeroes every block the Rust allocator frees, so a Rust buffer this table misses is still zeroed on free; it does not reach memory the platform's C and Java code allocates.

### 13.4 What is on disk

- **A photo or video taken with the camera plugin is an item of the user's shared photo library.** It is visible to every app with media access on the phone and to backups of the shared library, and it stays until the user or the app deletes it (`Camera::delete`, Q44). The item is published from the moment it is inserted (question 1): while the camera app writes, an empty or half-written item with the marker name is briefly visible to apps with media access and to a backup taken in that time; after a crash it stays until the plugin's sweep at its next start deletes it, or until the user deletes it. An app that keeps secrets deletes its item with `Camera::delete` once it has the bytes or no longer needs the video.
- **The capture folder tells other apps the app is installed.** Items sit under `Pictures/<folder>/` and `Movies/<folder>/` (section 11.2, question 6). Every app with media access sees the folder while an item exists, and on API 30 to 33 it can read each item's `OWNER_PACKAGE_NAME` (from API 34 that column follows package visibility, `MediaStore.java:1954-1964`), which names the app whatever the folder is called. A neutral folder name hides the app from a look at the folder list, not from a query of the owner column.
- **A captured item can carry its location.** A camera app may write EXIF GPS into the photo, and an app with `ACCESS_MEDIA_LOCATION` reads it from the shared item.
- **Nothing else of E5 is on disk.** No cache file, no thumbnail file, no network cache (`useCaches = false`, and the HTTPS plugin refuses to run with a process-wide `ResponseCache`). The assets are part of the app's own package. The encrypted disk cache for network pictures is a follow-up spec (section 15).
- The camera app may keep its own copy of what it captured, and the system picker reads the user's own library; neither is E5's copy (section 13.6).

### 13.5 What is wiped, and when

| Wiped | When |
| --- | --- |
| Encoded bytes of a read | at the decode's end on the pool thread; on a refusal; on a cancel |
| Kept encoded bytes | on a lock always; on memory pressure; past their bound, the least recently drawn first |
| Decoded pixels | when moved into staging; on a refused or cancelled decode; on a dropped or cancelled create |
| Keys (paths, URLs, app keys, media URIs) | when the entry or handle drops |
| Staging | by D-SEC-08's rule, which the picture creates join |
| GPU textures and atlas regions | cleared before every free: eviction, release, purge, drop, an atlas repack's old atlas |
| Every entry | on a lock (`wipe_sensitive`, always) and on the move to the background (`release_pictures`, in all four cases of section 6.5); with `keep_pictures_in_background` the textures go and only bounded encoded bytes stay |
| Jobs and deliveries | on a lock and on the background move: waiting jobs dropped, running ones cancelled, late deliveries dropped, each buffer wiped |
| The Kotlin arrays (picker, camera, HTTPS) | zero-filled once handed to Rust |
| A refused reply (picker, camera, HTTPS) | wiped whole by the strict decoder |

### 13.6 What a hostile input can do

- **A hostile file** reaches the platform decoder (Skia under `AImageDecoder`, ImageIO). E5 bounds what it can make the framework do: a file past 32 MiB is refused before it is read whole; the header's sides are checked before any buffer is made; the output buffer is sized by the ask, not by the file, and checked against the stride; a truncated decode is refused; a decode runs on a pool thread, so a slow file never stalls the UI thread and cannot hold more than two threads; an animated file draws its first frame. What E5 cannot stop is a memory-safety bug inside the platform decoder: it runs in the app's process with the app's rights. The fuzz targets cover the Rust fronts (`image_plan`) and, on the Mac, ImageIO itself (`image_io`); Android's decoder is fuzzed by its own project, not here.
- **A decompression bomb** whose header claims little and whose data claims more: the platform decoder decodes into E5's buffer at the size E5 asked for, so the output cannot grow past it; the platform's own working memory during that decode is not bounded by E5, beyond the large-decode permit that keeps two large decodes from running at once (section 6.3).
- **A hostile file path** handed to `from_file` (a FIFO, a device, a `/proc` file) is refused by the host's reader before any read, and its non-blocking open cannot hang a pool thread (section 12.5).
- **A hostile picker app** (`ACTION_GET_CONTENT`, API 30 to 32 without the extension) can return any URI: one whose provider runs under the app's own uid is refused (a confused-deputy read of the app's own files), as is one whose authority does not resolve; a `file:` or other scheme is refused; more than one URI is refused; a huge or endless stream stops at the cap plus one byte; a stream that stalls is closed by the call's cancel or by the read deadline, so it holds the plugin's one thread for at most 30 s; an exception's message, which can quote the URI, never leaves the plugin; a non-image fails to decode. It sees nothing of the app's data: the intent carries only a MIME type.
- **A faulty or compromised system camera app** holds a write grant to one item for as long as its activity lives. It can write any bytes there (a non-image fails to decode; a photo past the cap is refused before it is read), write nothing (size 0 answers `UNREADABLE`), keep its own copy of the capture, or ignore `EXTRA_SIZE_LIMIT` and `EXTRA_DURATION_LIMIT`, which are requests to the camera app, not limits the platform enforces (unchecked), and so fill the user's storage with one video. It cannot reach other items: the grant names one URI. Whether the plugin's revoke ends the grant earlier than the activity's finish is unchecked (section 11.2). Whatever it writes, the item stays marked until a live Rust caller sends `KEEP` after the size and read checks; every failure path deletes it (section 11.2).
- **A hostile app** cannot steer `Camera::delete` or `KEEP` at another item: a `MediaHandle` comes only from the plugin's replies, and the Kotlin half checks every handle's form and owner again before it acts (section 11.2, step 8).
- **Other apps with media access** can read every captured item while it exists (section 13.4), and can watch the library for new items.
- **A hostile asset** can only be a hostile app build. `AssetPath` and, on Apple, the resolved-path check keep a path inside the asset folder.
- **A hostile network server** on an allowed host can send any reply the HTTPS plugin accepts: the body cap and the strict decoder bound it, and the bytes then meet the decoder as a hostile file.

### 13.7 What the framework cannot protect

- The shared library's copies of captured items, and the backups that copy them.
- The camera app's own copy, and the picker's and the camera app's own memory.
- The platform decoders' working buffers (Skia, ImageIO, Core Graphics) and the platform's file and network buffers: freed by their own allocators, not wiped. `ZeroOnFree` covers the Rust allocator only.
- The GPU driver's memory after a free, and textures freed after a lost device without their clear (D-SEC-11).
- A memory-safety bug in a platform decoder.
- The bytes a `from_bytes` or `from_rgba` handle keeps, which outlive a lock until the app drops them, and a bundled slice, which lives in the library image for the process's life.
- Items of an earlier install, which the app no longer owns and cannot delete without a user prompt.
- Screenshots and the app switcher's snapshot, which `FLAG_SECURE` governs, not E5.
- **What leaves the process or the app's control:**
  - HEIF and AVIF pictures can decode through the platform's media codecs, which may run in the media server process over binder rather than in the app (unchecked; E5-22 step 6 checks whether a HEIF decode opens a codec session in another process). Their bytes and pixels then sit in that process's buffers too.
  - Pages of the app's memory, decoded pictures among them, can be written to flash by the kernel's swap (zram is RAM, but some phones add flash-backed swap, such as Xiaomi's memory extension); pictures are not page-locked, as secret text buffers are, so their pixels can reach flash and stay there after the wipe.
  - Java `String`s of URLs and URIs (the HTTPS plugin's request, the picker's and camera's URIs inside `Uri`) cannot be wiped; they live until the garbage collector reuses their memory.
  - ImageIO parses metadata, EXIF GPS among it, into Core Foundation objects (`CGImageSourceCopyPropertiesAtIndex`' dictionary) that are released but not wiped.
  - A captured item's location (section 13.4) is readable by any app with `ACCESS_MEDIA_LOCATION` and media access.
- The 128 MiB peak of an atlas repack at its largest side (section 3.1), a known risk the maintainer chose to measure (question 5) rather than bound in this design.

## 14. Limits

Each is a named constant with its unit, a row in `docs/architecture.md` §14, and a test at its bound. The Kotlin twins carry the same names (guideline 90).

| Constant | Value | Crate | Bound of |
| --- | --- | --- | --- |
| `MAX_PICTURE_TEXTURES` | 128 | render | slots |
| `MAX_PICTURE_SIDE_PX` | 4,096 | render | a create's side |
| `MAX_PENDING_PICTURE_BYTES` | 32 MiB | render | creates waiting in the renderer |
| `PICTURE_ATLAS_INITIAL_PX`, `MAX_PICTURE_ATLAS_PX` | 1,024; 4,096 | render | the atlas stage's side |
| `MAX_ENCODED_IMAGE_BYTES` | 32 MiB | core (Kotlin twins in the two plugins) | an encoded file |
| `MAX_SOURCE_SIDE_PX`, `MAX_SOURCE_PIXELS` | 32,768; 108,000,000 | core | a header |
| `MAX_DECODED_IMAGE_BYTES`, `MAX_IMAGE_SIDE_PX`, `IMAGE_SIZE_STEP_PX` | 16 MiB; 4,096; 64 | core | a decode's output |
| `MAX_ASSET_PATH_BYTES` | 1,024 | core | an asset path |
| `MAX_FILE_PATH_BYTES` | 4,096 | core | a file path |
| `LARGE_DECODE_PIXELS` | 16,777,216 | core | a source that needs the large-decode permit |
| `MAX_IMAGE_ENTRIES` | 512 | core | cache entries of every state |
| `MAX_IMAGE_KEY_BYTES` | 8,192 | core | a loader key |
| `MAX_IMAGE_DECODE_THREADS` | 2 | core | the pool |
| `MAX_PENDING_IMAGES` | 64 | core | waiting entries |
| `MAX_IMAGE_CACHE_BYTES`, `MAX_IMAGES` | 32 MiB; 128 | core | the cache |
| `MAX_IMAGE_UPLOAD_BYTES` | 8 MiB | core | uploads a frame |
| `MAX_KEPT_ENCODED_BYTES` | 32 MiB | core | kept bytes with the switch |
| `MAX_PAINTER_IMAGES` | 64 | core | pictures a canvas paint |
| `MAX_ILLUSTRATION_LAYERS`, `MAX_ILLUSTRATION_MASK_PX` | 8; 512 | widgets | an illustration |
| `MAX_MEDIA_HANDLE_BYTES` | 1,024 | camera plugin | a media URI on the wire |
| `MAX_PICK_READ_MS` | 30,000 | picker plugin (Kotlin) | a pick's read |
| `MAX_CAPTURE_READ_MS` | 30,000 | camera plugin (Kotlin) | a photo's read |
| `MAX_UNCLAIMED_CAPTURE_MS` | 60,000 | camera plugin (Kotlin) | an item replied but neither kept nor deleted |
| `MAX_CAPTURE_FOLDER_BYTES` | 64 | camera plugin (Kotlin) | the capture folder's name |

## 15. Follow-up specs

Two follow-up specs, not designed here: **in-app video playback** (its input is the camera plugin's `MediaHandle`; Q22) and **an encrypted disk cache for network pictures** (on lane E7's Keystore work; Q17). E5-23 names both in `docs/roadmap.md` and `docs/status.md`.

## 16. Questions for the maintainer

Questions 1 to 5 were answered on 2026-12-12; each answer is marked in place, and sections 3, 11, 12 and 13 carry them. Question 6 comes from the security fix round of the same day and is open; section 11 follows its recommendation until it is answered.

1. **The camera's output item.** **Answered 2026-12-12: (a).** The library item is inserted already published, with a marker in its name; it is renamed on success, deleted on cancel, and leftovers are swept at the next start. The threat model states the brief exposure (section 13.4). The plan's pending item cannot be the camera's `EXTRA_OUTPUT`: MediaProvider lets only the owner open a pending item, grant or not (section 1, item 1). Keeping the pending item is not an option: an item inserted pending through `ContentResolver` is not the FUSE case, so every camera app's open of it fails.
   - (a) Insert the item published, with a marker in its display name; the camera writes it; on success rename it and read the photo; on cancel or failure delete it; at the next attach delete leftovers that carry the marker. Cost: while the camera writes, and after a crash until the next attach, an empty or partial item is visible to apps with media access. No build or provider change.
   - (b) Let the camera write into an app-private file through a `FileProvider`, then copy into a pending MediaStore item the plugin owns and publish it. The capture is never visible half-written; but it needs the Gradle plugin's provider exception, which D-SCOPE-29 rejected.
   - **Recommendation: (a).** It keeps D-SCOPE-29 whole, and its extra exposure (an empty or partial item during a capture) is of the same kind as the published item the maintainer accepted. On the provider's side, MediaProvider gives a caller with an outstanding URI grant access to a published item ("Outstanding grant means they get access", `MediaProvider.java:11291-11292` on `main`). Unchecked: that an owner which is not the provider can pass a write grant on its own item by intent flag, and that an owner's insert, rename and delete need no prompt. E5-22 step 8 checks both on the phone with the system camera; the first check of E5-18's build is a scratch capture on the phone, with the maintainer's word.
2. **The Apple link line (the plan's Q47; rule 4).** **Answered 2026-12-12: (a),** the link line, with rule 4's yes. ImageIO and Core Graphics do not reach the gallery's executable, which `swiftc` links (`build-apple.sh:239`).
   - (a) Add `-framework ImageIO -framework CoreGraphics` to that line, with a `build-apple-test.sh` case that checks the call carries them.
   - (b) A Swift file in the shell that imports ImageIO only to link it.
   - **Recommendation: (a)**: the need is visible in the build script and tested there; (b) hides a link need in code. It blocks only E5-13b's Catalyst check.
3. **The leftover sweep's reach.** **Answered 2026-12-12: (a).** The sweep matches the marker only in the plugin's own folder, with MediaProvider's ownership check as the limit; nothing is stored on disk. Under question 1 (a), the next attach deletes items of the app's own folders whose names carry the marker. An app that renames items itself, or a user who edits names, can make an item miss the sweep or match it.
   - (a) The sweep matches the marker stem only in the plugin's own subfolder (`Pictures/<app folder>/` and `Movies/<app folder>/`), and the owner check of MediaProvider limits it to the app's own items.
   - (b) The plugin keeps the URI of the capture in flight in the app's private storage and deletes exactly that item at the next attach. Cost: a URI on disk in the app's data, against "nothing else of E5 is on disk".
   - **Recommendation: (a)**: nothing more on disk, and only the app's own items in its own folder can match.
4. **Video size on disk.** **Answered 2026-12-12: (a), document only.** Camera apps may ignore the size and duration limits; the reply does not gain a size field. `EXTRA_SIZE_LIMIT` and `EXTRA_DURATION_LIMIT` are requests to the camera app; whether camera apps honour them is unchecked. An app that needs a hard limit has none today.
   - (a) Document it: the limits are requests, and `record_video` returns the handle whatever the size; the app learns nothing of the size.
   - (b) Add the item's size to the `RECORD_VIDEO` reply (a `u64`), so the app can refuse and delete a video past its own limit at once.
   - **Recommendation: (b)**: one field on the wire, no byte of video crosses the channel, and the app gets the fact it needs to enforce its own limit.
5. **The atlas stage's peak GPU memory.** **Answered 2026-12-12: (a), measure only,** in E5-22; no early release of off-screen entries before a repack. A repack at the atlas's largest side holds the old and the new 4,096 atlas until the old one's fence: 128 MiB, four times the cache's 32 MiB bound (section 3.1).
   - (a) Build the atlas stage as the plan states and let E5-22 step 1 measure its GPU memory against the texture form; the peak is one of the numbers the maintainer chooses from.
   - (b) At the largest side, a full atlas first releases the cache's entries not shown in the last two frames and repacks only when the shown ones still find no room, which makes the 128 MiB peak rarer but not impossible.
   - **Recommendation: (a) with (b)'s release first**: the stage exists to be measured, (b) is a few lines in the stage's own files, and E5-24 removes the stage whole if the texture form wins.
6. **The capture folder's name.** **Answered 2026-12-12: (a), a fixed neutral name the app passes to the plugin's constructor, `Captures` by default, checked against `[A-Za-z0-9 _-]{1,64}`.** Captured items need a folder under `Pictures/` and `Movies/` that the sweep can match (section 11.2). The app's label is not fit: it is localized, can hold `/`, and two apps can share it. A folder named for the app also tells every app with media access that the app is installed, which matters for a vault; but on API 30 to 33 any such app also reads each item's `OWNER_PACKAGE_NAME`, which names the app whatever the folder is called (section 13.4), so a neutral name hides the app only from a look at the folder list, and only while no item of the app is visible under it.
   - (a) A fixed name the app passes to `CameraPlugin`'s constructor, `Captures` by default, checked against `[A-Za-z0-9 _-]{1,64}` with no leading space or dot. A vault keeps the neutral default; an app that wants its own name sets it.
   - (b) A fixed name derived from the application id (its last segment), not localized. Every app gets its own folder with no setting, and every app is named by its folder.
   - (c) No subfolder: items go straight into `Pictures/` and `Movies/`, and the sweep matches the marker stem and `OWNER_PACKAGE_NAME` only. The most neutral; the items mix with the user's other photos in a gallery app's folder view, and an app that also writes there (or a user who names a file with the stem) relies on the owner check alone.
   - **Recommendation: (a)**: neutral by default with no build change, the app's choice when it wants its name, and the sweep keeps its folder check as a second limit beside the owner check. The docs state that the owner column names the app on API 30 to 33 whatever the folder.
