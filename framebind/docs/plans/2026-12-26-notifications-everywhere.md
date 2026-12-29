# Local notifications on five platforms (implementation plan)

**Status:** written on 2026-12-26. Nothing is built. It builds [`../specs/2026-12-26-notifications-everywhere-design.md`](../specs/2026-12-26-notifications-everywhere-design.md) ("the design"). It replaces the task list of [`2026-12-15-essentials-notifications.md`](2026-12-15-essentials-notifications.md) ("the Android plan"); what still holds there is named by its section and not copied. The eight questions at the end wait for the maintainer.

**Goal:** an app on Framebind 0.1.0 posts, replaces, removes and schedules notifications on Android, the iPhone, the Mac, Linux and Windows with one API. It learns which one was tapped, also when the tap started it. Its default keeps user text out.

**What of the Android plan still holds:** its facts 1, 2, 4, 5 and 6; "Channels are a permanent contract"; the pacing; the access rule in its table "Content and privacy"; "No public Kotlin entry"; the text on closed apps for the release notes; the Global Constraints; the push guide (E13-8, its Q6); publishing (E13-5, its Q4); the closing docs (E13-10).

**What this plan changes there:**

| The Android plan | Now | Why |
| --- | --- | --- |
| An id is any `i32`; 16 separate slots for scheduled ones; `MAX_SHOWN` 24 with `TooMany` | One set of 24 ids for both; no `TooMany` | `clear` has to know every name an earlier run left, and Linux gives no list |
| `cancel`, `cancel_all` | `remove`, `clear` | the names in this task's brief |
| A tap tells the app nothing (its Q3) | A tap gives the id and a place, two numbers | the brief asks for it. An activity of the plugin's own needs no change in the host, where the old plan saw one |
| `NotificationContent` with `String`s | `Notification::fixed` with `&'static str`, and a longer name for user text | the design, 2.3 |
| Apple and desktop answer `Unavailable` | Each has a half | [D-OSS-21](../decisions.md#d-oss-21) |

**Where the work stands (keep this line current):** (2026-12-27) NT-1 is written and its Rust part checked on Linux; its Gradle tests pass. NT-0L is done (the design, 4.2). NT-4 is written and checked on Linux. NT-5 is written and checked on Linux, and waits for its review. NT-11 and NT-12 are written, reviewed and checked on Linux; NT-13 and the service file (NT-19) are not begun. NT-14a and NT-15 are written and reviewed; their tests pass on Windows Server 2022, Windows Server 2025 and a Windows 11 on Arm. A person's look at a Windows 10 and 11 is owed. NT-14b is written and reviewed: the Windows host gives the process the app's id, and an app's notification and a click on it, through COM, worked on the same three systems (2026-12-28). NT-3 is written and checked on Linux and on a Mac that may not post; its review and a person's run of `tests/notices/run.sh` are owed. NT-9 is written, reviewed and checked on Linux and on the same Mac; a person saw a part of it on another Mac, and `tests/system/run.sh` reads the system's lists for more (its notes below say what stays unseen). NT-6, NT-7 and NT-8 are written and reviewed; their Gradle tests pass, and their test app ran on Test Lab's virtual phones. The phone is owed. Nothing else is built. `plugins/live-update/` and `crates/framebind-portal` have no uncommitted change. `PermissionState` exists in core and `:host`, so the Android plan's waits on E6-6 and A2 are over. `crates/framebind-apple`, its template, `scripts/build-desktop.sh` and `framebind-windows` hold other sessions' uncommitted edits.

## Constraints

- [`../../AGENTS.md`](../../AGENTS.md) in full, and the Global Constraints of [the halves' plan](2026-12-23-plugin-halves-apple-desktop.md), which hold here word for word but for its lines on where a command runs.
- No commit, stage, stash or push. `git diff` of each file before an edit. No swapped files.
- **No new third-party crate.** New are uses and features of crates in the lock: `windows` (`UI_Notifications`, `Data_Xml_Dom`, `Win32_UI_Notifications`, `Win32_System_Com`, `Win32_System_Registry`, `Win32_UI_Shell` and what they need), `objc2`, `objc2-foundation`, `block2`, `zbus`, `futures-lite` (question 7). A task that needs another stops and asks.
- **`unsafe`:** `framebind-notice-center` (Apple targets), and in `plugins/notifications/desktop` the module `toast` (Windows). The Rust half, its engine, the Linux half and `framebind-portal` have none.
- **Tests first,** each refusal with its test, each task with the recorded breaks it names.
- Every text in a test, a card or a twin is fixed. No user text in a log, a name or a results file.
- **Agents:** three to four at once over all lanes. One review and one fix round for each task, or for each batch of small ones.

### Which machine

| Machine | What | How |
| --- | --- | --- |
| Linux (instabox, else Daytona) | every Rust test that needs no Apple or Windows system; the Linux half at a portal of the tests' own; type checks for the other targets where they work from Linux (the first Apple task tries it for `aarch64-apple-ios`) | `.superpowers/sdd/on-box.sh framebind '<command>'` |
| GitHub's Windows machines | the Windows probe and the Windows half's machine tests | the public test repository ([D-TEST-15](../decisions.md#d-test-15)), with the maintainer's word for each copy of code |
| A rented Mac, **one day** | every Apple build and test, in one list (NT-22) | `.superpowers/sdd/on-mac.sh`; the maintainer pays and is asked first |
| Firebase Test Lab iPhones | taps, the lock-screen form, a scheduled one | `scripts/lab-live-activity.sh`'s way, from the bundle built on the rented Mac |
| The maintainer's Mac and phone | Gradle, `scripts/build-android.sh`, the phone session | after asking, through `.superpowers/sdd/one-at-a-time.sh` |

### Files with one writer

The coordinator alone edits, from the lines a task returns: the root `Cargo.toml` and `Cargo.lock`, `CHANGELOG.md`, `docs/architecture.md`, `docs/README.md`, `AGENTS.md`, `android/settings.gradle.kts`. `plugins/live-update/` has one task at a time: NT-1, NT-2, NT-3. `crates/framebind-portal` has NT-2, NT-12, NT-13 in turn. Host files (`framebind-apple`, `apple/`, `framebind-linux`, `framebind-windows`), `framebind-cli` and the build scripts belong to other sessions: a task that touches them (NT-10, NT-13, NT-14b, NT-19) starts with their owner's word.

## Review focus

1. **Live Updates is unchanged** after NT-1 to NT-3: its tests pass with only paths edited, and its vectors do not move.
2. **What leaves the app at the default:** the title alone, on every system but Android. One test reads each half's post.
3. **After `clear`,** in any order with `show`, `schedule`, a late answer or a restart, nothing of the 24 is left that the system lets us remove.
4. **A false tap** (Linux, Windows) gives two numbers in range or nothing. It never opens a lock, and never crashes the app.
5. **What stays installed:** two registry keys of the user's own, one service file; no user data in either.

## Tasks

Sizes as in the Android plan: S, M, L. Each task runs the shared steps of the halves' plan ("The steps every task shares"). A line starting with **First** names the tests that fail before the code; **Break** what is broken on purpose to see one fail.

### NT-0W: Does an unpackaged program get a toast on Windows? (S; opus, low)

A throwaway program on GitHub's Windows machines, deleted after. No framework code, no app name.

It answers, each with the calls' results and `GetHistory`: (1) with the two registry keys and no shortcut, does `Show` succeed and is the toast in the history; (2) if not, does a Start menu shortcut change it; (3) does `AddToSchedule` succeed, and is the toast there after its time, with the program ended; (4) do `Remove`, `RemoveGroup` with the app's id and `RemoveFromSchedule` work; (5) does `CoCreateInstance` of the class start the program, and with which command line; (6) what does `Setting` say, and what on a Server with no person; (7) does a toast with no `IconUri` show the program's icon.

**Done when** each has an answer or the reason why this machine cannot give one. **If (1) and (2) both fail** on a machine that can show toasts, stop: question 1 goes back to the maintainer. If the machine cannot show toasts at all, a person runs the program on a Windows PC (NT-23).

### NT-0L: Do the desktops start an app for a tap? (S; opus, low)

On instabox, with nothing installed beyond what the machine has or `apt` gives there: a small bus service with a service file and no `DBusActivatable` key. (1) `gdbus call` of `ActivateAction` on its name starts it and gets through. (2) If GNOME Shell runs there with no screen: a portal post with an `app.` action, and what the shell does with it when it is activated. **Done when** (1) is answered and (2) is answered or named as not possible there, for a person's check in NT-23.

### NT-1: The text rules and `LockScreen` move (M; opus, low)

The Android plan's **E13-0**, as written there, with one correction: `LockScreen`'s doc in core names no platform (rule 23), and the lines that name Android, the iPhone, the Mac, Linux and Windows stay in the Live Updates crate's docs. Rust on Linux; the Kotlin part's Gradle run on the maintainer's Mac.

### NT-2: The portal's notification calls move to `framebind-portal` (M; opus, low; review xhigh)

**After** NT-1. **Files:** `crates/framebind-portal/src/notification/` (new: `call.rs`, `text.rs`, `names.rs`, `slots.rs`, their tests), its public-API record and README; `plugins/live-update/desktop/src/portal/`, `portal_notice/`.

Two changes, each reviewed by diff: the move of what the design, 6.1, lists; then the number of slots and the start of a name as parameters. **What stays in Live Updates:** the surface, `LatePost`, the engine.

**First:** none for the move; for the second change `a_name_starts_with_the_plugins_prefix`, `slots_of_two_plugins_share_nothing`. **Checks:** the Live Updates desktop tests with `--include-ignored` on Linux, before and after, the same count. **Break:** the hold set to 0: the Live Updates test of a removal that comes too soon fails.

### NT-3: `framebind-notice-center`, and Live Updates on it (L; opus, low, then xhigh; review xhigh)

**After** NT-2; questions 4 and 7. **Files:** `crates/framebind-notice-center/` (new, published; empty off Apple but for the parts that know no system), its public-API test and record; `plugins/live-update/apple/src/notices/`, `notifier/`, `wait.rs`, `surface.rs`, `half.rs`, `Cargo.toml`, README.

**What it adds:** the moved declarations, delegate and list look, with names and prefix as parameters; `register(prefix, owner)`; the delegate asks the owner of a notification's prefix. Live Updates registers `dev.framebind.live_update.` before a first show, as it sets its delegate today, and still ignores a tap.

**First** (Linux, over the fake center): `an_identifier_with_no_owner_shows_nothing`, `two_owners_get_only_their_own`, `the_order_of_owners_changes_nothing`, `a_fifth_owner_is_refused`, `an_apps_delegate_is_left_in_place`, `an_owner_that_panics_still_answers`. **Break:** the prefix check removed. **Later, on the rented Mac:** the crate's Apple tests, the Live Updates half's, and `plugins/live-update/apple/tests/notices/run.sh` with each of its options, compared with its last recorded run. **Not merged before that run.**

### NT-4: The Rust half (L, as two tasks; opus, low)

**After** NT-1; question 7 for the crate. The Android plan's **E13-1** and **E13-2** with the changes of this plan's table. **Files:** `plugins/notifications/rust/`, `plugins/notifications/wire-vectors.txt`.

- **NT-4a (M): content, wire, vectors.** `Notification::fixed` and `with_user_text`, `NotificationId`, `Place`, channels, limits, every message and reply, `Abilities`, the tap event. **First:** the vectors; `a_fixed_title_that_shows_nothing_is_refused`; `an_id_past_23_is_none`; a compile-fail doc test that `fixed` takes no `String`; `a_tap_of_another_length_is_dropped`; `a_tap_with_an_id_past_23_is_dropped`; `debug_prints_lengths_only`.
- **NT-4b (M): calls and pacing.** `show`, `schedule`, `remove`, `clear`, `access`, `request_access`, `open_settings`, `abilities`, `on_tap`, the queue. **First:** the Android plan's queue tests; `clear_is_sent_after_every_waiting_show_is_dropped`; `a_schedule_on_a_system_without_one_says_so`; `a_tap_before_the_listener_is_kept_by_the_half`; `a_replaced_waiting_text_is_wiped`. **Break:** a waiting show that survives a `clear`.

### NT-5: The engine for halves written in Rust (M; opus, low; review xhigh)

**After** NT-4a. **Files:** `plugins/notifications/rust/src/platform/`, a fuzz entry and the target `notifications_show` in `fuzz/`.

**What it adds:** the strict reader of every request; `NoticeSurface` (post, schedule, remove, clear, access, settings, abilities); one call at a time in arrival order; the interval's held answer; a failed `clear` owed and made again after 1 s, doubling to 60 s; a second removal after 1 s where a surface was only asked; a post that lands after its `clear` removed; one waiting tap; the lock-screen rule in one place. `close` removes nothing.

**First:** `a_clear_behind_a_show_leaves_nothing`; `a_late_post_after_a_clear_is_removed`; `a_failed_clear_is_made_again`; `hidden_gives_the_surface_the_title_only`; `close_removes_nothing_and_returns_at_once`; `the_newest_of_two_taps_waits`; every invalid vector refused. **Break:** the concurrency set to 2.

### NT-6, NT-7: Android's Kotlin half (L and M; opus, low)

The Android plan's **E13-3** (channels, posts, access) and **E13-4** (alarms, the receiver) with one set of ids: a `show` of an id cancels its alarm, and the receiver posts under the same tag and id. `open_settings` starts `ACTION_APP_NOTIFICATION_SETTINGS`. **After** NT-4. Added **First:** `aShowCancelsTheAlarmOfItsId`, `clearCancelsEveryAlarmAndPost`. A security review of the receiver (opus, medium).

**What it forgets, and when.** The Live Updates half once forgot its ids before it cancelled them, so a `cancel` that threw or hung left a notification that nothing removed. This half does not repeat it:

- An id, of a post or of an alarm, is forgotten only after its `cancel` returned, never while a lock is held over the call to Android.
- A `cancel` that throws keeps its id and stops no other: `remove` and `clear` go through all of them, then fail with the first failure. The next `remove`, `clear` and `onDetach` try the kept ones again.
- `clear` takes out what an earlier run left too, so it asks Android for everything of the plugin's and does not rely on the ids it knows. The alarms of an earlier run need a list that outlives the process.
- `onDetach` runs beside a call that hangs (`PluginBridge.shutdown` waits a bounded time). It waits for no call. Notifications and alarms stay when an app closes, so all it owes is the end of a `remove` or `clear` that had begun.
- One `cancel` after a post is enough: Android's service does both on one handler (`NotificationManagerService.java:8583`, `:11158`, android-16.0.0_r1).

**First:** `aFailedCancelKeepsItsId`, `aFailedCancelStopsNoOtherRemoval`, `detachBesideAHungClearFinishesIt`. The model is `LiveUpdateEndsTest`. `:host`'s `NotificationParts` and `DelayedReply` keep no id and cancel nothing, so they need no change.

### NT-8: Android's tap (S; opus, medium)

**After** NT-6. **Files:** `NotificationTapActivity.kt`, `PendingTap.kt`, the plugin's manifest, tests.

An activity with no display, `exported="false"`, no intent filter, no history, not in the recent apps. The content intent is immutable and explicit, its request code the id, its extras the id and the place. It checks both, puts them in a holder of one in memory, starts the launch intent and finishes. The plugin sends the tap when Rust listens and takes it out. **First:** `theTapActivityIsNotExported`; `aTapWithAnIdPast23TellsNothing`; `aTapBeforeTheListenerIsSentOnce`; `twoIdsHaveTwoIntents`; `theIntentIsImmutable`. **Break:** the range check removed. The build's manifest check has to pass it (`checkExported`).

### NT-9: The Apple half (M; opus, low; review xhigh)

**After** NT-3, NT-5. **Files:** `plugins/notifications/apple/` (new, published; no `unsafe` of its own).

A surface over `framebind-notice-center`: the request with thread identifier, level and sound; the interval trigger; `clear` over pending and delivered; what to present in front; the tap's id from the identifier and its place from `userInfo`; the settings page of an iPhone. `new` registers the prefix. **First** (Linux, fake center): the post at each lock-screen mode; `a_schedule_replaces_the_pending_one`; `clear_removes_pending_and_delivered`; `a_place_that_is_no_number_is_none`; `an_apps_own_delegate_turns_the_ability_off`. **Break:** `Hidden` with the text.

### NT-10: The app's launch line on Apple (S; opus, low)

**After** NT-9; the Apple host's owner. **Files:** `framebind_host.h`, `crates/framebind-apple/src/ffi/mod.rs`, `Common/HostSession.swift`, the two `AppDelegate.swift` (gallery, template), the template's copies, `tests/header.rs`.

`framebind_host_prepare` makes the app's config on the main thread and keeps it for the next `framebind_host_create`, which else makes it as today. **First:** `a_prepared_config_is_used_once`; `a_second_prepare_changes_nothing`; `a_host_without_prepare_works_as_before`; a panic in the config is caught.

### NT-11: The Linux half: posts (M; opus, low; review xhigh)

**After** NT-2, NT-5. **Files:** `plugins/notifications/desktop/` (new, published; `src/portal/`), tests over `framebind-portal`'s private bus.

`AddNotification` and `RemoveNotification` under the 24 names, the hints, the fallback for version 1, the Plasma rules, the hold, the second removal. No connection at rest. **First:** the dictionary at each lock-screen mode; `a_clear_reaches_an_earlier_runs_names`; no portal; a portal that does not answer; `no_connection_stays_after_a_post`. **Break:** the hold removed.

### NT-12: The Linux half: taps (M; opus, medium)

**After** NT-11. **Files:** `plugins/notifications/desktop/src/taps/`, `crates/framebind-portal/src/activation/` (a token kept once, taken once).

The bus name, the object at the app id's path, `Activate` and `ActivateAction`, the thread and its end, the look at `ListActivatableNames`, `default-action` only where the bus can start the app. **First:** a tap on a running half; a call that waits while the name is not owned yet; `another_action_is_refused`; `a_target_of_another_type_is_refused`; `open_is_refused`; `a_name_that_is_taken_leaves_posts_working`; `a_token_of_1025_bytes_is_dropped`; `the_thread_ends_at_unlisten_and_close`; `a_flood_keeps_one_tap`; no CPU time at rest. **Break:** the target's type check. A security review.

### NT-13: The window comes to the front on Linux (M; opus, low)

**After** NT-12; the Linux host's owner. **Files:** `crates/framebind-linux/src/wayland/` (a new `activation` part), its `client.rs`.

On a wake the host takes a token from `framebind-portal` and gives it to `xdg_activation_v1` for its surface. A compositor without the protocol gets nothing. The host uses a token only on the wake that its tap makes: it takes it then, and drops one that it finds at any other wake, so an old one raises no window later. KWin's tokens are a counter, so a guessed one can be valid: any program of the user may bring the window to the front, and nothing else follows from a token. **First:** `a_token_is_used_once`; `no_token_makes_no_request`; `no_protocol_is_no_error`. **Checks:** `with_display scripts/build-desktop.sh linux --check`, with the counters at zero at rest.

### NT-14: The Windows half: identity and toasts (M; opus, medium; review xhigh)

**After** NT-0W, NT-5; question 1. **Files:** `plugins/notifications/desktop/src/toast/` (the `unsafe` module: `identity.rs`, `post.rs`, `history.rs`), `src/toast_rules/` (safe, tested everywhere).

- **NT-14a:** the two keys, the class id, `forget_registration`; the XML made of text nodes; `Tag`, `Group`, mirroring off, `SuppressPopup`; `Setting` as access; `clear`; the schedule if NT-0W allows it.
- **NT-14b (S, the Windows host's owner):** the host sets the process's app id before its first window.

**First:** the keys' values as pure functions, a path with spaces and quotes; `a_class_id_that_is_no_guid_is_replaced`; `markup_in_a_title_stays_text`; `an_app_id_over_128_is_unavailable`; the toast at each lock-screen mode. On the machine: post, replace, remove, `clear`, and no key left after `forget_registration`. **Break:** the title pasted into the XML.

### NT-15: The Windows half: taps (M; opus, medium; review xhigh)

**After** NT-14. **Files:** `src/toast/activator.rs`, `src/toast_rules/launch.rs`.

The class factory and `INotificationActivationCallback`, registered while the app listens and revoked at the close; the `launch` text's strict reader; the window restored and raised. **First:** every bad `launch` text (33 characters, a sign, a space, a third number, an id of 24, not UTF-16); `activate_after_the_close_tells_nothing`; `a_panic_does_not_leave_the_callback`. On the machine: a call of the class while the program runs, and one that starts it. **Break:** the length check removed. A security review.

### NT-16: The gallery (M; opus, low)

**After** NT-4 and one half. The Android plan's **E13-6** with the new calls: a tap line that shows the last id and place, the abilities, and no schedule button where there is none. The halves in the three gallery crates; the plugin in the Android gallery.

### NT-17: The native twins (M; opus, low)

The Android plan's **E13-7** (Compose), with a tap activity of its own. A card on the SwiftUI twin's Platform page: post, replace, remove, schedule in a minute, a tap's numbers. The direct calls for Linux and Windows are tests in the half's crate (the design, 8). **First:** each twin's model against the plugin's vectors.

### NT-18: The guides (S; sonnet, medium; a check by opus, low)

The Android plan's **E13-8**, and: what a vault puts in a notification; the table of abilities; `clear()` beside `end_all()`; an app with its own Apple delegate; the service file; the two registry keys and `forget_registration`; the unsigned Mac app.

### NT-19: Publishing and the SDK (M; opus, low)

**After** the halves; questions 2 and 7; the SDK's owner. The Android plan's **E13-5** for the Rust half and Maven, the same for `framebind-notice-center`, `framebind-plugin-notifications-apple` and `-desktop`. `scripts/build-desktop.sh linux` and `framebind build linux` write the service file beside the `.desktop` file, with the same check of the program's path. `framebind add` learns the plugin. **First:** a path with a newline or a relative one is refused; the file's name is the app id; an app outside this repository builds with the plugin on Linux.

### NT-21: The phone (M; opus, low; **the maintainer's word and phone**)

The Android plan's **E13-9**, with taps: the app in front, in the background, removed from the recent apps, and ended; each gives the right pair once, and opens at the lock of an app that has one. Its item 4 changes so.

**On an emulator, with no person** (API 30, 34, 36 and 36 QPR2):

1. `cmd notification snooze` on one, then `clear`: it is answered as done, and nothing comes back when the snooze ends.
2. A show and a `clear` at once, and ten `clear`s in 2 s; on QPR2 with "Shedding cancel" in the log: nothing stays.
3. 2 and 4 hidden notifications behind a PIN, with a picture of the locked screen each: no text; the system's own summary at most.
4. A schedule with the app's process killed, the app updated, the app force stopped, the phone restarted, and forced idle (`dumpsys deviceidle force-idle`): what comes, and how late.
5. A `clear` between a schedule and its alarm, with the process ended after the `clear`: nothing comes.
6. No title and no text in any `dumpsys` and in `logcat`.
7. Taps with the app in front, behind and ended; `am start` of the tap activity is refused.
8. Back out of the app and open it again while shows and a `clear` are under way: what the new activity showed stays, and nothing older.

The test app for this list is `plugins/notifications/android/src/androidTest`. On its own, on an emulator or a virtual phone of Firebase Test Lab, it plays 1, 2, 5 to 8 and the killed and idle parts of 4; `scripts/lab-notifications.sh` adds the update, the force stop and the restart of 4. Item 3, the locked screen, is not in it.

**On the phone:**

1. Whether the client's throttle is on ("Shedding" in the log).
2. A snooze from the shade, then `clear`.
3. A group on the locked screen, and a tap on it.
4. An update of the app between a schedule and its alarm.
5. Both plugins at once, with `clear` and `end_all`.
6. An `Urgent` one at `Hidden` with the camera open over the lock.
7. A paired watch: a hidden one and a shown one do not reach it.

### NT-22: The rented Mac, one day (L; opus, low; **the maintainer pays**)

**After** NT-3, NT-9, NT-10, NT-16, NT-17, each with its Linux tests green. Everything of Apple's in one list, ready before the day starts:

1. The tests and lints of the three Apple crates and of Live Updates' Apple half; `catalyst --check`, `mac --check`, `ipa`, `sim`; the twin.
2. Live Updates' `run.sh` with every option.
3. A check app for notifications of the same kind: post, replace, each lock-screen mode, `clear`, a schedule over the app's end, a tap that starts it, an app with its own delegate, both plugins in one app, a second build with the ad-hoc signature.
4. The bundle for Test Lab: on the iPhone 16 Pro and the iPhone SE, a post in front and behind, a tap from Notification Center with the app running and ended, a schedule, `clear`; the twin beside it. Which way the tap that starts the app comes.

A sandboxed remote Mac may show no lock screen or ask for a click nobody can make: those items move to NT-23. Other lanes' Mac work can share the day.

### NT-23: What only a person can see (S to prepare; the maintainer)

| Where | What to look at |
| --- | --- |
| A Mac | the banner, the list, the locked screen at each mode |
| An iPhone, if there is one | the locked screen, a paired watch, a paired Mac. Test Lab cannot lock a phone |
| GNOME and Plasma, a real login | the post, the locked screen, a tap with the app running, behind and ended, and whether its window comes up; Plasma's history after `clear` |
| A Windows 11 and a Windows 10 PC | the toast's name and icon, the locked screen, the notification center after `clear`, a tap with the app running and ended, "do not disturb" |

**At a real login of GNOME, of Plasma and of a desktop with the GTK portal,** the steps of the Linux half:

1. A `Hidden`, a `ShownUnlessUserHidesContent` and a `Shown` one, then lock: what shows?
2. Post, `clear` at once: is it gone, also from the list?
3. Post, `clear` and quit, ten times.
4. Post, kill the app, start it locked.
5. GNOME: post, log out and in, start locked.
6. Plasma: the same id three times, let it expire, open the history.
7. Started from the menu and from a terminal: does a `clear` in one reach the other's?
8. A title `<b>a</b> & b` reads as typed.
9. GNOME and Plasma, with the service file: a click with the app closed, running, and behind another window. Does it open at the place, and does the window come up?
10. Plasma: does the tap arrive with its two numbers, as the type `(uu)`? A target of another form is refused.
11. A portal before 1.19.4 (Ubuntu 24.04): `abilities` tells of no place, a click opens the app on GNOME, and a `clear` in a run from the menu and in one from a terminal.
12. Close the app, click, and leave it locked for over two minutes. Is it still there, and does the unlock lead to the place?
13. Steps 9 and 12 on a desktop with `dbus-broker` (Fedora, Arch).

A list of steps with an empty result column. What nobody looked at ships as "built, not seen" in the release notes.

### NT-24: Records (S; sonnet, medium; a check by opus, low)

The Android plan's **E13-10** for five platforms, with entries in `docs/decisions.md` for the answers below and one D-SEC entry (what a notification holds, the default, false taps). [D-SEC-19](../decisions.md#d-sec-19) names the shared code. `docs/desktop-parity.md`, `docs/host-contract.md` (the launch line, the app id, the token), `docs/security.md`. The release notes: a table of the abilities, the text on closed apps, what is built and not measured or not seen. Then "Verify a change" once, in full.

## Order

| Task | Size | Model | After | Machine |
| --- | --- | --- | --- | --- |
| NT-0W Windows probe | S | opus low | the word for the copy | GitHub |
| NT-0L Linux probe | S | opus low | nothing | Linux |
| NT-1 Text rules move | M | opus low | nothing | Linux; Gradle |
| NT-2 Portal calls move | M | opus low, review xhigh | NT-1; Q4 | Linux |
| NT-3 `framebind-notice-center` | L | opus low, then xhigh | NT-2; Q4, Q7 | Linux; Mac day |
| NT-4a, 4b Rust half | M, M | opus low | NT-1; Q7 | Linux |
| NT-5 Engine | M | opus low, review xhigh | NT-4a | Linux |
| NT-6, 7 Android posts, alarms | L, M | opus low | NT-4 | Gradle |
| NT-8 Android tap | S | opus medium | NT-6 | Gradle |
| NT-9 Apple half | M | opus low, review xhigh | NT-3, NT-5 | Linux; Mac day |
| NT-10 Apple launch line | S | opus low | NT-9; its owner | Linux; Mac day |
| NT-11 Linux posts | M | opus low, review xhigh | NT-2, NT-5 | Linux |
| NT-12 Linux taps | M | opus medium | NT-11; Q2 | Linux |
| NT-13 Linux window | M | opus low | NT-12; its owner | Linux |
| NT-14a, 14b Windows toasts, app id | M, S | opus medium, review xhigh | NT-0W, NT-5; Q1 | GitHub |
| NT-15 Windows taps | M | opus medium, review xhigh | NT-14 | GitHub |
| NT-16 Gallery | M | opus low | NT-4, one half | Linux; Gradle |
| NT-17 Twins | M | opus low | NT-4 | Gradle; Mac day |
| NT-18 Guides | S | sonnet medium | the halves | none |
| NT-19 Publishing, SDK | M | opus low | the halves; Q2, Q7 | Linux |
| NT-21 Phone | M | opus low | NT-8, NT-16, NT-17 | the phone |
| NT-22 The Mac day | L | opus low | NT-3, 9, 10, 16, 17; Q6 | rented Mac, Test Lab |
| NT-23 A person's look | S | the maintainer | NT-16 | people |
| NT-24 Records | S | sonnet medium | all | Linux |

There is no NT-20.

**In parallel:** at once NT-0W, NT-0L and NT-1. Then NT-2 with NT-4a (NT-3 waits for NT-2, since both edit `plugins/live-update/`). Then three lanes that share no file: Android (6, 7, 8), Linux (11, 12, 13), Apple (9, 10). Windows (14, 15) and Linux share the crate `plugins/notifications/desktop`: NT-11 makes it with both folders, and after that each lane edits its own. NT-16 starts with the first half and gains a line for each later one.

**The longest chain:** NT-1, NT-2, NT-3, NT-9, NT-10, NT-22, NT-24.

## The phase line

| In 0.1.0 | Can follow in 0.1.x, with no break |
| --- | --- |
| The API whole, with `abilities` | |
| Post, replace, remove, `clear`, channels, access on all five | |
| The default lock-screen form and `fixed` | |
| A tap's place on Android, Apple and Windows (NT-8, 10, 15) | |
| Schedules on Android and Apple | Schedules on Windows, if NT-0W leaves a doubt |
| Linux: a tap opens the app on GNOME | A tap's place and the raised window on Linux (NT-12, NT-13, the service file) |
| Live Updates on the shared crates (NT-2, NT-3) | |
| The phone session, the Mac day | What nobody has seen yet (NT-23), named as such |
| | Buttons, pictures, provisional access, passing an app's own delegate on, the icon on Windows |
| | One copy of what the engines of Live Updates and notifications both have: the removals owed until one held, with their waits and the second removal, and the clock a test can hold (in `framebind-core`); the driver of the random orders (in `framebind-test`) |

The plan aims at all of the left column and at the Linux and Windows cells of the right one. If the release waits for this lane, those are cut first, in this order: NT-13, NT-12, the Windows schedule. A cut one is told by `abilities`, so an app written for 0.1.0 needs no change when it comes.

## Questions for the maintainer

**Answered on 2026-12-26: yes to all as recommended.** Two registry entries at the first notification; the Linux tap opens the right screen, and goes first if time runs short; the title alone on a locked screen by default; Live Updates may change so that both share code; no imitated schedules; one rented Mac day, shared with the other plans and asked for again before renting; the names.

**1. May an app on Windows write two small entries into the user's own registry?**
Windows shows a real notification only for a program it knows. Either an installer tells it, or the program does. We have no installer.
*For users:* with the entries, a notification looks like any other app's, can be taken away when the app locks, and opens the app. The entries hold the app's name, a number and the program's path, for that user only, with no administrator question. Someone who deletes the program by hand leaves them behind.
*Without them:* only the old balloon, which on Windows 10 stays in the list after the app locked. That is worse than none for a vault.
*Recommended: yes,* made at the first notification and not at the start. Microsoft's own toolkit does it this way.
*Cost:* two tasks of medium size and a small change in the Windows host. A small test on GitHub's machines comes first; if it fails, I come back to you.

**2. On Linux, should a tap open the right screen, also when the app was closed?**
*For users:* yes means that the tap lands where the notification points. No means that GNOME opens the app at its start, and other desktops do nothing.
*What it takes:* one more small file beside the app's menu entry, which tells the desktop how to start the app; and, while the app runs, one sleeping connection and one sleeping thread, only in apps that listen for taps.
*The risk:* any program of the same user could send a false tap. It can only name a screen by number. An app that is locked stays locked.
*Recommended: yes, and it is the first thing to cut* if the release waits for it.
*Cost:* two medium tasks, a change in the Linux host, one in the SDK.

**3. What may a notification show on a locked screen, when the app says nothing about it?**
Only Android can hide one. The iPhone, the Mac, Linux and Windows decide by the user's settings.
*Recommended:* what you chose for Live Updates: show the title and nothing more, and say so in the docs. And one step further: the normal way to write a notification takes only words built into the app, such as "Sync finished". Text from the user needs a second way with a longer name.
*For users:* an app that takes the normal way cannot show a note's title by mistake.
*Cost:* none in time. An app that wants to show "3 new notes" has to use the second way.
*The other choice:* refuse to post at the default on the four systems. Then most apps would turn the protection off to see anything.

**4. May the built and reviewed Live Updates plugin be changed so that both plugins share code?**
An Apple app can have one object that answers for its notifications. Two plugins need it, so it has to live in one place. The Linux calls are the same for both, too.
*For users:* nothing changes, if it is done right. The risk is a mistake in the promise that an ended live update leaves nothing on the screen.
*Recommended: yes.* Only code that talks to the system moves. The part that keeps the promise is not touched, its tests stay as they are, and its check on a Mac is run again before the change is accepted.
*Cost:* one large and one medium task, each with the strictest review.
*The other choice:* a second copy. Every later fix then has to be made twice.

**5. Scheduled notifications differ from system to system. Is it right that the app is told so, and that we do not imitate them?**
Android and Apple show one at its time while the app is closed. Linux cannot. For Windows, Microsoft's pages disagree, and a test will tell.
*Recommended: yes.* On Linux the call answers "not on this system" at once. We could count the time inside the app, but the reminder would then come only while the app is open, and nobody would notice until one was missed.
*For users:* no reminders from a closed app on Linux; an app can say so.
*Cost:* none. On Android a restart drops them, as you accepted on 2026-12-17.

**6. May I plan one rented Mac day for this?**
All Apple work is collected into one day: the shared crate, Live Updates again, the new half, and the iPhone bundle for Test Lab.
*Recommended: yes, one day, once everything else is ready,* shared with other waiting Mac work. I ask again before the day is bought.
*Cost:* one day's price, which I have not looked up, and iPhone minutes at Test Lab. Some things need your own eyes: a locked screen above all.
*The other choice:* builds on your Mac, against the rule that nothing is built there.

**7. May these names and build changes be made?**
Published names are for ever.
*New crates:* `framebind-plugin-notifications`, `framebind-plugin-notifications-apple`, `framebind-plugin-notifications-desktop`, `framebind-notice-center`. *On Maven:* `dev.framebind:plugin-notifications`, as you approved on 2026-12-17.
*Also:* more parts of the `windows` crate switched on (its notification and XML parts), which we use already; two unexported parts in the Android manifest, a receiver and an activity; one line in an iPhone app's start code. No new crate from others, no new permission, no entitlement.
*For users:* nothing.
*Recommended: yes.* The split into three plugin crates is the one all our plugins have.
*Cost:* longer Windows builds, not measured. Four more crates to publish.

**8. If this work holds up the release, what goes first?**
*Recommended:* in this order: the Linux window coming to the front, the Linux tap's screen, the Windows schedule. Posting, removing, taps on the other four systems and the safe default stay.
*For users:* what is cut comes in a later 0.1.x, and apps need no change for it.
*The other choice:* hold 0.1.0 until all of it is done, or ship 0.1.0 with no notifications on the desktops, against your decision of 2026-12-23.
*Cost:* a line for each in the release notes.

## Edits for the coordinator

1. The release plan: this lane's rows in place of E13's, the four crates in the published set, the Mac day.
2. The Android plan's "Edits for the coordinator", items 1, 5, 6, 7, 8 and 9, hold with the new names; its items 3 and 4 are done by this plan.
3. `AGENTS.md`: map rows for the four crates, the Kotlin module and the vectors; rule 9's list; guideline 22 (`framebind-notice-center` beside `framebind-portal`); guideline 29's list of who uses `async-io`; the package lists of steps 4b and 8 and of the Apple lint line.
4. The three crates that find the app's window on Windows each have their own lookup (the design, 6.1): a question for after 0.1.0.

## Execution notes

- **NT-16, the card (2026-12-28).** On the gallery's Plugins page, with the halves in the desktop, Android and Apple galleries. Left out of E13-6: a channel of its own for urgent and for silent, "Show five quickly", the 15 minutes, and the pinned heap count of a tap: what NT-17's twin compares comes to the card with that task. The taps are heard by the gallery's root, since a tap can start the app. No person has looked at it on a real system, and `build-desktop.sh` installs no `.service` file, so on Linux the last tap stays empty.
### NT-0L (2026-12-27)

Both parts are answered, in the design, 4.2: the bus starts the program and GNOME Shell 48.7 delivers the tap, with no `DBusActivatable` key. For NT-12: the action's name arrives without `app.`. For NT-23: a click by hand, the window that comes to the front, and KDE.

### NT-1 (2026-12-27)

- **The error is `OutsideTextError`,** not the `OutsideTextFault` that the Android plan gives as an example: a type of this kind ends in `Error` (rule 83).
- **`shows_something` is the public form of the blank rule.** `is_blank_character` and `is_refused_character` moved with their names and bodies and stay private.
- **The vectors list the two sets whole,** and both tests walk every character there is. So the characters beside each range need no lines of their own.
- **`LockScreen` is `#[non_exhaustive]` in another crate now,** so the Live Updates crate's `match` on it needs a last arm. It answers `Hidden`.
- **Kotlin:** `SmallIconTest` moved with `SmallIcon`, as `LaunchIntentSourceTest` did. `NoLoggingSourceTest` of the plugin counts 8 sources where it counted 9, since `SmallIcon.kt` left. `Visibility` moved too: the shared mapping takes it. New beside them: `NotificationPartsSourceTest`, `DelayedReplyTest`, and in the plugin `SharedPartsSourceTest`, which checks that its notification is built from the shared parts.
- **`setLocalOnly(true)` stays in each plugin,** as the plan's list has it. NT-6 sets it itself.
- **No Gradle file changed.** `OutsideTextTest` finds the vectors as `PermissionStatesTest` finds its list. An edit of the vectors alone does not run `:host`'s tests again.

### NT-2 (2026-12-27)

- **A third step, on the coordinator's word:** the time limit with its second try, the show and the removal (`run`, `try_post`, `remove`) moved too, so that a fix is made once. In Live Updates stay the engine's port, `LatePost` with its thread, which text a lock-screen mode allows, and what an answer means to the engine.
- **The second removal's time is the half's,** since that wait is the engine's pace. `RemovalAnswer::Asked` has a value that a half gives back to `remove_again`. The engine of Live Updates asks by slots, and its trait does not change, so the crate keeps for each slot when its removal was asked for: a removal a second later is the second one either way.
- **A fourth step after the review:** a second removal with no portal has failed (before, an ended live update could stay when the portal was away for a moment); one show of a slot at a time; a connection for each call, for the notifications half.
- **A refused show in a slot that is owed a second removal has failed,** and does not say "notifications off": the engine makes no removal after a refusal, so an ended live update whose post landed late could stay. This counts for a post of the same run only, so the first show of a run still says that notifications are off.
- **`notification::testing` is public,** for the halves' tests: another bus, shorter waits and a lost connection, which the tests of Live Updates reached through private fields before.
- **`framebind-portal` uses no other crate of Framebind's** (guideline 22), and the end of a connection catches a panic, whose payload `framebind-text` drops (guideline 53). So the half gives that function to `Notices::new`.
- **`Notice` moved with the calls.** `Notice::new` took the plugin's own content, so in the plugin it is the function `notice` now.
- **The number of slots is a const parameter** (`Notices<4>`), so the arrays stay arrays.
- **The module is empty off Linux,** as the crate is. The tests of the names, the texts and the lock-screen modes, which ran on every host, run on Linux now.
- **New development dependency:** `framebind-portal` uses `framebind-test` for its tests, and `zeroize` on Linux.

### NT-3 (2026-12-27)

- **It waits for a person at a Mac.** On the rented Mac the check app may not post, and nobody can allow it there: every option of `run.sh` ran to its end before and after with the same lines, but no notification was posted. No older recorded run was found: the halves' reports say that it was not run, and the design's line that it posts on macOS 27.3 (3.3) names no record. This task is not merged before a person ran it.
- **A third step:** the show, the bounded waits, the removal with its look at the list, and the question to the user (`Notifier`) moved too, so that a fix is made once. In Live Updates stay the names, its owner, which text a lock-screen mode allows, and what an answer means to the engine.
- **`Notices::new(names, owner)` registers,** so no half can post under names that nobody answers for. That is when the half is made, before a first show. The delegate is looked at before the first show of each live update, as before.
- **A prefix has one form,** `dev.framebind.<plugin>.`, which `Names::new` checks; a constant of another does not compile. So two prefixes never meet.
- **A second half of a plugin** (an app with two windows) shares the first one's posts, as the halves of Live Updates did through a `static`. The newest half that is not closed answers the delegate.
- **A fifth plugin** is refused, and a Live Updates half that is refused answers as with no system.
- **One show of a slot at a time.** The engine of Live Updates never makes two.
- **The crate uses `framebind-text` alone** (guideline 53) and has errors of its own, `NoticeError`. Live Updates gives the app the answers it gave before, held by a test.
- **`wait` is public,** since the Swift calls of Live Updates wait in the same way.
- **`testing::FakeCenter` is public,** as `framebind-portal`'s `testing` is: the tests of both halves use it.
- **The delegate's class** is `FramebindNoticeDelegate`. It reads a tap's notification now, and Live Updates does nothing with it.
- **`claim_delegate` has no user yet.** NT-9 calls it in its `new`, on the main thread, where it is done as it returns (tried on a real center, with and without a delegate of the app's).
- **For NT-9, to add in `system`:** the sound and its permission, the thread identifier, the level, the interval trigger, the place in `userInfo` and in `NoticeOwner::tapped`, a removal of the pending ones and of the delivered ones apart (today one call makes both), and an iPhone's settings page. And a rule to change: a notification that an earlier run of the app made does not show in front, which is right for a live update and wrong for a schedule.
- **`PROMISED_ONLY`** in `framebind-core`'s surface test does not name the crate; its exports say themselves that they are outside the promise.

**A fourth step, after the review of NT-3:**

- **A fault older than the move is mended.** Two ends within a second of each other counted as the first and the second removal, so a post that the system had taken and not delivered could arrive and stay: an end and then an `end_all`, `end_all` twice, an end and then the close. A removal that comes sooner than `SECOND_REMOVAL_MS` after the last one counts as a first again, as in `framebind-portal`.
- **A refused show** in a slot that is owed its second removal has failed, as on Linux, and forgets nothing.
- **`Notices` keeps the closing flag:** the half calls `Notices::close`. The crate's example shows a `landed` that removes.
- **A call that waits panics on the main thread.** `claim_delegate`, `begin_removal`, `close` and `request_authorization` wait for nothing and may run there.
- **The check app** has an end followed at once by an end of all, the cases `--sweep`, `--leave` and `--clean`, and `--ask`. Two finished bundles of it, before the move and after step 4, are for a person's run; both have the new check app.

### NT-4 (2026-12-27)

The Rust half is built, reviewed once and checked on Linux: 99 tests, and 41 recorded breaks that each fail one.

- **No `define_channel`.** The design's list of calls has none. A `NotificationChannel` goes with each notification, and each show and schedule carries its id, name and importance, so no half has to remember one and none can be lost. The names are `&'static str`, like a fixed title. The default channel counts as one of the 8.
- **Results come through the callback alone,** a refusal too, and never from inside the call. Notifications or a channel turned off are errors, not a kind of `Ok`.
- **A place is always a number;** 0 (`Place::NONE`) when the app names none. So a tap is always two numbers, which the D-Bus target `(uu)` and the Windows text need.
- **`NotificationError::Dropped`** is what a waiting show answers when a newer one, a `remove` or a `clear` took it away.
- **A schedule waits behind a waiting show of its own id,** which would otherwise take it away again.
- **A `clear` is a barrier.** No show and no schedule goes out until the half has taken it. One that a full queue refused is sent again after 1 s, 2 s and so on up to a minute, by `framebind-notice-clear`, until it is taken; the app gets `Busy` once. The crate uses `framebind-text` for that thread (guideline 53).
- **One byte of version, 1,** starts show, schedule, the reply of abilities and the tap.
- **`fixed` is no proof.** A user's text kept in a `static` compiles there; the docs say so.
- **`src/answer.rs` works around a gap in core:** nothing public gives the scope that a plugin call belongs to. It learns it from a call that its own channel refuses.
- **Not done here:** the release profile line and `SIZED_CRATES_NOT_IN_A_NEW_APP` in `framebind-cli` (with NT-16 or NT-19), and the strict request reader, which is in `src/tests/request.rs` for NT-5 to move.

### NT-5 (2026-12-27)

- **The surface has no `clear`.** It has `remove_shown` and `remove_scheduled`, each for a list of ids; a clear is both for all 24. A clear that failed is made again for the ids that were not shown since, which a call for everything could not do.
- **What is owed is kept id by id** (`debts.rs`), before anything is tried. A `remove` that fails is made again too, not only a `clear`: it costs nothing more, and it holds text off the screen as well.
- **What is scheduled goes first,** then what is on screen, so that one which comes on screen between the two is still caught. For the same reason a scheduled one that could not be removed keeps its id's whole debt.
- **A schedule goes out only once its id owes nothing.** Else a later try could take away what the schedule shows.
- **Each method of the surface runs on a thread of its own** (`framebind-notice-work`), given up on after 5 s. The plan names no such thread; the brief asks that a half that hangs stops nothing for good, and the one `framebind-plugin` thread would hang with it. At most 4 hang at once.
- **While a post of an id has no answer, the engine posts nothing else under that id.** The portal does the same for a late one. So an old text never lands on top of a newer one.
- **The close waits when a removal is owed,** at most 250 ms, and makes it once more. With none owed it returns at once and removes nothing, as the plan says. Without it, an app that clears and quits could leave the text on screen.
- **A surface's error has no place for a message,** so none of a system's can reach the app.
- **A tap comes to the engine as two `i64`,** which every system's numbers fit in, and is checked there. The length of a system's own form of it is the half's to check.
- **Left to the host:** a `clear` that waits in the host's queue when the app closes is dropped there, and never reaches the engine.

After the strict review (2026-12-27):

- **A `clear` in the host's queue at the close is no longer lost.** `PlatformHalf::unrun` hands it to the half before `close`, and the engine makes it then. The debt of a clear or a remove is noted before the call has its turn.
- **A removal is made twice for every id that this run posted under,** whatever the system answered. A schedule waits for that second one, so it can take a second.
- **What is on screen and what is scheduled have an account each,** since a newer show ends the second removal of the first and not of the second.
- **At the close the screen goes first,** beside a call that still runs: a slow look for what is scheduled cost the whole 250 ms.
- **No surface says that it hides.** `SystemAbilities` has the other four abilities, and the engine answers `false` for that one.
- **An app that starts locked calls `clear` at its start.** A crash, a kill and a removal that failed at the close are covered by that alone.

### NT-11 (2026-12-27)

- **The crate forbids `unsafe` as a whole.** NT-14 changes that to `deny` with its `toast` module, and makes that folder: an empty one would hold nothing. Until then the half answers `Missing` on Windows, as on every system but Linux.
- **`tells_place_of_tap` is a constant `false`,** with no look at the bus: nothing here takes a tap, so an answer of the bus would change nothing. NT-12 adds the look, the action and the answer together.
- **The second removal goes out by ids,** not through `remove_again`: the engine's second call names ids and has no place for the value. It leaves out what was shown since, as that value does, and comes a second after the first one's answer, which `framebind-portal` counts as the second by itself.
- **A thread more than the design lists:** `framebind-notice-late`, one for each id at most, only while a post has no answer. Where the system starts none, the show waits in its place, so that no newer post of the id goes ahead of the late one.
- **Three changes in `framebind-portal`.** `Priority::High`, which the design's table asks for at `Urgent`. A portal of version 1 gets a post a second time without its hint, and that one went out also when the half had closed meanwhile, behind the close's removal; it does not any more. And a removal beside a show of its own slot fails, as it does while the slot's answer is late: the random orders found that it went out behind a post with no answer, whose name the GTK and the KDE portal then forget for good. In an app only a machine that held a show up for over 5 seconds gets there. At the close it is made all the same.
- **The random orders run over the bus,** with `framebind-portal`'s own calls and shorter waits. Their portal of the tests' own is a second one beside the Live Updates half's: it needs a time that the test moves, calls that it does not read, and a place that another program takes.
- **What stays by design:** a `clear` of a run that posted nothing, where no portal answers to the name at all, is answered as done and not made again. One that is installed and does not start fails, and is.

### NT-9 (2026-12-27)

- **The crate forbids `unsafe`.** What it needed of Apple's calls is in `framebind-notice-center`: a schedule, the two removals apart, the sound, a quiet first show, the group, the place, the look at who hears the taps, and an iPhone's settings page. Live Updates and its tests are not edited.
- **A slot has two notifications under its one name,** as the system has it: one on screen and one that waits. `Posts` keeps an account of each, and a removal of one kind ends only that kind for the delegate. So the second removal of a scheduled one does not hide the show that took its place.
- **A scheduled one that comes due during a `clear`** is in neither of the system's lists. `begin_shown_removal` answers `Asked` until a second passed since the list of the scheduled ones was last known to be without it, and the engine then removes it again. At the start of a run every slot counts as one that an earlier run scheduled, so the first `clear` of a run is made twice. In front it never shows: the delegate knows of the first removal.
- **A second removal is measured from its start.** A slow answer of the system's counted as a later look before; it can be from before the second had passed. This holds for Live Updates too.
- **What an earlier run left** shows in front when the owner says so (`present_left`, not at all by default), until this run removes what its slot has of that kind.
- **The sound is asked for by whichever plugin asks first,** since the system asks once for an app: an owner says that it plays one, and every request of the app then asks for it.
- **`abilities` asks the main thread each time,** for at most 500 ms, since an app can set its own delegate at any moment. The engine asks before each post, so a post hops to the main thread twice.
- **A program with no bundle identifier gets no engine,** so every call answers `Missing`, `clear` too. `clear` of a Live Updates half succeeds there.
- **No text wipe test in this crate.** The fake center keeps the texts that it was given; the engine's own test covers the message.
- **The check app** takes the window-less app of the Live Updates check by its path, and asks after each step. Started with no word it is the app that a tap started: it notes the tap in a file, which the case `--tapped` reads.
- **For NT-10:** the half has to be made on the main thread before `application(_:didFinishLaunchingWithOptions:)` returns, and one half alone: a second one takes the taps of the first until it closes. A tap that arrives while no half is there, between a scene's end and the next one, is told to nobody.
- **Not known, for a person or Test Lab:** that a removal reaches a paired watch or Mac.

After the strict review of NT-9 (2026-12-27):

- **An iPhone suspended the app before the second removal.** `framebind-notice-center` holds one background task for the app itself, for both plugins: from a post and from a removal, until the second removal is made. The Swift functions of Live Updates keep their own, since a Live Activity's end can take 10 s and the notification beside it is gone long before.
- **It lingers for 1,250 ms after the last call.** A half waits for up to a second between two calls that belong together, and a `clear` can be behind them.
- **A show waits for a second when its id was removed just before** and the system was only asked. A scheduled one that was removed as it came due landed on top of the newer show, with the removed text, and stayed. It is the engine's rule, for a system that schedules. A show in the place of a scheduled one that nobody removed is the notice center's to order (next list).
- **The abilities are asked for a schedule, and for a show that may have to wait,** no longer before each post.
- **A post that lands after another half of the plugin removed it** is removed by the crate, now and a second later. Two halves are never alive at once in an app: one window has the plugins, the template's `Info.plist` allows no second scene, and a Mac app ends with its window.
- **Seen in the iOS 26.5 simulator, app behind, quiet permission:** a post is listed as it is answered (200 to 650 ms); a removal takes 350 to 1,050 ms; one that comes due leaves one list and is in the other within 20 ms, and keeps its trigger; the system keeps 64 scheduled ones, drops the oldest and tells nobody.

After a person's look at NT-9 on a Mac (2026-12-27, macOS 27.3):

- **What a person saw:** steps 1, 2, 4, 5 and 6 of the check were right in every point: Live Updates that come, change and go, with the new code and with the old; the notifications' shows, remove and clears; scheduled ones and clears as they come due; a post, a clear and a quit. Step 3 had one no: after a show of an id at the due time of its scheduled one, "New text" and no "Old text" was not what the person saw. What was there instead is not known. **Steps 7 to 26 were not looked at,** and no person looks at them again.
- **The newer text wins.** The engine takes the scheduled one away before a show. Where that came too late (from 100 ms before the due time to a second after it), the notice center's show waits until the old one is on screen or refused, at most a second from its due time, then posts, looks for its own and posts once more if the old one is there. A scheduled one carries its due time in `userInfo`, so this holds for one of an earlier run too. Kotlin's, Linux's and Windows' halves have no part in it.
- **`tests/system/run.sh` reads the system's own lists,** with nobody to look, on a Mac or in a simulator: all 13 cases passed on a Mac with macOS 26.6. A show from 300 ms before the due time to 300 ms after it, 20 times at each of 20 distances, ended with the new text 800 times of 800, in front and behind; the slowest took 1.1 s in front and 1.6 s behind, and one with none near its time about 20 ms. The code before it also won 400 of 400 there, so the no of step 3 was not made to happen again. In the iOS 26.5 simulator, on a busy Mac, the old code left the old text 3 times and none 13 times in 312 (its answers were not kept, so how many of these were told as failures is not known). The new code left the new text 738 times of 800, and the other 62 shows said that they failed: the center took longer than the 2 seconds that a call waits. None said that it was shown and was not. The other cases passed in the simulator too, but the quit, which is the Mac's alone: an app that ended itself right behind a `clear` left its scheduled one there 3 times of 3, since the close waits 250 ms and that center answers slower
- **What it covers of steps 7 to 26,** as far as the lists go: the leave and clean pairs, another app in front, an app's own delegate, a quit and the start after it, both plugins in one app, and for Live Updates alone the quit with the start after it (steps 11 and 12) and the old build followed by the new one (7 and 8). In these the first call of the new run took away what was left, on the Mac with macOS 26.6. An update keeps its notifications only when both builds meet one signing requirement: with two ad hoc signatures macOS listed none of the old build's to the new one. **What no program sees:** a locked screen, a sound, a banner, a real click and the start by one, notifications as alerts, and notifications turned off in the settings and on again.
- **An iPhone app that is not built for Live Activities shows notifications.** Without `NSSupportsLiveActivities` a simulator says that activities are on and refuses each start (`unsupportedTarget`); with the key and no widget extension the start succeeds, the activity is listed and nothing is drawn (seen on iOS 26.5). So Live Updates' Swift side reads both from the app's bundle, once, and answers that there are none, with no call into ActivityKit. A start that ActivityKit refuses for good (`unsupported`, `unsupportedTarget`, `unentitled`, `denied`) becomes a notification in the same show.

After the second strict review of NT-9 (2026-12-28):

- **No background task begins for 10 seconds after an expiry.** iOS 26.5 gives one, never calls its expiry handler, and kills the app 5 seconds after the first warning (`0x2182BAD2`). The notice center notes the time, and Live Updates' Swift side, which has tasks of its own, is told with each end and tells of its own expiries. A removal that is owed meanwhile is made without a task, or when the app runs again. `run.sh simulator "--due --behind"` ran twice to its end: 800 of 800 shows won, with 11 expiries in each run, the next task 10 seconds later at the earliest and no kill. Before, the app was gone in 3 of 3 runs.
- **A show has one bound,** 2.5 seconds where it lets a scheduled one come first, and hands nothing over after it. With the removal before it, 2 seconds at most, that stays half a second under the 5 after which the engine tells the app of a failure.
- **What a schedule replaced as it came due** is waited for too, a clock that was set changes nothing, and the second post is made only for one that came late, and quietly.
- **The plugin's widget extension is marked** (`FramebindLiveUpdates` in its `Info.plist`), so an app with a widget of its own and without the plugin's gets notifications. An end looks for activities also in an app that is not built for them any more.
- **A due time is kept by two clocks,** and the earlier word counts: the one that a program counts with stands still while the phone sleeps, and the user can set the other.
- **The limit on background time is the app's.** A task of the app's own can run out, which nobody tells the plugins. So a new task is let go at once when the system says that under 10 seconds are left. It is asked after the task began, not before: an answer of 5 seconds for an app that just left the screen would leave a `clear` at lock without its second removal. Measured since, in simulators with iOS 26.5 and 27.2: as the app leaves the screen the system says that there is no limit, with a task and without one; seconds later it counts down from about 30; and once the time ran out a new task has 4 seconds.
- **The C functions for an end have new names** (`framebind_live_activity_end_slot`, `framebind_live_activity_end_every`), since their arguments changed: Swift files and a Rust half of two versions do not link.
- **Run on rented Macs (2026-12-28, macOS 26.7, Xcode 27.2):** the Swift tests, the build check, the three crates' tests and clippy; every case of `tests/system/run.sh` in the iOS 26.5 and 27.2 simulators but the two of the next point; the show at the due time 640 times, each with the new text and none said to have failed; `--lock`, a `clear` as the app leaves the screen with no sound to keep it awake, with nothing left when it came back. In an app with the marked extension a live update is one Live Activity and no notification. On macOS every check passed but that the app is in front: that machine's screen was locked.
- **An app can be killed over any background task on a very busy device (`0x2182BAD2`), and nothing in the app can prevent it for certain.** The system tells the app that its time is over, and kills it 5 seconds later when a task is held still. In simulators on an overloaded Mac the app got no turn for 15 to 44 seconds while it held a task: once the word came to the handler 4.8 seconds late, once never. The control shows that it is not the halves' doing: an app that held one task of its own, ended it in its handler as Apple shows, and called no half was killed the same way in the same run (iOS 26.5, `--time`). With one simulator on the Mac the handler came in time and the app went on with the same process number.
- **So no task is held with less than 10 of the app's 30 seconds left.** The notice center asks every 2 seconds, and lets go by itself instead of waiting for the system's word. That leaves the app 15 seconds in place of 5 in which it has to get one turn. It costs the last 10 seconds: a removal that is not proven after about 20 is made without a task, or by the next run. Live Updates' Swift side needs none of it: its tasks last 5 seconds at most and begin with 10 or more left.
- **"No task after an expiry until the app is in front" was thought of and left out:** the task that the app was killed over was its first one, before any expiry. The system's own count of the time that is left says no to a new task after an expiry anyway.
- **Owed:** the two expiry cases to their end on a Mac that is not busy, with the final code, on iOS 26 and 27 (`mac-job/run.sh expiry`, one case at a time); on iOS 27 one of them ended with a crash of the test app (`SIGABRT`) whose report was not kept, most likely the test driver's own limit of 10 seconds for a call. A look at the Live Activity itself, since the extension ran and a screenshot of another app shows nothing in the Dynamic Island. The cases with the app in front on macOS 26.7, and any on macOS 27.

After the strict review of NT-11 (2026-12-27):

- **A removal that a portal got and did not answer stays known** until a portal answers one. With no portal it was answered as nothing to remove, with the text on screen.
- **At the close a removal is held back until 200 ms after the close,** not after its connection was made.
- **A show fails when the portal did not answer the registration of the app's id,** and a removal goes out and has failed. Only a missing or refused socket counts as no bus.
- **Both Live Updates halves hand `unrun` to their engine.** `crates/framebind-test/tests/halves_pass_on.rs` checks every half against its engine, since a forgotten method compiles.
- **Tests of a time limit hold in four of five tries.** The fake portal carries out nothing for a caller that left the bus, and can forget its names as it restarts.

### NT-6, NT-7 and NT-8 (2026-12-27)

- **One object for the process** (`Notices`): the plugin, a plugin of a second activity and the receiver work on the same 24 ids.
- **Each removal has a `NotificationManager` of its own.** From Android 16 QPR2 a manager drops a repeated cancel without a word (`discardCancel`), by a memory that is a field of the manager. `createAttributionContext(null)` gives a new context, and each context makes its own manager; read for android-11.0.0_r1, android-14.0.0_r1, android-16.0.0_r1 and _r4. So a debt is paid when `cancel` returned. The system's list is not asked: it keeps a cancelled one that the user snoozed, and misses a post that the service has not reached. Posts keep the application's one manager. On Android 11 the service ignores a cancel when the clock was set back after the post.
- **The ids need no list, the marks do.** An alarm is found again by its id. But one that fired can reach a new process after the one that cleared ended, so a small file says which alarm counts: ids and numbers, no text. The design's line that nothing about the notifications is stored (1.1) no longer holds for Android.
- **An alarm counts from the phone's start,** not by the clock (the Android plan's `RTC_WAKEUP`): `schedule` takes a delay, and a clock that is set again would move it.
- **The alarm carries the message of a show,** so the receiver reads it with the same strict reader.
- **`FLAG_CANCEL_CURRENT`** in place of `FLAG_UPDATE_CURRENT` for an alarm: an older alarm due at that moment could otherwise show the newer text at once.
- **An id is one thread's at a time,** with a bounded wait and no lock over a call to Android. The receiver never waits: whoever has the id takes its place.
- **A show whose alarm cannot be cancelled fails** and posts nothing, as in the Rust engine.
- **A post or an alarm that lands after the detach goes again:** the app was never told of it.
- **`Plugin.onUnrun`** in `:host` is the twin of `PlatformHalf::unrun`: a `clear` or a `remove` that waited in the plugin's queue as the activity ended is made at the detach. Live Updates needs none, since its detach removes every live update it knows.
- **The removals moved to `:host`** (`TaggedNotifications`, `NotificationRemovals`, `RemovalRetry`), and Live Updates uses them: it took a `cancel` that returned for a removal too. The retry belongs to the process, so what failed as an activity closed is made without another one.
- **The receiver posts on a thread of its own** (`goAsync`), against the Android plan's line: the main thread is the UI thread, and a new process also reads the marks' file.
- **A tap that Rust did not take is kept.** `PluginHost.emit` says whether it was taken.
- **The queue between Rust and the pump** keeps its calls at the close (`QueueNative::close`), and the pump hands them on to `onUnrun`; `discard` drops them as the host is destroyed. No new entry point in JNI.
- **The release profile line, the gallery and the twin** are NT-16, NT-17 and NT-19.

After the strict review of NT-6, NT-7 and NT-8:

- **A late post or schedule of an ended activity** is noted as owed in the turn of its id, so what a newer activity shows under it is left alone. In Live Updates each id has an owner, the activity that posted it last.
- **An alarm waits for its turn** and is not dropped when another thread is only looking at the id.
- **The tests' phone is Android's service** as android-16.0.0_r4 has it: a lag of its handler, the client's throttle, a snooze (`FakeNotificationService` in `:host`'s fixtures). Random orders run over it for both plugins.
- **Not supported:** an app whose activity has a process of its own. **Limit:** Android can freeze a process with nothing on screen, and a retry then waits.
- **The posting manager is told of each cancel** after the removal's own manager made it. Else a show after a `clear` counts as an update of its id, and the client drops one past 5 a second without a word. At 1.25 s a show no notification reaches that alone; many alarms due at one moment do, and three or more live updates beside it.
- **Every post goes through one gate** (`:host`'s `PostGate`). Four live updates that changed every second beside a notification lost 2 of 4 last texts on Android 16 and 17 in Test Lab, dropped by the service. The gate keeps the app's estimate at 4 a second or less, by the service's own arithmetic, and a removal overtakes what waits. The service counts new notifications too, and up to Android 14 the summary of a group, but drops updates alone.
- **No code of the contract says "no room".** A new notification past Android's 25 (Android 11) or 50 for an app is answered as a failed call.

### NT-14a (2026-12-27)

- **What NT-0W left open stays open.** Every call was accepted on Windows Server 2022 and 2025 for an app id with no key too, so it is not shown that the keys are needed. They are written as decided, and nothing is claimed for a Windows 10 or 11.
- **A third part, `toast_surface`,** beside `toast_rules` and `toast`: the order of the calls and what an answer means, over a port. So the engine's random orders and the plugin's vectors run over it on every system, and `toast` holds calls to Windows and nothing else.
- **A removal is `Asked`, though it is looked at until it is true.** A scheduled toast whose time has just come may be in neither the schedule nor the center. The cost: a show of an id that was removed within the last second waits for the rest of it.
- **The half counts on Windows to carry out one program's calls in their order,** so that a removal which returned takes no newer toast away. No page of Microsoft's that was read says so; a test for GitHub's Windows machines looks at it. The random orders found that nothing else guards against it.
- **The class's key has the app id as its default value.** The design has the path alone. Without a mark, a class id in the app's key that is another program's would have that program's key overwritten, or removed by `forget_registration`.
- **`forget_registration` takes the app id,** since an uninstall step runs with no window, so no host set the process's. It removes the plugin's toasts too: a scheduled one would come after the app is gone.
- **The keys wait for the answer that notifications are on.** An app whose notifications are off writes none.
- **The name on a toast** is the window's title, which the host takes from the app's own words; where there is no window, the name that the key has, then the program's file name. The window's own thread is asked, so the first show waits for it.
- **COM is entered for the process and not left** (`CoIncrementMTAUsage`): the `windows` crate keeps the factories of the classes it used.
- **A click starts the program by its class.** NT-15 serves it, so neither goes out without the other.
- **For NT-14b:** the host calls `SetCurrentProcessExplicitAppUserModelID` with `WindowIdentity::app_id` before its first window, and leaves it out for one over 128 characters (`MAX_APP_ID_BYTES` is 247) or none. Until then every post on Windows is `Unavailable`.

### NT-15 (2026-12-27)

- **The class is served from the app's start to its close,** where the design served it while the app listens. One rule covers both cases that need more: an app that Windows started stays locked for longer than Windows waits for the class, and a running app that does not serve it gets a second copy for a click. So nothing looks at `-Embedding`, and `stop_taps` does nothing. The cost: one thread as each app starts, which reads the registry once, and COM loaded in an app that has posted before.
- **The app id is waited for,** since a host can set it after the app made its halves: ten seconds at most, looked at every 10 to 100 ms.
- **COM's thread leaves two numbers and is over.** A thread of the half's tells the engine and raises the window: `SetForegroundWindow` sends messages, and no page says that it never waits for the window's thread.
- **A launch text that is none raises the window all the same,** and its call has succeeded: a failed one has the user try again.
- **After the close a call fails** (`CO_E_SERVER_STOPPING`), also one through an object that another program still holds.
- **The two COM objects are written by hand,** as in `framebind-windows`: the `implement` macro needs `windows-core` as a dependency of the crate.
- **`tells_place_of_tap` is true before the first notification too:** that one writes the keys, or fails.
- **For NT-14b, beside the app id:** set it as early as the host can, since a click waits for it, and at the latest within ten seconds of the app's halves. The program has to start as always with `-Embedding` among its arguments.

After the strict review of NT-14a and NT-15 (2026-12-27):

- **An old scheduled text could land on a newer show.** Windows' scheduler takes a toast that is due out of the schedule and brings it a moment later. The half keeps when each is due, and a show or a schedule of its id waits until a second after that, as `framebind-notice-center` does. The tests' Windows has a scheduler of its own now, which is not in line with the program's calls. What an earlier run scheduled, and what left the list just before the half looked, it cannot know.
- **`forget_registration` looks until the toasts are gone,** and says when one stays.
- **An app id in another case is the same app's,** as the registry finds its key in any case. The class's key stayed for good before.
- **A text that Windows would not show as text** (`ms-resource...`, or wholly in braces) gets U+200C in front. That Windows then shows it as typed is for a person to see.
- **The two seconds of a removal are measured as time,** so slow calls do not stretch them.
- **The revoke stays on the host's control thread;** the machine test holds it to 100 ms.

After the first run on a real Windows (2026-12-27, Server 2022, Server 2025, Windows 11 on Arm):

- **The first run: 308 tests passed and one failed, the same on all three. The second: 311 passed, none failed,** all six breaks were noticed, and the taps between processes passed.
- **Measured:** a scheduled toast is in the center 510 to 581 ms after its time and in neither list for up to 13 ms, so the one second of the wait has room. A revoke takes 33 to 63 µs, a start of the test's app for a tap 71 to 191 ms. A show around a schedule's time won in all 13 places, from 300 ms before to 600 ms after. Of 24 toasts at once none was missing, shown or scheduled.
- **The missing toast was taken away by a half that had closed.** The engine makes the second removal of a `clear` a second after the first also when the half closed meanwhile, as long as the process lives, and for all 24 ids. An earlier test's half did that to the next test's first toast. The test waits for it now. The second run showed it on Windows: another half's toast was gone 1,019 to 1,066 ms after the close. In an app it reaches only a copy of the app that posts while the old process still runs. The engine stays as it is (the coordinator's ruling): that removal is what a `clear` promises, and on Apple's systems, where a process outlives its half, it is the one that proves the first.

### NT-14b (2026-12-27)

- **The call is the second step of the start,** after the DPI awareness and as soon as the app's config is made. The id is not known earlier, and the halves are made in the same config.
- **An id of 129 to 247 characters writes `limit=app_id`** and is not given. A refusal of Windows' writes `warning=AppId`. The gallery's check run fails on the second.
- **Run on Windows Server 2022, Server 2025 and a Windows 11 on Arm (2026-12-28)** with a small app of the test's own, an `app!` line and this half: the center had its toast under the window's title, a click through COM reached it in the one process that ran, `clear` emptied the center, and a click after its end started one copy, which heard it. The window came to the front for the running app on both Servers and not on Windows 11, and for the started one on Server 2025 alone. Without the call for the id the post was `Unavailable`.
- **Owed:** a person's look at a toast of an app of ours, a click with a mouse, and the taskbar; a Windows 10 and an x64 Windows 11.
