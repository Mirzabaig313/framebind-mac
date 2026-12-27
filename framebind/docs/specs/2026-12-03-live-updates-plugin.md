# A Live Updates plugin: live status in the phone's own island and status chip (design)

**Status:** approved with changes (the maintainer, 2026-12-03; §14 lists what was decided). Built: the plan's tasks 0 to 6 (the probe, the Rust crate, the Kotlin half, the gallery card and the docs; commits in [`../status.md`](../status.md)); open: tasks 7 to 10 (the Compose twin's page, the measure, the check on the phone, the review). The plan is [`../plans/2026-12-03-live-updates-plugin.md`](../plans/2026-12-03-live-updates-plugin.md). The open item is phone time (§14).

**Decision ids (the next free numbers on 2026-12-03; written in [`../decisions.md`](../decisions.md) with the same ids on 2026-12-05):** D-PLUGIN-16 (the plugin's shape: a platform `Notification.Builder` in the Kotlin half, no AndroidX, the promotion request through the extras key), D-SEC-19 (text handed to a notification leaves the app: the lock-screen modes and the fixed-string rule).

**Why.** The maintainer asked for it on 2026-12-03: many Android phones now draw an island or a status chip of their own (OnePlus Live Alerts, OPPO Fluid Cloud, vivo Atomic Island, Xiaomi HyperOS Hyper Island and Super Island, Honor Magic Capsule, Samsung Now Bar). The native-feel principle (pillar 3) is that the phone draws its own island and the app only feeds it data. Android 16's official way to feed it is a **Live Update**: an ongoing notification that asks to be *promoted*.

## 1. Research

Each claim is marked **checked** (read in the source named) or **inferred** (a deduction, or a source that is a snippet, a fan site or unofficial). Sources were read on 2026-12-03.

### 1.1 Android: progress-centric notifications and Live Updates

| # | Claim | Mark | Source |
| --- | --- | --- | --- |
| A1 | `Notification.ProgressStyle` is a notification style with a progress bar made of segments (a length and a colour each), points (a position and a colour each), a tracker icon, start and end icons, an indeterminate state and `setStyledByProgress`. The maximum progress is the sum of the segment lengths, 100 when there are none. It is API level 36. | checked | [ProgressStyle reference](https://developer.android.com/reference/android/app/Notification.ProgressStyle), [Android 16 progress-centric notifications](https://developer.android.com/about/versions/16/features/progress-centric-notifications) |
| A2 | The platform draws at most 10 segments (`MAX_PROGRESS_SEGMENT_LIMIT`; past it all segments are merged into one, in their common colour or the default colour) and at most 4 points (`MAX_PROGRESS_POINT_LIMIT`; the first 4 inside the bar are drawn). A point at position 0 or at the end is dropped, a segment of length 0 or less is dropped, and each case writes a warning to the system log. Strings in a notification are cut to 1,024 characters (`MAX_CHARSEQUENCE_LENGTH`). | checked (AOSP source, branch `android16-qpr2-release`; the public reference states no limit) | [Notification.java](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-qpr2-release/core/java/android/app/Notification.java) |
| A3 | A Live Update is a promoted notification. To be promoted it must: use the standard style, `BigTextStyle`, `CallStyle`, `ProgressStyle` or `MetricStyle`; request promotion; be ongoing (`FLAG_ONGOING_EVENT`); have a content title; have no custom `RemoteViews`; not be a group summary; not be colorized; and sit on a channel whose importance is above `IMPORTANCE_MIN`. The app declares `android.permission.POST_PROMOTED_NOTIFICATIONS`. OEMs may add criteria of their own. | checked | [Live Updates guide](https://developer.android.com/develop/ui/views/notifications/live-update); the same rules in `Notification.hasPromotableCharacteristics()` and `NotificationManagerService.isPromotable` in AOSP |
| A4 | Promoted notifications show expanded and uncollapsible at the top of the shade, on the lock screen, and as a chip in the status bar; the system also has an always-on-display form (`ShowPromotedNotificationOnAOD`, AOSP SystemUI). | checked (guide; AOSP SystemUI folder `statusbar/notification/promoted`) | [Live Updates guide](https://developer.android.com/develop/ui/views/notifications/live-update) |
| A5 | The chip always shows the small icon and optionally text: `setShortCriticalText` first, else the time from `when` (a countdown when `when` is at least 2 minutes ahead, or a chronometer through `setUsesChronometer` and `setChronometerCountDown`). The chip is at most 96 dp wide; text shows whole under 7 characters, partly when more than half fits, and not at all otherwise. | checked | [Live Updates guide](https://developer.android.com/develop/ui/views/notifications/live-update), "Status Chips" |
| A6 | Google's use rules: ongoing, user-started and time-sensitive activities (navigation, calls, rideshare, food delivery); not ads, chat messages, alerts or quick access to app features. Do not repost a Live Update the user dismissed; `setDeleteIntent` tells the app of a dismissal. Users can demote a Live Update to a plain notification. | checked | [Live Updates guide](https://developer.android.com/develop/ui/views/notifications/live-update) |
| A7 | `POST_PROMOTED_NOTIFICATIONS` has protection level `normal|appop`: granted at install, and the user can turn it off per app (an app op). It is needed in addition to `POST_NOTIFICATIONS`. | checked (AOSP `core/res/AndroidManifest.xml`, `android16-qpr2-release`) | [AndroidManifest.xml](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-qpr2-release/core/res/AndroidManifest.xml) |
| A8 | `Notification.Builder.setRequestPromotedOngoing(boolean)` and `Notification.EXTRA_REQUEST_PROMOTED_ONGOING` (value `"android.requestPromotedOngoing"`) are "added in version 36.1". `setRequestPromotedOngoing` only puts that boolean into the extras (AOSP). | checked | [Notification.Builder reference](https://developer.android.com/reference/android/app/Notification.Builder), [Notification reference](https://developer.android.com/reference/android/app/Notification), AOSP `Notification.java` line 5650 |
| A9 | Version 36.1 is Android 16 QPR2, released 2025-12-02, the first release with a minor SDK level (`Build.VERSION.SDK_INT_FULL`, `VERSION_CODES_FULL`). | checked | [Android 16 QPR2 is released](https://android-developers.googleblog.com/2025/12/android-16-qpr2-is-released.html) |
| A10 | The chip and promotion first reached Pixel phones with Android 16 QPR1 (September 2025); stable Android 16 (36.0) did not show them. The maintainer's Poco, on SDK 36.0 (HyperOS 3.0), promotes them and shows them in its island (the probe, 2026-12-03), so a 36.0 build from a phone maker can. The stock 36.0 source does not: its `hasPromotableCharacteristics()` promotes only an ongoing call or a colorized notification, and it has no extras key (`Notification.java` lines 3297 to 3306 of the installed SDK 36 sources, plan task 1, 2026-12-04). | inferred for the Pixel dates (search snippets of Android Authority articles whose pages refused the fetch; 9to5Google's QPR1 article names only call chips) | [Android Authority, QPR1 Live Updates](https://www.androidauthority.com/android-16-qpr1-live-updates-3573399), [9to5Google, QPR1](https://9to5google.com/2025/09/03/android-16-qpr1-pixel/) |
| A11 | `setShortCriticalText`, `NotificationManager.canPostPromotedNotifications()` and `Settings.ACTION_APP_NOTIFICATION_PROMOTION_SETTINGS` (input `EXTRA_APP_PACKAGE`; a matching activity may not exist) are API level 36. The Live Updates guide names the settings action `ACTION_MANAGE_APP_PROMOTED_NOTIFICATIONS`, which the `Settings` reference does not list: the guide and the reference disagree. | checked | [NotificationManager](https://developer.android.com/reference/android/app/NotificationManager), [Settings](https://developer.android.com/reference/android/provider/Settings) |
| A12 | The SDK installed here (`platforms/android-36/android.jar`) has `ProgressStyle`, `setShortCriticalText`, `FLAG_PROMOTED_ONGOING`, `hasPromotableCharacteristics`, `canPostPromotedNotifications`, `ACTION_APP_NOTIFICATION_PROMOTION_SETTINGS`, `setTimeoutAfter`, `setLocalOnly` and `SDK_INT_FULL`, and lacks `setRequestPromotedOngoing` and `EXTRA_REQUEST_PROMOTED_ONGOING`; `platforms/android-37.0/android.jar` has both. | checked (`javap` on both jars) | local SDK |
| A13 | The system server sets `FLAG_PROMOTED_ONGOING` on the posted copy when the notification is promotable, the channel is above `IMPORTANCE_MIN` and the permission check passes; the app's own `Notification` object never carries it. | checked (AOSP `NotificationManagerService.fixNotificationWithChannel`) | [NotificationManagerService.java](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-qpr2-release/services/core/java/com/android/server/notification/NotificationManagerService.java) |
| A14 | The system sheds an update to a posted notification when the app's enqueue rate is over `DEFAULT_MAX_NOTIFICATION_ENQUEUE_RATE`, 5 per second per package (a global setting can change it). An update that changes the progress state (completion included) passes; the dropped update is silent to the app. A package keeps at most 50 posted notifications (`MAX_PACKAGE_NOTIFICATIONS`). | checked (AOSP NMS lines 473 to 474 and 9523 to 9560) | as A13 |
| A15 | SystemUI uses the private (full) version on the lock screen when the redaction type is `REDACTION_TYPE_NONE`, that is, unless the user turned on hiding sensitive content; only when it redacts does it show the app's `publicVersion` (its title, text, sub-text and short critical text) or, without one, a default public version that keeps only the icon, app name, time and colours. Progress is not part of either public form. | checked (AOSP SystemUI `PromotedNotificationContentExtractor.kt` lines 124 to 205, the choice at 134 to 136) | [PromotedNotificationContentExtractor.kt](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/android16-qpr2-release/packages/SystemUI/src/com/android/systemui/statusbar/notification/promoted/PromotedNotificationContentExtractor.kt) |
| A16 | `VISIBILITY_SECRET` reveals no part of the notification on a secure lock screen or while the screen is shared; `VISIBILITY_PRIVATE` shows it but hides private content on secure lock screens. | checked | [Notification reference](https://developer.android.com/reference/android/app/Notification) |
| A17 | Live Updates are bridged to some connected Wear OS devices. | checked | [Live Updates guide](https://developer.android.com/develop/ui/views/notifications/live-update), "Wear OS" |
| A18 | AndroidX `androidx.core:core` 1.17.0 (stable 2025-08-13) adds `NotificationCompat.ProgressStyle` and `NotificationCompat.Builder.setRequestPromotedOngoing()`; below API 36 its `ProgressStyle` falls back to the default style. 1.18.0 (2026-03-11) raises its own `compileSdk` to 36.1; 1.19.0 adds `MetricStyle` support; 1.19.1 is the latest stable. | checked | [androidx.core releases](https://developer.android.com/jetpack/androidx/releases/core), [NotificationCompat.ProgressStyle](https://developer.android.com/reference/androidx/core/app/NotificationCompat.ProgressStyle) |
| A19 | Android 17 (API 37) adds `Notification.MetricStyle` (up to three metrics; `setCriticalMetric` feeds the chip) and a semantic colour API for Live Updates. | checked for the style and its place in the promotion list (guide); the details are inferred (search summary, Android Authority preview) | [Metric style guide](https://developer.android.com/develop/ui/views/notifications/metric-style) |
| A20 | Promotion depends on two system flags. With `android.app.Flags.apiRichOngoing()` off, the system server sets `FLAG_PROMOTED_ONGOING` on nothing (`fixNotificationWithChannel`, NMS line 9246). With `uiRichOngoing()` off, `hasPromotableCharacteristics()` follows the older rule, under which a notification other than an ongoing call is promotable only when it is colorized (`Notification.java` lines 3429 to 3447). A QPR2 build can ship with either flag off. On the Poco a notification that is not colorized was promoted and `hasPromotableCharacteristics()` returned true (the probe), so its build behaves as with both flags on. The installed SDK 36.0 sources have the older rule only (`Notification.java` lines 3297 to 3306) and no `EXTRA_REQUEST_PROMOTED_ONGOING`: a phone on stock 36.0 rules promotes nothing this plugin posts. | checked (AOSP source; the SDK 36.0 sources, plan task 1, 2026-12-04; the Poco's behaviour, the probe); that a shipped build has a flag off is inferred | as A2 and A13 |
| A21 | Without a foreground service, Android's cached-apps freezer and the OEM background limits freeze or kill an app's process a short time after the user leaves it. On the Poco (the probe): no stop within 97 s after Home or 65 s with another app on top; longer times and memory pressure not measured. | inferred in general; on the Poco measured for 65 to 97 s (the probe), §11.3 item 6 measures longer | |

### 1.2 The phone makers' islands

One table per brand, one mark per row. "Checked (agent)" means a research agent read the source on 2026-12-03 and the author did not read it again; "checked" alone means the author read it.

**Xiaomi, HyperOS Hyper Island / Super Island** (the maintainer's Poco X8 Pro runs HyperOS 3 on Android 16)

| Question | Answer | Mark | Source |
| --- | --- | --- | --- |
| Shows third-party Live Updates? | HyperOS 3.1 does, with no Xiaomi-specific code. | inferred (fan site and press) | [XimiTime, 2026-01-30](https://ximitime.com/xiaomi-hyperos-3-1-makes-hyperisland-smarter-all-new-features-revealed-86929/), [Gizmochina](https://www.gizmochina.com/2026/01/30/xiaomi-hyperos-3-1-update-new-features-smarter-ui-eligible-device-list/9/) |
| HyperOS 3.0 global ROMs (Poco)? | Yes on the maintainer's Poco X8 Pro (HyperOS OS3.0.306.0.WPJINXM, Android 16, SDK 36.0, patch 2026-10-01): a `ProgressStyle` notification with the extras key `android.requestPromotedOngoing`, not colorized, got `FLAG_PROMOTED_ONGOING`, and the Super Island showed its icon and its chip text "40%". Xiaomi's global page says the island works on "select devices and apps". | checked (the probe, plan task 0, 2026-12-03); the page | [mi.com HyperOS](https://www.mi.com/global/hyperos) |
| Vendor API | Focus notifications (焦点通知): a JSON string in `Notification.extras` under `miui.focus.param`, pictures in a `miui.focus.pics` bundle, actions in `miui.focus.actions`; the Super Island reads the same data. | checked (agent) | [Alibaba EMAS guide](https://help.aliyun.com/zh/document_detail/3037956.html) |
| Partnership or allow-list | Yes: an email to Xiaomi's push team with the app, package and app id, channel id, company entity, a contact, the scenario (when it shows, what, how often it refreshes), screenshots and mock-ups; Xiaomi turns the permission on after review; it lapses on 31 December and is reapplied for two weeks before; no ads. | checked | [dev.mi.com, focus notification permission](https://dev.mi.com/xiaomihyperos/documentation/detail?pId=2146) |
| What an app calls | The standard promoted notification; the focus extras only after approval. | checked on the Poco for the standard form (the probe) | the rows above |

**Samsung, Now Bar and Live Notifications (One UI 8)**

| Question | Answer | Mark | Source |
| --- | --- | --- | --- |
| Shows third-party Live Updates? | One UI 8 firmware shows "all apps using Android 16's Live Updates" in the Now Bar, the lock screen and the status bar (a report from leaked firmware). | checked | [SamMobile, One UI 8 and Live Updates](https://www.sammobile.com/news/one-ui-8-now-bar-integrates-android-16-live-updates/) |
| In practice | A One UI 8 beta had a developer option "Live notifications for all apps". | checked (agent) | [Android Headlines](https://www.androidheadlines.com/?p=1224893) |
| In practice | Zomato became the first third-party app in the Now Bar on 2025-10-30; before, only Google's and Samsung's apps. | checked (agent) | [SamMobile, Zomato](https://www.sammobile.com/news/one-ui-8-now-bar-support-food-delivery-app/) |
| Vendor API | None published. | inferred (none found) | |
| Partnership or allow-list | Unknown; the developer option and the slow list of apps suggest a default allow-list. | inferred | |
| What an app calls | The standard promoted notification. | inferred | |

**OnePlus, Live Alerts (OxygenOS 16)**

| Question | Answer | Mark | Source |
| --- | --- | --- | --- |
| Shows third-party Live Updates? | Yes, when the user turns on "Show Live Updates on Live Alerts" for the app; on OxygenOS 15 only OnePlus's apps and partners. | inferred (a search snippet; the page refused the fetch) | [Android Authority, OxygenOS 16](https://www.androidauthority.com/oxygenos-16-features-3607625/) |
| Vendor API, partnership | None found for Live Updates. | inferred | |
| What an app calls | The standard promoted notification. | inferred | |

**OPPO, Fluid Cloud (ColorOS 15 and 16)**

| Question | Answer | Mark | Source |
| --- | --- | --- | --- |
| Shows third-party Live Updates? | No source says ColorOS maps them into Fluid Cloud. | unknown | |
| Vendor API | Local updates through OPPO's "intent sharing" content provider (`actionStatus` 0, 1, 2: create, update, end), remote ones through OPPO push, five templates (ride, delivery, pick-up, scores, navigation); ColorOS 15 or later. | checked (agent) | [Alibaba EMAS guide](https://help.aliyun.com/zh/document_detail/2997310.html) |
| Partnership | Yes: contact OPPO and receive a `client_id` and `client_secret`. | checked (agent) | the same guide |

**vivo, Atomic Island / Origin Island (OriginOS 5 and 6)**

| Question | Answer | Mark | Source |
| --- | --- | --- | --- |
| Shows third-party Live Updates? | Global OriginOS 6 is reported to show them (Google Maps directions). | inferred (press snippets) | [91mobiles](https://www.91mobiles.com/hub/vivo-announces-android-16-based-originos-6-globally/) |
| Vendor API | "Atomic notifications": a notification extra `notification.superx.operation` (0, 1, 2), or vivo push; in public beta. | checked (agent) | [Alibaba EMAS guide](https://help.aliyun.com/zh/document_detail/3030718.html) |
| Partnership | Yes: email vivo for access. | checked (agent) | the same guide |

**Honor, Magic Capsule (MagicOS 9 and 10)**

| Question | Answer | Mark | Source |
| --- | --- | --- | --- |
| Shows third-party Live Updates? | No source found either way. | unknown | |
| Vendor API, partnership | None public; the integrations are named partners (Amap, Tencent Maps, Didi, Meituan); Honor announced "standardised, low-cost access" at its 2026 developer conference. | inferred (press snippets) | [ifeng](https://i.ifeng.com/c/8wUOYfslMLc), [Dataconomy](https://dataconomy.com/2026/03/31/honor-updates-magic-capsule-with-smoother-animations-and-ai-prompts/) |

What follows from the tables: the Android 16 Live Update is the one interface that reaches Pixel, Samsung (with an allow-list question), OnePlus and, by the reports, HyperOS 3.1 and global OriginOS 6. Every vendor API found needs an approval or a contract (§9). Whether the maintainer's Poco shows a third-party Live Update in its island is not known from any source; the probe (plan task 0) and the device check of §11.3 answer it.

## 2. Goals, non-goals and the scope of v1

Goals:

- An app built on Framebind starts, updates and ends a live status (an upload, a sync, a timer, a delivery-like journey with segments and points) from Rust, and Android draws it: the shade, the lock screen, the status chip, and every OEM island that shows Android 16 Live Updates.
- One API on every Android version the framework supports (minSdk 30): a promoted `ProgressStyle` notification where Android promotes it, a plain ongoing progress notification where it does not. **On a build without the 36.1 behaviour (stock 36.0 rules, A20) the plugin posts the plain ongoing progress notification with no chip; it sets no colour to force promotion** (decided 2026-12-04, the maintainer's side).
- Nothing of a live update reaches the lock screen by default, and app text reaches it only where the app writes so in code; nothing is logged (rules 7, 8, 38; root `CLAUDE.md` §7).
- Bounded: a fixed number of live updates, at most one update per second per live update, and the last state always lands (guideline 36).
- A refused permission, a user who turned promotion off, a phone that does not promote, and a phone with no island are answers, never crashes.

**The scope of v1 (the maintainer, 2026-12-03): updates while the app is open, plus countdowns.** A countdown is drawn by the system (a chronometer in the card and the chip) and keeps running when the app is in the background. Progress is not: v1 has no foreground service, and without one Android's cached-apps freezer and the OEM background limits freeze or kill the app's process a short time after the user leaves it (A21). Its updates then stop, and the notification shows its last state until its timeout removes it (§7; `DEFAULT_STALE_AFTER_MS` is 120 s for that reason). On the Poco the probe (plan task 0, 2026-12-03) saw no stop: a process that posted an update every second kept doing so for 97 s after Home (process state 15, the last app) and for 65 s with Settings opened on top (process state 16, cached), the notification and the island following each update. That is one phone for about a minute, not a guarantee; the device check measures longer (§11.3, item 6).

Non-goals:

- **Vendor APIs** (Xiaomi focus notifications, OPPO Fluid Cloud, vivo atomic notifications, Honor, Samsung): §9.
- **Progress while the app is in the background or closed.** It needs a foreground service (with its type and its Play policy) or Rust without a UI (roadmap R-CORE-19 and R-CORE-32, the headless entry point); a later version.
- **Knowing which live update the user tapped.** A tap opens the app; routing a tap to a screen needs the new-intent hook of roadmap R-CORE-19 (parity row M23).
- **Actions on the notification** (buttons such as "Cancel upload"). They need a `PendingIntent` back into Rust while the app runs, which is the same hook.
- **Custom icons** (the tracker, start and end icons, a large icon). Rust cannot name an Android resource safely; v1 has the small icon only (§6.4).
- **`MetricStyle`** (Android 17). The test phone runs Android 16 (A19).
- **iOS Live Activities.** No iOS host exists; ActivityKit needs a widget extension written in Swift. Rule 17's iOS twin is recorded as absent (§12).
- **Push-started Live Updates** (roadmap R-OFF-21).

## 3. The plugin's shape

### 3.1 Options

| Option | Shape | Verdict |
| --- | --- | --- |
| A. A Rust crate on a `Channel` plus a Kotlin half that builds a platform `Notification` | as the demo plugin | **Chosen.** Notifications exist in Java only, so D-PLUGIN-15 puts them in a Kotlin half; the logic (validation, pacing, ids, state) is in Rust (D-ANDROID-01). |
| B. Straight from Rust over JNI | Rust calls `NotificationManager` through JNI | Rejected: D-PLUGIN-15 sends a Java-only capability through a Kotlin half; JNI calls from a plugin crate would also break `#![forbid(unsafe_code)]` and guideline 22 (a plugin crate uses core only). |
| C. A general notifications plugin (roadmap R-OFF-3, "local notifications") with Live Updates as one mode | one crate for every notification | Rejected for v1: R-OFF-3 is planned after Android v1 and holds scheduling, channels and taps this feature does not need. The channel, permission and lock-screen code of this plugin is written so R-OFF-3 can absorb it (§13, R9). |

### 3.2 Names (decided, 2026-12-03)

| What | Name |
| --- | --- |
| Rust crate | `framebind-plugin-live-update` (`framebind_plugin_live_update`), folder `plugins/live-update/rust` |
| Channel | `framebind.live_update` (the `framebind.` prefix: a framework crate, rule 10) |
| Gradle module | `:plugin-live-update`, folder `plugins/live-update/android` |
| Kotlin package and class | `dev.framebind.plugin.liveupdate.LiveUpdatePlugin` |
| Notification channel id | `framebind.live_update` |
| Shared wire vectors | `plugins/live-update/wire-vectors.txt` (§10) |

Rejected crate names: `-ongoing` (Android's internal term), `-island` (one OEM's word), `-status-chip` (one surface of several). No name holds `memento` (rule 10).

## 4. The Rust API

### 4.1 Shape

```rust
use framebind_plugin_live_update::{self as live, LiveContent, Progress};

// Start: validates `content`, takes one of MAX_LIVE_UPDATES slots and sends it.
let upload = live::start(LiveContent {
    title: "Uploading 3 files".into(),
    chip_text: Some("40%".into()),
    progress: Progress::Determinate { value: 40, max: 100 },
    ..LiveContent::default()
})?;

upload.update(LiveContent { .. })?;   // coalesced and paced (§4.4)
let now: live::LiveState = upload.state(); // a tracked read
upload.end();                          // or drop it: dropping ends it
live::end_all();                       // on lock and sign-out
```

The public items, all in the plugin crate (no new name in `framebind-core`):

| Item | Signature | Notes |
| --- | --- | --- |
| `CHANNEL` | `pub const CHANNEL: Channel` | sensitive, `max_message` `MAX_MESSAGE_BYTES` |
| `start` | `fn start(content: LiveContent) -> Result<LiveUpdate, LiveUpdateError>` | UI thread, inside the runtime (`# Panics` outside it, as `Channel::call`). Refuses bad content at once; `LiveUpdateError::TooManyLiveUpdates` when `MAX_LIVE_UPDATES` are live. `#[must_use]`: a handle dropped at once ends at once. |
| `LiveUpdate::update` | `fn update(&self, content: LiveContent) -> Result<(), LiveUpdateError>` | Validates, then puts the content in this update's one waiting slot (§4.4). After `LiveState::Removed`, `Refused(_)` or `Ended` it is `Err(LiveUpdateError::Ended)`. |
| `LiveUpdate::end` | `fn end(self)` | The same as dropping the handle (below). |
| `Drop for LiveUpdate` | | Ends the live update through the plugin's own `UiSender` (§4.2); never calls into the runtime. |
| `LiveUpdate::state` | `fn state(&self) -> LiveState` | A tracked read of a signal the handle owns: read inside a memo, an effect or a binding, it re-runs on change. No writable `Signal` is handed out. |
| `end_all` | `fn end_all()` | Ends every live update of this app; for lock, sign-out and session end (root `CLAUDE.md` §9). |
| `access` | `fn access(on_reply: impl FnOnce(Result<Access, PluginError>) + 'static) -> CallHandle` | Whether notifications are allowed, whether promotion is allowed, the platform level. |
| `request_notifications` | `fn request_notifications(on_reply: impl FnOnce(Result<Access, PluginError>) + 'static) -> CallHandle` | Asks for `POST_NOTIFICATIONS` (API 33 and later; below it the answer is the current state). A refusal is `Access { notifications: false, .. }`. |
| `open_promotion_settings` | `fn open_promotion_settings(on_reply: impl FnOnce(Result<bool, PluginError>) + 'static) -> CallHandle` | Opens the system page where the user allows Live Updates for the app; `false` when the phone has no such page. Call it only from a user's tap. |
| `set_channel_name` | `fn set_channel_name(name: &str) -> Result<(), ContentError>` | The name the user sees in the app's notification settings, in the app's language; without it the Kotlin half uses the app's label. |

The types: `LiveUpdate` (the handle), `LiveContent` (a field bag with public fields and `Default`, built with `..LiveContent::default()`: rule 14, D-API-01), `Progress`, `Segment`, `Point`, `LockScreen`, `LiveState`, `Promotion`, `Refusal`, `Access` (a struct with public fields), `LiveUpdateError`, `ContentError`, `Field`. Every enum is `#[non_exhaustive]` (guideline 40). The crate is not one of the six with a public-API list (rule 12); its review checks the names by hand against rule 39.

**`Access` (decided 2026-12-04, the maintainer).** `Access { notifications: bool, promotion: PromotionAccess, platform_level: u32 }`, `#[non_exhaustive]`, made only by the plugin. `PromotionAccess` is a new public enum, `#[non_exhaustive]`: `Allowed`, `NotAllowed`, `Unsupported` (wire bytes 0, 1, 2). `Promotion` stays the type of a live update's own state (`Promoted`, `Requested`, `NotAllowed`, `Unsupported`). The wire key `sdk` is `platform_level`, so the Kotlin twin carries the same name (rule 90).

`LiveContent`:

| Field | Type | Default | Android |
| --- | --- | --- | --- |
| `title` | `String` | empty (refused: the title is required, A3) | `setContentTitle` |
| `text` | `Option<String>` | `None` | `setContentText` |
| `chip_text` | `Option<String>` | `None` | `setShortCriticalText` (API 36 and later; dropped below) |
| `progress` | `Progress` | `Progress::None` | `ProgressStyle` (36 and later) or `setProgress` (30 to 35) |
| `countdown_ms` | `Option<u32>` | `None` | a duration from now (rule 86): the Kotlin half adds its own clock and calls `setWhen`, `setUsesChronometer(true)` and `setChronometerCountDown(true)`, a timer in the chip and the card (A5). An update sends the time left again; the timer may move by up to the pacing interval (§4.4). |
| `lock_screen` | `LockScreen` | `LockScreen::Hidden` | §6.1 |
| `stale_after_ms` | `u32` | `DEFAULT_STALE_AFTER_MS` (120,000) | `setTimeoutAfter`, set again on every show (§7) |

`Progress` is `None`, `Indeterminate`, `Determinate { value: u32, max: u32 }` or `Journey { value: u32, segments: Vec<Segment>, points: Vec<Point> }`, with `Segment { length: u32, color: Rgba }` and `Point { position: u32, color: Rgba }` (`framebind_core::Rgba`). A journey's maximum is the sum of its segment lengths (A1). Below API 36 a journey is drawn as `setProgress(sum, value, false)`.

Errors: `LiveUpdateError` is `Content(ContentError)`, `TooManyLiveUpdates` or `Ended`; `ContentError` is `EmptyTitle`, `TooLong(Field)`, `TooManyItems(Field)` (segments, points), `OutOfRange(Field)` or `BadCharacter(Field)`; `Field` names `Title`, `Text`, `ChipText`, `PublicTitle`, `ChannelName`, `Progress`, `Segments`, `Points`, `Countdown`, `StaleAfter`. Each has a `Display` that is a fixed sentence naming the field, never the text (guideline 43), and implements `std::error::Error`.

### 4.2 The handle

| Option | Verdict |
| --- | --- |
| A. **A handle that ends the live update when dropped, with a tracked state getter** | **Chosen.** A screen or task that forgets to end it cannot leave "Uploading 40%" behind; the state reads reactively like every other value in a Framebind screen. |
| B. Free functions on a numeric id the app chooses | Rejected: the app must keep ids unique and remember to end each; an id from app code is one more input to check. |
| C. A handle that lives as long as the scope that started it | Rejected: an upload outlives the screen that started it. |

**Where the state lives, and a drop that never calls the runtime.** The plugin's state (the slots, the waiting contents, the calls in flight) is kept in `app_local` under a private key type (rule 92), reached only by `start`, `end_all` and the plugin's own callbacks, which all run inside the runtime. On the first `start` the plugin makes a root scope with `create_root_scope()`, owned by nothing, so it outlives the screen that started it (`create_scope(None)` would make a child of the current owner, which ends with the screen: `reactive/scope/tests.rs` line 152). Inside that scope it makes a `ui_channel` whose receiver ends a live update by id; each handle keeps a clone of its `UiSender<u32>`, its id and its state signal. `Drop for LiveUpdate` only calls `UiSender::send(id)`, which needs no runtime and panics only when the host's wake hook panics (a broken host; `ui_channel.rs`). The receiver runs at the next delivery, on the UI thread inside the runtime: it wipes the waiting content and sends the end. When the send fails (`Closed`: the app is gone; `Full`: the app's queue is full), nothing is sent from Rust: the Kotlin half's `onDetach` cancels every live update it posted, and the notification's timeout removes it in any case (§7). So the drop needs no public name that `framebind-core` lacks: `try_with_runtime_of` stays `pub(crate)`, and `app_local` (which panics during teardown) is never called from a drop.

Every `CHANNEL.call` the plugin makes (shows, ends) runs inside `plugin_scope.run(..)`: `Channel::call` gives a call to the lasting owner of where it is made, which in a tap handler is the screen's scope (`plugin/channel.rs` lines 104 to 114), so a call made outside `run` is cancelled when the screen ends. Inside `run`, a screen's scope ending never cancels a call the pacing waits on (§4.4).

### 4.3 Validation (Rust side; the Kotlin half checks again, §5.3)

Every rule is a named constant (guideline 41; the Kotlin twins carry the same names, rule 90):

| Constant | Value | Why | Past it |
| --- | --- | --- | --- |
| `MAX_LIVE_UPDATES` | 4 | far below the system's 50 a package (A14); a user follows few things at once | `start` is `Err(TooManyLiveUpdates)`; the Kotlin half bounds its set of posted ids by the same constant and answers `badMessage()` for a fifth |
| `MAX_TITLE_BYTES` | 96 | one line of a card | `TooLong(Field::Title)` (also the public title and the channel name) |
| `MAX_TEXT_BYTES` | 192 | two lines | `TooLong(Field::Text)` |
| `MAX_CHIP_TEXT_BYTES` | 28 | the chip shows about 7 characters (A5); 7 of up to 4 bytes | `TooLong(Field::ChipText)` |
| `MAX_SEGMENTS` | 10 | the platform merges more into one (A2) | `TooManyItems(Field::Segments)` |
| `MAX_POINTS` | 4 | the platform draws no more (A2) | `TooManyItems(Field::Points)` |
| `MAX_PROGRESS` | `i32::MAX` as `u32` | Android takes an `int` | `OutOfRange(Field::Progress)` |
| `MIN_STALE_AFTER_MS`, `MAX_STALE_AFTER_MS` | 60,000 and 86,400,000 | at least a minute, at most a day | `OutOfRange(Field::StaleAfter)` |
| `DEFAULT_STALE_AFTER_MS` | 120,000 | the scope of v1 (§2): a bar left after the app was frozen goes within two minutes | |
| `MAX_COUNTDOWN_MS` | 86,400,000 | a day | `OutOfRange(Field::Countdown)` |
| `MIN_UPDATE_INTERVAL_MS` | 1,000 | §4.4 | the update waits |
| `MAX_BUSY_RETRIES` | 3 | §4.6 | the state becomes `Refused(Failed)`, or an end is left to the timeout |
| `COUNTDOWN_GRACE_MS` (Kotlin only) | 60,000 | a countdown's notification outlives its end by a minute (§7) | none: it only lengthens the timeout |
| `MAX_MESSAGE_BYTES` | 1,024 | the largest valid message is under 700 bytes (title, text, chip text, a public title, 10 segments and 4 points of 8 bytes each, fixed fields) | the channel's `max_message` on both sides |

Further checks, each with a negative test (guideline 69): an empty title; a determinate `value` over `max`, or `max` of 0; a journey whose lengths sum past `MAX_PROGRESS`, a segment of length 0, a point at 0 or at or past the end (the platform drops these with a log line, A2, so the plugin refuses them first); a countdown of 0; any string holding a C0 or C1 control character, a line or paragraph separator (U+2028, U+2029), a direction mark (U+200E, U+200F, U+061C), or a bidirectional embedding, override or isolate (U+202A to U+202E, U+2066 to U+2069), so no text can reorder itself or break lines on the lock screen or in the chip (`BadCharacter`). Nothing in an error holds the text.

Decided 2026-12-04 (the controller, privacy first), built in the Rust crate and the shared vectors; the Kotlin half must apply the same rules:

- **Invisible characters** that can hide or pad a text are refused in every text (`BadCharacter`): U+200B, U+2060, U+FEFF, U+00AD, U+3164, U+115F, U+1160 and U+FFA0. The zero-width joiner (U+200D) and non-joiner (U+200C) are accepted, since emoji sequences and several scripts need them, and so are the characters just outside each refused range (U+2027, U+202F, U+2065, U+206A, U+061B, U+061D, U+00A0).
- **A title must hold at least one character that is neither white space nor invisible** (`char::is_whitespace`, U+200C and U+200D count as invisible for this rule). A title of spaces or joiners only is `EmptyTitle`. The check for this comes after the length and character checks, so a title of other invisible characters is `BadCharacter`.
- **Characters that show nothing, in a title (decided 2026-12-04, the controller).** For the rule that a title must show a character, these also count as invisible: the tag characters U+E0000 to U+E007F, the variation selectors U+FE00 to U+FE0F and U+E0100 to U+E01EF, and U+180E, U+034F, U+2061 to U+2064 and U+2800 (the Braille blank). A title of these, white space and joiners only is `EmptyTitle`. A text does not refuse them: emoji need variation selectors, and subdivision flags need tags. The Kotlin half follows the same rule.
- **An empty channel name is refused** as `OutOfRange(Field::ChannelName)`; `ContentError` has no empty-name variant, and none was added.
- **Accepted as before:** an empty `text`, an empty `chip_text` and an empty public title (`public_title: Some("")`).
- **A journey** with no segments is `OutOfRange(Segments)`; a journey value over the sum of its lengths is `OutOfRange(Progress)`.
- **Bad UTF-8** is a bad message on both sides; the Kotlin half must refuse an overlong form (`c0 80`) and a surrogate (`ed a0 80`), which Java's default decoder would repair.

### 4.4 Pacing and the stated bound (guideline 36)

The system silently drops updates past 5 a second for the whole package (A14), and a frame-driven Rust timer does not run while the app has no surface (`Host::next_deadline_ns` is `None` with no surface, `docs/architecture.md` §8). So the pacing cannot rest on a Rust timer.

| Option | Verdict |
| --- | --- |
| A. **One show in flight per live update; the Kotlin half posts, works out the answer at once, and sends it `MIN_UPDATE_INTERVAL_MS` later; Rust keeps only the latest waiting content and sends it when the answer comes** | **Chosen.** The delay runs on `PluginHost.schedule` (the `plugin-control` thread), which runs with no surface; an answer from any thread goes through `PluginBridge.send`, which posts one `RustPluginQueue.deliver` to the main thread when Rust wants it (`android/host/src/main/java/dev/framebind/host/plugin/PluginBridge.kt` lines 354 to 370, read 2026-12-03), with no condition on a surface. The scheduled block holds only the few answer bytes, makes no binder call, and answers inside `try`/`finally`, so it always answers (§5.2). The last state lands, because the waiting slot is replaced, never dropped, and sent when the answer comes. While the process is frozen (§2) nothing runs, on either side. |
| B. A Rust `after` timer | Rejected: timers fire only inside `App::frame`. |
| C. Kotlin keeps the latest content and posts it on a timer | Rejected: Kotlin holds user text in a field while it waits (guideline 73), and the pacing logic sits in Kotlin (D-ANDROID-01). |
| D. No pacing; the app's own business | Rejected: the system's shedding is silent, so a fast loop loses its last states. |

The waiting slot is an unfinished `Writer::sensitive()` holding the encoded show, not a finished `Vec`: a sensitive `Writer` wipes its buffer when dropped or when it grows, while `Writer::finish` returns a plain `Vec` that nothing wipes (`plugin/codec.rs`, `finish` at line 145; the bridge's `wipe` is `pub(crate)`). The plugin calls `finish` only as the argument of `CHANNEL.call`, whose sensitive channel wipes the bytes once delivered. Replacing the slot drops the old `Writer`, which wipes it.

The bound: per live update, one call in flight and one waiting content (replace and wipe). In total at most `MAX_LIVE_UPDATES` calls in flight and `MAX_LIVE_UPDATES` contents waiting. Updates reach Android at most once a second per live update, so at most 4 a second for the app, under the system's 5 (A14). `end` and `end_all` skip the pacing: they wipe the waiting content and are sent at the next delivery; the Kotlin half handles calls in arrival order (`concurrency = 1`), so an end sent after a show is handled after it. The answer of a show that arrives after its end is dropped. Each bound gets a row in `docs/architecture.md` §14.

### 4.5 What `LiveState` and `Promotion` can and cannot say

`LiveState` is `Starting`, `Shown { promotion: Promotion }`, `Refused(Refusal)`, `Removed` or `Ended`.

`Promotion` reports what Android reports, nothing about an OEM island:

- `Promoted`: a posted copy of this live update carries `FLAG_PROMOTED_ONGOING` (A13). The system server sets the flag after `notify` returns, so the Kotlin half reads it in the next show's check of `getActiveNotifications()` (§5.2), which it makes anyway. The first show's answer is therefore at most `Requested`; each later answer says what the previous post got.
- `Requested`: the notification asked and has the promotable form; no posted copy has shown the flag.
- `NotAllowed`: `canPostPromotedNotifications()` is false (the user turned Live Updates off for the app, A7).
- `Unsupported`: Android 15 or older.

No state says "shown in the island"; no API tells an app whether HyperOS, One UI or OxygenOS drew it. The probe and the device check answer that for the test phone only (§11.3).

`Refusal` is `NotificationsOff` (no `POST_NOTIFICATIONS`, or the app's notifications are off), `ChannelOff` (the user turned the plugin's channel off), `Unavailable` (no Kotlin half, or the bridge is gone) or `Failed` (a broken message or an exception on either side; §4.6). `Removed`: the notification is gone from the shade although the app did not end it; the user dismissed it or Android removed it after its timeout, and the plugin cannot tell the two apart (§7). A refused or removed live update keeps its slot until its handle is ended or dropped, so an app cannot loop on `start` past `MAX_LIVE_UPDATES`.

### 4.6 Every `PluginError`, and what the plugin does with it

| `PluginError` | On a show | On an end or end-all |
| --- | --- | --- |
| `Missing` (no Kotlin half registered) | `Refused(Unavailable)` | nothing to retry: nothing was posted |
| `HostGone` (the activity was destroyed, or its native side failed) | `Refused(Unavailable)` | not retried: `onDetach` cancels every posted live update, and the timeout covers a native side that failed |
| `Busy` (a queue on the way was full) | the content stays in the waiting slot and is sent again at the next delivery (a self-send through the plugin's `UiSender`), at most `MAX_BUSY_RETRIES` times in a row; then `Refused(Failed)` | sent again the same way, at most `MAX_BUSY_RETRIES` times; then left to the timeout |
| `TooLarge` | `Refused(Failed)` (cannot happen with checked content: a defect) | left to the timeout |
| `UnknownMethod` (a Kotlin half of another version) | `Refused(Unavailable)` | left to the timeout |
| `BadMessage` (either side refused the bytes) | `Refused(Failed)` | left to the timeout |
| `Plugin { code: -1, .. }` (`onCall` threw; the message is the exception's class name) | `Refused(Failed)` | left to the timeout |
| `Plugin { code, .. }` with any other code (the Kotlin half uses none) | `Refused(Failed)` | left to the timeout |
| `TimedOut`, `Cancelled` (blocking calls only; a UI call never sees them) and any variant added later (`PluginError` is `#[non_exhaustive]`) | `Refused(Failed)` | left to the timeout |

For `access`, `request_notifications` and `open_promotion_settings` the `PluginError` goes to the caller's callback as it is. A reply that does not decode is `BadMessage` there too.

## 5. The Kotlin half

### 5.1 The notification code (decided, 2026-12-03)

| Option | Verdict |
| --- | --- |
| A. **The platform `Notification.Builder`, with `Build.VERSION.SDK_INT` branches; the promotion request as `extras.putBoolean("android.requestPromotedOngoing", true)`** | **Chosen.** No new dependency (rule 3), no change to `compileSdk`: every module compiles at 36, and the installed android-36 jar lacks the 36.1 method and constant (A12). The extras key is the documented constant value and exactly what `setRequestPromotedOngoing` writes (A8). An older Android ignores the key (inferred: AndroidX 1.17 writes the same key on every API level, A18, and an unknown extras key has no reader). |
| B. AndroidX `NotificationCompat` from `androidx.core:core` 1.17.x | Rejected: a first AndroidX dependency in a framework module (rule 3), with its transitive libraries in every app's size (pillar 2); 1.18 and later also require `compileSdk` 36.1 (A18). |
| C. Raise `compileSdk` to 36.1 and call `setRequestPromotedOngoing` | Rejected for v1: a build change for every module (rule 4) to replace one extras line. |

Whether a QPR2 build promotes at all depends on two system flags, `android.app.ui_rich_ongoing` and `api_rich_ongoing` (A20). With them off, the system promotes nothing this plugin posts. The probe (plan task 0) reads what the Poco does before any code is written.

### 5.2 The plugin

- `runsOnMain = false`, `concurrency = 1`: `notify` is a binder call and stays off the main thread; one thread keeps the calls in arrival order (writing-a-plugin §6). `sensitive = true`, `maxMessage = MAX_MESSAGE_BYTES` (the twins of the Rust `Channel`, guideline 35).
- **The notification channel.** Created on the first show (and again with a new name after `set_channel_name`; Android accepts a new name on an existing channel): id `framebind.live_update`, the name from `set_channel_name` or the app's label, `IMPORTANCE_DEFAULT` with `setSound(null, null)`, no vibration and no badge (promotion needs more than `IMPORTANCE_MIN`, A3; `IMPORTANCE_HIGH` makes heads-up pop-ups). The channel sets no lock-screen visibility of its own (`VISIBILITY_NO_OVERRIDE`): Android takes a channel's settings once, at creation, and afterwards accepts only its name, description, group and a lower importance ([createNotificationChannel](https://developer.android.com/reference/android/app/NotificationManager#createNotificationChannel(android.app.NotificationChannel)), checked). Each notification carries its own visibility (§6.1); a user's more private choice in Android's settings overrides it.
- **The notification**, every time: `setOngoing(true)`, `setOnlyAlertOnce(true)`, `setLocalOnly(true)` (§6.2), `setCategory(CATEGORY_PROGRESS)` (`CATEGORY_STOPWATCH` for a countdown), `setColorized(false)`, no custom views, no group summary, `setTimeoutAfter` (§7), the small icon (§6.4), a content intent that opens the app (`PackageManager.getLaunchIntentForPackage`, `PendingIntent.FLAG_IMMUTABLE`, no trampoline), the content of §4.1, the lock-screen form of §6.1, and on API 36 and later the promotion request and `ProgressStyle` with `setStyledByProgress(true)`.
- **API 30 to 35**: the same notification with `setProgress(max, value, indeterminate)` in the standard style; no chip text, no promotion. On API 30 to 32 there is no runtime notification permission.
- **A show, step by step, on the plugin's `plugin-bg` thread:** decode and check (§5.3), then `call.payload.fill(0)` at once (the bridge wipes a background plugin's payload only when the call is answered, `PluginCall.kt` line 97, which is `MIN_UPDATE_INTERVAL_MS` later); read `getActiveNotifications()` once: if this id was posted before and is gone, post nothing and the outcome is `Removed`; else note `FLAG_PROMOTED_ONGOING` of its previous posted copy; read `areNotificationsEnabled()`, the channel's importance and, on API 36 and later, `canPostPromotedNotifications()`; post; encode the answer (a few bytes). Then `PluginHost.schedule(MIN_UPDATE_INTERVAL_MS)` with a block that only replies, inside `try`/`finally` so the reply is sent whatever happens (a throw in a scheduled block is otherwise lost: `PluginHost.schedule` ignores it). `schedule` throws `RejectedExecutionException` only with 1,024 blocks of the plugin waiting (`PluginBridge.kt` lines 160 to 163), which the plugin cannot reach (at most `MAX_LIVE_UPDATES` blocks); the plugin still catches it and replies at once on `plugin-bg`. After the activity is destroyed, `schedule` throws nothing and returns a cancelled future: the block never runs, and a reply would be dropped anyway, so that case needs no code.
- **End of an id** cancels the notification and removes the id; the end of an id the Kotlin half no longer knows (already removed, or from before a restart) succeeds with an empty reply. **End all** cancels every id it holds.
- **`access`** answers at once; **`request_notifications`** goes through `PluginHost.requestPermission`; **`open_promotion_settings`** posts to the main thread and calls `host.activity.startActivity` with `Settings.ACTION_APP_NOTIFICATION_PROMOTION_SETTINGS` and `EXTRA_APP_PACKAGE` in a `try`: `opened` is true when it returns, false on `ActivityNotFoundException` or below API 36 (A11). Not `PluginHost.startForResult`: `HostActivity` catches `ActivityNotFoundException` itself and answers `RESULT_CANCELED` with null data (`HostActivity.kt` lines 299 to 306), the same answer as Back from a page that sets no result, and only when the user returns. The activity is reached behind a small interface, as `Notifications` is, so the JVM tests can fake it.
- **`onAttach`** cancels every notification on the plugin's channel that a former process left; **`onDetach`** cancels every live update it posted (§7).

### 5.3 Hostile input on the Kotlin side (rule 38)

The Kotlin half decodes in a `try` around `MessageReader`, calls `finish()`, and answers `badMessage()` for any message that breaks a rule of §4.3 (each twin constant named in both languages), and for a fifth id (its set of ids in play holds at most `MAX_LIVE_UPDATES`). The wire has one `show` message for a start and an update, so a show of an id the Kotlin half has not seen is a start, not an error. When the set is full, the show drops the ids that were posted and that `getActiveNotifications()` no longer lists (Rust gives up on an `end` after `MAX_BUSY_RETRIES`, and the notification then times out), using the one read the show makes anyway, before it counts the new id; an id with no posted notification (a show in flight, or one whose post threw) stays until its `end`, `end_all` or `onDetach`. A first show answered notifications off or channel off (outcomes 1 and 2) frees its id when it is answered: Rust closes that live update and sends no `end` for it (a refusal of a later show keeps the id, since the first copy is posted). The validation is a plain Kotlin function over a plain data class (`LiveContentModel`), separate from the Android builder code, so the JVM tests cover every rule (§11.2). The countdown is a duration (`countdown_ms`), so no clock of Rust's is compared with Kotlin's. Kotlin never logs (rule 7, guideline 70); a failure goes back as an answer.

## 6. Privacy and security

The first-party app is a zero-knowledge vault: no plaintext of a vault item may reach a notification, the lock screen, an island or a log (the repository root's `CLAUDE.md` §7). This plugin is a framework part and cannot see what text means, so the design does three things: the safe form is the default, a less private form is a choice written in code, and the docs state plainly what Android does with any text it is given.

### 6.1 The lock screen

What `VISIBILITY_PRIVATE` does: SystemUI shows the private (full) version on the lock screen unless the user turned on hiding sensitive content; only then does it show the public version (A15). So "private" redacts nothing for a user who kept Android's out-of-box setting (inferred: that setting shows all content).

| Mode | Android | Lock screen shows | Default |
| --- | --- | --- | --- |
| `LockScreen::Hidden` | `VISIBILITY_SECRET` | nothing on a secure lock screen, nothing while the screen is shared (A16) | **yes** |
| `LockScreen::ShownUnlessUserHidesContent { public_title: Option<&'static str> }` | `VISIBILITY_PRIVATE`, plus a `publicVersion` holding only `public_title` when one is given | everything, unless the user turned on hiding sensitive content; then the app's icon and name, and the fixed title if given (no text, no chip text, no progress, A15) | |
| `LockScreen::Shown` | `VISIBILITY_PUBLIC` | everything | |

| Option | Verdict |
| --- | --- |
| A. **`Hidden` as the default** | **Chosen** (the maintainer, 2026-12-03). The safe form needs no thought; an app that wants its live update on the lock screen writes one of the two other modes. |
| B. `VISIBILITY_PRIVATE` as the default | Rejected: it shows all content on most phones (above). |
| C. The public title as a `String` | Rejected: the type that leaks by default. `&'static str` is a literal compiled into the app (a string table compiled into the app is `&'static str` too); a table loaded at run time, and any user data, cannot be used without a deliberate `String::leak`. |

Whether an OEM island honours `Hidden` while the phone is locked is unverified (risk R3); the device check tests each mode (§11.3).

### 6.2 Text handed to Android leaves the app

Whatever the lock-screen mode, every string in `LiveContent` is copied into the system server and can reach:

- the shade, the status chip and the OEM island, which show over other apps and in screenshots and screen recordings of the unlocked phone (A16 hides `VISIBILITY_SECRET` notifications during screen sharing only);
- every app the user has granted notification access (a `NotificationListenerService` reads the full notification);
- the notification history, when the user has turned it on;
- a connected watch: the plugin sets `setLocalOnly(true)`, which keeps it off bridged watches (A17);
- OEM island code whose redaction is unverified (§11.3, R3).

So the docs of every text field say: "This text leaves the app: it is shown outside the app and read by apps with notification access. Never put secret or private data in it."

### 6.3 Logs and wiping

- Rule 7: neither half logs anything; `Debug` of `LiveContent`, `LiveUpdate`, `LiveUpdateError` and `ContentError` prints lengths and counts only (guideline 37).
- The channel is `sensitive()` on both sides: each Rust buffer that held a message is wiped when delivered or dropped, the waiting `Writer::sensitive()` is wiped when replaced or ended (§4.4), and the Kotlin half zero-fills each show's payload itself right after decoding it (`fill(0)`; the bridge's own wipe comes only with the answer, about a second later). Kotlin's `String`s handed to `Notification.Builder` cannot be wiped; the plugin keeps no field that holds one (guideline 73) and builds each notification inside the call that posts it.
- The platform writes a system-log warning for a dropped segment or point (A2); the Rust and Kotlin checks refuse such content first, so the framework causes no such line.

### 6.4 The small icon

A notification needs a small, single-colour icon. Rust never names an Android resource (a resource name from Rust is hostile input with no safe check). The Kotlin half reads the icon from the app's manifest, `<meta-data android:name="dev.framebind.plugin.liveupdate.icon" android:resource="@drawable/..."/>` in the app's `<application>`; without it, the plugin's own neutral drawable (a filled circle, a vector drawable written for the plugin, not a third-party asset). The lookup is a package-manager binder call, so the plugin makes it once, when it first builds a notification, and keeps the id (`SmallIcon`); a show, and a public version inside it, make no further call. The app's launcher icon is not used: Android draws a small icon from its alpha channel only, so a full-colour launcher icon shows as a solid shape (inferred from the platform's small-icon rule).

### 6.5 What the first-party app may show (advice for `../mobile/`, not code here)

Fixed strings and counts only ("Uploading 3 files", "Syncing", "42%"), the default `LockScreen::Hidden`, and `end_all` on lock, sign-out and session end. Never a vault item's title, a file name, a tag or a folder name: titles are plaintext on the server by design, but a notification reaches readers the security page does not list (§6.2).

## 7. Lifecycle

| Event | What happens | Why |
| --- | --- | --- |
| The activity is destroyed (`onDetach`) | The Kotlin half cancels every live update it posted. | No Rust is left to update it. |
| A language change | The gallery's activity is destroyed and made again (its `configChanges` lacks `locale` and `layoutDirection`), so `onDetach` ends every live update; the app starts them again if it wants them. An app that adds both to `configChanges` keeps them. | The host's configuration rules, not this plugin's. |
| The user leaves the app | Shows and answers go on while the process runs. A short time later, the cached-apps freezer or the OEM's background limits freeze or kill the process (§2, A21): progress stops; a countdown goes on (the system draws it); the notification stays until its timeout. | v1 has no foreground service (§2). |
| The process is frozen or dies | Each notification carries `setTimeoutAfter`, set again on every show, so the system removes it when no show comes in time; the next `onAttach` cancels any left over. The timeout is `stale_after_ms`, or, for a countdown, `countdown_ms` plus `COUNTDOWN_GRACE_MS` when that is longer (never more than `MAX_STALE_AFTER_MS` plus the grace). So a ten-minute countdown with no updates stays until its end plus a minute. | Bounded staleness without a service. |
| The user dismisses it, or its timeout passes. Android 14 and later make `FLAG_ONGOING_EVENT` notifications dismissable for every app, foreground-service ones included; a locked phone and "Clear all" still leave them in place ([Android 14 behaviour changes](https://developer.android.com/about/versions/14/behavior-changes-all), checked 2026-12-04). So `Removed` comes from a dismissal on an unlocked phone or from the timeout. | The next show finds the id gone in `getActiveNotifications()`, posts nothing and answers `Removed`; Rust sets `LiveState::Removed` and refuses further updates of that handle (A6: never repost a dismissed Live Update). A dismissal and a timeout look the same; both end the live update, and the app may `start` a new one. | A `setDeleteIntent` broadcast to a runtime receiver tells sooner, at the cost of a `PendingIntent` and a receiver for one event; rejected. |
| The user demotes it, or turns Live Updates off for the app | The next answer says `NotAllowed` or `Requested`; the notification goes on as a plain ongoing one. | |
| The app locks or signs out | The app calls `end_all()`. | Root `CLAUDE.md` §9. |

## 8. Permissions (decided, 2026-12-03)

| Permission | Kind | Declared where | Requested how |
| --- | --- | --- | --- |
| `android.permission.POST_NOTIFICATIONS` | runtime (API 33 and later) | the plugin's `AndroidManifest.xml`, merged into the app | `request_notifications()`, through `PluginHost.requestPermission`, when the user starts something that shows one |
| `android.permission.POST_PROMOTED_NOTIFICATIONS` | normal and app op (A7) | the plugin's manifest | not asked: granted at install; the user turns it off or on in settings (`open_promotion_settings`) |

The gallery's `framebind-app.properties` lists both (`permission.android.permission.POST_NOTIFICATIONS = true`, `permission.android.permission.POST_PROMOTED_NOTIFICATIONS = true`), its first permissions; the Gradle plugin's existing `checkPermissions<Variant>` and `checkFinalManifest<Variant>` refuse a merged manifest that requests either without its key. No change to `android/build-logic`.

A refused permission is an answer: `Access { notifications: false, .. }`, and a show answers `Refused(NotificationsOff)`. The second Deny is permanent: Android then answers a request with "not granted" and shows no dialog ([Requesting runtime permissions](https://developer.android.com/training/permissions/requesting), "Handle permission denial", checked 2026-12-04); the answer stays `notifications: false`. Below API 33 the Kotlin half calls no `requestPermission` and answers the current state.

## 9. Vendor APIs (out of scope, decided 2026-12-03)

| Vendor | API | Why out of scope |
| --- | --- | --- |
| Xiaomi | focus notifications (`miui.focus.param`) | Xiaomi's approval per app, renewed every year, with a company entity, scenario documents and screenshots; the extras do nothing without it; and a new data flow in a third party's format (root `CLAUDE.md` §3) |
| OPPO, OnePlus (Fluid Cloud) | intent-sharing provider, OPPO push | OPPO's credentials; a remote path adds a push service |
| vivo | atomic notifications | vivo's access by email; in public beta |
| Honor | Magic Capsule | no public API |
| Samsung | none | Samsung reads the Android 16 Live Update itself |

A vendor API comes back only by the maintainer's decision after the probe and the device check, as its own spec and a separate optional plugin crate, so this plugin stays vendor-free.

## 10. Rust and Kotlin message contract

Channel `framebind.live_update`, sensitive, `max_message` 1,024 on both sides. Methods (the Rust half's private constants; the Kotlin twins carry the same numbers):

| # | Method | Payload | Reply |
| --- | --- | --- | --- |
| 1 | access | none | `bool notifications`, `u8 promotion` (0 allowed, 1 not allowed, 2 unsupported), `u32 platform_level` |
| 2 | request notifications | none | as method 1 |
| 3 | open promotion settings | none | `bool opened`: whether `startActivity` returned (false when no page matches or below API 36) |
| 4 | set channel name | `str name` (at most `MAX_TITLE_BYTES`) | none |
| 5 | show | `u32 id`, then `LiveContent` (below) | `u8 outcome` (0 shown, 1 notifications off, 2 channel off, 3 removed), `u8 promotion` (0 promoted, 1 requested, 2 not allowed, 3 unsupported), sent `MIN_UPDATE_INTERVAL_MS` after the post |
| 6 | end | `u32 id` | none (also for an id the Kotlin half does not know) |
| 7 | end all | none | none |

`LiveContent` on the wire: `str title`, `option str text`, `option str chip_text`, `u8 progress kind` (0 none, 1 indeterminate, 2 determinate, 3 journey) followed by `u32 value, u32 max` (2) or `u32 value`, a list of `u32 length, u32 rgba` segments and a list of `u32 position, u32 rgba` points (3), `option u32 countdown_ms`, `u8 lock_screen` (0 hidden, 1 shown unless the user hides content, 2 shown) followed by `option str public_title` (1), `u32 stale_after_ms`.

**One shared vector file** (guideline 35): `plugins/live-update/wire-vectors.txt`, in the format of `plugins/codec-vectors.txt` (a name, the bytes in hex, and the expected decode or the expected refusal). The Rust tests read it with `include_str!`; the Kotlin module copies it into its unit-test resources with a task like `:host`'s `CodecVectors` (in `plugins/live-update/android/build.gradle.kts`, under the approved build steps), and its tests read it from there. Each request layout, each reply layout, and each refusal of §4.3 that a decoder sees has a line.

## 11. Testing

### 11.1 Rust (`plugins/live-update/rust/src/tests.rs` and `src/tests/`, with `TestNative`, guideline 64)

- The wire: every line of `wire-vectors.txt` (encode and decode); a reply with a bad tag, an unknown enum value, trailing bytes or a short read is `BadMessage`. For a show that is `Refused(Failed)` (§4.6); a reply for a live update that ended or for an unknown call changes nothing.
- Validation: one negative test per rule of §4.3 (guideline 69), each refused character class included, and a test that no error's `Display` or `Debug` holds the text.
- Pacing: two updates during an unanswered show send only the second when the answer comes; ten updates send one; an end during an unanswered show sends the end and no show after; an answer after the end changes nothing; a `Removed` answer makes `update` return `Err(Ended)`; a fifth `start` is `Err(TooManyLiveUpdates)`; dropping a handle sends an end at the next delivery; `end_all` sends one end-all and no waiting show; a screen scope disposed during a show does not stall the next update.
- Drops: a handle dropped after its `App` is gone sends nothing and does not panic; a handle dropped while the UI channel is full sends nothing and does not panic.
- Errors: each row of §4.6, a `Busy` show retried `MAX_BUSY_RETRIES` times then `Refused(Failed)`, and no state change for an unknown answer.
- No frame at rest: a live update waiting for its answer asks for no frame (`App::wants_frame` false after a frame); the plugin sets no timer (rule 11).
- Each test broken once (remove the slot replacement, the plugin scope, the end's wipe of the waiting slot, the retry bound) and seen to fail (guideline 65).

### 11.2 Kotlin (`plugins/live-update/android/src/test`, JUnit with `:host`'s test fixtures)

- Every line of `wire-vectors.txt`; every rule of §4.3 in `LiveContentModel`; an unknown method; a fifth id; a full set that drops the ids Android no longer holds, and keeps the ids it holds and the ids with no posted notification; the end of an unknown id answered with an empty reply.
- The paced answer: after a show, `TestPluginHost.scheduledDelays` holds `MIN_UPDATE_INTERVAL_MS` and the call is answered only after `runScheduled()`; with the fixture's `scheduleLimit` reached, the call is answered at once.
- A show of an id the fake `Notifications` lists as gone answers outcome 3 and posts nothing; a previous copy with `FLAG_PROMOTED_ONGOING` gives promotion 0; the timeout passed to the fake is `stale_after_ms` for plain content and `countdown_ms` plus `COUNTDOWN_GRACE_MS` for a countdown ten minutes long.
- `request_notifications` records one `permissionRequests` entry for `POST_NOTIFICATIONS`; a refusal answers `notifications = false`.
- A show's payload is all zero when `onCall` returns, before the answer; `open_promotion_settings` answers `true` when the faked `startActivity` returns and `false` when it throws `ActivityNotFoundException`; no notification is colorized or has a colour set.
- `onAttach` cancels the fake's leftovers on the plugin's channel; `onDetach` cancels every posted id.
- The Android calls sit behind a small interface (`Notifications`), faked in the JVM tests, because `android.jar`'s stubs throw on the JVM (writing-a-plugin §8); the real implementation is checked on the device.

### 11.3 On the phone (rule 16: only with the maintainer's word that the phone is free)

The probe (plan task 0) comes first and gates the build. After the build, on the Poco X8 Pro (HyperOS 3, Android 16), with the live-update section of the gallery's Plugins page (`crates/framebind-gallery/src/plugins/live_update.rs`; buttons Start, Start journey and Start countdown, which ask for `POST_NOTIFICATIONS` first and start in the reply; Advance and "Advance every second" (a thread that sends a step each second through a `UiSender`, so it goes on in the background, and stops at the end of the bar, on End and End all, when the live update is removed or refused, and when the page is popped); a lock-screen picker with three modes, `Hidden`, `ShownUnlessUserHidesContent` with the public title "Sample public title" and `Shown`; End, End all, Check access, Allow notifications and Promotion settings; all with fixed strings, decided 2026-12-05), record:

1. The build: `ro.build.fingerprint`, `ro.build.version.sdk`, the minor SDK level where the phone reports one, and the HyperOS version from Settings.
2. `access()`, and `Promoted` or `Requested` in the second show's answer.
3. Where it shows: the shade, the status chip with `chip_text`, the Super Island (yes or no, and in what form), the lock screen in each of the three modes (does HyperOS's island honour `Hidden` while locked?), and the always-on display.
4. The channel importance: lowered to low in Android's notification settings for the app, does the island still show it?
5. Dismissal, demotion in settings, `open_promotion_settings` (does HyperOS have the page?), refusal of `POST_NOTIFICATIONS`, and the timeout after the process is killed (`am kill` with the app in the background).
6. **The background check:** start a journey that advances every second, put the app in the background, and watch for 60 s: does the bar keep moving, and when does it stop? Does a countdown keep running? Then reopen the app.

Only fixed test strings are used. After the session, restore every setting changed (notification permission, Live Updates switch, channel importance) and check it.

## 12. The native comparison (rule 17)

Both apps' notifications are drawn by the system, so the comparison measures what each app does to feed it, with the same behaviour on both sides:

- **The twin:** a "Live update" page in the Compose twin (`benchmarks/android-compose`), with the same platform calls (no AndroidX), the same channel settings, the same content (title, chip text, journey, countdown, `Hidden`), the same `getActiveNotifications()` check before each post, and the same 1 s pacing (one post in flight, the latest waiting). Its manifest declares the two permissions.
- **Measures, one clock and one pair of points for both apps,** from one Perfetto trace per run (release builds, 20 rounds each, median and 90th percentile, in `benchmarks/results/android/<date>-live-update.md`):
  1. time from the tap on Start (the input event, `android.input.inputevent`) to the app's `enqueueNotificationWithTag` binder transaction;
  2. the same for Advance, tapped at least 2 s after the last post, so neither app's pacing delays it;
  3. CPU time of the app's threads from the tap to 1 s after the post;
  4. binder transactions to the notification service per update;
  5. the release APK's size with the plugin against without it, beside the twin page's size.
- **The look:** screenshots of the shade, the chip, the island and the lock screen from both apps (system UI is captured although the gallery sets `FLAG_SECURE`); Android draws both, so they look the same unless a field differs.
- "Behind" by more than the run-to-run spread is an open defect (rule 17). Whether the `android.input.inputevent` data source, binder ftrace events and the atrace `aidl` category reach a trace on a user build is unknown (none is used in the repository so far, plan task 1); task 8 starts with a small probe of the three in `:lab-energy`, on the Test Lab Pixel 8 and, with the maintainer's word, on the Poco. If they are not, the measures fall back to what the phone allows, and any measure that cannot be taken is written down for the maintainer as a rule 17 exception to accept or refuse.
- **iOS:** no twin; there is no iOS host. Recorded as absent in the results file.

## 13. Risks

| # | Risk | What reduces it |
| --- | --- | --- |
| R1 | HyperOS 3.0 global promotes nothing, or shows no third-party Live Update in the island (only 3.1 by fan-site reports), or its build has the rich-ongoing flags off (A20). | Answered on 2026-12-03 by the probe: the Poco (HyperOS 3.0 global, SDK 36.0) promotes a non-colorized `ProgressStyle` notification and shows it in the Super Island. Other HyperOS builds and phones are not checked; the plugin still posts a plain ongoing progress notification, with no chip, where a phone does not promote, as on stock 36.0 rules (A20; decided 2026-12-04: no colour to force promotion). |
| R2 | Samsung keeps an allow-list for the Now Bar. | Nothing in the plugin can change it; recorded. |
| R3 | An OEM island shows text while the phone is locked although the mode is `Hidden`. | `Hidden` is the default, the fixed-string rule (§6.5), and the device check of each mode. |
| R4 | The extras key changes meaning in a later Android. | It is a public constant with a documented value (A8); the plugin moves to the method when the framework compiles at 37. |
| R5 | A Live Update that Google's rules do not allow (A6) gets the app demoted by users or reviewers. | The API docs repeat the rules: user-started, ongoing, time-bound. |
| R6 | Notification-access apps read the text. | §6.2 in every text field's docs. |
| R7 | `IMPORTANCE_DEFAULT` with no sound still alerts on some skins. | A channel with no sound and no vibration, and `setOnlyAlertOnce`; the device check lowers the importance in settings and compares. |
| R8 | The process is frozen a short time after the user leaves, and a progress bar stays frozen on screen. | The scope of v1 says so (§2); `DEFAULT_STALE_AFTER_MS` is 120 s; the background check measures it. |
| R9 | A later R-OFF-3 notifications plugin duplicates this one's channel and permission code. | R-OFF-3's plan starts by folding this code in (§3.1, C). |

## 14. Decided (2026-12-03) and open

Decided by the maintainer on 2026-12-03:

1. The names of §3.2.
2. The two permissions of §8, in the gallery's `framebind-app.properties`.
3. The registration and build steps (rule 4): the workspace `members`, `android/settings.gradle.kts`, `android/gallery/build.gradle.kts`, `MainActivity.plugins`, the gallery crate's dependency, the `plugin.*` keys, and the vector-copy task of the plugin module (§10).
4. The platform `Notification.Builder`, no AndroidX, no `compileSdk` change (§5.1).
5. Vendor APIs out of scope (§9).
6. A live-update section on the gallery's Plugins page, and a Live update page in the Compose twin (§12).
7. The scope of v1: updates while the app is open, plus countdowns; no foreground service (§2).
8. The defaults: `LockScreen::Hidden`, `DEFAULT_STALE_AFTER_MS` 120,000, `IMPORTANCE_DEFAULT`, `setLocalOnly(true)`, `MIN_UPDATE_INTERVAL_MS` 1,000, `MAX_LIVE_UPDATES` 4.

Open:

1. Phone time for the probe (plan task 0) and for the device check (§11.3), with the maintainer's word (rule 16).

No new public name in `framebind-core` is needed (§4.2).
